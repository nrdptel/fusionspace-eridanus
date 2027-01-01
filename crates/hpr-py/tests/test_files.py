"""Motors and rockets read from files: the repository's public ones."""

import json
import math
import re
import struct
import subprocess
import warnings

import numpy as np
import pytest

from fusionspace import hpr

CURVES = "crates/hpr-motor/data/thrustcurve/curves"
CALISTO = "validation/designs/rocketpy-calisto-tests-motor-at-minus-1.373.json"
# A `.ork` whose one parachute opens at the motor's ejection charge.
LEVEL_1 = "validation/fixtures/ork/guides/level-1.ork"
# The pod flights' design with no pods, which `hpr sim`'s own tests change one value of.
PROBE = "validation/fixtures/ork/pod-flights/pods-none.ork"


def test_a_motor_from_an_eng_file(repo):
    path = repo / CURVES / "5f4294d20002e90000000724.eng"
    motor = hpr.Motor.from_file(path, delay_s=7.0)
    same = hpr.Motor.from_eng(path.read_text(encoding="utf-8"), delay_s=7.0)
    assert motor.designation == same.designation
    assert motor.delay_s == 7.0
    times_s, thrusts_n = motor.thrust_curve()
    assert times_s.shape == thrusts_n.shape
    assert np.all(np.diff(times_s) > 0)
    # The curve's impulse, by the trapezoidal rule from the curve's first point at zero thrust.
    trapezoid = getattr(np, "trapezoid", None) or np.trapz  # NumPy 2 renamed it
    impulse_ns = trapezoid(np.concatenate(([0.0], thrusts_n)), np.concatenate(([0.0], times_s)))
    assert motor.total_impulse_ns == pytest.approx(impulse_ns, rel=1e-12)


def test_a_motor_from_an_rse_file(repo):
    path = repo / CURVES / "5f923edb1bca5800041716ab.rse"
    motor = hpr.Motor.from_file(path)
    assert motor.designation == hpr.Motor.from_rse(path.read_text(encoding="utf-8")).designation
    assert motor.delay_s is None
    assert motor.propellant_mass_kg > 0.0


def test_a_motor_file_of_another_kind_is_refused(repo):
    with pytest.raises(hpr.HprError, match="a motor file is"):
        hpr.Motor.from_file(repo / CALISTO)


def test_a_rocket_from_its_json(repo):
    rocket = hpr.Rocket.from_file(repo / CALISTO)
    assert rocket.configuration == "example"
    assert rocket.name.startswith("RocketPy example")
    environment = hpr.Environment(32.990254, -106.974998, 1400.0)
    flight = hpr.Flight(rocket, environment, 5.2, inclination_deg=85.0)
    assert flight.apogee_m > 2000.0
    assert flight.landing is not None


def test_a_design_read_back_flies_the_same(repo, tmp_path):
    rocket = hpr.Rocket.from_file(repo / CALISTO)
    copy = tmp_path / "calisto.json"
    copy.write_text(rocket.design_json(), encoding="utf-8")
    environment = hpr.Environment(32.990254, -106.974998, 1400.0)
    first = hpr.Flight(rocket, environment, 5.2)
    second = hpr.Flight(hpr.Rocket.from_file(copy, "example"), environment, 5.2)
    assert first.to_json() == second.to_json()


def level_1_with(repo, tmp_path, event):
    """The level 1 design, its parachute deployed at `event`."""
    text = (repo / LEVEL_1).read_text(encoding="utf-8")
    assert text.count("<deployevent>ejection</deployevent>") == 1
    path = tmp_path / "level-1.ork"
    path.write_text(
        text.replace("<deployevent>ejection</deployevent>", f"<deployevent>{event}</deployevent>"),
        encoding="utf-8",
    )
    return path


