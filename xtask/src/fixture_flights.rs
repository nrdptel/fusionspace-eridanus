//! `cargo xtask fixture-flights [conditions | --check]`: flies the private collection's tier-A
//! flights from a `.ork` in their day's weather, in hpr and in OpenRocket, and compares each with
//! its logged apogee (M2.3c1, ADR-184; the manifest rechecked against the collection's catalog in
//! M2.3c5, ADR-238).
//!
//! The collection, `hpr-sim-fixtures` (ADR-151), pairs each tier-A flight's design as flown with
//! the barometric log of the same flight, its exact commercial motor, its date and site, and the
//! ERA5 reanalysis of its day. Its license allows only aggregate statistics to be published, so
//! everything per flight stays on this machine:
//!
//! - the manifest, [`MANIFEST`] under the gitignored `corpus/`, reads each flight's free-text row
//!   into numbers: which `.ork` and configuration, when and where, the rail, the ERA5 file, the
//!   logged apogee and what read it, an early deployment, why a flight is left out of the
//!   errors, if it is, and the tier the collection's catalog gives it;
//! - `validation/oracles/netcdf/fixture_era5.py` converts each ERA5 file to the classic format
//!   `hpr_io::netcdf` reads, under the gitignored `corpus-out/`;
//! - `conditions` writes [`CONDITIONS`]: each flight's configuration, as hpr chooses it, and its
//!   weather as OpenRocket takes it, the pad's temperature and pressure (its atmosphere is the
//!   standard one through them) and the wind every [`WIND_STEP_M`] up (its multi-level wind);
//! - `validation/oracles/openrocket/fixture_flights.py` flies those in OpenRocket 24.12 with
//!   nothing deployed and writes [`RECORD`];
//! - this flies hpr in the whole ERA5 profile, and again in OpenRocket's air (the standard
//!   atmosphere anchored at the pad, [`Ussa76::anchored`], in the same wind), with nothing
//!   deployed. The flight held to the log flies as HPR Sim does by default, the tip-off phase
//!   where the design has two guides; each flight held to OpenRocket flies with the phase off,
//!   as OpenRocket has none (M1.14b15, ADR-363). It turns each logged barometric apogee into
//!   the height climbed in the day's air ([`Barometer::height_m`]), and writes only aggregates,
//!   [`REPORT_JSON`] and [`REPORT_MD`].
//! - `validation/oracles/openrocket/histories.py` records OpenRocket's thrust, mass, center of
//!   mass and drag coefficient along each of its flights ([`crate::histories`], M2.3c11), and
//!   this flies HPR Sim on them, one swapped in after another, to split the gap between the two
//!   simulators' apogees into thrust, mass, drag and other on each flight both fly, or count
//!   the flight under why it isn't split ([`crate::gap_split`], M2.3c12, ADR-349).
//!
//! A flight either simulator does not fly is counted under its cause, and every cause names the
//! open issue that tracks it ([`ISSUES`]); a cause with none stops the run. `--check` writes
//! nothing and fails unless the committed report reproduces. CI, without `refs/`, holds the
//! committed report to itself ([`Report::check_consistent`]).

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use hpr_atmos::{Atmosphere, LayeredWind, SoundingProfile, Ussa76, Wind, WindInterpolation};
use hpr_core::earth::Earth;
use hpr_core::geodesy::Geodetic;
use hpr_io::era5::{Era5Profile, Era5Request, UtcTime, direction_from_rad};
use hpr_io::netcdf::NetCdf;
use hpr_io::ork;
use hpr_sim::{
    Environment, EventKind, FlightSettings, FlightStep, Observer, Rail, SimError, Simulation,
};
use hpr_validate::known_issues::{self, Warning};
use hpr_validate::real_flight::Barometer;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

pub const USAGE: &str =
    "  fixture-flights [conditions | --check | predict <plan.json> [--out <file>]]
                           Fly the private collection's tier-A .ork flights in their ERA5
                           weather, in hpr and OpenRocket, against their logged apogees;
                           needs refs/hpr-sim-fixtures and the manifest under corpus/.
                           `conditions` writes what the OpenRocket oracle flies; then
                           writes validation/reports/fixture-flights.{md,json}, aggregates
                           only; --check writes nothing and fails unless they reproduce.
                           `predict` writes a new flight's prediction from its plan alone
                           (no logged result) into the collection, or with --out to that
                           file, and prints its file's SHA-256 for
                           validation/reports/predictions.sha256 (M2.7b).";

/// The hand-read manifest of the flights, one entry each (private, gitignored).
pub(crate) const MANIFEST: &str = "corpus/hpr-sim-fixtures/manifest.json";

/// `fixture_era5.py`'s index of the converted ERA5 files.
const ERA5_INDEX: &str = "corpus-out/hpr-sim-fixtures/era5/index.json";

/// What the OpenRocket oracle flies: each flight's configuration and weather.
pub(crate) const CONDITIONS: &str = "corpus-out/hpr-sim-fixtures/conditions.json";

/// OpenRocket's flights, as `fixture_flights.py` writes them.
pub(crate) const RECORD: &str = "corpus-out/hpr-sim-fixtures/openrocket-flights.json";

/// The oracle, whose current text the record must have been written by.
const ORACLE: &str = "validation/oracles/openrocket/fixture_flights.py";

/// The committed report: aggregates only.
pub(crate) const REPORT_JSON: &str = "validation/reports/fixture-flights.json";

/// The committed report's page.
pub(crate) const REPORT_MD: &str = "validation/reports/fixture-flights.md";

/// The collection's catalog of flights, read for who flew each (issue #479): never written.
pub(crate) const SOURCES: &str = "refs/hpr-sim-fixtures/flights.csv";

/// The collection's tier-A flights, and those whose design is a `.ork` (its `flights.csv` at the
/// pinned commit, ADR-151): the manifest must hold exactly that many.
pub(crate) const TIER_A: usize = 89;
pub(crate) const TIER_A_ORK: usize = 83;

/// The rail both simulators fly where neither the flight nor its design's simulation states one:
/// 6 ft, m. Its length moves an apogee little; how many flights fly it is counted.
pub(crate) const DEFAULT_RAIL_M: f64 = 1.8288;

/// The spacing of the wind levels OpenRocket is given, from the pad up to [`WIND_TOP_M`], m:
/// close enough that how either code interpolates between them moves nothing measurable.
pub(crate) const WIND_STEP_M: f64 = 50.0;

/// The highest wind level OpenRocket is given, above the pad, m.
pub(crate) const WIND_TOP_M: f64 = 25_000.0;

/// The bounds of the error histogram's bins, per cent: below the first, between each pair, and
/// above the last.
pub(crate) const BINS_PERCENT: [f64; 13] = [
    -30.0, -25.0, -20.0, -15.0, -10.0, -5.0, 0.0, 5.0, 10.0, 15.0, 20.0, 25.0, 30.0,
];

/// The reasons a flight is left out of the errors, as the manifest classes them.
pub(crate) const EXCLUSION_CLASSES: [&str; 5] = [
    "a motor anomaly",
    "active control in the climb",
    "a log that lost its apogee",
    "a design that is not the flown rocket",
    "another reason",
];

/// The open issue that tracks each cause of a flight not flown, by who did not fly it and why.
pub(crate) const ISSUES: &[(&str, &str, u64)] = &[
    (HPR, REPEATED_POINT, 358),
    (HPR, NEGATIVE_SPAN, 359),
    (HPR, UNREAD_FINISH, 360),
    (HPR, OVERRIDE_FLAGS, 361),
    (HPR, OFF_AXIS_TUBE, 181),
    (HPR, NO_CURVE, 362),
    (OPENROCKET, OPENROCKET_NO_MOTOR, 362),
    (COLLECTION, NO_CONFIGURATION, 363),
    (COLLECTION, NO_ERA5, 364),
];

/// hpr's causes, each named from the words of the refusal it stands for ([`HPR_CAUSES`]).
pub(crate) const REPEATED_POINT: &str = "a freeform fin outline read as crossing itself";
pub(crate) const NEGATIVE_SPAN: &str = "a part of negative length (rail buttons spaced forward)";
pub(crate) const UNREAD_FINISH: &str = "an airframe not read as written: an unread surface finish";
pub(crate) const OVERRIDE_FLAGS: &str =
    "an airframe not read as written: mass and CG overrides that differ on the parts inside";
pub(crate) const OFF_AXIS_TUBE: &str =
    "an airframe not read as written: a part inside an off-axis inner tube";
/// Where the collection's flights come from, credited collectively (ADR-151 §2); every page that
/// publishes figures from them carries it.
pub(crate) const FLIGHT_DATA_CREDIT: &str = "Flight data published by university rocketry teams, \
     rocketry courses and hobbyists on GitHub, team websites and The Rocketry Forum.";

/// The Copernicus attribution and the ERA5 citations the collection's weather needs (ADR-151 §2).
pub(crate) const ERA5_CREDIT: &str = "Generated using Copernicus Climate Change Service \
     information 2026. Contains modified Copernicus Climate Change Service information 2026 (the \
     Earth Data Hub subsets). Neither the European Commission nor ECMWF is responsible for any use \
     that may be made of the Copernicus information or data it contains. ERA5: Hersbach, H. et al. \
     (2020), *The ERA5 global reanalysis*, Q. J. R. Meteorol. Soc. 146, 1999–2049, \
     <https://doi.org/10.1002/qj.3803>; ERA5 hourly data on single levels \
     (<https://doi.org/10.24381/cds.adbb2d47>) and on pressure levels \
     (<https://doi.org/10.24381/cds.bd0915c6>), Copernicus Climate Data Store.";

pub(crate) const NO_CURVE: &str = "a motor whose digest OpenRocket 24.12's database lacks";

/// OpenRocket's cause for a configuration it reads with no motor in it.
pub(crate) const OPENROCKET_NO_MOTOR: &str = "OpenRocket loads no motor into that configuration";

/// The words of an hpr refusal or failure, and the cause each names: the first that the detail
/// holds. A refusal none names is counted under its generic kind, which has no issue, so the run
/// stops until it is named and tracked. The first reason a refusal gives can hide a second.
pub(crate) const HPR_CAUSES: [(&str, &str); 6] = [
    ("the freeform fin outline crosses itself", REPEATED_POINT),
    ("attached part length is outside its domain", NEGATIVE_SPAN),
    (
        "is not a surface finish this reader has a roughness for",
        UNREAD_FINISH,
    ),
    (
        "the mass override covers the parts inside this one",
        OVERRIDE_FLAGS,
    ),
    ("off the body's axis", OFF_AXIS_TUBE),
    ("no thrust curve for", NO_CURVE),
];

/// The cause `detail` names, or `generic` when none does.
fn named_cause(detail: &str, generic: &str) -> String {
    HPR_CAUSES
        .iter()
        .find(|(words, _)| detail.contains(words))
        .map_or(generic, |(_, cause)| cause)
        .to_owned()
}

/// Who stopped a flight short: hpr, OpenRocket, or the collection's data before either.
const HPR: &str = "hpr";
const OPENROCKET: &str = "OpenRocket";
const COLLECTION: &str = "the collection";

/// The collection's causes: a design with no configuration holding the flown motor, and a flight
/// whose day has no ERA5 file in the collection.
pub(crate) const NO_CONFIGURATION: &str = "the design holds no configuration with the flown motor";
pub(crate) const NO_ERA5: &str = "the collection has no ERA5 file of the flight's day";
/// A manifest naming a configuration id its design lacks: the manifest's error, with no issue,
/// so it stops the run.
pub(crate) const NO_CONFIGURATION_ID: &str = "the manifest's configuration id is not in the design";

/// The cause for a flight hpr's simulation fails.
pub(crate) const FLIGHT_FAILED: &str = "hpr's flight of it failed";

/// What a logged apogee is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum LoggedKind {
    /// An altitude the altimeter computed from the pressure it measured.
    Barometric,
    /// A filtered estimate from a barometer and an accelerometer: read as barometric.
    Fused,
    /// A satellite height above the pad, taken as it is.
    Gps,
}

/// The tier the collection's catalog (`catalog/`, a second reading of each flight's sources,
/// written after M2.3c1) proposes for a flight: A when design, motor, log, day and site are each
/// tied to the flight; B with one of those inferred (most often the motor); C with the design not
/// shown to be the rocket flown. The manifest's flights are all tier A in `flights.csv`, the
/// collection's first grading; the catalog proposes 15 of them lower (ADR-238).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub(crate) enum CatalogTier {
    A,
    B,
    C,
}

/// The motor flown, by its designation (the manufacturer's name is read and ignored).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(crate) struct MotorName {
    pub designation: String,
}

/// What a flight was to fly, and where and when: everything a prediction may read, and no
/// logged result (M2.7b, ADR-332 §1). A manifest entry holds one, then the log's fields.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(crate) struct Plan {
    pub flight_id: String,
    pub design: String,
    pub configuration_id: Option<String>,
    pub motor: MotorName,
    pub launch_utc: String,
    pub launch_time_assumed: bool,
    pub latitude_deg: f64,
    pub longitude_deg: f64,
    pub elevation_m: f64,
    pub rail_length_m: Option<f64>,
    pub rail_from_vertical_deg: Option<f64>,
    pub rail_heading_deg: Option<f64>,
    pub era5: Option<String>,
}

/// One flight of the manifest: its plan, then what its log and the collection's catalog gave,
/// and whether it was added after M2.7a. The curation's own notes are read and ignored.
#[derive(Debug, Clone, Deserialize)]
pub(crate) struct Entry {
    #[serde(flatten)]
    pub plan: Plan,
    /// Whether the flight joined the manifest after M2.7a, so it is compared only once its
    /// prediction's hash reached main in an earlier pull request (M2.7b, ADR-332 §1).
    #[serde(default)]
    pub added_after_m2_7a: bool,
    pub logged_apogee_m: f64,
    pub logged_kind: LoggedKind,
    pub early_deployment: Option<bool>,
    pub excluded: Option<String>,
    pub excluded_class: Option<String>,
    pub catalog_tier: CatalogTier,
}

