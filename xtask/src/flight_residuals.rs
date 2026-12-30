//! `cargo xtask real-flights` also writes each public flight's residuals against its simulation
//! (M7.3a, ADR-314): `validation/reports/flight-residuals.{json,md}`.
//!
//! Each flight is flown as `real-flights` flies it, from the example's thrust file and rail, in
//! its ERA5 air and wind and on hpr's own drag, here down to the ground. Its log and the flight go
//! to `hpr_forensics::residuals`. The report keeps each flight's summaries and readings, not its
//! samples: `hpr compare` prints those for a log of your own. The logs are under the gitignored
//! `refs/`, so CI holds only the page to the committed data (below).

use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use hpr_flightdata::log::FlightLog;
use hpr_flightdata::readings::Readings;
use hpr_flightdata::smoother::{self, SmootherIssue};
use hpr_flightdata::timeline::{Cell, What};
use hpr_flightdata::{custom, import, readings};
use hpr_forensics::residuals::{
    self, Comparison, HeightKind, Phase, ResidualsError, Row, Simulated, Speed, Summary, Track,
};
use hpr_sim::{Device, DeviceDrag, FlightSettings, Simulation, Trigger};
use hpr_validate::known_issues::{self, Warning};
use hpr_validate::real_flight::{
    Altimeter, ERA5_CREDIT, FLIGHTS, FileRead, ROCKETPY, RealFlight, example_thrust, launch_day,
    parse_thrust, rail_of, read_bytes, rocket_on_curve, sha256_hex,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The report's data.
pub const REPORT_JSON: &str = "validation/reports/flight-residuals.json";
/// The report's page.
pub const REPORT_MD: &str = "validation/reports/flight-residuals.md";
/// The column mappings RocketPy's logs are read by.
const MAPPINGS: &str = "validation/fixtures/logs/rocketpy-mappings";
/// How far two runs' numbers may differ for `--check`: only a float's print and read.
const REPRODUCES_WITHIN: f64 = 1e-6;

/// One flight's residuals, without its samples.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FlightResiduals {
    /// The flight's id, as in `real-flights`.
    pub id: String,
    /// Its title.
    pub title: String,
    /// The altimeter's kind, as in `real-flights`.
    pub altimeter: String,
    /// The files read, with their hashes.
    pub files: Vec<FileRead>,
    /// The log's samples read.
    pub log_rows: usize,
    /// What the log's height was taken to stand for.
    pub height_read_as: HeightKind,
    /// How well the clocks are lined up, s.
    pub clock_bound_s: f64,
    /// Whether the log reads a landing: otherwise the residuals stop at its end.
    pub reaches_landing: bool,
    /// Whether the example gives parachutes to fly its descent with: without them only the
    /// ascent is compared.
    pub descent_flown: bool,
    /// The log's samples after the simulated flight had ended.
    pub past_simulation: usize,
    /// The height's residuals by phase, m.
    pub height_m: Vec<Summary>,
    /// The speed's by phase, m/s, if the smoother reads the log.
    pub speed_m_s: Option<Vec<Summary>>,
    /// Why the smoother doesn't read it.
    pub speed_withheld: Option<String>,
    /// The smoothed apogee, m above the pad, where it lies past the reading's own bound (#1073):
    /// the smoothed track, and so its speeds, have gone wrong somewhere.
    pub smoothed_apogee_past_bound_m: Option<f64>,
    /// Each reading beside the simulation's.
    pub rows: Vec<Row>,
}

/// A flight whose log gives no liftoff to line the clocks up by, and so no residuals.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NotCompared {
    /// The flight's id, as in `real-flights`.
    pub id: String,
    /// Its title.
    pub title: String,
    /// Why the log's liftoff is withheld, in the reader's words.
    pub detail: String,
}

/// The report.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Report {
    /// The flights compared.
    pub flights: Vec<FlightResiduals>,
    /// Those flown and not compared.
    pub not_compared: Vec<NotCompared>,
}

/// A public flight's log and its simulated flight, read and flown as the report's are.
pub(crate) struct Flown {
    /// The files read, with their hashes.
    files: Vec<FileRead>,
    /// The log.
    pub(crate) log: FlightLog,
    /// Its readings.
    pub(crate) read: Readings,
    /// The simulated flight, to the ground.
    pub(crate) simulated: Simulated,
    /// What the log's height stands for.
    pub(crate) height_read_as: HeightKind,
    /// Whether that is taken without evidence of how the height was made.
    pub(crate) height_assumed: bool,
}

