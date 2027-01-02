"""The builder's example rocket, built and flown from Python.

`crates/hpr/examples/build_and_fly.rs` builds this rocket with the Rust builder, and CI keeps
what it prints in `build_and_fly.output.txt`. These tests build the same rocket from Python and
print the same lines with the same formats: the bindings add no physics, so every digit agrees.
"""

import json
import math
import warnings

import numpy as np
import pytest

from fusionspace import hpr


def example_rocket(fins: bool = True) -> hpr.Rocket:
    """The Rust example's rocket, part by part, with the same numbers; with no fins if `fins` is
    false."""
    motor = hpr.Motor.from_catalog("H54", delay_s=10.0)
    rocket = hpr.Rocket("My 54 mm rocket", 0.0563)
    rocket.add_nose(
        "ogive",
        0.22,
        "abs",
        wall_m=0.0015,
        shoulder_length_m=0.06,
        shoulder_wall_m=0.0015,
        capped_shoulder=True,
    )
    rocket.add_tube(0.9, 0.00115, "kraft_phenolic")
    rocket.add_motor_tube(0.2, 0.029, 0.001, "kraft_phenolic", overhang_m=0.005)
    if fins:
        rocket.add_fins(
            3,
            root_chord_m=0.1,
            tip_chord_m=0.04,
            span_m=0.045,
            sweep_m=0.05,
            thickness_m=0.003175,
            material="birch_plywood",
            cross_section="rounded",
        )
    rocket.add_mass(
        0.2,
        position="top",
        offset_m=0.07,
        packed_length_m=0.15,
        packed_diameter_m=0.05,
        name="recovery bay",
    )
    rocket.set_motor(motor)
    rocket.add_parachute("parachute", diameter_m=0.9, trigger="motor_delay", motor=0)
    return rocket


def example_flight(rocket: hpr.Rocket) -> hpr.Flight:
    environment = hpr.Environment(
        32.99, -106.97, 1400.0, wind_speed_m_s=5.0, wind_from_deg=270.0
    )
    return hpr.Flight(rocket, environment, 1.8, inclination_deg=85.0, heading_deg=270.0)


def printed(rocket: hpr.Rocket, flight: hpr.Flight) -> str:
    """The Rust example's output, line for line, from the Python objects."""
    motor = hpr.Motor.from_catalog("H54")
    end_s = motor.thrust_curve()[0][-1]
    liftoff, spent = rocket.margin(0.0, 0.3), rocket.margin(end_s, 0.3)
    full, empty = rocket.mass_properties(0.0), rocket.mass_properties(end_s)
    apogee = next(e for e in flight.events if e["kind"] == "apogee")
    landing = flight.landing
    lines = [
        f"{rocket.name} on a {rocket.configuration}",
        "Not yet validated: see the Accuracy page before trusting these numbers.",
        "",
        "                                 liftoff     spent",
        f"mass (kg)                        {full['mass_kg']:>7.3f} {empty['mass_kg']:>9.3f}",
        "center of gravity (m from nose)  "
        f"{-full['cg_m'][2]:>7.3f} {-empty['cg_m'][2]:>9.3f}",
        "center of pressure (m from nose) "
        f"{liftoff['cp_station_m']:>7.3f} {spent['cp_station_m']:>9.3f}",
        "stability margin (calibers)      "
        f"{liftoff['margin_cal']:>7.2f} {spent['margin_cal']:>9.2f}",
        "",
        "From a 1.8 m rail leaning 5° west, in 5 m/s of wind from the west:",
        f"Rail exit:  {flight.rail_exit_speed_m_s:.1f} m/s",
        # The warnings on the rail-exit speed: the design has no rail button or launch lug.
        *(
            f"warning: {warning['kind']}, {warning['message']}"
            for warning in flight.issue_warnings
            if warning["issue"] == 1201
        ),
        f"Apogee:     {flight.apogee_m:.1f} m above the pad, at {flight.apogee_time_s:.2f} s, "
        f"{-apogee['sample']['cg_enu_m'][0]:.0f} m west of it",
        f"Top speed:  {flight.max_speed_m_s:.0f} m/s (Mach {flight.max_mach:.2f})",
        f"Landing:    {landing['east_m']:.0f} m east of the pad, at "
        f"{landing['descent_rate_m_s']:.1f} m/s, at {landing['time_s']:.1f} s",
    ]
    return "\n".join(lines) + "\n"