def test_a_files_parachute_flies_with_recovery(repo):
    site = hpr.Environment(0.0, 0.0, 0.0)
    unslowed = hpr.Rocket.from_file(repo / LEVEL_1)
    assert any("recovery=True flies them" in note for note in unslowed.notes)
    slowed = hpr.Rocket.from_file(repo / LEVEL_1, recovery=True)
    assert not any("recovery device" in note for note in slowed.notes)
    falls, descends = hpr.Flight(unslowed, site, 1.5), hpr.Flight(slowed, site, 1.5)
    # `hpr sim` lands it at 4.4 m/s under `Parachute`, opened at the charge, 11.92 s.
    assert descends.landing["descent_rate_m_s"] == pytest.approx(4.4, abs=0.05)
    # With nothing open it settles tail first, 144° off its path, and glides down at 10.3 m/s.
    # The small-angle rule had it fall nose first at 70.8 m/s. No measurement says which is right, and
    # the slow one flatters (ADR-494), so the flight warns that its landing is not a prediction.
    assert not [event for event in falls.events if event["kind"] == "deployment"]
    assert falls.landing["descent_rate_m_s"] == pytest.approx(10.3, abs=0.05)
    # It glides, so it hits faster than it comes down, and far from the pad in still air.
    assert falls.landing["ground_hit_speed_m_s"] == pytest.approx(16.4, abs=0.05)
    assert falls.landing["distance_m"] == pytest.approx(1242.0, abs=5.0)
    assert any("on its airframe alone" in note for note in falls.notes)
    assert falls["angle_of_attack_rad"][-2] == pytest.approx(math.radians(144.5), abs=0.01)
    (deployment,) = [event for event in descends.events if event["kind"] == "deployment"]
    assert deployment["time_s"] == pytest.approx(11.92, abs=0.005)
    # The file's parachute is parachute 0, so one added after it can be released by it.
    slowed.add_parachute("main", cd_s_m2=2.0, trigger="altitude", altitude_m=300.0, released_by=0)
    assert hpr.Flight(slowed, site, 1.5).landing is not None


def test_an_ork_nozzle_exit_warns_that_its_test_stand_is_assumed(repo, tmp_path):
    # #2073: a `.ork` motor that states a nozzle exit flies its thrust corrected from a test
    # stand taken to be at sea level, as OpenRocket does. Its flight says so, and that the
    # rail-exit speed then reads high; with no exit the curve flies as measured (#1264).
    text = (repo / LEVEL_1).read_text(encoding="utf-8")
    assert text.count("</delay>") == 2
    path = tmp_path / "level-1-nozzle.ork"
    path.write_text(
        text.replace("</delay>", "</delay><nozzleexitdiameter>0.0123</nozzleexitdiameter>"),
        encoding="utf-8",
    )
    site = hpr.Environment(0.0, 0.0, 0.0)

    def numbers(flight):
        return [warning["issue"] for warning in flight.issue_warnings]

    plain = hpr.Flight(hpr.Rocket.from_file(repo / LEVEL_1), site, 1.5)
    assert 1264 in numbers(plain) and 2073 not in numbers(plain)
    nozzle = hpr.Flight(hpr.Rocket.from_file(path), site, 1.5)
    assert 1264 not in numbers(nozzle)
    (warning,) = [w for w in nozzle.issue_warnings if w["issue"] == 2073]
    assert warning["kind"] == "flight"
    assert "taken to be standard sea level's, 101.3 kPa (14.7 psi)" in warning["message"]
    assert "So the rail-exit speed reads high, the side that flatters." in warning["message"]


