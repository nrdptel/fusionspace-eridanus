"""Monte Carlo from Python: `hpr.MonteCarlo` returns `hpr mc`'s runs as NumPy arrays, its failed
flights counted, equal bit for bit to `hpr mc --export`'s CSV from the same build and seed (M4.6b).

The command line is a release build, as the wheel is: `scripts/python-tests.sh` builds both, and
a debug build's last digits can differ from a release build's.
"""

import csv
import json
import math
import pathlib
import struct
import subprocess
import threading
import warnings

import numpy
import pytest

from fusionspace import hpr

REPO = pathlib.Path(__file__).resolve().parents[3]
DESIGN = "validation/fixtures/ork/guides/level-1.ork"
# A design with two rail buttons at different stations, for the tip-off phase.
TWO_BUTTONS = "validation/designs/synthetic-54mm-three-fin.json"
RUNS = 40
SEED = 11
# Spaceport America, as the guide's Calisto flies from.
SITE = (32.990254, -106.974998, 1400.0)
RAIL = {"rail_length_m": 1.5, "inclination_deg": 85.0, "heading_deg": 30.0}
WIND = {"wind_speed_m_s": 4.0, "wind_from_deg": 250.0}
# Each of the fifteen dispersions, by `MonteCarlo`'s argument and `hpr mc`'s option. A mass
# scattered by 50% leaves some flights a negative mass, so the run has failed flights to count.
DISPERSION = {
    "mass_sd_fraction": ("--mass-sd", 0.5),
    "cg_sd_m": ("--cg-sd", 0.01),
    "drag_sd_fraction": ("--drag-sd", 0.05),
    "impulse_sd_fraction": ("--impulse-sd", 0.03),
    "burn_time_sd_fraction": ("--burn-time-sd", 0.03),
    "delay_sd_s": ("--delay-sd", 1.0),
    "wind_sd_fraction": ("--wind-sd", 0.2),
    "wind_from_sd_deg": ("--wind-from-sd", 20.0),
    "inclination_sd_deg": ("--inclination-sd", 2.0),
    "heading_sd_deg": ("--heading-sd", 5.0),
    "deployment_lag_sd_s": ("--deployment-lag-sd", 0.3),
    "cg_lateral_sd_m": ("--cg-lateral-sd", 0.0005),
    "thrust_tilt_sd_deg": ("--thrust-tilt-sd", 0.1),
    "thrust_offset_sd_m": ("--thrust-offset-sd", 0.0004),
    "fin_angle_sd_deg": ("--fin-angle-sd", 0.25),
}


def hpr_mc(cli, *options, design=DESIGN):
    """`hpr mc`, the command line `cli`, on `design`, from the site and rail above, with
    `options`; its JSON output."""
    latitude, longitude, elevation = SITE
    command = [
        str(cli),
        "mc",
        str(REPO / design),
        "--offline",
        "--json",
        f"--latitude={latitude!r}",
        f"--longitude={longitude!r}",
        f"--elevation={elevation!r}",
        f"--rail-length={RAIL['rail_length_m']!r}",
        f"--inclination={RAIL['inclination_deg']!r}",
        f"--heading={RAIL['heading_deg']!r}",
        f"--wind={WIND['wind_speed_m_s']!r}",
        f"--wind-from={WIND['wind_from_deg']!r}",
        *options,
    ]
    done = subprocess.run(command, capture_output=True, text=True, check=False)
    assert done.returncode == 0, done.stdout + done.stderr
    return json.loads(done.stdout)


def monte_carlo(repo, **options):
    rocket = hpr.Rocket.from_file(repo / DESIGN, recovery=True)
    site = hpr.Environment(*SITE, **WIND)
    return hpr.MonteCarlo(rocket, site, **RAIL, **options)


def scattered():
    return {name: value for name, (_, value) in DISPERSION.items()}


def scattered_options():
    return [f"{option}={value!r}" for option, value in DISPERSION.values()]


def bits(value):
    return struct.pack("<d", value)


@pytest.fixture(scope="module")
def runs(tmp_path_factory, hpr_cli):
    """The same run from Python and from `hpr mc --export`: Python's, the CSV's text, and the
    command's JSON output."""
    repo = REPO
    path = tmp_path_factory.mktemp("mc") / "run.csv"
    output = hpr_mc(
        hpr_cli, f"--runs={RUNS}", f"--seed={SEED}", *scattered_options(), f"--export={path}"
    )
    with open(path, newline="", encoding="utf-8") as file:
        text = file.read()
    return monte_carlo(repo, runs=RUNS, seed=SEED, **scattered()), text, output