def test_prints_what_the_rust_example_prints(repo):
    rocket = example_rocket()
    expected = (repo / "crates/hpr/examples/build_and_fly.output.txt").read_text(
        encoding="utf-8"
    )
    assert printed(rocket, example_flight(rocket)) == expected


def test_a_flight_is_deterministic():
    rocket = example_rocket()
    first, second = example_flight(rocket), example_flight(rocket)
    assert first.to_json() == second.to_json()
    for name in first.columns:
        assert np.array_equal(first[name], second[name])


def test_the_recording_is_numpy_arrays():
    flight = example_flight(example_rocket())
    series = flight.series
    assert list(series) == flight.columns
    time_s = series["time_s"]
    assert isinstance(time_s, np.ndarray) and time_s.dtype == np.float64
    assert all(array.shape == time_s.shape for array in series.values())
    assert np.all(np.diff(time_s) > 0)
    # Its peak height is the apogee: the step ends bracket it, so the recorded peak is at most
    # the apogee, and within a meter of it.
    height_m = flight["height_above_ground_m"]
    assert flight.apogee_m - 1.0 < height_m.max() <= flight.apogee_m
    # The arrays are read-only copies of the flight's record.
    with pytest.raises(ValueError):
        height_m[0] = 0.0


def test_a_recording_at_an_interval():
    rocket = example_rocket()
    environment = hpr.Environment(32.99, -106.97, 1400.0)
    flight = hpr.Flight(rocket, environment, 1.8, interval_s=0.5)
    time_s = flight["time_s"]
    # A row at every multiple of 0.5 s within the flight, and one at every event.
    grid = np.arange(0.0, time_s[-1], 0.5)
    assert np.all(np.isin(grid, time_s))
    event_times = [event["time_s"] for event in flight.events]
    assert set(time_s) == set(grid) | set(event_times)


def test_events_come_in_order():
    flight = example_flight(example_rocket())
    kinds = [event["kind"] for event in flight.events]
    for first, then in [("liftoff", "rail_exit"), ("rail_exit", "burnout"), ("burnout", "apogee")]:
        assert kinds.index(first) < kinds.index(then)
    assert kinds[-1] == "ground_hit"
    times = [event["time_s"] for event in flight.events]
    assert times == sorted(times)
    deployment = next(e for e in flight.events if e["kind"] == "deployment")
    assert deployment["index"] == 0


def test_a_subsonic_flight_raises_no_envelope_flag():
    assert example_flight(example_rocket()).envelope_flags == []


def test_a_flight_past_the_validated_range_is_flagged(repo):
    """The synthetic two-stage rocket flies as one stack to about Mach 1.6, past the fastest
    public flight compared with an independent reference."""
    rocket = hpr.Rocket.from_file(
        repo / "validation/designs/synthetic-two-stage-75mm-54mm.json"
    )
    flight = hpr.Flight(rocket, hpr.Environment(32.99, -106.97, 1400.0), 1.5)
    [flag] = flight.envelope_flags
    assert flag["flag"] == "beyond_validated_range"
    assert flag["value"] == flight.max_mach
    assert flag["value"] == flight.summary["max_mach"]["value"]
    assert flag["time_s"] == flight.summary["max_mach"]["time_s"]
    # Rounded up, so that no flight reads as slower than the edge it is past.
    assert f"reaches Mach {math.ceil(flight.max_mach * 1e3) / 1e3:.3f} " in flag["message"]
    assert flag["low_end"] is None
    assert set(flag) == {
        "flag",
        "low_end",
        "value",
        "time_s",
        "height_above_ground_m",
        "message",
    }


def test_a_rocket_without_fins_is_unstable_under_power():
    """With no fins the nose alone carries the normal force, ahead of the center of mass, so the
    static margin is below zero while the motor burns. With them, it is above zero."""
    flight = example_flight(example_rocket(fins=False))
    least = flight.summary["min_powered_static_margin_cal"]
    assert least["value"] < 0.0
    [flag] = [f for f in flight.envelope_flags if f["flag"] == "unstable_under_power"]
    assert flag["value"] == least["value"]
    assert flag["time_s"] == least["time_s"]
    assert "unstable under power" in flag["message"]
    assert "its apogee is not a prediction" in flag["message"]
    stable = example_flight(example_rocket()).summary["min_powered_static_margin_cal"]
    assert stable["value"] > 0.0



