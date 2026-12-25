//! Missile Works' RRC3 exports, as mDACS writes them, read through the importer from invented
//! files and pinned whole by snapshots (M7.1b). The files hold made-up flights whose pressure is
//! the standard atmosphere's for their altitude, so that each unit the header doesn't name is
//! decided from the file as it would be from a real one: the common export in feet and ft/s with
//! its short last rows; one with its velocity in mph; one naming its units in brackets, its last
//! rows padded and two rows with no time; and a European-locale export in meters and m/s. Then
//! invented 20 Hz flights whose velocity runs behind the altitude, delayed or smoothed, each of
//! which must have its velocity's unit decided right or left unknown, never decided wrong. Last, one
//! written from the second before its arming altitude, as an RRC3 writes it, for where its pad is.

use hpr_flightdata::import;
use hpr_flightdata::log::{FlightLog, LogFormat, Quantity};
use hpr_flightdata::readings::{self, Reading};
use hpr_flightdata::smoother;

const FOOT_M: f64 = 0.3048;

/// The notes that open as given, one each.
fn note<'a>(log: &'a FlightLog, start: &str) -> &'a str {
    let matching: Vec<&String> = log.notes.iter().filter(|n| n.starts_with(start)).collect();
    assert_eq!(matching.len(), 1, "{start}: {:?}", log.notes);
    matching[0]
}

/// The common export: seven columns, feet and ft/s decided from the file, the temperature kept as
/// written (its unit unstated, #852) and volts assumed, the last three rows without their
/// temperature and voltage; a byte-order mark and CR LF.
#[test]
fn the_common_export_decides_feet_and_feet_per_second() {
    let log = import::read(include_bytes!("samples/rrc3-feet.csv")).unwrap();
    assert_eq!(log.format, LogFormat::Rrc3Csv);
    assert_eq!(log.logger, "Missile Works RRC3");
    let quantities: Vec<(&str, Quantity)> = log
        .channels
        .iter()
        .map(|c| (c.column.as_str(), c.quantity))
        .collect();
    assert_eq!(
        quantities,
        [
            ("Altitude", Quantity::AltitudeAboveGround),
            ("Pressure", Quantity::Pressure),
            ("Velocity", Quantity::Speed),
            ("Temperature", Quantity::Unrecognized),
            ("Voltages", Quantity::Voltage),
        ]
    );
    assert_eq!(log.time_s.len(), 64);
    // The second row: 16.45 ft, 983.00 hPa, 65.80 ft/s, 71.60.
    assert!((log.altitude_m[1] - 16.45 * FOOT_M).abs() < 1e-12);
    assert!((log.channels[1].values[1] - 98_300.0).abs() < 1e-9);
    let speed = log.vertical_speed_m_s.as_deref().unwrap();
    assert!((speed[1] - 65.80 * FOOT_M).abs() < 1e-12);
    // The temperature as written: 71.6, its unit unstated.
    let temperature = &log.channels.iter().find(|c| c.column == "Temperature");
    let temperature = &temperature.unwrap().values;
    assert_eq!(temperature[1], 71.6);
    // The last three rows leave the temperature and voltage out: gaps, not the event cell.
    assert!(temperature[60].is_finite());
    assert!(temperature[61..].iter().all(|t| t.is_nan()));
    assert!(
        log.battery_v.as_deref().unwrap()[61..]
            .iter()
            .all(|v| v.is_nan())
    );
    let events: Vec<(f64, &str)> = log
        .events
        .iter()
        .map(|e| (e.time_s, e.name.as_str()))
        .collect();
    assert_eq!(events, [(8.0, "Drogue"), (13.5, "Main")]);
    assert!(note(&log, "`Altitude` read in feet, from the pressure: ").contains("line 2 to line"));
    note(
        &log,
        "`Velocity` read in feet per second, from the altitude. ",
    );
    note(&log, "`Pressure` read in hectopascals, from the values: ");
    note(&log, "`Temperature` kept as written, its unit unknown. ");
    assert!(log.temperature_k.is_none());
    note(&log, "`Voltages` read in volts, assumed. ");
    note(&log, "3 rows, the first on line 63, leave out the 1 Hz");
    insta::assert_json_snapshot!(log);
}

/// A velocity in miles per hour beside an altitude in feet, told apart by the velocity's
/// integral; no temperature column; LF line ends and a pad 1,200 m up.
#[test]
fn a_velocity_in_miles_per_hour_is_told_from_the_altitude() {
    let log = import::read(include_bytes!("samples/rrc3-mph.csv")).unwrap();
    assert_eq!(log.format, LogFormat::Rrc3Csv);
    note(
        &log,
        "`Velocity` read in miles per hour, from the altitude. ",
    );
    note(&log, "`Altitude` read in feet, from the pressure: ");
    assert!(log.temperature_k.is_none());
    assert_eq!(log.channels.len(), 4);
    // The fastest sample, read in mph, against the altitude's fastest climb between two rows.
    let speed = log.vertical_speed_m_s.as_deref().unwrap();
    let fastest = speed.iter().copied().fold(0.0, f64::max);
    let climb = log
        .altitude_m
        .windows(2)
        .zip(log.time_s.windows(2))
        .map(|(h, t)| (h[1] - h[0]) / (t[1] - t[0]))
        .fold(0.0, f64::max);
    assert!(
        (fastest / climb - 1.0).abs() < 0.2,
        "{fastest} m/s, {climb} m/s"
    );
    let names: Vec<&str> = log.events.iter().map(|e| e.name.as_str()).collect();
    assert_eq!(names, ["Drogue", "Main", "Aux"]);
    note(
        &log,
        "2 rows, the first on line 52, leave out the 1 Hz `Voltages` cell",
    );
    insta::assert_json_snapshot!(log);
}