/// Reads `flight`'s log and flies its design to the ground.
pub(crate) fn flown(root: &Path, flight: &RealFlight) -> Result<Flown, String> {
    let failed = |error: &dyn std::fmt::Display| format!("{}: {error}", flight.id);
    let mut files = Vec::new();
    let mut read = |relative: String, what: &'static str| -> Result<Vec<u8>, String> {
        let bytes = read_bytes(root, &relative, what).map_err(|error| failed(&error))?;
        files.push(FileRead {
            sha256: sha256_hex(&bytes),
            path: relative,
        });
        Ok(bytes)
    };
    let log_bytes = read(
        format!("{ROCKETPY}/data/rockets/{}", flight.log.file),
        "reading a flight log",
    )?;
    let log = flight_log(root, flight, &log_bytes).map_err(|error| failed(&error))?;
    let read_log = readings::read(&log);

    let (thrust_path, burn, reshape) =
        example_thrust(root, flight).map_err(|error| failed(&error))?;
    let thrust_bytes = read(thrust_path.clone(), "reading a thrust file")?;
    let (curve, _) = parse_thrust(
        flight.id,
        &thrust_path,
        &String::from_utf8_lossy(&thrust_bytes),
        burn,
        reshape,
    )
    .map_err(|error| failed(&error))?;
    let design_path = format!("validation/designs/{}.json", flight.design);
    let design_bytes = read(design_path.clone(), "reading a design")?;
    let design: Value = serde_json::from_slice(&design_bytes).map_err(|error| failed(&error))?;
    let rocket = rocket_on_curve(flight, &design, &design_path, &thrust_path, &curve)
        .map_err(|error| failed(&error))?;
    let weather_path = format!("{ROCKETPY}/data/weather/{}", flight.weather);
    let weather_bytes = read(weather_path.clone(), "reading an ERA5 file")?;
    let (environment, _) =
        launch_day(flight, &weather_path, &weather_bytes).map_err(|error| failed(&error))?;

    let simulation = Simulation::new(
        &rocket,
        "example",
        environment.clone(),
        rail_of(flight),
        FlightSettings::default(),
    )
    .map_err(|error| failed(&error))?
    .with_recovery(devices(flight.id))
    .map_err(|error| failed(&error))?;
    let mut track = Track::new();
    simulation.run(&mut track).map_err(|error| failed(&error))?;
    let simulated = track
        .simulated(&environment)
        .map_err(|error| failed(&error))?;
    let height_read_as = match flight.log.altimeter {
        Altimeter::Height(_) => HeightKind::Geometric,
        Altimeter::Barometric(_) | Altimeter::AssumedBarometric(_) => HeightKind::Barometric,
    };
    Ok(Flown {
        files,
        log,
        read: read_log,
        simulated,
        height_read_as,
        height_assumed: matches!(flight.log.altimeter, Altimeter::AssumedBarometric(_)),
    })
}

/// Flies `flight` to the ground and sets its log against it, or says why its log can't be.
fn fly(root: &Path, flight: &RealFlight) -> Result<Result<FlightResiduals, NotCompared>, String> {
    let Flown {
        files,
        log,
        read,
        simulated,
        height_read_as,
        height_assumed: _,
    } = flown(root, flight)?;
    match residuals::compare(&log, &read, &simulated, Some(height_read_as)) {
        Ok(comparison) => {
            let past_bound_m = smoother::smooth(&log)
                .ok()
                .filter(|smoothed| {
                    smoothed
                        .issues()
                        .contains(&SmootherIssue::ApogeePastReadingBound)
                })
                .and_then(|smoothed| Some(smoothed.at(smoothed.apogee_time_s)?.height_m));
            Ok(Ok(row(
                flight,
                files,
                log.time_s.len(),
                past_bound_m,
                comparison,
            )))
        }
        // ADR-473: a log written from launch may show no pad but its own first samples.
        Err(ResidualsError::LogLiftoff(detail)) => Ok(Err(NotCompared {
            id: flight.id.to_owned(),
            title: flight.title.to_owned(),
            detail,
        })),
        Err(error) => Err(format!("{}: {error}", flight.id)),
    }
}