def test_the_static_margin_defaults_to_the_one_a_flight_reports():
    """`static_margin_cal` and `margin` take the air at Mach 0 by default, where `hpr sim` and
    `Flight.summary` take the static margin (issue #1882): at the rail exit's instant the default
    gives the summary's margin, and Mach 0.3 reads higher, as the fins' lift grows with the Mach
    number."""
    rocket = example_rocket()
    exit_ = example_flight(rocket).summary["rail_exit_stability"]
    time_s, reported = exit_["time_s"], exit_["static_margin"]["margin_cal"]
    assert rocket.static_margin_cal(time_s) == pytest.approx(reported, rel=1e-9)
    assert rocket.margin(time_s)["margin_cal"] == pytest.approx(reported, rel=1e-9)
    assert rocket.static_margin_cal(time_s, 0.0) == rocket.static_margin_cal(time_s)
    assert rocket.static_margin_cal(time_s, 0.3) > reported + 0.01


def test_the_high_margin_of_fins_in_line_is_never_given_alone(repo):
    """On a rocket with one fin set behind another the margin reads high (issue #730), so every
    dictionary holds its low end first, and the one number `static_margin_cal` gives is the low
    end. A rocket with one fin set has none."""
    stack = hpr.Rocket.from_file(repo / "validation/designs/synthetic-two-stage-75mm-54mm.json")
    margin = stack.margin()
    assert margin["low_end"]["margin_cal"] < margin["margin_cal"]
    assert stack.static_margin_cal() == margin["low_end"]["margin_cal"]
    summary = hpr.Flight(stack, hpr.Environment(32.99, -106.97, 1400.0), 1.5).summary
    margins = [
        (summary[at][kind], "margin_cal")
        for at in ("pad_stability", "rail_exit_stability")
        for kind in ("static_margin", "flight_margin")
    ] + [
        (summary[f"min_{kind}_margin_cal"], "value")
        for kind in ("static", "flight", "powered_static", "powered_flight")
    ]
    for held, figure in margins:
        assert held["low_end"][figure] < held[figure]
        keys = list(held)
        assert keys.index("low_end") < keys.index(figure)
    single = example_rocket()
    assert single.margin()["low_end"] is None
    assert single.static_margin_cal() == single.margin()["margin_cal"]


def test_a_rocket_unstable_where_it_has_no_margin_is_flagged(repo, tmp_path):
    """Valetudo with no fins and a conical tail narrowing from 40.45 mm to 22 mm radius: hpr can
    give no static margin under power, but the pitching moment turns the rocket away from its
    path, and that raises the second unstable flag. The tail's wall is 0.3 mm, so its 22 mm end
    leaves the exhaust its 21.6 mm exit radius: a 2 mm wall would close over the nozzle, a design
    error (#1273)."""
    design = json.loads((repo / "validation/designs/rocketpy-valetudo.json").read_text())
    components = design["stages"][0]["components"]
    children = components[1]["children"]
    components[1]["children"] = [c for c in children if c["id"] != "fins-1"]
    assert len(components[1]["children"]) == len(children) - 1
    components.append(
        {
            "id": "tail-1",
            "name": "",
            "part": {
                "transition": {
                    "shape": {"kind": "conical"},
                    "clipped": False,
                    "length_m": 0.08,
                    "fore_radius_m": 0.04045,
                    "aft_radius_m": 0.022,
                    "wall": {"kind": "shell", "thickness_m": 0.0003},
                    "fore_shoulder": None,
                    "aft_shoulder": None,
                    "material": {
                        "name": "Fiberglass laminate (G10/FR-4)",
                        "density": {"kind": "bulk", "kg_m3": 1800.0},
                    },
                }
            },
        }
    )
    path = tmp_path / "narrow-tail.json"
    path.write_text(json.dumps(design))
    flight = hpr.Flight(hpr.Rocket.from_file(path), hpr.Environment(32.99, -106.97, 1400.0), 3.0)
    assert flight.summary["min_powered_static_margin_cal"] is None
    slope = flight.summary["max_powered_moment_slope_per_rad"]
    assert slope["value"] > 0.0
    [flag] = [f for f in flight.envelope_flags if f["flag"].startswith("unstable")]
    assert flag["flag"] == "unstable_without_margin"
    assert flag["value"] == slope["value"]
    assert flag["time_s"] == slope["time_s"]
    assert "its apogee is not a prediction" in flag["message"]

