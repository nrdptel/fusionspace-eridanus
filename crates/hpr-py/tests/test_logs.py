"""`FlightLog`: a flight log read by its format's own reader, a column mapping or a record layout,
the same record as `hpr analyze --record` prints, channel by channel (M7.1d2)."""

import json
import math
import os
import shutil
import subprocess

import pytest

from fusionspace import hpr

OWN_LOGGER = "validation/fixtures/logs/own-logger"

# Each invented log, with how it is read and the file that reads it.
OWN_LOGS = [
    ("flight.csv", "mapping", "flight.mapping.json"),
    ("gps-track.csv", "mapping", "gps-track.mapping.json"),
    ("flight.bin", "layout", "flight.layout.json"),
    ("flight-capture.txt", "layout", "flight-capture.layout.json"),
]


def printed_record(hpr_cli, log, by=None, description=None, sheet=None, recording=None):
    """The record `hpr analyze --record` prints, without its `tool`."""
    args = [str(hpr_cli), "analyze", str(log), "--record"]
    if by is not None:
        args += [f"--{by}", str(description)]
    if sheet is not None:
        args += ["--sheet", str(sheet)]
    if recording is not None:
        args += ["--recording", str(recording)]
    run = subprocess.run(args, capture_output=True, text=True, check=False)
    assert run.returncode == 0, run.stderr
    assert run.stderr == ""
    record = json.loads(run.stdout)
    assert record.pop("tool")["name"] == "FusionSpace HPR"
    return record


def same_record(record, expected, what):
    """Two records as JSON, held equal channel by channel, then whole."""
    assert len(record["channels"]) == len(expected["channels"]), what
    for channel, wanted in zip(record["channels"], expected["channels"]):
        assert channel == wanted, f"{what}: the channel {wanted['column']!r}"
    assert record == expected, what


def gaps_as_nan(values):
    return [math.nan if value is None else value for value in values]


def same_values(array, values):
    """A NumPy array's values are the JSON list's, a gap NaN where the list has `None`."""
    assert len(array) == len(values)
    for got, wanted in zip(array.tolist(), gaps_as_nan(values)):
        assert got == wanted or (math.isnan(got) and math.isnan(wanted))


def test_an_own_loggers_files_read_as_the_command_reads_them(repo, hpr_cli):
    for log, by, name in OWN_LOGS:
        path = repo / OWN_LOGGER / log
        description = repo / OWN_LOGGER / name
        read = hpr.FlightLog.read(path, **{by: description})
        record = read.to_dict()
        same_record(record, printed_record(hpr_cli, path, by, description), log)
        # The same mapping or layout as a dict reads the same record.
        given = json.loads(description.read_text())
        assert hpr.FlightLog.read(path, **{by: given}).to_dict() == record
        assert read.format == record["format"]
        assert read.logger == "unknown"
        assert read.notes == record["notes"]
        for channel, wanted in zip(read.channels, record["channels"]):
            assert channel["column"] == wanted["column"]
            assert channel["quantity"] == wanted["quantity"]
            same_values(channel["time_s"], wanted["time_s"])
            same_values(channel["values"], wanted["values"])
        same_values(read.time_s, record["time_s"])
        same_values(read.altitude_m, record["altitude_m"])
    flight = hpr.FlightLog.read(
        repo / OWN_LOGGER / "flight.csv", mapping=repo / OWN_LOGGER / "flight.mapping.json"
    )
    # The mapping marks the altitude, in feet, as the primary track: the invented flight's
    # highest sample, 1,345.2 ft, at 10.6 s (its apogee, between samples, is 1,345.7 ft).
    assert len(flight.time_s) == 251
    assert max(flight.altitude_m) == pytest.approx(1345.2 * 0.3048, abs=1e-9)
    gps = hpr.FlightLog.read(
        repo / OWN_LOGGER / "gps-track.csv",
        mapping=str(repo / OWN_LOGGER / "gps-track.mapping.json"),
    )
    assert len(gps.time_s) == 0
    assert [c["quantity"] for c in gps.channels] == [
        "latitude",
        "longitude",
        "gnss_altitude",
        "number",
    ]
    assert [c["unit"] for c in gps.channels] == ["°", "°", "m", ""]
    assert "4 channels" in repr(gps)


def analyzed(hpr_cli, log, by=None, description=None, sheet=None):
    """The document `hpr analyze --json` prints."""
    args = [str(hpr_cli), "analyze", str(log), "--json"]
    if by is not None:
        args += [f"--{by}", str(description)]
    if sheet is not None:
        args += ["--sheet", str(sheet)]
    run = subprocess.run(args, capture_output=True, text=True, check=False)
    assert run.returncode == 0, run.stderr
    return json.loads(run.stdout)