def test_the_design_checks_and_file_notes_warn_as_hpr_sim_does(repo, tmp_path, hpr_cli):
    # #1239: a step in the outline, between the nose and the tube, which the design checks find.
    # `hpr sim` warns of it; `from_file` keeps it in `notes` and raises it, in the same words.
    text = (repo / PROBE).read_text(encoding="utf-8")
    assert text.count("<aftradius>0.03</aftradius>") == 1
    stepped = tmp_path / "stepped.ork"
    stepped.write_text(
        text.replace("<aftradius>0.03</aftradius>", "<aftradius>0.029</aftradius>"), encoding="utf-8"
    )
    printed = json.loads(
        subprocess.run(
            [str(hpr_cli), "sim", "--no-spread", str(stepped), "--offline", "--json"],
            capture_output=True, check=True, text=True,
        ).stdout
    )
    checked = [w["message"] for w in printed["warnings"] if w["at"] == "design checks"]
    assert checked == ["`Nose` ends 29.0 mm in radius where `Tube` begins 30.0 mm: a step in the body's outline"]
    with pytest.warns(UserWarning) as raised:
        rocket = hpr.Rocket.from_file(stepped)
    assert [n for n in rocket.notes if n.startswith("design checks: ")] == ["design checks: " + checked[0]]
    assert [str(warning.message) for warning in raised] == rocket.notes
    # The file's own notes are raised too: here, its recovery devices, which aren't flown.
    with pytest.warns(UserWarning, match="recovery=True flies them"):
        hpr.Rocket.from_file(repo / LEVEL_1)
    # Unstepped, the checks find nothing, and the reader's own notes are the ones raised.
    with pytest.warns(UserWarning) as raised:
        plain = hpr.Rocket.from_file(repo / PROBE)
    assert not any(note.startswith("design checks: ") for note in plain.notes)
    assert [str(warning.message) for warning in raised] == plain.notes


def test_a_parachute_set_above_the_apogee_is_noted(repo, tmp_path, hpr_cli):
    # #1239: an altitude trigger above the apogee opens the parachute at the apogee, and the
    # flight says so, as `hpr sim` does. One below the apogee opens on the way down, unnoted.
    site = hpr.Environment(0.0, 0.0, 0.0)
    high = hpr.Rocket.from_file(repo / LEVEL_1)
    high.add_parachute("main", cd_s_m2=0.5, trigger="altitude", altitude_m=5000.0)
    with pytest.warns(UserWarning) as raised:
        flight = hpr.Flight(high, site, 1.5)
    (note,) = flight.notes
    assert [str(warning.message) for warning in raised] == [note]
    assert note.startswith(
        "`main` is set to open 5000 m above the site, above the apogee, so it opened at apogee. "
        "An Altus Metrum altimeter fires its main 2 s after"
    )
    # The file's own parachute, set as high, gets `hpr sim`'s note word for word, less its feet.
    text = (repo / LEVEL_1).read_text(encoding="utf-8")
    event = "<deployevent>ejection</deployevent>"
    assert text.count(event) == 1
    filed = tmp_path / "level-1-high.ork"
    filed.write_text(
        text.replace(event, "<deployevent>altitude</deployevent><deployaltitude>5000</deployaltitude>"),
        encoding="utf-8",
    )
    printed = json.loads(
        subprocess.run(
            [str(hpr_cli), "sim", "--no-spread", str(filed), "--offline", "--json"],
            capture_output=True, check=True, text=True,
        ).stdout
    )
    (said,) = [n for n in printed["notes"] if "above the apogee" in n]
    with pytest.warns(UserWarning):
        (note,) = hpr.Flight(hpr.Rocket.from_file(filed, recovery=True), site, 1.5).notes
    assert note == re.sub(r" \(\d+ ft\)", "", said)
    assert "OpenRocket's flight of such a file never opens it." in note
    (deployment,) = [event for event in flight.events if event["kind"] == "deployment"]
    assert deployment["time_s"] == pytest.approx(flight.apogee_time_s, abs=0.01)
    low = hpr.Rocket.from_file(repo / LEVEL_1, recovery=True)
    low.add_parachute("main", cd_s_m2=0.5, trigger="altitude", altitude_m=100.0)
    with warnings.catch_warnings():
        warnings.simplefilter("error")
        assert hpr.Flight(low, site, 1.5).notes == []