def test_a_subsonic_flight_meets_no_shape_drag_issue():
    # Only its fins' #858 and #69, which every fin set raises at any speed (M10.2b13), #18 and
    # #667, which every flight on hpr's drag raises (ADR-190, M10.2b14), #172, which every flight
    # with a margin raises (ADR-181), and #1019, which every flight raises (M10.2b14). Its
    # parachute raises #741 and #756, and its catalog motor #1264 (M10.2b24), and the parachute
    # #1038 too (M10.2b25), at any speed. It has no rail button or launch lug, so its rail-exit
    # speed is an upper bound (#1201, M10.2b18). Its 5 m/s wind turns it past 5° in its first
    # second off the rail (#1538, M10.2b31). The Earth turns in its flight, so the rotational
    # equations leave its rate out (#1521, M10.2b34). It leaves a tilted rail, so a built rocket's
    # center of gravity off its axis (#2134) and the rail's guide play (#2135) are left out, and
    # past Mach 0.4 its pitch damping reads low (#2137).
    warnings = example_flight(example_rocket()).issue_warnings
    assert [warning["issue"] for warning in warnings] == [
        858, 69, 18, 667, 741, 756, 1038, 1264, 172, 1538, 1201, 2134, 2135, 2137, 1521,
        1019,
    ]


def test_a_supersonic_ogive_nose_meets_its_drag_issues_by_number(repo):
    """The synthetic two-stage rocket, past Mach 1: its tangent-ogive nose and its conical
    interstage, a shoulder, meet #67; its two fin sets meet #70 past Mach 1, and #858 and #69 at
    any speed; base drag (#68), the whole drag faster than sound (#1513), friction
    (#18) and the base while a motor burns (#667) need no part, nor its motors' curves flown as
    measured at every air pressure (#1264). Its booster's fins fly behind its sustainer's
    (#730), and its sustainer's sit ahead of the stack's center of pressure (#1020). From Mach
    0.6 its flight margin may read high (#1290), and past Mach 0.8 more so
    (#1198), both after #172, which needs only a margin. Past the body's supersonic join's start
    its conical interstage is a flare the method flies (#680), and past Mach 1.4 the method's
    center of pressure may sit aft (#2139), naming the nose, whose tip is also near the angle a
    cone's flow turns sonic at as the join starts (#2140).
    Its rail buttons put its center of gravity off the axis (#219). Its interstage's fore
    shoulder reaches past the sustainer's aft centering ring (#1777), at any speed. Past the
    body's supersonic join's start its damping stations leave their centers of pressure (#106):
    with #219, an issue of the flight's path, whose sign depends on the case (ADR-201). A built
    rocket's center of gravity off its axis (#2134) holds on every flight off the rail, and the
    pitch damping (#2137) past Mach 0.4. Then #1521, the Earth's rate, which every flight where
    the Earth turns meets. Last, #1019, the top Mach number's, which every flight meets."""
    rocket = hpr.Rocket.from_file(
        repo / "validation/designs/synthetic-two-stage-75mm-54mm.json"
    )
    flight = hpr.Flight(rocket, hpr.Environment(32.99, -106.97, 1400.0), 1.5)
    warnings = flight.issue_warnings
    assert [warning["issue"] for warning in warnings] == [
        67, 68, 70, 858, 69, 1513, 18, 667, 1264, 730, 1020, 172, 1290, 1198, 680,
        2139, 2140, 219, 1777, 2134, 106, 2137, 1521, 1019,
    ]
    assert [warning["parts"] for warning in warnings] == [
        ["nose", "interstage"],
        [],
        ["sustainer-fins", "booster-fins"],
        ["sustainer-fins", "booster-fins"],
        ["sustainer-fins", "booster-fins"],
        [],
        [],
        [],
        [],
        ["sustainer-fins", "booster-fins"],
        ["sustainer-fins"],
        [],
        [],
        [],
        ["interstage"],
        ["nose"],
        ["nose"],
        [],
        ["interstage"],
        [],
        ["nose", "sustainer-airframe", "interstage"],
        [],
        [],
        [],
    ]
    for warning in warnings:
        assert warning["max_mach"] == flight.max_mach
        assert warning["url"].endswith(f"/issues/{warning['issue']}")
        assert f"issue #{warning['issue']}" in warning["message"]
        assert set(warning) == {
            "issue", "kind", "url", "max_mach", "time_s", "parts", "message"
        }
    assert [warning["kind"] for warning in warnings] == (
        ["drag"] * 8 + ["flight"] + ["stability"] * 8
        + ["flight", "stability", "flight", "flight", "flight", "flight", "flight"]
    )
    # Flown on a drag table of its own, the flight's drag isn't hpr's, so it meets none of the
    # drag issues, #18 among them; the normal force is still hpr's, so #730, #1020, #172, #1290,
    # #1198 and #680 stay, and so do the motor's #1264, the flight path's, the shoulder's, the
    # Earth's rate's and the top Mach number's, which no drag changes, as do the march's #2139
    # and #2140, the launch's #2134 and the pitch damping's #2137.
    table = hpr.DragTable([(0.0, 0.5), (3.0, 0.5)])
    tabled = hpr.Flight(
        rocket, hpr.Environment(32.99, -106.97, 1400.0), 1.5, drag_table=table
    )
    assert tabled.max_mach > 1.0
    assert [warning["issue"] for warning in tabled.issue_warnings] == [
        1264, 730, 1020, 172, 1290, 1198, 680, 2139, 2140, 219, 1777, 2134, 106, 2137, 1521, 1019
    ]