/// Units in brackets are taken as written, and checked against the pressure and the altitude:
/// meters, mbar, km/h, °C and volts, with no notes on units; the last rows padded to the
/// header's width, and two rows with no time skipped.
#[test]
fn units_in_brackets_are_taken_as_written() {
    let log = import::read(include_bytes!("samples/rrc3-bracketed.csv")).unwrap();
    assert_eq!(log.format, LogFormat::Rrc3Csv);
    assert!(
        log.notes.iter().all(|n| !n.contains(" read in ")),
        "{:?}",
        log.notes
    );
    assert_eq!(log.channels[0].column, "Altitude [m]");
    assert_eq!(log.channels[2].quantity, Quantity::Speed);
    let temperature = log.temperature_k.as_deref().unwrap();
    assert!((temperature[0] - (24.5 + 273.15)).abs() < 1e-9);
    assert_eq!(
        log.notes,
        [
            "2 rows, the first on line 63, leave out the 1 Hz `Temperature [C]` and `Voltages [V]` \
             cells: they are gaps; 2 of them pad the row to the header's width with empty cells \
             after the others",
            "2 rows with no time and nothing but an altitude cell, the first on line 65, were \
             skipped",
        ]
    );
    insta::assert_json_snapshot!(log);
}

/// A European-locale export: semicolons, decimal commas, and meters and m/s decided from the
/// file; its temperature, which states no unit, kept as written beside an altitude in meters.
#[test]
fn a_european_export_reads_decimal_commas_and_decides_meters() {
    let log = import::read(include_bytes!("samples/rrc3-semicolon.csv")).unwrap();
    assert_eq!(log.format, LogFormat::Rrc3Csv);
    note(&log, "`Altitude` read in meters, from the pressure: ");
    note(
        &log,
        "`Velocity` read in meters per second, from the altitude. ",
    );
    note(&log, "`Temperature` kept as written, its unit unknown. ");
    // The second row: 6,26 m and 25,04 m/s.
    assert!((log.altitude_m[1] - 6.26).abs() < 1e-12);
    assert!((log.vertical_speed_m_s.as_deref().unwrap()[1] - 25.04).abs() < 1e-12);
    assert!(log.temperature_k.is_none());
    let temperature = log.channels.iter().find(|c| c.column == "Temperature");
    assert_eq!(temperature.unwrap().values[0], 21.0);
    insta::assert_json_snapshot!(log);
}

/// The pressure, hPa, at a height above a sea-level pad, m, and back: the altimeter formula of
/// the standard atmosphere's troposphere.
fn pressure_hpa(height_m: f64) -> f64 {
    1_013.25 * (1.0 - height_m / 44_330.8).powf(1.0 / 0.190_263)
}

fn height_m(pressure_hpa: f64) -> f64 {
    44_330.8 * (1.0 - (pressure_hpa / 1_013.25).powf(0.190_263))
}

/// How an invented flight's velocity runs behind its altitude.
#[derive(Debug, Clone, Copy)]
enum Lag {
    /// Late by this many seconds, unchanged.
    Delay(f64),
    /// Smoothed by a first-order filter of this time constant, s.
    Smoothed(f64),
}

/// An invented flight at 20 Hz, as an RRC3 export with no units named: a second on the pad, a
/// boost at 80 m/s² and a coast at 12 m/s² to `top_m`, a fall at 9.8 m/s² to `descent_m_s`, that
/// speed to the ground and three seconds there. The pressure is the standard atmosphere's to
/// 0.1 hPa, as the RRC3 writes it, and the altitude is worked back from it, written in units of
/// `length_m`; the velocity is the climb rate run through `lag`, written in units of `speed_m_s`;
/// `keep` rows are written, all if `None`.
fn flight(
    top_m: f64,
    descent_m_s: f64,
    length_m: f64,
    speed_m_s: f64,
    lag: Lag,
    keep: Option<usize>,
) -> String {
    let (boost, coast, gravity) = (80.0, 12.0, 9.8);
    let boost_s = (top_m / (boost / 2.0 + boost * boost / (2.0 * coast))).sqrt();
    let burnout_m_s = boost * boost_s;
    let apogee_s = boost_s + burnout_m_s / coast;
    let track = |t: f64| -> (f64, f64) {
        let (height, rate) = if t < 0.0 {
            (0.0, 0.0)
        } else if t < boost_s {
            (boost * t * t / 2.0, boost * t)
        } else if t < apogee_s {
            let u = t - boost_s;
            (
                boost * boost_s * boost_s / 2.0 + burnout_m_s * u - coast * u * u / 2.0,
                burnout_m_s - coast * u,
            )
        } else {
            let u = t - apogee_s;
            let fall_s = descent_m_s / gravity;
            if u < fall_s {
                (top_m - gravity * u * u / 2.0, -gravity * u)
            } else {
                (
                    top_m - gravity * fall_s * fall_s / 2.0 - descent_m_s * (u - fall_s),
                    -descent_m_s,
                )
            }
        };
        if height <= 0.0 && t > 0.0 {
            (0.0, 0.0)
        } else {
            (height, rate)
        }
    };
    let mut text = "Time,Altitude,Pressure,Velocity,Temperature,Events,Voltages\n".to_owned();
    let pad_hpa = (pressure_hpa(0.0) * 10.0).round() / 10.0;
    let mut smoothed = 0.0;
    let mut landed_s = None;
    for row in 0_u32.. {
        let t = f64::from(row) * 0.05 - 1.0;
        let (height, rate) = track(t);
        if t > 1.0 && height == 0.0 {
            landed_s.get_or_insert(t);
        }
        if landed_s.is_some_and(|landed| t > landed + 3.0)
            || keep.is_some_and(|k| row as usize >= k)
        {
            break;
        }
        let velocity = match lag {
            Lag::Delay(delay_s) => track(t - delay_s).1,
            Lag::Smoothed(tau_s) => {
                smoothed += (rate - smoothed) * 0.05 / (tau_s + 0.05);
                smoothed
            }
        };
        let hpa = (pressure_hpa(height) * 10.0).round() / 10.0;
        let altitude = (height_m(hpa) - height_m(pad_hpa)) / length_m;
        text.push_str(&format!(
            "{:.2},{altitude:.2},{hpa:.1},{:.2},71.60, -,9.20\n",
            t + 1.0,
            velocity / speed_m_s
        ));
    }
    text
}