READINGS = [
    "liftoff",
    "apogee",
    "max_speed",
    "max_acceleration",
    "burnout",
    "landing",
    "flight_time",
    "drogue_descent",
    "main_descent",
    "day_air",
]
METHOD = [
    "source",
    "sample_interval_s",
    "step_m",
    "median_window_s",
    "peak_bound_m",
    "pad_altitude_m",
    "accelerometer",
]


def test_the_readings_are_the_commands(repo, hpr_cli):
    logs = [(log, by, repo / OWN_LOGGER / name) for log, by, name in OWN_LOGS]
    logs.append(("../synthetic-pnut.pf2", None, None))
    logs.append(("../accelerometer/axial.csv", None, None))
    for log, by, description in logs:
        path = repo / OWN_LOGGER / log
        read = (
            hpr.FlightLog.read(path, **{by: description})
            if by is not None
            else hpr.FlightLog.read(path)
        )
        readings = read.readings()
        document = analyzed(hpr_cli, path, by, description)
        for name in READINGS:
            assert readings[name] == document[name], f"{log}: {name}"
        for name in METHOD:
            assert readings[name] == document["method"][name], f"{log}: {name}"
        # The known issues the readings meet, and the altimeter's own temperature with its note.
        assert readings["issues"] == document["reading_issues"], log
        assert readings["sensor_temperature"] == document["sensor_temperature"], log
        for issue in readings["issues"]:
            assert issue["message"].startswith(f"issue #{issue['issue']}: ")
            assert issue["url"].endswith(f"/issues/{issue['issue']}")
            assert issue["bears_on"], issue["issue"]
    # The invented flight's apogee is 1,345.7 ft above the pad, between samples: the reading,
    # from the barometric altitude the mapping marks, is within its bound of it.
    flight = hpr.FlightLog.read(
        repo / OWN_LOGGER / "flight.csv", mapping=repo / OWN_LOGGER / "flight.mapping.json"
    ).readings()
    apogee = flight["apogee"]
    assert apogee["status"] == "read"
    assert (apogee["source"], apogee["provenance"], apogee["method"]) == (
        "barometer",
        "measured",
        "highest_filtered",
    )
    assert abs(apogee["height_m"] - 1345.7 * 0.3048) <= apogee["bound_m"]
    # A GPS tracker's altitude gives no reading: its receiver lags a climb.
    gps = hpr.FlightLog.read(
        repo / OWN_LOGGER / "gps-track.csv", mapping=repo / OWN_LOGGER / "gps-track.mapping.json"
    ).readings()
    assert gps["source"] == "gnss"
    assert gps["apogee"] == {
        "status": "withheld",
        "reason": "receiver_lag",
        "detail": gps["apogee"]["detail"],
    }
    # The invented log with an axial accelerometer: its motor's thrust ends 3.45 s into the log,
    # and the top and burnout are read from the accelerometer, the top a measured value.
    axial = hpr.FlightLog.read(repo / "validation/fixtures/logs/accelerometer/axial.csv").readings()
    top = axial["max_acceleration"]
    assert (top["status"], top["source"], top["method"], top["is_floor"], top["clip"]) == (
        "read",
        "accelerometer",
        "highest_reading",
        False,
        None,
    )
    burnout = axial["burnout"]
    assert (burnout["status"], burnout["source"], burnout["method"]) == (
        "read",
        "accelerometer",
        "least_after_thrust",
    )
    assert abs(burnout["time_s"] - 3.45) <= burnout["bound_s"]