def test_a_run_is_hpr_mcs_bit_for_bit(runs, csv_header):
    run, text, _ = runs
    header, *rows = list(csv.reader(text.splitlines()))
    # The header gives each column in words with its unit in brackets; the run keeps the names.
    assert [csv_header(name) for name in run.columns] == header
    assert "apogee [m]" in header and "max acceleration [m/s^2]" in header
    assert len(rows) == RUNS == run.runs
    # Every column the export has: the draw's lists by stage, motor and device among them.
    for name in (
        "motor_1_ejection_delay_offset_s",
        "device_1_deployment_lag_offset_s",
        "stage_1_cg_y_shift_m",
        "placed_motor_1_thrust_tilt_x_offset_rad",
        "placed_motor_1_thrust_offset_y_shift_m",
        "fin_set_1_fin_2_incidence_offset_rad",
    ):
        assert name in run
    for index, name in enumerate(run.columns):
        cells = [row[index] for row in rows]
        values = run[name]
        assert isinstance(values, numpy.ndarray) and values.shape == (RUNS,), name
        assert not values.flags.writeable, name
        if values.dtype.kind == "f":
            for value, cell in zip(values, cells):
                if cell == "":
                    assert math.isnan(value), name
                else:
                    assert bits(value) == bits(float(cell)), (name, value, cell)
        elif values.dtype.kind == "u":
            assert [str(value) for value in values] == cells, name
        else:
            assert values.dtype.kind == "U", name
            assert values.tolist() == cells, name
    # And the text itself, byte for byte.
    assert run.to_csv() == text


def test_the_failed_flights_are_counted(runs):
    run, _, output = runs
    outcome = run["outcome"]
    assert 0 < run.failed == int((outcome == "failed").sum()) < RUNS
    assert run.flown == RUNS - run.failed == output["flown"]
    assert run.failed == output["failed"]["count"]
    # Grouped as `hpr mc` groups them.
    assert run.failures == output["failed"]["reasons"]
    assert sum(failure["count"] for failure in run.failures) == run.failed
    failed = outcome == "failed"
    # A failed flight keeps its row, its draw and its reason, and has no figures.
    assert numpy.isnan(run["apogee_m"][failed]).all()
    assert not numpy.isnan(run["stage_1_dry_mass_scale"][failed]).any()
    assert (run["reason"][failed] != "").all()
    assert (run["failed_at"][~failed] == "").all()
    assert not numpy.isnan(run["apogee_m"][~failed]).any()


def test_a_spread_is_hpr_mcs_failed_flights_counted(runs):
    # The run has failed flights: each spread is `hpr mc`'s, and its tails count them (#1200).
    run, _, output = runs
    assert run.failed > 0
    for name in ("apogee_m", "landing_distance_m"):
        spread = run.spread(name)
        expected = dict(output[name])
        for key, end in (
            ("p05_counting_missing", -math.inf),
            ("p95_counting_missing", math.inf),
            ("upper_95_95", math.inf),
            ("lower_95_95", -math.inf),
        ):
            tail = expected[key]
            if tail is not None:
                expected[key] = end if tail == "unbounded" else tail["value"]
        assert spread == expected, name
        values = run[name]
        # NumPy's nanpercentile drops the failed flights, as the p05 and p95 do; the counting
        # tails lie outside them.
        # NumPy interpolates as b - (b - a)(1 - t) once t reaches 0.5, so the last bit can differ.
        assert spread["p95"] == pytest.approx(numpy.nanpercentile(values, 95), rel=1e-15, abs=0.0)
        assert spread["p95_counting_missing"] > spread["p95"]
        assert spread["p05_counting_missing"] < spread["p05"]
    with pytest.raises(TypeError, match="isn't a column of numbers"):
        run.spread("outcome")
    with pytest.raises(KeyError, match="no column"):
        run.spread("no_such_column")