/// The unit the velocity was decided in, from its note; `None` if it was kept as written.
fn velocity_unit(log: &FlightLog) -> Option<String> {
    let decided: Vec<&String> = log
        .notes
        .iter()
        .filter(|n| n.starts_with("`Velocity` read in "))
        .collect();
    match decided.as_slice() {
        [note] => Some(
            note.trim_start_matches("`Velocity` read in ")
                .split(", from the altitude. ")
                .next()
                .unwrap_or_default()
                .to_owned(),
        ),
        _ => {
            note(log, "`Velocity` kept as written, its unit unknown: ");
            assert_eq!(log.channels[2].quantity, Quantity::Unrecognized);
            None
        }
    }
}

/// Flights in meters and km/h, and in feet and ft/s, 100 to 300 m up and coming down at 25 to
/// 40 m/s, their velocity one or two seconds late: each is decided right. ft/s and km/h are the
/// nearest two units, 9.7% apart, so these are the ones a lag could swap.
#[test]
fn a_late_velocity_is_decided_right() {
    for (length_m, speed_m_s, words) in [
        (1.0, 1.0 / 3.6, "kilometers per hour"),
        (FOOT_M, FOOT_M, "feet per second"),
    ] {
        for top_m in [100.0, 200.0, 300.0] {
            for descent_m_s in [25.0, 40.0] {
                for delay_s in [1.0, 2.0] {
                    let case = format!("{words}, {top_m} m, {descent_m_s} m/s, {delay_s} s late");
                    let text = flight(
                        top_m,
                        descent_m_s,
                        length_m,
                        speed_m_s,
                        Lag::Delay(delay_s),
                        None,
                    );
                    let log = import::read(text.as_bytes()).unwrap();
                    assert_eq!(log.format, LogFormat::Rrc3Csv);
                    assert_eq!(velocity_unit(&log).as_deref(), Some(words), "{case}");
                    note(&log, "`Time` read in seconds, from the step. ");
                    // The note gives the delay the fit found, to the 0.05 s step it searches.
                    let decided = note(&log, "`Velocity` read in ");
                    assert!(
                        decided.contains(&format!("as it was {delay_s:.2} s earlier")),
                        "{case}: {decided}"
                    );
                }
            }
        }
    }
}

/// The same flights with their velocity smoothed by a first-order filter of one or two seconds,
/// which rounds the apogee off the velocity's integral: each is decided right or kept as
/// written, never decided in the other unit.
#[test]
fn a_smoothed_velocity_is_never_decided_wrong() {
    let mut decided = 0;
    for (length_m, speed_m_s, words) in [
        (1.0, 1.0 / 3.6, "kilometers per hour"),
        (FOOT_M, FOOT_M, "feet per second"),
    ] {
        for top_m in [100.0, 200.0, 300.0] {
            for descent_m_s in [25.0, 40.0] {
                for tau_s in [1.0, 2.0] {
                    let text = flight(
                        top_m,
                        descent_m_s,
                        length_m,
                        speed_m_s,
                        Lag::Smoothed(tau_s),
                        None,
                    );
                    let log = import::read(text.as_bytes()).unwrap();
                    let unit = velocity_unit(&log);
                    assert!(
                        unit.as_deref().is_none_or(|unit| unit == words),
                        "{words}, {top_m} m, {descent_m_s} m/s, smoothed over {tau_s} s: {unit:?}"
                    );
                    decided += usize::from(unit.is_some());
                }
            }
        }
    }
    // Some are decided: the rule doesn't pass by leaving every one unknown.
    assert!(decided > 0);
}

/// A record that stops while the rocket still comes down fast, its velocity two seconds late:
/// the end could move the measure by the areas past what is allowed, so the velocity is kept as
/// written; and one that stops before coming halfway down.
#[test]
fn a_record_that_stops_early_leaves_the_velocity_unknown() {
    let full = flight(100.0, 40.0, 1.0, 1.0 / 3.6, Lag::Delay(2.0), None);
    let rows = full.lines().count() - 1;
    // The last 3 s on the ground and 0.75 s of the descent left out: about 30 m up.
    let early = flight(
        100.0,
        40.0,
        1.0,
        1.0 / 3.6,
        Lag::Delay(2.0),
        Some(rows - 75),
    );
    let log = import::read(early.as_bytes()).unwrap();
    assert_eq!(velocity_unit(&log), None);
    let kept = note(&log, "`Velocity` kept as written, its unit unknown: ");
    assert!(kept.contains("still moving"), "{kept}");
    // Stopped two seconds after apogee.
    let high = flight(300.0, 25.0, 1.0, 1.0 / 3.6, Lag::Delay(1.0), Some(220));
    let log = import::read(high.as_bytes()).unwrap();
    assert_eq!(velocity_unit(&log), None);
    let kept = note(&log, "`Velocity` kept as written, its unit unknown: ");
    assert!(kept.contains("of the way up the climb"), "{kept}");
}