/// The example's parachutes, as its notebook adds them: a name, its `C_d S` in m², its trigger
/// height (`None` at apogee) and its lag in s. Notebooks state these, the designs don't, as
/// `real-flights` flies only up to apogee. `cavour_flight_sim.ipynb` adds none, and says so. Lince
/// keeps the design's mass, its payload on board, under the main body's canopy; the notebook splits
/// that payload off under a canopy of its own.
type Chute = (&'static str, f64, Option<f64>, f64);
const CHUTES: [(&str, &[Chute]); 7] = [
    // `bella_lui_flight_sim.ipynb`: `CdS_drogue` π/4, `lag_rec` 1.
    (
        "bella-lui",
        &[("Drogue", std::f64::consts::FRAC_PI_4, None, 1.0)],
    ),
    // `validation/fixtures/recovery/rocketpy-descent.json`, from `ndrt_2020_flight_sim.ipynb`.
    (
        "ndrt-2020",
        &[
            ("Drogue", 0.437_795_261_940_237_93, None, 1.0),
            ("Main", 16.052_492_937_808_73, Some(167.64), 1.0),
        ],
    ),
    // `prometheus_2022_flight_sim.ipynb`: 1.6π(0.3048)² and 2.2π(0.9144)², no lag.
    (
        "prometheus-2022",
        &[
            ("Drogue", 0.466_981_612_736_253_94, None, 0.0),
            ("Main", 5.778_897_457_611_142_5, Some(457.2), 0.0),
        ],
    ),
    // `juno3_flight_sim.ipynb`: one canopy.
    ("juno-iii", &[("Drogue", 0.885, None, 0.5)]),
    ("cavour", &[]),
    // `genesis_flight_sim.ipynb`.
    (
        "genesis",
        &[
            ("Drogue", 0.285_005_285_533_666, None, 1.0),
            ("Main", 1.1, Some(870.0), 1.0),
        ],
    ),
    // `lince_flight_sim.ipynb`: `LincePostDeploy`'s.
    ("lince", &[("Main", 3.9, None, 0.0)]),
];

/// The readings past apogee, which mean nothing against a flight flown without its parachutes.
const PAST_APOGEE: [What; 4] = [
    What::FlightTime,
    What::DrogueRate,
    What::MainOpening,
    What::MainRate,
];

/// `id`'s chutes.
fn chutes(id: &str) -> &'static [Chute] {
    CHUTES
        .iter()
        .find(|(flight, _)| *flight == id)
        .map_or(&[], |(_, chutes)| chutes)
}

/// `id`'s recovery, each canopy released by the next.
fn devices(id: &str) -> Vec<Device> {
    let chutes = chutes(id);
    chutes
        .iter()
        .enumerate()
        .map(|(index, &(name, cd_s_m2, height, lag_s))| {
            let trigger = match height {
                Some(height_above_ground_m) => Trigger::Altitude {
                    height_above_ground_m,
                },
                None => Trigger::Apogee,
            };
            let device =
                Device::new(name, DeviceDrag::DragArea { cd_s_m2 }, trigger).with_lag_s(lag_s);
            if index + 1 < chutes.len() {
                device.with_release_by(index + 1)
            } else {
                device
            }
        })
        .collect()
}

/// The whole log, as `hpr compare` reads it: by its format's own reader, or by the mapping
/// `analyze_writes_a_ghost_of_each_of_rocketpys_logs` reads it by.
pub(crate) fn flight_log(
    root: &Path,
    flight: &RealFlight,
    bytes: &[u8],
) -> Result<FlightLog, String> {
    let stem = flight.log.file.trim_end_matches(".csv").replace('/', "-");
    let mapping = root.join(format!("{MAPPINGS}/{stem}.json"));
    if !mapping.exists() {
        return import::read_one(bytes, None, None).map_err(|error| error.to_string());
    }
    let text = fs::read_to_string(&mapping).map_err(|error| error.to_string())?;
    let mapping = custom::mapping_from_json(&text).map_err(|error| error.to_string())?;
    custom::read_by_mapping(bytes, &mapping, None).map_err(|error| error.to_string())
}