def test_with_every_flight_flown_a_spread_counts_nothing_missing(repo):
    run = monte_carlo(repo, runs=8, seed=1, drag_sd_fraction=0.05)
    assert run.failed == 0
    spread = run.spread("apogee_m")
    assert spread["count"] == spread["attempted"] == 8
    assert spread["p05_counting_missing"] is None and spread["p95_counting_missing"] is None
    # Under 59 flights no order statistic is a 95/95 bound.
    assert spread["upper_95_95"] is None and spread["lower_95_95"] is None


def test_the_95_95_bound_is_the_largest_of_59_flights(repo):
    # Wilks: at 59 flights, 1 - 0.95**59 = 0.952 is the chance the largest tops the true 95%.
    run = monte_carlo(repo, runs=59, seed=1, drag_sd_fraction=0.05)
    assert run.failed == 0
    spread = run.spread("apogee_m")
    assert spread["upper_95_95"] == spread["max"] == numpy.max(run["apogee_m"])
    assert spread["lower_95_95"] == spread["min"] == numpy.min(run["apogee_m"])


def test_a_failed_flight_leaves_no_95_95_bound(repo):
    # The largest of 59 is the bound only if all flew: a failed one could have gone higher, or
    # lower.
    run = monte_carlo(repo, runs=59, seed=SEED, mass_sd_fraction=0.5)
    assert 0 < run.failed < 59
    spread = run.spread("apogee_m")
    assert spread["upper_95_95"] == math.inf and spread["lower_95_95"] == -math.inf
    assert spread["max"] < math.inf


def test_the_nominal_flight_and_the_dispersion(runs):
    run, _, output = runs
    assert run.nominal["apogee"]["height_above_ground_m"] == output["nominal"]["apogee_m"]
    assert run.dispersion == output["dispersion"]
    assert run.seed == SEED == output["seed"]
    assert repr(run) == f"MonteCarlo(runs={RUNS}, seed={SEED}, failed={run.failed})"
    # The nominal flight's known issues, as `hpr mc` warns of them. The guide rocket has no rail
    # button or launch lug, so its rail-exit speed reads high (#1201, M10.2b18, ADR-440).
    keys = ("issue", "kind", "url", "parts", "message")
    warned = [tuple(w[key] for key in keys) for w in run.issue_warnings]
    assert warned == [tuple(i[key] for key in keys) for i in output["issues"]]
    assert 1201 in [issue for issue, *_ in warned]


def test_the_known_issues_are_counted_over_the_flights_as_hpr_mc_counts_them(runs):
    # Issue #1264: the nominal flight's issues aren't the run's, as a flight that passes a speed the
    # nominal one stays under meets more. This run has failed flights, each of which may have met any.
    run, _, output = runs
    assert run.failed > 0
    counts = run.issue_counts
    keys = ("nominal", "flights", "failed", "up_to", "first_flight")
    warned = ("issue", "kind", "url", "parts", "message")
    assert [
        tuple(count[key] for key in warned) + tuple(count[key] for key in keys) for count in counts
    ] == [
        tuple(count["warning"][key] for key in warned) + tuple(count[key] for key in keys)
        for count in output["issue_counts"]
    ]
    nominal = {count["issue"] for count in counts if count["nominal"]}
    assert nominal == {warning["issue"] for warning in run.issue_warnings}
    for count in counts:
        assert count["failed"] == run.failed
        assert count["nominal"] or count["flights"] > 0
        assert 0 <= count["flights"] <= run.flown
        assert (count["flights"] + count["failed"]) / RUNS <= count["up_to"] <= 1.0
    # Every flight that flew has the top Mach number's (#1019) and the friction's (#18).
    for issue in (18, 1019):
        (count,) = [count for count in counts if count["issue"] == issue]
        assert count["flights"] == run.flown


def test_with_nothing_scattered_every_flight_is_the_nominal(repo):
    run = monte_carlo(repo, runs=3)
    assert run.failed == 0
    apogee = run.nominal["apogee"]["height_above_ground_m"]
    assert [bits(value) for value in run["apogee_m"]] == [bits(apogee)] * 3
    assert list(run) == run.keys() == run.columns and len(run) == len(run.columns)


CALM = "the wind is calm at every height, and a calm wind scaled or turned is still calm"