def test_a_landing_no_parachute_braked_is_noted(repo):
    # The aerodynamics don't hold for a rocket falling on its airframe alone, so where and how fast
    # it lands is not a prediction. Python gave those numbers with no word, where `hpr sim` marks
    # them. Here a main alone opens at 100 m, long after apogee, and then nothing opens.
    site = hpr.Environment(0.0, 0.0, 0.0)
    late = hpr.Rocket.from_file(repo / LEVEL_1)
    late.add_parachute("main", cd_s_m2=0.5, trigger="altitude", altitude_m=100.0)
    with pytest.warns(UserWarning) as raised:
        flight = hpr.Flight(late, site, 1.5)
    (note,) = flight.notes
    assert [str(warning.message) for warning in raised] == [note]
    (opened,) = [event["time_s"] for event in flight.events if event["kind"] == "deployment"]
    fell_s = opened - flight.apogee_time_s
    assert fell_s > 5.0
    assert note.startswith(f"the rocket fell {fell_s:.1f} s from apogee before `main` opened. ")
    # The fall is tail first and slow, so the main opens at a speed that can read far too low, and
    # the note says so (ADR-494).
    assert note.endswith("That speed can read far too slow")
    opening = flight.summary["max_deployment_airspeed_m_s"]
    assert opening["time_s"] == opened and opening["value"] == pytest.approx(16.5, abs=0.05)
    with pytest.warns(UserWarning, match="not a prediction"):
        bare = hpr.Flight(hpr.Rocket.from_file(repo / LEVEL_1), site, 1.5)
    (note,) = bare.notes
    assert note.startswith("no recovery device opened, so the rocket falls from apogee on its ")
    # The file's own parachute opens at its motor's charge, 0.5 s after the apogee.
    braked = hpr.Rocket.from_file(repo / LEVEL_1, recovery=True)
    with warnings.catch_warnings():
        warnings.simplefilter("error")
        assert hpr.Flight(braked, site, 1.5).notes == []


def test_the_design_checks_look_at_the_configuration_flown_alone(repo, tmp_path):
    # #1239: as `hpr sim` sets the other configurations aside, a warning found on another
    # configuration isn't this flight's. Calisto's JSON gains a second configuration whose motor,
    # 0.9 m long, runs past its mount's forward end; Python names it by its id.
    design = json.loads((repo / CALISTO).read_text(encoding="utf-8"))
    (example,) = design["configurations"]
    long = json.loads(json.dumps(example))
    long["id"], long["name"] = "long", "a case too long"
    long["motors"][0]["length_m"] = 0.9
    design["configurations"].append(long)
    path = tmp_path / "calisto-two.json"
    path.write_text(json.dumps(design), encoding="utf-8")
    with warnings.catch_warnings():
        warnings.simplefilter("error")
        flown = hpr.Rocket.from_file(path, "example")
    assert not any(note.startswith("design checks: ") for note in flown.notes)
    with pytest.warns(UserWarning) as raised:
        other = hpr.Rocket.from_file(path, "long")
    (checked,) = [note for note in other.notes if note.startswith("design checks: ")]
    assert "past the mount's forward end (configuration long). " in checked
    assert [str(warning.message) for warning in raised] == other.notes


def test_a_files_parachute_that_never_opens_is_named(repo, tmp_path):
    rocket = hpr.Rocket.from_file(level_1_with(repo, tmp_path, "never"), recovery=True)
    assert "`Parachute` never opens: the file sets it to never" in rocket.notes


def test_a_files_recovery_hpr_cant_fly_is_refused(repo, tmp_path):
    with pytest.raises(hpr.HprError, match="recovery can't be flown"):
        hpr.Rocket.from_file(level_1_with(repo, tmp_path, "somewhen"), recovery=True)