/// The two public exports of #852, read where `refs/` holds them (they aren't committed): both
/// in feet, one's temperature °C by the other loggers on its flight (47.2 falling to 43.2), the
/// other's °F by the airport's air (69.8 to 70.52). The altitude's unit can't tell them apart, so
/// both are kept as written.
#[test]
#[allow(
    clippy::disallowed_methods,
    reason = "the test reads files under refs/; not the pure core"
)]
fn two_public_exports_in_feet_keep_their_temperature_as_written() {
    let refs = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../refs");
    let files = [
        (
            "research/public-logs-evidence-gaps/cache-b/volta/RRC3_FLIGHT_DATA_2025_IREC.csv",
            (47.2, 43.2),
        ),
        (
            "research/sl-weighed-mass-flights/github-usfsoar/RRC3_Flight_Data_2024-12-21.csv",
            (69.8, 70.52),
        ),
    ];
    for (file, (first, last)) in files {
        let Ok(bytes) = std::fs::read(refs.join(file)) else {
            println!("{file} isn't under refs/: not read");
            continue;
        };
        let log = import::read(&bytes).unwrap();
        assert_eq!(log.format, LogFormat::Rrc3Csv);
        note(&log, "`Altitude` read in feet, from the pressure: ");
        note(&log, "`Temperature` kept as written, its unit unknown. ");
        assert!(log.temperature_k.is_none(), "{file}");
        let temperature = log.channels.iter().find(|c| c.column == "Temperature");
        let temperature = temperature.unwrap();
        assert_eq!(temperature.quantity, Quantity::Unrecognized);
        let written: Vec<f64> = temperature
            .values
            .iter()
            .copied()
            .filter(|t| t.is_finite())
            .collect();
        assert!(!written.is_empty(), "{file}");
        assert_eq!((written[0], written[written.len() - 1]), (first, last));
    }
}

/// An RRC3's file as it writes one: the second before the rocket passes `arming_m` above the pad, 20
/// rows up to the one that did, then the rest, its altitude counted from the first of them. From
/// [`flight`], up from the pad at 80 m/s²; with it, how far its first row stands above the pad, m.
#[expect(
    clippy::unwrap_used,
    reason = "a test's helper: the file is one this file wrote"
)]
fn written_from_arming(top_m: f64, arming_m: f64) -> (String, f64) {
    let whole = flight(top_m, 25.0, 1.0, 1.0, Lag::Delay(0.0), None);
    let mut lines = whole.lines();
    let head = lines.next().unwrap();
    let rows: Vec<Vec<&str>> = lines.map(|line| line.split(',').collect()).collect();
    let height = |row: &[&str]| row[1].parse::<f64>().unwrap();
    let passed = rows.iter().position(|row| height(row) >= arming_m).unwrap();
    let from = passed - 19;
    let first_m = height(&rows[from]);
    let mut text = format!("{head}\n");
    for (k, row) in rows[from..].iter().enumerate() {
        let time_s = k as f64 * 0.05;
        text.push_str(&format!(
            "{time_s:.2},{:.2},{}\n",
            height(row) - first_m,
            row[2..].join(",")
        ));
    }
    (text, first_m)
}