def test_the_readings_list_the_known_issues_they_meet(repo):
    # The invented flight is a mapped altitude sampled 5 times a second, with a pad long enough
    # to rule out a climb under way, under a drogue and then a main. It meets the first samples'
    # issue (#1103), as every apogee does, and the main opening's (#779). It doesn't meet the
    # short pad's (#773) or one canopy's (#805), and with no top speed at that rate, not the top
    # speed's (#872, #1281). A charge's transient (#761) bears on the rates measured from the
    # apogee: the mean and the drogue's, not a main's that starts at its opening. Its intervals
    # were judged on synthetic logs (#725), a barometer's (#958) and with no real flight's truth
    # (#1052), and its 1.2 s before liftoff is shorter than any synthetic log's (#876), which
    # bears on every reading that rests on the pad: all but the canopies' rates. A table read by a
    # mapping can't show its logger, so it may be a Blue Raven's and its sample rates (#1299)
    # bear on its barometer's intervals.
    readings = hpr.FlightLog.read(
        repo / OWN_LOGGER / "flight.csv", mapping=repo / OWN_LOGGER / "flight.mapping.json"
    ).readings()
    assert readings["max_speed"]["reason"] == "sampled_too_slowly"
    assert readings["pad_noise_half_budgeted"] is False
    # The intervals of a flight's whole: those #1052 names, the readings no real flight has held
    # to an independent truth.
    INTERVALS = [
        "liftoff_interval",
        "apogee_height_interval",
        "apogee_time_interval",
        "landing_interval",
        "descent_rate",
        "flight_time_interval",
    ]
    assert {issue["issue"]: issue["bears_on"] for issue in readings["issues"]} == {
        701: [
            "apogee_height",
            "apogee_height_interval",
            "descent_rate",
            "drogue_rate",
            "main_opening",
            "main_rate",
        ],
        725: INTERVALS + ["drogue_rate", "main_opening", "main_rate"],
        761: [
            "apogee_height",
            "apogee_height_interval",
            "apogee_time",
            "apogee_time_interval",
            "descent_rate",
            "drogue_rate",
        ],
        774: ["apogee_time", "apogee_time_interval", "descent_rate"],
        779: ["main_opening"],
        876: [
            "liftoff",
            "liftoff_interval",
            "apogee_height",
            "apogee_height_interval",
            "apogee_time",
            "apogee_time_interval",
            "landing",
            "landing_interval",
            "descent_rate",
            "flight_time",
            "flight_time_interval",
            "main_opening",
        ],
        958: INTERVALS + ["drogue_rate", "main_opening", "main_rate"],
        1052: INTERVALS,
        1056: ["apogee_time_interval"],
        1062: ["liftoff_interval", "landing_interval", "flight_time_interval"],
        1103: [
            "liftoff",
            "liftoff_interval",
            "apogee_height",
            "apogee_height_interval",
            "landing",
            "landing_interval",
            "descent_rate",
            "flight_time",
            "flight_time_interval",
            "main_opening",
        ],
        1299: INTERVALS + ["drogue_rate", "main_opening", "main_rate"],
        1301: [
            "apogee_height",
            "apogee_height_interval",
            "descent_rate",
            "drogue_rate",
            "main_rate",
        ],
    }
    # A GPS tracker's altitude gives no reading off a height track, so it meets none.
    gps = hpr.FlightLog.read(
        repo / OWN_LOGGER / "gps-track.csv", mapping=repo / OWN_LOGGER / "gps-track.mapping.json"
    ).readings()
    assert gps["issues"] == []
    assert gps["sensor_temperature"] is None


def hot_day_table(path):
    """An invented flight from a field at about 1,090 m, its pad 34 °C, 26 K over the standard
    atmosphere there: pressure by the standard atmosphere's troposphere, and a temperature cooling
    6.5 K a kilometer up the climb, written as a table of pressure and °C."""
    rows = ["Time (s),Pressure (Pa),Temperature (C)"]
    g = 9.80665
    top_s, top_m = 3.0 + 120.0 / g, 120.0 + 120.0**2 / (2.0 * g)
    main_s = top_s + (top_m - 200.0) / 25.0
    for i in range(1801):
        t = i * 0.05
        if t <= 1.0:
            h = 0.0
        elif t < 3.0:
            h = 30.0 * (t - 1.0) ** 2
        elif t < top_s:
            c = t - 3.0
            h = 120.0 + 120.0 * c - 0.5 * g * c * c
        elif t < main_s:
            h = top_m - 25.0 * (t - top_s)
        else:
            h = max(200.0 - 6.0 * (t - main_s), 0.0)
        z = 1090.0 + h
        pressure = 101325.0 * (1.0 - 0.0065 * z / 288.15) ** 5.25588
        rows.append(f"{t:.2f},{pressure:.1f},{34.0 - 0.0065 * h:.2f}")
    path.write_text("\n".join(rows) + "\n")


def test_a_hot_day_reads_as_the_command_reads_it(tmp_path, hpr_cli):
    path = tmp_path / "hot.csv"
    hot_day_table(path)
    air = hpr.FlightLog.read(path).readings()["day_air"]
    assert air["pad_height_from"] == "pressure"
    assert abs(air["pad_height_msl_m"] - 1090.0) < 1.0
    assert air["covered"] is False
    # 307.15 K against the standard's 288.15 − 0.0065 × 1,090 = 281.065 K.
    assert abs(air["offset_k"] - 26.085) < 0.1
    assert air["share"] > 15.0 / 216.65
    assert air == analyzed(hpr_cli, path)["day_air"]