/// The report's row for a comparison.
fn row(
    flight: &RealFlight,
    files: Vec<FileRead>,
    log_rows: usize,
    smoothed_apogee_past_bound_m: Option<f64>,
    comparison: Comparison,
) -> FlightResiduals {
    let descent_flown = !chutes(flight.id).is_empty();
    let ascent = |phases: Vec<Summary>| -> Vec<Summary> {
        phases
            .into_iter()
            .filter(|summary| descent_flown || summary.phase != Phase::Descent)
            .collect()
    };
    let (speed_m_s, speed_withheld) = match comparison.speed_m_s {
        Speed::Read(speed) => (Some(ascent(speed.phases)), None),
        Speed::Withheld { detail } => (None, Some(detail)),
    };
    FlightResiduals {
        id: flight.id.to_owned(),
        title: flight.title.to_owned(),
        altimeter: flight.log.altimeter.kind().to_owned(),
        files,
        log_rows,
        height_read_as: comparison.height_read_as,
        clock_bound_s: comparison.clock.bound_s,
        reaches_landing: comparison.reaches_landing,
        descent_flown,
        past_simulation: if descent_flown {
            comparison.height_m.past_simulation
        } else {
            0
        },
        height_m: ascent(comparison.height_m.phases),
        speed_m_s,
        speed_withheld,
        smoothed_apogee_past_bound_m,
        rows: comparison
            .rows
            .into_iter()
            .filter(|row| descent_flown || !PAST_APOGEE.contains(&row.what))
            .collect(),
    }
}

/// A phase's name on the page.
fn phase_name(phase: Phase) -> &'static str {
    match phase {
        Phase::Boost => "boost",
        Phase::Coast => "coast",
        Phase::Ascent => "ascent",
        Phase::Descent => "descent",
        Phase::Flight => "flight",
    }
}

/// A reading's name and unit on the page.
fn what_name(what: What) -> (&'static str, &'static str) {
    match what {
        What::ApogeeHeight => ("apogee", "m"),
        What::ApogeeTime => ("time to apogee", "s"),
        What::SmoothedApogee => ("smoothed apogee", "m"),
        What::TopSpeed => ("top vertical speed", "m/s"),
        What::TopAcceleration => ("top acceleration", "m/s²"),
        What::Burnout => ("burnout", "s"),
        What::FlightTime => ("flight time", "s"),
        What::DrogueRate => ("descent under the drogue", "m/s"),
        What::MainOpening => ("main's opening", "m"),
        What::MainRate => ("descent under the main", "m/s"),
    }
}

/// A cell on the page; the log's carries its 90% interval.
fn cell_text(cell: &Cell) -> String {
    match cell {
        Cell::Read(given) if given.is_floor => format!("at least {:.2}", given.value),
        Cell::Read(given) => format!("{:.2}", given.value),
        Cell::Withheld { .. } => "withheld".to_owned(),
    }
}

/// A logged cell's 90% interval on the page.
fn interval_text(cell: &Cell) -> String {
    match cell {
        Cell::Read(given) => given.interval.map_or("none stated".to_owned(), |interval| {
            format!("{:.2} to {:.2}", interval.low, interval.high)
        }),
        Cell::Withheld { .. } => String::new(),
    }
}

/// A logged cell's provenance on the page.
fn provenance_text(cell: &Cell) -> String {
    match cell {
        Cell::Read(given) => given.provenance.map_or(String::new(), |provenance| {
            serde_json::to_value(provenance)
                .ok()
                .and_then(|value| value.as_str().map(str::to_owned))
                .unwrap_or_default()
        }),
        Cell::Withheld { .. } => String::new(),
    }
}

/// A table of phases, each line's cells `{:+.1}`.
fn phase_table(page: &mut String, unit: &str, phases: &[Summary]) {
    let _ = writeln!(
        page,
        "| phase | from (s) | to (s) | samples | mean ({unit}) | RMS ({unit}) | largest ({unit}) | at (s) |\n|---|---:|---:|---:|---:|---:|---:|---:|"
    );
    for summary in phases {
        let _ = writeln!(
            page,
            "| {} | {:.2} | {:.2} | {} | {:+.1} | {:.1} | {:+.1} | {:.2} |",
            phase_name(summary.phase),
            summary.start_s,
            summary.end_s,
            summary.samples,
            summary.mean,
            summary.rms,
            summary.largest,
            summary.largest_at_s
        );
    }
}