# A main for the level 1 design, beside its parachute at the charge: opened half a second after
# it falls past 150 m, on OpenRocket's own drag coefficient, and never in the second configuration.
MAIN = """<parachute>
                <name>Main</name>
                <id>6a1d0000-0000-4000-8000-0000000000f1</id>
                <axialoffset method="top">0.25</axialoffset>
                <packedlength>0.08</packedlength>
                <packedradius>0.03</packedradius>
                <cd>auto</cd>
                <material type="surface" density="0.067">Ripstop nylon</material>
                <deployevent>altitude</deployevent>
                <deployaltitude>150.0</deployaltitude>
                <deploydelay>0.5</deploydelay>
                <deploymentconfiguration configid="6a1d0000-0000-4000-8000-0000000000c2">
                  <deployevent>never</deployevent>
                </deploymentconfiguration>
                <diameter>1.5</diameter>
                <linecount>8</linecount>
                <linelength>1.2</linelength>
                <linematerial type="line" density="0.0025">Tubular nylon</linematerial>
              </parachute>
              """
SECOND = "6a1d0000-0000-4000-8000-0000000000c2"


def level_1_with_a_main(repo, tmp_path):
    """The level 1 design with `MAIN` after its parachute."""
    text = (repo / LEVEL_1).read_text(encoding="utf-8")
    assert text.count("</parachute>") == 1
    path = tmp_path / "level-1-main.ork"
    path.write_text(text.replace("<masscomponent>", MAIN + "<masscomponent>", 1), encoding="utf-8")
    return path


def two_stage_with_chutes(repo, tmp_path):
    """The two-stage example with a parachute in each stage, the sustainer's at its charge and the
    booster's at apogee, and a booster that never separates: one stack, so `Rocket.from_file`
    flies it."""
    text = two_stage_ork(repo, tmp_path).read_text(encoding="utf-8")
    chute = (
        "<parachute><name>{name} chute</name><id>{name}-chute</id>"
        '<axialoffset method="top">0.02</axialoffset><packedlength>0.05</packedlength>'
        '<packedradius>0.014</packedradius><cd>auto</cd>'
        '<material type="surface" density="0.067">Ripstop nylon</material>'
        "<deployevent>{event}</deployevent><deploydelay>0.0</deploydelay>"
        "<diameter>0.45</diameter><linecount>6</linecount><linelength>0.4</linelength>"
        '<linematerial type="line" density="0.0025">Tubular nylon</linematerial></parachute>'
    )
    for name, event in (("Sustainer", "ejection"), ("Booster", "apogee")):
        fins = f"<subcomponents><trapezoidfinset><name>{name} fins</name>"
        assert text.count(fins) == 1
        placed = chute.format(name=name, event=event) + "<trapezoidfinset>"
        text = text.replace(fins, fins.replace("<trapezoidfinset>", placed))
    separates = "<separationevent>burnout</separationevent>"
    assert text.count(separates) == 1
    text = text.replace(separates, "<separationevent>never</separationevent>")
    path = tmp_path / "two-stage-chutes.ork"
    path.write_text(text, encoding="utf-8")
    return path


# The flight both sides fly: a site, a wind and a rail leaning off vertical, so the flight drifts.
SITE = (32.990254, -106.974998, 1400.0)
WIND = {"wind_speed_m_s": 4.0, "wind_from_deg": 250.0}
RAIL = {"rail_length_m": 1.5, "inclination_deg": 85.0, "heading_deg": 30.0}
# `hpr sim`'s recording interval when `--interval` isn't given, s.
INTERVAL_S = 0.01


def bits(value):
    return struct.pack("<d", value)


def same_bits(printed, flown, what):
    """`printed`, read from JSON, and `flown` agree in every key and every float's bits."""
    if isinstance(flown, dict):
        assert isinstance(printed, dict) and printed.keys() == flown.keys(), what
        for key in flown:
            same_bits(printed[key], flown[key], f"{what}.{key}")
    elif isinstance(flown, list):
        assert isinstance(printed, list) and len(printed) == len(flown), what
        for index, (one, other) in enumerate(zip(printed, flown)):
            same_bits(one, other, f"{what}[{index}]")
    elif isinstance(flown, float):
        assert isinstance(printed, (int, float)), what
        assert bits(float(printed)) == bits(flown), f"{what}: {printed!r} != {flown!r}"
    else:
        assert printed == flown, what