impl std::ops::Deref for Entry {
    type Target = Plan;

    fn deref(&self) -> &Plan {
        &self.plan
    }
}

/// What the command line asks for.
#[derive(Debug, PartialEq)]
enum Mode<'a> {
    /// `predict` and its own arguments, which must come first.
    Predict(&'a [String]),
    /// Fly, or with `conditions` write OpenRocket's conditions; `--check` writes nothing.
    Fly { check: bool, conditions_only: bool },
}

/// The command line read: `predict` first and alone, or the other arguments in any order.
fn mode(args: &[String]) -> Result<Mode<'_>, String> {
    if let [first, rest @ ..] = args
        && first == "predict"
    {
        return Ok(Mode::Predict(rest));
    }
    let mut check = false;
    let mut conditions_only = false;
    for arg in args {
        match arg.as_str() {
            "--check" => check = true,
            "conditions" => conditions_only = true,
            "predict" => return Err(format!("`predict` comes first, alone\n\n{USAGE}")),
            other => return Err(format!("unknown argument `{other}`\n\n{USAGE}")),
        }
    }
    Ok(Mode::Fly {
        check,
        conditions_only,
    })
}

/// Flies, or writes OpenRocket's conditions, or writes a new flight's prediction.
pub fn run(args: &[String]) -> Result<(), String> {
    let mode = mode(args)?;
    let root = crate::designs::root()?;
    let (check, conditions_only) = match mode {
        Mode::Predict(rest) => return crate::predict_first::run(&root, rest),
        Mode::Fly {
            check,
            conditions_only,
        } => (check, conditions_only),
    };
    let entries = manifest(&root)?;
    crate::predict_first::admit(&root, &entries)?;
    let index = era5_index(&root)?;
    let supply = crate::ork_supply::Supply::load(&root, true)?;
    if !supply.is_present() {
        return Err(format!(
            "{} is missing; run validation/oracles/openrocket/motor_database.py",
            crate::ork_supply::RECORD
        ));
    }
    if conditions_only {
        return write_conditions(&root, &entries, &index, &supply);
    }
    let (report, forward) = fly_all(&root, &entries, &index, &supply)?;
    let markdown = report.to_markdown();
    report.check_consistent(&markdown)?;
    crate::collection_boost::run(
        &root,
        &entries,
        &burns(&root, &entries, &supply)?,
        &forward,
        check,
    )?;
    if check {
        let text = fs::read_to_string(root.join(REPORT_JSON))
            .map_err(|error| format!("reading {REPORT_JSON}: {error}"))?;
        let committed: Report = serde_json::from_str(&text)
            .map_err(|error| format!("reading {REPORT_JSON}: {error}"))?;
        if committed != report {
            return Err(format!(
                "{REPORT_JSON} does not reproduce; run `cargo xtask fixture-flights`"
            ));
        }
        let page = fs::read_to_string(root.join(REPORT_MD))
            .map_err(|error| format!("reading {REPORT_MD}: {error}"))?;
        committed.check_consistent(&page)?;
        println!("fixture-flights: the committed report reproduces");
        // Every design in the collection, not only the flights' this report flies.
        let designs = crate::damaged::designs_under(&root.join("refs/hpr-sim-fixtures"))?;
        crate::damaged::tally_cuts(&designs, |path, tally| {
            let name = path.display().to_string();
            tally.load(&name, path, |tally, bytes| {
                crate::damaged::cuts_of_design(tally, &name, bytes);
            });
        })
        .check("design and its XML")?;
        return Ok(());
    }
    let json = serde_json::to_string_pretty(&report).map_err(|error| error.to_string())? + "\n";
    for (path, text) in [(REPORT_JSON, json), (REPORT_MD, markdown)] {
        fs::write(root.join(path), text).map_err(|error| format!("writing {path}: {error}"))?;
    }
    println!("fixture-flights: wrote {REPORT_JSON} and {REPORT_MD}");
    Ok(())
}

/// The manifest's flights, and each flight this report compares with its log as it flies it by
/// default, by id: what the report of the apogee ranges (`cargo xtask apogee-ranges`, M2.8a)
/// starts from. It writes nothing.
///
/// The flights are [`fly_all`]'s compared ones, chosen by the same rules: the collection gives a
/// configuration, hpr flies it three ways, OpenRocket's record holds an apogee for it and the
/// manifest doesn't leave it out. OpenRocket's record is read for which flights it flew alone,
/// so it isn't held to the conditions' bytes, which move in their last digits on another build
/// profile: `cargo xtask fixture-flights --check` holds it to them. The caller holds the
/// flights' errors to this report's committed ones (`apogee_ranges`).
pub(crate) fn compared(
    root: &Path,
) -> Result<(Vec<Entry>, BTreeMap<String, ForwardFlight>), String> {
    let entries = manifest(root)?;
    crate::predict_first::admit(root, &entries)?;
    let index = era5_index(root)?;
    let supply = crate::ork_supply::Supply::load(root, true)?;
    if !supply.is_present() {
        return Err(format!(
            "{} is missing; run validation/oracles/openrocket/motor_database.py",
            crate::ork_supply::RECORD
        ));
    }
    let record = openrocket_record(root, None)?;
    let mut kept = BTreeMap::new();
    for entry in &entries {
        let at = &entry.flight_id;
        let design = design(root, entry, &supply)?;
        let Ok(chosen) = collection_cause(&design, entry) else {
            continue;
        };
        if chosen.left_out.is_some() || entry.excluded_class.is_some() {
            continue;
        }
        if openrocket_apogee(&record, at)?.is_err() {
            continue;
        }
        let weather = weather(root, entry, &index)?;
        let (earth, day) = day(entry, &weather)?;
        let rail = rail(entry);
        let standard = openrocket_air(entry, &weather, earth)?;
        let Ok((hpr_m, _, _)) = hpr_apogees(&design, chosen, &day, standard, rail) else {
            continue;
        };
        let logged_m = logged_height_m(entry, &weather)?;
        kept.insert(
            at.clone(),
            ForwardFlight {
                design: design.clone(),
                configuration: chosen.clone(),
                day,
                rail,
                hpr_m,
                logged_m,
                early: entry.early_deployment == Some(true),
            },
        );
    }
    Ok((entries, kept))
}

/// OpenRocket's air for a flight: the standard atmosphere through the pad's temperature and
/// pressure, in the day's wind.
fn openrocket_air(entry: &Plan, weather: &Weather, earth: Earth) -> Result<Environment, String> {
    let at = &entry.flight_id;
    let pad = weather
        .sounding
        .air(entry.elevation_m)
        .map_err(|error| format!("{at}: {error}"))?
        .air;
    let anchored = Ussa76::anchored(entry.elevation_m, pad.temperature_k, pad.pressure_pa)
        .map_err(|error| format!("{at}: {error}"))?;
    Ok(Environment::new(earth, anchored, weather.wind.clone()))
}

/// hpr's three apogees of a flight, m: as it flies by default in the day's air, then held
/// straight on the rail in the day's air and in OpenRocket's (`standard`).
fn hpr_apogees(
    design: &ork::Design,
    configuration: &ork::MotorConfiguration,
    day: &Environment,
    standard: Environment,
    rail: Rail,
) -> Result<(f64, f64, f64), String> {
    let guided =
        |environment: Environment| climbed_m(&guided_of(design, configuration, environment, rail)?);
    let hpr_m = hpr_apogee(design, configuration, day.clone(), rail)?;
    Ok((hpr_m, guided(day.clone())?, guided(standard)?))
}

/// OpenRocket's apogee of flight `at` in its record, m, or why it refused the flight.
fn openrocket_apogee(
    record: &BTreeMap<String, Value>,
    at: &str,
) -> Result<Result<f64, String>, String> {
    let openrocket = record
        .get(at)
        .ok_or_else(|| format!("{RECORD} has no flight {at}; run {ORACLE} again"))?;
    match (
        openrocket["refused"].as_str(),
        openrocket["apogee_m"].as_f64(),
    ) {
        (Some(why), _) => Ok(Err(why.to_owned())),
        (None, Some(apogee)) if apogee.is_finite() => Ok(Ok(apogee)),
        _ => Err(format!(
            "{RECORD}: {at} has neither an apogee nor a refusal"
        )),
    }
}

/// A flight's logged apogee as a height climbed in the day's air, m: a satellite height as it
/// is, a barometric or fused reading as the height above the pad that reads it.
fn logged_height_m(entry: &Entry, weather: &Weather) -> Result<f64, String> {
    let at = &entry.flight_id;
    match entry.logged_kind {
        LoggedKind::Gps => Ok(entry.logged_apogee_m),
        LoggedKind::Barometric | LoggedKind::Fused => {
            Barometer::on_pad(&weather.sounding, entry.elevation_m, 0.0)
                .map_err(|error| format!("{at}: {error}"))?
                .height_m(entry.logged_apogee_m)
                .map_err(|error| format!("{at}: {error}"))
        }
    }
}

/// Each flight's motor's burn, s: the end of its thrust curve in the configuration flown. A flight
/// whose design holds no such configuration, no curve, more than one motor or a staging event has
/// none: a later stage's or delayed motor's burn could end after any one curve's.
fn burns(
    root: &Path,
    entries: &[Entry],
    supply: &crate::ork_supply::Supply,
) -> Result<BTreeMap<String, f64>, String> {
    let mut burns = BTreeMap::new();
    for entry in entries {
        let design = design(root, entry, supply)?;
        // The motor's configuration, whatever the weather: a flight without an ERA5 file still
        // has a burn.
        let Ok(chosen) = configuration(&design, entry) else {
            continue;
        };
        let [motor] = chosen.motors.as_slice() else {
            continue;
        };
        if chosen.stagings().next().is_some() {
            continue;
        }
        let burn_s = motor
            .curve
            .motor()
            .map_or(f64::NAN, hpr_motor::SolidMotor::burnout_time_s);
        if burn_s.is_finite() {
            burns.insert(entry.flight_id.clone(), burn_s);
        }
    }
    Ok(burns)
}

/// Reads the manifest and checks it holds each tier-A `.ork` flight once, with numbers that can
/// be flown and an exclusion class from the list, and that its flights from before M2.7b are
/// M2.7a's ([`crate::predict_first::check_before`]).
fn manifest(root: &Path) -> Result<Vec<Entry>, String> {
    let text = fs::read_to_string(root.join(MANIFEST))
        .map_err(|error| format!("reading {MANIFEST}: {error}"))?;
    let entries: Vec<Entry> =
        serde_json::from_str(&text).map_err(|error| format!("reading {MANIFEST}: {error}"))?;
    crate::predict_first::check_before(root, &entries)?;
    let mut seen = std::collections::BTreeSet::new();
    for entry in &entries {
        let at = &entry.flight_id;
        if !seen.insert(at.clone()) {
            return Err(format!("{MANIFEST}: {at} is listed twice"));
        }
        let finite = [
            entry.latitude_deg,
            entry.longitude_deg,
            entry.elevation_m,
            entry.logged_apogee_m,
        ];
        if finite.iter().any(|value| !value.is_finite()) || entry.logged_apogee_m <= 0.0 {
            return Err(format!("{MANIFEST}: {at} has a number that is not one"));
        }
        if entry.excluded.is_some() != entry.excluded_class.is_some()
            || entry
                .excluded_class
                .as_deref()
                .is_some_and(|class| !EXCLUSION_CLASSES.contains(&class))
        {
            return Err(format!(
                "{MANIFEST}: {at} needs an exclusion class from the list with its reason"
            ));
        }
        if !entry.design.to_ascii_lowercase().ends_with(".ork") {
            return Err(format!("{MANIFEST}: {at}'s design is not a .ork"));
        }
        // The id must be one of the collection's flights, and the design that flight's.
        let folder = format!("refs/hpr-sim-fixtures/flights/{at}/");
        if !root.join(&folder).is_dir() || !entry.design.starts_with(&folder) {
            return Err(format!(
                "{MANIFEST}: {at} is not a flight of the collection, or its design is another's"
            ));
        }
    }
    Ok(entries)
}

/// `fixture_era5.py`'s converted file for each source file.
fn era5_index(root: &Path) -> Result<BTreeMap<String, String>, String> {
    let index = crate::ork_flights::read_json(&root.join(ERA5_INDEX))
        .map_err(|error| format!("{error}; run validation/oracles/netcdf/fixture_era5.py"))?;
    index["files"]
        .as_array()
        .ok_or_else(|| format!("{ERA5_INDEX} has no files"))?
        .iter()
        .map(
            |file| match (file["source"].as_str(), file["converted"].as_str()) {
                (Some(source), Some(converted)) => Ok((source.to_owned(), converted.to_owned())),
                _ => Err(format!("{ERA5_INDEX} has a file without its paths")),
            },
        )
        .collect()
}

/// A flight's weather: the ERA5 profile over its site at its hour, and its wind.
struct Weather {
    sounding: SoundingProfile,
    wind: LayeredWind,
}

fn weather(root: &Path, entry: &Plan, index: &BTreeMap<String, String>) -> Result<Weather, String> {
    let at = &entry.flight_id;
    let era5 = entry
        .era5
        .as_deref()
        .ok_or_else(|| format!("{at}: {NO_ERA5}"))?;
    let converted = index
        .get(era5)
        .ok_or_else(|| format!("{at}: {era5} was not converted"))?;
    let bytes = fs::read(root.join(converted)).map_err(|error| format!("{converted}: {error}"))?;
    let file = NetCdf::parse(&bytes).map_err(|error| format!("{converted}: {error}"))?;
    let profile = Era5Profile::read(
        &file,
        Era5Request {
            latitude_deg: entry.latitude_deg,
            longitude_deg: entry.longitude_deg,
            time: launch_time(entry)?,
        },
    )
    .map_err(|error| format!("{at}: {error}"))?;
    let sounding = profile
        .sounding(WindInterpolation::Components)
        .map_err(|error| format!("{at}: {error}"))?;
    let wind = sounding
        .wind()
        .ok_or_else(|| format!("{at}: the ERA5 profile gives no wind"))?
        .clone();
    Ok(Weather { sounding, wind })
}

