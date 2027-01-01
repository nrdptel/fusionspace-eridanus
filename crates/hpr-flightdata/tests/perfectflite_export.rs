//! PerfectFlite's CSV and text exports and its `.pf2`, read through the importer from invented
//! files and pinned whole by snapshots (M7.1a, ADR-251).

use hpr_flightdata::import;
use hpr_flightdata::log::{LogFormat, Quantity};

#[test]
fn the_csv_export_reads_every_column() {
    let log = import::read(include_bytes!("samples/perfectflite-export.csv")).unwrap();
    assert_eq!(log.format, LogFormat::PerfectFliteCsv);
    // Five columns besides the time, the one this reader doesn't know among them.
    let quantities: Vec<Quantity> = log.channels.iter().map(|c| c.quantity).collect();
    assert_eq!(
        quantities,
        [
            Quantity::AltitudeAboveGround,
            Quantity::Speed,
            Quantity::Temperature,
            Quantity::Voltage,
            Quantity::Unrecognized
        ]
    );
    assert_eq!(
        log.altitude_m.iter().copied().fold(0.0, f64::max),
        900.0 * 0.3048
    );
    // The worked example of docs/format/flight-logs.md reads these first rows.
    assert_eq!(&log.time_s[..3], [0.0, 0.5, 1.0]);
    let speed = log.vertical_speed_m_s.as_ref().unwrap();
    assert_eq!(format!("{:.2}", speed[2]), "26.82");
    let temperature = log.temperature_k.as_ref().unwrap();
    assert_eq!(format!("{:.1}", temperature[0]), "295.1");
    insta::assert_json_snapshot!(log);
}

/// The names `Time,Altitude,Velocity` don't state feet: every export's record says they were
/// assumed, and heights no export writes are refused, not read 3.28 times too low.
#[test]
fn feet_are_assumed_aloud_and_only_for_whole_heights() {
    let assumed = "`Altitude` read in feet and `Velocity` in feet per second, assumed from the \
                   column names. ";
    let text = "Time,Altitude,Velocity\n0.00,0,0\n0.05,1,20\n0.10,1000,40\n";
    let log = import::read(text.as_bytes()).unwrap();
    assert_eq!(log.altitude_m[2], 1000.0 * 0.3048);
    assert_eq!(log.notes.len(), 1, "{:?}", log.notes);
    assert!(log.notes[0].starts_with(assumed), "{}", log.notes[0]);
    // Whole numbers a program wrote with a point are whole.
    let pointed = text.replace("1000,", "1000.0,");
    assert_eq!(import::read(pointed.as_bytes()).unwrap(), log);
    // With no speed, the note names the altitude alone; with no header row, the layout.
    let text = "Time\tAltitude\tTemp.\tVoltage\n0\t0\t70F\t9\n0.05\t1\t70F\t9\n";
    let log = import::read(text.as_bytes()).unwrap();
    assert!(
        log.notes[0].starts_with("`Altitude` read in feet, assumed from the column names. "),
        "{}",
        log.notes[0]
    );
    let headerless = import::read(text.split_once('\n').unwrap().1.as_bytes()).unwrap();
    assert!(
        headerless.notes[1].starts_with("`Altitude` read in feet, assumed from the layout. "),
        "{:?}",
        headerless.notes
    );
    // A person's table in meters.
    let meters = "Time,Altitude,Velocity\n0.00,0.0,0\n0.05,0.4,16\n0.10,1000.0,12\n";
    let refused = import::read(meters.as_bytes()).unwrap_err().to_string();
    assert!(
        refused.contains("line 3") && refused.contains("`Altitude` holds 0.4, not a whole number"),
        "{refused}"
    );
}