/// An RRC3's altitudes stand on its file's first row, in the climb, so the readings place the pad below
/// it: at 300 ft less where the rocket was a second later, the manual's rule. The apogee is then the
/// one above the pad, where the file's own highest altitude is short by the climb before it. An
/// altimeter set to arm lower starts its file nearer the pad: the bound still holds the truth.
#[test]
fn the_pad_is_placed_below_a_file_that_starts_in_the_climb() {
    for top_m in [400.0, 1_500.0] {
        let (text, first_m) = written_from_arming(top_m, 91.44);
        assert!((10.0..25.0).contains(&first_m), "{first_m}");
        let log = import::read(text.as_bytes()).unwrap();
        assert_eq!(log.altitude_m[0], 0.0);
        let read = readings::read(&log);
        let pad_m = read.pad_altitude_m.unwrap();
        assert!((pad_m + first_m).abs() < 5.0, "{pad_m} against -{first_m}");
        let Reading::Read(apogee) = &read.apogee else {
            panic!("{:?}", read.apogee);
        };
        // Nor is its first row's pressure the pad's: that of the flight's own pad is.
        let whole = flight(top_m, 25.0, 1.0, 1.0, Lag::Delay(0.0), None);
        let on_it = readings::read(&import::read(whole.as_bytes()).unwrap());
        let above_sea_m = |read: &readings::Readings| read.pad_pressure_altitude.unwrap().height_m;
        assert!((above_sea_m(&read) - above_sea_m(&on_it)).abs() < 5.0);
        let short_m = top_m - log.altitude_m.iter().copied().fold(f64::MIN, f64::max);
        assert!(short_m > 10.0, "{short_m}");
        assert!((apogee.height_m - top_m).abs() < 5.0, "{apogee:?}");
        assert!((apogee.height_m - top_m).abs() <= apogee.bound_m);
        // The rocket had left the pad: the file can't say when.
        assert_eq!(read.liftoff.reason(), Some(readings::Reason::ShortPad));
        let Reading::Withheld(why) = &read.liftoff else {
            unreachable!()
        };
        assert!(why.detail.contains("starts in the climb"), "{}", why.detail);
        // Smoothed, it stands on the same pad.
        let smooth = smoother::smooth(&log).unwrap();
        let highest = smooth.height_m.iter().copied().fold(f64::MIN, f64::max);
        assert!((highest - top_m).abs() < 10.0, "{highest}");
        let sd_m = smooth.height_sd_m.iter().copied().fold(f64::MAX, f64::min);
        assert!(sd_m > 6.0, "{sd_m}: the pad's error is in every height's");
        assert!(smooth.health.assumed_pad);
        // Its start is the file's first row, and its bound reaches back to the true liftoff, at 80 m/s².
        assert!(smooth.liftoff.bound_s >= (2.0 * first_m / 80.0).sqrt());

        // Armed at 100 ft, the same rocket is on the pad at its file's first row and leaves it right after: too soon for the rows
        // to show, so it reads high, within its bound, and gets no liftoff.
        let (text, first_m) = written_from_arming(top_m, 30.48);
        assert!(first_m < 1.0, "{first_m}");
        let read = readings::read(&import::read(text.as_bytes()).unwrap());
        assert_eq!(read.liftoff.reason(), Some(readings::Reason::ShortPad));
        let Reading::Read(apogee) = &read.apogee else {
            panic!("{:?}", read.apogee);
        };
        let off_m = apogee.height_m - top_m;
        assert!((50.0..65.0).contains(&off_m), "{off_m}");
        assert!(off_m <= apogee.bound_m, "{apogee:?}");
        let interval = apogee.height_interval_m.unwrap();
        assert!(
            interval.low <= top_m && top_m <= interval.high,
            "{apogee:?}"
        );
    }
    // Armed at 100 ft, a rocket at 60 m/s² has just left the pad by the file's first row, which can't show that: it goes by the
    // rule and reads high, within its bound. One at 120 m/s² starts its file on the pad, and its first rows place it.
    for (boost_m_s2, on_the_pad) in [(60.0, false), (120.0, true)] {
        let (up, top_s) = flown(boost_m_s2, 1.2, 300.0);
        let (log, first_m) = armed_at(&up, 100.0, top_s + 40.5, |_| 0.0).unwrap();
        assert!(first_m < 0.5, "{first_m}");
        let read = readings::read(&log);
        assert_eq!(read.liftoff.reason().is_none(), on_the_pad, "{boost_m_s2}");
        assert_eq!(read.pad_placed_within_m.is_none(), on_the_pad);
        let Reading::Read(apogee) = &read.apogee else {
            panic!("{:?}", read.apogee);
        };
        let off_m = apogee.height_m - 300.0;
        let near = if on_the_pad { -5.0..5.0 } else { 50.0..65.0 };
        assert!(near.contains(&off_m), "{boost_m_s2}: {off_m}");
        assert!(off_m.abs() <= apogee.bound_m, "{apogee:?}");
        let interval = apogee.height_interval_m.unwrap();
        assert!(
            interval.low <= 300.0 && 300.0 <= interval.high,
            "{apogee:?}"
        );
    }
}

/// Three slow to quick flights to about 250, 272 and 641 m, written as an RRC3 writes one armed at 300,
/// 200 and 100 ft. Whichever it was set to, the apogee's bound and its 90% interval hold the true one. Set
/// as it ships, the apogee is within 5 m; counted from the first row, the first two would be low by more than
/// the bound a reading with no pad's error gives.
#[test]
fn an_apogees_bound_holds_the_truth_at_every_arming_altitude() {
    // Net acceleration, burn time and true apogee: a boost from rest, then a coast slowed evenly to its top.
    for (boost_m_s2, burn_s, top_m) in [
        (20.0, 3.1, 250.1),
        (40.0, 1.8, 272.2),
        (60.0, 2.2, 640.7_f64),
    ] {
        let (up, top_s) = flown(boost_m_s2, burn_s, top_m);
        for arming_ft in [300.0, 200.0, 100.0_f64] {
            let (log, first_m) =
                armed_at(&up, arming_ft, top_s + top_m / 8.0 + 3.0, |_| 0.0).unwrap();
            let case = format!("{top_m} m armed at {arming_ft} ft, from {first_m:.1} m");
            let read = readings::read(&log);
            let Reading::Read(apogee) = &read.apogee else {
                panic!("{case}: {:?}", read.apogee);
            };
            let off_m = apogee.height_m - top_m;
            assert!(off_m.abs() <= apogee.bound_m, "{case}: {apogee:?}");
            let interval = apogee.height_interval_m.unwrap();
            assert!(
                interval.low <= top_m && top_m <= interval.high,
                "{case}: {apogee:?}"
            );
            // So does the one corrected for the day's air, cold, standard or hot: the pad's error isn't the air's.
            for pad_temperature_k in [265.15, 288.15, 310.15] {
                let given = readings::GivenAir {
                    pad_temperature_k,
                    pad_pressure_pa: Some(101_325.0),
                };
                let air = readings::known_air(&read, given).unwrap();
                let readings::Corrected::Read { value, interval } = air.apogee_height_m else {
                    panic!("{case}: {:?}", air.apogee_height_m);
                };
                let true_m = top_m * value / apogee.height_m;
                assert!(
                    interval.low <= true_m && true_m <= interval.high,
                    "{case} at {pad_temperature_k} K: {true_m} not in {interval:?}"
                );
            }
            // Low is the flattering side of a waiver's ceiling: no setting reads more than half a row's climb low.
            assert!(off_m > -3.0, "{case}: {off_m}");
            if arming_ft == 300.0 {
                assert!(off_m < 5.0, "{case}: {off_m}");
                assert!(first_m > 15.0, "{case}");
            } else {
                // Armed at 100 ft, the quickest has just left the pad by its first row, so it goes by the rule too.
                assert!(off_m > 25.0, "{case}: {off_m}");
            }
            assert_eq!(
                read.liftoff.reason(),
                Some(readings::Reason::ShortPad),
                "{case}"
            );
            assert_eq!(
                read.flight_time.reason(),
                Some(readings::Reason::ShortPad),
                "{case}"
            );
        }
    }
}

