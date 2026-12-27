//! The open benchmark: public real flights that any simulator can be scored on, by one rule
//! ([the plan's decision for it, ADR-209 §9][adr-209]).
//!
//! **Guide:** [The open benchmark][guide] says what the flights are, how to enter a simulator and
//! what a score means.
//!
//! [guide]: https://hpr.fusionspace.co/benchmark.html
//! [adr-209]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0209-the-2026-10-08-best-on-the-market-measured.md
//!
//! It is made of these, the files all under [`DIR`] but for those a case links or names elsewhere:
//!
//! - [`CASES`]: each flight's design, motor, launch, weather, log and logged apogee, with every
//!   file's source, SHA-256 and license ([`Cases`]). The air at the site is a table of its
//!   own ([`weather_table`]), and an airframe made here a `.ork` without a motor.
//! - A predictions file for each simulator ([`Predictions`]): one height a flight, or why it
//!   wasn't flown. Nothing else about a simulator enters its score.
//! - The score ([`score`]): each height becomes the reading the flight's altimeter would give at
//!   it in the case's own air, and that is held to the logged apogee.
//!
//! **The rule is the same for every simulator** because the conversion is done here, from the
//! case's weather, and never by the simulator. A barometric altimeter reads the standard
//! atmosphere's altitude of the pressure it measures, less the pad's ([`Barometer`]); on a day
//! warmer than the standard it reads low. A simulator that reported its own pressure altitude
//! would bring its own air into the score.
//!
//! [`build`] makes the cases from the flights the real-flights report compares
//! ([`crate::real_flight::FLIGHTS`], [`crate::public_predictions`]) and the files under `refs/`,
//! and [`whole_base_predictions`] flies them again from the same files. Everything else here reads
//! only committed files.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use hpr_atmos::{
    Atmosphere, Barometer, LayeredWind, SoundingLevel, SoundingProfile, Ussa76, WindInterpolation,
};
use hpr_design::tree::Component;
use hpr_design::{Finish, Rocket, StageOverrideRule};
use hpr_io::ork;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::correction::Variant;
use crate::public_predictions::{
    DESIGN_FILE_FLIGHTS, DesignFileFlight, NEW_FLIGHTS, PredictedFlight, StoredLaunch,
    checked_conversion, stored_launch, varied_apogees,
};
use crate::real_flight::{
    Altimeter, FLIGHTS, ROCKETPY, RealFlight, RealFlightError, example_thrust_of, fly_varied,
    launch_day_at, parse_thrust, read_bytes, rocket_with_curve, sha256_hex,
};

/// Where the benchmark's files are, from the repository root.
pub const DIR: &str = "validation/benchmark";

/// The cases.
pub const CASES: &str = "validation/benchmark/cases.json";

/// The predictions files, one a simulator.
pub const PREDICTIONS_DIR: &str = "validation/benchmark/predictions";

/// The `format` a cases file states.
pub const CASES_FORMAT: &str = "fusionspace-hpr-benchmark-cases";

/// The `format` a predictions file states.
pub const PREDICTIONS_FORMAT: &str = "fusionspace-hpr-benchmark-predictions";

/// The set of cases. It rises when a flight, a logged apogee, an input or the rule changes, and a
/// predictions file answers one version: scores of different versions don't compare.
pub const VERSION: u32 = 1;

/// The largest apogee a predictions file may give, m: a height above it, such as one given in
/// millimeters, is refused rather than scored. The highest log here reads 3,896 m, so a height in
/// feet is not caught.
pub const HIGHEST_APOGEE_M: f64 = 100_000.0;

/// HPR Sim's flights with the whole base's drag under power ([`whole_base_predictions`]).
pub const WHOLE_BASE_FILE: &str = "validation/benchmark/checks/hpr-sim-whole-base.json";

/// How the score is worked out, as the cases file and the report say it.
pub const RULE: &str = "A simulator gives one number a flight: the greatest height its rocket's \
    center of mass reaches above where it started on the pad, in meters, as a true height. The \
    scorer turns it into what the flight's altimeter would read there: the pressure of the case's \
    own air at that height, as an altitude in the 1976 US Standard Atmosphere, in its geopotential \
    meters, less the same at the pad. The error is that reading less the logged apogee, over the \
    logged apogee.";

/// Why the benchmark can't be built, read or scored.
#[derive(Debug, thiserror::Error)]
pub enum BenchmarkError {
    /// A flight's own files, or HPR Sim's reading of them.
    #[error(transparent)]
    Flight(#[from] RealFlightError),
    /// A benchmark file can't be read, or doesn't say what it must.
    #[error("{file}: {what}")]
    File {
        /// The file.
        file: String,
        /// What is wrong, in words.
        what: String,
    },
}

/// A [`BenchmarkError::File`].
fn wrong(file: &str, what: impl Into<String>) -> BenchmarkError {
    BenchmarkError::File {
        file: file.to_owned(),
        what: what.into(),
    }
}

/// A file a case rests on: where it is, what it holds and what it may be used under.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourceFile {
    /// Its path in this repository, or `None` for one that isn't committed.
    pub path: Option<String>,
    /// Where it is published, at a pinned commit, or `None` for one made here.
    pub url: Option<String>,
    /// Its SHA-256, in hex.
    pub sha256: String,
    /// What it may be used under, and who says so.
    pub license: String,
}

/// A case's motor.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CaseMotor {
    /// The motor, in words.
    pub name: String,
    /// Its thrust curve.
    pub thrust_file: SourceFile,
    /// The time the curve is cut at, s, or `None` for the whole file.
    pub cut_at_s: Option<f64>,
    /// The burn time, s, and total impulse, N·s, the curve is stretched and scaled to, or `None`.
    pub reshaped_to: Option<(f64, f64)>,
    /// The impulse flown, after the cut or the reshape, N·s.
    pub total_impulse_ns: f64,
    /// The propellant, kg.
    pub propellant_mass_kg: f64,
    /// The motor case's diameter as HPR Sim flies it, m. It takes that area off its base drag while
    /// the motor burns. It isn't always the linked file's (the folder's README has the list).
    pub case_diameter_m: f64,
}

/// What the rocket weighs and where it balances, so that an entrant can check theirs.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CaseMass {
    /// Without its motor, kg.
    pub without_motor_kg: f64,
    /// The center of mass without its motor, m aft of the nose tip.
    pub without_motor_cg_aft_m: f64,
    /// Its moment of inertia without its motor, end over end about that center, kg·m². An
    /// OpenRocket file has nowhere to state one, so OpenRocket works out its own.
    pub without_motor_pitch_inertia_kg_m2: f64,
    /// The same about the long axis, kg·m².
    pub without_motor_roll_inertia_kg_m2: f64,
    /// At liftoff, kg.
    pub liftoff_kg: f64,
    /// The center of mass at liftoff, m aft of the nose tip.
    pub liftoff_cg_aft_m: f64,
    /// Once the propellant is gone, kg.
    pub burnout_kg: f64,
    /// The center of mass then, m aft of the nose tip.
    pub burnout_cg_aft_m: f64,
}

/// Where and how a case leaves the ground.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CaseLaunch {
    /// Degrees north.
    pub latitude_deg: f64,
    /// Degrees east.
    pub longitude_deg: f64,
    /// The pad above sea level, m.
    pub elevation_m: f64,
    /// The hour the weather is read at, UTC, or `None` where no record gives the day. It is the
    /// flight's own hour unless the weather says not ([`CaseWeather::Table`]'s `own_day`).
    pub time_utc: Option<String>,
    /// The rail, m.
    pub rail_length_m: f64,
    /// The rail from the horizontal, degrees: 90 is upright.
    pub rail_inclination_deg: f64,
    /// The way the rail leans, degrees clockwise from north.
    pub rail_heading_deg: f64,
}

/// A case's air and wind.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum CaseWeather {
    /// A reanalysis's column of air at the site, as a table ([`weather_table`]).
    Table {
        /// The table.
        file: SourceFile,
        /// Whether it is the air of the flight's own hour, or of another day.
        own_day: bool,
    },
    /// The 1976 US Standard Atmosphere and a steady wind: no record gives the day.
    StandardAtmosphere {
        /// The wind's speed at every height, m/s.
        wind_speed_m_s: f64,
        /// Where it blows from, degrees clockwise from north.
        wind_from_deg: f64,
    },
}

/// A case's log, and the apogee read from it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CaseLog {
    /// The log.
    pub file: SourceFile,
    /// The logged apogee, as the altimeter reads it, m above the pad.
    pub apogee_m: f64,
    /// How that number is read from the log.
    pub apogee_rule: String,
    /// `barometric`, or `barometric, assumed` where no record names the sensor.
    pub altimeter: String,
    /// What the altimeter is, and who says so.
    pub altimeter_evidence: String,
}

/// A case's design files.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CaseDesign {
    /// The airframe as a `.ork`.
    pub ork: SourceFile,
    /// The stored simulation whose motor and launch the flight takes, for a `.ork` that is the
    /// rocket's own file; `None` for one made here, which holds no motor.
    pub ork_simulation: Option<String>,
    /// The whole rocket as HPR Sim's own JSON, or `None` where the `.ork` is the source.
    pub json: Option<SourceFile>,
    /// Where the rocket's numbers come from.
    pub source: String,
}

/// One real flight.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Case {
    /// Its id, which a predictions file names it by.
    pub id: String,
    /// The rocket, the team, the event and the motor, in words.
    pub title: String,
    /// The rocket's name alone: two flights of one rocket share it.
    pub rocket: String,
    /// The airframe.
    pub design: CaseDesign,
    /// The motor.
    pub motor: CaseMotor,
    /// What it weighs.
    pub mass: CaseMass,
    /// The launch.
    pub launch: CaseLaunch,
    /// The air and wind.
    pub weather: CaseWeather,
    /// The log.
    pub log: CaseLog,
    /// What moves the apogee and no record states, beyond the values filled in for the designs made
    /// here; empty when nothing else was found, and `None` for a flight taken in before its inputs
    /// were sorted so.
    pub untraced: Option<Vec<String>>,
    /// What else an entrant should know; may be empty.
    pub note: String,
}

/// The cases file.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cases {
    /// [`CASES_FORMAT`].
    pub format: String,
    /// [`VERSION`].
    pub version: u32,
    /// [`RULE`].
    pub rule: String,
    /// The flights.
    pub cases: Vec<Case>,
}

/// One flight's answer in a predictions file: a height, or why there is none.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Prediction {
    /// The case's id.
    pub case: String,
    /// The greatest height of the center of mass above where it started, m: a true height, not a
    /// pressure altitude.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub apogee_m: Option<f64>,
    /// Why the simulator didn't fly it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub not_flown: Option<String>,
}