def hpr_sim(cli, design, configuration, csv_path):
    """`hpr sim` on `design` in `configuration`, flown as `Flight` flies it below, its recording
    exported to `csv_path`; its JSON output."""
    latitude, longitude, elevation = SITE
    command = [
        str(cli),
        "sim",
        # The flight is compared, not the apogee's ranges and their 1000 flights.
        "--no-spread",
        str(design),
        "--offline",
        "--json",
        f"--latitude={latitude!r}",
        f"--longitude={longitude!r}",
        f"--elevation={elevation!r}",
        f"--wind={WIND['wind_speed_m_s']!r}",
        f"--wind-from={WIND['wind_from_deg']!r}",
        f"--rail-length={RAIL['rail_length_m']!r}",
        f"--inclination={RAIL['inclination_deg']!r}",
        f"--heading={RAIL['heading_deg']!r}",
        f"--interval={INTERVAL_S!r}",
        f"--export={csv_path}",
    ]
    if configuration is not None:
        command.append(f"--config={configuration}")
    done = subprocess.run(command, capture_output=True, text=True, check=False)
    assert done.returncode == 0, done.stdout + done.stderr
    return json.loads(done.stdout)


# Each case: the design, the configuration named (None for the file's default) and the devices
# that open in it, in the file's order. The level 1 design's main opens only in the first
# configuration; the two-stage design's chutes sit in different stages.
CASES = {
    "level-1-default": (level_1_with_a_main, None, ["Parachute", "Main"]),
    "level-1-second": (level_1_with_a_main, SECOND, ["Parachute"]),
    "two-stage": (two_stage_with_chutes, None, ["Sustainer chute", "Booster chute"]),
}


@pytest.mark.parametrize("case", list(CASES))
def test_a_files_recovery_flies_as_hpr_sim_flies_it_bit_for_bit(
    repo, tmp_path, hpr_cli, case, csv_header
):
    # Issue #308: `recovery=True` maps the configuration's devices as `hpr sim` does, so the
    # same file flown from the same site is the same flight, to the last bit of every number.
    make, configuration, opened = CASES[case]
    design = make(repo, tmp_path)
    exported = tmp_path / "flight.csv"
    printed = hpr_sim(hpr_cli, design, configuration, exported)
    rocket = hpr.Rocket.from_file(design, configuration, recovery=True)
    assert rocket.configuration == printed["design"]["configuration"]
    flight = hpr.Flight(rocket, hpr.Environment(*SITE, **WIND), interval_s=INTERVAL_S, **RAIL)

    # The devices: those that open, in the file's order, each at the moment the command's did;
    # one that never does is named in the same words.
    devices = printed["recovery"]
    assert [d["name"] for d in devices if d["opened_s"] is not None] == opened
    assert not any(d["added"] for d in devices)
    deployed = {e["index"]: e["time_s"] for e in flight.events if e["kind"] == "deployment"}
    assert sorted(deployed) == [i for i, d in enumerate(devices) if d["opened_s"] is not None]
    for index, time_s in deployed.items():
        assert bits(time_s) == bits(devices[index]["opened_s"]), devices[index]["name"]
    never = [note for note in printed["notes"] if "never opens" in note]
    assert [note for note in rocket.notes if "never opens" in note] == never
    assert bool(never) == (case == "level-1-second")

    # The events, each at the same time, height and vertical velocity.
    assert [(e["kind"], e["index"]) for e in printed["events"]] == [
        (e["kind"], e["index"]) for e in flight.events
    ]
    for one, other in zip(printed["events"], flight.events):
        sample = other["sample"]
        for key, value in (
            ("time_s", other["time_s"]),
            ("height_above_ground_m", sample["height_above_ground_m"]),
            ("vertical_velocity_m_s", sample["cg_velocity_enu_m_s"][2]),
        ):
            assert bits(one[key]) == bits(value), (other["kind"], key)

    # The apogee and the landing, every field.
    summary = flight.summary
    for key in ("apogee", "landing", "body_landings"):
        same_bits(printed["summary"][key], summary[key], key)

    # The recording, every cell of every row.
    with open(exported, newline="", encoding="utf-8") as file:
        header, *rows = [line.split(",") for line in file.read().splitlines()]
    assert [csv_header(name) for name in flight.columns] == header
    for index, name in enumerate(flight.columns):
        values = flight[name]
        assert len(values) == len(rows), name
        for value, row in zip(values, rows):
            assert bits(float(row[index])) == bits(value), name