def test_a_motor_file_that_looks_wrong_warns(tmp_path):
    """What a `.eng` or `.rse` file's reader finds odd is raised as a `UserWarning` and kept in
    `warnings`, each naming its line, a second motor that can't be read among them; and a file with
    nothing odd raises none."""
    good = "X175 29 200 6-10 0.140 0.280 Acme\n 0.02 180\n 0.8 120\n 1.6 0\n"
    with warnings.catch_warnings():
        warnings.simplefilter("error")
        assert hpr.Motor.from_eng(good).warnings == []
    cut = good.replace(" 1.6 0\n", "")
    path = tmp_path / "cut.eng"
    path.write_text(cut.replace("0.8 120", "0.8 80"))
    for read in [
        lambda: hpr.Motor.from_file(path),
        lambda: hpr.Motor.from_eng(path.read_text()),
    ]:
        with pytest.warns(UserWarning) as raised:
            motor = read()
        assert motor.warnings == ["line 1: X175: the curve ends at 80 N, not zero"]
        assert [str(w.message) for w in raised] == motor.warnings
    rse = (
        "<engine code='X175' mfg='A' dia='29' len='200' initWt='280' propWt='140'><data>"
        "<eng-data t='0' f='0'/><eng-data t='0.1' f='210'/><eng-data t='1.4' f='70'/>"
        "</data></engine>"
    )
    with pytest.warns(UserWarning, match="the curve ends at 70 N, not zero"):
        assert len(hpr.Motor.from_rse(rse).warnings) == 1
    relit = rse.replace(
        "<eng-data t='1.4' f='70'/>",
        "<eng-data t='0.5' f='0'/><eng-data t='1.4' f='170'/><eng-data t='1.6' f='0'/>",
    )
    with pytest.warns(UserWarning, match="falls to zero thrust at 0.5 s and rises again"):
        assert len(hpr.Motor.from_rse(relit).warnings) == 1
    with pytest.warns(UserWarning, match="an entry was left out"):
        hpr.Motor.from_eng(good.replace(" 0.8 120\n", " 0.8 80\n; page 2\n 0.9 75\n"))


def test_a_catalog_motor_whose_file_fails_its_check_warns():
    """A catalog motor whose default curve file is more than 1% from ThrustCurve.org's figures
    still flies, with a `UserWarning` for each of its warnings, the texts `warnings` keeps (every
    one of C3.4T's files fails). H54's file passes, so it raises none."""
    with pytest.warns(UserWarning) as raised:
        motor = hpr.Motor.from_catalog("C3.4T", delay_s=3.0)
    assert motor.warnings
    assert [str(w.message) for w in raised] == motor.warnings
    assert motor.warnings[0].startswith("C3.4T's curve file ")
    assert "is more than 1% from ThrustCurve.org's figures for it: " in motor.warnings[0]
    with warnings.catch_warnings():
        warnings.simplefilter("error")
        h54 = hpr.Motor.from_catalog("H54")
    assert h54.warnings == []
    # G142's file passes its check but holds more than 5% less propellant than the record, and
    # its burnout mass is more than 5% from the record's burnout mass (#1233): two
    # warnings. F62T's draws those and its check's, each raised.
    for name, count in [("G142", 2), ("F62T", 3)]:
        with pytest.warns(UserWarning) as raised:
            motor = hpr.Motor.from_catalog(name)
        assert len(motor.warnings) == count, name
        assert [str(w.message) for w in raised] == motor.warnings, name
        assert "of propellant" in motor.warnings[-2], name
        assert "burnout mass" in motor.warnings[-1], name
        assert "from ThrustCurve.org's record of" in motor.warnings[-2], name