/// The launch time, from the manifest's `YYYY-MM-DDTHH:MM:00Z`.
fn launch_time(entry: &Plan) -> Result<UtcTime, String> {
    let text = &entry.launch_utc;
    let bad = || {
        format!(
            "{}: launch time `{text}` is not YYYY-MM-DDTHH:MM:00Z",
            entry.flight_id
        )
    };
    let part = |range: std::ops::Range<usize>| -> Result<u32, String> {
        text.get(range).and_then(|s| s.parse().ok()).ok_or_else(bad)
    };
    if text.len() != 20 || !text.ends_with(":00Z") || text.as_bytes()[10] != b'T' {
        return Err(bad());
    }
    let year = i32::try_from(part(0..4)?).map_err(|_| bad())?;
    UtcTime::from_civil(
        year,
        part(5..7)?,
        part(8..10)?,
        part(11..13)?,
        part(14..16)?,
        0.0,
    )
    .map_err(|error| format!("{}: {error}", entry.flight_id))
}

/// The rail as the manifest gives it, or [`DEFAULT_RAIL_M`] long and upright.
fn rail(entry: &Plan) -> Rail {
    let from_vertical_deg = entry.rail_from_vertical_deg.unwrap_or(0.0);
    Rail {
        length_m: entry.rail_length_m.unwrap_or(DEFAULT_RAIL_M),
        azimuth_rad: entry.rail_heading_deg.unwrap_or(0.0).to_radians(),
        elevation_rad: (90.0 - from_vertical_deg).to_radians(),
        roll_rad: 0.0,
        friction_coefficient: 0.0,
    }
}

/// The design as hpr reads it, with OpenRocket's curves for the digests it records.
fn design(
    root: &Path,
    entry: &Plan,
    supply: &crate::ork_supply::Supply,
) -> Result<ork::Design, String> {
    let bytes = fs::read(root.join(&entry.design))
        .map_err(|error| format!("{}: {error}", entry.flight_id))?;
    let read = ork::read(&bytes).map_err(|error| format!("{}: {error}", entry.flight_id))?;
    Ok(ork::design_with(&read.value, supply.curves()).value)
}

/// A designation reduced to what names a motor: lower case, without the manufacturer, a note
/// in brackets, the total impulse before the class letter, a delay, spaces or dashes, so
/// `Maker 1000K1000-Xtra-14A (a note)` and `K1000XTRA` match.
fn designation_key(designation: &str) -> String {
    let lower = designation.to_ascii_lowercase();
    // The first word shaped like a motor (digits, one class letter, digits), outside brackets
    // first; a note's words, or the manufacturer's, are not the motor's name.
    let outside = lower.split('(').next().unwrap_or("");
    let motor_like = |word: &&str| {
        let name = word.trim_start_matches(|c: char| c.is_ascii_digit());
        let mut chars = name.chars();
        chars.next().is_some_and(|c| ('a'..='o').contains(&c))
            && chars.next().is_some_and(|c| c.is_ascii_digit())
    };
    let word = outside
        .split_whitespace()
        .find(motor_like)
        .or_else(|| {
            lower
                .split(|c: char| c.is_whitespace() || "()\"'".contains(c))
                .find(motor_like)
        })
        .unwrap_or(outside)
        .trim_start_matches(|c: char| c.is_ascii_digit());
    // A delay after the designation, `-14A`, `-P` or `-M`, is not the motor's name.
    let mut parts: Vec<&str> = word.split('-').collect();
    while parts.len() > 1
        && parts.last().is_some_and(|part| {
            part.starts_with(|c: char| c.is_ascii_digit()) || ["s", "m", "l", "p"].contains(part)
        })
    {
        parts.pop();
    }
    parts
        .concat()
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .collect()
}

/// The configuration the flight flew: the manifest's, by id, or else the only one holding a
/// motor of the flown designation (the first, if several do).
fn configuration<'a>(
    design: &'a ork::Design,
    entry: &Plan,
) -> Result<&'a ork::MotorConfiguration, &'static str> {
    let configurations = &design.motors.configurations;
    if let Some(id) = &entry.configuration_id {
        return configurations
            .iter()
            .find(|c| c.id.eq_ignore_ascii_case(id))
            .ok_or(NO_CONFIGURATION_ID);
    }
    let flown = designation_key(&entry.motor.designation);
    configurations
        .iter()
        .find(|c| {
            c.motors
                .iter()
                .any(|motor| designation_key(&motor.designation) == flown)
        })
        .ok_or(NO_CONFIGURATION)
}

/// The configuration a flight flies, or the collection's cause for flying it in neither code.
fn collection_cause<'a>(
    design: &'a ork::Design,
    entry: &Plan,
) -> Result<&'a ork::MotorConfiguration, &'static str> {
    if entry.era5.is_none() {
        return Err(NO_ERA5);
    }
    configuration(design, entry)
}

/// The weather OpenRocket is given: the pad's temperature and pressure, and the wind every
/// [`WIND_STEP_M`] above the pad, blowing from a direction clockwise from north.
fn openrocket_weather(entry: &Entry, weather: &Weather) -> Result<Value, String> {
    openrocket_day(
        &entry.flight_id,
        entry.elevation_m,
        &weather.sounding,
        &weather.wind,
    )
}

/// [`openrocket_weather`] for the flight `at`, from a pad `elevation_m` above sea level in the air
/// `sounding` and the wind `wind`: the open benchmark's cases are given theirs by it too.
pub(crate) fn openrocket_day(
    at: &str,
    elevation_m: f64,
    sounding: &SoundingProfile,
    wind: &LayeredWind,
) -> Result<Value, String> {
    let pad = sounding
        .air(elevation_m)
        .map_err(|error| format!("{at}: {error}"))?
        .air;
    let mut levels = Vec::new();
    let mut height_m = 0.0;
    while height_m <= WIND_TOP_M {
        let velocity = wind
            .wind(elevation_m + height_m)
            .map_err(|error| format!("{at}: {error}"))?
            .velocity_enu_m_s;
        let speed = velocity.x.hypot(velocity.y);
        levels.push(json!([
            height_m,
            speed,
            direction_from_rad(velocity.x, velocity.y)
        ]));
        height_m += WIND_STEP_M;
    }
    Ok(json!({
        "pad_temperature_k": pad.temperature_k,
        "pad_pressure_pa": pad.pressure_pa,
        "wind_agl_m_speed_m_s_from_rad": levels,
    }))
}

/// The text of [`CONDITIONS`], built from the manifest and the ERA5 files as they are now.
fn conditions(
    root: &Path,
    entries: &[Entry],
    index: &BTreeMap<String, String>,
    supply: &crate::ork_supply::Supply,
) -> Result<String, String> {
    let mut flights = Vec::new();
    for entry in entries {
        let design = design(root, entry, supply)?;
        let chosen = match collection_cause(&design, entry) {
            Ok(chosen) => chosen,
            Err(NO_CONFIGURATION_ID) => {
                return Err(format!("{}: {NO_CONFIGURATION_ID}", entry.flight_id));
            }
            Err(_) => continue,
        };
        let weather = weather(root, entry, index)?;
        let rail = rail(entry);
        flights.push(json!({
            "flight_id": entry.flight_id,
            "design": entry.design,
            "configuration": chosen.id,
            "designation": entry.motor.designation,
            "launch_altitude_m": entry.elevation_m,
            "launch_latitude_deg": entry.latitude_deg,
            "launch_longitude_deg": entry.longitude_deg,
            "rod_length_m": rail.length_m,
            "rod_angle_rad": entry.rail_from_vertical_deg.unwrap_or(0.0).to_radians(),
            "rod_direction_rad": rail.azimuth_rad,
            "weather": openrocket_weather(entry, &weather)?,
        }));
    }
    let text = serde_json::to_string_pretty(&json!({ "flights": flights }))
        .map_err(|error| error.to_string())?;
    Ok(text + "\n")
}

/// Writes [`CONDITIONS`].
fn write_conditions(
    root: &Path,
    entries: &[Entry],
    index: &BTreeMap<String, String>,
    supply: &crate::ork_supply::Supply,
) -> Result<(), String> {
    let text = conditions(root, entries, index, supply)?;
    let path = root.join(CONDITIONS);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| format!("{CONDITIONS}: {error}"))?;
    }
    fs::write(&path, text).map_err(|error| format!("writing {CONDITIONS}: {error}"))?;
    println!("fixture-flights: wrote {CONDITIONS}");
    Ok(())
}

/// The highest point of the center of mass above where it started.
#[derive(Default)]
struct Climb {
    start_m: Option<f64>,
}

impl Observer for Climb {
    fn step(&mut self, step: &dyn FlightStep) -> Result<(), SimError> {
        if self.start_m.is_none() {
            self.start_m = Some(step.sample(step.start_s())?.height_above_ground_m);
        }
        Ok(())
    }
}

/// The flight's site on the WGS-84 earth, and its day: the ERA5 profile and wind over it.
fn day(plan: &Plan, weather: &Weather) -> Result<(Earth, Environment), String> {
    let at = &plan.flight_id;
    let site = Geodetic::from_degrees(plan.latitude_deg, plan.longitude_deg, plan.elevation_m)
        .map_err(|error| format!("{at}: {error}"))?;
    let earth = Earth::wgs84(site).map_err(|error| format!("{at}: {error}"))?;
    let day = Environment::new(earth, weather.sounding.clone(), weather.wind.clone());
    Ok((earth, day))
}

/// hpr's apogee of a flight from its plan alone, as [`fly_all`] flies it in the day's ERA5 air
/// with nothing deployed: the prediction M2.7b writes before the flight's log is compared
/// (ADR-332 §1). It reads the design, the motor's curve, the day's weather and the site; no log.
pub(crate) fn predicted_apogee(root: &Path, plan: &Plan) -> Result<f64, String> {
    let at = &plan.flight_id;
    let supply = crate::ork_supply::Supply::load(root, true)?;
    if !supply.is_present() {
        return Err(format!(
            "{} is missing; run validation/oracles/openrocket/motor_database.py",
            crate::ork_supply::RECORD
        ));
    }
    let index = era5_index(root)?;
    let design = design(root, plan, &supply)?;
    let chosen = collection_cause(&design, plan).map_err(|cause| format!("{at}: {cause}"))?;
    if let Some(out) = &chosen.left_out {
        return Err(format!("{at}: hpr doesn't fly it: {}", out.message));
    }
    let weather = weather(root, plan, &index)?;
    let (_, day) = day(plan, &weather)?;
    hpr_apogee(&design, chosen, day, rail(plan)).map_err(|error| format!("{at}: {error}"))
}

/// hpr's apogee of `entry` in `environment`, nothing deployed: the center of mass's height at
/// apogee above where it started, as OpenRocket's altitude is 0 at launch.
fn hpr_apogee(
    design: &ork::Design,
    configuration: &ork::MotorConfiguration,
    environment: Environment,
    rail: Rail,
) -> Result<f64, String> {
    climbed_m(&simulation_of(design, configuration, environment, rail)?)
}

/// The flight of `configuration` in `environment` as the comparison flies it: whatever HPR Sim's
/// checks find in the design, as OpenRocket flies it, with the separations the climb flies and
/// nothing deployed. A design with two rail guides leaves the rail by the tip-off phase, HPR
/// Sim's default (M1.14b15): this is the flight held to the log.
fn simulation_of(
    design: &ork::Design,
    configuration: &ork::MotorConfiguration,
    environment: Environment,
    rail: Rail,
) -> Result<Simulation, String> {
    flown_of(&design.rocket, configuration, environment, rail, None)
}

/// [`simulation_of`] for `rocket` in place of the design's, its zero-lift drag coefficient
/// times `drag_scale` if one is given (`Simulation::with_drag_scale`), set before the
/// separations so that a stage lit after one keeps it: the runs of what the bias is sensitive
/// to (issue #479, [`crate::bias_sensitivity`]). With the design's rocket and no scale it is
/// the report's own flight.
fn flown_of(
    rocket: &hpr_design::Rocket,
    configuration: &ork::MotorConfiguration,
    environment: Environment,
    rail: Rail,
    drag_scale: Option<f64>,
) -> Result<Simulation, String> {
    let settings = FlightSettings {
        accept_design_errors: true,
        ..FlightSettings::default()
    };
    let simulation = Simulation::new(rocket, &configuration.id, environment, rail, settings)
        .map_err(|error| error.to_string())?;
    let simulation = match drag_scale {
        Some(scale) => simulation
            .with_drag_scale(scale)
            .map_err(|error| error.to_string())?,
        None => simulation,
    };
    as_flown(simulation, configuration)
}