/// A simulator's predictions file.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Predictions {
    /// [`PREDICTIONS_FORMAT`].
    pub format: String,
    /// The version of the cases it answers.
    pub cases_version: u32,
    /// The simulator.
    pub simulator: String,
    /// Its version.
    pub simulator_version: String,
    /// How the flights were run, so that someone else can run them again.
    pub how: String,
    /// Where the drag comes from: the simulator's own model, or a curve it was given.
    pub drag: String,
    /// The cases whose logs were used to set, choose or turn down anything in these predictions.
    /// The logged apogees are public, so nothing can check this: the file says it, and the score
    /// repeats it.
    pub logs_used: Vec<String>,
    /// An answer for every case.
    pub predictions: Vec<Prediction>,
    /// What the run rested on, for a file a script writes; never read by the score.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub record: Option<Value>,
}

/// One flight's score.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CaseScore {
    /// The case's id.
    pub case: String,
    /// The predicted height, m.
    pub apogee_m: Option<f64>,
    /// What the flight's altimeter would read there, m.
    pub reading_m: Option<f64>,
    /// The reading less the logged apogee, per cent of the logged apogee.
    pub error_percent: Option<f64>,
    /// The same with the log taken as a true height, whether its altimeter is known or assumed.
    pub error_as_height_percent: Option<f64>,
    /// Why the simulator didn't fly it.
    pub not_flown: Option<String>,
}

/// Means over some flights.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Means {
    /// How many flights.
    pub flights: usize,
    /// The mean of the errors' sizes, per cent.
    pub mean_absolute_error_percent: f64,
    /// The mean of the errors with their signs, per cent.
    pub mean_error_percent: f64,
    /// The flights within 5% of their log.
    pub within_5_percent: usize,
    /// The mean of the errors' sizes were every log a true height, per cent.
    pub mean_absolute_error_as_heights_percent: f64,
}

/// A simulator's score.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Score {
    /// The simulator.
    pub simulator: String,
    /// Its version.
    pub simulator_version: String,
    /// Where its drag comes from.
    pub drag: String,
    /// How it says the flights were run.
    pub how: String,
    /// The cases whose logs it says it used.
    pub logs_used: Vec<String>,
    /// The means over every flight it flew; `None` if it flew none.
    pub flown: Option<Means>,
    /// The means over those of them whose air is their own day's; `None` if it flew none.
    pub day_air: Option<Means>,
    /// Each case, in the cases' order.
    pub cases: Vec<CaseScore>,
}

/// The SHA-256 of `text` as the file `path` made here, under `license`.
fn made_here(path: &str, text: &str, license: &str) -> SourceFile {
    SourceFile {
        path: Some(path.to_owned()),
        url: None,
        sha256: sha256_hex(text.as_bytes()),
        license: license.to_owned(),
    }
}

/// `value` rounded to `places` decimals, and never `-0`.
fn rounded(value: f64, places: i32) -> f64 {
    let scale = 10_f64.powi(places);
    (value * scale).round() / scale + 0.0
}

/// RocketPy's repository at the commit `validation/refs.lock.toml` pins, v1.13.0, as a web address
/// for one of its files.
const ROCKETPY_FILES: &str =
    "https://github.com/RocketPy-Team/RocketPy/blob/9bd6ad3af8f97bafa3201d4e70eba2877e66e040/";

/// The same for `rlhatcher/rocketry-files` ([`crate::public_predictions::ROCKETRY_FILES`]).
const ROCKETRY_FILES: &str =
    "https://github.com/rlhatcher/rocketry-files/blob/2ddcaf8858a71f9b4d910877c603ed95fe0a9769/";

/// Where the bundled ThrustCurve.org curves are.
const BUNDLED_CURVES: &str = "crates/hpr-motor/data/thrustcurve/curves";

/// What ThrustCurve.org's records say of those files.
const CURVE_RECORDS: &str = "crates/hpr-motor/data/thrustcurve/files.json";

/// What a table of air made here may be used under.
const WEATHER_LICENSE: &str = "CC BY 4.0. Contains modified Copernicus Climate Change Service \
    information 2026 (ERA5 hourly data on pressure levels, Hersbach et al., 2023, \
    doi:10.24381/cds.bd0915c6), read at the site from the file RocketPy's example reads. Neither \
    the European Commission nor ECMWF is responsible for any use made of it.";

/// What a design made here from RocketPy's example may be used under.
const DESIGN_LICENSE: &str = "MIT OR Apache-2.0, as this repository, with RocketPy's MIT notice \
    (THIRD-PARTY-NOTICES.md): the rocket's numbers are its example's.";

/// What a file in `rlhatcher/rocketry-files` may be used under.
const ROCKETRY_FILES_LICENSE: &str =
    "MIT: its repository's license, which covers every file in it.";

/// What a RocketPy thrust file may be used under.
const THRUST_LICENSE: &str = "In RocketPy's MIT-licensed repository. The file itself names no \
    license and no author, so it is linked here, not copied.";

/// Where each RocketPy example's notebook records the permission for its flight data, and the year
/// it gives: the flight's id, the notebook under `docs/examples/`, the line and the year.
const PERMISSIONS: [(&str, &str, u32, u32); 10] = [
    ("bella-lui", "bella_lui_flight_sim.ipynb", 10, 2020),
    ("ndrt-2020", "ndrt_2020_flight_sim.ipynb", 10, 2020),
    (
        "prometheus-2022",
        "prometheus_2022_flight_sim.ipynb",
        11,
        2024,
    ),
    ("juno-iii", "juno3_flight_sim.ipynb", 11, 2023),
    ("cavour", "cavour_flight_sim.ipynb", 10, 2024),
    ("genesis", "genesis_flight_sim.ipynb", 10, 2024),
    ("lince", "lince_flight_sim.ipynb", 10, 2024),
    ("astra", "astra_flight_sim.ipynb", 10, 2024),
    ("andromeda", "andromeda_flight_sim.ipynb", 10, 2024),
    ("erebus-11", "erebus_flight_sim.ipynb", 10, 2024),
];

/// The words a notebook records a permission in.
const PERMISSION: &str = "Permission to use flight data given by";

/// What a RocketPy example's log may be used under, from its notebook's own line, which is read
/// again here so that the citation can't go stale.
fn log_license(root: &Path, id: &str) -> Result<String, BenchmarkError> {
    let &(_, notebook, line, year) = PERMISSIONS
        .iter()
        .find(|(flight, ..)| *flight == id)
        .ok_or_else(|| wrong(id, "no permission is recorded for its flight data"))?;
    let path = format!("{ROCKETPY}/docs/examples/{notebook}");
    let bytes = read_bytes(root, &path, "reading a notebook")?;
    let text = String::from_utf8_lossy(&bytes);
    let said = usize::try_from(line)
        .ok()
        .and_then(|line| text.lines().nth(line - 1))
        .unwrap_or_default();
    if !(said.contains(PERMISSION) && said.contains(&year.to_string())) {
        return Err(wrong(
            &path,
            format!("line {line} doesn't record a permission of {year}"),
        ));
    }
    Ok(format!(
        "In RocketPy's MIT-licensed repository, whose notebook records that a person it names gave \
         permission to use the flight data in {year} ({notebook}:{line}). It states no terms for \
         anyone else, so the log is linked here, not copied."
    ))
}

/// The columns of a weather table, in order.
const WEATHER_COLUMNS: &str = "height_msl_m,pressure_pa,temperature_k,wind_speed_m_s,wind_from_deg";

/// A day's column of air as a table anyone can read: comment lines that start with `#`, a line of
/// column names, and a line a level, lowest first. Heights are above sea level, to 1 mm; the wind's
/// direction is the one it blows from, clockwise from north.
///
/// # Errors
///
/// [`BenchmarkError`] if a level has no pressure or no wind.
pub fn weather_table(
    id: &str,
    note: &str,
    air: &SoundingProfile,
) -> Result<String, BenchmarkError> {
    let mut table = format!("# {note}\n# {WEATHER_LICENSE}\n{WEATHER_COLUMNS}\n");
    for level in air.levels() {
        let (Some(pressure_pa), Some(speed), Some(from)) = (
            level.pressure_pa,
            level.wind_speed_m_s,
            level.wind_direction_from_rad,
        ) else {
            return Err(wrong(id, "a level of its air has no pressure or no wind"));
        };
        // A direction that rounds up to 360 is north.
        let from_deg = rounded(from.to_degrees(), 2).rem_euclid(360.0);
        table.push_str(&format!(
            "{},{},{},{},{from_deg}\n",
            rounded(level.height_msl_m, 3),
            rounded(pressure_pa, 3),
            rounded(level.temperature_k, 3),
            rounded(speed, 3),
        ));
    }
    Ok(table)
}

/// Reads a [`weather_table`] back, for a site at `latitude_deg`.
///
/// # Errors
///
/// [`BenchmarkError`] if the columns aren't the table's, a value isn't a number, or the levels
/// don't make a column of air ([`SoundingProfile::new`]).
pub fn read_weather_table(
    path: &str,
    text: &str,
    latitude_deg: f64,
) -> Result<SoundingProfile, BenchmarkError> {
    let mut lines = text
        .lines()
        .filter(|line| !line.starts_with('#') && !line.trim().is_empty());
    if lines.next() != Some(WEATHER_COLUMNS) {
        return Err(wrong(
            path,
            format!("its columns are not `{WEATHER_COLUMNS}`"),
        ));
    }
    let levels = lines
        .map(|line| {
            let values = line
                .split(',')
                .map(|field| field.trim().parse::<f64>())
                .collect::<Result<Vec<f64>, _>>()
                .map_err(|error| wrong(path, format!("the line `{line}`: {error}")))?;
            let [height, pressure, temperature, speed, from_deg] = values.as_slice() else {
                return Err(wrong(path, format!("the line `{line}` has not 5 values")));
            };
            Ok(SoundingLevel {
                height_msl_m: *height,
                temperature_k: *temperature,
                pressure_pa: Some(*pressure),
                relative_humidity: None,
                wind_speed_m_s: Some(*speed),
                wind_direction_from_rad: Some(from_deg.to_radians()),
            })
        })
        .collect::<Result<Vec<_>, BenchmarkError>>()?;
    SoundingProfile::new(
        levels,
        latitude_deg.to_radians(),
        WindInterpolation::Components,
    )
    .map_err(|error| wrong(path, error.to_string()))
}

/// The word OpenRocket 24.12 reads as a mirror surface, 0 µm.
const MIRROR: &str = "mirror";