impl Report {
    /// The open issues the page warns of ([`known_issues`]): [#674] on the height and speed
    /// residuals and the readings of each flight whose altimeter is assumed, [#676] on every
    /// flight's apogee, and [#1344] on the ascent's height and speed residuals and the top
    /// vertical speed of each flight whose log is a barometer's, assumed or known.
    ///
    /// [#674]: known_issues::ASSUMED_ALTIMETER
    /// [#676]: known_issues::NOT_HELD_OUT
    /// [#1344]: known_issues::PORT_AND_VENT
    #[must_use]
    pub fn known_issues(&self) -> Vec<Warning> {
        let ids = |kinds: &[&str]| {
            let ids: Vec<&str> = self
                .flights
                .iter()
                .filter(|f| kinds.contains(&f.altimeter.as_str()))
                .map(|f| f.id.as_str())
                .collect();
            known_issues::joined(&ids)
        };
        let assumed = Altimeter::AssumedBarometric("").kind();
        let mut warnings = Vec::new();
        let unknown = ids(&[assumed]);
        if !unknown.is_empty() {
            warnings.push(Warning::new(
                known_issues::ASSUMED_ALTIMETER,
                format!(
                    "{unknown}: each one's height and speed residuals, and its readings' \
                     differences"
                ),
            ));
        }
        if !self.flights.is_empty() {
            warnings.push(Warning::new(
                known_issues::NOT_HELD_OUT,
                format!("all {} flights' apogee residuals", self.flights.len()),
            ));
        }
        let barometric = ids(&[assumed, Altimeter::Barometric("").kind()]);
        if !barometric.is_empty() {
            warnings.push(Warning::new(
                known_issues::PORT_AND_VENT,
                format!(
                    "{barometric}: each one's ascent height and speed residuals and their RMS, \
                     and its top vertical speed's difference"
                ),
            ));
        }
        warnings
    }