/// The apogees of `design`'s flight with one input moved at a time, as
/// [`crate::bias_sensitivity`] asks: every stage's mass without its motors, the zero-lift drag
/// coefficient, and every motor's total impulse, each by its scale there, in meters climbed.
/// The mass and the impulse are moved as the validation uncertainty's input part moves them
/// ([`hpr_validate::input_uncertainty::InputDraw::rocket`]).
fn moved_apogees(
    design: &ork::Design,
    configuration: &ork::MotorConfiguration,
    day: &Environment,
    rail: Rail,
) -> Result<[f64; 3], String> {
    use crate::bias_sensitivity::{DRAG_SCALE, DRY_MASS_SCALE, IMPULSE_SCALE};
    use hpr_validate::input_uncertainty::InputDraw;
    let drawn = |draw: InputDraw| -> Result<f64, String> {
        let rocket = draw
            .rocket(&design.rocket)
            .map_err(|error| error.to_string())?
            .ok_or("the moved input left the rocket as it was")?;
        climbed_m(&flown_of(&rocket, configuration, day.clone(), rail, None)?)
    };
    Ok([
        drawn(InputDraw {
            dry_mass_scale: DRY_MASS_SCALE,
            ..InputDraw::NONE
        })?,
        climbed_m(&flown_of(
            &design.rocket,
            configuration,
            day.clone(),
            rail,
            Some(DRAG_SCALE),
        )?)?,
        drawn(InputDraw {
            impulse_scale: IMPULSE_SCALE,
            ..InputDraw::NONE
        })?,
    ])
}

/// The apogees of `design`'s flight with every part's finish set to each of
/// [`crate::bias_sensitivity::FINISHES`] in turn, the rest as the report flies it, in meters
/// climbed (issue #585). A finish moves the skin friction alone; parts inside the body ignore it.
fn smoother_apogees(
    design: &ork::Design,
    configuration: &ork::MotorConfiguration,
    day: &Environment,
    rail: Rail,
) -> Result<[f64; crate::bias_sensitivity::FINISHES.len()], String> {
    let mut apogees = [0.0; crate::bias_sensitivity::FINISHES.len()];
    for (apogee, (_, finish)) in apogees
        .iter_mut()
        .zip(crate::bias_sensitivity::FINISHES.iter())
    {
        let rocket = with_finish(&design.rocket, *finish);
        *apogee = climbed_m(&flown_of(&rocket, configuration, day.clone(), rail, None)?)?;
    }
    Ok(apogees)
}

/// `rocket` with every component's finish set to `finish`, its children's too.
fn with_finish(rocket: &hpr_design::Rocket, finish: hpr_design::Finish) -> hpr_design::Rocket {
    fn set(components: &mut [hpr_design::Component], finish: hpr_design::Finish) {
        for component in components {
            component.finish = Some(finish);
            set(&mut component.children, finish);
        }
    }
    let mut rocket = rocket.clone();
    for stage in &mut rocket.stages {
        set(&mut stage.components, finish);
    }
    rocket
}

/// Who flew each of the collection's flights, by its id: the team or flier its catalog's
/// `flights.csv` names. Read only to pool the sources' flights (issue #479); never written.
fn sources(root: &Path) -> Result<BTreeMap<String, String>, String> {
    let text = fs::read_to_string(root.join(SOURCES))
        .map_err(|error| format!("reading {SOURCES}: {error}"))?;
    let records = crate::logs::csv_records(&text);
    let header = records
        .first()
        .ok_or_else(|| format!("{SOURCES} is empty"))?;
    let column = |name: &str| {
        header
            .iter()
            .position(|field| field == name)
            .ok_or_else(|| format!("{SOURCES} has no column {name}"))
    };
    let (id, source) = (column("flight_id")?, column("flier_or_team")?);
    let mut sources = BTreeMap::new();
    for (line, record) in records.iter().enumerate().skip(1) {
        let (Some(flight), Some(who)) = (record.get(id), record.get(source)) else {
            return Err(format!("{SOURCES}: record {line} is short"));
        };
        if who.trim().is_empty() {
            return Err(format!("{SOURCES}: {flight} names no team or flier"));
        }
        if sources
            .insert(flight.clone(), who.trim().to_owned())
            .is_some()
        {
            return Err(format!("{SOURCES}: {flight} is listed twice"));
        }
    }
    Ok(sources)
}

/// [`simulation_of`] with the tip-off phase off: the flight held to OpenRocket, which has no
/// such phase (M1.14b15, ADR-363).
fn guided_of(
    design: &ork::Design,
    configuration: &ork::MotorConfiguration,
    environment: Environment,
    rail: Rail,
) -> Result<Simulation, String> {
    Ok(simulation_of(design, configuration, environment, rail)?.without_tip_off())
}

/// Flies `simulation` and gives the height its center of mass climbed: its height at apogee
/// above where it started, as OpenRocket's altitude is 0 at launch.
pub(crate) fn climbed_m(simulation: &Simulation) -> Result<f64, String> {
    let mut climb = Climb::default();
    let result = simulation
        .run(&mut climb)
        .map_err(|error| error.to_string())?;
    let apogee = result
        .event(EventKind::Apogee)
        .ok_or("hpr's flight has no apogee")?;
    let start = climb.start_m.ok_or("hpr's flight has no steps")?;
    Ok(apogee.sample.height_above_ground_m - start)
}

/// `simulation` with the separations of `configuration`'s stagings that the climb flies.
pub(crate) fn as_flown(
    simulation: Simulation,
    configuration: &ork::MotorConfiguration,
) -> Result<Simulation, String> {
    let stagings: Vec<ork::Staging> = configuration.stagings().cloned().collect();
    let stagings = crate::ork_flights::climbing(&stagings, simulation.assembly())
        .map_err(|error| error.to_string())?;
    if stagings.is_empty() {
        Ok(simulation)
    } else {
        crate::ork_flights::staged(simulation, stagings).map_err(|error| error.to_string())
    }
}

/// One compared flight as hpr flew it, kept on this machine for the predictions from the boost
/// (M7.3d6): what it flew and in what air, its apogee, and the logged one as a height climbed.
pub(crate) struct ForwardFlight {
    /// The design as hpr reads it.
    pub design: ork::Design,
    /// The configuration flown.
    pub configuration: ork::MotorConfiguration,
    /// The day's ERA5 air and wind.
    pub day: Environment,
    /// The rail.
    pub rail: Rail,
    /// hpr's apogee in the day's air: the center of mass's height above where it started, m.
    pub hpr_m: f64,
    /// The logged apogee as a height climbed in the day's air, m.
    pub logged_m: f64,
    /// Whether the manifest says a deployment came before apogee.
    pub early: bool,
}

/// The record's flights by id, after checking it was written by OpenRocket 24.12, by the
/// current oracle and the scripts it imports, from `conditions`: the conditions as the manifest
/// and the ERA5 files give them now, not as [`CONDITIONS`] last wrote them. With no conditions
/// that last check is left to a caller that has them ([`compared`]).
fn openrocket_record(
    root: &Path,
    conditions: Option<&str>,
) -> Result<BTreeMap<String, Value>, String> {
    let record = crate::ork_flights::read_json(&root.join(RECORD))
        .map_err(|error| format!("{error}; run {ORACLE}"))?;
    let stale = |what: &str| {
        format!(
            "{RECORD} was written from other {what}; run `cargo xtask fixture-flights conditions` \
             and {ORACLE} again"
        )
    };
    let inputs = record["inputs_sha256"]
        .as_object()
        .filter(|inputs| inputs.contains_key(ORACLE))
        .ok_or_else(|| format!("{RECORD} has no inputs_sha256 for {ORACLE}"))?;
    for (path, recorded) in inputs {
        let bytes = fs::read(root.join(path)).map_err(|error| format!("{path}: {error}"))?;
        if recorded.as_str() != Some(crate::ork_supply::sha256(&bytes).as_str()) {
            return Err(stale(&format!("scripts ({path} differs)")));
        }
    }
    if let Some(conditions) = conditions
        && record["conditions_sha256"].as_str()
            != Some(crate::ork_supply::sha256(conditions.as_bytes()).as_str())
    {
        return Err(stale("conditions"));
    }
    if !record["openrocket"]
        .as_str()
        .is_some_and(|v| v.starts_with("24.12"))
    {
        return Err(format!("{RECORD} is not OpenRocket 24.12's"));
    }
    Ok(record["flights"]
        .as_array()
        .ok_or_else(|| format!("{RECORD} has no flights"))?
        .iter()
        .filter_map(|flight| Some((flight["flight_id"].as_str()?.to_owned(), flight.clone())))
        .collect())
}

/// One flight's numbers, kept on this machine.
struct Compared {
    /// Its manifest id, which only the guard on the calibration half reads.
    flight_id: String,
    hpr_percent: f64,
    hpr_guided_percent: f64,
    openrocket_percent: f64,
    hpr_in_openrocket_air_percent: f64,
    hpr_over_openrocket_percent: f64,
    early: bool,
    below_tier_a: bool,
    /// In M2.7's held-out half, by its id (ADR-322 §2).
    held_out: bool,
}

pub(crate) fn percent(simulated: f64, reference: f64) -> f64 {
    100.0 * (simulated - reference) / reference
}

/// One flight's apogees, m: hpr's in the day's air as it flies by default; hpr's held straight
/// on the rail (the tip-off phase off, as OpenRocket flies) in the day's air and in OpenRocket's;
/// OpenRocket's; and the logged one as the height climbed.
struct Apogees {
    hpr_m: f64,
    hpr_guided_m: f64,
    openrocket_m: f64,
    hpr_standard_m: f64,
    logged_m: f64,
}

impl Compared {
    /// One flight's row: each simulator's apogee less the logged one, over the logged one, so a
    /// simulated apogee below the logged one is a negative miss.
    fn of(flight_id: &str, apogees: Apogees, early: bool, below_tier_a: bool) -> Self {
        let Apogees {
            hpr_m,
            hpr_guided_m,
            openrocket_m,
            hpr_standard_m,
            logged_m,
        } = apogees;
        Self {
            flight_id: flight_id.to_owned(),
            held_out: crate::collection_boost::held_out(flight_id),
            hpr_percent: percent(hpr_m, logged_m),
            hpr_guided_percent: percent(hpr_guided_m, logged_m),
            openrocket_percent: percent(openrocket_m, logged_m),
            hpr_in_openrocket_air_percent: percent(hpr_standard_m, logged_m),
            hpr_over_openrocket_percent: percent(hpr_guided_m, openrocket_m),
            early,
            below_tier_a,
        }
    }
}

/// Why a flight has no [`ForwardFlight`]: hpr doesn't fly it.
pub(crate) const HPR_UNFLOWN: &str = "hpr's forward simulation doesn't fly it";
/// Why a flight has no [`ForwardFlight`]: OpenRocket doesn't, so the report doesn't compare it.
pub(crate) const OPENROCKET_UNFLOWN: &str =
    "OpenRocket doesn't fly it, so the forward report doesn't compare it";
/// Why a flight has no [`ForwardFlight`]: the manifest leaves it out of the errors.
pub(crate) const LEFT_OUT: &str = "the manifest leaves it out of the errors";

/// Why a flight has no [`ForwardFlight`]: the collection's own cause where there is one (no
/// ERA5 file of its day, no configuration of its motor), then hpr's refusal, then OpenRocket's.
pub(crate) fn no_forward_reason(collection: Option<&'static str>, hpr_flew: bool) -> &'static str {
    match (collection, hpr_flew) {
        (Some(cause), _) => cause,
        (None, false) => HPR_UNFLOWN,
        (None, true) => OPENROCKET_UNFLOWN,
    }
}

/// Flies every flight and builds the report, keeping each compared flight's forward flight by
/// id, or why it has none.
#[expect(
    clippy::type_complexity,
    reason = "the report, and each flight's forward flight or why there's none"
)]
fn fly_all(
    root: &Path,
    entries: &[Entry],
    index: &BTreeMap<String, String>,
    supply: &crate::ork_supply::Supply,
) -> Result<
    (
        Report,
        BTreeMap<String, Result<ForwardFlight, &'static str>>,
    ),
    String,