def test_an_altimeter_whose_temperature_moved_gets_the_commands_note(tmp_path, hpr_cli):
    # The hot day's temperature column cools 6.5 K a kilometer up a climb of about 854 m: about
    # 5.6 K under its pad value at apogee, past the research note's 3 K, at under 1 K/s.
    path = tmp_path / "hot.csv"
    hot_day_table(path)
    readings = hpr.FlightLog.read(path).readings()
    sensor = readings["sensor_temperature"]
    assert sensor["column"] == "Temperature (C)"
    assert abs(sensor["pad_k"] - 307.15) < 0.01
    assert abs(sensor["largest_move_k"] + 5.55) < 0.1
    assert abs(sensor["fastest_rate_k_per_s"]) < 1.0
    assert sensor["past_the_lines"] is True
    assert sensor["note"].startswith(
        "the log's temperature (`Temperature (C)`), taken as the altimeter's own, moved -5."
    )
    assert "docs/research/altimeter-bay-temperature.md" in sensor["note"]
    document = analyzed(hpr_cli, path)
    assert sensor == document["sensor_temperature"]
    # The apogee is as read: the note changes no reading.
    assert readings["apogee"] == document["apogee"]


def test_a_log_read_by_its_own_reader_is_the_commands(repo, hpr_cli):
    path = repo / "validation/fixtures/logs/synthetic-pnut.pf2"
    read = hpr.FlightLog.read(path)
    same_record(read.to_dict(), printed_record(hpr_cli, path), path.name)
    assert read.logger == "PerfectFlite Pnut"
    assert read.format == "perfect_flite_pf2"
    assert read.stated["apogee_m"] is not None


def test_the_header_mapping_is_the_one_the_command_prints(repo, hpr_cli):
    path = repo / OWN_LOGGER / "flight.csv"
    run = subprocess.run(
        [str(hpr_cli), "analyze", str(path), "--print-mapping", "--json"],
        capture_output=True,
        text=True,
        check=False,
    )
    assert run.returncode == 0, run.stderr
    mapping = hpr.FlightLog.header_mapping(path)
    assert mapping == json.loads(run.stdout)
    assert "primary" not in mapping
    # Edited as the guide edits it, the header's mapping is the one the folder holds.
    mapping["primary"] = 1
    mapping["columns"][1]["quantity"] = "altitude_above_ground"
    mapping["columns"][1]["unit"] = "ft"
    assert mapping == json.loads((repo / OWN_LOGGER / "flight.mapping.json").read_text())


def test_a_mapping_or_layout_is_refused_naming_the_field(repo, tmp_path):
    path = repo / OWN_LOGGER / "flight.csv"
    mapping = json.loads((repo / OWN_LOGGER / "flight.mapping.json").read_text())
    mapping["columns"][1]["unit"] = 3
    with pytest.raises(hpr.HprError, match=r"`columns\[1\]\.unit`: invalid type: integer `3`"):
        hpr.FlightLog.read(path, mapping=mapping)
    mapping["columns"][1]["unit"] = "ft"
    mapping["primary"] = 2
    with pytest.raises(hpr.HprError, match=r"the primary track, \"Pressure \(Pa\)\", is mapped"):
        hpr.FlightLog.read(path, mapping=mapping)
    layout = json.loads((repo / OWN_LOGGER / "flight.layout.json").read_text())
    layout["fields"][1]["kind"] = "float"
    with pytest.raises(hpr.HprError, match=r"`fields\[1\]\.kind`: unknown variant `float`"):
        hpr.FlightLog.read(repo / OWN_LOGGER / "flight.bin", layout=layout)
    with pytest.raises(hpr.HprError, match="not several"):
        hpr.FlightLog.read(path, mapping={}, layout={})
    with pytest.raises(hpr.HprError, match="not several"):
        hpr.FlightLog.read(path, mapping={}, fip_header={})
    with pytest.raises(hpr.HprError, match="it takes no mapping, layout, FIP header or sheet"):
        hpr.FlightLog.read(path, recording=0, sheet=0)
    with pytest.raises(hpr.HprError, match="a layout reads binary records, not a sheet"):
        hpr.FlightLog.read(path, layout={}, sheet=0)
    with pytest.raises(hpr.HprError, match="the file holds one record, not a workbook's sheets"):
        hpr.FlightLog.read(path, sheet=0)
    with pytest.raises(hpr.HprError, match="a dict, or the path of its JSON file"):
        hpr.FlightLog.read(path, mapping=5)
    with pytest.raises(hpr.HprError, match="must be one JSON can hold"):
        hpr.FlightLog.read(path, mapping={"primary": float("nan")})
    with pytest.raises(hpr.HprError, match="must be one JSON can hold"):
        hpr.FlightLog.read(path, mapping={"primary": object()})
    # A mapping file Windows PowerShell 5.1 wrote, UTF-16 with its mark, reads as UTF-8 does.
    text = (repo / OWN_LOGGER / "flight.mapping.json").read_text()
    utf16 = tmp_path / "utf16.json"
    utf16.write_bytes(b"\xff\xfe" + text.encode("utf-16-le"))
    assert (
        hpr.FlightLog.read(path, mapping=utf16).to_dict()
        == hpr.FlightLog.read(path, mapping=repo / OWN_LOGGER / "flight.mapping.json").to_dict()
    )
    # By its own reader, the table reads by what its header states: the altitude, whose unit it
    # doesn't state, kept as written.
    by_header = hpr.FlightLog.read(path)
    assert by_header.format == "generic_table"
    assert len(by_header.time_s) == 0
    assert any('"Alt"' in note for note in by_header.notes)