def test_a_scatter_that_changes_no_flight_is_warned_of(repo):
    # Issue #1220: the wind's scatters in calm air, the delay's with no timed delay, and the lag's
    # with no parachute.
    rocket = hpr.Rocket.from_file(repo / DESIGN, recovery=True)
    calm = hpr.Environment(*SITE)
    with pytest.warns(UserWarning) as warned:
        run = hpr.MonteCarlo(
            rocket, calm, **RAIL, runs=3, wind_sd_fraction=0.25, wind_from_sd_deg=15.0
        )
    assert [str(warning.message) for warning in warned] == [
        "wind_sd_fraction=0.25 changes no flight: " + CALM,
        "wind_from_sd_deg=15.0 changes no flight: " + CALM,
    ]
    apogee = run.nominal["apogee"]["height_above_ground_m"]
    assert [bits(value) for value in run["apogee_m"]] == [bits(apogee)] * 3
    # In a wind, or with a wind function, which is never taken as calm, nothing is said; nor of
    # the file's motor's delay, which is timed.
    with warnings.catch_warnings():
        warnings.simplefilter("error")
        monte_carlo(repo, runs=2, wind_sd_fraction=0.25, wind_from_sd_deg=15.0, delay_sd_s=1.0)
        still = hpr.Environment(*SITE, wind=lambda height_m: (0.0, 0.0))
        hpr.MonteCarlo(rocket, still, **RAIL, runs=2, wind_sd_fraction=0.25)

    # A motor with no delay, its parachute at apogee.
    plugged = hpr.Rocket("plugged", 0.0563)
    plugged.add_nose("ogive", 0.22, "abs", wall_m=0.0015)
    plugged.add_tube(0.9, 0.00115, "kraft_phenolic")
    plugged.add_motor_tube(0.2, 0.029, 0.001, "kraft_phenolic")
    plugged.add_fins(
        3, root_chord_m=0.1, tip_chord_m=0.04, span_m=0.045, sweep_m=0.05,
        thickness_m=0.003175, material="birch_plywood",
    )
    plugged.set_motor(hpr.Motor.from_catalog("H54"))
    plugged.add_parachute("parachute", diameter_m=0.9, trigger="apogee")
    windy = hpr.Environment(*SITE, **WIND)
    with pytest.warns(UserWarning) as warned:
        hpr.MonteCarlo(plugged, windy, **RAIL, runs=2, delay_sd_s=1.0, wind_sd_fraction=0.25)
    assert [str(warning.message) for warning in warned] == [
        "delay_sd_s=1.0 changes no flight: no recovery device or separation fires on a motor's "
        "timed ejection delay",
    ]
    # With no parachute, no lag is drawn.
    bare = hpr.Rocket("bare", 0.0563)
    bare.add_nose("ogive", 0.22, "abs", wall_m=0.0015)
    bare.add_tube(0.9, 0.00115, "kraft_phenolic")
    bare.add_motor_tube(0.2, 0.029, 0.001, "kraft_phenolic")
    bare.add_fins(
        3, root_chord_m=0.1, tip_chord_m=0.04, span_m=0.045, sweep_m=0.05,
        thickness_m=0.003175, material="birch_plywood",
    )
    bare.set_motor(hpr.Motor.from_catalog("H54"))
    with pytest.warns(UserWarning) as warned:
        hpr.MonteCarlo(bare, windy, **RAIL, runs=2, deployment_lag_sd_s=0.5)
    assert [str(warning.message) for warning in warned] == [
        "deployment_lag_sd_s=0.5 changes no flight: no recovery device deploys, so no lag is drawn",
    ]


def test_the_same_seed_flies_the_same_run_and_another_seed_another(repo):
    one = monte_carlo(repo, runs=4, seed=3, impulse_sd_fraction=0.03)
    assert one.to_csv() == monte_carlo(repo, runs=4, seed=3, impulse_sd_fraction=0.03).to_csv()
    other = monte_carlo(repo, runs=4, seed=4, impulse_sd_fraction=0.03)
    assert not numpy.array_equal(one["apogee_m"], other["apogee_m"])


@pytest.mark.parametrize("runs", [0, 100_001])
def test_a_run_of_no_flights_or_too_many_is_refused(repo, runs):
    with pytest.raises(hpr.HprError, match=f"runs={runs}: a run flies 1 to 100000 flights"):
        monte_carlo(repo, runs=runs)


@pytest.mark.parametrize("value", [-0.01, math.nan, math.inf])
def test_a_standard_deviation_out_of_its_domain_is_refused_by_name(repo, value):
    with pytest.raises(hpr.HprError, match=r"^cg_sd_m=.*: a standard deviation is a finite"):
        monte_carlo(repo, runs=2, cg_sd_m=value)