> {
    let written = conditions(root, entries, index, supply)?;
    let record = openrocket_record(root, Some(&written))?;
    let (inputs, histories) = crate::histories::collection_inputs(root, &written)?;
    let nose_columns = crate::nose_line::collection_columns(root, &written)?;
    let mut splits = Vec::new();
    let mut noses = Vec::new();
    let mut bands: Vec<crate::drag_bands::BandFlight> = Vec::new();
    let mut terms: Vec<crate::drag_terms::TermFlight> = Vec::new();
    let mut tip_offs: Vec<crate::tip_off_flights::CollectionFlight> = Vec::new();
    let mut sensitivities: Vec<crate::bias_sensitivity::CollectionFlight> = Vec::new();
    let sources = sources(root)?;
    // Read before any flight, so that a broken reference stops the run before the flying.
    let base_reference =
        crate::drag_terms::base_reference(&crate::aero_base_power::generate(root)?)?;
    let added = entries
        .iter()
        .filter(|entry| entry.added_after_m2_7a)
        .count();
    let mut causes: BTreeMap<(&'static str, String), usize> = BTreeMap::new();
    let mut excluded: BTreeMap<String, usize> = BTreeMap::new();
    let mut compared = Vec::new();
    let mut counts = Counts {
        tier_a: TIER_A + added,
        from_ork: entries.len(),
        added_after_m2_7a: added,
        ..Counts::default()
    };
    let mut logged = Logged::default();
    let mut ratios = Vec::new();
    let mut kept = BTreeMap::new();
    for entry in entries {
        let at = &entry.flight_id;
        counts.assumed_times += usize::from(entry.launch_time_assumed);
        counts.default_rails += usize::from(entry.rail_length_m.is_none());
        let design = design(root, entry, supply)?;
        let chosen = match collection_cause(&design, entry) {
            Ok(chosen) => chosen,
            Err(cause) => {
                *causes.entry((COLLECTION, cause.to_owned())).or_default() += 1;
                kept.insert(at.clone(), Err(no_forward_reason(Some(cause), false)));
                continue;
            }
        };
        let weather = weather(root, entry, index)?;
        let (earth, day) = day(entry, &weather)?;
        let rail = rail(entry);

        // hpr, in the whole profile as it flies by default, and held straight on the rail in the
        // whole profile and in OpenRocket's air for the comparisons with OpenRocket.
        let mut standard_air = None;
        let hpr = match &chosen.left_out {
            Some(out) => Err(named_cause(
                &out.message,
                crate::ork_motors::not_flown(out.why),
            )),
            None => {
                let standard = openrocket_air(entry, &weather, earth)?;
                standard_air = Some(standard.clone());
                hpr_apogees(&design, chosen, &day, standard, rail).map_err(|error| {
                    let cause = named_cause(&error, FLIGHT_FAILED);
                    if cause == FLIGHT_FAILED {
                        eprintln!("{at}: {FLIGHT_FAILED}: {error}");
                    }
                    cause
                })
            }
        };
        let openrocket = openrocket_apogee(&record, at)?;
        let hpr_flew = hpr.is_ok();
        counts.flown_by_hpr += usize::from(hpr_flew);
        counts.flown_by_openrocket += usize::from(openrocket.is_ok());
        if let Err(cause) = &hpr {
            *causes.entry((HPR, cause.clone())).or_default() += 1;
        }
        if let Err(cause) = &openrocket {
            *causes.entry((OPENROCKET, cause.clone())).or_default() += 1;
        }
        let (Ok((hpr_m, hpr_guided_m, hpr_standard_m)), Ok(openrocket_m)) = (hpr, openrocket)
        else {
            kept.insert(at.clone(), Err(no_forward_reason(None, hpr_flew)));
            continue;
        };
        counts.flown_by_both += 1;

        // The gap between the two, split by cause (M2.3c12): on every flight both fly, the ones
        // left out of the errors below among them, since the split needs no log.
        let recorded = histories.get(at).ok_or_else(|| {
            format!(
                "{} has no flight {at}; run {} again",
                crate::histories::COLLECTION_RECORD,
                crate::histories::ORACLE
            )
        })?;
        let openrocket_air =
            standard_air.ok_or_else(|| format!("{at}: HPR Sim flew it with no OpenRocket air"))?;
        let build = |air: crate::gap_split::Air| {
            let environment = match air {
                crate::gap_split::Air::Day => day.clone(),
                crate::gap_split::Air::OpenRocket => openrocket_air.clone(),
            };
            guided_of(&design, chosen, environment, rail)
        };
        let split = crate::gap_split::split(
            &build,
            &climbed_m,
            recorded,
            (hpr_guided_m, openrocket_m),
            crate::histories::own::OWN_HISTORY_BOUND,
        )
        .map_err(|error| format!("{at}: {error}"))?;
        match &split {
            Ok(split) => {
                let p = &split.parts;
                println!(
                    "fixture-flights: {at:<48} split {:+6.2}% = thrust {:+6.2}% + mass {:+6.2}% \
                     + drag {:+6.2}% + other {:+6.2}% (air {:+6.2}%); drag first {:+6.2}%",
                    p.whole,
                    p.thrust,
                    p.mass,
                    p.drag,
                    p.other(),
                    p.air,
                    p.drag_first
                );
            }
            Err(not) => println!(
                "fixture-flights: {at:<48} not split: {}: {}",
                crate::gap_split::NOT_SPLIT[not.reason].0,
                not.detail
            ),
        }
        // Inside the drag part, the tangent-ogive nose's line (M2.3c13).
        let nose = crate::nose_line::flight(
            &build,
            &climbed_m,
            recorded,
            nose_columns.get(at),
            &split,
            openrocket_m,
        )
        .map_err(|error| format!("{at}: the nose's line: {error}"))?;
        match nose {
            Some(crate::nose_line::NoseFlight::Swapped {
                nose, rest, drag, ..
            }) => println!(
                "fixture-flights: {at:<48} nose {nose:+6.2}% + rest {rest:+6.2}% = drag \
                 {drag:+6.2}%"
            ),
            Some(crate::nose_line::NoseFlight::Skipped(reason)) => println!(
                "fixture-flights: {at:<48} nose skipped: {}",
                crate::nose_line::SKIPPED[reason].0
            ),
            None => {}
        }
        noses.extend(nose);
        // And the drag part by Mach band (M1.14i1).
        let banded = crate::drag_bands::flight(&build, &climbed_m, recorded, &split, openrocket_m)
            .map_err(|error| format!("{at}: the drag by Mach band: {error}"))?;
        match &banded {
            Some(Ok(b)) => println!(
                "fixture-flights: {at:<48} bands {:+6.2}% {:+6.2}% {:+6.2}% = drag {:+6.2}%; \
                 alone {:+6.2}% {:+6.2}% {:+6.2}%",
                b.parts[0], b.parts[1], b.parts[2], b.drag, b.alone[0], b.alone[1], b.alone[2]
            ),
            Some(Err(error)) => println!("fixture-flights: {at:<48} bands failed: {error}"),
            None => {}
        }
        // And the part below Mach 0.8 by term (M1.14i2).
        let termed = crate::drag_terms::flight(
            &build,
            &climbed_m,
            recorded,
            &split,
            banded.as_ref(),
            openrocket_m,
        )
        .map_err(|error| format!("{at}: the part below Mach 0.8 by term: {error}"))?;
        match &termed {
            Some(Ok(t)) => println!(
                "fixture-flights: {at:<48} terms {:+6.2}% {:+6.2}% {:+6.2}% {:+6.2}% = band \
                 {:+6.2}%; alone {:+6.2}% {:+6.2}% {:+6.2}% {:+6.2}%",
                t.parts[0],
                t.parts[1],
                t.parts[2],
                t.parts[3],
                t.band,
                t.alone[0],
                t.alone[1],
                t.alone[2],
                t.alone[3]
            ),
            Some(Err((reason, detail))) => println!(
                "fixture-flights: {at:<48} not split by term: {}: {detail}",
                crate::drag_terms::NOT_TERMED[*reason].0
            ),
            None => {}
        }
        let term_at = termed.map(|termed| {
            terms.push(crate::drag_terms::TermFlight {
                termed,
                logged_m: None,
            });
            terms.len() - 1
        });
        let band_at = banded.map(|banded| {
            bands.push(crate::drag_bands::BandFlight {
                banded,
                logged_m: None,
            });
            bands.len() - 1
        });
        splits.push((percent(hpr_guided_m, openrocket_m), split));
        if let Some(class) = &entry.excluded_class {
            *excluded.entry(class.clone()).or_default() += 1;
            kept.insert(at.clone(), Err(LEFT_OUT));
            continue;
        }

        // The logged apogee as a height climbed in the day's air.
        let logged_m = logged_height_m(entry, &weather)?;
        match entry.logged_kind {
            LoggedKind::Gps => logged.gps += 1,
            LoggedKind::Fused => logged.fused += 1,
            LoggedKind::Barometric => logged.barometric += 1,
        }
        if entry.logged_kind != LoggedKind::Gps {
            ratios.push(logged_m / entry.logged_apogee_m);
        }
        if let Some(band_at) = band_at {
            bands[band_at].logged_m = Some(logged_m);
        }
        if let Some(term_at) = term_at {
            terms[term_at].logged_m = Some(logged_m);
        }
        let early = entry.early_deployment == Some(true);
        counts.early_deployments += usize::from(early);
        counts.early_unknown += usize::from(entry.early_deployment.is_none());
        let below_tier_a = entry.catalog_tier != CatalogTier::A;
        counts.below_tier_a += usize::from(below_tier_a);
        // What the tip-off phase moves (M1.14b14), written in aggregate only: the flight above,
        // which flies the phase where the design has two guides, beside the one held straight.
        let two_guides = simulation_of(&design, chosen, day.clone(), rail)?
            .guides()
            .next_guide_station_m
            .is_some();
        // And both in still air, the day's air with its wind taken out: what gravity's turn about
        // the last guide moves alone. A design with fewer than two guides doesn't move in it.
        let still = if two_guides {
            let still = || {
                simulation_of(
                    &design,
                    chosen,
                    day.clone().with_wind(hpr_atmos::ConstantWind::calm()),
                    rail,
                )
            };
            let flown = |simulation: Simulation| {
                climbed_m(&simulation).map_err(|error| format!("{at}: in still air: {error}"))
            };
            Some((
                flown(still()?.without_tip_off())?,
                flown(still()?.with_tip_off())?,
            ))
        } else {
            None
        };
        let bytes = fs::read(root.join(&entry.design)).map_err(|error| format!("{at}: {error}"))?;
        let design_sha = crate::ork_supply::sha256(&bytes);
        // What the bias is sensitive to, and what the design file says of its mass and finish
        // (issue #479): never written but in aggregate.
        let [heavier_m, draggier_m, weaker_m] = moved_apogees(&design, chosen, &day, rail)
            .map_err(|error| format!("{at}: an input moved: {error}"))?;
        let smoother_m = smoother_apogees(&design, chosen, &day, rail)
            .map_err(|error| format!("{at}: one finish: {error}"))?;
        let document = ork::read(&bytes).map_err(|error| format!("{at}: {error}"))?;
        sensitivities.push(crate::bias_sensitivity::CollectionFlight {
            design: design_sha.clone(),
            facts: crate::bias_sensitivity::facts(&document.value.document.root)
                .map_err(|error| format!("{at}: {error}"))?,
            source: sources
                .get(at)
                .ok_or_else(|| format!("{at}: {SOURCES} has no such flight"))?
                .clone(),
            early,
            logged_m,
            as_flown_m: hpr_m,
            heavier_m,
            draggier_m,
            weaker_m,
            smoother_m,
        });
        println!(
            "fixture-flights: {at:<48} moved: mass {:+6.2}%  drag {:+6.2}%  impulse {:+6.2}%",
            percent(heavier_m, hpr_m),
            percent(draggier_m, hpr_m),
            percent(weaker_m, hpr_m)
        );
        tip_offs.push(crate::tip_off_flights::CollectionFlight {
            design: design_sha,
            two_guides,
            guided_m: hpr_guided_m,
            tip_off_m: hpr_m,
            still,
            // 90° to radians may land an ulp off π/2.
            vertical_rail: (rail.elevation_rad - std::f64::consts::FRAC_PI_2).abs() < 1e-12,
            logged_m,
        });
        let row = Compared::of(
            at,
            Apogees {
                hpr_m,
                hpr_guided_m,
                openrocket_m,
                hpr_standard_m,
                logged_m,
            },
            early,
            below_tier_a,
        );
        counts.held_out += usize::from(row.held_out);
        kept.insert(
            at.clone(),
            Ok(ForwardFlight {
                design: design.clone(),
                configuration: chosen.clone(),
                day,
                rail,
                hpr_m,
                logged_m,
                early,
            }),
        );
        println!(
            "fixture-flights: {at:<48} hpr {:+7.2}%  OpenRocket {:+7.2}%  hpr in its air {:+7.2}%{}{}",
            row.hpr_percent,
            row.openrocket_percent,
            row.hpr_in_openrocket_air_percent,
            if early { "  early deployment" } else { "" },
            if below_tier_a { "  below tier A" } else { "" }
        );
        compared.push(row);
    }
    counts.excluded = excluded.values().sum();
    counts.compared = compared.len();
    logged.height_over_reading = Spread::of(&ratios);

    let mut not_flown = Vec::new();
    let mut missing = Vec::new();
    for ((who, cause), flights) in causes {
        let issue = ISSUES
            .iter()
            .find(|(w, c, _)| *w == who && *c == cause)
            .map(|(_, _, issue)| *issue);
        if issue.is_none() {
            missing.push(format!("{who}: {cause} ({flights})"));
        }
        not_flown.push(Cause {
            who: who.to_owned(),
            cause,
            flights,
            issue,
        });
    }
    if !missing.is_empty() {
        return Err(format!(
            "these causes have no issue in fixture_flights::ISSUES: {}",
            missing.join("; ")
        ));
    }
    let sets = error_sets(&compared)?;
    let bands = crate::drag_bands::DragBands::of(&bands, counts.compared);
    let mut terms =
        crate::drag_terms::DragTerms::of(&terms, counts.compared, Some(bands.logs.flights));
    terms.reference = Some(base_reference);
    Ok((
        Report {
            milestone: "M2.3c1, rechecked in M2.3c5, halved in M2.7a".to_owned(),
            decision: "ADR-184, ADR-238, ADR-332".to_owned(),
            counts,
            not_flown,
            excluded: excluded
                .into_iter()
                .map(|(reason, flights)| Tally { reason, flights })
                .collect(),
            logged,
            sets,
            inputs,
            split: crate::gap_split::GapSplit::of(&splits),
            nose: crate::nose_line::NoseLine::of(&noses),
            bands,
            terms,
            tip_off: crate::tip_off_flights::CollectionTipOff::of(&tip_offs)?,
            sensitivity: crate::bias_sensitivity::BiasSensitivity::of(&sensitivities)?,
        },
        kept,
    ))
}

/// The five sets of flights the errors are taken over.
pub(crate) const EVERY_FLIGHT: &str = "every flight compared";
pub(crate) const WITHOUT_EARLY: &str = "without the early deployments";
pub(crate) const CATALOG_TIER_A: &str = "without the flights the catalog proposes below tier A";
/// M2.7's calibration half (ADR-322 §2, M2.7a, ADR-332).
pub(crate) const CALIBRATION_HALF: &str = "the calibration half";
/// M2.7's held-out half.
pub(crate) const HELD_OUT_HALF: &str = "the held-out half";

/// The row of hpr's flights with the tip-off phase off, as each comparison with OpenRocket flies.
const HELD_STRAIGHT: &str = "hpr held straight on the rail";

/// The errors over each set: every flight compared, those without an early deployment, those
/// the catalog keeps in tier A, then M2.7's calibration and held-out halves. The scoreboard's
/// ratchet holds its collection rows by the calibration half's numbers, a threshold across
/// flights, so that half is taken through the guard, which refuses a held-out flight
/// (ADR-332 §4).
fn error_sets(compared: &[Compared]) -> Result<Vec<ErrorSet>, String> {
    let set = |name: &str, rows: Vec<&Compared>| ErrorSet {
        name: name.to_owned(),
        flights: rows.len(),
        hpr: Stats::of(rows.iter().map(|r| r.hpr_percent)),
        hpr_guided: Stats::of(rows.iter().map(|r| r.hpr_guided_percent)),
        openrocket: Stats::of(rows.iter().map(|r| r.openrocket_percent)),
        hpr_in_openrocket_air: Stats::of(rows.iter().map(|r| r.hpr_in_openrocket_air_percent)),
        hpr_over_openrocket: Stats::of(rows.iter().map(|r| r.hpr_over_openrocket_percent)),
    };
    let calibration = crate::collection_boost::Calibration::of(
        compared
            .iter()
            .filter(|row| !row.held_out)
            .map(|row| (row.flight_id.as_str(), row)),
    )?;
    Ok(vec![
        set(EVERY_FLIGHT, compared.iter().collect()),
        set(
            WITHOUT_EARLY,
            compared.iter().filter(|row| !row.early).collect(),
        ),
        set(
            CATALOG_TIER_A,
            compared.iter().filter(|row| !row.below_tier_a).collect(),
        ),
        set(CALIBRATION_HALF, calibration.flights().to_vec()),
        set(
            HELD_OUT_HALF,
            compared.iter().filter(|row| row.held_out).collect(),
        ),
    ])
}

/// The committed report: aggregates only, no flight named.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(crate) struct Report {
    pub milestone: String,
    pub decision: String,
    pub counts: Counts,
    /// Each cause of a flight not flown, by who did not fly it, with its issue.
    pub not_flown: Vec<Cause>,
    /// The flights both flew but whose log is no fair test, by why.
    pub excluded: Vec<Tally>,
    pub logged: Logged,
    pub sets: Vec<ErrorSet>,
    /// OpenRocket's thrust, mass, center of mass and drag coefficient along its flights (M2.3c11).
    pub inputs: crate::histories::Inputs,
    /// The gap between HPR Sim's apogee and OpenRocket's, split by cause (M2.3c12).
    pub split: crate::gap_split::GapSplit,
    /// Inside the drag part, the tangent-ogive nose's line (M2.3c13).
    pub nose: crate::nose_line::NoseLine,
    /// Inside the drag part, each band of Mach number's share, and what each does to the
    /// errors against the logs (M1.14i1).
    pub bands: crate::drag_bands::DragBands,
    /// Inside the band below Mach 0.8, each term of the drag's share, and what each does to
    /// the errors against the logs (M1.14i2).
    pub terms: crate::drag_terms::DragTerms,
    /// What the tip-off phase moves on the flights compared, in aggregate (M1.14b14).
    pub tip_off: crate::tip_off_flights::CollectionTipOff,
    /// What the apogee bias is sensitive to, and its split by the design's mass override, in
    /// aggregate (issue #479).
    pub sensitivity: crate::bias_sensitivity::BiasSensitivity,
}