/// The airframe of `rocket` as a `.ork` document: no motor, no parachute, each part named by its
/// place in the rocket.
///
/// The motor is left out because its curve is not this repository's to copy, and a `.ork` names a
/// curve without holding it. The program's version is left out of `creator`, so that a release
/// alone doesn't change the file.
///
/// Three things of a design need care on the way, since [`ork::export`] leaves them out:
///
/// - **An id that is no UUID.** OpenRocket refuses a file with one, so each part gets a UUID made
///   from the flight's id and its own ([`part_uuid`]).
/// - **A mirror finish**, which it has no word for. OpenRocket would take the part as regular
///   paint and fly more drag than the design has, so [`MIRROR`] is written for it.
/// - **The stage's moment of inertia**, which the format has no tag for. The case states it
///   ([`CaseMass`]), and the file's stage has its parts' own, as OpenRocket works it out.
///
/// Anything else it would leave out is an error.
fn airframe_ork(id: &str, rocket: &Rocket) -> Result<String, BenchmarkError> {
    fn prepare(flight: &str, component: &mut Component, mirrors: &mut BTreeSet<String>) {
        if component.name.is_empty() {
            component.name = component.id.replace('-', " ");
        }
        component.id = part_uuid(flight, &component.id);
        if component.finish == Some(Finish::Mirror {}) {
            // Left at the default for the writer, so that there is a word to replace.
            component.finish = None;
            mirrors.insert(component.id.clone());
        }
        for child in &mut component.children {
            prepare(flight, child, mirrors);
        }
    }
    let mut rocket = rocket.clone();
    rocket.configurations.clear();
    let mut mirrors = BTreeSet::new();
    for stage in &mut rocket.stages {
        if stage.name.is_empty() {
            stage.name = "Rocket".to_owned();
        }
        stage.id = part_uuid(id, &format!("stage {}", stage.id));
        stage.overrides.inertia = None;
        // With the inertia left out, the rule moves nothing but it, and this one is the format's.
        stage.override_rule = StageOverrideRule::PartsInPlace;
        if stage.overrides.cg_xy_m == Some([0.0, 0.0]) {
            stage.overrides.cg_xy_m = None;
        }
        for component in &mut stage.components {
            prepare(id, component, &mut mirrors);
        }
    }
    let design = ork::Design::new(
        rocket,
        ork::Motors::default(),
        ork::Recovery::default(),
        Vec::new(),
        ork::Extensions::default(),
    );
    let mut written = ork::export::document(&design);
    if !written.warnings.is_empty() {
        let left_out: Vec<String> = written
            .warnings
            .iter()
            .map(|warning| format!("{}: {}", warning.at, warning.message))
            .collect();
        return Err(wrong(
            id,
            format!("its `.ork` leaves something out: {}", left_out.join("; ")),
        ));
    }
    let said = say_mirror(&mut written.value.root, &mirrors);
    if said != mirrors.len() {
        return Err(wrong(
            id,
            format!(
                "{said} of its {} mirror finishes are in its `.ork`",
                mirrors.len()
            ),
        ));
    }
    let creator = "FusionSpace HPR";
    written.value.creator = Some(creator.to_owned());
    for (name, value) in &mut written.value.root.attributes {
        if name == "creator" {
            creator.clone_into(value);
        }
    }
    Ok(written.value.to_xml())
}

/// A UUID for the part `part` of the flight `flight`'s rocket, the same on every run: version 8,
/// whose bits are the maker's own to choose (RFC 9562, §5.8), here from a SHA-256 of the two.
fn part_uuid(flight: &str, part: &str) -> String {
    let hex = sha256_hex(format!("{CASES_FORMAT}/{flight}/{part}").as_bytes());
    format!(
        "{}-{}-8{}-a{}-{}",
        &hex[..8],
        &hex[8..12],
        &hex[12..15],
        &hex[15..18],
        &hex[18..30]
    )
}

/// Writes [`MIRROR`] as the finish of each element under `element` whose `<id>` is in `ids`, and
/// says how many there were.
fn say_mirror(element: &mut ork::Element, ids: &BTreeSet<String>) -> usize {
    let is_one = element
        .child("id")
        .is_some_and(|id| ids.contains(id.text().trim()));
    let mut said = 0;
    for node in &mut element.children {
        let ork::Node::Element(child) = node else {
            continue;
        };
        if is_one && child.name == "finish" {
            child.children = vec![ork::Node::Text {
                text: MIRROR.to_owned(),
            }];
            said += 1;
        } else {
            said += say_mirror(child, ids);
        }
    }
    said
}

/// A motor as a simulator that takes a thrust curve needs it: OpenRocket's flights are given these.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct MotorTable {
    /// The thrust file's name.
    pub designation: String,
    /// The case's diameter, m.
    pub diameter_m: f64,
    /// Its length, m.
    pub length_m: f64,
    /// Seconds after ignition.
    pub times_s: Vec<f64>,
    /// The thrust at each, N.
    pub thrusts_n: Vec<f64>,
    /// The whole motor's mass at each, kg.
    pub masses_kg: Vec<f64>,
    /// Its center of mass at each, m aft of the case's forward end.
    pub cg_from_front_m: Vec<f64>,
}

/// A case, and what was made for it that isn't in the cases file.
#[derive(Debug, Clone, PartialEq)]
pub struct Built {
    /// The case.
    pub case: Case,
    /// The files made for it, by path: its `.ork`, and its table of air.
    pub files: Vec<(String, String)>,
    /// Its motor, for a case whose `.ork` holds none.
    pub motor: Option<MotorTable>,
}

/// What a RocketPy example's flight is, whichever list it is in.
struct Example {
    id: &'static str,
    title: &'static str,
    design: &'static str,
    source: String,
    motor: Option<&'static str>,
    site: (f64, f64, f64),
    utc: (i32, u32, u32, u32),
    rail: (f64, f64, f64),
    /// The weather file, from the repository root.
    weather: String,
    /// The log, from the repository root.
    log: String,
    rule: String,
    altimeter: Altimeter,
    untraced: Option<Vec<String>>,
    note: &'static str,
}

impl Example {
    /// A flight compared as soon as it was flown.
    fn compared_first(flight: &RealFlight) -> Self {
        let log = &flight.log;
        let unit = if log.meters_per_unit == 1.0 {
            "in meters".to_owned()
        } else {
            format!("times {} m", log.meters_per_unit)
        };
        let until = log
            .until_s
            .map_or(String::new(), |until| format!(", up to {until} s"));
        Self {
            id: flight.id,
            title: flight.title,
            design: flight.design,
            source: flight.source.to_owned(),
            motor: None,
            site: flight.site,
            utc: flight.utc,
            rail: flight.rail,
            weather: format!("{ROCKETPY}/data/weather/{}", flight.weather),
            log: format!("{ROCKETPY}/data/rockets/{}", log.file),
            rule: format!(
                "the highest reading of the log's height column, column {} from 1, {unit}{until}",
                log.height_column + 1
            ),
            altimeter: log.altimeter,
            untraced: None,
            note: flight.note,
        }
    }

    /// A flight predicted first, flown in the converted EuRoC 2022 weather at `weather`.
    fn predicted_first(flight: &PredictedFlight, weather: &str) -> Self {
        Self {
            id: flight.id,
            title: flight.title,
            design: flight.design,
            source: flight.source.to_owned(),
            motor: Some(flight.motor),
            site: flight.site,
            utc: flight.utc,
            rail: flight.rail,
            weather: weather.to_owned(),
            log: format!("{ROCKETPY}/data/rockets/{}", flight.reference.log),
            rule: flight.reference.rule.to_owned(),
            altimeter: flight.reference.altimeter,
            untraced: Some(owned(flight.untraced)),
            note: flight.note,
        }
    }
}

/// Each of `words`, owned.
fn owned(words: &[&str]) -> Vec<String> {
    words.iter().map(|&word| word.to_owned()).collect()
}

/// A rocket's name: its flight's title up to the first comma.
fn rocket_name(title: &str) -> String {
    title.split(',').next().unwrap_or(title).to_owned()
}

/// The logged apogees the real-flights report compares, by flight.
fn logged_apogees(root: &Path) -> Result<BTreeMap<String, f64>, BenchmarkError> {
    let report = real_flight_report(root)?;
    Ok(report
        .flights
        .iter()
        .map(|row| (row.id.clone(), row.log_apogee_m))
        .chain(
            report
                .predicted_first
                .iter()
                .map(|row| (row.id.clone(), row.log_apogee_m)),
        )
        .collect())
}

/// The committed real-flights report.
fn real_flight_report(root: &Path) -> Result<crate::real_flight::RealFlightReport, BenchmarkError> {
    let path = crate::real_flight::REPORT_JSON;
    let bytes = read_bytes(root, path, "reading the real-flights report")?;
    serde_json::from_slice(&bytes).map_err(|error| wrong(path, error.to_string()))
}

/// The masses of `rocket` in its motor configuration `configuration`, and its motor's table, if it
/// carries one motor.
fn weighed(
    id: &str,
    rocket: &Rocket,
    configuration: &str,
) -> Result<(CaseMass, MotorTable, f64, f64), BenchmarkError> {
    let assembly = rocket
        .assemble(configuration)
        .map_err(|error| wrong(id, error.to_string()))?;
    let [placed] = assembly.motors.as_slice() else {
        return Err(wrong(
            id,
            format!("it flies {} motors, not one", assembly.motors.len()),
        ));
    };
    let motor = &placed.mounted.motor;
    let end_s = motor.burnout_time_s();
    let (full, empty) = (
        assembly.mass_properties(0.0),
        assembly.mass_properties(end_s),
    );
    let curve = motor.curve();
    let mut cg_from_front_m: Vec<f64> = Vec::new();
    let mut masses_kg = Vec::new();
    for &t in curve.times_s() {
        let whole = placed.mass_properties(t);
        // A motor whose record gives it no dry mass has next to nothing left at burnout,
        // whose place means nothing: the last propellant's place is kept.
        let aft_m = -whole.cg_m.z - placed.fore_station_m();
        let aft_m = match cg_from_front_m.last() {
            Some(&last) if whole.mass_kg < 1e-6 => last,
            _ => aft_m,
        };
        cg_from_front_m.push(aft_m);
        masses_kg.push(whole.mass_kg);
    }
    let table = MotorTable {
        designation: placed.mounted.designation.clone(),
        diameter_m: placed.mounted.diameter_m,
        length_m: placed.mounted.length_m,
        times_s: curve.times_s().to_vec(),
        thrusts_n: curve.thrusts_n().to_vec(),
        masses_kg,
        cg_from_front_m,
    };
    let laid_out = rocket
        .lay_out()
        .map_err(|error| wrong(id, error.to_string()))?;
    let bare = &laid_out.layout().structure;
    let mass = CaseMass {
        without_motor_kg: rounded(bare.mass_kg, 4),
        without_motor_cg_aft_m: rounded(-bare.cg_m.z, 4),
        without_motor_pitch_inertia_kg_m2: rounded(bare.inertia_kg_m2.x_axis.x, 5),
        without_motor_roll_inertia_kg_m2: rounded(bare.inertia_kg_m2.z_axis.z, 7),
        liftoff_kg: rounded(full.mass_kg, 4),
        liftoff_cg_aft_m: rounded(-full.cg_m.z, 4),
        burnout_kg: rounded(empty.mass_kg, 4),
        burnout_cg_aft_m: rounded(-empty.cg_m.z, 4),
    };
    Ok((
        mass,
        table,
        rounded(curve.total_impulse_ns(), 2),
        rounded(motor.propellant_initial_mass_kg(), 4),
    ))
}