    /// The page, from the data alone.
    #[must_use]
    pub fn to_markdown(&self) -> String {
        let mut page = String::from(
            "# hpr's residuals against the logs of real flights\n\n\
             Written by `cargo xtask real-flights` ([M7.3a][m7-3a], decision [ADR-314][adr-314]). \
             [How to read them][site].\n\n\
             - **What is flown:** the 7 flights the [real-flights report][real] compared \
             first, each flown \
             to the ground in its ERA5 air and wind, on hpr's own drag, under the parachutes \
             its example's notebook gives it. A flight whose log gives no liftoff is named after \
             the rest, with the reason, and has no residuals.\n\
             - **A residual** is the logged value less the simulated one. Positive: the log read \
             higher, or faster upward, than the simulation. A descent's rate is a size, so there a \
             positive residual in the readings means the log fell faster.\n\
             - **Heights** are the log's own samples, above its pad, unsmoothed. The simulation's \
             are read as the log's altimeter would read them. **Speeds** are the smoother's, \
             taken from the log with any GNSS set aside, against the rate at which the same \
             altimeter's reading would change.\n\
             - **The clocks** are lined up by what one reader calls liftoff on each. Their bound \
             is rounded up.\n\
             - **Tests:** a noise-free 20 Hz log of a flight against itself, its ignition on a \
             sample, leaves an RMS under 1 m (3.3 ft). With ignition midway between a 0.2 s \
             log's samples, on the test's flight of 180 m/s (591 ft/s) at burnout, the clocks alone \
             leave an ascent RMS of about 10 m (33 ft). Each flight's simulated apogee, read by the log's reader, stays within 0.5 m \
             (1.6 ft) of the flight's own event.\n\
             - A residual is one flight against one simulation. It doesn't say which is wrong.\n\n\
             [m7-3a]: https://hpr.fusionspace.co/decisions-and-roadmap.html#m7-3a\n\
             [adr-314]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0314-m7-3-in-five-residuals-first.md\n\
             [site]: https://hpr.fusionspace.co/comparing-a-flight.html\n\
             [real]: real-flights.md\n",
        );
        let warnings = known_issues::section(&self.known_issues());
        if !warnings.is_empty() {
            page.push('\n');
            page.push_str(warnings.trim_end());
            page.push('\n');
        }
        for flight in &self.flights {
            let _ = writeln!(page, "\n## {}\n", flight.title);
            let _ = writeln!(
                page,
                "Altimeter: {}, read as {}. {} log samples; clocks lined up within {:.2} s; {}{}\n",
                flight.altimeter,
                match flight.height_read_as {
                    HeightKind::Barometric => "a barometer",
                    HeightKind::Geometric => "a height climbed",
                },
                flight.log_rows,
                (flight.clock_bound_s * 100.0).ceil() / 100.0,
                if !flight.descent_flown {
                    "the example gives no parachutes, so only the ascent is compared"
                } else if flight.reaches_landing {
                    "the log reads a landing"
                } else {
                    "the log ends before a landing, so the residuals stop at its end"
                },
                match flight.past_simulation {
                    0 => ".".to_owned(),
                    count => format!("; {count} samples after the simulated flight had ended."),
                }
            );
            page.push_str("Height:\n\n");
            phase_table(&mut page, "m", &flight.height_m);
            page.push('\n');
            match (&flight.speed_m_s, &flight.speed_withheld) {
                (Some(phases), _) => {
                    page.push_str("Speed:\n\n");
                    phase_table(&mut page, "m/s", phases);
                    if let Some(top_m) = flight.smoothed_apogee_past_bound_m {
                        let _ = writeln!(
                            page,
                            "\nDon't go by these speeds: the smoother goes wrong on this log \
                             ([issue #1073](https://github.com/nrdptel/fusionspace-eridanus/issues/1073)). \
                             It puts the apogee at {top_m:.0} m, past the bound of the reading below."
                        );
                    }
                }
                (None, Some(detail)) => {
                    let _ = writeln!(page, "Speed: withheld. {detail}");
                }
                (None, None) => {}
            }
            page.push_str(
                "\nReadings, the simulation read as the log is:\n\n\
                 | reading | logged | its 90% interval | provenance | simulated | logged less simulated |\n\
                 |---|---:|---:|---|---:|---:|\n",
            );
            for row in &flight.rows {
                let (name, unit) = what_name(row.what);
                let _ = writeln!(
                    page,
                    "| {name} ({unit}) | {} | {} | {} | {} | {} |",
                    cell_text(&row.logged),
                    interval_text(&row.logged),
                    provenance_text(&row.logged),
                    cell_text(&row.simulated),
                    row.logged_minus_simulated
                        .map_or(String::new(), |difference| format!("{difference:+.2}"))
                );
            }
        }
        for flight in &self.not_compared {
            let _ = writeln!(
                page,
                "\n## {}\n\nNot compared, as nothing lines its log's clock up with the simulation's. \
                 The log's liftoff is withheld: {}. Its apogee is still set against the \
                 simulation's in the [real-flights report](real-flights.md).",
                flight.title, flight.detail
            );
        }
        let _ = write!(page, "\n## Sources\n\n{ERA5_CREDIT}\n");
        page
    }
}

/// Whether two JSON documents agree, numbers within [`REPRODUCES_WITHIN`].
pub(crate) fn agrees(path: &str, a: &Value, b: &Value) -> Result<(), String> {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => {
            let (x, y) = (
                x.as_f64().unwrap_or(f64::NAN),
                y.as_f64().unwrap_or(f64::NAN),
            );
            if (x - y).abs() <= REPRODUCES_WITHIN * x.abs().max(1.0) {
                Ok(())
            } else {
                Err(format!("{path}: committed {x}, flown {y}"))
            }
        }
        (Value::Array(x), Value::Array(y)) if x.len() == y.len() => x
            .iter()
            .zip(y)
            .enumerate()
            .try_for_each(|(i, (x, y))| agrees(&format!("{path}/{i}"), x, y)),
        (Value::Object(x), Value::Object(y)) if x.len() == y.len() => {
            x.iter().try_for_each(|(key, x)| match y.get(key) {
                Some(y) => agrees(&format!("{path}/{key}"), x, y),
                None => Err(format!("{path}/{key}: not flown")),
            })
        }
        _ if a == b => Ok(()),
        _ => Err(format!("{path}: committed {a}, flown {b}")),
    }
}