#[test]
fn the_text_export_takes_its_temperature_unit_from_the_cells() {
    let log = import::read(include_bytes!("samples/perfectflite-export.txt")).unwrap();
    assert_eq!(log.format, LogFormat::PerfectFliteText);
    let temperature = log.temperature_k.as_ref().unwrap();
    assert!(
        (temperature[0] - (21.5 + 273.15)).abs() < 1e-9,
        "{}",
        temperature[0]
    );
    insta::assert_json_snapshot!(log);
}

#[test]
fn a_text_export_with_no_header_row_reads_as_one_with_it() {
    let headed = import::read(include_bytes!("samples/perfectflite-export.txt")).unwrap();
    let bytes = include_bytes!("samples/perfectflite-export-headerless.txt");
    assert_eq!(import::detect(bytes), Some(LogFormat::PerfectFliteText));
    let log = import::read(bytes).unwrap();
    assert_eq!(log.format, LogFormat::PerfectFliteText);
    // Every sample as the same rows under the header read, the first row among them.
    assert_eq!(log.time_s, headed.time_s);
    assert_eq!(log.altitude_m, headed.altitude_m);
    assert_eq!(log.temperature_k, headed.temperature_k);
    assert_eq!(log.channels, headed.channels);
    // And one note more, first: the columns were taken, not read. The feet's says so too.
    assert_eq!(log.notes.len(), headed.notes.len() + 1);
    assert!(log.notes[0].contains("no header row"), "{}", log.notes[0]);
    insta::assert_json_snapshot!(log);
}

#[test]
fn a_row_of_another_shape_is_no_headerless_export() {
    for text in [
        // The temperature with no unit letter: any table of four numbers.
        "0.00\t0\t21.5\t8.9\n0.50\t0\t21.5\t8.9\n",
        // A fifth cell.
        "0.00\t0\t21.5C\t8.9\t1\n",
        // Commas: the headerless export is the text one, tab-separated.
        "0.00,0,21.5C,8.9\n",
    ] {
        assert_eq!(import::detect(text.as_bytes()), None, "{text:?}");
        assert!(import::read(text.as_bytes()).is_err(), "{text:?}");
    }
    // A later row whose temperature is in another unit than the first's is refused.
    let mixed = "0.00\t0\t21.5C\t8.9\n0.50\t0\t70.7F\t8.9\n";
    assert!(import::read(mixed.as_bytes()).is_err());
}

#[test]
fn a_csv_export_may_name_its_temperature_temp() {
    let log = import::read(include_bytes!("samples/perfectflite-export-temp.csv")).unwrap();
    assert_eq!(log.format, LogFormat::PerfectFliteCsv);
    let temperature = log.temperature_k.as_ref().unwrap();
    assert!(
        (temperature[0] - (17.5 + 273.15)).abs() < 1e-9,
        "{}",
        temperature[0]
    );
    assert_eq!(log.altitude_m[4], 38.0 * 0.3048);
    insta::assert_json_snapshot!(log);
}

#[test]
fn the_committed_pf2_reads_into_channels() {
    let bytes = include_bytes!("../../../validation/fixtures/logs/synthetic-pnut.pf2");
    let log = import::read(bytes).unwrap();
    assert_eq!(log.format, LogFormat::PerfectFlitePf2);
    // Every channel is on the log's clock and as long as it.
    for channel in &log.channels {
        assert_eq!(channel.time_s, log.time_s, "{}", channel.column);
        assert_eq!(channel.values.len(), log.time_s.len());
    }
    let altitude = log
        .channels_of(Quantity::AltitudeAboveGround)
        .next()
        .unwrap();
    assert_eq!(altitude.values, log.altitude_m);
    // Its `Data:` line's names, as written; the file is too long to snapshot whole.
    let columns: Vec<&str> = log.channels.iter().map(|c| c.column.as_str()).collect();
    assert_eq!(
        columns,
        ["Altitude", "Velocity", "Temperature (F)", "Voltage"]
    );
}