/// The case of a RocketPy example's flight.
fn build_example(
    root: &Path,
    flight: &Example,
    log_apogee_m: f64,
) -> Result<Built, BenchmarkError> {
    let id = flight.id;
    let sha = |path: &str, what: &'static str| -> Result<String, BenchmarkError> {
        Ok(sha256_hex(&read_bytes(root, path, what)?))
    };
    let published = |path: &str| -> Result<String, BenchmarkError> {
        path.strip_prefix(ROCKETPY)
            .map(|inside| format!("{ROCKETPY_FILES}{}", inside.trim_start_matches('/')))
            .ok_or_else(|| wrong(path, "not a file of RocketPy's"))
    };

    // The rocket, on the example's own thrust file, as the real-flights report flies it.
    let (thrust_path, cut_at_s, reshaped_to) = example_thrust_of(root, id, flight.design)?;
    let thrust = read_bytes(root, &thrust_path, "reading a thrust file")?;
    let (curve, _) = parse_thrust(
        id,
        &thrust_path,
        &String::from_utf8_lossy(&thrust),
        cut_at_s,
        reshaped_to,
    )?;
    let design_path = format!("validation/designs/{}.json", flight.design);
    let design_bytes = read_bytes(root, &design_path, "reading a design")?;
    let design: Value = serde_json::from_slice(&design_bytes)
        .map_err(|error| wrong(&design_path, error.to_string()))?;
    let rocket = rocket_with_curve(id, &design, &design_path, &thrust_path, &curve)?;
    let (mass, motor, total_impulse_ns, propellant_mass_kg) = weighed(id, &rocket, "example")?;
    let case_diameter_m = rounded(motor.diameter_m, 5);

    let ork_path = format!("{DIR}/designs/{id}.ork");
    let ork_text = airframe_ork(id, &rocket)?;

    // The column of air at the site.
    let own_day = crate::input_uncertainty::stated(id)
        .ok_or_else(|| wrong(id, "its inputs aren't stated"))?
        .air_is_its_days();
    let weather = read_bytes(root, &flight.weather, "reading an ERA5 file")?;
    let (_, air) = launch_day_at(id, flight.site, flight.utc, &flight.weather, &weather)?;
    let (year, month, day, hour) = flight.utc;
    let time_utc = format!("{year:04}-{month:02}-{day:02}T{hour:02}:00Z");
    let (latitude_deg, longitude_deg, elevation_m) = flight.site;
    let weather_path = format!("{DIR}/weather/{id}.csv");
    let weather_text = weather_table(
        id,
        &format!(
            "The air above {latitude_deg} N, {longitude_deg} E at {time_utc}, for the flight \
             `{id}`."
        ),
        &air,
    )?;

    let (rail_length_m, rail_inclination_deg, rail_heading_deg) = flight.rail;
    let case = Case {
        id: id.to_owned(),
        title: flight.title.to_owned(),
        rocket: rocket_name(flight.title),
        design: CaseDesign {
            ork: made_here(&ork_path, &ork_text, DESIGN_LICENSE),
            ork_simulation: None,
            json: Some(SourceFile {
                path: Some(design_path),
                url: None,
                sha256: sha256_hex(&design_bytes),
                license: DESIGN_LICENSE.to_owned(),
            }),
            source: format!("RocketPy 1.13.0's docs/examples/{}", flight.source),
        },
        motor: CaseMotor {
            name: flight
                .motor
                .map_or_else(|| motor.designation.clone(), str::to_owned),
            thrust_file: SourceFile {
                path: None,
                url: Some(published(&thrust_path)?),
                sha256: sha256_hex(&thrust),
                license: THRUST_LICENSE.to_owned(),
            },
            cut_at_s,
            reshaped_to,
            total_impulse_ns,
            propellant_mass_kg,
            case_diameter_m,
        },
        mass,
        launch: CaseLaunch {
            latitude_deg,
            longitude_deg,
            elevation_m,
            time_utc: Some(time_utc),
            rail_length_m,
            rail_inclination_deg,
            rail_heading_deg,
        },
        weather: CaseWeather::Table {
            file: made_here(&weather_path, &weather_text, WEATHER_LICENSE),
            own_day,
        },
        log: CaseLog {
            file: SourceFile {
                path: None,
                url: Some(published(&flight.log)?),
                sha256: sha(&flight.log, "hashing a flight log")?,
                license: log_license(root, id)?,
            },
            apogee_m: rounded(log_apogee_m, 3),
            apogee_rule: flight.rule.clone(),
            altimeter: flight.altimeter.kind().to_owned(),
            altimeter_evidence: flight.altimeter.evidence().to_owned(),
        },
        untraced: flight.untraced.clone(),
        note: flight.note.to_owned(),
    };
    Ok(Built {
        case,
        files: vec![(ork_path, ork_text), (weather_path, weather_text)],
        motor: Some(motor),
    })
}

/// Where ThrustCurve.org publishes the bundled curve file `simfile_id`, and the license its record
/// gives, read from the committed catalog of those files.
fn bundled_curve_record(root: &Path, simfile_id: &str) -> Result<(String, String), BenchmarkError> {
    let bytes = read_bytes(root, CURVE_RECORDS, "reading the bundled curves' records")?;
    let records: Value =
        serde_json::from_slice(&bytes).map_err(|error| wrong(CURVE_RECORDS, error.to_string()))?;
    let record = records["files"]
        .as_array()
        .and_then(|files| files.iter().find(|file| file["simfileId"] == simfile_id))
        .ok_or_else(|| wrong(CURVE_RECORDS, format!("no record of {simfile_id}")))?;
    let url = record["source_url"]
        .as_str()
        .ok_or_else(|| wrong(CURVE_RECORDS, format!("{simfile_id} has no address")))?;
    let license = match record["license"].as_str() {
        Some("PD") => "Public domain, as its record on ThrustCurve.org says.".to_owned(),
        Some(other) => {
            return Err(wrong(
                CURVE_RECORDS,
                format!("{simfile_id} is under {other}"),
            ));
        }
        None => {
            "Its record on ThrustCurve.org names no license. It is bundled as a published fact \
                 about the motor (THIRD-PARTY-NOTICES.md)."
                .to_owned()
        }
    };
    Ok((url.to_owned(), license))
}

/// The case of a flight whose design is a published `.ork`.
fn build_design_file(
    root: &Path,
    flight: &DesignFileFlight,
    log_apogee_m: f64,
) -> Result<Built, BenchmarkError> {
    let id = flight.id;
    let in_checkout = |file: &str| format!("{}/{file}", flight.repository.dest);
    let published = |file: &str, bytes: &[u8]| SourceFile {
        path: None,
        url: Some(format!("{ROCKETRY_FILES}{}", file.replace(' ', "%20"))),
        sha256: sha256_hex(bytes),
        license: ROCKETRY_FILES_LICENSE.to_owned(),
    };
    let design_path = in_checkout(flight.design);
    let design_bytes = read_bytes(root, &design_path, "reading a design file")?;
    let file = ork::read(&design_bytes).map_err(|error| wrong(&design_path, error.to_string()))?;
    let design = ork::design(&file.value).value;
    let launch: StoredLaunch<'_> =
        stored_launch(&design, flight.simulation, &design_path).map_err(|what| wrong(id, what))?;
    let (mass, motor, total_impulse_ns, propellant_mass_kg) =
        weighed(id, &design.rocket, launch.configuration_id)?;
    let case_diameter_m = rounded(motor.diameter_m, 5);

    let curve_path = ["eng", "rse"]
        .iter()
        .map(|kind| format!("{BUNDLED_CURVES}/{}.{kind}", launch.simfile_id))
        .find(|path| root.join(path).is_file())
        .ok_or_else(|| wrong(id, format!("no bundled curve {}", launch.simfile_id)))?;
    let curve = read_bytes(root, &curve_path, "reading a bundled curve")?;
    let (curve_url, curve_license) = bundled_curve_record(root, launch.simfile_id)?;
    let log = read_bytes(
        root,
        &in_checkout(flight.reference.log),
        "hashing a flight log",
    )?;
    let case = Case {
        id: id.to_owned(),
        title: flight.title.to_owned(),
        rocket: rocket_name(flight.title),
        design: CaseDesign {
            ork: published(flight.design, &design_bytes),
            ork_simulation: Some(flight.simulation.to_owned()),
            json: None,
            source: flight.source.to_owned(),
        },
        motor: CaseMotor {
            name: flight.motor.to_owned(),
            thrust_file: SourceFile {
                path: Some(curve_path),
                url: Some(curve_url),
                sha256: sha256_hex(&curve),
                license: curve_license,
            },
            cut_at_s: None,
            reshaped_to: None,
            total_impulse_ns,
            propellant_mass_kg,
            case_diameter_m,
        },
        mass,
        launch: CaseLaunch {
            latitude_deg: launch.latitude_deg,
            longitude_deg: launch.longitude_deg,
            elevation_m: launch.elevation_m,
            time_utc: None,
            rail_length_m: launch.rod_length_m,
            rail_inclination_deg: rounded(90.0 - launch.rod_angle_rad.to_degrees(), 6),
            rail_heading_deg: rounded(launch.rod_direction_rad.to_degrees(), 6),
        },
        weather: CaseWeather::StandardAtmosphere {
            wind_speed_m_s: launch.wind_speed_m_s,
            wind_from_deg: rounded(launch.wind_from_rad.to_degrees(), 6),
        },
        log: CaseLog {
            file: published(flight.reference.log, &log),
            apogee_m: rounded(log_apogee_m, 3),
            apogee_rule: flight.reference.rule.to_owned(),
            altimeter: flight.reference.altimeter.kind().to_owned(),
            altimeter_evidence: flight.reference.altimeter.evidence().to_owned(),
        },
        untraced: Some(owned(flight.untraced)),
        note: flight.note.to_owned(),
    };
    Ok(Built {
        case,
        files: Vec::new(),
        motor: None,
    })
}