/// A flight's height above the pad at a time from liftoff, and when it tops out: a boost from rest at a net
/// `boost_m_s2` for `burn_s`, a coast slowed evenly to `top_m`, and 8 m/s down to the ground.
fn flown(boost_m_s2: f64, burn_s: f64, top_m: f64) -> (impl Fn(f64) -> f64, f64) {
    let out_m = 0.5 * boost_m_s2 * burn_s * burn_s;
    let speed = boost_m_s2 * burn_s;
    let slows = speed * speed / (2.0 * (top_m - out_m));
    let top_s = burn_s + speed / slows;
    let up = move |t: f64| {
        if t < burn_s {
            0.5 * boost_m_s2 * t.max(0.0).powi(2)
        } else if t < top_s {
            top_m - 0.5 * slows * (top_s - t).powi(2)
        } else {
            (top_m - 8.0 * (t - top_s)).max(0.0)
        }
    };
    (up, top_s)
}

/// What an RRC3 armed at `arming_ft` writes of the flight `up`, with `off_m` added to each row, and how far up
/// its first row is: 20 samples to the one that passes that altitude, then the rest, to `end_s`. `None` of a
/// flight that never passes it.
fn armed_at(
    up: impl Fn(f64) -> f64,
    arming_ft: f64,
    end_s: f64,
    mut off_m: impl FnMut(usize) -> f64,
) -> Option<(FlightLog, f64)> {
    let passes = |row: &i32| up(f64::from(*row) * 0.05) >= arming_ft * FOOT_M;
    let passed = (0..2_000).find(passes)?;
    let from_s = f64::from(passed - 19) * 0.05;
    let first_m = up(from_s);
    let whole = flight(400.0, 25.0, 1.0, 1.0, Lag::Delay(0.0), None);
    let mut log = import::read(whole.as_bytes()).ok()?;
    log.channels.clear();
    (log.temperature_k, log.battery_v, log.vertical_speed_m_s) = (None, None, None);
    log.time_s = (0..)
        .map(|row| f64::from(row) * 0.05)
        .take_while(|t| from_s + t < end_s)
        .collect();
    let rows: Vec<f64> = (0..log.time_s.len())
        .map(|row| up(from_s + log.time_s[row]) + off_m(row))
        .collect();
    log.altitude_m = rows.iter().map(|h| h - rows[0]).collect();
    Some((log, first_m))
}

/// A slow rocket in the climb whose noise, or one high first row, leaves its next rows near zero isn't taken for one
/// on the pad where its file starts over 5 m up: that would read its apogee low by the climb before the file, and say nothing (#2212). At every
/// setting, 10 ft apart, with a barometer's 0.6 and 0.8 m of noise or a first row 1 to 3 m high, the bound holds
/// the true apogee.
#[test]
fn a_noisy_slow_climb_is_never_taken_for_the_pad() {
    let mut state = 0x9E37_79B9_7F4A_7C15_u64;
    // A sum of 12 uniform draws, less 6: near enough to a normal draw of standard deviation 1.
    let mut normal = move || {
        (0..12).fold(-6.0, |sum, _| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            sum + (state >> 11) as f64 / (1_u64 << 53) as f64
        })
    };
    let (mut read_ones, mut placed) = (0, 0);
    // Net acceleration, burn time and true apogee.
    for (boost_m_s2, burn_s, top_m) in [
        (12.0, 3.2, 110.0),
        (14.0, 3.3, 170.0),
        (20.0, 2.0, 130.0),
        (20.0, 3.1, 250.1_f64),
    ] {
        let (up, top_s) = flown(boost_m_s2, burn_s, top_m);
        for setting in 10..=30 {
            let arming_ft = 10.0 * f64::from(setting);
            let files = [1.0, 1.5, 2.0, 2.5, 3.0]
                .map(|high_m| (high_m, 0.0))
                .into_iter()
                .chain([0.6, 0.8].into_iter().flat_map(|sd_m| [(0.0, sd_m); 8]));
            for (high_m, sd_m) in files {
                let off = |row: usize| if row == 0 { high_m } else { 0.0 } + sd_m * normal();
                let (log, first_m) = armed_at(&up, arming_ft, top_s + 8.0, off).unwrap();
                let read = readings::read(&log);
                let case = format!("{top_m} m armed at {arming_ft} ft, {high_m} m, {sd_m} m");
                if first_m > 5.0 {
                    assert!(
                        read.liftoff.reason().is_some(),
                        "{case}: {:?}",
                        read.liftoff
                    );
                    placed += 1;
                }
                if let Reading::Read(apogee) = &read.apogee {
                    read_ones += 1;
                    let off_m = apogee.height_m - top_m;
                    assert!(off_m.abs() <= apogee.bound_m, "{case}: {off_m}, {apogee:?}");
                }
            }
        }
    }
    assert!(read_ones > 1_000 && placed > 1_000, "{read_ones}, {placed}");
}