/// A file cut off in its last line keeps the line, whose altitude may be only its first digits:
/// 8 ft of the sample's 810 ft. A note says so.
#[test]
fn a_file_cut_off_in_its_last_line_is_noted() {
    let whole = include_str!("samples/perfectflite-export.csv");
    let row = whole
        .lines()
        .find(|line| line.starts_with("12.00,810,"))
        .unwrap();
    let start = whole.find(row).unwrap();
    let log = import::read(&whole.as_bytes()[..start + "12.00,8".len()]).unwrap();
    assert_eq!(log.time_s.last(), Some(&12.0));
    assert_eq!(log.altitude_m.last(), Some(&(8.0 * 0.3048)));
    let cut: Vec<&String> = log
        .notes
        .iter()
        .filter(|n| n.contains("may have been cut off"))
        .collect();
    assert_eq!(cut.len(), 1, "{:?}", log.notes);
    assert!(cut[0].ends_with(": \"12.00,8\""), "{}", cut[0]);
    // The whole row, with a line end or without, isn't noted.
    for tail in ["", "\n"] {
        let text = format!("{}{tail}", &whole[..start + row.len()]);
        let log = import::read(text.as_bytes()).unwrap();
        assert!(!log.notes.iter().any(|n| n.contains("cut off")), "{tail:?}");
    }
}

/// A second column of a name the reader reads: nothing shows which is the logger's.
#[test]
fn a_column_named_twice_is_refused() {
    let export = "Time,Altitude,Velocity,Velocity\n0,0,0,0\n0.05,1,20,6\n";
    let refused = import::read(export.as_bytes()).unwrap_err().to_string();
    assert!(
        refused.contains("line 1") && refused.contains("name \"Velocity\" twice"),
        "{refused}"
    );
    let pf2 = "PerfectFlite Pnut\nData: (Time, Altitude, Voltage, Voltage)\n0.00, 0, 4, 4\n";
    let refused = import::read(pf2.as_bytes()).unwrap_err().to_string();
    assert!(
        refused.contains("line 2") && refused.contains("\"Voltage\" twice"),
        "{refused}"
    );
}

#[test]
fn a_cell_with_another_columns_unit_is_refused() {
    let text = "Time,Altitude,Velocity,Temperature (F)\n0.00,0,0,70.1C\n";
    let error = import::read(text.as_bytes()).unwrap_err();
    assert!(error.to_string().contains("unit"), "{error}");
}

/// A wide header with short rows would make the readers store a gap for every cell left out: a
/// file far sparser than its header is refused instead, before it can cost much memory.
#[test]
fn a_header_far_wider_than_its_rows_is_refused() {
    let mut export = String::from("Time,Altitude");
    let mut altos = String::from("#version,serial,flight,time,height");
    for i in 0..2_000 {
        export.push_str(",Voltage");
        altos.push_str(&format!(",x{i}"));
    }
    export.push('\n');
    altos.push('\n');
    for i in 0..200 {
        export.push_str(&format!("{}.0,0\n", i));
        altos.push_str(&format!("6,1,1,{}.0,0\n", i));
    }
    for text in [export, altos] {
        let error = import::read(text.as_bytes()).unwrap_err().to_string();
        assert!(error.contains("too few for the"), "{error}");
    }
    // The same rows under a header of their own width read.
    let mut narrow = String::from("Time,Altitude,Voltage\n");
    for i in 0..200 {
        narrow.push_str(&format!("{}.0,0\n", i));
    }
    assert!(import::read(narrow.as_bytes()).is_ok());
}

/// A record with gaps survives its own JSON: each `NaN` is written as `null` and read back.
#[test]
fn a_record_with_gaps_survives_its_json() {
    for bytes in [
        &include_bytes!("samples/raven-fip-status.csv")[..],
        &include_bytes!("samples/altos-easymega-no-pressure.csv")[..],
    ] {
        let log = import::read(bytes).unwrap();
        let gaps = log
            .channels
            .iter()
            .flat_map(|channel| &channel.values)
            .filter(|value| value.is_nan())
            .count();
        assert!(gaps > 0, "the sample has no gap to test");
        let json = serde_json::to_string(&log).unwrap();
        let back: hpr_flightdata::log::FlightLog = serde_json::from_str(&json).unwrap();
        assert_eq!(serde_json::to_string(&back).unwrap(), json);
    }
}