/// The SHA-256 of what a simulator flies in `case`: its design, thrust file and how that is cut or
/// scaled, launch, air and wind, but not its log or its words. The masses and the motor case's
/// diameter are left out: OpenRocket's run is held to the masses on its own, and its drag doesn't
/// use the diameter. A predictions file a script writes records it, so that one flown on an older
/// case is found out.
#[must_use]
pub fn flown_sha256(case: &Case) -> String {
    let weather = match &case.weather {
        CaseWeather::Table { file, .. } => json!(file.sha256),
        CaseWeather::StandardAtmosphere {
            wind_speed_m_s,
            wind_from_deg,
        } => json!([wind_speed_m_s, wind_from_deg]),
    };
    let launch = &case.launch;
    let flown = json!({
        "ork": case.design.ork.sha256,
        "simulation": case.design.ork_simulation,
        "thrust": case.motor.thrust_file.sha256,
        "cut_at_s": case.motor.cut_at_s,
        "reshaped_to": case.motor.reshaped_to,
        "place": [launch.latitude_deg, launch.longitude_deg, launch.elevation_m],
        "rail": [launch.rail_length_m, launch.rail_inclination_deg, launch.rail_heading_deg],
        "weather": weather,
    });
    sha256_hex(flown.to_string().as_bytes())
}

/// Makes every case, in the real-flights report's order, from the flights it compares and the
/// files under `refs/`. No flight is flown.
///
/// # Errors
///
/// [`BenchmarkError`] if a file is missing or doesn't read, a notebook no longer records the
/// permission cited, or the real-flights report has no logged apogee for a flight.
pub fn build(root: &Path) -> Result<Vec<Built>, BenchmarkError> {
    let logged = logged_apogees(root)?;
    let apogee = |id: &str| {
        logged.get(id).copied().ok_or_else(|| {
            wrong(
                crate::real_flight::REPORT_JSON,
                format!("no logged apogee for {id}"),
            )
        })
    };
    let conversion = checked_conversion(root)?;
    let mut built = Vec::new();
    for flight in &FLIGHTS {
        let example = Example::compared_first(flight);
        built.push(build_example(root, &example, apogee(flight.id)?)?);
    }
    for flight in &NEW_FLIGHTS {
        let example = Example::predicted_first(flight, &conversion.converted);
        built.push(build_example(root, &example, apogee(flight.id)?)?);
    }
    for flight in &DESIGN_FILE_FLIGHTS {
        built.push(build_design_file(root, flight, apogee(flight.id)?)?);
    }
    Ok(built)
}

/// The cases file of `built`.
#[must_use]
pub fn cases_of(built: &[Built]) -> Cases {
    Cases {
        format: CASES_FORMAT.to_owned(),
        version: VERSION,
        rule: RULE.to_owned(),
        cases: built.iter().map(|built| built.case.clone()).collect(),
    }
}

/// Reads and checks the committed cases: the format, the version and the rule are this code's, no
/// id repeats, and every file in the repository is the one the case names.
///
/// # Errors
///
/// [`BenchmarkError`] naming what doesn't hold.
pub fn read_cases(root: &Path) -> Result<Cases, BenchmarkError> {
    let bytes = read_bytes(root, CASES, "reading the benchmark's cases")?;
    let cases: Cases =
        serde_json::from_slice(&bytes).map_err(|error| wrong(CASES, error.to_string()))?;
    check_cases(root, &cases)?;
    Ok(cases)
}

/// Checks `cases` as [`read_cases`] says.
fn check_cases(root: &Path, cases: &Cases) -> Result<(), BenchmarkError> {
    if cases.format != CASES_FORMAT || cases.version != VERSION || cases.rule != RULE {
        return Err(wrong(
            CASES,
            "its format, version or rule is not this program's",
        ));
    }
    let mut seen = BTreeSet::new();
    for case in &cases.cases {
        if !seen.insert(case.id.as_str()) {
            return Err(wrong(CASES, format!("the case {} is there twice", case.id)));
        }
        let mut files = vec![&case.design.ork, &case.motor.thrust_file, &case.log.file];
        files.extend(&case.design.json);
        if let CaseWeather::Table { file, .. } = &case.weather {
            files.push(file);
        }
        for file in files {
            if file.license.trim().is_empty() || (file.path.is_none() && file.url.is_none()) {
                return Err(wrong(
                    CASES,
                    format!("a file of {} has no license or no source", case.id),
                ));
            }
            if let Some(path) = &file.path
                && sha256_hex(&read_bytes(root, path, "reading a file of a case")?) != file.sha256
            {
                return Err(wrong(
                    path,
                    format!("not the file {CASES} names for {}", case.id),
                ));
            }
        }
    }
    Ok(())
}

/// Refuses words a report's table can't hold: a `|`, a `<` or a line break.
fn printable(file: &str, what: &str, value: &str) -> Result<(), BenchmarkError> {
    if value.contains(['|', '<']) || value.contains(char::is_control) {
        return Err(wrong(
            file,
            format!("`{what}` holds a `|`, a `<` or a line break, which a table can't"),
        ));
    }
    Ok(())
}

/// Whether `name` is printable ASCII with single spaces, inside it only. An invisible character, or
/// a letter of another alphabet that looks like a Latin one, would let two names look the same.
fn plain_name(name: &str) -> bool {
    name.trim() == name
        && !name.contains("  ")
        && name.chars().all(|c| c == ' ' || c.is_ascii_graphic())
}

/// Reads one predictions file's text and checks that it answers `cases`.
///
/// # Errors
///
/// [`BenchmarkError`] if it isn't a predictions file, answers another version of the cases, gives
/// the simulator a name that isn't plain ASCII with single spaces, says it used the log of a flight
/// that isn't one of them or names one twice, has words a table can't hold, or doesn't answer every
/// case exactly once with either a height between 0 and [`HIGHEST_APOGEE_M`] or a reason.
pub fn read_predictions(
    file: &str,
    text: &str,
    cases: &Cases,
) -> Result<Predictions, BenchmarkError> {
    // Some editors on Windows open a file with a byte-order mark, which JSON has no place for.
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let predictions: Predictions =
        serde_json::from_str(text).map_err(|error| wrong(file, error.to_string()))?;
    if predictions.format != PREDICTIONS_FORMAT {
        return Err(wrong(
            file,
            format!("its format is not `{PREDICTIONS_FORMAT}`"),
        ));
    }
    if predictions.cases_version != cases.version {
        return Err(wrong(
            file,
            format!(
                "it answers version {} of the cases; these are version {}",
                predictions.cases_version, cases.version
            ),
        ));
    }
    for (what, value) in [
        ("simulator", &predictions.simulator),
        ("simulator_version", &predictions.simulator_version),
        ("how", &predictions.how),
        ("drag", &predictions.drag),
    ] {
        if value.trim().is_empty() {
            return Err(wrong(file, format!("`{what}` is empty")));
        }
        printable(file, what, value)?;
    }
    if !plain_name(&predictions.simulator) {
        return Err(wrong(
            file,
            "`simulator` starts or ends with a space, has two in a row, or holds a character that \
             isn't plain ASCII: two names could look the same"
                .to_owned(),
        ));
    }
    let known: BTreeSet<&str> = cases.cases.iter().map(|case| case.id.as_str()).collect();
    if let Some(unknown) = predictions
        .logs_used
        .iter()
        .find(|id| !known.contains(id.as_str()))
    {
        return Err(wrong(
            file,
            format!("`logs_used` names `{unknown}`, which is not a case"),
        ));
    }
    // The report says "all 12" by the count, so a case named twice would hide one left out.
    let mut used = BTreeSet::new();
    if let Some(twice) = predictions.logs_used.iter().find(|id| !used.insert(*id)) {
        return Err(wrong(file, format!("`logs_used` names `{twice}` twice")));
    }
    let mut answered = BTreeSet::new();
    for answer in &predictions.predictions {
        let id = answer.case.as_str();
        if !known.contains(id) {
            return Err(wrong(file, format!("`{id}` is not a case")));
        }
        if !answered.insert(id) {
            return Err(wrong(file, format!("it answers `{id}` twice")));
        }
        if let Some(reason) = &answer.not_flown {
            printable(file, "not_flown", reason)?;
        }
        match (answer.apogee_m, answer.not_flown.as_deref()) {
            (Some(apogee_m), None) if apogee_m > 0.0 && apogee_m <= HIGHEST_APOGEE_M => {}
            (Some(apogee_m), None) => {
                return Err(wrong(
                    file,
                    format!(
                        "`{id}`'s apogee, {apogee_m} m, is not between 0 and {HIGHEST_APOGEE_M} m"
                    ),
                ));
            }
            (None, Some(reason)) if !reason.trim().is_empty() => {}
            _ => {
                return Err(wrong(
                    file,
                    format!(
                        "`{id}` needs an `apogee_m` or a reason in `not_flown`, one of the two"
                    ),
                ));
            }
        }
    }
    if let Some(missing) = known.iter().find(|id| !answered.contains(*id)) {
        return Err(wrong(
            file,
            format!(
                "it doesn't answer `{missing}`: give an apogee, or say in `not_flown` why there \
                 is none"
            ),
        ));
    }
    Ok(predictions)
}

/// The air of `case`, from its committed table.
///
/// # Errors
///
/// [`BenchmarkError`] if the table can't be read.
pub fn air(root: &Path, case: &Case) -> Result<Box<dyn Atmosphere>, BenchmarkError> {
    match &case.weather {
        CaseWeather::Table { file, .. } => Ok(Box::new(table_of(root, case, file)?)),
        CaseWeather::StandardAtmosphere { .. } => Ok(Box::new(Ussa76::standard())),
    }
}

/// The table `file` of `case`, read.
fn table_of(
    root: &Path,
    case: &Case,
    file: &SourceFile,
) -> Result<SoundingProfile, BenchmarkError> {
    let path = file
        .path
        .as_deref()
        .ok_or_else(|| wrong(CASES, format!("{}'s table has no path", case.id)))?;
    let text = fs::read_to_string(root.join(path))
        .map_err(|error| wrong(path, format!("reading it: {error}")))?;
    read_weather_table(path, &text, case.launch.latitude_deg)
}

/// The air and wind of a case that has a table of them, or `None` for the standard atmosphere's.
///
/// # Errors
///
/// [`BenchmarkError`] if the table can't be read or gives no wind.
pub fn day(
    root: &Path,
    case: &Case,
) -> Result<Option<(SoundingProfile, LayeredWind)>, BenchmarkError> {
    let CaseWeather::Table { file, .. } = &case.weather else {
        return Ok(None);
    };
    let air = table_of(root, case, file)?;
    let wind = air
        .wind()
        .ok_or_else(|| wrong(CASES, format!("{}'s table gives no wind", case.id)))?
        .clone();
    Ok(Some((air, wind)))
}