/// Flies the flights and writes or checks the report.
pub fn run(root: &Path, check: bool) -> Result<(), String> {
    let flights = FLIGHTS
        .iter()
        .map(|flight| fly(root, flight))
        .collect::<Result<Vec<_>, _>>()?;
    let mut report = Report {
        flights: Vec::new(),
        not_compared: Vec::new(),
    };
    for flight in flights {
        match flight {
            Ok(compared) => report.flights.push(compared),
            Err(not) => {
                println!(
                    "flight-residuals: {:<16} not compared: {}",
                    not.id, not.detail
                );
                report.not_compared.push(not);
            }
        }
    }
    for flight in &report.flights {
        let (rms, samples) = flight
            .height_m
            .iter()
            .fold((0.0_f64, 0), |(rms, samples), summary| {
                (rms.max(summary.rms), samples + summary.samples)
            });
        println!(
            "flight-residuals: {:<16} {samples:>5} samples, largest phase RMS {rms:>7.1} m",
            flight.id
        );
    }
    let json = serde_json::to_string_pretty(&report).map_err(|error| error.to_string())? + "\n";
    if check {
        let text = fs::read_to_string(root.join(REPORT_JSON))
            .map_err(|error| format!("reading {REPORT_JSON}: {error}"))?;
        let committed: Value = serde_json::from_str(&text)
            .map_err(|error| format!("reading {REPORT_JSON}: {error}"))?;
        let flown: Value = serde_json::from_str(&json).map_err(|error| error.to_string())?;
        agrees("", &committed, &flown)?;
        println!("flight-residuals: the committed report reproduces");
        return Ok(());
    }
    for (path, text) in [(REPORT_JSON, json), (REPORT_MD, report.to_markdown())] {
        fs::write(root.join(path), text).map_err(|error| format!("writing {path}: {error}"))?;
    }
    println!("flight-residuals: wrote {REPORT_JSON} and {REPORT_MD}");
    Ok(())
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "a test stops at the failure (clippy.toml)"
)]
mod tests {
    use super::*;

    fn committed() -> (Report, String) {
        let root = crate::designs::root().unwrap();
        let json = fs::read_to_string(root.join(REPORT_JSON)).unwrap();
        let page = fs::read_to_string(root.join(REPORT_MD)).unwrap();
        (serde_json::from_str(&json).unwrap(), page)
    }

    /// CI has no `refs/`: it holds the committed page to the committed data.
    #[test]
    fn the_committed_page_is_its_data() {
        let (report, page) = committed();
        assert_eq!(report.to_markdown(), page);
    }

    /// M10.2b20 (ADR-420): the page warns of #674 on each flight whose altimeter is assumed and
    /// not once it is known, of #1344 on each barometer's ascent and not on a height's, and of
    /// #676 on every flight, before the flights' sections.
    #[test]
    fn the_page_warns_of_each_issue_on_the_flights_that_meet_it() {
        let (report, _) = committed();
        let page = report.to_markdown();
        let on = |report: &Report, number: u32| {
            report
                .known_issues()
                .into_iter()
                .find(|warning| warning.issue.number == number)
                .map(|warning| warning.on)
        };
        assert_eq!(
            on(&report, 674).as_deref(),
            Some(
                "bella-lui, genesis and lince: each one's height and speed residuals, and \
                 its readings' differences"
            )
        );
        assert_eq!(
            on(&report, 676).as_deref(),
            Some("all 6 flights' apogee residuals")
        );
        let ascents = on(&report, 1344).expect("six barometers");
        assert!(ascents.starts_with("bella-lui, ndrt-2020, "), "{ascents}");
        assert!(
            ascents.ends_with(
                ": each one's ascent height and speed residuals and their RMS, and its top \
                 vertical speed's difference"
            ),
            "{ascents}"
        );
        assert!(
            page.find("## Known issues").unwrap()
                < page.find("\n## Bella Lui").expect("the first flight")
        );
        let mut known = report.clone();
        for f in &mut known.flights {
            f.altimeter = Altimeter::Barometric("").kind().to_owned();
        }
        known.flights[0].altimeter = Altimeter::Height("").kind().to_owned();
        assert_eq!(on(&known, 674), None);
        let ascents = on(&known, 1344).expect("five barometers");
        assert!(ascents.starts_with("ndrt-2020, "), "{ascents}");
        known.flights.clear();
        assert!(known.known_issues().is_empty());
    }