/// How many flights went where.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Counts {
    pub tier_a: usize,
    pub from_ork: usize,
    pub flown_by_hpr: usize,
    pub flown_by_openrocket: usize,
    pub flown_by_both: usize,
    pub excluded: usize,
    pub compared: usize,
    /// Of those compared, the flights whose log or notes show a deployment before apogee.
    pub early_deployments: usize,
    /// Of those compared, the flights where that is not known.
    pub early_unknown: usize,
    /// Of those compared, the flights the collection's catalog proposes below tier A.
    pub below_tier_a: usize,
    /// Of those compared, the flights in M2.7's held-out half.
    pub held_out: usize,
    /// Of all, the flights whose launch hour is not known (flown at local noon).
    pub assumed_times: usize,
    /// Of all, the flights flown on [`DEFAULT_RAIL_M`].
    pub default_rails: usize,
    /// Of all, the flights the manifest gained after M2.7a, each compared only once its
    /// prediction's hash reached main earlier (M2.7b, ADR-332 §1); left out of the data while
    /// there are none, so the report written before M2.7b reproduces.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub added_after_m2_7a: usize,
}

/// Whether a count is zero.
fn is_zero(count: &usize) -> bool {
    *count == 0
}

/// A cause of flights not flown.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Cause {
    pub who: String,
    pub cause: String,
    pub flights: usize,
    pub issue: Option<u64>,
}

/// A count under a reason.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Tally {
    pub reason: String,
    pub flights: usize,
}

/// What the compared logs are, and how far the day's air moves a barometric reading.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct Logged {
    pub barometric: usize,
    pub fused: usize,
    pub gps: usize,
    /// The height climbed over the reading, for the barometric and fused logs.
    pub height_over_reading: Spread,
}

/// The mean, least and most of some ratios.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct Spread {
    pub mean: f64,
    pub least: f64,
    pub most: f64,
}

impl Spread {
    fn of(values: &[f64]) -> Self {
        if values.is_empty() {
            return Self::default();
        }
        let sum = values.iter().fold(0.0, |sum, value| sum + value);
        Self {
            mean: round(sum / values.len() as f64, 4),
            least: round(values.iter().copied().fold(f64::INFINITY, f64::min), 4),
            most: round(values.iter().copied().fold(f64::NEG_INFINITY, f64::max), 4),
        }
    }
}

/// One simulator's errors over a set of flights.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(crate) struct ErrorSet {
    pub name: String,
    pub flights: usize,
    /// hpr as it flies by default: a design with two rail guides leaves the rail by the tip-off
    /// phase (M1.14b15).
    pub hpr: Stats,
    /// hpr held straight until it is off the rail, the tip-off phase off: what the comparisons
    /// with OpenRocket fly, since OpenRocket has no such phase.
    pub hpr_guided: Stats,
    pub openrocket: Stats,
    /// hpr, held straight on the rail, in OpenRocket's air: the standard atmosphere through the
    /// pad's temperature and pressure, in the same wind; what of the gap is the atmosphere.
    pub hpr_in_openrocket_air: Stats,
    /// hpr's apogee, held straight on the rail, against OpenRocket's, in their own airs.
    pub hpr_over_openrocket: Stats,
}

/// The statistics of some errors, per cent.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(crate) struct Stats {
    pub n: usize,
    pub mean_percent: f64,
    pub median_percent: f64,
    pub mean_absolute_percent: f64,
    pub rms_percent: f64,
    pub within_5_percent: usize,
    pub within_10_percent: usize,
    /// Counts in the bins [`BINS_PERCENT`] bounds: below the first bound, between each pair, and
    /// at or above the last.
    pub histogram: Vec<usize>,
}

/// Rounds to `decimals` places, for a report that reads the same on every run.
fn round(value: f64, decimals: i32) -> f64 {
    let scale = 10f64.powi(decimals);
    (value * scale).round() / scale
}

impl Stats {
    pub(crate) fn of(errors: impl Iterator<Item = f64>) -> Self {
        let mut sorted: Vec<f64> = errors.collect();
        sorted.sort_by(f64::total_cmp);
        let n = sorted.len();
        let mean = |values: &mut dyn Iterator<Item = f64>| {
            if n == 0 {
                0.0
            } else {
                values.fold(0.0, |sum, value| sum + value) / n as f64
            }
        };
        let median = match n {
            0 => 0.0,
            _ if n % 2 == 1 => sorted[n / 2],
            _ => 0.5 * (sorted[n / 2 - 1] + sorted[n / 2]),
        };
        let mut histogram = vec![0; BINS_PERCENT.len() + 1];
        for &error in &sorted {
            let bin = BINS_PERCENT.iter().filter(|&&bound| error >= bound).count();
            histogram[bin] += 1;
        }
        Self {
            n,
            mean_percent: round(mean(&mut sorted.iter().copied()), 2),
            median_percent: round(median, 2),
            mean_absolute_percent: round(mean(&mut sorted.iter().map(|e| e.abs())), 2),
            rms_percent: round(mean(&mut sorted.iter().map(|e| e * e)).sqrt(), 2),
            // Strictly within, as the bins are closed below: +5% is in [+5, +10), not the middle.
            within_5_percent: sorted.iter().filter(|e| e.abs() < 5.0).count(),
            within_10_percent: sorted.iter().filter(|e| e.abs() < 10.0).count(),
            histogram,
        }
    }

    /// What must hold of any statistics, whatever the errors were.
    fn consistent(&self, what: &str) -> Result<(), String> {
        let fail = |why: &str| Err(format!("{REPORT_JSON}: {what}: {why}"));
        if self.histogram.len() != BINS_PERCENT.len() + 1
            || self.histogram.iter().sum::<usize>() != self.n
        {
            return fail("the histogram does not count every flight");
        }
        if self.within_5_percent > self.within_10_percent || self.within_10_percent > self.n {
            return fail("the counts within 5% and 10% are out of order");
        }
        // Rounding to 0.01 can tie the three.
        if self.n > 0
            && (self.mean_absolute_percent + 0.01 < self.mean_percent.abs()
                || self.rms_percent + 0.01 < self.mean_absolute_percent)
        {
            return fail("the mean, mean absolute and RMS errors are out of order");
        }
        // The bins around zero hold at least the flights within 5%.
        let central: usize = self.histogram[BINS_PERCENT.len() / 2..BINS_PERCENT.len() / 2 + 2]
            .iter()
            .sum();
        if central < self.within_5_percent {
            return fail("the histogram's middle bins hold fewer than the flights within 5%");
        }
        Ok(())
    }
}

impl Report {
    /// Holds the report to itself: its counts to each other, each set's statistics to its count,
    /// and its page to its data.
    pub(crate) fn check_consistent(&self, page: &str) -> Result<(), String> {
        let c = &self.counts;
        let fail = |why: String| Err(format!("{REPORT_JSON}: {why}"));
        self.sensitivity
            .check(c.compared)
            .map_err(|why| format!("{REPORT_JSON}: {why}"))?;
        let not_flown = |who: &str| -> usize {
            self.not_flown
                .iter()
                .filter(|cause| cause.who == who)
                .map(|cause| cause.flights)
                .sum()
        };
        // A flight added after M2.7a is a tier-A `.ork` flight beyond the pinned collection's.
        let added = c.added_after_m2_7a;
        if c.from_ork != TIER_A_ORK + added || c.tier_a != TIER_A + added {
            return fail(format!(
                "{} of {} flights, not {TIER_A_ORK} of {TIER_A} and the {added} added after M2.7a",
                c.from_ork, c.tier_a
            ));
        }
        let unflyable = not_flown(COLLECTION);
        if c.flown_by_hpr + not_flown(HPR) + unflyable != c.from_ork
            || c.flown_by_openrocket + not_flown(OPENROCKET) + unflyable != c.from_ork
        {
            return fail("each flight is either flown or under a cause".to_owned());
        }
        if c.flown_by_both > c.flown_by_hpr.min(c.flown_by_openrocket)
            || c.flown_by_both + not_flown(HPR) + not_flown(OPENROCKET) + unflyable < c.from_ork
        {
            return fail("the flights flown by both don't follow from each's".to_owned());
        }
        if self.excluded.iter().map(|t| t.flights).sum::<usize>() != c.excluded
            || c.excluded + c.compared != c.flown_by_both
        {
            return fail("the compared and left-out flights don't add up".to_owned());
        }
        if self.not_flown.iter().any(|cause| {
            cause.issue.is_none() || ![HPR, OPENROCKET, COLLECTION].contains(&cause.who.as_str())
        }) {
            return fail("a cause names no issue".to_owned());
        }
        if self
            .excluded
            .iter()
            .any(|tally| !EXCLUSION_CLASSES.contains(&tally.reason.as_str()))
        {
            return fail("a reason for leaving a flight out is not on the list".to_owned());
        }
        let l = &self.logged;
        if l.barometric + l.fused + l.gps != c.compared {
            return fail("each compared log is barometric, fused or GPS".to_owned());
        }
        if c.early_deployments + c.early_unknown > c.compared {
            return fail("more early deployments than flights compared".to_owned());
        }
        if c.below_tier_a > c.compared {
            return fail("more flights below tier A than flights compared".to_owned());
        }
        if c.held_out > c.compared {
            return fail("more flights held out than flights compared".to_owned());
        }
        let names: Vec<&str> = self.sets.iter().map(|s| s.name.as_str()).collect();
        if names
            != [
                EVERY_FLIGHT,
                WITHOUT_EARLY,
                CATALOG_TIER_A,
                CALIBRATION_HALF,
                HELD_OUT_HALF,
            ]
        {
            return fail(format!("the sets are {names:?}"));
        }
        for (set, flights) in self.sets.iter().zip([
            c.compared,
            c.compared - c.early_deployments,
            c.compared - c.below_tier_a,
            c.compared - c.held_out,
            c.held_out,
        ]) {
            if set.flights != flights {
                return fail(format!(
                    "{} holds {} flights, not {flights}",
                    set.name, set.flights
                ));
            }
            for (what, stats) in [
                ("hpr", &set.hpr),
                (HELD_STRAIGHT, &set.hpr_guided),
                ("OpenRocket", &set.openrocket),
                ("hpr in OpenRocket's air", &set.hpr_in_openrocket_air),
                ("hpr against OpenRocket", &set.hpr_over_openrocket),
            ] {
                if stats.n != flights {
                    return fail(format!("{}: {what} counts {} flights", set.name, stats.n));
                }
                stats.consistent(&format!("{}: {what}", set.name))?;
            }
        }
        self.inputs
            .check_consistent(c.flown_by_openrocket)
            .or_else(fail)?;
        self.split.check_consistent(c.flown_by_both).or_else(fail)?;
        self.nose
            .check_consistent(c.flown_by_both, self.split.split)
            .or_else(fail)?;
        // The first set is every flight compared, counted above.
        let every = &self.sets[0];
        let three = |stats: &Stats| {
            [
                stats.mean_percent,
                stats.median_percent,
                stats.mean_absolute_percent,
            ]
        };
        self.bands
            .check_consistent(
                self.split.split,
                c.compared,
                (three(&every.hpr_guided), three(&every.openrocket)),
            )
            .or_else(fail)?;
        // The split's third part is the drag (`gap_split::PARTS`), checked there to be four.
        if let Some(drag) = self.split.parts.get(2) {
            self.bands
                .check_against_split(drag.size(), self.split.drag_first)
                .or_else(fail)?;
        }
        self.terms.check_consistent(c.compared).or_else(fail)?;
        self.terms.check_against_bands(&self.bands).or_else(fail)?;
        if self.tip_off.flights != c.compared {
            return fail(format!(
                "the tip-off phase's aggregate counts {} flights, not the {} compared",
                self.tip_off.flights, c.compared
            ));
        }
        // The aggregate's flights are every flight compared, by the same error: flown guided they
        // are the row held straight, and with the phase the row hpr flies by default.
        for (what, errors, row) in [
            ("guided", self.tip_off.guided, &every.hpr_guided),
            ("default", self.tip_off.tip_off, &every.hpr),
        ] {
            if let Some(errors) = errors
                && (round(errors.mean_absolute_percent, 2) != row.mean_absolute_percent
                    || round(errors.mean_percent, 2) != row.mean_percent)
            {
                return fail(format!(
                    "the tip-off phase's {what} errors {:.2}% and {:+.2}% are not every flight's",
                    errors.mean_absolute_percent, errors.mean_percent
                ));
            }
        }
        if page != self.to_markdown() {
            return Err(format!(
                "{REPORT_MD} is not the page of {REPORT_JSON}; run `cargo xtask fixture-flights`"
            ));
        }
        Ok(())
    }