def test_refs_mapped_tables_and_layout_files_read_the_same_on_every_surface(repo, hpr_cli):
    """Each sample under refs/ that a committed mapping or layout reads: the library's record, as
    `cargo xtask logs --surfaces` writes it once `hpr_flightdata::custom` reads it as the stated
    reading does, is the command's and Python's, channel by channel. The samples are other
    people's data, so CI has none and this skips there. `scripts/python-tests.sh --refs`, which the local
    gate runs, sets `HPR_NEEDS_REFS`: there a skip would pass for a check that never ran."""
    if not (repo / "refs" / "hpr-sim-fixtures").is_dir():
        assert os.environ.get("HPR_NEEDS_REFS") != "1", "no refs/hpr-sim-fixtures to check"
        pytest.skip("no refs/hpr-sim-fixtures: the private samples aren't here")
    cargo = shutil.which("cargo")
    assert cargo, "cargo writes the library's records (`cargo xtask logs --surfaces`)"
    folder = repo / "refs" / "surfaces"
    run = subprocess.run(
        [cargo, "xtask", "logs", "--surfaces", "refs/surfaces"],
        cwd=repo,
        capture_output=True,
        text=True,
        check=False,
    )
    assert run.returncode == 0, run.stderr[-4000:]
    manifest = json.loads((folder / "manifest.json").read_text())
    assert manifest["refs"]
    files = manifest["files"]
    # validation/log-mappings.json's 6, log-held-mappings.json's 20, log-layouts.json's 5.
    assert len(files) == 31
    assert sum(1 for f in files if f["by"] == "layout") == 5
    for entry in files:
        what = entry["id"]
        library = json.loads((folder / entry["record"]).read_text())
        description = folder / entry["description"]
        by = entry["by"]
        kwargs = {by: description}
        if entry["sheet"] is not None:
            kwargs["sheet"] = entry["sheet"]
        read = hpr.FlightLog.read(entry["log"], **kwargs)
        same_record(read.to_dict(), library, f"{what}, Python")
        same_record(
            printed_record(hpr_cli, entry["log"], by, description, entry["sheet"]),
            library,
            f"{what}, the command",
        )


SEVERAL = "validation/fixtures/logs/several"


def test_a_sheet_or_recording_reads_as_the_command_reads_it(repo, hpr_cli):
    book = repo / SEVERAL / "two-flights.xlsx"
    with pytest.raises(hpr.HprError, match=r"sheets 0 \(First\), 2 \(Second\): choose one"):
        hpr.FlightLog.read(book)
    for sheet in [0, 2]:
        read = hpr.FlightLog.read(book, sheet=sheet)
        what = f"{book.name} sheet {sheet}"
        same_record(read.to_dict(), printed_record(hpr_cli, book, sheet=sheet), what)
        document = analyzed(hpr_cli, book, sheet=sheet)
        readings = read.readings()
        for name in READINGS:
            assert readings[name] == document[name], f"{what}: {name}"
    with pytest.raises(hpr.HprError, match="has no sheet 3"):
        hpr.FlightLog.read(book, sheet=3)

    dump = repo / SEVERAL / "two-recordings.dump"
    with pytest.raises(hpr.HprError, match="the dump holds 2 recordings: choose one"):
        hpr.FlightLog.read(dump)
    for recording in [0, 1]:
        read = hpr.FlightLog.read(dump, recording=recording)
        printed = printed_record(hpr_cli, dump, recording=recording)
        same_record(read.to_dict(), printed, f"{dump.name} recording {recording}")
        assert read.notes[0].startswith(f"recording {recording + 1} of the dump's 2")
    with pytest.raises(hpr.HprError, match="has no recording 2"):
        hpr.FlightLog.read(dump, recording=2)