/// What the altimeter of `case` reads, m above the pad, at the true height `height_m` above it.
///
/// # Errors
///
/// [`BenchmarkError`] if the case's altimeter isn't a barometric one, or its air has no pressure
/// there.
pub fn altimeter_reading_m(
    case: &Case,
    air: &dyn Atmosphere,
    height_m: f64,
) -> Result<f64, BenchmarkError> {
    // Every log here is read as a barometric altimeter's. A flight logged as a true height would
    // need a rule of its own, and this refuses it until it has one.
    if !case.log.altimeter.starts_with("barometric") {
        return Err(wrong(
            CASES,
            format!(
                "{}'s altimeter is `{}`, which the rule doesn't cover",
                case.id, case.log.altimeter
            ),
        ));
    }
    let day = |error: hpr_atmos::AtmosError| wrong(CASES, format!("{}: {error}", case.id));
    Barometer::on_pad(air, case.launch.elevation_m, 0.0)
        .and_then(|barometer| barometer.reading_m(height_m))
        .map_err(day)
}

/// The means over `scores`, or `None` if none has an error.
#[must_use]
pub fn means<'a>(scores: impl IntoIterator<Item = &'a CaseScore>) -> Option<Means> {
    let errors: Vec<(f64, f64)> = scores
        .into_iter()
        .filter_map(|score| Some((score.error_percent?, score.error_as_height_percent?)))
        .collect();
    let count = u32::try_from(errors.len()).ok().filter(|&n| n > 0)?;
    let mean = |values: &mut dyn Iterator<Item = f64>| values.sum::<f64>() / f64::from(count);
    Some(Means {
        flights: errors.len(),
        mean_absolute_error_percent: mean(&mut errors.iter().map(|(error, _)| error.abs())),
        mean_error_percent: mean(&mut errors.iter().map(|(error, _)| *error)),
        within_5_percent: errors
            .iter()
            .filter(|(error, _)| error.abs() <= 5.0)
            .count(),
        mean_absolute_error_as_heights_percent: mean(&mut errors.iter().map(|(_, h)| h.abs())),
    })
}

/// `value` to six decimals, a micrometer or a millionth of a point: far below what a score can
/// mean, and above where two platforms' `exp` and `powf` part.
fn to_micro(value: f64) -> f64 {
    (value * 1e6).round() / 1e6
}

/// Scores `predictions` on `cases`, by [`RULE`]. Each reading and error is kept to six decimals,
/// so that every platform writes the same report.
///
/// # Errors
///
/// [`BenchmarkError`] if a case's air can't be read, or has no pressure at a predicted height.
pub fn score(
    root: &Path,
    cases: &Cases,
    predictions: &Predictions,
) -> Result<Score, BenchmarkError> {
    let mut rows = Vec::new();
    for case in &cases.cases {
        let answer = predictions
            .predictions
            .iter()
            .find(|answer| answer.case == case.id)
            .ok_or_else(|| wrong(&predictions.simulator, format!("no answer for {}", case.id)))?;
        let log_m = case.log.apogee_m;
        let reading_m = answer
            .apogee_m
            .map(|height_m| altimeter_reading_m(case, &*air(root, case)?, height_m))
            .transpose()?;
        let percent = |apogee_m: f64| to_micro(100.0 * (apogee_m - log_m) / log_m);
        rows.push(CaseScore {
            case: case.id.clone(),
            apogee_m: answer.apogee_m,
            reading_m: reading_m.map(to_micro),
            error_percent: reading_m.map(percent),
            error_as_height_percent: answer.apogee_m.map(percent),
            not_flown: answer.not_flown.clone(),
        });
    }
    Ok(Score {
        simulator: predictions.simulator.clone(),
        simulator_version: predictions.simulator_version.clone(),
        drag: predictions.drag.clone(),
        how: predictions.how.clone(),
        logs_used: predictions.logs_used.clone(),
        flown: means(&rows),
        day_air: means(rows.iter().zip(&cases.cases).filter_map(|(row, case)| {
            matches!(case.weather, CaseWeather::Table { own_day: true, .. }).then_some(row)
        })),
        cases: rows,
    })
}

/// HPR Sim's own predictions file: each flight's height as the real-flights report flies it, so
/// the benchmark and that report can't state two apogees for one flight.
///
/// # Errors
///
/// [`BenchmarkError`] if the committed report can't be read or lacks a case.
pub fn hpr_predictions(root: &Path, cases: &Cases) -> Result<Predictions, BenchmarkError> {
    let report = real_flight_report(root)?;
    let heights: BTreeMap<&str, f64> = report
        .flights
        .iter()
        .map(|row| (row.id.as_str(), row.hpr_height_apogee_m))
        .chain(
            report
                .predicted_first
                .iter()
                .map(|row| (row.id.as_str(), row.hpr_height_apogee_m)),
        )
        .collect();
    let predictions = cases
        .cases
        .iter()
        .map(|case| {
            let height = heights.get(case.id.as_str()).ok_or_else(|| {
                wrong(
                    crate::real_flight::REPORT_JSON,
                    format!("no flight of {}", case.id),
                )
            })?;
            Ok(Prediction {
                case: case.id.clone(),
                apogee_m: Some(rounded(*height, 3)),
                not_flown: None,
            })
        })
        .collect::<Result<Vec<_>, BenchmarkError>>()?;
    Ok(Predictions {
        format: PREDICTIONS_FORMAT.to_owned(),
        cases_version: VERSION,
        simulator: "HPR Sim".to_owned(),
        simulator_version: env!("CARGO_PKG_VERSION").to_owned(),
        how: "`cargo xtask real-flights`: each flight on the case's design, motor, launch and \
              weather, with HPR Sim's default settings. A correction fitted to other flights, a \
              0.94 scale on every motor's impulse, was turned down because it made these flights \
              worse (decision record ADR-348). So every log here is named as used."
            .to_owned(),
        drag: "its own, from the design".to_owned(),
        // ADR-348's rule let the 12 logs decide that no correction ships.
        logs_used: cases.cases.iter().map(|case| case.id.clone()).collect(),
        predictions,
        record: None,
    })
}

/// Each case's flight flown as `variant`: its greatest true height above the pad, m, by id.
fn varied_heights_m(
    root: &Path,
    variant: Variant,
) -> Result<BTreeMap<String, f64>, BenchmarkError> {
    let mut heights = BTreeMap::new();
    for flight in &FLIGHTS {
        let flown = fly_varied(root, flight, variant)?;
        heights.insert(flight.id.to_owned(), flown.height_apogee_m);
    }
    for (id, flown) in varied_apogees(root, variant)? {
        heights.insert(id, flown?.height_apogee_m);
    }
    Ok(heights)
}

/// The heights `predictions` answers, by case: what a file of [`whole_base_predictions`] records of
/// the flights it was made beside.
pub fn beside_apogees_m(predictions: &Predictions) -> BTreeMap<String, Option<f64>> {
    predictions
        .predictions
        .iter()
        .map(|answer| (answer.case.clone(), answer.apogee_m))
        .collect()
}