    /// The open issues the page warns of ([`known_issues`]): [#676] on hpr's apogee errors,
    /// where a set has a flight. OpenRocket's errors come from another code's model, not HPR
    /// Sim's, and aren't covered.
    ///
    /// [#676]: known_issues::NOT_HELD_OUT
    pub(crate) fn known_issues(&self) -> Vec<Warning> {
        let flights = self
            .sets
            .iter()
            .map(|set| set.flights)
            .max()
            .unwrap_or_default();
        if flights == 0 {
            return Vec::new();
        }
        vec![Warning::new(
            known_issues::NOT_HELD_OUT,
            format!(
                "hpr's apogee errors over the {flights} flights compared, in every set and both \
                 halves, the held-out half's too, and every mean, count and bin of them; not \
                 OpenRocket's"
            ),
        )]
    }

    /// The report's page.
    pub(crate) fn to_markdown(&self) -> String {
        let c = &self.counts;
        let mut page = String::new();
        let _ = writeln!(
            page,
            "# Real flights of the private collection: logged apogees ({}, {})\n",
            self.milestone, self.decision
        );
        let _ = writeln!(
            page,
            "Written by `cargo xtask fixture-flights`; do not edit. The flights are the tier-A \
             flights of a private collection of designs paired with logs of the same flight \
             (ADR-151). Its license allows only aggregate statistics, so no flight is named or \
             numbered here. Tier A is the collection's first grading of its best-documented \
             flights. Each flight's day, logged apogee, early deployment and reason to be left out \
             were rechecked against the collection's catalog, a second reading of each flight's \
             sources (ADR-238, which sets out what the recheck moved). The catalog proposes some \
             flights below tier A: one of the design, motor, log, day or site inferred (B), or the \
             design not shown to be the rocket flown (C).\n"
        );
        let _ = writeln!(page, "## Flights\n");
        let _ = writeln!(page, "| | flights |\n|---|---:|");
        let added = (c.added_after_m2_7a > 0).then_some((
            "of those, added after M2.7a and predicted first".to_owned(),
            c.added_after_m2_7a,
        ));
        let of_all = |what: &str| format!("of the {}, {what}", c.from_ork);
        for (what, n) in [
            ("tier A".to_owned(), c.tier_a),
            ("from a `.ork`".to_owned(), c.from_ork),
        ]
        .into_iter()
        .chain(added)
        .chain([
            ("flown by hpr".to_owned(), c.flown_by_hpr),
            (
                "flown by OpenRocket 24.12".to_owned(),
                c.flown_by_openrocket,
            ),
            ("flown by both".to_owned(), c.flown_by_both),
            ("left out of the errors (below)".to_owned(), c.excluded),
            ("compared with the log".to_owned(), c.compared),
            (
                "of those, with an early deployment".to_owned(),
                c.early_deployments,
            ),
            ("of those, deployment not known".to_owned(), c.early_unknown),
            (
                "of those, proposed below tier A by the catalog".to_owned(),
                c.below_tier_a,
            ),
            (
                "of those, in the held-out half (below)".to_owned(),
                c.held_out,
            ),
            (
                of_all("launch hour not known (local noon flown)"),
                c.assumed_times,
            ),
            (of_all("rail not known (6 ft flown)"), c.default_rails),
        ]) {
            let _ = writeln!(page, "| {what} | {n} |");
        }
        if !self.not_flown.is_empty() {
            let _ = writeln!(page, "\n## Not flown\n");
            let _ = writeln!(page, "| by | cause | flights | issue |\n|---|---|---:|---|");
            for cause in &self.not_flown {
                let issue = cause
                    .issue
                    .map_or_else(|| "none".to_owned(), |n| format!("#{n}"));
                let _ = writeln!(
                    page,
                    "| {} | {} | {} | {issue} |",
                    cause.who, cause.cause, cause.flights
                );
            }
        }
        if !self.excluded.is_empty() {
            let _ = writeln!(page, "\n## Left out of the errors\n");
            let _ = writeln!(page, "| reason | flights |\n|---|---:|");
            for tally in &self.excluded {
                let _ = writeln!(page, "| {} | {} |", tally.reason, tally.flights);
            }
        }
        let l = &self.logged;
        let _ = writeln!(page, "\n## The logs\n");
        let _ = writeln!(
            page,
            "{} barometric, {} fused (barometer and accelerometer, read as barometric) and {} \
             satellite (GPS) apogees. Each barometric or fused reading is turned into the height \
             climbed in the day's ERA5 air: the height above the pad that reads it, on an \
             altimeter that converts pressure to the 1976 standard atmosphere's altitude. That \
             height over the reading: mean {:.4}, least {:.4}, most {:.4}.",
            l.barometric,
            l.fused,
            l.gps,
            l.height_over_reading.mean,
            l.height_over_reading.least,
            l.height_over_reading.most
        );
        let warnings = known_issues::section(&self.known_issues());
        if !warnings.is_empty() {
            page.push('\n');
            page.push_str(warnings.trim_end());
            page.push('\n');
        }
        let _ = writeln!(page, "\n## Apogee errors\n");
        let _ = writeln!(
            page,
            "Each simulator's apogee less the logged one, over the logged one, per cent. hpr \
             flies the whole ERA5 profile; OpenRocket the standard atmosphere through the pad's \
             temperature and pressure, in the same wind every {WIND_STEP_M} m; \"hpr in \
             OpenRocket's air\" is hpr there too; \"hpr against OpenRocket\" is hpr's apogee less \
             OpenRocket's, over OpenRocket's. Nothing deploys in either. \"hpr\" flies as HPR Sim \
             does by default: a design with two rail guides at different stations leaves the rail \
             by the tip-off phase. OpenRocket has no such phase, so the rows that compare with it \
             fly hpr held straight on the rail, the \
             phase off: \"{HELD_STRAIGHT}\", \"hpr in OpenRocket's air\" and \"hpr against \
             OpenRocket\", and the gap's split, the nose's line and the drag by Mach band and by \
             term below. The mean absolute \
             error averages the errors without their signs; \"within 5%\" and \"within 10%\" \
             count the errors strictly smaller either way. The histogram's bins are bounded at \
             {}%, each closed below.",
            BINS_PERCENT
                .iter()
                .map(|b| format!("{b:+}"))
                .collect::<Vec<_>>()
                .join(", ")
        );
        for set in &self.sets {
            if set.name == CALIBRATION_HALF {
                let _ = writeln!(page, "\n## The halves\n");
                let _ = writeln!(
                    page,
                    "The two halves of the flights compared (M2.7a, ADR-322, ADR-332). A flight is \
                     held out when SHA-256 of its id followed by the seven characters `ADR-209` \
                     starts with eight bytes that, \
                     read as a big-endian integer, are below 2⁶⁴ / 3; the rest are the calibration \
                     half. The held-out ids' digest, [`held-out.sha256`](held-out.sha256), was \
                     committed before any half's number. Only the calibration half may feed a fit \
                     across flights. Such a fit must take its flights through a guard that stops \
                     `cargo xtask fixture-flights` when one is held out; the guard checks only the \
                     fits that take it, and review holds a new fit to it. Today the calibration \
                     half's fit aggregates in `collection-boost.json` take it, and so do its \
                     logs' widened fits there. So does the \
                     calibration half's table below, which the scoreboard holds its collection \
                     rows by. The held-out half is held \
                     out, not blind: the first set above, over every flight compared, was \
                     published before the held-out half was sealed."
                );
            }
            let _ = writeln!(page, "\n### {} ({} flights)\n", set.name, set.flights);
            let _ = writeln!(
                page,
                "| | mean | median | mean absolute | RMS | within 5% | within 10% | histogram |\n\
                 |---|---:|---:|---:|---:|---:|---:|---|"
            );
            for (what, s) in [
                ("hpr", &set.hpr),
                (HELD_STRAIGHT, &set.hpr_guided),
                ("OpenRocket", &set.openrocket),
                ("hpr in OpenRocket's air", &set.hpr_in_openrocket_air),
                ("hpr against OpenRocket", &set.hpr_over_openrocket),
            ] {
                let _ = writeln!(
                    page,
                    "| {what} | {:+.2}% | {:+.2}% | {:.2}% | {:.2}% | {} | {} | {} |",
                    s.mean_percent,
                    s.median_percent,
                    s.mean_absolute_percent,
                    s.rms_percent,
                    s.within_5_percent,
                    s.within_10_percent,
                    s.histogram
                        .iter()
                        .map(ToString::to_string)
                        .collect::<Vec<_>>()
                        .join(" ")
                );
            }
        }
        page.push_str(&self.inputs.to_markdown());
        page.push_str(&self.split.to_markdown());
        page.push_str(&self.nose.to_markdown());
        page.push_str(&self.bands.to_markdown());
        page.push_str(&self.terms.to_markdown());
        page.push_str(&self.tip_off.markdown());
        page.push_str(&self.sensitivity.markdown());
        let _ = writeln!(page, "\n## Sources\n");
        let _ = writeln!(page, "{FLIGHT_DATA_CREDIT}\n");
        let _ = writeln!(page, "{ERA5_CREDIT}");
        page
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `with_finish` gives every component its finish, nested children and the second stage's
    /// too, and changes nothing else (issue #585).
    #[test]
    fn every_component_takes_the_finish_and_nothing_else_moves() {
        let rocket: hpr_design::Rocket = serde_json::from_str(include_str!(
            "../../validation/designs/synthetic-two-stage-75mm-54mm.json"
        ))
        .unwrap();
        let finish = hpr_design::Finish::OptimumPaint {};
        let finished = super::with_finish(&rocket, finish);
        fn all(components: &[hpr_design::Component], out: &mut Vec<Option<hpr_design::Finish>>) {
            for component in components {
                out.push(component.finish);
                all(&component.children, out);
            }
        }
        let mut finishes = Vec::new();
        for stage in &finished.stages {
            all(&stage.components, &mut finishes);
        }
        assert_eq!(finished.stages.len(), 2);
        assert!(
            finishes.len() > finished.stages.len() * 2,
            "{}",
            finishes.len()
        );
        assert!(finishes.iter().all(|f| *f == Some(finish)));
        // Put each component's own finish back and the rocket is the design's again.
        fn restore(to: &mut [hpr_design::Component], from: &[hpr_design::Component]) {
            for (component, original) in to.iter_mut().zip(from) {
                component.finish = original.finish;
                restore(&mut component.children, &original.children);
            }
        }
        let mut restored = finished.clone();
        for (stage, original) in restored.stages.iter_mut().zip(&rocket.stages) {
            restore(&mut stage.components, &original.components);
        }
        assert_eq!(restored, rocket);
    }

    /// M10.2b20 (ADR-420): the page warns of #676 on hpr's apogee errors, before them, and not
    /// once no set has a flight.
    #[test]
    fn the_page_warns_of_676_on_its_apogee_errors_and_not_without_one() {
        let root = crate::designs::root().unwrap();
        let text = fs::read_to_string(root.join(REPORT_JSON)).unwrap();
        let report: Report = serde_json::from_str(&text).unwrap();
        let warnings = report.known_issues();
        assert_eq!(warnings.len(), 1);
        assert_eq!(warnings[0].issue.number, 676);
        assert!(
            warnings[0]
                .on
                .starts_with("hpr's apogee errors over the 60 flights compared"),
            "{:?}",
            warnings[0]
        );
        let page = report.to_markdown();
        assert!(page.contains("[issue #676]("));
        assert!(page.find("## Known issues").unwrap() < page.find("## Apogee errors").unwrap());
        let mut none = report.clone();
        for set in &mut none.sets {
            set.flights = 0;
        }
        assert!(none.known_issues().is_empty());
        assert!(!none.to_markdown().contains("## Known issues"));
    }

    /// `predict` comes first and alone; anywhere else it is refused, not ignored.
    #[test]
    fn predict_comes_first() {
        let args = |words: &[&str]| words.iter().map(|w| (*w).to_owned()).collect::<Vec<_>>();
        let predict = args(&["predict", "plan.json", "--out", "x.json"]);
        assert_eq!(mode(&predict), Ok(Mode::Predict(&predict[1..])));
        assert_eq!(
            mode(&args(&["conditions", "--check"])),
            Ok(Mode::Fly {
                check: true,
                conditions_only: true
            })
        );
        for misplaced in [
            args(&["--check", "predict", "plan.json"]),
            args(&["conditions", "predict", "plan.json"]),
        ] {
            let error = mode(&misplaced).expect_err("refused");
            assert!(error.starts_with("`predict` comes first"), "{error}");
        }
        assert!(mode(&args(&["--chekc"])).is_err());
    }

    /// A flight with no forward flight is counted under the collection's own cause first (a
    /// missing ERA5 file isn't hpr's refusal), then hpr's, then OpenRocket's.
    #[test]
    fn a_flight_without_a_forward_flight_names_whose_cause() {
        assert_eq!(no_forward_reason(Some(NO_ERA5), false), NO_ERA5);
        assert_eq!(
            no_forward_reason(Some(NO_CONFIGURATION), true),
            NO_CONFIGURATION
        );
        assert_eq!(no_forward_reason(None, false), HPR_UNFLOWN);
        assert_eq!(no_forward_reason(None, true), OPENROCKET_UNFLOWN);
    }

    /// The committed report holds to itself, here and in CI, where the flights can't be flown.
    #[test]
    fn the_committed_report_holds_to_itself() {
        let root = crate::designs::root().unwrap();
        let text = fs::read_to_string(root.join(REPORT_JSON)).unwrap();
        let report: Report = serde_json::from_str(&text).unwrap();
        let page = fs::read_to_string(root.join(REPORT_MD)).unwrap();
        report.check_consistent(&page).unwrap();
    }

    /// The statistics of four errors worked by hand: mean (−12 + 3 + 4 + 25) / 4 = 5, median
    /// (3 + 4) / 2 = 3.5, mean absolute 11, RMS √((144 + 9 + 16 + 625) / 4) = √198.5; 3 and 4
    /// within both 5% and 10%, as 12 is past 10.
    #[test]
    fn statistics_of_four_errors() {
        let stats = Stats::of([4.0, -12.0, 25.0, 3.0].into_iter());
        assert_eq!(stats.n, 4);
        assert_eq!(stats.mean_percent, 5.0);
        assert_eq!(stats.median_percent, 3.5);
        assert_eq!(stats.mean_absolute_percent, 11.0);
        assert_eq!(stats.rms_percent, round(198.5f64.sqrt(), 2));
        assert_eq!((stats.within_5_percent, stats.within_10_percent), (2, 2));
        // −12 is in [−15, −10): bin 4; 3 and 4 in [0, 5): bin 7; 25 in [25, 30): bin 12.
        let mut expected = vec![0; 14];
        expected[4] = 1;
        expected[7] = 2;
        expected[12] = 1;
        assert_eq!(stats.histogram, expected);
        stats.consistent("four errors").unwrap();
        // An error of exactly 5% falls in the bin above the middle two, and is not within 5%.
        let edges = Stats::of([5.0, -5.0, 10.0].into_iter());
        assert_eq!((edges.within_5_percent, edges.within_10_percent), (0, 2));
        edges.consistent("errors on the bounds").unwrap();
        // A bound belongs to the bin above it; past the last, the last bin.
        assert_eq!(Stats::of([0.0].into_iter()).histogram[7], 1);
        assert_eq!(Stats::of([30.0].into_iter()).histogram[13], 1);
        assert_eq!(Stats::of([-31.0].into_iter()).histogram[0], 1);
    }

    /// A simulated apogee below the logged one is a negative miss, in a bin below zero's bound:
    /// the low side, which flatters a ceiling, and which the trust guide's figure marks
    /// (`guides`). One at or above the logged one is in the bin from zero up.
    #[test]
    fn a_low_simulated_apogee_is_a_negative_miss() {
        // Each simulator's own apogee against the log, in the row the report is built from: hpr
        // low, OpenRocket high, hpr in OpenRocket's air low. The flight held straight on the rail
        // has its own apogee, so that the column held to OpenRocket shows which flight it reads.
        let row = Compared::of(
            "example-flight-1",
            Apogees {
                hpr_m: 90.0,
                hpr_guided_m: 88.0,
                openrocket_m: 110.0,
                hpr_standard_m: 95.0,
                logged_m: 100.0,
            },
            false,
            false,
        );
        assert_eq!(row.hpr_percent, -10.0);
        assert_eq!(row.hpr_guided_percent, -12.0);
        assert_eq!(row.openrocket_percent, 10.0);
        assert_eq!(row.hpr_in_openrocket_air_percent, -5.0);
        // Against OpenRocket it is the flight held straight, 88 m over 110 m, not the default
        // flight's 90 m: OpenRocket has no tip-off phase (M1.14b15).
        assert_eq!(row.hpr_over_openrocket_percent, -20.0);
        let zero = BINS_PERCENT.iter().position(|&bound| bound == 0.0).unwrap();
        let low = Stats::of([percent(99.0, 100.0)].into_iter());
        assert_eq!(
            low.histogram.iter().position(|&count| count == 1),
            Some(zero)
        );
        let even = Stats::of([percent(100.0, 100.0)].into_iter());
        assert_eq!(
            even.histogram.iter().position(|&count| count == 1),
            Some(zero + 1)
        );
    }

    /// A histogram that misses a flight, or counts out of order, is caught.
    #[test]
    fn inconsistent_statistics_are_caught() {
        let mut stats = Stats::of([1.0, 2.0, 30.0].into_iter());
        stats.histogram[13] = 0;
        assert!(stats.consistent("x").is_err());
        let mut stats = Stats::of([1.0, 2.0, 30.0].into_iter());
        stats.within_5_percent = 3;
        assert!(stats.consistent("x").is_err());
    }

    /// Every entry states the catalog's tier, A, B or C; a missing or unknown tier is refused.
    #[test]
    fn the_catalog_tier_is_stated() {
        let entry = |tier: &str| {
            let mut value = json!({
                "flight_id": "x", "design": "x.ork", "configuration_id": null,
                "motor": {"designation": "K1"}, "launch_utc": "2020-01-01T12:00:00Z",
                "launch_time_assumed": false, "latitude_deg": 0.0, "longitude_deg": 0.0,
                "elevation_m": 0.0, "rail_length_m": null, "rail_from_vertical_deg": null,
                "rail_heading_deg": null, "era5": null, "logged_apogee_m": 1.0,
                "logged_kind": "barometric", "early_deployment": null, "excluded": null,
                "excluded_class": null,
            });
            if !tier.is_empty() {
                value["catalog_tier"] = json!(tier);
            }
            serde_json::from_value::<Entry>(value).map(|entry| entry.catalog_tier)
        };
        assert_eq!(entry("B").unwrap(), CatalogTier::B);
        assert_eq!(entry("A").unwrap(), CatalogTier::A);
        assert!(entry("D").is_err());
        assert!(entry("").is_err());
    }

    /// The tier-A set must hold the flights compared less those below tier A: a count that
    /// disagrees with the set, or exceeds the flights compared, is caught.
    #[test]
    fn the_tier_a_set_follows_the_count() {
        let root = crate::designs::root().unwrap();
        let text = fs::read_to_string(root.join(REPORT_JSON)).unwrap();
        let report: Report = serde_json::from_str(&text).unwrap();
        let page = report.to_markdown();
        report.check_consistent(&page).unwrap();
        let mut moved = report.clone();
        moved.counts.below_tier_a += 1;
        let error = moved.check_consistent(&page).unwrap_err();
        let c = &moved.counts;
        let expected = format!(
            "{CATALOG_TIER_A} holds {} flights, not {}",
            c.compared - c.below_tier_a + 1,
            c.compared - c.below_tier_a
        );
        assert!(error.contains(&expected), "{error}");
        let mut past = report.clone();
        past.counts.below_tier_a = past.counts.compared + 1;
        let error = past.check_consistent(&page).unwrap_err();
        assert!(error.contains("more flights below tier A"), "{error}");
        let mut dropped = report;
        dropped.sets.pop();
        let error = dropped.check_consistent(&page).unwrap_err();
        assert!(error.contains("the sets are"), "{error}");
    }

    /// Each set holds its flights: an early deployment leaves the second, a flight below tier A
    /// the third, a held-out flight the fourth and only it is in the fifth, and every flight is
    /// in the first. Of the invented ids, `example-flight-6` to `-10` are held out
    /// (`collection_boost`'s tests).
    #[test]
    fn each_set_holds_its_flights() {
        let row = |k: u32, percent: f64, early: bool, below_tier_a: bool| {
            let flight_id = format!("example-flight-{k}");
            Compared {
                held_out: crate::collection_boost::held_out(&flight_id),
                flight_id,
                hpr_percent: percent,
                hpr_guided_percent: percent,
                openrocket_percent: percent,
                hpr_in_openrocket_air_percent: percent,
                hpr_over_openrocket_percent: 0.0,
                early,
                below_tier_a,
            }
        };
        let rows = [
            row(1, 1.0, false, false),
            row(6, 20.0, true, false),
            row(2, -40.0, false, true),
            row(7, 4.0, false, false),
        ];
        assert_eq!(
            rows.iter().map(|r| r.held_out).collect::<Vec<_>>(),
            [false, true, false, true]
        );
        let sets = error_sets(&rows).unwrap();
        let names: Vec<&str> = sets.iter().map(|s| s.name.as_str()).collect();
        assert_eq!(
            names,
            [
                EVERY_FLIGHT,
                WITHOUT_EARLY,
                CATALOG_TIER_A,
                CALIBRATION_HALF,
                HELD_OUT_HALF
            ]
        );
        let means: Vec<f64> = sets.iter().map(|s| s.hpr.mean_percent).collect();
        // (1 + 20 − 40 + 4) / 4, (1 − 40 + 4) / 3, (1 + 20 + 4) / 3, (1 − 40) / 2, (20 + 4) / 2.
        assert_eq!(
            means,
            [
                -3.75,
                round(-35.0 / 3.0, 2),
                round(25.0 / 3.0, 2),
                -19.5,
                12.0
            ]
        );
        assert_eq!(
            sets.iter().map(|s| s.flights).collect::<Vec<_>>(),
            [4, 3, 3, 2, 2]
        );
        // A held-out flight marked as calibration, whatever its flag, stops the report: the
        // calibration half is the scoreboard's threshold across flights (ADR-332 §4).
        let mut mislabeled = rows;
        mislabeled[1].held_out = false;
        let error = error_sets(&mislabeled).unwrap_err();
        assert!(error.starts_with("1 held-out flight fed a fit"), "{error}");
    }

    /// The halves follow the held-out count: a count that disagrees with either half, or exceeds
    /// the flights compared, is caught.
    #[test]
    fn the_halves_follow_the_count() {
        let root = crate::designs::root().unwrap();
        let text = fs::read_to_string(root.join(REPORT_JSON)).unwrap();
        let report: Report = serde_json::from_str(&text).unwrap();
        let page = report.to_markdown();
        report.check_consistent(&page).unwrap();
        let c = &report.counts;
        let halves: Vec<usize> = report.sets[3..].iter().map(|s| s.flights).collect();
        assert_eq!(halves, [c.compared - c.held_out, c.held_out]);
        let mut moved = report.clone();
        moved.counts.held_out += 1;
        let error = moved.check_consistent(&page).unwrap_err();
        assert!(error.contains(CALIBRATION_HALF), "{error}");
        // The held-out set is held to the count itself, not only through the calibration half.
        let mut grown = report.clone();
        grown.sets[4].flights += 1;
        let error = grown.check_consistent(&page).unwrap_err();
        let expected = format!(
            "{HELD_OUT_HALF} holds {} flights, not {}",
            c.held_out + 1,
            c.held_out
        );
        assert!(error.contains(&expected), "{error}");
        let mut past = report;
        past.counts.held_out = past.counts.compared + 1;
        let error = past.check_consistent(&page).unwrap_err();
        assert!(error.contains("more flights held out"), "{error}");
    }

    /// A refusal's words name its cause; words no cause names keep the generic kind, which no
    /// issue tracks; and every cause named has an issue.
    #[test]
    fn refusals_name_their_causes() {
        assert_eq!(
            named_cause(
                "p-3: inconsistent geometry: the freeform fin outline crosses itself",
                FLIGHT_FAILED
            ),
            REPEATED_POINT
        );
        assert_eq!(
            named_cause(
                "no thrust curve for X: no embedded curve",
                "a motor with no curve"
            ),
            NO_CURVE
        );
        assert_eq!(named_cause("something new", FLIGHT_FAILED), FLIGHT_FAILED);
        assert!(!ISSUES.iter().any(|(_, cause, _)| *cause == FLIGHT_FAILED));
        for (_, cause) in HPR_CAUSES {
            assert!(
                ISSUES.iter().any(|(who, c, _)| *who == HPR && *c == cause),
                "{cause}"
            );
        }
    }

    /// Designations match whatever their case, dashes and the manufacturer's prefix.
    #[test]
    fn designations_match_loosely() {
        assert_eq!(
            designation_key("Maker K1000-Xtra"),
            designation_key("K1000XTRA")
        );
        assert_eq!(designation_key("Maker M5000XY"), "m5000xy");
        assert_ne!(designation_key("J300Z"), designation_key("J400Z"));
        assert_eq!(designation_key("H100Z-M"), "h100z");
        assert_eq!(designation_key("J300Z-14A"), "j300z");
        // A total impulse before the class letter, and a note in brackets after it.
        assert_eq!(designation_key("Maker 1200K1000-Xtra-14A"), "k1000xtra");
        assert_eq!(designation_key("K1000Z (the K1000 Z page)"), "k1000z");
        assert_eq!(designation_key("K1000 Long Name (1200K1000-P)"), "k1000");
        assert_eq!(designation_key("a note (1200K1000Z-P)"), "k1000z");
    }
}