/// The flight of [#903](https://github.com/nrdptel/fusionspace-eridanus/issues/903), read where
/// `refs/` holds it: a StratoLogger CF's `.pf2` from a public forum thread, cited and not
/// committed, found by its SHA-256. The rocket swings under its main. Walking back from landing
/// to the first rate past the main's mark stopped at a swing: the opening read 108.45 s and the
/// drogue's descent 14.6 m/s. The issue measures the drogue's at about 17.3 m/s and puts the
/// opening between 87 and 92 s: the log's header gives the main charge at 87.15 s.
///
/// The opening now reads inside that window and the drogue's rate within the issue's 1.5 m/s,
/// and within its own bound. Since the walk still starts later, the opening's bound holds both
/// places (#1593). The last lines pin both readings, so a change shows.
#[test]
#[allow(
    clippy::disallowed_methods,
    reason = "the test reads a file under refs/; not the pure core"
)]
fn a_swinging_flights_opening_and_drogue_read_where_the_log_puts_them() {
    use sha2::{Digest, Sha256};
    const SHA256: &str = "87e9cc91a911c9c20827eb577005c7ad2c44237212dd6eb78f103cbee100c29c";
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../refs/samples-search/G1/rocketryforum-135349");
    let found = std::fs::read_dir(&folder).ok().and_then(|entries| {
        entries
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .filter(|path| path.extension().is_some_and(|ext| ext == "pf2"))
            .filter_map(|path| std::fs::read(path).ok())
            .find(|bytes| {
                let digest: String = Sha256::digest(bytes)
                    .iter()
                    .map(|byte| format!("{byte:02x}"))
                    .collect();
                digest == SHA256
            })
    });
    let Some(bytes) = found else {
        println!("#903's log isn't under refs/: not read");
        return;
    };
    let log = import::read(&bytes).unwrap();
    let readings = hpr_flightdata::readings::read(&log);
    let drogue = readings.drogue_descent.value().unwrap();
    let main = readings.main_descent.value().unwrap();
    let opening = main.opening.as_ref().unwrap();
    assert!((87.0..=92.0).contains(&opening.time_s), "{opening:?}");
    assert!((drogue.rate_m_s - 17.3).abs() <= 1.5, "{drogue:?}");
    assert!(
        (drogue.rate_m_s - 17.3).abs() <= drogue.bound_m_s,
        "{drogue:?}"
    );
    assert_eq!(format!("{:.2}", opening.time_s), "90.00");
    // The walk still starts the main at the swing, 108.45 s, so the bound holds that too
    // (#1593): 0.96 s about the split, and the 18.45 s between the two. The last seconds read
    // 2.8 m/s and the main's leg from the walk's start 4.0 m/s, so the slowing time is the leg's
    // (ADR-493); on the last seconds' rate the first was 0.76 s.
    assert_eq!(format!("{:.2}", opening.bound_s), "19.41");
    assert!(opening.time_s + opening.bound_s >= 108.45, "{opening:?}");
    // Its 90% interval runs from before the split to before the walk's start, as each place's
    // own interval does.
    let interval = opening.interval_s.unwrap();
    assert_eq!(
        format!("{:.2} {:.2}", interval.low, interval.high),
        "89.47 108.31"
    );
    assert_eq!(format!("{:.1}", drogue.rate_m_s), "17.3");
    // Its bound, as `hpr analyze` prints it rounded up: within 1.4 m/s.
    assert!(
        drogue.bound_m_s > 1.3 && drogue.bound_m_s <= 1.4,
        "{drogue:?}"
    );
    assert_eq!(format!("{:.1}", main.rate_m_s), "4.2");
}