/// HPR Sim's flights again with the whole base's drag kept while the motor burns
/// ([`Variant::WHOLE_BASE`]), as OpenRocket 24.12 keeps it. Its own rule, which
/// [`hpr_predictions`] flies, takes the motor case off the base, and issue
/// [#633](https://github.com/nrdptel/fusionspace-eridanus/issues/633) plans to change that. The
/// report scores this file beside the simulators', to say how much of HPR Sim's score rests on the
/// rule. It is no simulator's entry.
///
/// # Errors
///
/// [`BenchmarkError`] if a file under `refs/` is missing, a flight doesn't fly, or one flown the
/// same way without the change doesn't give HPR Sim's own height.
pub fn whole_base_predictions(root: &Path, cases: &Cases) -> Result<Predictions, BenchmarkError> {
    let own = hpr_predictions(root, cases)?;
    // The control: flown the same way without the change, each gives HPR Sim's own height, so what
    // the change moves is the base's drag and nothing else.
    let again = varied_heights_m(root, Variant::TIP_OFF)?;
    for answer in &own.predictions {
        let same = again.get(&answer.case).map(|height| rounded(*height, 3));
        if same != answer.apogee_m {
            return Err(wrong(
                WHOLE_BASE_FILE,
                format!(
                    "{}: flown again unchanged it reaches {same:?} m, not {:?} m",
                    answer.case, answer.apogee_m
                ),
            ));
        }
    }
    let heights = varied_heights_m(root, Variant::WHOLE_BASE)?;
    let predictions = cases
        .cases
        .iter()
        .map(|case| {
            let height = heights
                .get(&case.id)
                .ok_or_else(|| wrong(WHOLE_BASE_FILE, format!("no flight of {}", case.id)))?;
            Ok(Prediction {
                case: case.id.clone(),
                apogee_m: Some(rounded(*height, 3)),
                not_flown: None,
            })
        })
        .collect::<Result<Vec<_>, BenchmarkError>>()?;
    Ok(Predictions {
        format: PREDICTIONS_FORMAT.to_owned(),
        cases_version: VERSION,
        simulator: "HPR Sim".to_owned(),
        simulator_version: "with the whole base under power".to_owned(),
        how: "`cargo xtask benchmark --cases`: HPR Sim's own flights, with the whole base's drag \
              kept while the motor burns"
            .to_owned(),
        drag: "its own, from the design, with the whole base's drag under power".to_owned(),
        logs_used: cases.cases.iter().map(|case| case.id.clone()).collect(),
        predictions,
        // The flights these stand beside: the report refuses the file once HPR Sim's have moved.
        record: Some(json!({ "beside_apogees_m": beside_apogees_m(&own) })),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn root() -> std::path::PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .ancestors()
            .nth(2)
            .expect("the crate is two folders down")
            .to_path_buf()
    }

    fn cases() -> Cases {
        read_cases(&root()).expect("the committed cases read")
    }

    /// A predictions file that answers every case at `height_m`.
    fn answers(cases: &Cases, height_m: f64) -> Predictions {
        Predictions {
            format: PREDICTIONS_FORMAT.to_owned(),
            cases_version: VERSION,
            simulator: "A simulator".to_owned(),
            simulator_version: "1".to_owned(),
            how: "by hand".to_owned(),
            drag: "its own".to_owned(),
            logs_used: Vec::new(),
            predictions: cases
                .cases
                .iter()
                .map(|case| Prediction {
                    case: case.id.clone(),
                    apogee_m: Some(height_m),
                    not_flown: None,
                })
                .collect(),
            record: None,
        }
    }

    /// Why the file `predictions` is refused.
    fn refusal(predictions: &Predictions) -> String {
        let text = serde_json::to_string(predictions).expect("it writes");
        read_predictions("mine.json", &text, &cases())
            .expect_err("it is refused")
            .to_string()
    }

    /// Dry air at one temperature from sea level up, in hydrostatic balance, with a wind.
    fn isothermal(temperature_k: f64) -> SoundingProfile {
        let levels = (0..=10)
            .map(|k| SoundingLevel {
                height_msl_m: 500.0 * f64::from(k),
                temperature_k,
                pressure_pa: (k == 0).then_some(101_325.0),
                relative_humidity: None,
                wind_speed_m_s: Some(4.0),
                wind_direction_from_rad: Some(1.0),
            })
            .collect();
        SoundingProfile::new(levels, 0.8, WindInterpolation::Components).expect("a column of air")
    }

    /// The rule against the barometer's formula worked by hand. In isothermal air of temperature T
    /// the pressure at height h is P₀ exp(−g₀h/(RT)), and the 1976 standard reads a pressure P as
    /// (T₀/L)(1 − (P/P₀)^(RL/g₀)), with T₀ = 288.15 K, L = 6.5 K/km and g₀/R = 34.1632 K/km
    /// (US Standard Atmosphere 1976, eq. 33a). At 303.15 K and 3,000 m, P/P₀ = exp(−0.338082) =
    /// 0.713137, whose power 0.190263 is 0.937701, so the altimeter reads 2,761.8 m: 8% low.
    #[test]
    fn a_warm_days_altimeter_reads_low_by_the_formula() {
        let mut case = cases().cases.remove(0);
        case.launch.elevation_m = 0.0;
        let reading = altimeter_reading_m(&case, &isothermal(303.15), 3000.0).expect("it reads");
        assert!((reading - 2761.8).abs() < 3.0, "{reading}");
        // In the standard's own air it reads the height, less the geopotential's 0.03% at 2 km.
        let standard = Ussa76::standard();
        let reading = altimeter_reading_m(&case, &standard, 2000.0).expect("it reads");
        assert!((reading - 1999.4).abs() < 0.1, "{reading}");
        // Zero is zero in any air.
        let pad = altimeter_reading_m(&case, &isothermal(303.15), 0.0).expect("it reads");
        assert!(pad.abs() < 1e-9, "{pad}");
        case.log.altimeter = "height".to_owned();
        assert!(altimeter_reading_m(&case, &standard, 2000.0).is_err());
    }

    /// A score worked by hand: three flights read 10% high, 4% low and not flown.
    #[test]
    fn the_means_are_the_flown_flights_and_skip_no_sign() {
        let row = |error: Option<f64>| CaseScore {
            case: "a".to_owned(),
            apogee_m: error,
            reading_m: error,
            error_percent: error,
            error_as_height_percent: error.map(|error| error + 1.0),
            not_flown: None,
        };
        let rows = [row(Some(10.0)), row(Some(-4.0)), row(None)];
        let means = means(&rows).expect("two flew");
        assert_eq!(means.flights, 2);
        assert!((means.mean_absolute_error_percent - 7.0).abs() < 1e-12);
        assert!((means.mean_error_percent - 3.0).abs() < 1e-12);
        assert_eq!(means.within_5_percent, 1);
        assert!((means.mean_absolute_error_as_heights_percent - 7.0).abs() < 1e-12);
        assert_eq!(super::means(&rows[2..]), None);
    }

    /// Two simulators that give one height get one score, whatever else their files say.
    #[test]
    fn the_same_heights_score_the_same_for_any_simulator() {
        let cases = cases();
        let mine = answers(&cases, 2500.0);
        let theirs = Predictions {
            simulator: "Another".to_owned(),
            drag: "a curve it was given".to_owned(),
            how: "in its window".to_owned(),
            ..mine.clone()
        };
        let score = |file: &Predictions| score(&root(), &cases, file).expect("it scores");
        assert_eq!(score(&mine).cases, score(&theirs).cases);
        assert_eq!(score(&mine).flown, score(&theirs).flown);
    }

    #[test]
    fn a_predictions_file_reads_back_as_written() {
        let cases = cases();
        let mut file = answers(&cases, 1234.5);
        file.predictions[3].apogee_m = None;
        file.predictions[3].not_flown = Some("its window froze".to_owned());
        file.logs_used = vec![cases.cases[1].id.clone()];
        let text = serde_json::to_string(&file).expect("it writes");
        let read = read_predictions("mine.json", &text, &cases).expect("it reads");
        assert_eq!(read, file);
        let score = score(&root(), &cases, &read).expect("it scores");
        assert_eq!(score.flown.expect("11 flew").flights, cases.cases.len() - 1);
        assert_eq!(
            score.cases[3].not_flown.as_deref(),
            Some("its window froze")
        );
        assert_eq!(score.logs_used, file.logs_used);
    }

    /// The fields of a case that are words about it, or where a file is kept: its hash says what
    /// it holds. No flight and no score turns on them.
    const WORDS: [&str; 10] = [
        "title",
        "source",
        "name",
        "path",
        "url",
        "license",
        "apogee_rule",
        "altimeter_evidence",
        "untraced",
        "note",
    ];

    /// `value` without the [`WORDS`], however deep.
    fn without_words(value: Value) -> Value {
        match value {
            Value::Object(fields) => (fields.into_iter())
                .filter(|(name, _)| !WORDS.contains(&name.as_str()))
                .map(|(name, value)| (name, without_words(value)))
                .collect(),
            Value::Array(items) => items.into_iter().map(without_words).collect(),
            other => other,
        }
    }

    /// The SHA-256 of what `cases` ask and are scored by: the version, the rule and every field of
    /// each case but the [`WORDS`], so a field added to a case is in it unless it is listed there.
    fn asked_sha256(cases: &Cases) -> String {
        let asked = without_words(serde_json::to_value(&cases.cases).expect("cases are JSON"));
        sha256_hex(json!([cases.version, RULE, asked]).to_string().as_bytes())
    }

    /// What version 1 of the cases asks of a simulator, so that a change to it can't keep the
    /// version. If this fails, the rule or a field of a case outside the [`WORDS`] changed: raise
    /// [`VERSION`], fly the listed simulators again, then write the new digest here.
    #[test]
    fn the_version_names_one_set_of_cases() {
        assert_eq!(
            (VERSION, asked_sha256(&cases()).as_str()),
            (
                1,
                "96c291b001ed193c90e7b26aee03a9c8d09520268af40d58f1bf6ef996051eb9"
            ),
            "the cases changed and kept their version"
        );
    }

    /// A change planted in a case.
    type Change = fn(&mut Case);

    /// The digest behind the version moves with each input one simulator flies and another
    /// doesn't, and with what sorts a flight in the scores, but not with a case's words.
    #[test]
    fn the_versions_digest_holds_what_a_flight_is_scored_by() {
        let committed = cases();
        let digest = asked_sha256(&committed);
        let changed = |change: Change| {
            let mut cases = committed.clone();
            // Cavour: a design made here, with a table of its own day's air.
            let cavour = cases.cases.iter_mut().find(|case| case.id == "cavour");
            change(cavour.expect("Cavour is a case"));
            asked_sha256(&cases) != digest
        };
        let scored: [(&str, Change); 9] = [
            ("motor case", |case| case.motor.case_diameter_m = 0.098),
            ("design", |case| {
                let json = case.design.json.as_mut().expect("made here");
                json.sha256 = "0".repeat(64);
            }),
            ("day", |case| match &mut case.weather {
                CaseWeather::Table { own_day, .. } => *own_day = !*own_day,
                CaseWeather::StandardAtmosphere { .. } => panic!("Cavour's air is a table"),
            }),
            ("hour", |case| case.launch.time_utc = None),
            ("rocket", |case| case.rocket = "Another".to_owned()),
            ("altimeter", |case| {
                case.log.altimeter = "another".to_owned()
            }),
            ("log", |case| case.log.file.sha256 = "0".repeat(64)),
            ("logged apogee", |case| case.log.apogee_m += 1.0),
            ("mass", |case| case.mass.liftoff_kg += 0.001),
        ];
        for (what, change) in scored {
            assert!(changed(change), "a changed {what} kept the version");
        }
        let words: [Change; 3] = [
            |case| case.title.push('.'),
            |case| case.note.push('.'),
            |case| case.log.file.license.push('.'),
        ];
        for change in words {
            assert!(!changed(change), "words alone moved the version");
        }
    }

    /// Words a table can't hold are refused wherever a page prints them.
    #[test]
    fn words_that_would_break_a_table_are_refused() {
        let good = answers(&cases(), 1000.0);
        for bad in ["A | B", "A\nB", "A <!-- benchmark: scores end -->"] {
            for spoil in [
                (|file: &mut Predictions, bad| file.simulator = bad)
                    as fn(&mut Predictions, String),
                |file, bad| file.simulator_version = bad,
                |file, bad| file.drag = bad,
                |file, bad| file.how = bad,
                |file, bad| {
                    file.predictions[0].apogee_m = None;
                    file.predictions[0].not_flown = Some(bad);
                },
            ] {
                let mut file = good.clone();
                spoil(&mut file, bad.to_owned());
                let error = refusal(&file);
                assert!(error.contains("which a table can't"), "{bad}: {error}");
            }
        }
    }

    /// Each way a file can fail to answer the cases is refused, by name.
    #[test]
    fn a_file_that_does_not_answer_every_case_once_is_refused() {
        let cases = cases();
        let good = answers(&cases, 1000.0);
        let spoiled = |spoil: &dyn Fn(&mut Predictions)| {
            let mut file = good.clone();
            spoil(&mut file);
            refusal(&file)
        };
        let first = cases.cases[0].id.clone();
        for (spoil, says) in [
            (
                &(|file: &mut Predictions| drop(file.predictions.remove(0)))
                    as &dyn Fn(&mut Predictions),
                format!("doesn't answer `{first}`"),
            ),
            (
                &|file| file.predictions.push(file.predictions[0].clone()),
                format!("answers `{first}` twice"),
            ),
            (
                &|file| file.predictions[0].case = "apollo-11".to_owned(),
                "`apollo-11` is not a case".to_owned(),
            ),
            (
                &|file| file.predictions[0].apogee_m = None,
                "one of the two".to_owned(),
            ),
            (
                &|file| file.predictions[0].not_flown = Some("both".to_owned()),
                "one of the two".to_owned(),
            ),
            (
                &|file| file.predictions[0].apogee_m = Some(0.0),
                "is not between".to_owned(),
            ),
            (
                &|file| file.predictions[0].apogee_m = Some(HIGHEST_APOGEE_M + 1.0),
                "is not between".to_owned(),
            ),
            (
                &|file| file.cases_version = VERSION + 1,
                format!("answers version {}", VERSION + 1),
            ),
            (
                &|file| file.format = "csv".to_owned(),
                "its format is not".to_owned(),
            ),
            (
                &|file| file.drag = " ".to_owned(),
                "`drag` is empty".to_owned(),
            ),
            (
                &|file| file.logs_used = vec!["my-own".to_owned()],
                "`logs_used` names `my-own`".to_owned(),
            ),
            (
                &|file| file.logs_used = vec![first.clone(), first.clone()],
                format!("`logs_used` names `{first}` twice"),
            ),
            (
                &|file| file.simulator = "OpenRocket ".to_owned(),
                "two names could look the same".to_owned(),
            ),
            (
                &|file| file.simulator = "Open  Rocket".to_owned(),
                "two names could look the same".to_owned(),
            ),
            (
                // A zero-width space, and a Cyrillic letter that looks like a Latin one.
                &|file| file.simulator = "Open\u{200b}Rocket".to_owned(),
                "two names could look the same".to_owned(),
            ),
            (
                &|file| file.simulator = "\u{41e}penRocket".to_owned(),
                "two names could look the same".to_owned(),
            ),
        ] {
            let refused = spoiled(spoil);
            assert!(refused.contains(&says), "{refused}");
        }
        // A byte-order mark, which some editors put first, changes nothing.
        let marked = format!(
            "\u{feff}{}",
            serde_json::to_string(&good).expect("it writes")
        );
        let read = read_predictions("marked.json", &marked, &cases).expect("it reads");
        assert_eq!(read, good);
        // A key the format doesn't have is refused too, so a misspelled one can't pass unread.
        let text = serde_json::to_string(&good).expect("it writes").replacen(
            "\"apogee_m\"",
            "\"apogee_ft\"",
            1,
        );
        let refused = read_predictions("mine.json", &text, &cases)
            .expect_err("it is refused")
            .to_string();
        assert!(refused.contains("apogee_ft"), "{refused}");
    }

    /// A table keeps the air to its last printed digit, and a wind from just west of north
    /// doesn't become one from 360 degrees.
    #[test]
    fn a_weather_table_reads_back_as_the_air_it_was_made_from() {
        let mut levels = isothermal(288.15).levels().to_vec();
        levels[0].wind_direction_from_rad = Some(359.999_f64.to_radians());
        for level in &mut levels {
            level.pressure_pa.get_or_insert(0.0);
        }
        for (level, k) in levels.iter_mut().zip(0_u32..) {
            level.pressure_pa = Some(101_325.0 - 5_000.0 * f64::from(k));
        }
        let air = SoundingProfile::new(levels, 0.8, WindInterpolation::Components).expect("air");
        let text = weather_table("a", "A made-up day.", &air).expect("a table");
        assert!(text.contains("\n0,101325,288.15,4,0\n"), "{text}");
        let read = read_weather_table("a.csv", &text, 0.8_f64.to_degrees()).expect("it reads");
        for (was, is) in air.levels().iter().zip(read.levels()) {
            assert!((was.height_msl_m - is.height_msl_m).abs() < 1e-9);
            assert_eq!(was.pressure_pa, is.pressure_pa);
        }
        let swapped = text.replace("height_msl_m,pressure_pa", "pressure_pa,height_msl_m");
        assert!(read_weather_table("a.csv", &swapped, 45.0).is_err());
        let short = text.replace("0,101325,288.15,4,0", "0,101325,288.15,4");
        assert!(read_weather_table("a.csv", &short, 45.0).is_err());
    }

    /// Every file of a case has a license and a source, and a committed one is the file named.
    #[test]
    fn a_case_with_an_unlicensed_unsourced_or_changed_file_is_refused() {
        let (root, good) = (root(), cases());
        let refused = |spoil: &dyn Fn(&mut Cases)| {
            let mut cases = good.clone();
            spoil(&mut cases);
            check_cases(&root, &cases)
                .expect_err("it is refused")
                .to_string()
        };
        let files: [fn(&mut Case) -> &mut SourceFile; 5] = [
            |case| &mut case.design.ork,
            |case| case.design.json.as_mut().expect("the first case has one"),
            |case| &mut case.motor.thrust_file,
            |case| &mut case.log.file,
            |case| match &mut case.weather {
                CaseWeather::Table { file, .. } => file,
                CaseWeather::StandardAtmosphere { .. } => panic!("the first case has a table"),
            },
        ];
        for file in files {
            let unlicensed = refused(&|cases| file(&mut cases.cases[0]).license = " ".to_owned());
            assert!(
                unlicensed.contains("no license or no source"),
                "{unlicensed}"
            );
            let unsourced = refused(&|cases| {
                let file = file(&mut cases.cases[0]);
                (file.path, file.url) = (None, None);
            });
            assert!(unsourced.contains("no license or no source"), "{unsourced}");
        }
        let changed = refused(&|cases| cases.cases[0].design.ork.sha256 = "0".repeat(64));
        assert!(changed.contains("not the file"), "{changed}");
        let twice = refused(&|cases| cases.cases.push(cases.cases[0].clone()));
        assert!(twice.contains("there twice"), "{twice}");
        let other = refused(&|cases| cases.rule.push('!'));
        assert!(other.contains("not this program's"), "{other}");
    }

    /// The committed cases are the flights the real-flights report compares, each with its logged
    /// apogee, and every file they name has a license and a source ([`read_cases`] checks those
    /// and the SHA-256 of each committed one).
    #[test]
    fn the_cases_are_the_real_flights_reports() {
        let cases = cases();
        let logged = logged_apogees(&root()).expect("the report reads");
        assert_eq!(cases.cases.len(), logged.len());
        for case in &cases.cases {
            let report_m = logged[&case.id];
            assert!(
                (case.log.apogee_m - report_m).abs() <= 0.0005,
                "{}: {} against {report_m}",
                case.id,
                case.log.apogee_m
            );
        }
    }

    /// Scored by this rule, HPR Sim's heights give the real-flights report's errors. The two feed one
    /// barometer from inputs of their own: that report from the flight's own start and its ERA5
    /// file, this one from the pad and the committed table.
    #[test]
    fn hpr_sims_score_is_the_real_flights_reports() {
        let (root, cases) = (root(), cases());
        let report = real_flight_report(&root).expect("the report reads");
        let predictions = hpr_predictions(&root, &cases).expect("the heights read");
        let score = score(&root, &cases, &predictions).expect("it scores");
        for row in &score.cases {
            let theirs = report
                .flights
                .iter()
                .map(|flight| (&flight.id, flight.apogee_error_percent))
                .chain(
                    report
                        .predicted_first
                        .iter()
                        .map(|flight| (&flight.id, flight.apogee_error_percent)),
                )
                .find(|(id, _)| **id == row.case)
                .expect("the flight is there")
                .1;
            let ours = row.error_percent.expect("it flew");
            assert!(
                (ours - theirs).abs() < 0.005,
                "{}: {ours} against {theirs}",
                row.case
            );
        }
        let means = score.flown.expect("it flew");
        let summary = &report.summary;
        assert!(
            (means.mean_absolute_error_percent - summary.mean_absolute_apogee_error_percent).abs()
                < 0.005
        );
        assert!((means.mean_error_percent - summary.mean_apogee_error_percent).abs() < 0.005);
    }

    /// A case's `.ork` is the airframe the JSON design holds: read back, it has the same parts,
    /// lengths, mass, balance and finishes without a motor.
    #[test]
    fn a_cases_ork_is_the_designs_airframe() {
        /// Each part, with every one inside it, by its UUID.
        fn parts<'a>(flight: &str, of: &'a [Component], into: &mut Vec<(String, &'a Component)>) {
            for part in of {
                into.push((part_uuid(flight, &part.id), part));
                parts(flight, &part.children, into);
            }
        }
        /// Each `<finish>` under `element`, by its part's `<id>`.
        fn finishes(element: &ork::Element, into: &mut BTreeMap<String, String>) {
            if let (Some(id), Some(finish)) = (element.child("id"), element.child("finish")) {
                into.insert(id.text(), finish.text());
            }
            element.elements().for_each(|child| finishes(child, into));
        }
        let root = root();
        let (mut read, mut mirrors) = (0, BTreeSet::new());
        for case in cases().cases {
            let (Some(path), Some(json)) = (&case.design.ork.path, &case.design.json) else {
                continue;
            };
            let bytes = fs::read(root.join(path)).expect("the .ork");
            let file = ork::read(&bytes).expect("it reads");
            assert!(file.warnings.is_empty(), "{path}: {:?}", file.warnings);
            let ork = ork::design(&file.value);
            let other = |warning: &&ork::Warning| !warning.message.contains("finish");
            let other: Vec<_> = ork.warnings.iter().filter(other).collect();
            assert!(other.is_empty(), "{path}: {other:?}");
            let json = json.path.as_deref().expect("a committed design");
            let text = fs::read(root.join(json)).expect("the design");
            let mut value: Value = serde_json::from_slice(&text).expect("JSON");
            // Its motor names a thrust file and holds no curve.
            value["configurations"] = Value::Array(Vec::new());
            let ours: Rocket = serde_json::from_value(value).expect("it reads");

            let mut said = BTreeMap::new();
            finishes(&file.value.document.root, &mut said);
            let mut named = Vec::new();
            for stage in &ours.stages {
                parts(&case.id, &stage.components, &mut named);
            }
            for (id, part) in named {
                let roughness_m = part.finish.unwrap_or_default().roughness_m().expect("one");
                // OpenRocket's words for the two these designs have.
                let word = if roughness_m == 0.0 { MIRROR } else { "smooth" };
                assert!(roughness_m == 0.0 || (roughness_m - 20e-6).abs() < 1e-12);
                match said.get(&id) {
                    Some(finish) => assert_eq!(finish, word, "{path}: {}", part.id),
                    // A part inside the body has no finish.
                    None => assert_eq!(part.finish, None, "{path}: {}", part.id),
                }
                if word == MIRROR {
                    mirrors.insert(case.id.clone());
                }
            }

            let (ours, theirs) = (
                ours.lay_out().expect("it lays out"),
                ork.value.rocket.lay_out().expect("it lays out"),
            );
            let (a, b) = (&ours.layout().structure, &theirs.layout().structure);
            assert!((a.mass_kg - b.mass_kg).abs() < 1e-9, "{path}");
            assert!((a.cg_m.z - b.cg_m.z).abs() < 1e-9, "{path}");
            assert!(
                (b.mass_kg - case.mass.without_motor_kg).abs() < 1e-4,
                "{path}"
            );
            let (ours, theirs) = (ours.layout(), theirs.layout());
            assert!((ours.length_m - theirs.length_m).abs() < 1e-9, "{path}");
            assert!(
                (ours.reference_diameter_m - theirs.reference_diameter_m).abs() < 1e-9,
                "{path}"
            );
            assert_eq!(ours.components.len(), theirs.components.len(), "{path}");
            read += 1;
        }
        assert_eq!(mirrors, ["cavour", "juno-iii"].map(str::to_owned).into());
        assert_eq!(read, 10);
    }
}