def test_a_rocket_json_has_no_recovery_to_fly(repo):
    rocket = hpr.Rocket.from_file(repo / CALISTO, recovery=True)
    assert "a rocket's JSON stores no recovery device, so none of the file's flies" in rocket.notes


def test_an_hpr_document_of_an_older_version(repo):
    # A version 0.1 document, migrated as it is read, whose motor carries its own curve.
    rocket = hpr.Rocket.from_file(repo / "crates/hpr-format/fixtures/embedded-curve-0.1.hpr")
    flight = hpr.Flight(rocket, hpr.Environment(0.0, 0.0, 0.0), 1.0)
    assert flight.apogee_m > 0.0


def test_an_ork_configuration_that_does_not_fly_says_why(repo):
    # The probe's invented motor has no thrust curve in the file or in hpr's catalog.
    with pytest.raises(hpr.HprError, match="doesn't fly as written: .*thrust curve"):
        hpr.Rocket.from_file(repo / "validation/fixtures/ork/guides/no-curve.ork")


def two_stage_ork(repo, tmp_path):
    """The made-up two-stage `.ork` the Rust example `ork_two_stage` holds inline."""
    example = (repo / "crates/hpr/examples/ork_two_stage.rs").read_text(encoding="utf-8")
    (document,) = re.findall(r'const ORK: &str = r#"(.*?)"#;', example, re.DOTALL)
    path = tmp_path / "two-stage.ork"
    path.write_text(document, encoding="utf-8")
    return path


def test_a_powered_separation_is_refused(repo, tmp_path):
    # hpr sim refuses it too: flown whole, the booster would ride to the ground with the
    # sustainer lit on it.
    with pytest.raises(hpr.HprError, match="separates, and stage 1 drops away at 3.450 s"):
        hpr.Rocket.from_file(two_stage_ork(repo, tmp_path))