    /// The page publishes results computed in ERA5 weather, so it ends with the Copernicus
    /// attribution and the ERA5 citation (#1095).
    #[test]
    fn the_page_credits_the_era5_weather() {
        let (_, page) = committed();
        let page = page.replace("\r\n", "\n");
        assert!(
            page.ends_with(&format!("\n## Sources\n\n{ERA5_CREDIT}\n")),
            "{:?}",
            page.lines().rev().take(4).collect::<Vec<_>>()
        );
    }

    /// Every flight in the report: Cavour's named with the reason it has no residuals (its log
    /// starts at launch, so only its first three samples are within the pad's allowance, ADR-473),
    /// and each other with residuals, its logged readings keeping a provenance.
    #[test]
    fn the_report_holds_all_seven_flights() {
        let (report, page) = committed();
        assert_eq!(report.flights.len() + report.not_compared.len(), 7);
        let [cavour] = report.not_compared.as_slice() else {
            panic!("{:?}", report.not_compared);
        };
        assert_eq!(cavour.id, "cavour");
        assert!(
            cavour.detail.contains("only the log's first 3 samples"),
            "{}",
            cavour.detail
        );
        assert!(page.contains(&cavour.detail) && page.contains(&cavour.title));
        for flight in &report.flights {
            assert!(
                flight.height_m.iter().map(|s| s.samples).sum::<usize>() > 0,
                "{}",
                flight.id
            );
            for row in &flight.rows {
                if let Cell::Read(logged) = &row.logged {
                    assert!(logged.provenance.is_some(), "{}: {row:?}", flight.id);
                }
                if let Cell::Read(simulated) = &row.simulated {
                    assert_eq!(simulated.provenance, None, "{}: {row:?}", flight.id);
                }
            }
        }
    }

    /// The simulated apogee read through the log's reader agrees with the one `real-flights` takes
    /// straight from the flight's event, an independent path through the same flight.
    #[test]
    fn the_simulated_apogee_is_real_flights_own() {
        let (report, _) = committed();
        let root = crate::designs::root().unwrap();
        let text = fs::read_to_string(root.join(hpr_validate::real_flight::REPORT_JSON)).unwrap();
        let real: Value = serde_json::from_str(&text).unwrap();
        let rows = real["flights"].as_array().unwrap();
        for flight in &report.flights {
            let row = rows.iter().find(|row| row["id"] == *flight.id).unwrap();
            let event = row["hpr_apogee_m"].as_f64().unwrap();
            let apogee = flight
                .rows
                .iter()
                .find(|row| row.what == What::ApogeeHeight)
                .unwrap();
            let Cell::Read(simulated) = &apogee.simulated else {
                panic!("{}: {apogee:?}", flight.id);
            };
            assert!(
                (simulated.value - event).abs() < 0.5,
                "{}: {} against {event}",
                flight.id,
                simulated.value
            );
        }
    }

    /// The page says so where a log's smoothed track goes wrong (#1073), and only there: Lince's
    /// does, as its charge's pulses reach far under the track, and its speeds are thousands of
    /// meters a second off.
    #[test]
    fn the_page_warns_of_speeds_off_a_smoothed_track_gone_wrong() {
        let (report, page) = committed();
        let wrong: Vec<&str> = report
            .flights
            .iter()
            .filter(|flight| flight.smoothed_apogee_past_bound_m.is_some())
            .map(|flight| flight.id.as_str())
            .collect();
        assert_eq!(wrong, ["lince"]);
        let mut sections = page.split("\n## ");
        assert!(sections.all(|section| {
            section.contains("Don't go by these speeds") == section.starts_with("Lince")
        }));
    }

    /// `--check` fails on a changed number: a report that can't fail checks nothing.
    #[test]
    fn a_changed_number_fails_the_check() {
        let a = serde_json::json!({"x": [1.0, {"y": 2.0}]});
        let b = serde_json::json!({"x": [1.0, {"y": 2.01}]});
        assert!(agrees("", &a, &a).is_ok());
        assert!(agrees("", &a, &b).unwrap_err().contains("/x/1/y"));
    }
}