def test_a_fip_export_reads_under_its_stated_header_as_the_command_reads_it(repo, hpr_cli):
    sheet = repo / SEVERAL / "fip-below-no-header.xlsx"
    header = repo / SEVERAL / "fip-below-no-header.header.json"
    by_file = hpr.FlightLog.read(sheet, fip_header=header)
    by_dict = hpr.FlightLog.read(sheet, fip_header=json.loads(header.read_text()))
    assert by_file.to_dict() == by_dict.to_dict()
    printed = printed_record(hpr_cli, sheet, "fip-header", header)
    same_record(by_file.to_dict(), printed, sheet.name)
    assert by_file.format == "raven_fip_csv"
    document = analyzed(hpr_cli, sheet, "fip-header", header)
    readings = by_file.readings()
    for name in READINGS:
        assert readings[name] == document[name], f"{sheet.name}: {name}"
    apogee = readings["apogee"]
    assert apogee["status"] == "read"
    assert abs(apogee["height_m"] - 273.5) <= apogee["bound_m"]
    with pytest.raises(hpr.HprError, match="pastd"):
        hpr.FlightLog.read(sheet, fip_header={"header": "a", "pastd": [1]})


def test_a_log_written_from_launch_is_smoothed_with_its_card(repo):
    log = hpr.FlightLog.read(repo / "validation/fixtures/logs/synthetic-pnut.pf2")
    smoothed = log.smoothed()
    assert smoothed["status"] == "read"
    assert smoothed["health"]["assumed_pad"] is True
    assert smoothed["card"].startswith("pad assumed: ")
    count = len(smoothed["time_s"])
    for name in ("height_m", "height_sd_m", "speed_m_s", "speed_sd_m_s"):
        assert len(smoothed[name]) == count, name
    # The same as `hpr analyze` reads, at its apogee.
    apogee = log.readings()["apogee"]
    index = smoothed["time_s"].index(smoothed["apogee_time_s"])
    assert abs(smoothed["height_m"][index] - apogee["height_m"]) <= apogee["bound_m"]
    assert apogee["height_interval_m"]["low"] < apogee["height_interval_m"]["high"]
    # A barometer alone, far below the height the tests reached: the issues every track meets,
    # the barometer's noise (#958), the day's air's, and the Pnut's pad of less than 2 s (#876),
    # each marked with the numbers it bears on. No fix measured the air.
    assert smoothed["health"]["air_sd_over_prior"] == 1.0
    issues = smoothed["issues"]
    assert [(i["issue"], i["bears_on_height"], i["bears_on_speed"]) for i in issues] == [
        (725, True, True),
        (876, True, True),
        (958, True, True),
        (981, True, True),
        (1041, True, True),
        (1760, False, True),
    ]
    for issue in issues:
        assert issue["message"].startswith(f"issue #{issue['issue']}: ")
        assert issue["url"].endswith(f"/issues/{issue['issue']}")


def test_a_log_with_no_barometer_says_why_it_is_not_smoothed(repo, tmp_path):
    table = tmp_path / "gnss.gpx"
    table.write_text(
        '<?xml version="1.0"?><gpx version="1.1" creator="invented" '
        'xmlns="http://www.topografix.com/GPX/1/1"><trk><trkseg>'
        + "".join(
            f'<trkpt lat="40.0" lon="-105.{i:02d}"><ele>{1600 + 10 * i}</ele>'
            f"<time>2026-01-01T00:00:{i:02d}Z</time></trkpt>"
            for i in range(30)
        )
        + "</trkseg></trk></gpx>"
    )
    smoothed = hpr.FlightLog.read(table).smoothed()
    assert smoothed["status"] == "withheld"
    assert smoothed["reason"] == "no_barometer"
    assert "issues" not in smoothed
    assert smoothed["detail"]