def test_a_rocket_json_with_a_motor_lit_at_a_separation_is_refused(repo, tmp_path, hpr_cli):
    # #1238: the two-stage test design with its sustainer's I175 lit 0.5 s after the stages come
    # apart, in the form the staging page's ignition table gives. The Python package flies a
    # stack whole, so that motor would never light and the apogee would read low, the side that
    # flatters a waiver. `hpr sim` refuses the same file; so does `from_file`, naming the motor.
    source = repo / "validation/designs/synthetic-two-stage-75mm-54mm.json"
    design = json.loads(source.read_text(encoding="utf-8"))
    (configuration,) = design["configurations"]
    (sustainer,) = [m for m in configuration["motors"] if m["mount"] == "sustainer-motor-mount"]
    assert "ignition" not in sustainer  # lit at launch as the file stands
    sustainer["ignition"] = {"separation": {"delay_s": 0.5}}
    staged = tmp_path / "two-stage-separation.json"
    staged.write_text(json.dumps(design), encoding="utf-8")
    message = (
        "two-stage-separation.json, configuration j760-i175 lights 411I175-14A at its stage's "
        "separation, which the Python package doesn't fly yet"
    )
    with pytest.raises(hpr.HprError, match=re.escape(message)):
        hpr.Rocket.from_file(staged, "j760-i175")
    # Left to the file's only configuration, the same.
    with pytest.raises(hpr.HprError, match=re.escape(message)):
        hpr.Rocket.from_file(staged)
    # `hpr sim` refuses the same file, with the same first clause but for who doesn't fly it. It
    # names the configuration by its name, where Python names it by the id a caller passes.
    command = [str(hpr_cli), "sim", str(staged), "--offline"]
    done = subprocess.run(command, capture_output=True, text=True, check=False)
    assert done.returncode != 0, done.stdout
    ours = "lights 411I175-14A at its stage's separation, which the Python package doesn't fly yet"
    assert ours in message
    assert ours.replace("the Python package", "hpr sim") in done.stderr, done.stderr
    # A separation delay of zero is still a motor lit by the separation.
    sustainer["ignition"] = {"separation": {"delay_s": 0.0}}
    staged.write_text(json.dumps(design), encoding="utf-8")
    with pytest.raises(hpr.HprError, match=re.escape(message)):
        hpr.Rocket.from_file(staged)
    # As the file stands, every motor lit at launch, it still flies as one stack, with the note.
    whole = hpr.Rocket.from_file(source)
    assert any("the stages fly as one stack" in note for note in whole.notes)
    # A motor lit by another's burnout lights on the whole stack: flown, and the note says so.
    sustainer["ignition"] = {"burnout": {"mount": "booster-motor-mount", "delay_s": 0.5}}
    staged.write_text(json.dumps(design), encoding="utf-8")
    chained = hpr.Rocket.from_file(staged)
    assert any("lit by another's burnout lights on the whole stack" in n for n in chained.notes)
    # An HPR design holds the rocket's configurations too. One edited to light its motor at a
    # separation is refused the same way, though the design has one stage and nothing to drop.
    source = repo / "crates/hpr-format/fixtures/embedded-curve-0.1.hpr"
    document = json.loads(source.read_text(encoding="utf-8"))
    (configuration,) = document["rocket"]["configurations"]
    (motor,) = configuration["motors"]
    assert "ignition" not in motor
    assert hpr.Rocket.from_file(source).configuration == configuration["id"]
    motor["ignition"] = {"separation": {"delay_s": 0.5}}
    edited = tmp_path / "edited.hpr"
    edited.write_text(json.dumps(document), encoding="utf-8")
    refusal = (
        f"edited.hpr, configuration {configuration['id']} lights {motor['designation']} at its "
        "stage's separation, which the Python package doesn't fly yet"
    )
    with pytest.raises(hpr.HprError, match=re.escape(refusal)):
        hpr.Rocket.from_file(edited)
    done = subprocess.run(
        [str(hpr_cli), "sim", str(edited), "--offline"], capture_output=True, text=True, check=False
    )
    assert done.returncode != 0, done.stdout
    theirs = f"lights {motor['designation']} at its stage's separation, which hpr sim doesn't fly"
    assert theirs in done.stderr, done.stderr
    # The message says what to do from Python.
    with pytest.raises(hpr.HprError, match="Pass configuration= for a configuration"):
        hpr.Rocket.from_file(edited)


def test_an_ork_configuration_that_is_not_there(repo, tmp_path):
    with pytest.raises(hpr.HprError, match="no motor configuration `nope`; its configurations"):
        hpr.Rocket.from_file(two_stage_ork(repo, tmp_path), "nope")


def test_a_configuration_that_isnt_there(repo):
    with pytest.raises(hpr.HprError, match="no configuration `nope`"):
        hpr.Rocket.from_file(repo / CALISTO, "nope")


def test_a_file_that_isnt_there(tmp_path):
    with pytest.raises(hpr.HprError, match="missing.hpr"):
        hpr.Rocket.from_file(tmp_path / "missing.hpr")
