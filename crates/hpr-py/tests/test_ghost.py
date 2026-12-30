"""`FlightLog.ghost`: a log's path as a ghost file holds it, and a rocket's simulated flight beside
it, the same numbers `hpr analyze --ghost` writes (#1091)."""

import json
import subprocess

import pytest

from fusionspace import hpr

LEVEL_1 = "validation/fixtures/ork/guides/level-1.ork"
# Invented, from HPR Sim's own flight of that design in a 3 m/s wind from 250 degrees
# (`validation/fixtures/logs/ghost/make_simulated.py`).
TRACKED = "validation/fixtures/logs/ghost/level-1-tracked.csv"
LATE = "validation/fixtures/logs/ghost/level-1-late.csv"
RAIL_M = 3.0
WIND = {"wind_speed_m_s": 3.0, "wind_from_deg": 250.0}


def hpr_ghost(cli, log, out, *options):
    """The JSON ghost file `hpr analyze --ghost` writes of `log`."""
    command = [str(cli), "analyze", str(log), "--json", "--ghost", str(out), *options]
    done = subprocess.run(command, capture_output=True, text=True, check=False)
    assert done.returncode == 0, done.stdout + done.stderr
    document = json.loads(out.read_text())
    del document["tool"]
    return document


def test_a_logs_own_ghost_is_the_one_hpr_analyze_writes(repo, hpr_cli, tmp_path):
    log = hpr.FlightLog.read(repo / TRACKED)
    ghost = log.ghost(name="level-1-tracked.csv")
    assert ghost.issue_warnings == []
    assert ghost.to_dict() == hpr_ghost(hpr_cli, repo / TRACKED, tmp_path / "g.json")
    [track] = ghost.to_dict()["tracks"]
    assert track["simulated"] is None
    assert track["attitude_wxyz"] is None
    assert repr(ghost) == "Ghost(level-1-tracked.csv)"


def test_a_simulated_flight_goes_beside_its_log(repo, hpr_cli, tmp_path):
    log = hpr.FlightLog.read(repo / TRACKED)
    pad = log.ghost().to_dict()["pad"]
    rocket = hpr.Rocket.from_file(repo / LEVEL_1, recovery=True)
    # Where the command line flies it from: the pad the log's fixes give. An Environment always has a
    # height, so the command is given it too: without one its file says that sea level was assumed.
    site = hpr.Environment(pad["latitude_deg"], pad["longitude_deg"], 0.0, **WIND)
    ghost = log.ghost(rocket, site, RAIL_M, name="level-1-tracked.csv")
    printed = hpr_ghost(
        hpr_cli,
        repo / TRACKED,
        tmp_path / "g.json",
        f"--design={repo / LEVEL_1}",
        "--wind=3",
        "--wind-from=250",
        f"--rail-length={RAIL_M!r}",
        "--elevation=0",
    )
    mine = ghost.to_dict()
    assert json.loads(ghost.to_json()) == mine
    assert mine["pad"] == printed["pad"]
    assert mine["tracks"][0] == printed["tracks"][0]
    track, theirs = mine["tracks"][1], printed["tracks"][1]
    # The rocket is named by its design and not its file; every number is the same.
    assert track["name"] == f"{rocket.name} (simulated)"
    assert theirs["name"] == "level-1.ork (simulated)"
    for key in track:
        if key not in ("name", "simulated"):
            assert track[key] == theirs[key], key
    simulated = track["simulated"]
    for key in ("beside", "clock_from", "clock_bound_s", "assumed"):
        assert simulated[key] == theirs["simulated"][key], key
    assert simulated["assumed"] == []
    assert simulated["clock_from"] == "liftoff"
    assert "off a 3.00 m rail at 90.0°" in simulated["flown_in"]
    # The known issues are those of the same flight flown on its own.
    flown = hpr.Flight(rocket, site, RAIL_M)
    assert ghost.issue_warnings == flown.issue_warnings
    assert len(ghost.issue_warnings) > 0

    # Each drawing marks it.
    scene = json.loads(ghost.to_czml())
    assert [p["properties"]["simulated"] for p in scene[1:]] == [False, True]
    model = json.loads(ghost.to_gltf())
    assert [n["extras"]["simulated"] for n in model["nodes"]] == [False, False, True, True]