/// The pad is placed to within some meters, and ground isn't level, so a rocket may come to rest further above it
/// than the landing's mark allows. So its landing is read on the ground the file
/// ends on, wherever that lies in the pad's error; and nowhere else. On these flights, ground above the file's first row is out of it, as the
/// rocket was already climbing there: armed low, a file starts near the pad, and only a rise shows such ground.
#[test]
fn landing_is_read_on_the_ground_a_file_rests_on() {
    // The flight falls on at its 25 m/s past the pad's level to ground below it, and stops on ground above it.
    let land = |text: &str, pad_m: f64, ground_m: f64| {
        let mut log = import::read(text.as_bytes()).unwrap();
        let top = (0..log.altitude_m.len())
            .max_by(|a, b| log.altitude_m[*a].total_cmp(&log.altitude_m[*b]))
            .unwrap();
        let (mut level_s, mut down_s) = (None, None);
        for (time_s, height_m) in log.time_s.iter().zip(&mut log.altitude_m).skip(top) {
            if *height_m <= pad_m + 0.5 {
                *height_m = pad_m - 25.0 * (time_s - *level_s.get_or_insert(*time_s));
            }
            if *height_m <= ground_m {
                down_s.get_or_insert(*time_s);
                *height_m = ground_m;
            }
        }
        (readings::read(&log), down_s.unwrap(), log)
    };
    let mut read_on_it = 0;
    for top_m in [400.0, 1_500.0] {
        for arming_m in [45.72, 60.96, 91.44] {
            let (text, first_m) = written_from_arming(top_m, arming_m);
            let mut level_bound_s = f64::NAN;
            for off_m in [-10.0, 0.0, 12.0] {
                let case = format!("{top_m} m, armed at {arming_m} m, {off_m} m off");
                let (read, down_s, _) = land(&text, -first_m, off_m - first_m);
                if off_m > first_m {
                    let reason = read.landing.reason();
                    assert_eq!(reason, Some(readings::Reason::EndsBeforeLanding), "{case}");
                    continue;
                }
                read_on_it += 1;
                let Reading::Read(landing) = &read.landing else {
                    panic!("{case}: {:?}", read.landing);
                };
                let late_s = landing.time_s - down_s;
                assert!(
                    late_s.abs() <= landing.bound_s,
                    "{case}: {landing:?}, {late_s}"
                );
                assert!(late_s.abs() < 0.5, "{case}: {late_s}");
                // Ground above the pad may still have been to fall to, so the bound holds that fall: 12 m of it at 25 m/s
                // is 0.48 s, less what the pad placed is off.
                if off_m == 0.0 {
                    level_bound_s = landing.bound_s;
                } else if off_m > 0.0 {
                    assert!(
                        landing.bound_s - level_bound_s > 0.2,
                        "{case}: {landing:?}, {level_bound_s} s on the pad's level"
                    );
                }
            }
        }
    }
    assert!(read_on_it >= 13, "{read_on_it}");
    // 40 m up is no ground the pad's error reaches, nor is a slow fall a rest.
    let (text, first_m) = written_from_arming(1_500.0, 91.44);
    let (read, _, log) = land(&text, -first_m, 40.0);
    assert_eq!(
        read.landing.reason(),
        Some(readings::Reason::EndsBeforeLanding)
    );
    let falling = |m_s: f64| {
        let mut log = log.clone();
        let end_s = log.time_s.last().unwrap();
        for (time_s, height_m) in log.time_s.iter().zip(&mut log.altitude_m) {
            if end_s - time_s <= 4.0 {
                *height_m = 14.0 - first_m + m_s * (end_s - time_s);
            }
        }
        readings::read(&log).landing.reason()
    };
    assert_eq!(falling(0.0), None);
    assert_eq!(falling(2.0), Some(readings::Reason::EndsBeforeLanding));
}

/// A file that opens in a surge of pressure, begun by its first row and past by its 17th, reads
/// every later height far above that row, and passes the arming altitude too soon. One of the project's
/// sample files does. Nothing in it places the pad, so every height is withheld.
#[test]
fn a_file_that_opens_in_a_surge_has_its_heights_withheld() {
    let (text, _) = written_from_arming(1_500.0, 91.44);
    let mut log = import::read(text.as_bytes()).unwrap();
    assert!(readings::read(&log).apogee.reason().is_none());
    for (row, height_m) in log.altitude_m.iter_mut().enumerate().skip(1) {
        *height_m += if row < 16 { -20.0 * row as f64 } else { 250.0 };
    }
    let read = readings::read(&log);
    assert_eq!(
        read.apogee.reason(),
        Some(readings::Reason::DisturbedPad),
        "{:?}",
        read.apogee
    );
    let Reading::Withheld(why) = &read.apogee else {
        unreachable!()
    };
    assert!(why.detail.contains("arming altitude"), "{}", why.detail);
    assert_eq!(read.max_speed.reason(), read.apogee.reason());
    assert_eq!(read.liftoff.reason(), read.apogee.reason());
    assert_eq!(read.pad_altitude_m, None);
    assert!(smoother::smooth(&log).is_err());
}

/// A file thinned to 10 samples a second has its 20th row 2 s in, not one, so every height is withheld. So has one whose clock is ten times too slow, and nothing is smoothed.
#[test]
fn a_file_off_the_20_hz_clock_has_its_heights_withheld() {
    let (text, _) = written_from_arming(400.0, 91.44);
    let whole = import::read(text.as_bytes()).unwrap();
    let mut thinned = whole.clone();
    let mut slow = whole.clone();
    (
        thinned.temperature_k,
        thinned.battery_v,
        thinned.vertical_speed_m_s,
    ) = (None, None, None);
    for channel in &mut thinned.channels {
        channel.time_s = channel.time_s.iter().step_by(2).copied().collect();
        channel.values = channel.values.iter().step_by(2).copied().collect();
    }
    thinned.time_s = whole.time_s.iter().step_by(2).copied().collect();
    thinned.altitude_m = whole.altitude_m.iter().step_by(2).copied().collect();
    slow.time_s.iter_mut().for_each(|t| *t *= 10.0);
    for (what, log) in [("thinned", thinned), ("slow", slow)] {
        let read = readings::read(&log);
        let Reading::Withheld(why) = &read.apogee else {
            panic!("{what}: {:?}", read.apogee);
        };
        assert_eq!(why.reason, readings::Reason::DisturbedPad, "{what}");
        assert!(why.detail.contains("0.05 s apart"), "{}", why.detail);
        assert!(read.liftoff.reason().is_some() && read.flight_time.reason().is_some());
        assert!(smoother::smooth(&log).is_err(), "{what}");
    }
}