def test_a_column_that_is_not_there(repo):
    with pytest.raises(KeyError, match="no column `apogee`"):
        monte_carlo(repo, runs=1)["apogee"]


def test_a_wind_functions_exception_is_raised(repo):
    # Raised only off the calling thread: the nominal flight flies here, the run's flights on the
    # run's threads, so this is an exception from a flight of the run.
    caller = threading.get_ident()
    raised = []

    def wind(height_m):
        if threading.get_ident() != caller:
            raised.append(height_m)
            raise RuntimeError("no wind data that high")
        return (3.0, 0.0)

    rocket = hpr.Rocket.from_file(repo / DESIGN, recovery=True)
    site = hpr.Environment(*SITE, wind=wind)
    with pytest.raises(RuntimeError, match="no wind data that high"):
        hpr.MonteCarlo(rocket, site, **RAIL, runs=20, wind_sd_fraction=0.1)
    assert raised


def test_a_drag_function_flies_in_every_flight(repo):
    rocket = hpr.Rocket.from_file(repo / DESIGN, recovery=True)
    site = hpr.Environment(*SITE)

    def drag(mach, thrusting):
        return 0.5

    def flown(**options):
        return hpr.MonteCarlo(rocket, site, **RAIL, runs=3, **options)

    own, by_function = flown(), flown(drag=drag)
    assert by_function.failed == 0
    assert by_function["apogee_m"][0] != own["apogee_m"][0]
    # The function's drag, scattered as hpr's is.
    scaled = flown(drag=drag, drag_sd_fraction=0.1)
    assert len(set(scaled["apogee_m"].tolist())) == 3


def test_a_flight_tips_off_by_default_and_tip_off_false_holds_it_straight(repo, hpr_cli):
    """M1.14b15: a design with two rail buttons tips off the rail unless `tip_off=False`. Each
    way, `Flight` and `MonteCarlo` fly what `hpr mc` flies without and with `--no-tip-off`. The
    guide's design has no rail guide, so the switch moves nothing on it."""
    unguided = hpr.Rocket.from_file(repo / DESIGN, recovery=True)
    site = hpr.Environment(*SITE, **WIND)
    assert (
        hpr.Flight(unguided, site, **RAIL, tip_off=False).summary
        == hpr.Flight(unguided, site, **RAIL).summary
    )
    rocket = hpr.Rocket.from_file(repo / TWO_BUTTONS)
    height = lambda summary: summary["apogee"]["height_above_ground_m"]  # noqa: E731
    default = hpr.Flight(rocket, site, **RAIL)
    held = hpr.Flight(rocket, site, **RAIL, tip_off=False)
    # The default is the phase: asking for it changes nothing, and turning it off does.
    assert height(hpr.Flight(rocket, site, **RAIL, tip_off=True).summary) == height(default.summary)
    assert height(held.summary) != height(default.summary)
    # The speed with one guide left is the summary's own, below the rail exit's, and only there
    # with the phase (#2184).
    assert default.tip_off_speed_m_s == default.summary["tip_off_speed_m_s"]["value"]
    assert 0.0 < default.tip_off_speed_m_s < default.rail_exit_speed_m_s
    assert held.tip_off_speed_m_s is None
    for options, flight, flag in [
        ({}, default, ()),
        ({"tip_off": False}, held, ("--no-tip-off",)),
    ]:
        run = hpr.MonteCarlo(rocket, site, **RAIL, runs=2, seed=SEED, **options)
        output = hpr_mc(hpr_cli, "--runs=2", f"--seed={SEED}", *flag, design=TWO_BUTTONS)
        assert output["launch"]["tip_off"] is (not flag)
        assert height(run.nominal) == output["nominal"]["apogee_m"]
        assert height(run.nominal) == height(flight.summary)
        # On its two buttons the rail-exit speed draws no #1201 (M10.2b18), and the run's
        # warnings are `hpr mc`'s.
        keys = ("issue", "kind", "url", "parts", "message")
        warned = [tuple(w[key] for key in keys) for w in run.issue_warnings]
        assert warned == [tuple(i[key] for key in keys) for i in output["issues"]]
        assert 1201 not in [issue for issue, *_ in warned]