def test_what_is_assumed_is_said(repo):
    # No liftoff and no position: the climb lines the clocks up, and the pad is the site.
    log = hpr.FlightLog.read(repo / LATE)
    rocket = hpr.Rocket.from_file(repo / LEVEL_1, recovery=True)
    site = hpr.Environment(39.39, -8.29, 0.0, **WIND)
    ghost = log.ghost(rocket, site, RAIL_M).to_dict()
    assert ghost["pad"]["from"] == "launch_site"
    simulated = ghost["tracks"][1]["simulated"]
    assert (simulated["clock_from"], simulated["clock_bound_s"]) == ("climb", None)
    # The design file's configuration has no name, so its motor names it, not its id.
    assert simulated["design"] == "Level 1 guide rocket, configuration [H170M]"
    clock, place = simulated["assumed"]
    assert clock.startswith("flight log has no liftoff to read")
    assert "No log holds a position" in place
    # A pad stated is taken, with a height or without.
    stated = log.ghost(rocket, site, RAIL_M, pad=(39.39, -8.29, 120.0)).to_dict()["pad"]
    assert (stated["from"], stated["height_m"]) == ("stated", 120.0)
    assert log.ghost(pad=(39.39, -8.29)).to_dict()["pad"]["height_m"] is None


def test_the_height_is_read_as_the_logs_sensor_reads_it(repo):
    log = hpr.FlightLog.read(repo / TRACKED)
    rocket = hpr.Rocket.from_file(repo / LEVEL_1, recovery=True)
    hot = hpr.Environment(39.39, -8.29, 0.0, temperature_c=35.0)

    def top(**options):
        track = log.ghost(rocket, hot, RAIL_M, **options).to_dict()["tracks"][1]
        return max(track["up_m"]), track["up_from"]

    read, climbed = top(), top(height_reads="height_climbed")
    assert (read[1], climbed[1]) == ("simulated_barometer", "simulated_height")
    assert top(height_reads="barometer") == read
    # A barometer reads each height in the ratio of the standard's temperature to the day's.
    assert read[0] / climbed[0] == pytest.approx(288.15 / 308.15, rel=1e-3)


def test_what_cant_be_laid_is_refused(repo):
    log = hpr.FlightLog.read(repo / TRACKED)
    rocket = hpr.Rocket.from_file(repo / LEVEL_1, recovery=True)
    site = hpr.Environment(39.39, -8.29, 0.0)
    for given in [(rocket,), (rocket, site), (None, site, RAIL_M)]:
        with pytest.raises(hpr.HprError, match="needs a rocket, an environment and rail_length_m"):
            log.ghost(*given)
    with pytest.raises(hpr.HprError, match="height_reads"):
        log.ghost(rocket, site, RAIL_M, height_reads="gps")
    # A launch's options with no rocket to launch are refused, as the command refuses them.
    for given in [
        {"inclination_deg": 80.0},
        {"heading_deg": 90.0},
        {"tip_off": False},
        {"height_reads": "barometer"},
    ]:
        with pytest.raises(hpr.HprError, match="give a rocket"):
            log.ghost(**given)
    for pad in [(39.39,), (39.39, -8.29, 1.0, 2.0)]:
        with pytest.raises(hpr.HprError, match="two or three"):
            log.ghost(pad=pad)
    with pytest.raises(hpr.HprError, match="latitude"):
        log.ghost(pad=(100.0, 0.0))
    with pytest.raises(hpr.HprError):
        log.ghost(rocket, site, RAIL_M, inclination_deg=0.0)

    # A wind function's own exception comes through.
    def broken(height_m):
        raise RuntimeError("no wind")

    with pytest.raises(RuntimeError, match="no wind"):
        log.ghost(rocket, hpr.Environment(39.39, -8.29, 0.0, wind=broken), RAIL_M)