/// A file whose heights dip after its first row, or that has lost its first rows, says so in the words its liftoff
/// is withheld with, and neither puts a height on what it can't tell. A dipped one isn't smoothed.
#[test]
fn liftoffs_words_say_what_the_first_rows_show() {
    let (text, _) = written_from_arming(1_500.0, 91.44);
    let whole = import::read(text.as_bytes()).unwrap();
    let words = |log: &hpr_flightdata::log::FlightLog| match readings::read(log).liftoff {
        Reading::Withheld(why) => (why.reason, why.detail),
        Reading::Read(liftoff) => panic!("{liftoff:?}"),
    };
    let mut dipped = whole.clone();
    for (row, height_m) in dipped.altitude_m.iter_mut().enumerate().take(9).skip(1) {
        *height_m -= 20.0 * row.min(9 - row) as f64;
    }
    let (reason, detail) = words(&dipped);
    assert_eq!(reason, readings::Reason::DisturbedPad, "{detail}");
    assert!(detail.contains("after liftoff"), "{detail}");
    assert!(smoother::smooth(&dipped).is_err());
    let mut trimmed = whole.clone();
    trimmed.channels.clear();
    (
        trimmed.temperature_k,
        trimmed.battery_v,
        trimmed.vertical_speed_m_s,
    ) = (None, None, None);
    trimmed.time_s.drain(..3);
    trimmed.altitude_m.drain(..3);
    let (reason, detail) = words(&trimmed);
    assert_eq!(reason, readings::Reason::ShortPad, "{detail}");
    assert!(detail.contains("missing or too few"), "{detail}");
}

/// A file whose first rows stand level, then jump, holds a disturbance there and not a pad: by its format it starts
/// in the climb. The pad is still placed by the arming altitude, not on
/// those rows; and where the jump passes that altitude too soon, nowhere.
#[test]
fn level_first_rows_are_not_a_pad() {
    let (text, first_m) = written_from_arming(1_500.0, 91.44);
    let climb = import::read(text.as_bytes()).unwrap();
    for (level, placed) in [(12, true), (15, true), (17, false)] {
        let mut log = climb.clone();
        let by_m = if placed { 0.0 } else { 40.0 };
        for (row, height_m) in log.altitude_m.iter_mut().enumerate() {
            *height_m = if row < level { 0.0 } else { *height_m + by_m };
        }
        let read = readings::read(&log);
        if placed {
            let pad_m = read.pad_altitude_m.unwrap();
            assert!((pad_m + first_m).abs() < 5.0, "{level}: {pad_m}");
            let Reading::Read(apogee) = &read.apogee else {
                panic!("{:?}", read.apogee);
            };
            assert!(
                (apogee.height_m - 1_500.0).abs() <= apogee.bound_m,
                "{apogee:?}"
            );
            assert_eq!(read.liftoff.reason(), Some(readings::Reason::ShortPad));
        } else {
            assert_eq!(read.apogee.reason(), Some(readings::Reason::DisturbedPad));
        }
    }
}

/// A rocket so quick that the pad may lie at the file's first row still left it before the file: its
/// first rows, within a barometer's noise of there, aren't the pad's. One of the project's sample files
/// starts so.
#[test]
fn a_files_first_rows_are_never_taken_for_the_pad() {
    let text = flight(400.0, 25.0, 1.0, 1.0, Lag::Delay(0.0), None);
    let mut log = import::read(text.as_bytes()).unwrap();
    // 100 m in the first 19 rows, slowly at first, then a coast at 60 m/s² and a fall at 25 m/s.
    let (climb_s, top_s) = (0.95, 0.95 + 300.0 / 0.95 / 60.0);
    let up = |t: f64| {
        let speed = 300.0 / climb_s;
        if t < climb_s {
            100.0 * (t / climb_s).powi(3)
        } else if t < top_s {
            100.0 + speed * (t - climb_s) - 30.0 * (t - climb_s).powi(2)
        } else {
            (100.0 + speed * speed / 120.0 - 25.0 * (t - top_s)).max(0.0)
        }
    };
    log.channels.clear();
    (log.temperature_k, log.battery_v, log.vertical_speed_m_s) = (None, None, None);
    (log.time_s, log.altitude_m) = (0..1_000)
        .map(|row| f64::from(row) * 0.05)
        .map(|t| (t, up(t)))
        .unzip();
    let read = readings::read(&log);
    assert_eq!(read.pad_altitude_m, Some(0.0));
    let on_it = log.altitude_m.iter().take_while(|h| **h < 2.5).count();
    assert!(on_it > 4, "{on_it}");
    assert_eq!(read.liftoff.reason(), Some(readings::Reason::ShortPad));
    assert_eq!(read.flight_time.reason(), Some(readings::Reason::ShortPad));
    // The smoother still has a time to start from.
    assert!(smoother::smooth(&log).is_ok());
}
