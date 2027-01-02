//! `cargo xtask synthetic [--check]`: flies every synthetic flight (`hpr_forensics::synthetic`,
//! M7.2a, ADR-280) and writes their census to `validation/reports/synthetic-flights.json` and
//! `.md`.
//!
//! The census counts each set's flights by design and by logger, the ranges of eight quantities
//! (apogee, top Mach number and speed, flight time, wind, rail angle, site elevation and the air's
//! offset), and every draw that didn't fly, with its reason. Values are kept to three
//! significant figures, the digits every platform shares, so CI's validate job holds the census on
//! macOS, Windows and Linux. `--check` writes nothing, and fails unless the flights reproduce the
//! committed census.
//!
//! It then holds the flight-log readings to their bounds (M7.2b): every tuning flight is logged by
//! its own logger and again at every rate and step of `held`'s grid, each log is read by
//! `hpr_flightdata::readings`, and each reading given is compared with the flight's truth. The
//! report tallies, for each log and reading, how many were given, the largest share of its bound
//! an error took, and how many were withheld, by reason. The command fails, writing nothing, if
//! any reading's error passes its bound, or any log can't be written.
//!
//! Last, it holds the readings' 90% intervals to ADR-257's test (M7.2e1 to M7.2e3, ADR-308): the
//! calibration set's 2,000 flights fit each interval's shares again, which must equal the
//! library's to three significant figures, and on sets A and B each reading's truths below, inside
//! and above its interval must pass the test while the intervals narrowed, widened and shifted
//! down each fail it. `--intervals` runs only that and prints its section.
//!
//! `--check --sets a,b` does the same work for the sets it names and compares only what they make.
//! The tuning set owns the census's first row and its smoother row, the readings, errors, tops and
//! cards; A and B each own a census row, a smoother row and an interval test; the calibration set
//! owns the fitted shares. What a run makes takes the place of its sections in the committed
//! report, and the result is written out and compared with the committed bytes, so a differing
//! section fails exactly as it does in a full check, and the rest confirms the committed JSON
//! reads and writes back unchanged and renders the committed page. CI's jobs name every set between
//! them, each on all six platforms; a test in this module reads `ci.yml` to hold it so.
//!
//! The flights are flown on every core, each thread taking every `n`th index with a
//! [`Flyer`] of its own; a flight is the same however many came before it on its thread (the
//! module's tests), so the census doesn't depend on the number of threads. A flight that panics
//! is counted as not flown, with the panic's message, rather than lost with its thread.
//!
//! The designs' files are read from `validation/designs/` here: `hpr-forensics` is published
//! and can't hold files outside its own folder.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::panic::{self, AssertUnwindSafe};
use std::path::Path;

use hpr_flightdata::readings::Clip;
use hpr_flightdata::readings::interval::{FloorShares, Shares};
use hpr_flightdata::smoother::{self, GnssTrust, Options};
use hpr_forensics::synthetic::census::{self, Range, Row, SetCensus};
use hpr_forensics::synthetic::designs::{DESIGNS, DesignFiles};
use hpr_forensics::synthetic::held::{self, Errors, Outcome, Quantity, Tally};
use hpr_forensics::synthetic::intervals::{self, FlightSaid};
use hpr_forensics::synthetic::logger::Profile;
use hpr_forensics::synthetic::noise::Transient;
use hpr_forensics::synthetic::smoothed::{self, Checked, SetCheck};
use hpr_forensics::synthetic::{Flyer, Set};
use serde::{Deserialize, Serialize};

pub const USAGE: &str = "  synthetic [--check] [--sets tuning,a,b,calibration]
                           Fly the synthetic flights' three sets (ADR-280) and write their census
                           to validation/reports/synthetic-flights.{json,md}, with the tuning
                           set's flight-log readings held to their bounds, and each log smoothed
                           whole and again written from launch. --check writes
                           nothing and fails unless the flights reproduce the committed census.
                           Either fails if a reading's error passes its bound, or if a reading's
                           90% interval fails ADR-257's test or a probe of it passes.
                           --sets goes with --check: only the sets named are flown, and only their
                           sections of the JSON are compared; the page always is. A set left out
                           isn't checked, so CI names each set on one line per platform.
                           A whole run writes, and a check compares, the slice too.
                           Every form flies in the optimized `report-check` build; another
                           build runs it there (ADR-372). --check --other-platform holds the
                           census as a platform other than macOS, where it is written, may make
                           it: an interval test's counts within one flight and the bands made
                           from them following, a health card's figures within a unit of
                           their last digit (ADR-407), every other number and word exactly.
  synthetic --slice        Fly only the slice, every 21st flight of each set, and hold each to
                           the committed validation/reports/synthetic-flights.slice.json and to
                           the census's per-flight rules; writes nothing.
  synthetic --smoother tuning|a|b|calibration [--count <n>] [--trust-gnss-from-liftoff]
                           [--launch-started]
                           Only the smoother's check on one set's first n flights (all of them
                           by default), printed whole and by logger; writes nothing. The
                           calibration set's flights are drawn as the tuning set's are.
                           --trust-gnss-from-liftoff trusts each GNSS receiver from liftoff (the
                           check's setting made to fail); --launch-started smooths each log as a
                           logger writing only from launch would have written it.
  synthetic --intervals    Only the readings' intervals: fit their shares on the calibration set,
                           test them on sets A and B, print the section; writes nothing.";

/// The set `--smoother` names: the census's three, or the calibration set, whose 2,000 flights
/// are drawn as the tuning set's are, so a tuning cell can be counted again on ten times the
/// flights of its model (#1595).
fn probe_set(name: Option<&str>) -> Result<Set, String> {
    match name {
        Some("tuning") => Ok(Set::Tuning),
        Some("a") => Ok(Set::A),
        Some("b") => Ok(Set::B),
        Some("calibration") => Ok(Set::Calibration),
        other => Err(format!(
            "--smoother takes tuning, a, b or calibration, not {other:?}"
        )),
    }
}

/// Whether this is the census's build. The census is flown, written and checked in one build,
/// `report-check`'s: every crate optimized, the dev profile's debug assertions and overflow checks
/// kept. The dev build reads a flight here and there slightly differently, and on an interval's
/// edge that moves a count: set A's drogue rate read 312 inside its narrowed interval in the dev
/// build and 313 in the optimized one on macOS, both Linux runners and Windows on x86-64 (312 on
/// Windows on ARM; ADR-372, #1602).
fn optimized() -> bool {
    env!("XTASK_OPT_LEVEL") != "0" && cfg!(debug_assertions)
}

/// Set on the command [`in_report_check`] starts, so that a build that still isn't the census's
/// refuses rather than starting itself again.
const STARTED_AGAIN: &str = "XTASK_SYNTHETIC_STARTED_AGAIN";

/// `cargo xtask synthetic` from another build: the same command run again in the `report-check`
/// build ([`optimized`]), from the repository's root, with the same arguments.
fn in_report_check(args: &[String]) -> Result<(), String> {
    if std::env::var_os(STARTED_AGAIN).is_some() {
        return Err(
            "this build isn't the census's, though it was started as `report-check`: the census \
             is flown optimized with debug assertions (ADR-372)"
                .to_owned(),
        );
    }
    let root = crate::designs::root()?;
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    println!(
        "synthetic: the census is flown in the optimized build, so this runs `cargo run --profile \
         report-check -p xtask -- synthetic {}` (ADR-372); its first run builds that profile",
        args.join(" ")
    );
    let status = std::process::Command::new(cargo)
        .env(STARTED_AGAIN, "1")
        .current_dir(&root)
        .args([
            "run",
            "--locked",
            "--quiet",
            "--package",
            "xtask",
            "--profile",
            "report-check",
            "--",
            "synthetic",
        ])
        .args(args)
        .status()
        .map_err(|e| format!("cargo run --profile report-check -p xtask -- synthetic: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("the census in the report-check build: {status}"))
    }
}

/// The report's path under the repository, without its extension.
const REPORT: &str = "validation/reports/synthetic-flights";

/// Every set the command flies: the report's three, and the set the intervals are fitted on.
const EVERY_SET: [Set; 4] = [Set::Tuning, Set::A, Set::B, Set::Calibration];

/// The sets ADR-257's test runs on.
const TEST_SETS: [Set; 2] = [Set::A, Set::B];

/// The report's `about` line.
const ABOUT: &str = "The synthetic flights' census (M7.2a, ADR-280) and the flight-log readings held \
                     to their bounds on the tuning set, with their errors (M7.2b, M7.2c), written by \
                     `cargo xtask synthetic`.";

/// The committed census of every set.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Report {
    /// What it is.
    about: String,
    /// Each set's census, in [`Set::ALL`]'s order.
    sets: Vec<SetCensus>,
    /// The tuning set's flight-log readings against their bounds: each log and reading, in the
    /// order [`held::tally`] gives them, to three significant figures.
    readings: Vec<Tally>,
    /// The tuning set's errors, each reading's over every log, in the order [`held::errors`]
    /// gives them, to three significant figures.
    errors: Vec<Errors>,
    /// The tuning set's top accelerations against their parts' ranges.
    tops: Tops,
    /// The smoother held to each set's truth, in [`Set::ALL`]'s order.
    smoother: Vec<SmootherSet>,
    /// A health card for each logger: its first smoothed flight in the tuning set.
    cards: Vec<Card>,
    /// The readings' 90% intervals: their shares fitted on the calibration set, and ADR-257's
    /// test on the two test sets (M7.2e1 to M7.2e3, ADR-308).
    intervals: Intervals,
}

impl Report {
    /// A report with nothing in it, for a full run to fill.
    fn blank() -> Self {
        Self {
            about: String::new(),
            sets: Vec::new(),
            readings: Vec::new(),
            errors: Vec::new(),
            tops: Tops {
                reaching: 0,
                nearest: None,
                lower: None,
                floors: Floors::default(),
                clipped: Vec::new(),
            },
            smoother: Vec::new(),
            cards: Vec::new(),
            intervals: Intervals {
                calibration_flights: 0,
                calibration_withheld: 0,
                calibration_by_rule: Vec::new(),
                shares: Vec::new(),
                floor_shares: Vec::new(),
                known_air_shares: Vec::new(),
                sets: Vec::new(),
            },
        }
    }

    /// What's wrong with the order of a committed report's per-set sections, which [`Made::onto`]
    /// replaces one by one: a section repeated or out of place is in no set's check otherwise.
    fn order_problem(&self) -> Option<String> {
        let census = self.sets.iter().map(|c| c.set).eq(Set::ALL);
        let smoother = self.smoother.iter().map(|s| s.set).eq(Set::ALL);
        let tests = self.intervals.sets.iter().map(|s| s.set).eq(TEST_SETS);
        (!(census && smoother && tests)).then(|| {
            "the committed census doesn't hold each set's sections once, in order; run \
             `cargo xtask synthetic` and commit what it writes"
                .to_owned()
        })
    }
}

/// What the tuning set alone makes.
struct TuningMade {
    /// The report's `readings`.
    readings: Vec<Tally>,
    /// The report's `errors`.
    errors: Vec<Errors>,
    /// The report's `tops`.
    tops: Tops,
    /// The report's `cards`.
    cards: Vec<Card>,
}

/// What the calibration set alone makes.
struct CalibrationMade {
    /// [`Intervals::calibration_flights`].
    flights: u64,
    /// [`Intervals::calibration_withheld`].
    withheld: u64,
    /// [`Intervals::calibration_by_rule`].
    by_rule: Vec<ByRule>,
    /// [`Intervals::shares`].
    shares: Vec<FittedShares>,
    /// [`Intervals::floor_shares`].
    floor_shares: Vec<FittedFloorShares>,
    /// [`Intervals::known_air_shares`].
    known_air_shares: Vec<BandFittedShares>,
}

/// What a run's sets make, each section belonging to one set.
struct Made {
    /// The tuning set's own sections, if it was flown.
    tuning: Option<TuningMade>,
    /// The census of each set flown.
    census: Vec<SetCensus>,
    /// The smoother's check of each set flown.
    smoother: Vec<SmootherSet>,
    /// The calibration set's own sections, if it was flown.
    calibration: Option<CalibrationMade>,
    /// ADR-257's test on each of A and B flown.
    tests: Vec<IntervalSet>,
}

impl Made {
    /// Puts what was made in `report`, each section in the place of the one its set holds there.
    fn onto(self, report: &mut Report) {
        // Taken apart by name, so that a section added to the report doesn't compile until it has
        // a set: a section no set owned would be compared by no partial check.
        let Report {
            about,
            sets,
            readings,
            errors,
            tops,
            smoother,
            cards,
            intervals:
                Intervals {
                    calibration_flights,
                    calibration_withheld,
                    calibration_by_rule,
                    shares,
                    floor_shares,
                    known_air_shares,
                    sets: tests,
                },
        } = report;
        ABOUT.clone_into(about);
        if let Some(made) = self.tuning {
            *readings = made.readings;
            *errors = made.errors;
            *tops = made.tops;
            *cards = made.cards;
        }
        if let Some(made) = self.calibration {
            *calibration_flights = made.flights;
            *calibration_withheld = made.withheld;
            *calibration_by_rule = made.by_rule;
            *shares = made.shares;
            *floor_shares = made.floor_shares;
            *known_air_shares = made.known_air_shares;
        }
        for made in self.census {
            place(sets, made, |c| c.set);
        }
        for made in self.smoother {
            place(smoother, made, |s| s.set);
        }
        for made in self.tests {
            place(tests, made, |t| t.set);
        }
    }
}

/// Puts `item` where `list` holds its set's section, or last if it holds none.
fn place<T>(list: &mut Vec<T>, item: T, set: impl Fn(&T) -> Set) {
    match list.iter_mut().find(|held| set(held) == set(&item)) {
        Some(held) => *held = item,
        None => list.push(item),
    }
}

/// The sets `--sets` names: at least one, each known, none twice.
fn parse_sets(list: &str) -> Result<Vec<Set>, String> {
    let mut sets = Vec::new();
    for name in list.split(',') {
        let set = EVERY_SET
            .into_iter()
            .find(|set| set.name() == name)
            .ok_or_else(|| {
                format!("--sets takes tuning, a, b and calibration, comma-separated, not `{name}`")
            })?;
        if sets.contains(&set) {
            return Err(format!("--sets names `{name}` twice"));
        }
        sets.push(set);
    }
    Ok(sets)
}

/// The readings' 90% intervals (ADR-257 §1–2, ADR-308).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Intervals {
    /// The calibration set's flights flown.
    calibration_flights: u64,
    /// Its apogees withheld: all from the GNSS-only tracker, whose log gives none.
    calibration_withheld: u64,
    /// What its logs with a barometer withheld by rule.
    calibration_by_rule: Vec<ByRule>,
    /// Each reading's shares, fitted again on the calibration set and as the library holds them.
    shares: Vec<FittedShares>,
    /// Each floored reading's shares, the same way.
    floor_shares: Vec<FittedFloorShares>,
    /// The shares of the readings corrected for the day's air given (#1055, #1061), band by band
    /// of the day's air, the same way.
    known_air_shares: Vec<BandFittedShares>,
    /// ADR-257 §1's test on each test set, in A, B order.
    sets: Vec<IntervalSet>,
}

/// A reading one logger's flights left out of the test for one reason, by the reading's own rule
/// ([`FlightSaid::withheld_by_rule`], [`intervals::Said::StartsInThrust`]), of the flights that logger flew.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct ByRule {
    /// The logger's name.
    logger: String,
    quantity: Quantity,
    /// The reason's code, or [`STARTS_IN_THRUST`].
    reason: String,
    withheld: u64,
    flights: u64,
}

/// Why a top acceleration is read as a floor with no lower end where the file starts in the thrust: no reason a reading is
/// withheld for, so it has a code of its own.
const STARTS_IN_THRUST: &str = "starts_in_the_thrust";

/// What each logger with a barometer left out by rule on `flights`, in [`Profile::ALL`]'s order and then
/// `intervals::STATED`'s.
fn by_rule(flights: &[FlightSaid]) -> Vec<ByRule> {
    let mut rows = Vec::new();
    for profile in Profile::ALL {
        if profile == Profile::GnssTracker {
            continue;
        }
        let flown: Vec<&FlightSaid> = flights
            .iter()
            .filter(|f| f.logger == profile.name())
            .collect();
        for quantity in intervals::STATED {
            let mut reasons = BTreeMap::new();
            for flight in &flown {
                for (q, said) in &flight.said {
                    let reason = match said {
                        _ if *q != quantity => continue,
                        intervals::Said::Withheld(reason)
                            if flight.withheld_by_rule(quantity, *reason) =>
                        {
                            code(reason)
                        }
                        intervals::Said::StartsInThrust => STARTS_IN_THRUST.to_owned(),
                        _ => continue,
                    };
                    *reasons.entry(reason).or_insert(0) += 1;
                }
            }
            rows.extend(reasons.into_iter().map(|(reason, withheld)| ByRule {
                logger: profile.name().to_owned(),
                quantity,
                reason,
                withheld,
                flights: flown.len() as u64,
            }));
        }
    }
    rows
}

/// One reading's shares.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct FittedShares {
    /// The reading.
    quantity: Quantity,
    /// The calibration set's readings that state an interval.
    stated: u64,
    /// Fitted on them, to three significant figures.
    fitted: Shares,
    /// As `hpr_flightdata::readings::interval` holds them.
    library: Shares,
}

/// A corrected reading's shares in one band of the day's air given.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct BandFittedShares {
    quantity: Quantity,
    band: intervals::AirBand,
    stated: u64,
    fitted: Shares,
    library: Shares,
}

/// One floored reading's shares.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct FittedFloorShares {
    /// The reading.
    quantity: Quantity,
    /// The calibration set's floors.
    stated: u64,
    /// Fitted on them, to three significant figures.
    fitted: FloorShares,
    /// As `hpr_flightdata::readings::interval` holds them.
    library: FloorShares,
}

/// Whether a floored reading's test passes and each of its probes does, decided before the bands
/// are rounded.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct FloorPasses {
    /// The test on the lower ends as stated.
    test: bool,
    /// The test on each probe's.
    probes: BTreeMap<intervals::FloorProbe, bool>,
}

/// One test set's checks.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct IntervalSet {
    /// The set.
    set: Set,
    /// Each reading's check, in `intervals::STATED`'s order, its bands and mean error to three
    /// significant figures; whether it holds is decided before.
    checks: Vec<IntervalCheck>,
    /// The checks of the readings corrected for the day's air given, in
    /// `intervals::KNOWN_AIR`'s order: each holds only if each band of the day's air passes too.
    known_air: Vec<IntervalCheck>,
    /// What its logs with a barometer withheld by rule.
    by_rule: Vec<ByRule>,
    /// The same checks on the set's second seed ([`Set::second_seed`]): as many flights again, for
    /// the probes, which are judged on all four together. The counts must allow that each interval
    /// holds at least 90% there ([`Coverage::AtLeast`]; ADR-409's amendment).
    known_air_again: Vec<IntervalCheck>,
}

/// One reading's check on one set.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct IntervalCheck {
    /// Whether the test passes on it and every probe fails; for a reading corrected for the day's
    /// air, whether it holds what it must ([`Coverage`]) whole and in each band, its probes judged on
    /// the sets together.
    holds: bool,
    /// Whether the test passes on each probe's intervals, decided before the bands are rounded; empty
    /// on a second seed.
    probe_passes: BTreeMap<intervals::Probe, bool>,
    /// The same for its floors, where it read any.
    floor_passes: Option<FloorPasses>,
    /// The check.
    check: intervals::Check,
}

/// One set's smoother check (M7.2d), and the same flights with each GNSS receiver trusted from
/// liftoff.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct SmootherSet {
    /// The set.
    set: Set,
    /// The check, to three significant figures.
    check: SetCheck,
    /// The flights whose log has a GNSS track, smoothed again with the receiver trusted from
    /// liftoff (`GnssTrust::FromLiftoff`); the others keep their check.
    gnss_rerun: u64,
    /// Those of them whose track ran away trusted from liftoff, and was withheld as diverged
    /// (`smoother::DIVERGED_SPEED_M_S`, #1590): they leave the cells below, which so count fewer
    /// flights than the check's, and the mutation must fail on the rest.
    gnss_diverged: u64,
    /// The cells with those flights trusted from liftoff, to three significant figures.
    gnss_from_liftoff: Vec<smoothed::Cell>,
    /// The same flights, each log as a logger that writes only from launch would have written it,
    /// so smoothed on an assumed pad (#982): its standard errors and sums to two significant
    /// figures, its counts of logs exact, the rest to three.
    launch_started: SetCheck,
}

impl SmootherSet {
    /// Whether every cell of the trusted-from-liftoff check holds: it shouldn't.
    fn mutation_holds(&self) -> bool {
        self.gnss_from_liftoff.iter().all(|c| c.holds)
    }
}

/// One flight's health card.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Card {
    /// Its logger.
    logger: String,
    /// The flight's index in the tuning set.
    flight: u64,
    /// The card, as `Health::card` writes it.
    card: String,
}

/// The tuning set's top accelerations against the ranges their parts clip at: whether a top
/// read as clipped was one, or a plateau read as flat.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Tops {
    /// How many flights' true tops reach their part's range.
    reaching: u64,
    /// The flight whose true top came nearest its part's range; `None` if no logger has an
    /// accelerometer.
    nearest: Option<Top>,
    /// The flights logged again with their part set to a lower range
    /// ([`held::lower_range_name`]), and how many of their true tops reach it; `None` if no
    /// logger's part has one.
    lower: Option<Lower>,
    /// How many tops were read as floors, by cause.
    floors: Floors,
    /// Each top read as a floor by a clip or a thrust held in part, by flight and log, in the
    /// flights' order. Those sampled too seldom are every flight's at the grid's slowest rate, so they
    /// are counted alone.
    clipped: Vec<Clipped>,
}

/// The flights logged with their part set to a lower range.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Lower {
    /// The log's name.
    log: String,
    /// How many flights were logged so.
    flights: u64,
    /// How many of their true tops reach the lower range.
    reaching: u64,
}

/// How many tops were read as floors, by cause.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
struct Floors {
    /// Clipped at the part's stated range.
    at_range: u64,
    /// Held flat at the top, short of any stated range.
    flat: u64,
    /// A top whose thrust the accelerometer shows no end to before apogee, as where it ends in
    /// the thrust.
    thrust_in_part: u64,
    /// The accelerometer sampled the burn too seldom to be sure of the motor's peak
    /// ([`hpr_flightdata::readings::PEAK_INTERVAL_S`]), and nothing else makes the top a floor.
    /// 0 in a report written before the cause was counted.
    #[serde(default)]
    sampled_too_seldom: u64,
}

/// A tuning flight's true top acceleration against its part's range.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Top {
    /// The flight's index in the tuning set.
    flight: u64,
    /// Its logger's profile.
    profile: String,
    /// The truth's top over the range its part clips at, to three significant figures: 1
    /// reaches it.
    share: f64,
}

/// A top acceleration read as a floor.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Clipped {
    /// The flight's index in the tuning set.
    flight: u64,
    /// Its logger's profile.
    profile: String,
    /// The log it was read from.
    log: String,
    /// Why it is a floor: `range`, `flat`, or `thrust_in_part`.
    cause: String,
}

/// Runs the command.
pub fn run(args: &[String]) -> Result<(), String> {
    let mut check = false;
    let mut only_intervals = false;
    let mut probe: Option<(Set, u64, Options)> = None;
    let mut launch_started = false;
    let mut sets: Option<Vec<Set>> = None;
    let mut only_slice = false;
    let mut other_platform = false;
    let args_list = args;
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--check" => check = true,
            "--intervals" => only_intervals = true,
            "--slice" => only_slice = true,
            "--other-platform" => other_platform = true,
            "--sets" => {
                let list = args.next().ok_or("--sets takes a list of sets")?;
                if sets.replace(parse_sets(list)?).is_some() {
                    return Err("--sets given twice: name every set in one list".to_owned());
                }
            }
            "--smoother" => {
                let set = probe_set(args.next().map(String::as_str))?;
                probe = Some((set, set.count(), Options::default()));
            }
            "--count" => {
                let count = args
                    .next()
                    .and_then(|n| n.parse().ok())
                    .ok_or("--count takes a number")?;
                probe.as_mut().ok_or("--count comes after --smoother")?.1 = count;
            }
            "--trust-gnss-from-liftoff" => {
                probe
                    .as_mut()
                    .ok_or("--trust-gnss-from-liftoff comes after --smoother")?
                    .2
                    .gnss_trust = GnssTrust::FromLiftoff;
            }
            "--launch-started" => launch_started = true,
            other => return Err(format!("unknown argument `{other}`\n\n{USAGE}")),
        }
    }
    if only_slice && args_given(check, only_intervals, &probe, &sets, launch_started) {
        return Err("--slice takes no argument but --other-platform".into());
    }
    if other_platform && !only_slice && !check {
        return Err("--other-platform goes with --slice or --check".into());
    }
    if sets.is_some() && (!check || only_intervals || probe.is_some()) {
        return Err(
            "--sets goes with --check alone: a report can only be written whole, and it takes no \
             --intervals, --smoother or --count"
                .into(),
        );
    }
    // The arguments are read before anything is flown, here or in the optimized build.
    if !optimized() {
        return in_report_check(args_list);
    }
    let root = crate::designs::root()?;
    let files = design_files(&root)?;
    if only_slice {
        let held = if other_platform {
            crate::slice::Held::Words
        } else {
            crate::slice::Held::Exact
        };
        return check_slice(&root, &files, held);
    }
    if only_intervals {
        if check || probe.is_some() {
            return Err(
                "--intervals runs alone: it takes no --check, --smoother or --count".into(),
            );
        }
        let (made, mut broken) = interval_check(&files)?;
        broken.extend(pooled_probe_problems(&made));
        broken.extend(known_air_pooled_problems(&made));
        broken.extend(known_air_above_problems(&made));
        let mut page = String::new();
        intervals_section(&mut page, &made);
        print!("{page}");
        if !broken.is_empty() {
            return Err(format!(
                "the readings' intervals (M7.2e) don't come out as they must:\n{}",
                broken.join("\n")
            ));
        }
        return Ok(());
    }
    if let Some((set, count, options)) = probe {
        let checks: Vec<Checked> = smooth_set(set, count, &files, options, false)?
            .into_iter()
            .map(|(_, check, _, launch)| if launch_started { launch } else { check })
            .collect();
        print!("{}", smoother_table(set, &smoothed::tally(&checks)));
        return Ok(());
    }
    let partial = sets.is_some();
    let flown = sets.unwrap_or_else(|| EVERY_SET.to_vec());
    // A partial check reads the committed report and slice before it flies anything, so a damaged
    // file fails in a moment rather than at the end.
    let (mut report, committed_slice) = if partial {
        let (report, slice) = read_committed(&root)?;
        (report, Some(slice))
    } else {
        (Report::blank(), None)
    };
    let made = fly_sets(&flown, &files)?;
    for set in &made.census {
        println!(
            "{}: {} drawn, {} flown, {} not flown",
            set.set.name(),
            set.drawn,
            set.flown,
            set.not_flown.len()
        );
    }
    made.onto(&mut report);
    let mut pooled = pooled_probe_problems(&report.intervals);
    pooled.extend(known_air_pooled_problems(&report.intervals));
    pooled.extend(known_air_above_problems(&report.intervals));
    if !pooled.is_empty() {
        return Err(format!(
            "the readings' intervals (M7.2e) don't come out as they must:\n{}",
            pooled.join("\n")
        ));
    }
    // The slice's flights of the sets flown, which the whole run holds the committed slice to,
    // and writes.
    let (slice, broken) = make_slice(&flown, &files)?;
    if !broken.is_empty() {
        return Err(format!(
            "the slice's flights break the census's rules:\n{}",
            broken.join("\n")
        ));
    }
    let slice = match committed_slice {
        Some(committed) => slice_onto(committed, slice, &flown),
        None => slice,
    };
    if check {
        println!(
            "{}",
            check_made(&root, &report, &slice, &flown, partial, other_platform)?
        );
        return Ok(());
    }
    let (json, page) = written(&report)?;
    write(&root.join(format!("{REPORT}.json")), &json)?;
    write(&root.join(format!("{REPORT}.md")), &page)?;
    write(&slice_path(&root), &crate::slice::json(&slice)?)?;
    println!("wrote {REPORT}.json, .md and .slice.json");
    Ok(())
}

/// The committed report and its slice under `root`, as a check of some of the sets reads them: a
/// report whose sections are out of order, or one missing, is refused.
fn read_committed(root: &Path) -> Result<(Report, crate::slice::Slice), String> {
    let path = slice_path(root);
    let slice =
        fs::read_to_string(&path).map_err(|error| format!("{}: {error}", path.display()))?;
    let slice: crate::slice::Slice =
        serde_json::from_str(&slice).map_err(|error| format!("{}: {error}", path.display()))?;
    let path = root.join(format!("{REPORT}.json"));
    let report =
        fs::read_to_string(&path).map_err(|error| format!("{}: {error}", path.display()))?;
    let report: Report =
        serde_json::from_str(&report).map_err(|error| format!("{}: {error}", path.display()))?;
    match report.order_problem() {
        Some(problem) => Err(problem),
        None => Ok((report, slice)),
    }
}

/// `report` as its two files hold it: the JSON and the page.
fn written(report: &Report) -> Result<(String, String), String> {
    let json = serde_json::to_string_pretty(report).map_err(|e| e.to_string())? + "\n";
    Ok((json, markdown(report)))
}

/// `--check`'s verdict on `report` and `slice`, what the sets `flown` made in place of their
/// sections of the committed ones: what to say if the committed files under `root` are these, as
/// `other_platform` holds them, and each difference if not. `partial` says that a list of sets was
/// given.
fn check_made(
    root: &Path,
    report: &Report,
    slice: &crate::slice::Slice,
    flown: &[Set],
    partial: bool,
    other_platform: bool,
) -> Result<String, String> {
    let json_path = root.join(format!("{REPORT}.json"));
    let page_path = root.join(format!("{REPORT}.md"));
    let (json, page) = written(report)?;
    let mut problems = Vec::new();
    // The whole check runs in the optimized build, each night on every platform and before a change
    // to what the census is made from merges (ADR-468): the slice's words, its numbers aside
    // (`Held::Words`). The gate's `--slice` holds them exactly.
    problems.extend(crate::slice::compare(
        &slice_path(root),
        slice,
        crate::slice::Held::Words,
    ));
    if other_platform {
        problems.extend(held_off_platform(&json_path, &page_path, &json)?);
    } else {
        for (path, made) in [(&json_path, &json), (&page_path, &page)] {
            match fs::read_to_string(path) {
                Ok(committed) if committed.replace("\r\n", "\n") == *made => {}
                Ok(committed) => problems.push(difference(path, &committed, made)),
                Err(error) => problems.push(format!("{}: {error}", path.display())),
            }
        }
    }
    let names: Vec<&str> = flown.iter().map(|set| set.name()).collect();
    let names = names.join(", ");
    if !problems.is_empty() && other_platform {
        return Err(format!(
            "the synthetic flights don't reproduce the committed census as another platform \
             may (ADR-372, ADR-407). The census is written on macOS, so don't write it here. If \
             this change is meant to move it, run `cargo xtask synthetic` on a Mac and commit \
             what it writes. If not, a count more than one flight off, a card's figure more than \
             a digit off, or any other number moved, is new and needs a look:\n{}",
            problems.join("\n")
        ));
    }
    if !problems.is_empty() {
        return Err(format!(
            "the synthetic flights don't reproduce the committed census; run \
             `cargo xtask synthetic` and commit what it writes:\n{}",
            problems.join("\n")
        ));
    }
    Ok(if other_platform {
        format!(
            "the sets {names} reproduce their sections of {REPORT}.json as another platform may \
             (ADR-372) and of .slice.json in its words, and .md renders from the committed .json"
        )
    } else if partial {
        format!(
            "the sets {names} reproduce their sections of {REPORT}.json and .slice.json, and .md \
             renders from it"
        )
    } else {
        format!("the synthetic flights reproduce {REPORT}.json, .md and .slice.json")
    })
}

/// How far a count of an interval's test made on another platform may stand from the committed
/// one: one flight. The census is written on macOS in the optimized build, and held there byte for
/// byte. Elsewhere a reading on an interval's edge can fall on its other side: set A's drogue
/// rate, under the probe that narrows each interval to 0.8 of its width, read 313 inside on macOS,
/// both Linux runners and Windows on x86-64, and 312 on Windows on ARM (ADR-372, #1602). That night
/// every other number of sets tuning and A agreed on all five platforms, and Windows on ARM, the
/// one platform whose job reached sets B and calibration, agreed on theirs, so every other number
/// is held exactly, but for the band a moved count gives ([`Held`]).
const OTHER_PLATFORM_FLIGHTS: u64 = 1;

/// The counts of an interval's test that may move: the truths below, inside and above it. The
/// readings given are held exactly.
const MOVING_COUNTS: [&str; 3] = ["below", "inside", "above"];

/// How [`apart`] holds a number where it walks.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Held {
    /// Exactly as committed.
    Exact,
    /// In an interval test's `counts`: [`MOVING_COUNTS`] within [`OTHER_PLATFORM_FLIGHTS`].
    Counts,
    /// The band of a count that moved, beside it under the count's own name: its ends are that
    /// count's 99.9% Clopper–Pearson band, made by the same code from the count this platform
    /// made, which macOS holds exactly; they move with the count.
    Band,
    /// An error's least or most ([`EXTREMES`]): within one unit of its third figure, the last it is
    /// rounded to.
    Digit,
}

/// The fields of one cell of the smoother's census that hold counts of flights, and the two that are
/// made from them: the share covered and the misses' lowest likely share. A cell is an object with
/// all four and its `flights`. Linux read one flight more below set B's top speed than macOS when the
/// fins' force came to follow its curve through the stall: 64 of 749 against 63 (ADR-494).
const CELL_COUNTS: [&str; 2] = ["below", "above"];
const CELL_SHARES: [&str; 2] = ["coverage", "lowest_miss_share"];

/// The ends of a reading's errors. Each is one flight's error, rounded to three figures, so one that
/// stands at a figure's edge can round to either side of it: the drogue rate's least error printed
/// −1.62 m/s on macOS and −1.61 on Linux (ADR-494).
const EXTREMES: [&str; 2] = ["least_error", "most_error"];

/// Whether an object of the census is a cell of the smoother's ([`CELL_COUNTS`]).
fn is_cell(object: &serde_json::Map<String, serde_json::Value>) -> bool {
    let mut fields = CELL_COUNTS.iter().chain(&CELL_SHARES).chain(&["flights"]);
    fields.all(|key| object.contains_key(*key))
}

/// Whether two figures rounded to three figures stand one unit of the third apart at most. Across a
/// power of ten the unit is the finer figure's.
fn within_a_third_figure(a: f64, b: f64) -> bool {
    let size = a.abs().min(b.abs());
    size > 0.0 && (a - b).abs() <= 1.000_001 * 10_f64.powi(size.log10().floor() as i32 - 2)
}

/// The census made on another platform, `made` (the report's JSON), held to the committed one as
/// [`apart`] holds it: every field, length and word as committed. The committed page must render
/// from the committed JSON. What doesn't hold, a line each.
fn held_off_platform(
    json_path: &Path,
    page_path: &Path,
    made: &str,
) -> Result<Vec<String>, String> {
    let committed =
        fs::read_to_string(json_path).map_err(|e| format!("{}: {e}", json_path.display()))?;
    let report: Report =
        serde_json::from_str(&committed).map_err(|e| format!("{}: {e}", json_path.display()))?;
    let committed: serde_json::Value =
        serde_json::from_str(&committed).map_err(|e| format!("{}: {e}", json_path.display()))?;
    let made: serde_json::Value = serde_json::from_str(made).map_err(|e| e.to_string())?;
    let mut broken = Vec::new();
    let differing = apart("", &committed, &made, Held::Exact, &mut broken);
    println!("synthetic: {differing} numbers differ from the committed census (ADR-372)");
    match fs::read_to_string(page_path) {
        Ok(text) if text.replace("\r\n", "\n") == markdown(&report) => {}
        Ok(_) => broken.push(format!(
            "{} isn't what {} renders",
            page_path.display(),
            json_path.display()
        )),
        Err(e) => broken.push(format!("{}: {e}", page_path.display())),
    }
    Ok(broken)
}

/// The numbers where `made` differs from `committed`, walking both from `at`, held as `held` says;
/// each difference it doesn't allow, and any other, goes onto `broken`. An object with `counts`
/// holds them as [`Held::Counts`], and the band named for a count that differs as [`Held::Band`].
fn apart(
    at: &str,
    committed: &serde_json::Value,
    made: &serde_json::Value,
    held: Held,
    broken: &mut Vec<String>,
) -> u64 {
    use serde_json::Value;
    match (committed, made) {
        (Value::Object(a), Value::Object(b)) => {
            if a.len() != b.len() {
                broken.push(format!("{at}: its fields differ"));
            }
            // The counts whose own band may move with them.
            let moved = |key: &str| {
                MOVING_COUNTS.contains(&key)
                    && matches!(
                        (a.get("counts"), b.get("counts")),
                        (Some(Value::Object(x)), Some(Value::Object(y))) if x.get(key) != y.get(key)
                    )
            };
            // In a cell of the smoother's the counts may move by a flight, and the shares with them.
            let cell = held == Held::Exact && is_cell(a);
            let cell_moved = cell && CELL_COUNTS.iter().any(|key| a.get(*key) != b.get(*key));
            a.iter()
                .map(|(key, value)| {
                    let inner = match (held, key.as_str()) {
                        (_, key) if cell && CELL_COUNTS.contains(&key) => Held::Counts,
                        (_, key) if cell_moved && CELL_SHARES.contains(&key) => Held::Band,
                        (Held::Exact, key) if EXTREMES.contains(&key) => Held::Digit,
                        (Held::Exact, "counts") if value.is_object() => Held::Counts,
                        (Held::Exact, _) if moved(key) && is_band(value) => Held::Band,
                        (Held::Counts, _) if !MOVING_COUNTS.contains(&key.as_str()) => Held::Exact,
                        (Held::Band, _) => Held::Band,
                        (Held::Counts, _) => Held::Counts,
                        _ => Held::Exact,
                    };
                    match b.get(key) {
                        Some(other) => apart(&format!("{at}/{key}"), value, other, inner, broken),
                        None => {
                            broken.push(format!("{at}/{key}: not made"));
                            0
                        }
                    }
                })
                .sum()
        }
        (Value::Array(a), Value::Array(b)) => {
            if a.len() != b.len() {
                broken.push(format!("{at}: its length differs"));
            }
            a.iter()
                .zip(b)
                .enumerate()
                .map(|(k, (value, other))| {
                    // A moved cell's pair of shares moves with it; no other list does.
                    let inner = if held == Held::Band {
                        held
                    } else {
                        Held::Exact
                    };
                    apart(&format!("{at}/{k}"), value, other, inner, broken)
                })
                .sum()
        }
        (Value::Number(a), Value::Number(b)) if a != b => {
            let within = match held {
                Held::Exact => false,
                Held::Counts => matches!(
                    (a.as_u64(), b.as_u64()),
                    (Some(a), Some(b)) if a.abs_diff(b) <= OTHER_PLATFORM_FLIGHTS
                ),
                Held::Band => a.is_f64() && b.is_f64(),
                Held::Digit => matches!(
                    (a.as_f64(), b.as_f64()),
                    (Some(a), Some(b)) if within_a_third_figure(a, b)
                ),
            };
            if !within {
                broken.push(format!("{at}: {a} committed, {b} made"));
            }
            1
        }
        (Value::String(a), Value::String(b)) if a != b => {
            // A health card is one flight's, and another platform's flight is not the Mac's
            // (ADR-407): its words are held, its figures to a unit of their last digit.
            let card = at.starts_with("/cards/") && at.ends_with("/card");
            match card.then(|| card_within_a_digit(a, b)).flatten() {
                Some(moved) => {
                    if moved > 0 {
                        println!("synthetic: {at}: {moved} figure(s) a digit off (ADR-407): {b:?}");
                    }
                    u64::try_from(moved).unwrap_or(u64::MAX)
                }
                None => {
                    broken.push(format!("{at}: {a:?} committed, {b:?} made"));
                    0
                }
            }
        }
        _ if committed != made => {
            broken.push(format!("{at}: not as committed"));
            0
        }
        _ => 0,
    }
}

/// Whether another platform's health card, `made`, holds to the committed one, `committed`: the
/// same words, spaces and signs, and the same figures in the same places, each within one unit of
/// its last printed digit (ADR-407). `Some` with how many figures differ if it holds, `None` if
/// not. A card prints one flight's figures, and the platforms' flights differ: on 2026-12-06 Linux
/// printed the tuning set's PerfectFlite card's mean NIS 0.707 and largest test ratio 0.676 against
/// the committed 0.708 and 0.677. A figure one unit off is that; two units off is not. The unit is
/// the finer of the two figures' last digits, so 0.999 against 1.00 is one unit off and 1.00
/// against 0.991 is nine.
fn card_within_a_digit(committed: &str, made: &str) -> Option<usize> {
    /// The text with each figure taken out, and the figures with their last digit's unit.
    fn split(text: &str) -> (String, Vec<(f64, f64)>) {
        let chars: Vec<char> = text.chars().collect();
        let digit = |at: usize| chars.get(at).is_some_and(char::is_ascii_digit);
        let (mut words, mut figures) = (String::new(), Vec::new());
        let mut at = 0;
        while at < chars.len() {
            if !digit(at) {
                words.push(chars[at]);
                at += 1;
                continue;
            }
            let from = at;
            while digit(at) || (chars.get(at) == Some(&'.') && digit(at + 1)) {
                at += 1;
            }
            let figure: String = chars[from..at].iter().collect();
            let decimals = figure.split_once('.').map_or(0, |(_, d)| d.len());
            let unit = 10f64.powi(-i32::try_from(decimals).unwrap_or(i32::MAX));
            words.push('#');
            figures.push((figure.parse().unwrap_or(f64::NAN), unit));
        }
        (words, figures)
    }
    let (a, b) = (split(committed), split(made));
    // Each figure leaves a `#` in the words, so the same words hold the same number of figures.
    let held = a.0 == b.0
        && a.1.iter().zip(&b.1).all(|(&(x, ux), &(y, uy))| {
            // A hair over the unit, so a unit's difference made in binary still counts as one.
            (x - y).abs() <= ux.min(uy) * (1.0 + 1e-9)
        });
    // A figure printed to another digit counts as moved too.
    held.then(|| a.1.iter().zip(&b.1).filter(|(x, y)| x != y).count())
}

/// Whether `value` is a band: an object of its two ends, `low` and `high`, both figures.
fn is_band(value: &serde_json::Value) -> bool {
    value.as_object().is_some_and(|band| {
        band.len() == 2
            && ["low", "high"]
                .iter()
                .all(|end| band.get(*end).is_some_and(serde_json::Value::is_f64))
    })
}

/// Whether any argument but `--slice` was given.
fn args_given(
    check: bool,
    only_intervals: bool,
    probe: &Option<(Set, u64, Options)>,
    sets: &Option<Vec<Set>>,
    launch_started: bool,
) -> bool {
    check || only_intervals || probe.is_some() || sets.is_some() || launch_started
}

/// Flies `flown`, holding each set's readings, smoother and intervals to what they must do.
fn fly_sets(flown: &[Set], files: &DesignFiles) -> Result<Made, String> {
    let mut tuning = None;
    if flown.contains(&Set::Tuning) {
        let (flights, each) = read_logs(Set::Tuning.count(), files)?;
        let tallies = held::tally(&flights);
        let missed = misses(&tallies);
        if !missed.is_empty() {
            return Err(format!(
                "a reading's error passes its bound on the tuning set:\n{}",
                missed.join("\n")
            ));
        }
        let lost = lost_to_a_transient(&tallies);
        if !lost.is_empty() {
            return Err(format!(
                "an apogee is withheld on the tuning set where a transient costs none:\n{}",
                lost.join("\n")
            ));
        }
        tuning = Some(TuningMade {
            readings: tallies.iter().map(rounded).collect(),
            errors: held::errors(&flights).iter().map(rounded_errors).collect(),
            tops: tops(&flights, &each),
            cards: Vec::new(),
        });
    }
    let mut smoother = Vec::new();
    for set in Set::ALL {
        if !flown.contains(&set) {
            continue;
        }
        let (made, set_cards) = smoother_set(set, files)?;
        println!(
            "{}: smoother {}, {} flights; trusting GNSS from liftoff {}",
            set.name(),
            if made.check.holds() { "holds" } else { "fails" },
            made.check.flights,
            if made.mutation_holds() {
                "holds"
            } else {
                "fails"
            }
        );
        if let (Set::Tuning, Some(tuning)) = (set, &mut tuning) {
            tuning.cards = set_cards;
        }
        smoother.push(made);
    }
    let broken: Vec<String> = smoother
        .iter()
        .flat_map(|s| {
            let fails = (!s.check.holds()).then(|| format!("{}: the smoother fails", s.set.name()));
            // A log withheld for any reason but having no barometer leaves every cell, its
            // misses with it, and so does a flight that wasn't flown: either fails the check.
            let lost = (s.check.lost() > 0).then(|| {
                format!(
                    "{}: {} logs withheld with a barometer ({:?})",
                    s.set.name(),
                    s.check.lost(),
                    s.check.withheld
                )
            });
            let unflown = (s.check.flights != s.set.count()).then(|| {
                format!(
                    "{}: {} of {} flights smoothed or withheld; the rest weren't flown",
                    s.set.name(),
                    s.check.flights,
                    s.set.count()
                )
            });
            // A step the pass back couldn't solve is a filter that lost the track.
            let unsmoothed = (s.check.health.unsmoothed_steps > 0).then(|| {
                format!(
                    "{}: {} steps the pass back couldn't smooth",
                    s.set.name(),
                    s.check.health.unsmoothed_steps
                )
            });
            // The tuning set's 200 flights are too few for a band at 99.9% to show the mutation's
            // misses; the two evaluation sets of 1,000 must.
            let mutation = (s.set != Set::Tuning && s.mutation_holds())
                .then(|| format!("{}: trusting GNSS from liftoff holds", s.set.name()));
            let launch = launch_failures(s);
            fails
                .into_iter()
                .chain(launch)
                .chain(lost)
                .chain(unflown)
                .chain(unsmoothed)
                .chain(mutation)
        })
        .collect();
    if !broken.is_empty() {
        return Err(format!(
            "the smoother's check (M7.2d) doesn't come out as it must:\n{}",
            broken.join("\n")
        ));
    }
    let mut calibration = None;
    let mut tests = Vec::new();
    let mut broken = Vec::new();
    if flown.contains(&Set::Calibration) {
        let (made, problems) = calibration_check(files)?;
        calibration = Some(made);
        broken.extend(problems);
    }
    for set in TEST_SETS {
        if flown.contains(&set) {
            let (made, problems) = test_check(set, files)?;
            tests.push(made);
            broken.extend(problems);
        }
    }
    if !broken.is_empty() {
        return Err(format!(
            "the readings' intervals (M7.2e) don't come out as they must:\n{}",
            broken.join("\n")
        ));
    }
    let census = Set::ALL
        .iter()
        .filter(|set| flown.contains(set))
        .map(|&set| fly(set, set.count(), files))
        .collect();
    Ok(Made {
        tuning,
        census,
        smoother,
        calibration,
        tests,
    })
}

/// The designs' files under `root`, in [`DESIGNS`]' order.
pub(crate) fn design_files(root: &Path) -> Result<DesignFiles, String> {
    let files = DESIGNS
        .iter()
        .map(|design| {
            let path = root
                .join("validation/designs")
                .join(format!("{}.json", design.name));
            fs::read_to_string(&path).map_err(|error| format!("{}: {error}", path.display()))
        })
        .collect::<Result<Vec<_>, _>>()?;
    DesignFiles::new(files).map_err(|error| error.to_string())
}

/// Flies the first `count` flights of `set` on every core and takes their census.
fn fly(set: Set, count: u64, files: &DesignFiles) -> SetCensus {
    let threads = std::thread::available_parallelism()
        .map_or(1, usize::from)
        .min(16) as u64;
    let mut rows: Vec<Option<Result<Row, String>>> = vec![None; count as usize];
    std::thread::scope(|scope| {
        let handles: Vec<_> = (0..threads)
            .map(|start| {
                let files = files.clone();
                scope.spawn(move || {
                    let mut flyer = Flyer::new(files.clone());
                    let mut done = Vec::new();
                    for index in (start..count).step_by(threads as usize) {
                        let row = panic::catch_unwind(AssertUnwindSafe(|| {
                            census::row(&mut flyer, set, index)
                        }))
                        .unwrap_or_else(|payload| {
                            // A panic may leave the flyer's cache half-built: start a new one.
                            flyer = Flyer::new(files.clone());
                            Err(format!("it panicked: {}", panic_message(&*payload)))
                        });
                        done.push((index, row));
                    }
                    done
                })
            })
            .collect();
        for handle in handles {
            match handle.join() {
                Ok(done) => {
                    for (index, row) in done {
                        rows[index as usize] = Some(row);
                    }
                }
                Err(_) => {
                    // A thread that panicked leaves its flights unfilled; they are counted as not
                    // flown below rather than lost.
                }
            }
        }
    });
    let rows: Vec<Result<Row, String>> = rows
        .into_iter()
        .map(|row| row.unwrap_or_else(|| Err("its thread panicked".to_owned())))
        .collect();
    census::from_rows(set, &rows)
}

/// One flight's index, its check, and with `mutate` and a GNSS track, its check with the
/// receiver trusted from liftoff.
type Smoothed = (u64, Checked, Option<Checked>, Checked);

/// Smooths the first `count` flights of `set` on every core and checks each against its truth,
/// in the flights' order; a flight that doesn't fly is left out, as the census counts it. With
/// `mutate`, each log with a GNSS track the smoother takes is smoothed again with the receiver
/// trusted from liftoff. Each log is smoothed again as a logger that writes only from launch would
/// have written it (`smoothed::launch_started`). A flight whose smoothing panics is an error, not a flight left out: a
/// check over the rest would hold on fewer flights than it says.
fn smooth_set(
    set: Set,
    count: u64,
    files: &DesignFiles,
    options: Options,
    mutate: bool,
) -> Result<Vec<Smoothed>, String> {
    let threads = std::thread::available_parallelism()
        .map_or(1, usize::from)
        .min(16) as u64;
    let mut checks: Vec<Option<Smoothed>> = vec![None; count as usize];
    let mut panicked: Vec<String> = Vec::new();
    std::thread::scope(|scope| {
        let handles: Vec<_> = (0..threads)
            .map(|start| {
                let files = files.clone();
                scope.spawn(move || {
                    let mut flyer = Flyer::new(files);
                    let mut done = Vec::new();
                    for index in (start..count).step_by(threads as usize) {
                        let Ok(flight) = flyer.flight(set, index) else {
                            continue;
                        };
                        let smoothed = panic::catch_unwind(AssertUnwindSafe(|| {
                            let check = smoothed::check(&flight, options);
                            let mutated = (mutate && check.has_gnss && check.withheld.is_none())
                                .then(|| {
                                    let trusted = Options {
                                        gnss_trust: GnssTrust::FromLiftoff,
                                    };
                                    smoothed::check(&flight, trusted)
                                });
                            let written = smoothed::launch_started(&flight);
                            let launch = smoothed::check_log(&flight, &written, Options::default());
                            (index, check, mutated, launch)
                        }))
                        .map_err(|payload| {
                            format!(
                                "{} flight {index}: the smoother panicked: {}",
                                set.name(),
                                panic_message(&*payload)
                            )
                        });
                        done.push((index, smoothed));
                    }
                    done
                })
            })
            .collect();
        for handle in handles {
            match handle.join() {
                Ok(done) => {
                    for (index, smoothed) in done {
                        match smoothed {
                            Ok(check) => checks[index as usize] = Some(check),
                            Err(message) => panicked.push(message),
                        }
                    }
                }
                Err(payload) => panicked.push(format!(
                    "{}: a smoothing thread panicked: {}",
                    set.name(),
                    panic_message(&*payload)
                )),
            }
        }
    });
    if panicked.is_empty() {
        Ok(checks.into_iter().flatten().collect())
    } else {
        Err(panicked.join("\n"))
    }
}

/// What keeps a set's logs written from launch from holding: a cell, overall or for a logger, a log
/// withheld with a barometer, or one smoothed on a pad it wasn't told to assume.
fn launch_failures(s: &SmootherSet) -> Vec<String> {
    let check = &s.launch_started;
    let name = s.set.name();
    let mut broken: Vec<String> = check
        .cells
        .iter()
        .map(|c| ("every logger", c))
        .chain(
            check
                .by_logger
                .iter()
                .flat_map(|(logger, cells)| cells.iter().map(move |c| (logger.as_str(), c))),
        )
        .filter(|(_, c)| !c.holds)
        .map(|(logger, c)| {
            format!(
                "{name}, written from launch, {logger}: {} {} fails",
                c.moment.name(),
                c.state.name()
            )
        })
        .collect();
    if check.lost() > 0 {
        broken.push(format!(
            "{name}, written from launch: {} logs withheld with a barometer ({:?})",
            check.lost(),
            check.withheld
        ));
    }
    if check.health.assumed_pad != check.health.logs {
        broken.push(format!(
            "{name}, written from launch: {} of {} smoothed logs on an assumed pad",
            check.health.assumed_pad, check.health.logs
        ));
    }
    if check.health.unsmoothed_steps > 0 {
        broken.push(format!(
            "{name}, written from launch: {} steps the pass back couldn't smooth",
            check.health.unsmoothed_steps
        ));
    }
    // Withheld for having no barometer goes uncounted by `lost`, so a cut that lost a logger's
    // barometer would take its cells away: the whole logs' count is the most it may be.
    if check.withheld != s.check.withheld || check.flights != s.check.flights {
        broken.push(format!(
            "{name}, written from launch: {} logs withheld {:?}, where {} whole logs were {:?}",
            check.flights, check.withheld, s.check.flights, s.check.withheld
        ));
    }
    broken
}

/// A set's smoother check and its trusted-from-liftoff mutation for the report, with a health
/// card for each logger's first smoothed flight.
fn smoother_set(set: Set, files: &DesignFiles) -> Result<(SmootherSet, Vec<Card>), String> {
    let all = smooth_set(set, set.count(), files, Options::default(), true)?;
    let mut cards = Vec::new();
    for profile in Profile::ALL {
        if let Some((index, health)) = all.iter().find_map(|(index, check, _, _)| {
            (check.profile == profile)
                .then_some(check.health.as_ref())
                .flatten()
                .map(|h| (*index, h))
        }) {
            cards.push(Card {
                logger: profile.name().to_owned(),
                flight: index,
                card: health.card(),
            });
        }
    }
    let gnss_rerun = all.iter().filter(|(_, _, m, _)| m.is_some()).count() as u64;
    let checks: Vec<Checked> = all.iter().map(|(_, c, _, _)| c.clone()).collect();
    let launches: Vec<Checked> = all.iter().map(|(_, _, _, l)| l.clone()).collect();
    let mutated: Vec<Checked> = all
        .into_iter()
        .map(|(_, check, mutated, _)| mutated.unwrap_or(check))
        .collect();
    let mut check = smoothed::tally(&checks);
    round_health(&mut check.health);
    round_cells(&mut check.cells);
    for cells in check.by_logger.values_mut() {
        round_cells(cells);
    }
    let trusted = smoothed::tally(&mutated);
    // The check's own flights lose none to divergence (`SetCheck::lost` fails the census on
    // one), so every diverged log here is the mutation's.
    let gnss_diverged = trusted
        .withheld
        .get(&format!("{:?}", smoother::Reason::Diverged))
        .copied()
        .unwrap_or(0);
    let mut gnss_from_liftoff = trusted.cells;
    round_cells(&mut gnss_from_liftoff);
    let mut launch_started = smoothed::tally(&launches);
    round_launch_health(&mut launch_started.health);
    round_launch_cells(&mut launch_started.cells);
    for cells in launch_started.by_logger.values_mut() {
        round_launch_cells(cells);
    }
    Ok((
        SmootherSet {
            set,
            check,
            gnss_rerun,
            gnss_diverged,
            gnss_from_liftoff,
            launch_started,
        },
        cards,
    ))
}

/// What each flight of `set`'s own log says of the readings that state an interval, on every
/// core, in the flights' order. A draw that doesn't fly, or a reading that panics, is an error:
/// the shares and the test would hold on fewer flights than they say.
fn say_set(set: Set, files: &DesignFiles) -> Result<Vec<FlightSaid>, String> {
    let threads = std::thread::available_parallelism()
        .map_or(1, usize::from)
        .min(16) as u64;
    let count = set.count();
    let mut said: Vec<Option<FlightSaid>> = vec![None; count as usize];
    let mut problems: Vec<String> = Vec::new();
    std::thread::scope(|scope| {
        let handles: Vec<_> = (0..threads)
            .map(|start| {
                let files = files.clone();
                scope.spawn(move || {
                    let mut flyer = Flyer::new(files.clone());
                    let mut done = Vec::new();
                    for index in (start..count).step_by(threads as usize) {
                        let flown = panic::catch_unwind(AssertUnwindSafe(|| {
                            flyer
                                .flight(set, index)
                                .and_then(|flight| intervals::said(set.seed(), index, &flight))
                                .map_err(|e| e.to_string())
                        }))
                        .unwrap_or_else(|payload| {
                            flyer = Flyer::new(files.clone());
                            Err(format!("it panicked: {}", panic_message(&*payload)))
                        })
                        .map_err(|e| format!("{} flight {index}: {e}", set.name()));
                        done.push((index, flown));
                    }
                    done
                })
            })
            .collect();
        for handle in handles {
            match handle.join() {
                Ok(done) => {
                    for (index, flown) in done {
                        match flown {
                            Ok(flight) => said[index as usize] = Some(flight),
                            Err(message) => problems.push(message),
                        }
                    }
                }
                Err(payload) => problems.push(format!(
                    "{}: a reading thread panicked: {}",
                    set.name(),
                    panic_message(&*payload)
                )),
            }
        }
    });
    if !problems.is_empty() {
        problems.sort();
        return Err(problems.join("\n"));
    }
    said.into_iter()
        .enumerate()
        .map(|(index, s)| s.ok_or_else(|| format!("{} flight {index} wasn't read", set.name())))
        .collect()
}

/// What leaves `flights` of `set` without failing the test: a reading withheld from a log with a
/// barometer, other than by its own rule ([`FlightSaid::withheld_by_rule`]), or read with no
/// interval. Either would take its misses out of the counts.
fn dropped(set: Set, flights: &[FlightSaid]) -> Vec<String> {
    let mut problems = Vec::new();
    for flight in flights {
        for (quantity, said) in &flight.said {
            let problem = match said {
                intervals::Said::Withheld(reason)
                    if flight.logger != Profile::GnssTracker.name()
                        && !flight.withheld_by_rule(*quantity, *reason) =>
                {
                    Some(format!("withheld ({reason:?})"))
                }
                intervals::Said::Unstated => Some("read with no interval".to_owned()),
                _ => None,
            };
            if let Some(problem) = problem {
                problems.push(format!(
                    "{} flight {} ({}): {} {problem}",
                    set.name(),
                    flight.index,
                    flight.logger,
                    quantity.name()
                ));
            }
        }
    }
    problems.extend(landings_lost(set, flights));
    problems
}

/// The most flights of one logger, in 100, whose landing may be withheld by rule
/// ([`intervals::withheld_by_rule`]). Every file of the sets ends on the ground, so the rule should meet few.
const LANDINGS_LOST_PER_100: usize = 1;

/// Which loggers' files that start in the climb lose their landing to the rule more often than
/// [`LANDINGS_LOST_PER_100`]. A reader that saw none of them would otherwise pass as following it.
fn landings_lost(set: Set, flights: &[FlightSaid]) -> Vec<String> {
    let mut flown: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
    for flight in flights {
        for (quantity, said) in &flight.said {
            if *quantity != Quantity::Landing {
                continue;
            }
            let (lost, of) = flown.entry(flight.logger).or_default();
            *of += 1;
            if let intervals::Said::Withheld(reason) = said {
                *lost += usize::from(flight.withheld_by_rule(*quantity, *reason));
            }
        }
    }
    flown
        .into_iter()
        .filter(|(_, (lost, of))| lost * 100 > of * LANDINGS_LOST_PER_100)
        .map(|(logger, (lost, of))| {
            format!(
                "{}: {lost} of {of} {logger} flights lose their landing by rule, over {LANDINGS_LOST_PER_100} in 100",
                set.name()
            )
        })
        .collect()
}

/// The readings' intervals: their shares fitted on the calibration set, then ADR-257's test on
/// sets A and B, with what doesn't come out as it must.
fn interval_check(files: &DesignFiles) -> Result<(Intervals, Vec<String>), String> {
    let (calibration, mut broken) = calibration_check(files)?;
    let mut sets = Vec::new();
    for set in TEST_SETS {
        let (made, problems) = test_check(set, files)?;
        sets.push(made);
        broken.extend(problems);
    }
    Ok((
        Intervals {
            calibration_flights: calibration.flights,
            calibration_withheld: calibration.withheld,
            calibration_by_rule: calibration.by_rule,
            shares: calibration.shares,
            floor_shares: calibration.floor_shares,
            known_air_shares: calibration.known_air_shares,
            sets,
        },
        broken,
    ))
}

/// The intervals' shares fitted on the calibration set, with what doesn't come out as it must.
fn calibration_check(files: &DesignFiles) -> Result<(CalibrationMade, Vec<String>), String> {
    let calibration = say_set(Set::Calibration, files)?;
    let mut broken = dropped(Set::Calibration, &calibration);
    let calibration_withheld = calibration
        .iter()
        .flat_map(|f| &f.said)
        .filter(|(q, said)| {
            *q == Quantity::ApogeeHeight && matches!(said, intervals::Said::Withheld(_))
        })
        .count() as u64;
    let mut shares = Vec::new();
    for quantity in intervals::STATED {
        let library = intervals::shares(quantity)
            .ok_or_else(|| format!("{} states no shares", quantity.name()))?;
        let stated = calibration
            .iter()
            .filter(|f| intervals::fitted_on(quantity, f.logger))
            .flat_map(|f| &f.said)
            .filter(|(q, said)| *q == quantity && matches!(said, intervals::Said::Stated(_)))
            .count() as u64;
        let fitted = intervals::fitted(quantity, &calibration)
            .ok_or_else(|| format!("{}'s shares can't be fitted", quantity.name()))?;
        let fitted = Shares {
            low: intervals::three_figures(fitted.low),
            high: intervals::three_figures(fitted.high),
        };
        if fitted != library {
            broken.push(format!(
                "{}: the calibration set fits shares {} and {}, the library holds {} and {}",
                quantity.name(),
                fitted.low,
                fitted.high,
                library.low,
                library.high
            ));
        }
        shares.push(FittedShares {
            quantity,
            stated,
            fitted,
            library,
        });
    }
    let mut floor_shares = Vec::new();
    for quantity in intervals::FLOORED {
        let library = intervals::floor_shares(quantity)
            .ok_or_else(|| format!("{}'s floors state no shares", quantity.name()))?;
        let stated = calibration
            .iter()
            .flat_map(|f| &f.said)
            .filter(|(q, said)| *q == quantity && matches!(said, intervals::Said::Floor(_)))
            .count() as u64;
        let fitted = intervals::fitted_floor(quantity, &calibration)
            .ok_or_else(|| format!("{}'s floor shares can't be fitted", quantity.name()))?;
        let fitted = FloorShares {
            high: intervals::three_figures(fitted.high),
            median: intervals::three_figures(fitted.median),
        };
        if fitted != library {
            broken.push(format!(
                "{}: the calibration set fits floor shares {} and {}, the library holds {} and {}",
                quantity.name(),
                fitted.high,
                fitted.median,
                library.high,
                library.median
            ));
        }
        floor_shares.push(FittedFloorShares {
            quantity,
            stated,
            fitted,
            library,
        });
    }
    let known: Vec<FlightSaid> = calibration.iter().map(FlightSaid::with_known_air).collect();
    broken.extend(dropped(Set::Calibration, &known));
    let mut known_air_shares = Vec::new();
    for quantity in intervals::KNOWN_AIR {
        let library = intervals::known_air_shares(quantity)
            .ok_or_else(|| format!("{} states no shares for the day's air", quantity.name()))?;
        for (band, library) in [
            (intervals::AirBand::Cold, library.cold),
            (intervals::AirBand::Middle, library.middle),
            (intervals::AirBand::Warm, library.warm),
        ] {
            let stated = known
                .iter()
                .filter(|f| intervals::AirBand::of(f.day_offset_k) == band)
                .flat_map(|f| &f.said)
                .filter(|(q, said)| *q == quantity && matches!(said, intervals::Said::Stated(_)))
                .count() as u64;
            let fitted = intervals::fitted_in_band(quantity, band, &known).ok_or_else(|| {
                format!(
                    "{}'s shares for the day's air can't be fitted on days {}",
                    quantity.name(),
                    band.name()
                )
            })?;
            let fitted = Shares {
                low: intervals::three_figures(fitted.low),
                high: intervals::three_figures(fitted.high),
            };
            if fitted != library {
                broken.push(format!(
                    "{} with the day's air, days {}: the calibration set fits shares {} and {}, \
                     the library holds {} and {}",
                    quantity.name(),
                    band.name(),
                    fitted.low,
                    fitted.high,
                    library.low,
                    library.high
                ));
            }
            known_air_shares.push(BandFittedShares {
                quantity,
                band,
                stated,
                fitted,
                library,
            });
        }
    }
    Ok((
        CalibrationMade {
            flights: calibration.len() as u64,
            withheld: calibration_withheld,
            by_rule: by_rule(&calibration),
            shares,
            floor_shares,
            known_air_shares,
        },
        broken,
    ))
}

/// ADR-257's test of the readings' intervals on `set`, with what doesn't come out as it must.
fn test_check(set: Set, files: &DesignFiles) -> Result<(IntervalSet, Vec<String>), String> {
    let flights = say_set(set, files)?;
    let mut broken = dropped(set, &flights);
    let checks = intervals::STATED
        .iter()
        .map(|&quantity| {
            let check = intervals::check(quantity, &flights);
            let holds = check.holds();
            if !check.test.passes() {
                broken.push(format!(
                    "{}: {}'s intervals fail: {:?}",
                    set.name(),
                    quantity.name(),
                    check.test.counts
                ));
            }
            if !check.others_hold() {
                broken.push(format!(
                    "{}: {}'s intervals miss more than they state on the logs they aren't fitted on: {:?}",
                    set.name(),
                    quantity.name(),
                    check.others
                ));
            }
            for (probe, test) in &check.probes {
                // On fewer readings the two sets are judged together ([`small_set_probes`]).
                if test.passes() && check.probed_alone() {
                    broken.push(format!(
                        "{}: {}'s intervals {} still pass: {:?}",
                        set.name(),
                        quantity.name(),
                        probe.name(),
                        test.counts
                    ));
                }
            }
            match &check.floor {
                Some(floor) => {
                    if !floor.test.passes() {
                        broken.push(format!(
                            "{}: {}'s floors fail: {} of {} below",
                            set.name(),
                            quantity.name(),
                            floor.test.below,
                            floor.test.given
                        ));
                    }
                    for (probe, test) in &floor.probes {
                        if test.passes() {
                            broken.push(format!(
                                "{}: {}'s floors {} still pass: {} of {} below",
                                set.name(),
                                quantity.name(),
                                probe.name(),
                                test.below,
                                test.given
                            ));
                        }
                    }
                }
                None if intervals::FLOORED.contains(&quantity) => broken.push(format!(
                    "{}: {} read no floor to test",
                    set.name(),
                    quantity.name()
                )),
                None => {}
            }
            broken.extend(past_clip_problem(set, &check));
            let probe_passes = check
                .probes
                .iter()
                .map(|(probe, test)| (*probe, test.passes()))
                .collect();
            let floor_passes = check.floor.as_ref().map(|floor| FloorPasses {
                test: floor.test.passes(),
                probes: floor
                    .probes
                    .iter()
                    .map(|(probe, test)| (*probe, test.passes()))
                    .collect(),
            });
            IntervalCheck {
                holds,
                probe_passes,
                floor_passes,
                check: rounded_check(check),
            }
        })
        .collect();
    let known_air = known_air_checks(set, Coverage::Exactly, &flights, &mut broken);
    let known_air_again = match set.second_seed() {
        Some(again) => {
            let flights = say_set(again, files)?;
            known_air_checks(again, Coverage::AtLeast, &flights, &mut broken)
        }
        None => Vec::new(),
    };
    Ok((
        IntervalSet {
            set,
            checks,
            known_air,
            by_rule: by_rule(&flights),
            known_air_again,
        },
        broken,
    ))
}

/// The readings withheld against the rules and let through by name, each as [`dropped`] names it. Any other is a
/// problem. Both logs are read as ending before landing. Each falls for nine to ten minutes under one canopy, and its
/// barometer drifts by 40 Pa (pair-a 421) and 42 Pa (pair-b 864). So the ground reads 3.3 and 3.5 m above the pad, past the
/// 2.1 and 2.3 m a landing is read within (ADR-409's amendments). A test flies each again
/// (`two_readings_are_withheld_for_their_barometers_drift`), and fails once its landing is read, so that its name is then
/// taken out.
const WITHHELD: [&str; 2] = [
    "pair-a flight 421 (altos): descent rate withheld (EndsBeforeLanding)",
    "pair-b flight 864 (perfectflite): descent rate withheld (EndsBeforeLanding)",
];

/// What a corrected reading's interval must hold on a set, whole and in each band.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Coverage {
    /// 90%, neither more nor less, as ADR-257's test asks: on sets A and B.
    Exactly,
    /// At least 90%, as far as the counts can tell: on their second seeds, whose flights are there for the probes. The interval is
    /// made wider on purpose near a band's edge and at four flattering ends (ADR-409,
    /// ADR-416), and on these flights it holds more than 90% on cold days. The page prints where.
    AtLeast,
}

impl Coverage {
    /// Whether `test` shows it.
    fn holds(self, test: &intervals::Test) -> bool {
        match self {
            Self::Exactly => test.passes(),
            Self::AtLeast => test.holds_at_least(),
        }
    }
}

/// The corrected reading that may hold more than 90% of its truths on a set where the others may not: the apogee height on
/// set A. Its interval holds 766 of 820, 93.4%, one more than ADR-257's test lets through. It is wider than 90% on purpose near a
/// band's edge and on cold days, and holds about 93% on all four sets (ADR-409's amendment, 2026-12-27). That is the side it
/// should err to, but it is a gap: the report prints the count in bold, and the row says no more than *allows at least 90%*.
/// As on a second seed, the counts must allow at least 90% inside and no more than 5% on either side. Each band is asked for
/// both sides still. `the_corrected_height_holds_too_much_on_set_a` fails once the set passes, so that this is then taken out.
const HOLDS_TOO_MUCH: (Set, Quantity) = (Set::A, Quantity::ApogeeHeight);

/// The one probe of a corrected reading that may pass on the four sets together: the top speed's interval narrowed to 0.8 of
/// its width. On cold days that interval's upper limit is the lowest of its band's 81 shares (ADR-416's amendment, 2026-12-27),
/// so far out that 0.8 of the intervals still holds 88.4% of the truths over all days, which the test can't tell from 90%. The interval itself is wide on the safe side. What is
/// missing is the proof that this test would see one 20% too narrow, a gap: the report prints *passes* in bold.
/// `the_top_speeds_narrowed_probe_still_passes` fails once the probe fails, so that this is then taken out.
const PROBE_PASSES: (Quantity, intervals::Probe) = (Quantity::TopSpeed, intervals::Probe::Narrowed);

/// [`known_air_check`] of each corrected reading, in `intervals::KNOWN_AIR`'s order, on `flights`,
/// `set`'s own logs' readings. A reading withheld against the rules is a problem, but for
/// [`WITHHELD`]'s.
fn known_air_checks(
    set: Set,
    coverage: Coverage,
    flights: &[FlightSaid],
    broken: &mut Vec<String>,
) -> Vec<IntervalCheck> {
    let known: Vec<FlightSaid> = flights.iter().map(FlightSaid::with_known_air).collect();
    broken.extend(withheld_against_the_rules(set, &known));
    intervals::KNOWN_AIR
        .iter()
        .map(|&quantity| known_air_check(set, coverage, quantity, &known, broken))
        .collect()
}

/// [`dropped`], but for [`WITHHELD`].
fn withheld_against_the_rules(set: Set, known: &[FlightSaid]) -> Vec<String> {
    let mut problems = dropped(set, known);
    problems.retain(|problem| !WITHHELD.contains(&problem.as_str()));
    problems
}

/// The probes of `quantities`' checks on the test sets together, their counts summed: every one must fail the test.
/// `checks` gives a set's lists of checks, each in the order of `quantities`, and `asked` takes the readings to pool.
fn pooled_probes<'a>(
    made: &'a Intervals,
    quantities: &[Quantity],
    checks: impl Fn(&'a IntervalSet) -> Vec<&'a [IntervalCheck]>,
    asked: impl Fn(&intervals::Check) -> bool,
) -> Vec<(Quantity, intervals::Probe, intervals::Test)> {
    let mut pooled = Vec::new();
    for (k, &quantity) in quantities.iter().enumerate() {
        let of_sets: Vec<&intervals::Check> = made
            .sets
            .iter()
            .flat_map(&checks)
            .filter_map(|checks| checks.get(k))
            .map(|c| &c.check)
            .collect();
        if !of_sets.iter().any(|check| asked(check)) {
            continue;
        }
        for probe in intervals::Probe::ALL {
            let mut counts = intervals::Counts::default();
            for test in of_sets.iter().filter_map(|check| check.probes.get(&probe)) {
                counts.given += test.counts.given;
                counts.below += test.counts.below;
                counts.inside += test.counts.inside;
                counts.above += test.counts.above;
            }
            pooled.push((quantity, probe, intervals::Test::of(counts)));
        }
    }
    pooled
}

/// Each corrected reading's probes on the test sets and their second seeds together, their counts
/// summed, with whether the test passes on each: every one must fail. A top speed compares under
/// 300 readings a set, too few for the test to tell an interval narrowed to 0.8 from its own.
/// ADR-409 takes ADR-257's remedy for a coverage test a correct implementation fails, the flights
/// doubled on a seed fixed the same way, to a probe too few flights let pass: to A and B together
/// first, and then to four sets, as 0.8 of an interval wider than 90% near a band's edge still holds
/// about 86%.
fn known_air_probes(made: &Intervals) -> Vec<(Quantity, intervals::Probe, intervals::Test)> {
    pooled_probes(
        made,
        &intervals::KNOWN_AIR,
        |set| vec![&set.known_air, &set.known_air_again],
        |_| true,
    )
}

/// The probes on the test sets together of each reading a set compares too few of to judge alone
/// ([`intervals::PROBE_LEAST`]).
fn small_set_probes(made: &Intervals) -> Vec<(Quantity, intervals::Probe, intervals::Test)> {
    pooled_probes(
        made,
        &intervals::STATED,
        |set| vec![&set.checks],
        |check| !check.probed_alone(),
    )
}

/// What the four sets together show against a corrected reading: an interval that doesn't hold at
/// least 90% of them, as the probes doubled the flights and the interval's own test must see them
/// too; and, on the two second seeds, a band's upper limit with more than 1 in 20 truths above it,
/// where that limit is set at a 95/95 rank (ADR-416), so that new flights should seldom pass it.
/// None unless both test sets are in `made`.
fn known_air_pooled_problems(made: &Intervals) -> Vec<String> {
    if !made.sets.iter().map(|s| s.set).eq(TEST_SETS) {
        return Vec::new();
    }
    let mut problems = Vec::new();
    for (k, &quantity) in intervals::KNOWN_AIR.iter().enumerate() {
        let mut counts = intervals::Counts::default();
        for set in &made.sets {
            for c in [&set.known_air, &set.known_air_again]
                .into_iter()
                .filter_map(|checks| checks.get(k))
            {
                let own = c.check.test.counts;
                counts.given += own.given;
                counts.below += own.below;
                counts.inside += own.inside;
                counts.above += own.above;
            }
        }
        if !Coverage::AtLeast.holds(&intervals::Test::of(counts)) {
            problems.push(format!(
                "{}'s intervals with the day's air fail on the four sets together: {counts:?}",
                quantity.name()
            ));
        }
        for band in intervals::AirBand::ALL {
            if !intervals::low_share_at_95_95(quantity, band) {
                continue;
            }
            let (mut above, mut given) = (0, 0);
            for held in made
                .sets
                .iter()
                .filter_map(|set| set.known_air_again.get(k)?.check.by_air.get(&band))
            {
                above += held.above;
                given += held.given;
            }
            if given == 0 || above * 20 > given {
                problems.push(format!(
                    "{} with the day's air, days {}: the truth lies above the interval on {above} \
                     of {given} readings of the second seeds, more than 1 in 20, the flattering side",
                    quantity.name(),
                    band.name()
                ));
            }
        }
    }
    problems
}

/// The probes judged on several sets together that still pass, as problems, but for [`PROBE_PASSES`]; none unless both test
/// sets are in `made`.
fn pooled_probe_problems(made: &Intervals) -> Vec<String> {
    if !made.sets.iter().map(|s| s.set).eq(TEST_SETS) {
        return Vec::new();
    }
    let with_air = known_air_probes(made)
        .into_iter()
        .filter(|&(quantity, probe, _)| (quantity, probe) != PROBE_PASSES)
        .map(|(quantity, probe, test)| {
            let view = (" with the day's air", "the four sets");
            (quantity, view, probe, test)
        });
    let own = small_set_probes(made)
        .into_iter()
        .map(|(quantity, probe, test)| (quantity, ("", "sets A and B"), probe, test));
    with_air
        .chain(own)
        .filter(|(.., test)| test.passes())
        .map(|(quantity, (view, together), probe, test)| {
            format!(
                "{}'s intervals{view} {} still pass on {together} together: {:?}",
                quantity.name(),
                probe.name(),
                test.counts
            )
        })
        .collect()
}

/// Each corrected reading's truths above its interval and its readings compared, on the test
/// sets together, by band of the day's air: the flattering side, where the corrected reading is
/// low ([`flatters_low`] holds for all three).
fn known_air_above(made: &Intervals) -> Vec<(Quantity, intervals::AirBand, u64, u64)> {
    let mut pooled = Vec::new();
    for (k, &quantity) in intervals::KNOWN_AIR.iter().enumerate() {
        for band in intervals::AirBand::ALL {
            let (mut above, mut given) = (0, 0);
            for set in &made.sets {
                if let Some(counts) = set.known_air.get(k).and_then(|c| c.check.by_air.get(&band)) {
                    above += counts.above;
                    given += counts.given;
                }
            }
            pooled.push((quantity, band, above, given));
        }
    }
    pooled
}

/// The bands of [`known_air_above`] where more than 5% of the truths lie above the interval, as
/// problems: 1 in 20 at the point estimate, by whole counts (ADR-416, #1786). A band may pass
/// ADR-257's test, whose 99.9% band is wide for one band's counts, and still lean to the
/// flattering side; this is the check that sees it. A band with no reading compared is a
/// problem too, as nothing then holds it. None unless both test sets are in `made`.
fn known_air_above_problems(made: &Intervals) -> Vec<String> {
    if !made.sets.iter().map(|s| s.set).eq(TEST_SETS) {
        return Vec::new();
    }
    known_air_above(made)
        .into_iter()
        .filter_map(|(quantity, band, above, given)| {
            let what = format!(
                "{} with the day's air, days {}",
                quantity.name(),
                band.name()
            );
            if given == 0 {
                Some(format!(
                    "{what}: no reading is compared on sets A and B, so nothing holds its \
                     flattering side"
                ))
            } else if above * 20 > given {
                Some(format!(
                    "{what}: the truth lies above the interval on {above} of {given} readings \
                     on sets A and B together, more than 1 in 20, the flattering side"
                ))
            } else {
                None
            }
        })
        .collect()
}

/// ADR-257's test of `quantity` corrected for the day's air given, on `set`'s `flights` as
/// [`FlightSaid::with_known_air`] views them: on the set as a whole, but for [`HOLDS_TOO_MUCH`], and on each band of the
/// day's air. What doesn't come out as it must goes to `broken`. Its probes are counted here and judged
/// on the four sets together ([`pooled_probe_problems`]).
fn known_air_check(
    set: Set,
    coverage: Coverage,
    quantity: Quantity,
    flights: &[FlightSaid],
    broken: &mut Vec<String>,
) -> IntervalCheck {
    let check = intervals::check(quantity, flights);
    let mut problems = Vec::new();
    let whole = if (set, quantity) == HOLDS_TOO_MUCH {
        Coverage::AtLeast
    } else {
        coverage
    };
    if !whole.holds(&check.test) {
        problems.push(format!("fail: {:?}", check.test.counts));
    }
    for band in intervals::AirBand::ALL {
        match check.by_air.get(&band) {
            Some(counts) if coverage.holds(&intervals::Test::of(*counts)) => {}
            Some(counts) => problems.push(format!("fail on days {}: {counts:?}", band.name())),
            None => problems.push(format!("read none on days {}", band.name())),
        }
    }
    // The probes are judged on the four sets together ([`pooled_probe_problems`]).
    let holds = problems.is_empty();
    broken.extend(problems.into_iter().map(|problem| {
        format!(
            "{}: {}'s intervals with the day's air {problem}",
            set.name(),
            quantity.name()
        )
    }));
    // A second seed's flights are never judged alone, so no verdict of theirs is stated: it could
    // turn on one flight, which another platform may count on the other side.
    let probe_passes = check
        .probes
        .iter()
        .filter(|_| coverage == Coverage::Exactly)
        .map(|(probe, test)| (*probe, test.passes()))
        .collect();
    IntervalCheck {
        holds,
        probe_passes,
        floor_passes: None,
        check: rounded_check(check),
    }
}

/// What's wrong with `check`'s tops past the clip: too many below the lower end, too few to
/// check, or, for the top acceleration, none.
fn past_clip_problem(set: Set, check: &intervals::Check) -> Option<String> {
    let name = check.quantity.name();
    match &check.past_clip {
        Some(past) if !past.no_more_than_its_share() => Some(format!(
            "{}: {name}'s lower ends miss more than their share of the tops past the clip: {} of \
             {} below",
            set.name(),
            past.below,
            past.given
        )),
        Some(past) if past.given < intervals::LEAST_FLOORS => Some(format!(
            "{}: {name} reads only {} tops past the clip, under {}",
            set.name(),
            past.given,
            intervals::LEAST_FLOORS
        )),
        None if check.quantity == Quantity::TopAcceleration => Some(format!(
            "{}: {name} read no top past the clip to check",
            set.name()
        )),
        _ => None,
    }
}

/// `check`'s bands and largest error to three significant figures, as the report holds them, and
/// its mean error at the figures of the largest ([`census::at_the_figures_of`]): the mean is a
/// small difference of errors that size, and its later digits differ from platform to platform.
fn rounded_check(mut check: intervals::Check) -> intervals::Check {
    let round = |test: &mut intervals::Test| {
        for band in [&mut test.below, &mut test.inside, &mut test.above] {
            band.low = intervals::three_figures(band.low);
            band.high = intervals::three_figures(band.high);
        }
    };
    round(&mut check.test);
    for test in check.probes.values_mut() {
        round(test);
    }
    check.largest_error = intervals::three_figures(check.largest_error);
    check.mean_error = signed_mean(check.mean_error, check.largest_error);
    let round_floor = |test: &mut intervals::FloorTest| {
        test.band.low = intervals::three_figures(test.band.low);
        test.band.high = intervals::three_figures(test.band.high);
    };
    if let Some(past) = &mut check.past_clip {
        round_floor(past);
    }
    if let Some(floor) = &mut check.floor {
        round_floor(&mut floor.test);
        for test in floor.probes.values_mut() {
            round_floor(test);
        }
    }
    check
}

/// `mean` at the figures of `largest` ([`census::at_the_figures_of`]), keeping its sign when it
/// rounds to zero: the apogee's error side is the sign.
fn signed_mean(mean: f64, largest: f64) -> f64 {
    let rounded = census::at_the_figures_of(mean, largest);
    if rounded == 0.0 {
        0.0_f64.copysign(mean)
    } else {
        rounded
    }
}

/// Cells to three significant figures, as the report holds them; whether each holds is decided
/// before.
fn round_cells(cells: &mut [smoothed::Cell]) {
    for c in cells {
        c.coverage = census::three_figures(c.coverage);
        c.median_sd = census::three_figures(c.median_sd);
        c.largest_sd = census::three_figures(c.largest_sd);
        for share in &mut c.lowest_miss_share {
            *share = census::three_figures(*share);
        }
    }
}

/// A cut log's cells as the report holds them, their standard errors to two figures, not three: CI's
/// Linux runners print one logger's median a third figure's bin away from macOS's, 0.1% to 0.5% off
/// (ADR-308; the cause isn't traced, #984). A second figure's edge can flip too, more rarely.
/// Whether a cell holds comes from its counts, before this, and they keep every figure.
fn round_launch_cells(cells: &mut [smoothed::Cell]) {
    for c in cells.iter_mut() {
        // A spread ten times the value puts the spread's third figure at the value's second.
        c.median_sd = census::at_the_figures_of(c.median_sd, 10.0 * c.median_sd);
        c.largest_sd = census::at_the_figures_of(c.largest_sd, 10.0 * c.largest_sd);
    }
    round_cells(cells);
}

/// A cut log's health as the report holds it, each sensor's sums of samples to two figures: CI's
/// Linux runners read one of them at least 69 samples from macOS's (ADR-308). The
/// logs and those on an assumed pad stay exact, since the check compares them.
fn round_launch_health(health: &mut smoothed::HealthTally) {
    let (logs, assumed_pad) = (health.logs, health.assumed_pad);
    for t in health.sensors.values_mut() {
        for n in [&mut t.samples, &mut t.rejected, &mut t.unweighed] {
            let sum = *n as f64;
            *n = census::at_the_figures_of(sum, 10.0 * sum).round() as u64;
        }
    }
    round_health(health);
    health.logs = logs;
    health.assumed_pad = assumed_pad;
}

/// The health sums to three significant figures, as the report holds them. A flight's log ends
/// `ground_s` after the simulated landing, and the landing's time differs from one platform to
/// another, so a log can end a sample sooner on one; the sums, unlike the census's counts of
/// flights, then differ by a sample (ADR-300 item 11). A zero stays zero, so a step the pass
/// back couldn't smooth still shows.
fn round_health(health: &mut smoothed::HealthTally) {
    let figures = |n: &mut u64| *n = census::three_figures(*n as f64).round() as u64;
    for t in health.sensors.values_mut() {
        for n in [
            &mut t.logs,
            &mut t.samples,
            &mut t.rejected,
            &mut t.unweighed,
            &mut t.resets,
            &mut t.logs_rejecting,
        ] {
            figures(n);
        }
    }
    for n in [
        &mut health.transonic_spans,
        &mut health.charge_spans,
        &mut health.gnss_trusted,
        &mut health.unsmoothed_steps,
        &mut health.logs,
        &mut health.assumed_pad,
        &mut health.accelerometer_set_aside,
        &mut health.apogee_past_reading_bound,
    ] {
        figures(n);
    }
}

/// A set's smoother check as text.
fn smoother_table(set: Set, check: &SetCheck) -> String {
    let mut out = format!(
        "{}: {} flights, withheld {:?}, holds: {}\n",
        set.name(),
        check.flights,
        check.withheld,
        check.holds()
    );
    let row = |out: &mut String, c: &smoothed::Cell| {
        let _ = writeln!(
            out,
            "  {:<15} {:<7} n {:>5} below {:>4} above {:>4} cover {:.3} sd {:>9.3} max {:>9.3} {}",
            c.moment.name(),
            c.state.name(),
            c.flights,
            c.below,
            c.above,
            c.coverage,
            c.median_sd,
            c.largest_sd,
            if c.holds { "" } else { "FAILS" }
        );
    };
    for c in &check.cells {
        row(&mut out, c);
    }
    for (logger, cells) in &check.by_logger {
        let _ = writeln!(out, " {logger}");
        for c in cells {
            row(&mut out, c);
        }
    }
    out
}

/// One tuning flight's logs, each named, with each reading's outcome.
type FlightOutcomes = (u64, Vec<(String, Vec<(Quantity, Outcome)>)>);

/// One tuning flight's index, its logger's profile, and its true top over its part's range
/// ([`held::top_over_range`]) and over the lower range its part can be set to
/// ([`held::top_over_lower_range`]).
type FlightTop = (u64, &'static str, Option<f64>, Option<f64>);

/// Logs the first `count` tuning flights at every rate and step of `held`'s grid on every core,
/// reads each log, and gives each reading's outcome, and each flight's top against its part's
/// range, in the flights' order. A flight that doesn't fly is the census's to report; a log that
/// can't be written, or a panic, fails the command.
fn read_logs(
    count: u64,
    files: &DesignFiles,
) -> Result<(Vec<FlightOutcomes>, Vec<FlightTop>), String> {
    let threads = std::thread::available_parallelism()
        .map_or(1, usize::from)
        .min(16) as u64;
    let set = Set::Tuning;
    let mut flights: Vec<(FlightOutcomes, FlightTop)> = std::thread::scope(|scope| {
        let handles: Vec<_> = (0..threads)
            .map(|start| {
                let files = files.clone();
                scope.spawn(
                    move || -> Result<Vec<(FlightOutcomes, FlightTop)>, String> {
                        let mut flyer = Flyer::new(files);
                        let mut done = Vec::new();
                        for index in (start..count).step_by(threads as usize) {
                            let Ok(flight) = flyer.flight(set, index) else {
                                continue;
                            };
                            let logs = held::logs(&flight, set.seed(), index)
                                .map_err(|error| format!("tuning flight {index}: {error}"))?;
                            let outcomes = logs
                                .iter()
                                .map(|(name, log)| (name.clone(), held::outcomes(&flight, log)))
                                .collect();
                            let top = (
                                index,
                                flight.draw.logger.profile.name(),
                                held::top_over_range(&flight),
                                held::top_over_lower_range(&flight),
                            );
                            done.push(((index, outcomes), top));
                        }
                        Ok(done)
                    },
                )
            })
            .collect();
        handles
            .into_iter()
            .map(|handle| match handle.join() {
                Ok(done) => done,
                Err(payload) => Err(format!(
                    "reading the tuning flights' logs panicked: {}",
                    panic_message(&*payload)
                )),
            })
            .collect::<Result<Vec<_>, _>>()
            .map(|done| done.into_iter().flatten().collect())
    })?;
    flights.sort_by_key(|((index, _), _)| *index);
    Ok(flights.into_iter().unzip())
}

/// The tuning set's top accelerations against their parts' ranges, from `flights`' outcomes and
/// `each` flight's top.
fn tops(flights: &[FlightOutcomes], each: &[FlightTop]) -> Tops {
    let profile = |flight: u64| {
        each.iter()
            .find(|(index, _, _, _)| *index == flight)
            .map_or("unknown", |(_, profile, _, _)| *profile)
            .to_owned()
    };
    let shares = each
        .iter()
        .filter_map(|(flight, profile, share, _)| share.map(|share| (*flight, *profile, share)));
    let lower_shares: Vec<f64> = each.iter().filter_map(|(_, _, _, lower)| *lower).collect();
    let lower = (!lower_shares.is_empty()).then(|| Lower {
        log: held::lower_range_name(),
        flights: lower_shares.len() as u64,
        reaching: lower_shares.iter().filter(|share| **share >= 1.0).count() as u64,
    });
    let reaching = shares.clone().filter(|(_, _, share)| *share >= 1.0).count() as u64;
    let nearest = shares
        .max_by(|a, b| a.2.total_cmp(&b.2))
        .map(|(flight, profile, share)| Top {
            flight,
            profile: profile.to_owned(),
            share: census::three_figures(share),
        });
    let mut clipped: Vec<Clipped> = flights
        .iter()
        .flat_map(|(flight, logs)| {
            logs.iter().flat_map(move |(log, results)| {
                results
                    .iter()
                    .filter_map(move |(quantity, outcome)| match outcome {
                        Outcome::Floor {
                            clip,
                            thrust_in_part,
                            ..
                        } if *quantity == Quantity::TopAcceleration => {
                            let cause = match clip {
                                Some(Clip::Range) => "range",
                                Some(Clip::Flat) => "flat",
                                Some(_) => "other",
                                None if *thrust_in_part => "thrust_in_part",
                                None => "sampled_too_seldom",
                            };
                            Some((*flight, log.clone(), cause))
                        }
                        _ => None,
                    })
            })
        })
        .map(|(flight, log, cause)| Clipped {
            flight,
            profile: profile(flight),
            log,
            cause: cause.to_owned(),
        })
        .collect();
    let count = |cause: &str| clipped.iter().filter(|c| c.cause == cause).count() as u64;
    let floors = Floors {
        at_range: count("range"),
        flat: count("flat"),
        thrust_in_part: count("thrust_in_part"),
        sampled_too_seldom: count("sampled_too_seldom"),
    };
    clipped.retain(|c| c.cause != "sampled_too_seldom");
    Tops {
        reaching,
        nearest,
        lower,
        floors,
        clipped,
    }
}

/// Each tally whose worst error passes its bound, in words.
fn misses(tallies: &[Tally]) -> Vec<String> {
    tallies
        .iter()
        .filter(|tally| !tally.holds())
        .map(|tally| {
            let worst = tally.worst.as_ref().map_or_else(String::new, |worst| {
                format!(
                    ": flight {}, error {} against a bound of {} {}",
                    worst.flight,
                    worst.error,
                    worst.bound,
                    tally.quantity.unit()
                )
            });
            format!("{}, {}{worst}", tally.log, tally.quantity.name())
        })
        .collect()
}

/// Each apogee withheld where a large [`Transient`] costs none, in words: on any log with the dip, which lasts a
/// sample or two and the running median takes out, and for any reason but a disturbed top on the two that climb. A
/// reader that withheld them all would otherwise hold every bound.
fn lost_to_a_transient(tallies: &[Tally]) -> Vec<String> {
    use hpr_flightdata::readings::Reason;
    let mut lost = Vec::new();
    for transient in Transient::ALL {
        let name = held::transient_name(transient);
        for tally in tallies {
            if tally.log != name || tally.quantity != Quantity::ApogeeHeight {
                continue;
            }
            for (reason, count) in &tally.withheld {
                if transient == Transient::Deep || *reason != Reason::DisturbedTop {
                    lost.push(format!(
                        "{name}: {count} apogees withheld (`{}`)",
                        code(reason)
                    ));
                }
            }
        }
    }
    lost
}

/// A tally to three significant figures, as the report holds it.
fn rounded(tally: &Tally) -> Tally {
    let mut tally = tally.clone();
    if let Some(worst) = &mut tally.worst {
        worst.error = census::three_figures(worst.error);
        worst.bound = census::three_figures(worst.bound);
        worst.share = census::three_figures(worst.share);
    }
    tally
}

/// A reading's errors as the report holds them: the least, the most and the mean bound to three
/// significant figures, and the mean error at the figures of the largest error
/// ([`census::at_the_figures_of`]), the digits every platform shares.
fn rounded_errors(errors: &Errors) -> Errors {
    let mut errors = errors.clone();
    if let Some(spread) = &mut errors.spread {
        spread.least_error = census::three_figures(spread.least_error);
        spread.most_error = census::three_figures(spread.most_error);
        let largest = spread.least_error.abs().max(spread.most_error.abs());
        spread.mean_error = census::at_the_figures_of(spread.mean_error, largest);
        spread.mean_bound = census::three_figures(spread.mean_bound);
    }
    errors
}

/// A panic's message, when it carries one.
fn panic_message(payload: &(dyn std::any::Any + Send)) -> String {
    payload
        .downcast_ref::<&str>()
        .map(|s| (*s).to_owned())
        .or_else(|| payload.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "no message".to_owned())
}

fn write(path: &Path, text: &str) -> Result<(), String> {
    fs::write(path, text).map_err(|error| format!("{}: {error}", path.display()))
}

/// The most differing lines a failed check prints: a platform's differences come one CI run at a
/// time otherwise, and a run takes most of an hour.
const DIFFERENCES_SHOWN: usize = 40;

/// The lines where `committed` and `made` differ, the first [`DIFFERENCES_SHOWN`] of them, or the
/// line one of them ends at.
fn difference(path: &Path, committed: &str, made: &str) -> String {
    let committed = committed.replace("\r\n", "\n");
    let mut lines: Vec<usize> = committed
        .lines()
        .zip(made.lines())
        .enumerate()
        .filter(|(_, (a, b))| a != b)
        .map(|(line, _)| line)
        .collect();
    let ends = committed.lines().count().min(made.lines().count());
    if committed.lines().count() != made.lines().count() {
        lines.push(ends);
    }
    if lines.is_empty() {
        return format!(
            "{} differs only in its line endings or last newline",
            path.display()
        );
    }
    let total = lines.len();
    let mut shown: Vec<String> = lines
        .into_iter()
        .take(DIFFERENCES_SHOWN)
        .map(|line| {
            format!(
                "{} differs at line {}: committed `{}`, made `{}`",
                path.display(),
                line + 1,
                committed.lines().nth(line).unwrap_or(""),
                made.lines().nth(line).unwrap_or("")
            )
        })
        .collect();
    if total > DIFFERENCES_SHOWN {
        shown.push(format!("and {} more", total - DIFFERENCES_SHOWN));
    }
    shown.join("\n")
}

/// A number as the page shows it: the census's three significant figures, as the JSON holds
/// them, and no sign on a zero.
fn number(x: f64) -> String {
    if x == 0.0 {
        "0".to_owned()
    } else {
        format!("{x}")
    }
}

/// `x` with its sign, `+0` and `-0` included, since a rounded mean keeps the sign it had; not a
/// number as [`number`] writes it.
fn signed(x: f64) -> String {
    if x.is_finite() {
        format!("{x:+}")
    } else {
        number(x)
    }
}

/// A set's name as the page heads its column.
fn title(set: Set) -> &'static str {
    match set {
        Set::Tuning => "Tuning",
        Set::A => "A",
        Set::B => "B",
        Set::Calibration => "Calibration",
        Set::PairCalibration => "Two loggers, calibration",
        Set::PairA => "Two loggers, A",
        Set::PairB => "Two loggers, B",
        Set::Staged => "Staged",
    }
}

fn range(r: Option<Range>) -> String {
    r.map_or_else(
        || "none".to_owned(),
        |r| {
            format!(
                "{} / {} / {}",
                number(r.min),
                number(r.median),
                number(r.max)
            )
        },
    )
}

/// A row's cell of a set's census.
type Cell = fn(&SetCensus) -> String;
/// A quantity's range in a set's census.
type Span = fn(&SetCensus) -> Option<Range>;

/// The census as a page.
fn markdown(report: &Report) -> String {
    let mut page = String::new();
    let sets = &report.sets;
    let header = |page: &mut String, first: &str| {
        let _ = write!(page, "| {first} |");
        for set in sets {
            let _ = write!(page, " {} |", title(set.set));
        }
        page.push('\n');
        page.push_str("|---|");
        for _ in sets {
            page.push_str("---:|");
        }
        page.push('\n');
    };
    page.push_str(
        "# Synthetic flights\n\n\
         The census of the synthetic flights (M7.2a, ADR-280): each set's flights by design and \
         by logger, the ranges they span, and each draw that didn't fly. Written by \
         `cargo xtask synthetic`; `cargo xtask synthetic --check` holds it on every platform. \
         Values are to three significant figures, but for the two that the logs written from \
         launch hold to two. What the flights are and how far to trust \
         them: `docs/physics/synthetic-flights.md`.\n\n",
    );
    page.push_str("## The sets\n\n");
    header(&mut page, "");
    let rows: [(&str, Cell); 5] = [
        ("Seed", |s| s.seed.to_string()),
        ("Drawn", |s| s.drawn.to_string()),
        ("Flown", |s| s.flown.to_string()),
        ("Of set B's model", |s| s.other_model.to_string()),
        ("Not flown", |s| s.not_flown.len().to_string()),
    ];
    for (name, cell) in rows {
        let _ = write!(page, "| {name} |");
        for set in sets {
            let _ = write!(page, " {} |", cell(set));
        }
        page.push('\n');
    }
    page.push_str("\n## Flights flown, by design\n\n");
    header(&mut page, "Design");
    for design in &DESIGNS {
        let _ = write!(page, "| {} |", design.name);
        for set in sets {
            let _ = write!(
                page,
                " {} |",
                set.by_design.get(design.name).copied().unwrap_or(0)
            );
        }
        page.push('\n');
    }
    page.push_str("\n## Flights flown, by logger\n\n");
    header(&mut page, "Logger");
    for profile in Profile::ALL {
        let _ = write!(page, "| {} |", profile.name());
        for set in sets {
            let _ = write!(
                page,
                " {} |",
                set.by_logger.get(profile.name()).copied().unwrap_or(0)
            );
        }
        page.push('\n');
    }
    page.push_str("\n## What the flights span\n\nLeast / median / greatest.\n\n");
    header(&mut page, "Quantity");
    let spans: [(&str, Span); 8] = [
        ("Apogee above the pad, m", |s| s.apogee_m),
        ("Top Mach number", |s| s.top_mach),
        ("Top vertical speed, m/s", |s| s.top_speed_m_s),
        ("Liftoff to landing, s", |s| s.flight_time_s),
        ("Wind, m/s", |s| s.wind_m_s),
        ("Rail from vertical, °", |s| s.tilt_deg),
        ("Site elevation, m", |s| s.elevation_m),
        ("Air's offset from standard, K", |s| s.temperature_offset_k),
    ];
    for (name, span) in spans {
        let _ = write!(page, "| {name} |");
        for set in sets {
            let _ = write!(page, " {} |", range(span(set)));
        }
        page.push('\n');
    }
    page.push_str("\n## Draws not flown\n\n");
    let missing: Vec<_> = sets
        .iter()
        .flat_map(|s| s.not_flown.iter().map(move |n| (title(s.set), n)))
        .collect();
    if missing.is_empty() {
        page.push_str("Every draw flew.\n");
    } else {
        page.push_str("| Set | Index | Design | Why |\n|---|---:|---|---|\n");
        for (set, n) in missing {
            let reason = n.reason.replace('|', "\\|").replace('\n', " ");
            let _ = writeln!(page, "| {set} | {} | {} | {reason} |", n.index, n.design);
        }
    }
    readings_section(&mut page, &report.readings);
    errors_section(&mut page, &report.errors, &report.tops);
    smoother_section(&mut page, &report.smoother, &report.cards);
    intervals_section(&mut page, &report.intervals);
    page
}

/// A share as a percentage to three significant figures.
fn percent(x: u64, n: u64) -> String {
    if n == 0 {
        return "none".to_owned();
    }
    format!("{}%", intervals::three_figures(100.0 * x as f64 / n as f64))
}

/// Counts as the page shows them: below / inside / above.
fn counts_text(c: &intervals::Counts) -> String {
    format!("{} / {} / {}", c.below, c.inside, c.above)
}

/// The readings' intervals (M7.2e1 to M7.2e3, ADR-308).
fn intervals_section(page: &mut String, made: &Intervals) {
    page.push_str("\n## The readings' 90% intervals\n\n");
    let _ = writeln!(
        page,
        "Each flight's own log read by `hpr_flightdata::readings`, and each reading that states a \
         90% interval compared with the flight's truth (M7.2e1 to M7.2e3, ADR-257 §1–2, ADR-308). An \
         interval runs from the reading less its 95% share of its bound to the reading less its \
         5% share; the shares are the 5% and 95% points of the readings' errors as shares of their \
         bounds on the calibration set's {} flights ({} of them the GNSS-only tracker's, which give \
         no apogee), a seed of their own that the test sets never share. `cargo xtask synthetic` fits them again and fails unless they equal the library's \
         to three significant figures. A reading **holds** when the two-sided 99.9% \
         Clopper–Pearson band on the share of truths below its interval and the band on the share \
         above each hold 5%, and the band on the share inside holds 90%; and every probe must \
         fail that test. The command also fails if a reading is withheld from a log with a barometer, or \
         read with no interval, on any of the three sets: either would leave the counts with its \
         misses. Excused are the readings left out by their own rules, counted in the next table. A set \
         that compares under {} of a reading is too small for every probe to fail, so there the two sets \
         are judged together ([the probes](#the-probes)). The top acceleration's interval is fitted, and its row, \
         errors, design and day's-air counts below are taken, on the AltOS logs alone: the 500 Hz IMU's part reads \
         closer, so there the interval holds more than it states. Only the counts by logger show that part's, and the \
         command fails if more of them miss than the interval states (#1070, ADR-483).",
        made.calibration_flights,
        made.calibration_withheld,
        intervals::PROBE_LEAST
    );
    by_rule_table(page, made);
    page.push_str("\n### The shares\n\n");
    page.push_str("| Reading | Readings fitted | 5% share | 95% share |\n|---|---:|---:|---:|\n");
    for s in &made.shares {
        let _ = writeln!(
            page,
            "| {} | {} | {} | {} |",
            s.quantity.name(),
            s.stated,
            number(s.fitted.low),
            number(s.fitted.high)
        );
    }
    page.push_str(
        "\n### The floors' shares\n\nA floor's truth may lie any amount above it, so it states a \
         lower end only: the reading less its 95% share of its bound. Its standard error is the \
         95% share less the median, times the bound, over 1.645. No flight's own accelerometer \
         clips, so the top acceleration's floors come from each flight's log with its \
         accelerometer clipping at 8 g and its top scaled to anywhere the reader can call it \
         clipped and the part may not have clipped: from (1 − 0.3/8)/(1 + s) to 1/(1 − s) of that \
         clip, s the part's scale error, ±3% on the 500 Hz IMU and ±10% on the AltOS part.\n\n| Reading | Floors fitted | 95% share | Median share |\n\
         |---|---:|---:|---:|\n",
    );
    for s in &made.floor_shares {
        let _ = writeln!(
            page,
            "| {} | {} | {} | {} |",
            s.quantity.name(),
            s.stated,
            number(s.fitted.high),
            number(s.fitted.median)
        );
    }
    page.push_str(
        "\n### The test\n\nThe truths below, inside and above each interval, then the shares, \
         each set's flights flown. Floors are tested below; withheld readings, and a drogue or a \
         main's opening on a flight with one canopy, aren't compared.\n\n",
    );
    page.push_str(
        "| Set | Reading | Compared | Below / inside / above | Below | Above | Floors | Withheld \
         | Result |\n|---|---|---:|---:|---:|---:|---:|---:|---|\n",
    );
    for set in &made.sets {
        for c in &set.checks {
            let counts = &c.check.test.counts;
            let _ = writeln!(
                page,
                "| {} | {} | {} | {} | {} | {} | {} | {} | {} |",
                title(set.set),
                c.check.quantity.name(),
                counts.given,
                counts_text(counts),
                percent(counts.below, counts.given),
                percent(counts.above, counts.given),
                c.check.floors,
                c.check.withheld.values().sum::<u64>(),
                if c.holds { "holds" } else { "**fails**" }
            );
        }
    }
    page.push_str(
        "\n### The floors' test\n\nEach floor's lower end against the flight's truth: the band \
         on the share of truths below it must hold 5%, the coverage test's lower tail. Raised by \
         one standard error and lowered by two, it must fail.\n\n| Set | Reading | Compared | \
         Below | Share | Band | Raised one standard error | Lowered two standard errors | Result \
         |\n|---|---|---:|---:|---:|---|---:|---:|---|\n",
    );
    for set in &made.sets {
        for c in &set.checks {
            let (Some(floor), Some(passes)) = (&c.check.floor, &c.floor_passes) else {
                continue;
            };
            let probe = |probe: intervals::FloorProbe| {
                format!(
                    "{}, {}",
                    floor.probes[&probe].below,
                    if passes.probes[&probe] {
                        "**passes**"
                    } else {
                        "fails"
                    }
                )
            };
            let _ = writeln!(
                page,
                "| {} | {} | {} | {} | {} | {}% to {}% | {} | {} | {} |",
                title(set.set),
                c.check.quantity.name(),
                floor.test.given,
                floor.test.below,
                percent(floor.test.below, floor.test.given),
                number(census::three_figures(100.0 * floor.test.band.low)),
                number(census::three_figures(100.0 * floor.test.band.high)),
                probe(intervals::FloorProbe::Raised),
                probe(intervals::FloorProbe::Lowered),
                if passes.test && passes.probes.values().all(|p| !p) {
                    "holds"
                } else {
                    "**fails**"
                }
            );
        }
    }
    page.push_str(
        "\n### The top acceleration's lower ends past the clip\n\nThe same lower ends on each \
         flight's log with its top as flown, past the clip by as much as its design takes it. \
         How far is the design's, and no log says, so the test above is on the tops near the clip; \
         here the band on the share below must reach down to 5%: they miss no more. Read whole are \
         the tops with no lower end, out of each count: those near the clip, then those as flown.\n\n\
         | Set | Compared | Below | Share | Band | Read whole, near the clip | Read whole, as flown \
         |\n|---|---:|---:|---:|---|---:|---:|\n",
    );
    for set in &made.sets {
        for c in &set.checks {
            if let Some(past) = &c.check.past_clip {
                let _ = writeln!(
                    page,
                    "| {} | {} | {} | {} | {}% to {}% | {} | {} |",
                    title(set.set),
                    past.given,
                    past.below,
                    percent(past.below, past.given),
                    number(census::three_figures(100.0 * past.band.low)),
                    number(census::three_figures(100.0 * past.band.high)),
                    c.check.whole_at_clip,
                    c.check.whole_past_clip,
                );
            }
        }
    }
    page.push_str(
        "\n### The floors by logger and by design\n\nFloors compared, and truths below the lower \
         end, in bold where that group alone would fail the floors' test. The test is on each set \
         as a whole. The AltOS part has no 8 g setting: its log is written clipping there to \
         reach the count, and its family states no range, so the reader tells the clip by its flat \
         top.\n\n| Set | Reading | Group | Compared | Below |\n|---|---|---|---:|---:|\n",
    );
    for set in &made.sets {
        for c in &set.checks {
            if let Some(floor) = &c.check.floor {
                for (group, (given, below)) in floor.by_logger.iter().chain(&floor.by_design) {
                    let _ = writeln!(
                        page,
                        "| {} | {} | {group} | {given} | {} |",
                        title(set.set),
                        c.check.quantity.name(),
                        if intervals::FloorTest::of(*given, *below).passes() {
                            below.to_string()
                        } else {
                            format!("**{below}**")
                        }
                    );
                }
            }
        }
    }
    page.push_str(
        "\n### The probes\n\nEach interval narrowed to 0.8 of its width about its middle, widened \
         to 1.25, and shifted down by one stated standard error (its width over 2 × 1.645): \
         below / inside / above. Each must fail the test. A set that compares under 400 of a reading is \
         too small to fail the narrowed one 96 times in 100, so there the two sets are judged together, below.\n\n",
    );
    page.push_str("| Set | Reading |");
    for probe in intervals::Probe::ALL {
        let _ = write!(page, " {} |", probe.name());
    }
    page.push_str("\n|---|---|");
    for _ in intervals::Probe::ALL {
        page.push_str("---:|");
    }
    page.push('\n');
    for set in &made.sets {
        for c in &set.checks {
            let _ = write!(page, "| {} | {} |", title(set.set), c.check.quantity.name());
            for probe in intervals::Probe::ALL {
                let test = &c.check.probes[&probe];
                let _ = write!(
                    page,
                    " {}, {} |",
                    counts_text(&test.counts),
                    match (c.probe_passes[&probe], c.check.probed_alone()) {
                        (true, true) => "**passes**",
                        (true, false) => "passes on so few",
                        (false, _) => "fails",
                    }
                );
            }
            page.push('\n');
        }
    }
    page.push_str(
        "\nThe readings a set compares under 400 of, on sets A and B together:\n\n| Reading |",
    );
    pooled_table(page, &small_set_probes(made));
    page.push_str(
        "\n### Each reading's error side\n\nEach reading's mean error, the reading less the truth, \
         over the readings compared, with the largest error's size and the share of truths above \
         the interval (ADR-257 §2). For the apogee's height, the top speed, the top acceleration, \
         the mean descent rate and each canopy's, a reading too low is the flattering side: a \
         waiver's height, a fin's margin (the top speed is vertical), the load the airframe took, \
         a descent gentler than it was. The share of truths above the \
         interval is that side's test, and the shifted-down probe its mutation probe; the times \
         have none here. The mean is \
         given at the figures of the largest error, the digits every platform shares, and with \
         its sign: +0 is a mean too small for those figures that isn't below zero.\n\n| Set | \
         Reading | Flattering side | Mean error | Largest error | Truths above |\n\
         |---|---|---|---:|---:|---:|\n",
    );
    for set in &made.sets {
        for c in &set.checks {
            let quantity = c.check.quantity;
            let counts = &c.check.test.counts;
            let _ = writeln!(
                page,
                "| {} | {} | {} | {} {unit} | {} {unit} | {} |",
                title(set.set),
                quantity.name(),
                if flatters_low(quantity) {
                    "low"
                } else {
                    "none"
                },
                signed(c.check.mean_error),
                number(c.check.largest_error),
                percent(counts.above, counts.given),
                unit = quantity.unit(),
            );
        }
    }
    // One table per set, a column per reading, so a row is one group.
    let by_set =
        |page: &mut String,
         first: &str,
         rows: &[String],
         counts: &dyn Fn(&IntervalCheck, &str) -> Option<intervals::Counts>| {
            for set in &made.sets {
                let _ = write!(page, "\nSet {}:\n\n| {first} |", title(set.set));
                for c in &set.checks {
                    let _ = write!(page, " {} |", c.check.quantity.name());
                }
                page.push_str("\n|---|");
                for _ in &set.checks {
                    page.push_str("---:|");
                }
                page.push('\n');
                for row in rows {
                    let _ = write!(page, "| {row} |");
                    for c in &set.checks {
                        let text = counts(c, row).map_or_else(
                            || "none".to_owned(),
                            |n| {
                                if !intervals::Test::of(n).passes() {
                                    format!("**{}**", counts_text(&n))
                                } else {
                                    counts_text(&n)
                                }
                            },
                        );
                        let _ = write!(page, " {text} |");
                    }
                    page.push('\n');
                }
            }
        };
    page.push_str(
        "\n### By design\n\nBelow / inside / above, and in bold where that design's counts alone \
         would fail the test. The test is on each set as a whole, so a reading can hold on the set \
         and miss on a design.\n",
    );
    let designs: Vec<String> = DESIGNS.iter().map(|d| d.name.to_owned()).collect();
    by_set(page, "Design", &designs, &|c, row| {
        c.check.by_design.get(row).copied()
    });
    page.push_str(
        "\n### By logger and by the day's air\n\nBelow / inside / above, and in bold where that \
         group's counts alone would fail the test. The test is on each set as a whole, but the top \
         acceleration's on the AltOS logs; these \
         groups show where its misses fall. A barometric height is off by about the day's \
         offset from the standard atmosphere over its temperature, so the misses of the height, \
         the top speed and the rates of descent gather on the coldest and warmest days: a warm \
         day reads low, and its truth lies above the interval.\n\n#### By logger\n",
    );
    let loggers: Vec<String> = Profile::ALL
        .iter()
        .map(|p| p.name().to_owned())
        .filter(|name| {
            made.sets.iter().any(|s| {
                s.checks
                    .iter()
                    .any(|c| c.check.by_logger.contains_key(name))
            })
        })
        .collect();
    by_set(page, "Logger", &loggers, &|c, row| {
        c.check.by_logger.get(row).copied()
    });
    page.push_str("\n#### By the day's air\n");
    let bands: Vec<String> = intervals::AirBand::ALL
        .iter()
        .map(|b| b.name().to_owned())
        .collect();
    by_set(page, "The day's air", &bands, &|c, row| {
        intervals::AirBand::ALL
            .iter()
            .find(|b| b.name() == row)
            .and_then(|b| c.check.by_air.get(b).copied())
    });
    known_air_section(page, made);
}

/// The report's section on the readings corrected for the day's air given (#1055, #1061).
fn known_air_section(page: &mut String, made: &Intervals) {
    // The cold band's heights: how many were fitted, and the two ranks taken from them.
    let cold_fitted = made
        .known_air_shares
        .iter()
        .find(|s| s.quantity == Quantity::ApogeeHeight && s.band == intervals::AirBand::Cold)
        .map_or(0, |s| s.stated as usize);
    let ordinal = |rank: usize| match rank % 10 {
        _ if (11..=13).contains(&(rank % 100)) => format!("{rank}th"),
        1 => format!("{rank}st"),
        2 => format!("{rank}nd"),
        3 => format!("{rank}rd"),
        _ => format!("{rank}th"),
    };
    let speeds_fitted = made
        .known_air_shares
        .iter()
        .find(|s| s.quantity == Quantity::TopSpeed && s.band == intervals::AirBand::Middle)
        .map_or(0, |s| s.stated as usize);
    let cold_speeds_fitted = made
        .known_air_shares
        .iter()
        .find(|s| s.quantity == Quantity::TopSpeed && s.band == intervals::AirBand::Cold)
        .map_or(0, |s| s.stated as usize);
    let wilks = |fitted: usize| {
        hpr_flightdata::readings::interval::wilks_rank(fitted)
            .map_or_else(|| "no".to_owned(), ordinal)
    };
    let conformal = |fitted: usize| ordinal(hpr_flightdata::readings::interval::tail_rank(fitted));
    let _ = writeln!(
        page,
        "\n### With the day's air given\n\nWhen the flyer gives the pad's temperature, \
         `hpr_flightdata::readings::known_air` corrects the apogee height, the top speed and the \
         mean descent rate for it: the log's heights above the pad times the pad's temperature \
         over the standard atmosphere's at the pad's pressure altitude, exact for air that keeps \
         the standard's lapse, as the synthetic flights' does (ADR-409). The pad's pressure \
         altitude comes from the log's pressure, or, for a logger that writes heights alone, from \
         the pad's pressure the flyer gives. Each flight's given air is drawn on a stream of its \
         own: the pad's true temperature off by the thermometer's ±{} K, evenly, and, where the \
         log has no pressure, the pad's pressure off by ±{} hPa. The real air doesn't keep the \
         standard's lapse, so the flight's corrected apogee height and descent rate are then \
         moved by the share that leaves on a height at its apogee, drawn for the band of its \
         day's offset at the pad (the pad's true temperature less the standard's at the pad's \
         pressure altitude, as the soundings' bands are taken) from the percentiles of that \
         error on IGRA's soundings at nine US stations, \
         afternoon and late morning equally (`docs/research/known-air-height-error.md`): on \
         cold days it reads low, on warm afternoons high. Its corrected top speed is moved by \
         the share the same soundings leave on a speed at the height the top speed is flown at, \
         drawn at the same probability (`docs/research/known-air-speed-error.md`): at the pad \
         it reads low. Each band of the day's offset has its own shares, fitted on the \
         calibration set's flights of that band as the others are, of the reading's bound scaled \
         as the reading is. Four ends are taken farther out, each a 5% share, past which the \
         truth lies above the interval, the flattering side: the apogee height's and the descent \
         rate's on days colder than −10 K, and the top speed's there and on days from −10 to +10 K. Each is \
         at Wilks's rank for a one-sided 95/95 bound: the {} lowest of the height's {} cold \
         shares, and the {} lowest of the top speed's {} cold ones and the {} of its {} between. The split-conformal rank, which every \
         other end takes of its own band's shares, would be the {}, the {} and the {} (ADR-416, #1786). \
         With 95% confidence over the flights fitted, no more than 5% of truths lie above the \
         interval on synthetic days drawn as that band's are. Sets A and B prompted the rank, so \
         their counts below are not an independent test of it. The flyer's thermometer, with 0.1 K more for the pad's pressure \
         altitude, can put a day within {} K of a band's edge on either side of it. There the \
         library takes the lower of the two bands' 5% shares and the higher of their 95% shares \
         (#1786), so its interval holds what the day's own band's would. A reading **holds** \
         when the test above passes on the set as a whole and on each band of the day's offset \
         at the pad, the bands the tables below count by; its probes must fail on four sets together, but for one \
         (below): A, B and a second seed of each, as many flights of the same model again. Those are the \
         flights two loggers fly (ADR-312), the first logger's log alone, on seeds fixed before any reading \
         was corrected for the day's air. On those two a reading holds when its counts, by the \
         same 99.9% bands, allow an interval that holds at least 90% and tails that miss no more than \
         5% each: near a band's edge, and at those four ends, it is made wider than \
         90% on purpose (ADR-409's amendment). The corrected height on set A as a whole is held to the same: its \
         interval holds one truth more than the test above lets one of 90% hold, the safe side, and a gap. Where a count fails \
         the two-sided test, the row reads *allows at least 90%*. Each \
         reading's counts on the four sets together must allow that too. And at each of \
         those four ends the truth may lie above the interval on no more than 1 in 20 of its \
         band's readings on the two second seeds together. A top speed whose \
         correction reaches 227.7 m/s is withheld, as the reading itself would be. Two descent \
         rates are withheld against the rules and let through by name, as each log's barometer drifts until \
         the ground reads above the height a landing is read within: {}; {}.",
        number(intervals::THERMOMETER_ERROR_K),
        number(intervals::GIVEN_PRESSURE_ERROR_PA / 100.0),
        wilks(cold_fitted),
        cold_fitted,
        wilks(cold_speeds_fitted),
        cold_speeds_fitted,
        wilks(speeds_fitted),
        speeds_fitted,
        conformal(cold_fitted),
        conformal(cold_speeds_fitted),
        conformal(speeds_fitted),
        number(hpr_flightdata::readings::interval::KNOWN_AIR_EDGE_REACH_K),
        WITHHELD[0],
        WITHHELD[1],
    );
    page.push_str(
        "\n| Reading | The day's air | Readings fitted | 5% share | 95% share |\n\
         |---|---|---:|---:|---:|\n",
    );
    for s in &made.known_air_shares {
        let _ = writeln!(
            page,
            "| {} | {} | {} | {} | {} |",
            s.quantity.name(),
            s.band.name(),
            s.stated,
            number(s.fitted.low),
            number(s.fitted.high)
        );
    }
    page.push_str("\nBelow / inside / above, and in bold where the counts fail the test.\n\n");
    let mut head = "| Set | Reading | Compared | Below / inside / above |".to_owned();
    for band in intervals::AirBand::ALL {
        let _ = write!(head, " {} |", band.name());
    }
    head.push_str(" Withheld | Result |\n|---|---|---:|---:|");
    for _ in intervals::AirBand::ALL {
        head.push_str("---:|");
    }
    head.push_str("---:|---|\n");
    page.push_str(&head);
    let four = made.sets.iter().map(|s| (s.set, &s.known_air));
    let four = four.chain(
        made.sets
            .iter()
            .filter_map(|s| Some((s.set.second_seed()?, &s.known_air_again))),
    );
    for (set, checks) in four {
        for c in checks {
            let counts = &c.check.test.counts;
            let _ = write!(
                page,
                "| {} | {} | {} |",
                title(set),
                c.check.quantity.name(),
                counts.given,
            );
            let bands = intervals::AirBand::ALL.map(|band| c.check.by_air.get(&band));
            let mut exactly = true;
            for counts in std::iter::once(Some(counts)).chain(bands) {
                let text = counts.map_or_else(
                    || "**none**".to_owned(),
                    |n| {
                        if intervals::Test::of(*n).passes() {
                            counts_text(n)
                        } else {
                            exactly = false;
                            format!("**{}**", counts_text(n))
                        }
                    },
                );
                let _ = write!(page, " {text} |");
            }
            let _ = writeln!(
                page,
                " {} | {} |",
                c.check.withheld.values().sum::<u64>(),
                match (c.holds, exactly) {
                    (true, true) => "holds",
                    (true, false) => "allows at least 90%",
                    (false, _) => "**fails**",
                }
            );
        }
    }
    page.push_str(
        "\nTruths above the interval on sets A and B together, of the readings compared, by the \
         day's air: the flattering side, where the corrected reading is low. None may pass 1 in \
         20 (ADR-416).\n\n| Reading |",
    );
    for band in intervals::AirBand::ALL {
        let _ = write!(page, " {} |", band.name());
    }
    page.push_str("\n|---|");
    for _ in intervals::AirBand::ALL {
        page.push_str("---:|");
    }
    page.push('\n');
    let above = known_air_above(made);
    for quantity in intervals::KNOWN_AIR {
        let _ = write!(page, "| {} |", quantity.name());
        for (_, _, above, given) in above.iter().filter(|(q, _, _, _)| *q == quantity) {
            let _ = write!(page, " {above} of {given}, {} |", percent(*above, *given));
        }
        page.push('\n');
    }
    page.push_str(
        "\nThe probes on the four sets together, their counts summed: a set's top speeds number \
         under 300, too few for the test to tell an interval narrowed to 0.8 from its own. \
         ADR-409 takes ADR-257's remedy for a coverage test a correct implementation fails, the \
         flights doubled on seeds fixed the same way, to these probes. \
         Each must fail the test, but for one. The top speed's interval narrowed to 0.8 still passes, a gap: \
         on cold days its upper limit is the lowest of the band's few shares, so far out that 0.8 of the intervals \
         still holds nearly 90% of the truths over all days. The interval itself errs on the safe side; what isn't shown is that the test \
         would see one 20% too narrow (ADR-409's amendment). Below / inside / above.\n\n| Reading |",
    );
    pooled_table(page, &known_air_probes(made));
}

/// The rows of a table of probes judged on several sets together, whose first heading `page` ends with.
fn pooled_table(page: &mut String, pooled: &[(Quantity, intervals::Probe, intervals::Test)]) {
    for probe in intervals::Probe::ALL {
        let _ = write!(page, " {} |", probe.name());
    }
    page.push_str("\n|---|");
    for _ in intervals::Probe::ALL {
        page.push_str("---:|");
    }
    page.push('\n');
    for row in pooled.chunk_by(|a, b| a.0 == b.0) {
        let _ = write!(page, "| {} |", row[0].0.name());
        for (_, _, test) in row {
            let _ = write!(
                page,
                " {}, {} |",
                counts_text(&test.counts),
                if test.passes() { "**passes**" } else { "fails" }
            );
        }
        page.push('\n');
    }
}

/// Whether a reading too low is the flattering side ([ADR-257][adr-257] §2): the apogee's height
/// for a waiver, the top vertical speed for a fin's margin, the top acceleration for the load the
/// airframe took, and the mean descent rate and each canopy's for how gentle the descent was.
///
/// [adr-257]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0257-the-2026-10-13-review-calibrated-intervals-and-the-post-flight-comparison.md
fn flatters_low(quantity: Quantity) -> bool {
    matches!(
        quantity,
        Quantity::ApogeeHeight
            | Quantity::TopSpeed
            | Quantity::DescentRate
            | Quantity::TopAcceleration
            | Quantity::DrogueRate
            | Quantity::MainRate
    )
}

/// A cell as the page shows it: the share inside the interval, as a percentage, and how many
/// truths fell below and above it.
fn cell_text(c: &smoothed::Cell) -> String {
    format!(
        "{}% ({} / {}){}",
        number(census::three_figures(100.0 * c.coverage)),
        c.below,
        c.above,
        if c.holds { "" } else { " **fails**" }
    )
}

/// A withheld reading's reason as its code.
fn code(reason: &hpr_flightdata::readings::Reason) -> String {
    serde_json::to_value(reason)
        .ok()
        .and_then(|value| value.as_str().map(str::to_owned))
        .unwrap_or_else(|| format!("{reason:?}"))
}

/// The readings withheld by their own rules, set by set and logger by logger.
fn by_rule_table(page: &mut String, made: &Intervals) {
    page.push_str(
        "\n### What the readings withhold by rule\n\nFrom a log with a barometer. `transonic`: the top speed at or \
         above 227.7 m/s, where the barometer's port may read the transonic flow over the nose, and a burnout taken \
         from it. The rule looks at the reading, not the truth, so the test holds the top speeds a user is given. \
         `no_accelerometer`: a top acceleration on a log without one. `short_pad`: a liftoff, and the flight time from \
         it, where the file keeps under three rows of the pad, or its logger starts every file in the climb, as an RRC3 does; and an RRC3's top speed and \
         burnout where its file, which starts in the climb, may start past the fastest of it. `sampled_too_slowly`: a \
         canopy's rate and the main's opening where the logger writes under the 4 samples a second a one-second fit takes. \
         `track_gap`: the same three from such a logger, where the reader names a gap or a stopped sensor in its last seconds first; \
         it gives them on no flight. \
         `starts_in_the_thrust`: a top acceleration read as a floor with no lower end, as the file keeps under one row of the \
         pad and the top may lie before it. `gravity_unstated`: such a file's top acceleration where its samples say otherwise \
         than its family of whether gravity is in them, with no pad to settle it. \
         All but `transonic` and an RRC3's top speed are told by the file and its logger; those two by the speeds the \
         reading fits. A reading that lost more of these than it should would show only as a larger count here.\n\n\
         | Set | Logger | Reading | Reason | Left out | Flights |\n|---|---|---|---|---:|---:|\n",
    );
    let sets = made.sets.iter().map(|set| (set.set, &set.by_rule));
    for (set, rows) in std::iter::once((Set::Calibration, &made.calibration_by_rule)).chain(sets) {
        for row in rows {
            let _ = writeln!(
                page,
                "| {} | {} | {} | `{}` | {} | {} |",
                title(set),
                row.logger,
                row.quantity.name(),
                row.reason,
                row.withheld,
                row.flights
            );
        }
    }
}

/// The page's section on the smoother held to each set's truth (M7.2d).
fn smoother_section(page: &mut String, sets: &[SmootherSet], cards: &[Card]) {
    page.push_str(
        "\n## The smoother against the truth\n\n\
         Each flight's own log smoothed (`hpr_flightdata::smoother`, M7.2d, ADR-300) and its \
         height above the pad and vertical speed compared with the truth's at burnout, the top \
         vertical speed, apogee and one moment drawn per flight, of those its log holds. Each cell gives the \
         share of flights whose truth lies inside the smoother's 90% interval, then how many lay below and \
         above it. A cell **fails** when the lower edge of the 99.9% Clopper–Pearson band on \
         either side's miss share is above 5%. Logs without a barometer are withheld, and so are \
         the few whose file starts too late in the climb to start a track from.\n\n",
    );
    let header = |page: &mut String| {
        page.push_str("| Moment | State |");
        for s in sets {
            let _ = write!(page, " {} |", title(s.set));
        }
        page.push_str("\n|---|---|");
        for _ in sets {
            page.push_str("---:|");
        }
        page.push('\n');
    };
    let rows = |page: &mut String,
                pick: &dyn Fn(&SmootherSet) -> &[smoothed::Cell],
                show: fn(&smoothed::Cell) -> String| {
        let Some(first) = sets.first() else { return };
        for (k, c) in pick(first).iter().enumerate() {
            let _ = write!(page, "| {} | {} |", c.moment.name(), c.state.name());
            for s in sets {
                let _ = write!(page, " {} |", pick(s).get(k).map_or_else(String::new, show));
            }
            page.push('\n');
        }
    };
    header(page);
    page.push_str("| Flights smoothed | |");
    for s in sets {
        let withheld: u64 = s.check.withheld.values().sum();
        let _ = write!(page, " {} |", s.check.flights - withheld);
    }
    page.push('\n');
    rows(page, &|s| &s.check.cells, cell_text);
    page.push_str(
        "\n### The standard errors\n\nThe median and the largest, of height in m and of speed in \
         m/s.\n\n",
    );
    header(page);
    rows(page, &|s| &s.check.cells, |c| {
        format!("{} / {}", number(c.median_sd), number(c.largest_sd))
    });
    page.push_str(
        "\n### By logger\n\nThe share inside the interval, each set's flights by logger.\n\n",
    );
    for s in sets {
        let _ = writeln!(page, "#### {}\n", title(s.set));
        page.push_str("| Moment | State |");
        for logger in s.check.by_logger.keys() {
            let _ = write!(page, " {logger} |");
        }
        page.push_str("\n|---|---|");
        for _ in s.check.by_logger.keys() {
            page.push_str("---:|");
        }
        page.push('\n');
        for (k, c) in s.check.cells.iter().enumerate() {
            let _ = write!(page, "| {} | {} |", c.moment.name(), c.state.name());
            for cells in s.check.by_logger.values() {
                let _ = write!(
                    page,
                    " {} |",
                    cells.get(k).map_or_else(String::new, cell_text)
                );
            }
            page.push('\n');
        }
        page.push('\n');
    }
    let _ = write!(
        page,
        "### Trusting the GNSS receiver from liftoff\n\n\
         The same flights, each log with a GNSS track smoothed again with its receiver trusted \
         from liftoff rather than once its speed agrees with the smoother's. A receiver lags a \
         climb, so this must fail. On some flights the receiver and the barometer then disagree \
         past their gates, both are taken back, and the estimate runs away: a track \
         whose speed passes {} m/s, Earth's escape speed, is withheld as diverged and \
         leaves the cells, which then count fewer flights than the check's.\n\n",
        crate::collection_errors::grouped(smoother::DIVERGED_SPEED_M_S as u32)
    );
    header(page);
    page.push_str("| Flights smoothed again | |");
    for s in sets {
        let _ = write!(page, " {} |", s.gnss_rerun);
    }
    page.push('\n');
    page.push_str("| Of them, withheld as diverged | |");
    for s in sets {
        let _ = write!(page, " {} |", s.gnss_diverged);
    }
    page.push('\n');
    rows(page, &|s| &s.gnss_from_liftoff, cell_text);
    page.push_str(
        "\n### Logs written from launch\n\n\
         The same flights, each log cut at the truth's liftoff, every sensor, as a logger that \
         writes only from launch would have written it on the same zero. Each is smoothed on an \
         assumed pad, and held as the check above is: it fails on a cell that fails, overall or \
         for a logger, or a log withheld with a barometer. Its standard errors and sums of samples \
         are held to two figures, the whole logs' to three, since CI's Linux runners read them in \
         another third figure's bin, for a cause not yet traced (ADR-308): a drift shows here only \
         past a second figure's edge.\n\n",
    );
    header(page);
    page.push_str("| Flights smoothed | |");
    for s in sets {
        let _ = write!(page, " {} |", s.launch_started.health.logs);
    }
    page.push_str("\n| Accelerometers set aside | |");
    for s in sets {
        let _ = write!(
            page,
            " {} |",
            s.launch_started.health.accelerometer_set_aside
        );
    }
    page.push_str("\n| Apogees past the reading's bound | |");
    for s in sets {
        let _ = write!(
            page,
            " {} |",
            s.launch_started.health.apogee_past_reading_bound
        );
    }
    page.push('\n');
    rows(page, &|s| &s.launch_started.cells, cell_text);
    page.push_str("\n### Health\n\nThe smoothed flights' health cards, summed.\n\n");
    let names: Vec<&String> = {
        let mut names: Vec<&String> = sets
            .iter()
            .flat_map(|s| s.check.health.sensors.keys())
            .collect();
        names.sort();
        names.dedup();
        names
    };
    page.push_str("| |");
    for s in sets {
        let _ = write!(page, " {} |", title(s.set));
    }
    page.push_str("\n|---|");
    for _ in sets {
        page.push_str("---:|");
    }
    page.push('\n');
    let line = |page: &mut String, name: &str, value: &dyn Fn(&SmootherSet) -> String| {
        let _ = write!(page, "| {name} |");
        for s in sets {
            let _ = write!(page, " {} |", value(s));
        }
        page.push('\n');
    };
    for name in names {
        let get = |s: &SmootherSet| {
            s.check
                .health
                .sensors
                .get(name)
                .cloned()
                .unwrap_or_default()
        };
        line(page, &format!("{name}: logs"), &|s| get(s).logs.to_string());
        line(
            page,
            &format!("{name}: samples rejected / logged / not weighed"),
            &|s| {
                let t = get(s);
                format!("{} / {} / {}", t.rejected, t.samples, t.unweighed)
            },
        );
        line(page, &format!("{name}: logs with a rejection"), &|s| {
            get(s).logs_rejecting.to_string()
        });
        line(page, &format!("{name}: resets"), &|s| {
            get(s).resets.to_string()
        });
    }
    line(page, "GNSS receivers trusted", &|s| {
        s.check.health.gnss_trusted.to_string()
    });
    line(page, "Transonic spans de-weighted", &|s| {
        s.check.health.transonic_spans.to_string()
    });
    line(page, "Charge spans de-weighted", &|s| {
        s.check.health.charge_spans.to_string()
    });
    line(page, "Steps the pass back kept forward", &|s| {
        s.check.health.unsmoothed_steps.to_string()
    });
    page.push_str("\n### A health card for each logger\n\nEach logger's first smoothed flight in the tuning set; times are on the log's clock.\n");
    for card in cards {
        let _ = write!(
            page,
            "\n**{}**, flight {}:\n\n```text\n{}```\n",
            card.logger, card.flight, card.card
        );
    }
}

/// How many of [`Quantity::ALL`]'s readings, from its start, are the height track's.
const HEIGHT_READINGS: usize = 7;

/// The page's section on the readings' errors over the tuning set, and the top accelerations
/// against their parts' ranges.
fn errors_section(page: &mut String, errors: &[Errors], tops: &Tops) {
    page.push_str(
        "\n## Errors on the tuning set\n\n\
         Each reading's errors, the reading less the truth, over every tuning flight and every \
         log above together, beside the mean bound the readings stated. Each error is held to its \
         own reading's bound, which differs from flight to flight and log to log, so the least or \
         the most may pass the mean bound; the mean is for scale, and is given at the decimal \
         place of the larger of the least and the most to three figures, the digits every \
         platform shares. A canopy's rates are compared with the truth over the span the reader \
         chose, its leg's ends, so an opening read early or late shows in the opening's error, \
         not in the rates'. A floor, a burnout from the \
         speed's peak or a clipped top acceleration, is apart: it holds while it is no more than \
         its bound above the truth, and may lie any amount below it.\n\n\
         | Reading | Given | Mean error | Least | Most | Mean bound |\n\
         |---|---:|---:|---:|---:|---:|\n",
    );
    for row in errors {
        let name = if row.floor {
            format!("{}, a floor", row.quantity.name())
        } else {
            row.quantity.name().to_owned()
        };
        let unit = row.quantity.unit();
        match &row.spread {
            Some(spread) => {
                let _ = writeln!(
                    page,
                    "| {name} | {} | {} {unit} | {} {unit} | {} {unit} | {} {unit} |",
                    row.given,
                    number(spread.mean_error),
                    number(spread.least_error),
                    number(spread.most_error),
                    number(spread.mean_bound),
                );
            }
            None => {
                let _ = writeln!(page, "| {name} | {} | none finite | | | |", row.given);
            }
        }
    }
    tops_paragraph(page, tops);
}

/// The paragraph on the top accelerations against their parts' ranges.
fn tops_paragraph(page: &mut String, tops: &Tops) {
    let Some(nearest) = &tops.nearest else {
        page.push_str("\nNo tuning flight's logger has an accelerometer.\n");
        return;
    };
    let reach = match tops.reaching {
        0 => "No tuning flight's true top acceleration reaches the range its own part clips at"
            .to_owned(),
        1 => "1 tuning flight's true top acceleration reaches the range its own part clips at"
            .to_owned(),
        n => format!(
            "{n} tuning flights' true top accelerations reach the range their own parts clip at"
        ),
    };
    let _ = write!(
        page,
        "\n{reach}: the nearest, flight {}'s on its {} logger, comes to {} of it. ",
        nearest.flight,
        nearest.profile,
        number(nearest.share)
    );
    if let Some(lower) = &tops.lower {
        let _ = write!(
            page,
            "With {}, {} of the {} flights logged so have a true top that reaches that range, and \
             {} don't. ",
            lower.log,
            lower.reaching,
            lower.flights,
            lower.flights - lower.reaching
        );
    }
    let seldom = tops.floors.sampled_too_seldom;
    if tops.clipped.is_empty() && seldom == 0 {
        page.push_str("No top was read as a floor.\n");
        return;
    }
    let _ = writeln!(
        page,
        "Tops read as floors: {}; clipped at the part's range, {}; held flat at the top, {}; \
         where the accelerometer holds the thrust only in part, with no start or no end to it, {}; \
         sampled too seldom to be sure of the motor's peak, {seldom}.",
        tops.clipped.len() as u64 + seldom,
        tops.floors.at_range,
        tops.floors.flat,
        tops.floors.thrust_in_part
    );
    // Each cause's tops, by log and logger, in the order first met.
    for (cause, words) in [
        ("range", "Clipped at the part's range"),
        ("flat", "Held flat at the top"),
        ("thrust_in_part", "The thrust held in part"),
        ("other", "Clipped otherwise"),
    ] {
        let mut groups: Vec<((&str, &str), Vec<String>)> = Vec::new();
        for c in tops.clipped.iter().filter(|c| c.cause == cause) {
            let key = (c.log.as_str(), c.profile.as_str());
            match groups.iter_mut().find(|(k, _)| *k == key) {
                Some((_, flights)) => flights.push(c.flight.to_string()),
                None => groups.push((key, vec![c.flight.to_string()])),
            }
        }
        if !groups.is_empty() {
            let each: Vec<String> = groups
                .iter()
                .map(|((log, profile), flights)| {
                    format!("{log}, {profile} flights {}", flights.join(", "))
                })
                .collect();
            let _ = writeln!(page, "\n{words}: {}.", each.join("; "));
        }
    }
}

/// The page's section on the flight-log readings held to their bounds.
fn readings_section(page: &mut String, tallies: &[Tally]) {
    let _ = write!(
        page,
        "\n## Readings within their bounds\n\n\
         Each tuning flight logged by its own logger, then again at every rate and step of the \
         grid, from 500 to half a sample a second and from no step to 100 Pa, with its own \
         logger's accelerometer at 500, 100 and 20 Hz and, where its part can be, {}, so that \
         some tops clip at the part's range and the rest don't, and cropped as loggers start \
         their logs, and read by `hpr_flightdata::readings` (M7.2b, M7.2c). Each cell gives how \
         many of the flights' readings were given, then the largest share of its bound an error \
         took: 1 is the bound, and `cargo xtask synthetic` fails above it. The JSON names each \
         worst flight, its error and its bound. What is method and what is measured: \
         `docs/physics/log-readings.md`.\n\n",
        held::lower_range_name().trim_start_matches("its accelerometer ")
    );
    let mut logs: Vec<&str> = Vec::new();
    for tally in tallies {
        if !logs.contains(&tally.log.as_str()) {
            logs.push(&tally.log);
        }
    }
    // Two tables, the height track's readings and then the accelerometer's and the canopies',
    // so neither runs wider than a page.
    let (heights, rest) = Quantity::ALL.split_at(HEIGHT_READINGS);
    for (title, quantities) in [
        ("The height track's readings", heights),
        ("The accelerometer's readings and the canopies'", rest),
    ] {
        let _ = write!(page, "### {title}\n\n| Log |");
        for quantity in quantities {
            let _ = write!(page, " {} |", quantity.name());
        }
        page.push_str("\n|---|");
        for _ in quantities {
            page.push_str("---:|");
        }
        page.push('\n');
        for log in &logs {
            let _ = write!(page, "| {log} |");
            for quantity in quantities {
                let cell = tallies
                    .iter()
                    .find(|tally| tally.log == *log && tally.quantity == *quantity)
                    .map_or_else(
                        || "none".to_owned(),
                        |tally| match &tally.worst {
                            Some(worst) => format!("{}, {}", tally.given, number(worst.share)),
                            None => tally.given.to_string(),
                        },
                    );
                let _ = write!(page, " {cell} |");
            }
            page.push('\n');
        }
        page.push('\n');
    }
    page.push_str(
        "### Readings withheld\n\n\
         Each reading withheld, by reason; beside them, a drogue or a main's opening that the \
         truth has none of, on a flight that came down under one canopy or none, as none to \
         read.\n\n",
    );
    let withheld: Vec<(&Tally, String, u64)> = tallies
        .iter()
        .flat_map(|tally| {
            let absent =
                (tally.absent > 0).then(|| (tally, "none to read".to_owned(), tally.absent));
            tally
                .withheld
                .iter()
                .map(move |(reason, count)| {
                    let code = code(reason);
                    (tally, format!("`{code}`"), *count)
                })
                .chain(absent)
        })
        .collect();
    if withheld.is_empty() {
        page.push_str("None was withheld.\n");
    } else {
        page.push_str("| Log | Reading | Reason | Flights |\n|---|---|---|---:|\n");
        for (tally, code, count) in withheld {
            let _ = writeln!(
                page,
                "| {} | {} | {code} | {count} |",
                tally.log,
                tally.quantity.name()
            );
        }
    }
}

/// The synthetic flights' slice takes every 21st flight of each set (M0.16a1, ADR-149 amended):
/// 10 of the tuning set's 200, 48 each of sets A and B, 96 of the calibration set's 2,000. The step
/// is odd because the tuning and calibration sets give their odd flights set B's model: an even
/// one would hold none of them.
const SLICE_EVERY: u64 = 21;

/// The slice's `about` line.
const SLICE_ABOUT: &str = "The synthetic flights' slice (M0.16a1, ADR-149 amended): every 21st \
                           flight of each set, a line for each thing the census makes of it, \
                           written by `cargo xtask synthetic`; `--slice` holds it.";

/// The slice's path under the repository.
fn slice_path(root: &Path) -> std::path::PathBuf {
    root.join(format!("{REPORT}.slice.json"))
}

/// What the slice makes of one flight: its lines, and what the census's per-flight rules read.
struct SliceFlight {
    /// The slice's record of it.
    flight: crate::slice::Flight,
    /// Its logs' readings, for a tuning flight that flew.
    outcomes: Option<held::FlightOutcomes>,
    /// Its smoother's checks (whole, then written from launch), for a census flight that flew.
    smoothed: Option<(Checked, Checked)>,
    /// What its log says of the readings that state an interval, for a flight of set A, B or the
    /// calibration set.
    said: Option<FlightSaid>,
    /// Why it didn't fly, if it didn't.
    not_flown: Option<String>,
}

/// Where a truth falls against its interval.
fn side(below: bool, above: bool) -> &'static str {
    match (below, above) {
        (true, true) => "both",
        (true, false) => "below",
        (false, true) => "above",
        (false, false) => "inside",
    }
}

/// A smoother's check of one log as a line: each moment's state, its error over its standard
/// deviation and where its truth falls.
fn smoother_line(what: &str, check: &Checked) -> String {
    let mut line = format!("{what}: {}", check.profile.name());
    if let Some(reason) = check.withheld {
        let _ = write!(line, ", withheld ({reason:?})");
        return line;
    }
    let _ = write!(line, ", gnss {}", if check.has_gnss { "yes" } else { "no" });
    if let Some(health) = &check.health {
        // What the census's health tally counts of the log (`smoothed::HealthTally`).
        let yes = |b: bool, y: &str, n: &str| if b { y.to_owned() } else { n.to_owned() };
        let _ = write!(
            line,
            "; {}, {}, {}, {}, {} transonic and {} charge spans, {} steps unsmoothed",
            yes(health.assumed_pad, "pad assumed", "pad seen"),
            yes(
                health.accelerometer_set_aside,
                "accelerometer set aside",
                "accelerometer kept"
            ),
            yes(
                health.apogee_past_reading_bound,
                "apogee past the reading's bound",
                "apogee within the reading's bound"
            ),
            yes(
                health.gnss_trusted_s.is_some(),
                "GNSS trusted",
                "GNSS not trusted"
            ),
            health
                .deweighted
                .iter()
                .filter(|s| matches!(s.why, hpr_flightdata::smoother::Deweighted::Transonic))
                .count(),
            health
                .deweighted
                .iter()
                .filter(|s| matches!(s.why, hpr_flightdata::smoother::Deweighted::Charge))
                .count(),
            health.unsmoothed_steps
        );
        for sensor in &health.sensors {
            let _ = write!(
                line,
                "; {} {} samples, {} rejected, {} unweighed, {} resets",
                sensor.sensor.name(),
                sensor.samples,
                sensor.rejected,
                sensor.unweighed,
                sensor.resets
            );
        }
    }
    for (moment, state, compared) in &check.compared {
        let _ = write!(
            line,
            "; {} {} {} {}",
            moment.name(),
            state.name(),
            crate::slice::share(compared.error / compared.sd),
            side(compared.truth_below(), compared.truth_above())
        );
    }
    line
}

/// A reading's outcome in one log, as a line holds it.
fn outcome_text(outcome: &Outcome) -> String {
    match outcome {
        Outcome::Given { error, bound } => format!(
            "{} of {}",
            crate::slice::share(error / bound),
            crate::slice::figures(*bound)
        ),
        Outcome::Floor {
            error,
            bound,
            clip,
            thrust_in_part,
        } => format!(
            "floor {} of {}{}{}",
            crate::slice::share(error / bound),
            crate::slice::figures(*bound),
            clip.map_or(String::new(), |clip| format!(" clip {clip:?}")),
            if *thrust_in_part {
                " thrust in part"
            } else {
                ""
            }
        ),
        Outcome::Withheld(reason) => format!("withheld ({reason:?})"),
        Outcome::Absent => "absent".to_owned(),
    }
}

/// What one log's readings say of the readings that state an interval, as a line holds it.
fn said_text(said: &intervals::Said) -> String {
    use intervals::Said;
    let floor = |what: &str, c: &hpr_forensics::synthetic::intervals::ComparedFloor| {
        format!(
            "{what} {} {}",
            crate::slice::share(c.share()),
            if c.below(c.low) { "below" } else { "inside" }
        )
    };
    match said {
        Said::Stated(c) => format!(
            "{} {}",
            crate::slice::share((c.reading - c.truth) / c.bound),
            side(
                c.truth.is_nan() || c.truth < c.interval.low,
                c.truth.is_nan() || c.truth > c.interval.high
            )
        ),
        Said::Floor(c) => floor("floor", c),
        Said::PastClip(c) => floor("past clip", c),
        Said::Unstated => "unstated".to_owned(),
        Said::StartsInThrust => "starts in the thrust".to_owned(),
        Said::WholeAtClip => "whole at clip".to_owned(),
        Said::WholePastClip => "whole past clip".to_owned(),
        Said::Absent => "absent".to_owned(),
        Said::Withheld(reason) => format!("withheld ({reason:?})"),
    }
}

/// Flies one flight of the slice and makes everything the census makes of it.
fn slice_flight(flyer: &mut Flyer, set: Set, index: u64) -> Result<SliceFlight, String> {
    let mut slice = SliceFlight {
        flight: crate::slice::Flight {
            set: set.name().to_owned(),
            index,
            made: Vec::new(),
        },
        outcomes: None,
        smoothed: None,
        said: None,
        not_flown: None,
    };
    match flyer.flight(set, index) {
        Ok(flight) => slice_lines(&mut slice, &flight)?,
        Err(error) => {
            slice.not_flown = Some(error.to_string());
            slice.flight.made = vec![format!("not flown: {error}")];
        }
    }
    Ok(slice)
}

/// What the census makes of `flight`, in `slice`.
fn slice_lines(
    slice: &mut SliceFlight,
    flight: &hpr_forensics::synthetic::Flight,
) -> Result<(), String> {
    let (set, index) = (flight.draw.set, flight.draw.index);
    let mut made = Vec::new();

    let f = crate::slice::figures;
    match census::Row::of(flight) {
        Ok(row) => made.push(format!(
            "flight: {}, {}, {} model, apogee {} m, top Mach {}, top speed {} m/s, flight time \
             {} s, wind {} m/s, rail {} deg, elevation {} m, air {} K",
            row.design,
            row.logger,
            if row.other_model { "B's" } else { "HPR Sim's" },
            f(row.apogee_m),
            f(row.top_mach),
            f(row.top_speed_m_s),
            f(row.flight_time_s),
            f(row.wind_m_s),
            f(row.tilt_deg),
            f(row.elevation_m),
            f(row.temperature_offset_k)
        )),
        // The census leaves such a flight out of its counts, but still reads and smooths it.
        Err(error) => made.push(format!("flight: not counted: {error}")),
    }
    if set == Set::Tuning {
        let logs = held::logs(flight, set.seed(), index).map_err(|e| e.to_string())?;
        let outcomes: Vec<(String, Vec<(Quantity, Outcome)>)> = logs
            .iter()
            .map(|(name, log)| (name.clone(), held::outcomes(flight, log)))
            .collect();
        for (name, readings) in &outcomes {
            let mut line = format!("readings, {name}:");
            for (quantity, outcome) in readings {
                let _ = write!(line, " {} {};", quantity.name(), outcome_text(outcome));
            }
            made.push(line);
        }
        let top = |x: Option<f64>| x.map_or("none".to_owned(), f);
        made.push(format!(
            "tops: over its range {}, over the lower range {}",
            top(held::top_over_range(flight)),
            top(held::top_over_lower_range(flight))
        ));
        slice.outcomes = Some((index, outcomes));
    }
    if Set::ALL.contains(&set) {
        let check = smoothed::check(flight, Options::default());
        made.push(smoother_line("smoother", &check));
        if check.has_gnss && check.withheld.is_none() {
            let trusted = Options {
                gnss_trust: GnssTrust::FromLiftoff,
            };
            made.push(smoother_line(
                "smoother, GNSS from liftoff",
                &smoothed::check(flight, trusted),
            ));
        }
        let written = smoothed::launch_started(flight);
        let launch = smoothed::check_log(flight, &written, Options::default());
        made.push(smoother_line("smoother, written from launch", &launch));
        slice.smoothed = Some((check, launch));
    }
    if [Set::Calibration, Set::A, Set::B].contains(&set) {
        let said = intervals::said(set.seed(), index, flight).map_err(|e| e.to_string())?;
        let mut line = format!(
            "intervals: {}, air {} K:",
            said.logger,
            f(said.air_offset_k)
        );
        for (quantity, s) in &said.said {
            let _ = write!(line, " {} {};", quantity.name(), said_text(s));
        }
        made.push(line);
        slice.said = Some(said);
    }
    slice.flight.made = made;
    Ok(())
}

/// Flies the slice's flights of `sets` on every core: the slice, and what breaks the rules the
/// census holds every flight to.
fn make_slice(
    sets: &[Set],
    files: &DesignFiles,
) -> Result<(crate::slice::Slice, Vec<String>), String> {
    let jobs: Vec<(Set, u64)> = EVERY_SET
        .iter()
        .filter(|set| sets.contains(set))
        .flat_map(|&set| {
            crate::slice::indices(set.count(), SLICE_EVERY)
                .into_iter()
                .map(move |index| (set, index))
        })
        .collect();
    let flights = crate::slice::on_cores(
        &jobs,
        |(set, index)| format!("{} flight {index}", set.name()),
        || Flyer::new(files.clone()),
        |flyer, &(set, index)| slice_flight(flyer, set, index),
    )?;
    let mut broken = Vec::new();
    // The readings: none past its bound (M7.2b).
    let outcomes: Vec<held::FlightOutcomes> =
        flights.iter().filter_map(|f| f.outcomes.clone()).collect();
    if !outcomes.is_empty() {
        let tallies = held::tally(&outcomes);
        broken.extend(misses(&tallies));
        broken.extend(lost_to_a_transient(&tallies));
    }
    // The smoother (M7.2d): no log withheld with a barometer, no step it couldn't smooth, and
    // written from launch, each log on the pad it assumes and withheld as the whole log was.
    for set in Set::ALL.into_iter().filter(|set| sets.contains(set)) {
        let checks: Vec<&(Checked, Checked)> = flights
            .iter()
            .filter(|f| f.flight.set == set.name())
            .filter_map(|f| f.smoothed.as_ref())
            .collect();
        let whole = smoothed::tally(&checks.iter().map(|(c, _)| c.clone()).collect::<Vec<_>>());
        let launch = smoothed::tally(&checks.iter().map(|(_, l)| l.clone()).collect::<Vec<_>>());
        let name = set.name();
        if whole.lost() > 0 || launch.lost() > 0 {
            broken.push(format!(
                "{name}: logs withheld with a barometer: {:?} whole, {:?} written from launch",
                whole.withheld, launch.withheld
            ));
        }
        if whole.health.unsmoothed_steps > 0 || launch.health.unsmoothed_steps > 0 {
            broken.push(format!("{name}: steps the pass back couldn't smooth"));
        }
        if launch.health.assumed_pad != launch.health.logs {
            broken.push(format!(
                "{name}, written from launch: {} of {} smoothed logs on an assumed pad",
                launch.health.assumed_pad, launch.health.logs
            ));
        }
        if launch.withheld != whole.withheld || launch.flights != whole.flights {
            broken.push(format!(
                "{name}, written from launch: {} logs withheld {:?}, where {} whole logs were {:?}",
                launch.flights, launch.withheld, whole.flights, whole.withheld
            ));
        }
    }
    // Every flight flies: the smoother's check fails a set with a flight not flown, and the
    // intervals' a draw that doesn't fly.
    for flight in &flights {
        if let Some(why) = &flight.not_flown {
            broken.push(format!(
                "{} flight {}: not flown: {why}",
                flight.flight.set, flight.flight.index
            ));
        }
    }
    // The intervals (M7.2e): none leaves a reading out but by its rule.
    for set in [Set::Calibration, Set::A, Set::B] {
        if !sets.contains(&set) {
            continue;
        }
        let of_set: Vec<&SliceFlight> = flights
            .iter()
            .filter(|f| f.flight.set == set.name())
            .collect();
        let said: Vec<FlightSaid> = of_set.iter().filter_map(|f| f.said.clone()).collect();
        broken.extend(dropped(set, &said));
    }
    let slice = crate::slice::Slice {
        about: SLICE_ABOUT.to_owned(),
        every: SLICE_EVERY,
        flights: flights.into_iter().map(|f| f.flight).collect(),
    };
    Ok((slice, broken))
}

/// `made`'s flights in place of the committed slice's flights of `sets`, the rest kept, in the
/// census's order of sets: what a check of some sets compares.
fn slice_onto(
    committed: crate::slice::Slice,
    made: crate::slice::Slice,
    sets: &[Set],
) -> crate::slice::Slice {
    let mut flights = Vec::new();
    for set in EVERY_SET {
        if sets.contains(&set) {
            flights.extend(made.flights.iter().filter(|f| f.set == set.name()).cloned());
        } else {
            flights.extend(
                committed
                    .flights
                    .iter()
                    .filter(|f| f.set == set.name())
                    .cloned(),
            );
        }
    }
    crate::slice::Slice {
        about: made.about,
        every: made.every,
        flights,
    }
}

/// `cargo xtask synthetic --slice`: the slice's flights flown, held to the committed slice and
/// to the census's per-flight rules; the committed report read and its page rendered from it.
fn check_slice(root: &Path, files: &DesignFiles, held: crate::slice::Held) -> Result<(), String> {
    let json_path = root.join(format!("{REPORT}.json"));
    let page_path = root.join(format!("{REPORT}.md"));
    let committed = fs::read_to_string(&json_path)
        .map_err(|error| format!("{}: {error}", json_path.display()))?;
    let report: Report = serde_json::from_str(&committed)
        .map_err(|error| format!("{}: {error}", json_path.display()))?;
    let mut problems = Vec::new();
    // The JSON reads and writes back, and the page is what it renders: what a slice can't fly,
    // it still holds the committed files to.
    let json = serde_json::to_string_pretty(&report).map_err(|e| e.to_string())? + "\n";
    if committed.replace("\r\n", "\n") != json {
        problems.push(difference(&json_path, &committed, &json));
    }
    match fs::read_to_string(&page_path) {
        Ok(page) if page.replace("\r\n", "\n") == markdown(&report) => {}
        Ok(page) => problems.push(difference(&page_path, &page, &markdown(&report))),
        Err(error) => problems.push(format!("{}: {error}", page_path.display())),
    }
    let (made, broken) = make_slice(&EVERY_SET, files)?;
    problems.extend(broken);
    let path = slice_path(root);
    problems.extend(crate::slice::compare(&path, &made, held));
    if !problems.is_empty() {
        return Err(format!(
            "the synthetic flights' slice doesn't hold; run `cargo xtask synthetic` and commit \
             what it writes if the change is meant:\n{}",
            problems.join("\n")
        ));
    }
    println!(
        "the slice's {} flights reproduce {REPORT}.slice.json {} and keep the census's rules; \
         {REPORT}.json reads and renders {REPORT}.md",
        made.flights.len(),
        crate::slice::held_text(held)
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The committed report as a `--check` reads it.
    fn committed() -> (Report, String) {
        let root = crate::designs::root().unwrap();
        let path = root.join(format!("{REPORT}.json"));
        let text = fs::read_to_string(path).unwrap().replace("\r\n", "\n");
        (serde_json::from_str(&text).unwrap(), text)
    }

    /// What `set`'s flights would make if they reproduced `report`.
    fn made_as(report: &Report, set: Set) -> Made {
        let in_set = |wanted: Set| set == wanted;
        Made {
            tuning: in_set(Set::Tuning).then(|| TuningMade {
                readings: report.readings.clone(),
                errors: report.errors.clone(),
                tops: report.tops.clone(),
                cards: report.cards.clone(),
            }),
            census: report
                .sets
                .iter()
                .filter(|c| c.set == set)
                .cloned()
                .collect(),
            smoother: report
                .smoother
                .iter()
                .filter(|s| s.set == set)
                .cloned()
                .collect(),
            calibration: in_set(Set::Calibration).then(|| CalibrationMade {
                flights: report.intervals.calibration_flights,
                withheld: report.intervals.calibration_withheld,
                by_rule: report.intervals.calibration_by_rule.clone(),
                shares: report.intervals.shares.clone(),
                floor_shares: report.intervals.floor_shares.clone(),
                known_air_shares: report.intervals.known_air_shares.clone(),
            }),
            tests: report
                .intervals
                .sets
                .iter()
                .filter(|t| t.set == set)
                .cloned()
                .collect(),
        }
    }

    /// The text a check on `sets` compares with the committed file, when what's committed is
    /// `committed` and the flights make what `truth` holds.
    fn compared(committed: &Report, truth: &Report, sets: &[Set]) -> String {
        let mut report = committed.clone();
        for &set in sets {
            made_as(truth, set).onto(&mut report);
        }
        serde_json::to_string_pretty(&report).unwrap() + "\n"
    }

    /// `--smoother` takes the calibration set as well as the census's three, and refuses any
    /// other name or none (#1595).
    #[test]
    fn the_smoothers_probe_takes_the_calibration_set() {
        assert_eq!(probe_set(Some("calibration")), Ok(Set::Calibration));
        assert_eq!(probe_set(Some("tuning")), Ok(Set::Tuning));
        assert_eq!(probe_set(Some("a")), Ok(Set::A));
        assert_eq!(probe_set(Some("b")), Ok(Set::B));
        for wrong in [Some("pair-a"), Some("Calibration"), None] {
            let error = probe_set(wrong).unwrap_err();
            assert!(error.contains("tuning, a, b or calibration"), "{error}");
        }
    }

    /// The flattering-side check on the committed report: no band of the day's air has more
    /// than 1 in 20 truths above a corrected reading's interval on sets A and B together, the
    /// cold band's apogee height 11 of 292. Three more above on set A, 14 of 292, still pass, as
    /// 14 × 20 is under 292; a fourth, 15 of 292, fails by name. The check is by whole counts,
    /// so it sees a lean that ADR-257's wide band for one band's counts lets through. On one
    /// set alone it says nothing.
    #[test]
    fn more_than_1_in_20_truths_above_a_corrected_interval_is_a_problem() {
        use intervals::AirBand;
        let (report, _) = committed();
        let made = report.intervals;
        assert_eq!(known_air_above_problems(&made), Vec::<String>::new());
        let height = intervals::KNOWN_AIR
            .iter()
            .position(|&q| q == Quantity::ApogeeHeight)
            .unwrap();
        let cold = known_air_above(&made)
            .into_iter()
            .find(|&(q, band, _, _)| q == Quantity::ApogeeHeight && band == AirBand::Cold)
            .unwrap();
        assert_eq!((cold.2, cold.3), (11, 292));
        let moved = |more: u64| {
            let mut made = made.clone();
            let counts = made.sets[0].known_air[height]
                .check
                .by_air
                .get_mut(&AirBand::Cold)
                .unwrap();
            counts.inside -= more;
            counts.above += more;
            made
        };
        assert_eq!(known_air_above_problems(&moved(3)), Vec::<String>::new());
        let problems = known_air_above_problems(&moved(4));
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(
            problems[0].starts_with(
                "apogee height with the day's air, days colder than −10 K: the truth lies above \
                 the interval on 15 of 292 readings"
            ),
            "{problems:?}"
        );
        assert!(problems[0].ends_with("the flattering side"), "{problems:?}");
        // One set alone is half the pool: no verdict.
        let mut one = moved(3);
        one.sets.truncate(1);
        assert_eq!(known_air_above_problems(&one), Vec::<String>::new());
        // A band neither set compares a reading in is not passed for having none above.
        let mut empty = made.clone();
        for set in &mut empty.sets {
            set.known_air[height].check.by_air.remove(&AirBand::Cold);
        }
        let problems = known_air_above_problems(&empty);
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(
            problems[0].starts_with(
                "apogee height with the day's air, days colder than −10 K: no reading is \
                 compared"
            ),
            "{problems:?}"
        );
    }

    /// The corrected readings' probes are pooled on four sets: A, B and a second seed of each, each
    /// checked on its own first. A probe that passes on all four is a problem, by name.
    #[test]
    fn a_corrected_readings_probes_are_counted_on_four_sets() {
        let (report, _) = committed();
        let made = report.intervals;
        assert_eq!(pooled_probe_problems(&made), Vec::<String>::new());
        let given = |made: &Intervals| -> Vec<u64> {
            let probes = known_air_probes(made);
            probes.iter().map(|(_, _, t)| t.counts.given).collect()
        };
        let mut two = made.clone();
        for set in &mut two.sets {
            assert_eq!(set.known_air_again.len(), intervals::KNOWN_AIR.len());
            assert!(set.known_air_again.iter().all(|c| c.holds));
            let own = |checks: &[IntervalCheck]| checks[0].check.test.counts.given;
            // As many flights of the same model, so near as many heights, but not the same ones.
            let (one, again) = (own(&set.known_air), own(&set.known_air_again));
            assert!(one.abs_diff(again) < 60, "{one} and {again}");
            assert_ne!(set.known_air, set.known_air_again);
            set.known_air_again.clear();
        }
        for (four, two) in given(&made).iter().zip(given(&two)) {
            assert!(
                *four > two * 9 / 5 && *four < two * 11 / 5,
                "{four} and {two}"
            );
        }
        // Its flights are judged for the probes with the rest, and state no verdict alone.
        let mut again = made.sets.iter().flat_map(|s| &s.known_air_again);
        assert!(again.all(|c| c.probe_passes.is_empty()));
        // Every probe's counts made a true 90% interval's, which pass: every probe is named but `PROBE_PASSES`.
        let mut blunt = made.clone();
        for set in &mut blunt.sets {
            for check in set.known_air.iter_mut().chain(&mut set.known_air_again) {
                for probe in check.check.probes.values_mut() {
                    let tail = probe.counts.given / 20;
                    probe.counts = intervals::Counts {
                        below: tail,
                        inside: probe.counts.given - 2 * tail,
                        above: tail,
                        ..probe.counts
                    };
                }
            }
        }
        let problems = pooled_probe_problems(&blunt);
        assert_eq!(problems.len(), 8, "{problems:?}");
        assert!(
            problems[0].contains("still pass on the four sets together"),
            "{problems:?}"
        );
        let named = |p: &String| p.starts_with("top speed's") && p.contains("narrowed");
        assert!(!problems.iter().any(named), "{problems:?}");
    }

    /// The committed report still needs [`PROBE_PASSES`]: the top speed's interval narrowed to 0.8 passes on the four sets
    /// together, no other probe does, and the page says so.
    #[test]
    fn the_top_speeds_narrowed_probe_still_passes() {
        let (report, _) = committed();
        for (quantity, probe, test) in known_air_probes(&report.intervals) {
            assert_eq!(
                test.passes(),
                (quantity, probe) == PROBE_PASSES,
                "take PROBE_PASSES out if its probe fails: {} {}, {:?}",
                quantity.name(),
                probe.name(),
                test.counts
            );
        }
        assert!(markdown(&report).contains("| top speed | 75 / 983 / 54, **passes** |"));
    }

    /// The interval's own test sees the flights the probes doubled: a lower limit set too high, whose
    /// 24 below, 234 inside and 12 above of 270 pass on each set, fails on the four together, and so
    /// does an upper limit set too low, the flattering side, with the two tails the other way round. And an
    /// upper limit at the 95/95 rank is held to 1 in 20 truths above it on the second seeds too: 14 of
    /// 158 cold days on one of them passes its test there, and is a problem by name.
    #[test]
    fn a_corrected_reading_too_narrow_on_four_sets_together_is_a_problem() {
        use intervals::{AirBand, Counts};
        let (report, _) = committed();
        let made = report.intervals;
        assert_eq!(known_air_pooled_problems(&made), Vec::<String>::new());
        let at = |wanted: Quantity| {
            intervals::KNOWN_AIR
                .iter()
                .position(|&q| q == wanted)
                .unwrap()
        };
        for (below, above) in [(24, 12), (12, 24)] {
            let counts = Counts {
                given: 270,
                below,
                inside: 234,
                above,
            };
            assert!(intervals::Test::of(counts).passes());
            let mut narrow = made.clone();
            for set in &mut narrow.sets {
                let k = at(Quantity::TopSpeed);
                set.known_air[k].check.test.counts = counts;
                set.known_air_again[k].check.test.counts = counts;
            }
            let problems = known_air_pooled_problems(&narrow);
            assert_eq!(problems.len(), 1, "{problems:?}");
            assert!(
                problems[0].starts_with(
                    "top speed's intervals with the day's air fail on the four sets together"
                ),
                "{problems:?}"
            );
        }
        let mut low = made.clone();
        let k = at(Quantity::ApogeeHeight);
        let counts = Counts {
            given: 158,
            below: 0,
            inside: 144,
            above: 14,
        };
        assert!(Coverage::AtLeast.holds(&intervals::Test::of(counts)));
        let by_air = &mut low.sets[0].known_air_again[k].check.by_air;
        by_air.insert(AirBand::Cold, counts);
        let problems = known_air_pooled_problems(&low);
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(
            problems[0].contains("of the second seeds, more than 1 in 20, the flattering side"),
            "{problems:?}"
        );
        // Every end at the 95/95 rank is held so, and no other: the top speed's on cold days and on days within
        // 10 K of standard are two (ADR-416's amendments), and on warm days it isn't.
        for (band, held) in [
            (AirBand::Cold, true),
            (AirBand::Middle, true),
            (AirBand::Warm, false),
        ] {
            let mut low = made.clone();
            let k = at(Quantity::TopSpeed);
            let by_air = &mut low.sets[0].known_air_again[k].check.by_air;
            by_air.insert(
                band,
                Counts {
                    given: 200,
                    below: 0,
                    inside: 170,
                    above: 30,
                },
            );
            let problems = known_air_pooled_problems(&low);
            assert_eq!(problems.len(), usize::from(held), "{problems:?}");
            assert!(
                problems.iter().all(|p| p.starts_with(&format!(
                    "top speed with the day's air, days {}: ",
                    band.name()
                ))),
                "{problems:?}"
            );
        }
    }

    /// A reading let through is named whole: the same flight's height, another flight's descent
    /// rate and the same flight of another set are each a problem still. And the committed report
    /// still withholds each second seed's one: once it is read, its name leaves `WITHHELD`.
    #[test]
    fn a_named_withheld_reading_is_let_through_and_no_other() {
        use hpr_flightdata::readings::Reason;
        use intervals::Said;
        let flight = |index: u64, quantity: Quantity| FlightSaid {
            known_air: Vec::new(),
            day_offset_k: 0.0,
            kept_s: 2.0,
            index,
            design: 0,
            logger: "perfectflite",
            air_offset_k: 0.0,
            said: vec![(quantity, Said::Withheld(Reason::EndsBeforeLanding))],
        };
        let named = flight(864, Quantity::DescentRate);
        assert_eq!(
            dropped(Set::PairB, std::slice::from_ref(&named)),
            [WITHHELD[1]]
        );
        let problems = |set, flights: &[FlightSaid]| withheld_against_the_rules(set, flights);
        assert_eq!(
            problems(Set::PairB, std::slice::from_ref(&named)),
            Vec::<String>::new()
        );
        assert_eq!(problems(Set::PairA, std::slice::from_ref(&named)).len(), 1);
        let others = [
            named,
            flight(864, Quantity::ApogeeHeight),
            flight(865, Quantity::DescentRate),
        ];
        assert_eq!(problems(Set::PairB, &others).len(), 2);

        let (report, _) = committed();
        for (set, second) in [(0, Set::PairA), (1, Set::PairB)] {
            let set = &report.intervals.sets[set];
            assert_eq!(set.set.second_seed(), Some(second));
            let descent = set
                .known_air_again
                .iter()
                .find(|c| c.check.quantity == Quantity::DescentRate)
                .unwrap();
            assert_eq!(
                descent.check.withheld.get(&Reason::EndsBeforeLanding),
                Some(&1),
                "take {}'s out of WITHHELD: its reading is read now",
                second.name()
            );
        }
    }

    /// Why [`WITHHELD`]'s flights show no landing, flown again: over each one's long fall the barometer's
    /// drift reads the ground past the height above the pad a landing is read within.
    #[test]
    fn two_readings_are_withheld_for_their_barometers_drift() {
        use hpr_flightdata::readings::{Reading, Reason, read};
        let files = design_files(&crate::designs::root().unwrap()).unwrap();
        let mut flyer = Flyer::new(files);
        for (set, index, within, ground) in [
            (Set::PairA, 421, "within 2.1 m of the pad", 3.3..3.4),
            (Set::PairB, 864, "within 2.3 m of the pad", 3.4..3.6),
        ] {
            let flight = flyer.flight(set, index).unwrap();
            let Reading::Withheld(withheld) = read(&flight.log).landing else {
                panic!(
                    "take {} flight {index} out of WITHHELD: its landing is read now",
                    set.name()
                );
            };
            assert_eq!(withheld.reason, Reason::EndsBeforeLanding);
            assert!(withheld.detail.contains(within), "{}", withheld.detail);
            // A meter of air at sea level weighs 12.0 Pa on each square meter: 1.225 kg/m³ times g.
            let logger = &flight.draw.logger;
            let drift_pa = logger.drift_pa_s * (logger.pad_s + flight.truth.events.landing_s);
            let ground_m = -drift_pa / (1.225 * 9.80665);
            assert!(ground.contains(&ground_m), "{ground_m}");
            // And it is what the log reads there: the median of its last 40 heights, over the pad's first.
            let mut last: Vec<f64> = flight
                .log
                .altitude_m
                .iter()
                .rev()
                .take(40)
                .copied()
                .collect();
            last.sort_by(f64::total_cmp);
            println!(
                "{} {index}: {ground_m} m of drift, {} m read",
                set.name(),
                last[20]
            );
        }
    }

    /// Sets A and B ask 90% of a corrected reading's interval, neither more nor less; a second seed
    /// asks at least 90%, and states no probe's verdict. Neither passes one too narrow.
    #[test]
    fn a_second_seed_takes_an_interval_too_wide_and_sets_a_and_b_do_not() {
        use hpr_flightdata::readings::Interval;
        use intervals::{Compared, Said};
        // In each band, so many truths below their interval, inside it and above it.
        let flights = |below: usize, inside: usize, above: usize| -> Vec<FlightSaid> {
            let truths = std::iter::repeat_n(-2.0, below)
                .chain(std::iter::repeat_n(0.0, inside))
                .chain(std::iter::repeat_n(2.0, above));
            [-12.0, 0.0, 12.0]
                .into_iter()
                .flat_map(|offset| truths.clone().map(move |truth| (offset, truth)))
                .zip(0..)
                .map(|((offset, truth), index)| FlightSaid {
                    known_air: Vec::new(),
                    day_offset_k: offset,
                    kept_s: 2.0,
                    index,
                    design: 0,
                    logger: "altos",
                    air_offset_k: offset,
                    said: vec![(
                        Quantity::ApogeeHeight,
                        Said::Stated(Compared {
                            reading: 0.0,
                            bound: 1.0,
                            interval: Interval {
                                low: -1.0,
                                high: 1.0,
                            },
                            truth,
                        }),
                    )],
                })
                .collect()
        };
        let run = |set: Set, coverage: Coverage, flights: &[FlightSaid]| {
            let mut broken = Vec::new();
            let check =
                known_air_check(set, coverage, Quantity::ApogeeHeight, flights, &mut broken);
            assert_eq!(check.holds, broken.is_empty(), "{broken:?}");
            check
        };
        let wide = flights(1, 154, 3);
        let on_b = run(Set::B, Coverage::Exactly, &wide);
        assert!(!on_b.holds && on_b.probe_passes.len() == 3);
        // Set A lets this reading hold too much as a whole, but no band of it.
        assert_eq!(HOLDS_TOO_MUCH, (Set::A, Quantity::ApogeeHeight));
        assert!(!run(Set::A, Coverage::Exactly, &wide).holds);
        let a_little_wide = flights(3, 152, 3);
        assert!(run(Set::A, Coverage::Exactly, &a_little_wide).holds);
        assert!(!run(Set::B, Coverage::Exactly, &a_little_wide).holds);
        let again = run(Set::PairA, Coverage::AtLeast, &wide);
        assert!(again.holds && again.probe_passes.is_empty());
        let true_one = flights(8, 142, 8);
        for set in [Set::A, Set::B] {
            assert!(run(set, Coverage::Exactly, &true_one).holds);
        }
        assert!(run(Set::PairA, Coverage::AtLeast, &true_one).holds);
        let narrow = flights(20, 118, 20);
        for set in [Set::A, Set::B] {
            assert!(!run(set, Coverage::Exactly, &narrow).holds);
        }
        assert!(!run(Set::PairA, Coverage::AtLeast, &narrow).holds);
    }

    /// The committed report still needs [`HOLDS_TOO_MUCH`]: on set A the corrected height's interval holds more truths than one of
    /// 90% may, and the page says so. No other corrected reading does on A or B, whole or in a band.
    #[test]
    fn the_corrected_height_holds_too_much_on_set_a() {
        let (report, _) = committed();
        for set in &report.intervals.sets {
            for c in &set.known_air {
                let named = (set.set, c.check.quantity) == HOLDS_TOO_MUCH;
                assert!(c.holds);
                assert_eq!(
                    c.check.test.passes(),
                    !named,
                    "take HOLDS_TOO_MUCH out if it passes: {:?}",
                    c.check.test.counts
                );
                assert_eq!(c.check.test.inside.low > intervals::INSIDE_SHARE, named);
                assert!(
                    c.check
                        .by_air
                        .values()
                        .all(|n| intervals::Test::of(*n).passes())
                );
            }
        }
        assert!(markdown(&report).contains(
            "| A | apogee height | 820 | **26 / 766 / 28** | 1 / 125 / 6 | 17 / 517 / 20 | 8 / 124 / 2 | 180 | allows at least 90% |"
        ));
    }

    #[test]
    fn the_committed_report_reads_back_to_its_own_bytes_and_page() {
        // A partial check leaves other sets' sections as it read them, so this is what lets it
        // compare bytes: a number the reader moved would fail every partial check.
        let (report, text) = committed();
        assert!(serde_json::to_string_pretty(&report).unwrap() + "\n" == text);
        let root = crate::designs::root().unwrap();
        let page = fs::read_to_string(root.join(format!("{REPORT}.md"))).unwrap();
        assert!(markdown(&report) == page.replace("\r\n", "\n"));
    }

    #[test]
    fn each_section_of_the_report_is_compared_by_its_own_set_and_no_other() {
        let (truth, text) = committed();
        for set in EVERY_SET {
            assert!(
                compared(&truth, &truth, &[set]) == text,
                "{}: reproducing changes the report",
                set.name()
            );
        }
        // One value of each section, moved in the committed file: its owner must see it, and the
        // others must not, or the sets don't divide the report.
        type Tamper = fn(&mut Report);
        let tampered: [(&str, Set, Tamper); 13] = [
            ("census", Set::Tuning, |r| r.sets[0].drawn += 1),
            ("census", Set::A, |r| r.sets[1].drawn += 1),
            ("census", Set::B, |r| r.sets[2].drawn += 1),
            ("readings", Set::Tuning, |r| r.readings[0].given += 1),
            ("errors", Set::Tuning, |r| r.errors[0].given += 1),
            ("tops", Set::Tuning, |r| r.tops.reaching += 1),
            ("cards", Set::Tuning, |r| r.cards[0].flight += 1),
            ("smoother", Set::Tuning, |r| r.smoother[0].gnss_rerun += 1),
            ("smoother", Set::A, |r| r.smoother[1].gnss_rerun += 1),
            ("smoother", Set::B, |r| r.smoother[2].gnss_rerun += 1),
            ("flights", Set::Calibration, |r| {
                r.intervals.calibration_flights += 1;
            }),
            ("test", Set::A, |r| {
                r.intervals.sets[0].checks[0].holds ^= true
            }),
            ("test", Set::B, |r| {
                r.intervals.sets[1].checks[0].holds ^= true
            }),
        ];
        for (section, owner, tamper) in tampered {
            let mut report = truth.clone();
            tamper(&mut report);
            let on_disk = serde_json::to_string_pretty(&report).unwrap() + "\n";
            for set in EVERY_SET {
                let same = compared(&report, &truth, &[set]) == on_disk;
                assert_eq!(
                    same,
                    set != owner,
                    "{section} of {}: --sets {}",
                    owner.name(),
                    set.name()
                );
            }
            // Between them, the two halves CI runs see any section, as a full check does.
            let halves = [
                [Set::Tuning, Set::A].as_slice(),
                &[Set::B, Set::Calibration],
            ];
            let seen = halves
                .iter()
                .filter(|sets| compared(&report, &truth, sets) != on_disk)
                .count();
            assert_eq!(seen, 1, "{section} of {}", owner.name());
        }
    }

    /// The sets each of CI's two jobs flies before a change that could move the census merges
    /// (`synthetic-part`, ADR-468), as `ci.yml` lists them.
    fn sets_before_a_merge() -> Vec<Vec<Set>> {
        let ci = crate::ci_budget::tests::committed_ci();
        let job = crate::ci_budget::tests::workflow_job(&ci, "synthetic-part");
        let list = job.split_once("        sets: [\"").unwrap().1;
        let list = list.split_once("\"]\n").unwrap().0;
        list.split("\", \"")
            .map(|sets| parse_sets(sets).unwrap())
            .collect()
    }

    /// The two jobs fly every set, each once.
    #[test]
    fn the_whole_census_before_a_merge_flies_every_set_once() {
        let flown: Vec<Set> = sets_before_a_merge().concat();
        assert_eq!(flown.len(), EVERY_SET.len(), "{flown:?}");
        for set in EVERY_SET {
            assert!(flown.contains(&set), "{}", set.name());
        }
    }

    /// A stale report fails the check a pull request runs (issue #2199). The flights make what is
    /// committed; the report beside them, its page rendered from it, is older by one number,
    /// or by two that different jobs fly. The job that flies a number's set fails and
    /// names it, off the Mac as it runs in CI, and doesn't name the other job's; a job none of whose
    /// numbers moved passes. The first report is checked as the Mac holds it too. The numbers are read
    /// back and compared by the functions the command calls.
    #[test]
    fn a_stale_report_fails_the_check_before_a_merge() {
        let (truth, _) = committed();
        let root = crate::designs::root().unwrap();
        let slice = fs::read_to_string(slice_path(&root)).unwrap();
        type Older = (&'static str, Set, fn(&mut Report));
        let stale: [&[Older]; 5] = [
            &[
                ("/sets/1/drawn", Set::A, |r| r.sets[1].drawn -= 1),
                ("/smoother/2/gnss_rerun", Set::B, |r| {
                    r.smoother[2].gnss_rerun += 1;
                }),
            ],
            &[
                ("/readings/0/given", Set::Tuning, |r| {
                    r.readings[0].given -= 1;
                }),
                (
                    "/intervals/sets/1/checks/0/check/test/counts/above",
                    Set::B,
                    |r| r.intervals.sets[1].checks[0].check.test.counts.above += 2,
                ),
            ],
            &[
                ("/errors/0/given", Set::Tuning, |r| r.errors[0].given -= 1),
                ("/intervals/calibration_flights", Set::Calibration, |r| {
                    r.intervals.calibration_flights -= 1;
                }),
            ],
            &[("/tops/reaching", Set::Tuning, |r| r.tops.reaching += 1)],
            &[(
                "/intervals/sets/0/checks/0/check/test/counts/inside",
                Set::A,
                |r| r.intervals.sets[0].checks[0].check.test.counts.inside -= 2,
            )],
        ];
        // What each of the two jobs says when `report` is what's committed.
        let jobs = sets_before_a_merge();
        let said = |report: &Report, other_platform: bool| -> Vec<Result<String, String>> {
            let scratch = tempfile::tempdir().unwrap();
            let dir = scratch.path();
            fs::create_dir_all(dir.join(REPORT).parent().unwrap()).unwrap();
            let (json, page) = written(report).unwrap();
            fs::write(dir.join(format!("{REPORT}.json")), json).unwrap();
            fs::write(dir.join(format!("{REPORT}.md")), page).unwrap();
            fs::write(slice_path(dir), &slice).unwrap();
            jobs.iter()
                .map(|sets| {
                    let (mut made, slice) = read_committed(dir)?;
                    for &set in sets {
                        made_as(&truth, set).onto(&mut made);
                    }
                    check_made(dir, &made, &slice, sets, true, other_platform)
                })
                .collect()
        };
        for (other_platform, reports) in [(true, &stale[..]), (false, &stale[..1])] {
            for one in said(&truth, other_platform) {
                assert!(
                    one.as_ref().is_ok_and(|t| t.contains("reproduce")),
                    "{one:?}"
                );
            }
            for &older in reports {
                let mut report = truth.clone();
                for (_, _, make) in older {
                    make(&mut report);
                }
                for (sets, one) in jobs.iter().zip(said(&report, other_platform)) {
                    if !older.iter().any(|(_, owner, _)| sets.contains(owner)) {
                        assert!(one.is_ok(), "{}: {one:?}", older[0].0);
                        continue;
                    }
                    let error = one.expect_err(older[0].0);
                    assert!(error.contains("don't reproduce the committed census"));
                    for (number, owner, _) in older {
                        // Off the Mac a number is named by its place in the report; on it, by its line.
                        let named = if other_platform {
                            error.contains(&format!("\n{number}: "))
                        } else {
                            let key = number.rsplit('/').next().unwrap();
                            error.contains(&format!("\"{key}\""))
                        };
                        assert_eq!(named, sets.contains(owner), "{number}: {error}");
                    }
                }
            }
        }
    }

    #[test]
    fn a_full_run_fills_the_report_in_the_order_a_partial_check_needs() {
        let (truth, text) = committed();
        let mut report = Report::blank();
        for set in EVERY_SET {
            made_as(&truth, set).onto(&mut report);
        }
        assert!(serde_json::to_string_pretty(&report).unwrap() + "\n" == text);
        assert_eq!(report.order_problem(), None);
    }

    #[test]
    fn a_section_repeated_or_missing_in_the_committed_report_is_refused() {
        let (truth, _) = committed();
        let mut repeated = truth.clone();
        repeated.sets.push(repeated.sets[2].clone());
        assert!(repeated.order_problem().is_some());
        let mut missing = truth.clone();
        missing.smoother.remove(2);
        assert!(missing.order_problem().is_some());
        let mut swapped = truth;
        swapped.intervals.sets.swap(0, 1);
        assert!(swapped.order_problem().is_some());
    }

    #[test]
    fn sets_refuses_what_it_cannot_check() {
        let args = |list: &[&str]| {
            run(&list.iter().map(|s| s.to_string()).collect::<Vec<_>>()).unwrap_err()
        };
        assert_eq!(
            parse_sets("tuning,b,a,calibration").unwrap(),
            [Set::Tuning, Set::B, Set::A, Set::Calibration]
        );
        for list in ["c", "", "a,", "a,,b", " a", "A", "all"] {
            let error = args(&["--check", "--sets", list]);
            assert!(error.contains("--sets takes"), "{list:?}: {error}");
        }
        assert!(args(&["--check", "--sets", "a,a"]).contains("twice"));
        assert!(args(&["--check", "--sets"]).contains("takes a list"));
        assert!(args(&["--check", "--sets", "a", "--sets", "b"]).contains("given twice"));
        // A report is only written whole, and only `--check` compares.
        for list in [
            &["--sets", "a"][..],
            &["--check", "--sets", "a", "--intervals"],
            &["--check", "--sets", "a", "--smoother", "a"],
        ] {
            assert!(args(list).contains("goes with --check"), "{list:?}");
        }
    }

    /// Another platform's health card holds its words and places its figures within one unit of
    /// their last digit (ADR-407). The case is Linux's on 2026-12-06: the tuning set's first
    /// PerfectFlite flight's mean NIS and largest test ratio each printed one unit lower.
    #[test]
    fn another_platforms_health_card_stands_a_digit_off_at_most() {
        use serde_json::json;
        let card = |nis: &str, ratio: &str, charge: &str| {
            format!(
                "barometer: 10755 samples, 10755 fused, 0 rejected, 0 not weighed, 0 resets; \
                 100.0% inside the gate; mean NIS {nis}; largest test ratio {ratio} at 266 s, \
                 Mach 0.02\nbarometer de-weighted: transonic 7.40–14.2 s, charge {charge} s\n"
            )
        };
        let report = |text: String| json!({"cards": [{"logger": "perfectflite", "card": text}]});
        let committed = report(card("0.708", "0.677", "31.6–32.6"));
        let held = |made: String| {
            let mut broken = Vec::new();
            super::apart("", &committed, &report(made), Held::Exact, &mut broken);
            broken
        };
        assert!(held(card("0.707", "0.676", "31.6–32.6")).is_empty());
        assert!(held(card("0.709", "0.678", "31.5–32.7")).is_empty());
        // Across a power of ten the unit is the finer figure's: one unit holds, nine don't.
        let decade = |committed: &str, made: &str| {
            let (committed, made) = (
                card(committed, "0.677", "31.6–32.6"),
                card(made, "0.677", "31.6–32.6"),
            );
            super::card_within_a_digit(&committed, &made)
        };
        assert_eq!(decade("0.999", "1.00"), Some(1));
        assert_eq!(decade("1.00", "0.999"), Some(1));
        assert_eq!(decade("1.00", "0.991"), None);
        assert_eq!(decade("0.991", "1.00"), None);
        assert_eq!(decade("0.708", "0.708"), Some(0));
        // Two units off, a word changed, a figure more or fewer: each is new.
        for made in [
            card("0.706", "0.677", "31.6–32.6"),
            card("0.708", "0.677", "31.6–32.8"),
            card("0.708", "0.677", "31.6–32.6").replace("charge", "transonic"),
            card("0.708", "0.677", "31.6"),
            card("0.708", "0.677", "31.6–32.6").replace("mean NIS", "mean NIS 1"),
        ] {
            assert!(!held(made.clone()).is_empty(), "{made}");
        }
        // Any other text is held as committed.
        let mut broken = Vec::new();
        super::apart(
            "",
            &json!({"cards": [{"logger": "perfectflite"}]}),
            &json!({"cards": [{"logger": "perfectflitf"}]}),
            Held::Exact,
            &mut broken,
        );
        assert_eq!(broken.len(), 1, "{broken:?}");
    }

    /// Another platform's census may stand an interval test's counts one flight off, and a moved
    /// count's band moves with it; every other number, word and field as committed
    /// (ADR-372). The case is Windows on ARM's on 2026-11-22.
    #[test]
    fn another_platforms_census_stands_one_flight_off_at_most() {
        use serde_json::json;
        let apart = |a: &serde_json::Value, b: &serde_json::Value| {
            let mut broken = Vec::new();
            let differing = super::apart("", a, b, Held::Exact, &mut broken);
            (differing, broken)
        };
        let probe = |below: u64, inside: u64, above: u64, low: f64, high: f64| {
            json!({
                "seed": 2_026_101_700_u64,
                "probes": {"narrowed": {
                    "counts": {"given": 428, "below": below, "inside": inside, "above": above},
                    "below": {"low": 0.0982, "high": 0.213},
                    "inside": {"low": low, "high": high},
                    "above": {"low": 0.0735, "high": 0.179}
                }},
                "smoother": {"coverage": 0.953, "flights": 1000, "name": "drogue"}
            })
        };
        let committed = probe(64, 313, 51, 0.656, 0.798);
        // Windows on ARM: one truth inside on macOS, above there; the inside band moves with it.
        let (differing, broken) = apart(&committed, &probe(64, 312, 52, 0.653, 0.796));
        assert_eq!(differing, 4);
        assert!(broken.is_empty(), "{broken:?}");
        // A small cell's band moves far more than 5% with one flight; it moves with its counts.
        assert!(
            apart(&committed, &probe(64, 312, 52, 0.5, 0.9))
                .1
                .is_empty()
        );
        // Two flights off; a band moved while its counts didn't; the readings given moved.
        for made in [
            probe(64, 311, 53, 0.65, 0.79),
            probe(64, 313, 51, 0.657, 0.798),
        ] {
            assert!(!apart(&committed, &made).1.is_empty(), "{made}");
        }
        // A band whose own count held, beside one that moved: held exactly.
        let mut below = probe(64, 312, 52, 0.653, 0.796);
        below["probes"]["narrowed"]["below"]["high"] = json!(0.214);
        assert!(!apart(&committed, &below).1.is_empty());
        let mut given = probe(64, 312, 52, 0.653, 0.796);
        given["probes"]["narrowed"]["counts"]["given"] = json!(429);
        assert!(!apart(&committed, &given).1.is_empty());
        // Every other number is held exactly: a count elsewhere, a figure, a seed; and every word
        // and field.
        for (pointer, value) in [
            ("/smoother/flights", json!(999)),
            ("/smoother/coverage", json!(0.954)),
            ("/seed", json!(2_026_101_701_u64)),
            ("/smoother/name", json!("main")),
            ("/probes/narrowed/counts/inside", json!(313.0)),
        ] {
            let mut made = committed.clone();
            if let Some(slot) = made.pointer_mut(pointer) {
                *slot = value;
            }
            assert!(!apart(&committed, &made).1.is_empty(), "{pointer}");
        }
        let mut dropped = committed.clone();
        if let Some(smoother) = dropped["smoother"].as_object_mut() {
            smoother.remove("name");
        }
        assert!(!apart(&committed, &dropped).1.is_empty());
        assert!(!apart(&json!([1, 2]), &json!([1])).1.is_empty());
        assert_eq!(apart(&json!([1, 2]), &json!([1, 2])), (0, Vec::new()));
    }

    /// The smoother's cells and an error's ends off macOS (ADR-494): a cell's counts one flight off
    /// with its shares, an end one unit of its third figure off, and nothing else. The numbers are
    /// Linux's of 2027-01-01.
    #[test]
    fn another_platforms_cell_stands_one_flight_off_and_an_errors_end_a_digit() {
        use serde_json::json;
        let report = |below: u64, above: u64, covered: f64, low: f64, holds: bool, least: f64| {
            json!({
                "cells": [{
                    "moment": "top-speed", "flights": 749, "below": below, "above": above,
                    "coverage": covered, "lowest_miss_share": [low, 0.005], "holds": holds,
                    "median_sd": 13.3
                }],
                "spread": {"mean_error": 0.03, "least_error": least, "most_error": 1.29}
            })
        };
        let committed = report(63, 12, 0.9, 0.0544, false, -1.62);
        let broken = |made: &serde_json::Value| {
            let mut broken = Vec::new();
            super::apart("", &committed, made, Held::Exact, &mut broken);
            broken
        };
        let linux = report(64, 12, 0.899, 0.0554, false, -1.61);
        assert!(broken(&linux).is_empty(), "{:?}", broken(&linux));
        for made in [
            // Two flights off, the shares moved without a count, the verdict turned.
            report(65, 12, 0.897, 0.0564, false, -1.62),
            report(63, 12, 0.899, 0.0544, false, -1.62),
            report(63, 12, 0.9, 0.0554, false, -1.62),
            report(64, 12, 0.899, 0.0554, true, -1.62),
            // An end two units off, and one past a sign.
            report(63, 12, 0.9, 0.0544, false, -1.60),
            report(63, 12, 0.9, 0.0544, false, 1.62),
        ] {
            assert!(!broken(&made).is_empty(), "{made}");
        }
        // The flights, the spread of the sizes and the mean error are held as committed.
        for (pointer, value) in [
            ("/cells/0/flights", json!(748)),
            ("/cells/0/median_sd", json!(13.4)),
            ("/spread/mean_error", json!(0.04)),
        ] {
            let mut made = linux.clone();
            *made.pointer_mut(pointer).unwrap() = value;
            assert!(!broken(&made).is_empty(), "{pointer}");
        }
        assert!(super::within_a_third_figure(0.999, 1.00));
        assert!(!super::within_a_third_figure(1.00, 0.998));
        assert!(!super::within_a_third_figure(0.0, 0.01));
    }

    /// The platforms every pull request's per-OS jobs run on (ADR-222).
    const PLATFORMS: &str =
        "[ubuntu-latest, ubuntu-24.04-arm, macos-latest, windows-latest, windows-11-arm]";

    /// The platforms the night's censuses run on: [`PLATFORMS`] and Intel Macs (ADR-411).
    const NIGHT_PLATFORMS: &str = "[ubuntu-latest, ubuntu-24.04-arm, macos-latest, macos-15-intel, windows-latest, \
                                   windows-11-arm]";

    /// The one form a CI step that checks the synthetic flights may take, before its list of sets:
    /// the optimized build, byte for byte on macOS, where the census is written, and within another
    /// platform's room elsewhere (ADR-372), and nothing after the list that could swallow a failure.
    const STEP: &str = "- run: cargo run --locked --quiet --package xtask --profile report-check -- synthetic --check ${{ matrix.os != 'macos-latest' && '--other-platform' || '' }} --sets ";

    /// The one condition a job that checks the synthetic flights may run on: the nightly run's, and
    /// a run started by hand with `full` (ADR-149, amended 2026-11-03).
    const NIGHTLY: &str = "if: needs.scope.outputs.full == 'true'";

    /// What's wrong with how a CI file checks the synthetic flights each night: each set must be on exactly
    /// one `synthetic --check` line, of its own step with no condition, in a job on every platform
    /// that runs on no condition but the nightly one, from the optimized build. The file's text is
    /// read by hand since the workspace takes no YAML reader.
    fn ci_problems(ci: &str) -> Vec<String> {
        let lines: Vec<&str> = ci.lines().collect();
        let indent = |line: &str| line.len() - line.trim_start().len();
        let mut problems = Vec::new();
        let mut named = Vec::new();
        for (at, line) in lines.iter().enumerate() {
            let text = line.trim_start();
            if text.starts_with('#') || !text.contains("synthetic --check") {
                continue;
            }
            let start = (0..at).rev().find(|&i| {
                indent(lines[i]) == 2
                    && lines[i].trim_end().ends_with(':')
                    && !lines[i].contains('#')
            });
            let Some(start) = start else {
                problems.push(format!("`{text}` is in no job"));
                continue;
            };
            let job = lines[start].trim().trim_end_matches(':');
            // The job before a merge isn't the night's: `ci_layout` holds it word for word, and
            // `the_whole_census_before_a_merge_flies_every_set_once` its sets.
            if job == "synthetic-part" {
                continue;
            }
            let end = (at..lines.len())
                .find(|&i| indent(lines[i]) == 2 && !lines[i].trim().is_empty())
                .unwrap_or(lines.len());
            let body = &lines[start..end];
            if !body
                .iter()
                .any(|l| l.trim() == format!("os: {NIGHT_PLATFORMS}"))
                || !body.iter().any(|l| l.trim() == "runs-on: ${{ matrix.os }}")
            {
                problems.push(format!("{job} doesn't run on every platform"));
            }
            let job_key = |key: &str| {
                body.iter()
                    .any(|l| indent(l) == 4 && l.trim().starts_with(key))
            };
            let other_condition = body
                .iter()
                .any(|l| indent(l) == 4 && l.trim().starts_with("if:") && l.trim() != NIGHTLY);
            if other_condition || job_key("continue-on-error:") {
                problems.push(format!("{job} runs on a condition"));
            }
            // Without `scope` among its needs, the nightly condition reads nothing and never holds.
            let nightly = body.iter().any(|l| indent(l) == 4 && l.trim() == NIGHTLY);
            if nightly
                && !body
                    .iter()
                    .any(|l| indent(l) == 4 && l.trim() == "needs: scope")
            {
                problems.push(format!("{job} runs on `scope` without needing it"));
            }
            if body.iter().any(|l| {
                let key = l.trim_start().trim_start_matches("- ");
                key.starts_with("exclude:") || key.starts_with("include:")
            }) {
                problems.push(format!("{job} leaves its platforms to a matrix edit"));
            }
            // The next line that isn't a comment or blank, at any indent, must start another step
            // or end the job: a key under this step can sit past a comment of any depth.
            let dash = indent(line);
            let alone = lines[at + 1..end]
                .iter()
                .find(|next| !next.trim().is_empty() && !next.trim_start().starts_with('#'))
                .is_none_or(|next| indent(next) <= dash);
            let list = text.strip_prefix(STEP).filter(|list| {
                !list.is_empty() && !list.contains(|c: char| c.is_whitespace() || c == '|')
            });
            if list.is_none() || !alone {
                problems.push(format!(
                    "`{text}` in {job} isn't exactly `{STEP}<sets>` alone"
                ));
            }
            named.extend(
                list.into_iter()
                    .flat_map(|list| list.split(','))
                    .map(str::to_owned),
            );
        }
        for set in EVERY_SET {
            let times = named.iter().filter(|n| *n == set.name()).count();
            if times != 1 {
                problems.push(format!("set {} is on {times} CI lines", set.name()));
            }
        }
        for name in &named {
            if EVERY_SET.iter().all(|set| set.name() != name) {
                problems.push(format!("CI names an unknown set `{name}`"));
            }
        }
        problems
    }

    /// The checks split out of `validate` when its macOS job went over the 20-minute budget for a
    /// job (issues #1427, #1558) still run where they ran: the reports' check and the tip-off
    /// model on every platform, the scoreboard on ubuntu-latest, and the iPhone build on macOS, the
    /// last step of its `reports` job (ADR-459), whose pass `phone (ios)` waits for; each skipped
    /// only for a change to research notes alone, step by step, so a skipped job still reports by
    /// its name; and none of them is left in `validate`.
    #[test]
    fn the_checks_split_from_validate_run_where_they_ran() {
        let root = crate::designs::root().unwrap();
        let ci = fs::read_to_string(root.join(".github/workflows/ci.yml")).unwrap();
        let ci = ci.replace("\r\n", "\n");
        // A job, from its key to the next job's key.
        let job = |name: &str| {
            let key = format!("  {name}:");
            let lines: Vec<&str> = ci.lines().skip_while(|l| *l != key).collect();
            assert!(!lines.is_empty(), "{name}");
            let is_key = |l: &str| {
                l.len() > 3
                    && l.starts_with("  ")
                    && !l.starts_with("   ")
                    && l.ends_with(':')
                    && !l.trim_start().starts_with('#')
            };
            let end = lines[1..]
                .iter()
                .position(|l| is_key(l))
                .map_or(lines.len(), |at| at + 1);
            lines[..end].join("\n") + "\n"
        };
        let (reports, validate) = (job("reports"), job("validate-ubuntu"));
        let (phone, iphone) = (job("phone"), job("phone-ios"));
        // Every step runs unless the change is research notes alone; nothing else turns a job or
        // a step off, and nothing lets one fail.
        let run_only = |text: &str, also: &[&str]| {
            assert!(text.contains("      RUN: ${{ needs.scope.outputs.notes != 'true' }}\n"));
            assert!(!text.contains("continue-on-error"));
            assert!(!text.contains("exclude:"));
            assert!(
                !text.lines().any(|l| l.starts_with("    if:")),
                "a job-level if"
            );
            for line in text.lines().filter(|l| l.starts_with("      - ")) {
                let condition = line.strip_prefix("      - if: ");
                assert!(
                    condition == Some("env.RUN == 'true'")
                        || condition.is_some_and(|c| also.contains(&c)),
                    "{line}"
                );
            }
        };
        let linux = "env.RUN == 'true' && matrix.os == 'ubuntu-latest'";
        let mac = "env.RUN == 'true' && matrix.os == 'macos-latest'";
        run_only(&reports, &[linux, mac]);
        run_only(&phone, &[]);
        assert!(reports.contains(&format!("        os: {PLATFORMS}\n")));
        assert!(reports.contains("    runs-on: ${{ matrix.os }}\n"));
        for check in [
            "validate --check",
            "tip-off-model --check",
            "large-angles --check",
            "asymmetries --check",
        ] {
            let line = format!(
                "\n      - if: env.RUN == 'true'\n        run: cargo run --locked --quiet --package \
                 xtask -- {check}\n"
            );
            assert!(reports.contains(&line), "{check}");
            assert_eq!(ci.matches(&format!("-- {check}")).count(), 1, "{check}");
        }
        assert!(reports.contains(&format!(
            "\n      - if: {linux}\n        run: cargo run --locked --quiet --package xtask -- \
             scoreboard --check --against HEAD^1\n"
        )));
        assert_eq!(
            reports.matches(linux).count(),
            2,
            "the fetch and the scoreboard alone"
        );
        assert!(reports.contains(&format!(
            "\n      - if: {mac}\n        run: scripts/phone-build.sh aarch64-apple-ios \
             aarch64-apple-ios-sim\n        shell: bash\n"
        )));
        assert_eq!(reports.matches(mac).count(), 1, "the iPhone build alone");
        assert!(validate.contains(" motor-catalog --check'\n"));
        for moved in ["validate --check", "tip-off", "scoreboard", "phone-build"] {
            assert!(!validate.contains(moved), "{moved}");
        }
        assert!(phone.contains("    name: phone (${{ matrix.phone }})\n"));
        assert!(phone.contains(
            "        include:\n          - phone: android\n            os: ubuntu-latest\n            \
             targets: aarch64-linux-android\n    runs-on: ${{ matrix.os }}\n"
        ));
        assert!(phone.contains("        run: scripts/phone-build.sh ${{ matrix.targets }}\n"));
        // The iPhone's check passes only when every platform's `reports` did, macOS's among them.
        assert!(iphone.contains(
            "    name: phone (ios)\n    needs: reports\n    if: always()\n    runs-on: \
             ubuntu-latest\n"
        ));
        assert!(iphone.contains("        run: test \"${{ needs.reports.result }}\" = success\n"));
        assert!(!iphone.contains("continue-on-error"));
        assert_eq!(ci.matches("scripts/phone-build.sh").count(), 2);
    }

    /// The slices of the synthetic flights and of two logs (M0.16a1, ADR-149 amended): checked in
    /// the gate's validate step in place of the whole censuses. A pull request checks them on
    /// every platform: `ci_layout`'s tests hold that.
    #[test]
    fn the_gate_checks_the_slices() {
        let root = crate::designs::root().unwrap();
        let gate = fs::read_to_string(root.join("scripts/gate.sh")).unwrap();
        let step = gate
            .lines()
            .find(|line| line.trim_start().starts_with("validate) echo"))
            .unwrap();
        for census in ["synthetic", "two-logs"] {
            assert!(
                step.contains(&format!("$XTASK {census} --slice && ")),
                "{step}"
            );
            assert!(!step.contains(&format!("{census} --check")), "{step}");
        }
        // The gate runs the build that writes the slices, so it holds them byte for byte.
        assert!(!step.contains("--other-platform"), "{step}");
    }

    /// The slice's lines of `flight`.
    fn lines_of(flight: &hpr_forensics::synthetic::Flight) -> Vec<String> {
        let mut slice = SliceFlight {
            flight: crate::slice::Flight {
                set: flight.draw.set.name().to_owned(),
                index: flight.draw.index,
                made: Vec::new(),
            },
            outcomes: None,
            smoothed: None,
            said: None,
            not_flown: None,
        };
        slice_lines(&mut slice, flight).unwrap();
        slice.flight.made
    }

    /// One flight changed, in its truth or in its log, writes other lines, so a slice holding it
    /// fails ([`crate::slice`]'s tests: a flight whose lines differ is named); flown again
    /// unchanged, it writes the same lines.
    #[test]
    fn one_changed_flight_writes_other_lines() {
        let files = design_files(&crate::designs::root().unwrap()).unwrap();
        let mut flyer = Flyer::new(files);
        // The slice's first flight of set A with a barometer: a GNSS track withholds most readings.
        let flight = crate::slice::indices(Set::A.count(), SLICE_EVERY)
            .into_iter()
            .map(|index| flyer.flight(Set::A, index).unwrap())
            .find(|flight| flight.draw.logger.profile != Profile::GnssTracker)
            .unwrap();
        let index = flight.draw.index;
        let made = lines_of(&flight);
        assert_eq!(made.len(), 4, "{made:?}");
        assert!(made[0].starts_with("flight: "), "{made:?}");
        assert!(made[1].starts_with("smoother: "), "{made:?}");
        assert!(made[3].starts_with("intervals: "), "{made:?}");
        assert_eq!(lines_of(&flyer.flight(Set::A, index).unwrap()), made);
        // The truth a little higher, 0.5%: the flight's line, the smoother's and the intervals'.
        let mut higher = flight.clone();
        for sample in &mut higher.truth.samples {
            sample.height_m *= 1.005;
        }
        higher.truth.events.apogee_m *= 1.005;
        let changed = lines_of(&higher);
        assert_ne!(changed[0], made[0]);
        assert_ne!(changed[1], made[1]);
        assert_ne!(changed[3], made[3]);
        // The log read 0.5% high, the truth as it was: the smoother's and the intervals' lines.
        let mut misread = flight.clone();
        for height in &mut misread.log.altitude_m {
            *height *= 1.005;
        }
        let changed = lines_of(&misread);
        assert_eq!(changed[0], made[0]);
        assert_ne!(changed[1], made[1]);
        assert_ne!(changed[3], made[3]);
    }

    /// A check of some sets puts their flights in place of the committed ones and keeps the rest,
    /// in the census's order of sets; a committed flight of a set the census doesn't have is
    /// dropped, so the comparison names it.
    #[test]
    fn a_check_of_some_sets_replaces_only_their_flights() {
        let flight = |set: &str, index: u64, line: &str| crate::slice::Flight {
            set: set.to_owned(),
            index,
            made: vec![line.to_owned()],
        };
        let slice = |flights| crate::slice::Slice {
            about: SLICE_ABOUT.to_owned(),
            every: SLICE_EVERY,
            flights,
        };
        let committed = slice(vec![
            flight("tuning", 0, "old tuning"),
            flight("a", 0, "old a"),
            flight("b", 0, "old b"),
            flight("c", 0, "no such set"),
            flight("calibration", 0, "old calibration"),
        ]);
        let made = slice(vec![
            flight("a", 0, "new a"),
            flight("calibration", 0, "new calibration"),
        ]);
        let onto = slice_onto(committed, made, &[Set::A, Set::Calibration]);
        let lines: Vec<&str> = onto.flights.iter().map(|f| f.made[0].as_str()).collect();
        assert_eq!(lines, ["old tuning", "new a", "old b", "new calibration"]);
    }

    /// The slice's flights are fixed: every 21st of each set, from the first, which holds both
    /// models of the sets that alternate them.
    #[test]
    fn the_slice_takes_every_21st_flight_of_each_set() {
        assert_eq!(SLICE_EVERY, 21);
        let counts: Vec<usize> = EVERY_SET
            .iter()
            .map(|set| crate::slice::indices(set.count(), SLICE_EVERY).len())
            .collect();
        assert_eq!(counts, vec![10, 48, 48, 96]);
        for set in [Set::Tuning, Set::Calibration] {
            let (odd, even): (Vec<u64>, Vec<u64>) = crate::slice::indices(set.count(), SLICE_EVERY)
                .into_iter()
                .partition(|index| index % 2 == 1);
            assert_eq!(odd.len().abs_diff(even.len()), 0, "{}", set.name());
        }
    }

    #[test]
    fn ci_checks_every_set_on_every_platform() {
        let root = crate::designs::root().unwrap();
        let ci = fs::read_to_string(root.join(".github/workflows/ci.yml")).unwrap();
        let ci = ci.replace("\r\n", "\n");
        assert_eq!(ci_problems(&ci), Vec::<String>::new());
        // The nightly run is the one that sets `full`, so the censuses run each night.
        assert!(ci.contains("\n  schedule:\n    # "));
        assert!(ci.contains("\n    - cron: \"17 8 * * *\"\n"));
        assert!(ci.contains(
            "if [[ $EVENT == schedule || ( $EVENT == workflow_dispatch && $FULL == true ) ]]; then\n            full=true\n"
        ));
        // Two logs' check runs in the same nightly job as the synthetic flights, unconditioned.
        let census = &ci[ci.find("\n  census:\n").unwrap()..];
        let census = &census[..=census[1..].find("\n  # ").unwrap()];
        assert!(census.contains(
            "\n      - run: cargo run --locked --quiet --package xtask --profile report-check -- two-logs --check\n"
        ));
        assert_eq!(ci.matches("-- two-logs --check").count(), 1);
        // A nightly run whose censuses failed or didn't run files an issue.
        // The reports' own check runs in `reports` (issue #1427), which the alert waits on too.
        assert!(ci.contains("\n    needs: [scope, fmt, clippy, test, examples, types, python, validate, reports, census, fit-intervals,"));
        assert!(ci.contains(
            "|| needs.census.result != 'success' || needs['fit-intervals'].result != 'success') }}"
        ));
        // The two jobs must hold up what's deployed.
        assert!(
            ci.contains("needs: [fmt, clippy, test, examples, types, python, validate, reports,")
        );
        // Each way of leaving a set out, or running it somewhere it isn't always run.
        let held = "${{ matrix.os != 'macos-latest' && '--other-platform' || '' }}";
        let half = &format!("synthetic --check {held} --sets b,calibration");
        let has = |probe: &str, text: &str, what: &str| {
            let problems = ci_problems(text);
            assert!(
                problems.iter().any(|p| p.contains(what)),
                "{probe}: {problems:?}"
            );
        };
        has(
            "dropped",
            &ci.replace(half, &format!("synthetic --check {held} --sets b")),
            "calibration is on 0",
        );
        has(
            "twice",
            &ci.replace(
                half,
                &format!("synthetic --check {held} --sets b,calibration,a"),
            ),
            "a is on 2",
        );
        has(
            "unknown",
            &ci.replace(
                half,
                &format!("synthetic --check {held} --sets b,calibration,c"),
            ),
            "unknown set `c`",
        );
        has(
            "whole",
            &ci.replace(half, "synthetic --check"),
            "isn't exactly",
        );
        // Held within the room on macOS too, where the census is written, or exactly nowhere.
        has(
            "the room on every platform",
            &ci.replace(
                &format!("--check {held} --sets b"),
                "--check --other-platform --sets b",
            ),
            "isn't exactly",
        );
        has(
            "exact on every platform",
            &ci.replace(&format!("--check {held} --sets b"), "--check --sets b"),
            "isn't exactly",
        );
        has(
            "debug",
            &ci.replace(
                &format!("--profile report-check -- {half}"),
                &format!("-- {half}"),
            ),
            "isn't exactly",
        );
        let line = format!(
            "      - run: cargo run --locked --quiet --package xtask --profile report-check -- {half}"
        );
        assert!(ci.contains(&line));
        has(
            "on one platform",
            &ci.replace(
                &line,
                &format!(
                    "      - if: matrix.os == 'ubuntu-latest'\n{}",
                    line.replacen("- run", "  run", 1)
                ),
            ),
            "isn't exactly",
        );
        has(
            "a failure swallowed",
            &ci.replace(half, &format!("{half} || true")),
            "isn't exactly",
        );
        has(
            "a second list, which would win",
            &ci.replace(half, &format!("{half} --sets b")),
            "isn't exactly",
        );
        has(
            "allowed to fail, past a comment",
            &ci.replace(
                &line,
                &format!("{line}\n        # a note\n        continue-on-error: true"),
            ),
            "isn't exactly",
        );
        has(
            "allowed to fail, past a shallower comment",
            &ci.replace(
                &line,
                &format!("{line}\n    # a note\n        continue-on-error: true"),
            ),
            "isn't exactly",
        );
        has(
            "the matrix not used",
            &ci.replace("runs-on: ${{ matrix.os }}", "runs-on: ubuntu-latest"),
            "doesn't run on every platform",
        );
        has(
            "a platform left out",
            &ci.replace(
                &format!("os: {NIGHT_PLATFORMS}\n"),
                &format!("os: {NIGHT_PLATFORMS}\n        exclude:\n          - os: macos-latest\n"),
            ),
            "matrix edit",
        );
        has(
            "the Intel Mac left out",
            &ci.replace(
                &format!("os: {NIGHT_PLATFORMS}\n"),
                &format!("os: {PLATFORMS}\n"),
            ),
            "doesn't run on every platform",
        );
        has(
            "allowed to fail",
            &ci.replace(&line, &format!("{line}\n        continue-on-error: true")),
            "isn't exactly",
        );
        has(
            "a job condition other than the nightly one",
            &ci.replace(NIGHTLY, "if: github.event_name == 'pull_request'"),
            "runs on a condition",
        );
        has(
            "a second job condition beside the nightly one",
            &ci.replace(
                &format!("    {NIGHTLY}\n"),
                &format!("    {NIGHTLY}\n    if: false\n"),
            ),
            "runs on a condition",
        );
        has(
            "the nightly condition without its source",
            &ci.replace(
                &format!("    needs: scope\n    {NIGHTLY}\n"),
                &format!("    {NIGHTLY}\n"),
            ),
            "without needing it",
        );
        has(
            "allowed to fail as a job",
            &ci.replace(
                &format!("    {NIGHTLY}\n"),
                &format!("    {NIGHTLY}\n    continue-on-error: true\n"),
            ),
            "runs on a condition",
        );
    }

    #[test]
    fn a_failed_check_names_every_line_that_differs() {
        let path = Path::new("r.json");
        let found = difference(path, "a\nb\nc\nd\n", "a\nx\nc\ny\n");
        assert!(found.contains("line 2: committed `b`, made `x`"), "{found}");
        assert!(found.contains("line 4: committed `d`, made `y`"), "{found}");
        let shorter = difference(path, "a\nb\n", "a\n");
        assert!(
            shorter.contains("line 2: committed `b`, made ``"),
            "{shorter}"
        );
        let many_committed = "a\n".repeat(DIFFERENCES_SHOWN + 3);
        let many_made = "b\n".repeat(DIFFERENCES_SHOWN + 3);
        assert!(difference(path, &many_committed, &many_made).ends_with("and 3 more"));
        assert!(difference(path, "a\n", "a").contains("last newline"));
        assert!(difference(path, "a\r\r\n", "a\n").contains("line endings"));
    }

    #[test]
    fn a_cut_logs_standard_errors_keep_two_figures() {
        let cell = smoothed::Cell {
            moment: smoothed::Moment::Apogee,
            state: smoothed::StateName::Height,
            flights: 185,
            below: 10,
            above: 0,
            coverage: 0.9459,
            lowest_miss_share: [0.0148, 0.0],
            holds: true,
            median_sd: 25.8232,
            largest_sd: 119.36,
        };
        let mut cells = [cell];
        round_launch_cells(&mut cells);
        assert_eq!(cells[0].median_sd, 26.0);
        assert_eq!(cells[0].largest_sd, 120.0);
        cells[0].median_sd = 0.0;
        cells[0].largest_sd = 999.0;
        round_launch_cells(&mut cells);
        assert_eq!(cells[0].median_sd.to_bits(), 0.0_f64.to_bits());
        assert_eq!(cells[0].largest_sd, 1000.0);
    }

    #[test]
    fn a_cut_logs_sums_keep_two_figures_and_its_log_counts_every_figure() {
        let mut health = smoothed::HealthTally {
            logs: 1004,
            assumed_pad: 1003,
            ..Default::default()
        };
        health.sensors.insert(
            "barometer".to_string(),
            smoothed::SensorTally {
                samples: 32_749,
                rejected: 0,
                unweighed: 999,
                ..Default::default()
            },
        );
        round_launch_health(&mut health);
        assert_eq!((health.logs, health.assumed_pad), (1004, 1003));
        let sums = &health.sensors["barometer"];
        assert_eq!(
            (sums.samples, sums.rejected, sums.unweighed),
            (33_000, 0, 1000)
        );
    }

    #[test]
    fn a_log_from_launch_fails_the_check_on_each_thing_that_should() {
        let cell = |holds: bool| smoothed::Cell {
            moment: smoothed::Moment::Apogee,
            state: smoothed::StateName::Height,
            flights: 10,
            below: 0,
            above: 0,
            coverage: 1.0,
            lowest_miss_share: [0.0, 0.0],
            holds,
            median_sd: 1.0,
            largest_sd: 1.0,
        };
        let whole = SetCheck {
            flights: 10,
            withheld: BTreeMap::from([("NoBarometer".to_owned(), 2)]),
            cells: vec![cell(true)],
            by_logger: BTreeMap::from([("altos".to_owned(), vec![cell(true)])]),
            health: smoothed::HealthTally {
                logs: 8,
                assumed_pad: 8,
                ..Default::default()
            },
        };
        let set = |launch: SetCheck| SmootherSet {
            set: Set::A,
            check: whole.clone(),
            gnss_rerun: 0,
            gnss_diverged: 0,
            gnss_from_liftoff: Vec::new(),
            launch_started: launch,
        };
        assert!(launch_failures(&set(whole.clone())).is_empty());
        type Break = (&'static str, fn(&mut SetCheck));
        let breaks: [Break; 7] = [
            ("fails", |c| c.cells[0].holds = false),
            ("altos: apogee", |c| {
                c.by_logger.get_mut("altos").unwrap()[0].holds = false;
            }),
            ("withheld with a barometer", |c| {
                c.withheld.insert("Diverged".to_owned(), 1);
            }),
            ("on an assumed pad", |c| c.health.assumed_pad = 7),
            ("couldn't smooth", |c| c.health.unsmoothed_steps = 1),
            // A barometer lost in the cut, which `lost` doesn't count.
            ("where 10 whole logs", |c| {
                c.withheld.insert("NoBarometer".to_owned(), 3);
            }),
            ("where 10 whole logs", |c| c.flights = 9),
        ];
        for (said, broken) in breaks {
            let mut launch = whole.clone();
            broken(&mut launch);
            let failures = launch_failures(&set(launch));
            assert!(
                failures.iter().any(|f| f.contains(said)),
                "{said:?} in {failures:?}"
            );
        }
    }

    #[test]
    fn the_health_sums_hold_the_digits_every_platform_shares() {
        let sums = |samples: u64, unsmoothed: u64| {
            let mut health = smoothed::HealthTally {
                unsmoothed_steps: unsmoothed,
                ..Default::default()
            };
            health.sensors.insert(
                "barometer".to_owned(),
                smoothed::SensorTally {
                    samples,
                    rejected: 13_436,
                    resets: 35,
                    ..Default::default()
                },
            );
            round_health(&mut health);
            health
        };
        // A log a sample shorter on one platform leaves the sums the same.
        assert_eq!(sums(4_859_244, 0), sums(4_859_243, 0));
        let held = &sums(4_859_244, 0).sensors["barometer"];
        assert_eq!(
            (held.samples, held.rejected, held.resets),
            (4_860_000, 13_400, 35)
        );
        // A step the pass back couldn't smooth still shows.
        assert_eq!(sums(4_859_244, 0).unsmoothed_steps, 0);
        assert_eq!(sums(4_859_244, 1).unsmoothed_steps, 1);
    }

    #[test]
    fn the_threaded_readings_are_the_readings_taken_in_order() {
        let root = crate::designs::root().unwrap();
        let files = design_files(&root).unwrap();
        let mut flyer = Flyer::new(files.clone());
        let (flights, tops): (Vec<FlightOutcomes>, Vec<FlightTop>) = (0..3)
            .map(|index| {
                let flight = flyer.flight(Set::Tuning, index).unwrap();
                let logs = held::logs(&flight, Set::Tuning.seed(), index).unwrap();
                let outcomes = logs
                    .iter()
                    .map(|(name, log)| (name.clone(), held::outcomes(&flight, log)))
                    .collect();
                let top = (
                    index,
                    flight.draw.logger.profile.name(),
                    held::top_over_range(&flight),
                    held::top_over_lower_range(&flight),
                );
                ((index, outcomes), top)
            })
            .unzip();
        assert_eq!(read_logs(3, &files).unwrap(), (flights, tops));
    }

    /// A tally whose worst error passes its bound is named, with the flight, and fails the
    /// command; one at its bound holds.
    #[test]
    fn a_reading_past_its_bound_is_named() {
        let tally = |share: f64| Tally {
            log: "20 Hz, altitude, no step".to_owned(),
            quantity: Quantity::Landing,
            given: 1,
            withheld: std::collections::BTreeMap::new(),
            absent: 0,
            worst: Some(held::Worst {
                flight: 7,
                error: -share,
                bound: 1.0,
                share,
            }),
        };
        assert!(misses(&[tally(1.0)]).is_empty());
        assert_eq!(
            misses(&[tally(1.0), tally(1.5)]),
            ["20 Hz, altitude, no step, landing: flight 7, error -1.5 against a bound of 1 s"]
        );
    }

    /// An apogee withheld on a log with a large transient is named, but where the transient climbs and the reader says
    /// so; one withheld on another log is not this check's.
    #[test]
    fn an_apogee_lost_to_a_transient_is_named() {
        use hpr_flightdata::readings::Reason;
        let tally = |log: String, reason: Reason| Tally {
            log,
            quantity: Quantity::ApogeeHeight,
            given: 0,
            withheld: std::iter::once((reason, 3)).collect(),
            absent: 0,
            worst: None,
        };
        let on = |transient, reason| {
            lost_to_a_transient(&[tally(held::transient_name(transient), reason)])
        };
        assert_eq!(on(Transient::Deep, Reason::DisturbedTop).len(), 1);
        assert_eq!(on(Transient::Ring, Reason::NoClimb).len(), 1);
        assert!(on(Transient::Ring, Reason::DisturbedTop).is_empty());
        assert!(on(Transient::Swing, Reason::DisturbedTop).is_empty());
        assert!(lost_to_a_transient(&[tally("altos".to_owned(), Reason::DisturbedTop)]).is_empty());
    }

    #[test]
    fn the_threaded_census_is_the_census_flown_in_order() {
        let root = crate::designs::root().unwrap();
        let files = design_files(&root).unwrap();
        for set in Set::ALL {
            assert_eq!(fly(set, 12, &files), census::census(set, 12, files.clone()));
        }
    }

    #[test]
    fn the_page_escapes_a_reasons_bars_and_line_breaks() {
        let root = crate::designs::root().unwrap();
        let files = design_files(&root).unwrap();
        let rows = vec![
            Err("first | second\nthird".to_owned()),
            census::row(&mut Flyer::new(files), Set::A, 1),
        ];
        let page = markdown(&Report {
            about: String::new(),
            sets: vec![census::from_rows(Set::A, &rows)],
            readings: Vec::new(),
            errors: Vec::new(),
            tops: Tops {
                reaching: 0,
                nearest: None,
                lower: None,
                floors: Floors::default(),
                clipped: Vec::new(),
            },
            smoother: Vec::new(),
            cards: Vec::new(),
            intervals: Intervals {
                calibration_flights: 0,
                calibration_withheld: 0,
                calibration_by_rule: Vec::new(),
                shares: Vec::new(),
                floor_shares: Vec::new(),
                known_air_shares: Vec::new(),
                sets: Vec::new(),
            },
        });
        assert!(page.contains("| A | 0 |"), "{page}");
        assert!(page.contains("first \\| second third |"), "{page}");
    }

    /// The tops past the clip must be there, enough of them, and not miss more than their share.
    #[test]
    fn the_tops_past_the_clip_can_fail_the_command() {
        let flight = |truth: f64, k: u64| intervals::FlightSaid {
            known_air: Vec::new(),
            day_offset_k: f64::NAN,
            kept_s: 2.0,
            index: k,
            design: 0,
            logger: "altos",
            air_offset_k: 0.0,
            said: vec![(
                Quantity::TopAcceleration,
                intervals::Said::PastClip(intervals::ComparedFloor {
                    reading: 0.0,
                    bound: 1.0,
                    low: 0.0,
                    standard_error: 1.0,
                    truth,
                }),
            )],
        };
        let of = |flights: &[intervals::FlightSaid]| {
            past_clip_problem(
                Set::A,
                &intervals::check(Quantity::TopAcceleration, flights),
            )
        };
        let enough = intervals::LEAST_FLOORS;
        let held: Vec<_> = (0..enough).map(|k| flight(1.0, k)).collect();
        assert_eq!(of(&held), None);
        let too_few: Vec<_> = (0..enough - 1).map(|k| flight(1.0, k)).collect();
        assert!(of(&too_few).unwrap().contains("only 148"));
        let missing: Vec<_> = (0..enough).map(|k| flight(-1.0, k)).collect();
        assert!(of(&missing).unwrap().contains("miss more"));
        assert!(of(&[]).unwrap().contains("no top past the clip"));
        // Another reading has none to read, and that's no fault.
        assert_eq!(
            past_clip_problem(Set::A, &intervals::check(Quantity::Burnout, &[])),
            None
        );
    }

    /// A reading too low flatters the height, the top speed, the top acceleration and the rates,
    /// and no time.
    #[test]
    fn the_flattering_side_is_low_for_the_height_the_speed_the_load_and_the_rates() {
        let low: Vec<Quantity> = intervals::STATED
            .into_iter()
            .filter(|q| flatters_low(*q))
            .collect();
        assert_eq!(
            low,
            [
                Quantity::ApogeeHeight,
                Quantity::TopSpeed,
                Quantity::DescentRate,
                Quantity::TopAcceleration,
                Quantity::DrogueRate,
                Quantity::MainRate,
            ]
        );
    }

    /// The intervals' section names a failing reading, and each probe that passes, in bold.
    #[test]
    fn the_intervals_section_marks_what_fails() {
        use hpr_flightdata::readings::Interval;
        use intervals::{Compared, Said};
        // Every truth at the middle of its interval: no tail misses its 5%, so the test fails, and
        // so does every probe.
        let flights: Vec<FlightSaid> = (0..100)
            .map(|index| FlightSaid {
                known_air: Vec::new(),
                day_offset_k: f64::NAN,
                kept_s: 2.0,
                index,
                design: 0,
                logger: "altos",
                air_offset_k: 0.0,
                said: vec![(
                    Quantity::ApogeeHeight,
                    Said::Stated(Compared {
                        reading: 0.0,
                        bound: 1.0,
                        interval: Interval {
                            low: -1.0,
                            high: 1.0,
                        },
                        truth: 0.0,
                    }),
                )],
            })
            .collect();
        let check = intervals::check(Quantity::ApogeeHeight, &flights);
        let probe_passes = check
            .probes
            .iter()
            .map(|(probe, test)| (*probe, test.passes()))
            .collect();
        let made = Intervals {
            calibration_flights: 2000,
            calibration_withheld: 362,
            calibration_by_rule: vec![ByRule {
                logger: "eggtimer".to_owned(),
                quantity: Quantity::MainRate,
                reason: code(&hpr_flightdata::readings::Reason::SampledTooSlowly),
                withheld: 320,
                flights: 321,
            }],
            floor_shares: Vec::new(),
            known_air_shares: Vec::new(),
            shares: vec![FittedShares {
                quantity: Quantity::ApogeeHeight,
                stated: 1638,
                fitted: Shares {
                    low: -0.63,
                    high: 0.637,
                },
                library: Shares {
                    low: -0.63,
                    high: 0.637,
                },
            }],
            sets: vec![IntervalSet {
                set: Set::A,
                checks: vec![IntervalCheck {
                    holds: check.holds(),
                    probe_passes,
                    floor_passes: None,
                    check,
                }],
                known_air: Vec::new(),
                by_rule: Vec::new(),
                known_air_again: Vec::new(),
            }],
        };
        let mut page = String::new();
        intervals_section(&mut page, &made);
        assert!(
            page.contains("| apogee height | 1638 | -0.63 | 0.637 |"),
            "{page}"
        );
        assert!(
            page.contains(
                "| A | apogee height | 100 | 0 / 100 / 0 | 0% | 0% | 0 | 0 | **fails** |"
            ),
            "{page}"
        );
        assert!(page.contains("0 / 100 / 0, fails |"), "{page}");
        assert!(
            page.contains(
                "| Calibration | eggtimer | main rate | `sampled_too_slowly` | 320 | 321 |"
            ),
            "{page}"
        );
        assert!(
            page.contains("| rocketpy-bella-lui | **0 / 100 / 0** |"),
            "{page}"
        );
        // The height's flattering side is low; its row says so.
        assert!(page.contains("| A | apogee height | low | "), "{page}");
        // One table per set; each group's counts alone fail too: in bold.
        assert!(
            page.contains("\nSet A:\n\n| Logger | apogee height |"),
            "{page}"
        );
        assert!(page.contains("| altos | **0 / 100 / 0** |"), "{page}");
        assert!(
            page.contains("| −10 to +10 K | **0 / 100 / 0** |"),
            "{page}"
        );
    }

    /// A reading withheld from a log with a barometer, or read with no interval, would leave the
    /// counts with its misses: each is named. The GNSS-only tracker's withheld apogee isn't, nor
    /// the top speed withheld at its transonic mark.
    #[test]
    fn a_reading_that_leaves_the_counts_is_named() {
        use hpr_flightdata::readings::Reason;
        use intervals::Said;
        let flight = |logger: &'static str, said: Said| FlightSaid {
            known_air: Vec::new(),
            day_offset_k: f64::NAN,
            kept_s: 2.0,
            index: 7,
            design: 0,
            logger,
            air_offset_k: 0.0,
            said: vec![(Quantity::ApogeeHeight, said)],
        };
        let flights = [
            flight("gnss-tracker", Said::Withheld(Reason::ReceiverLag)),
            flight("altos", Said::Withheld(Reason::NoClimb)),
            flight("rrc3", Said::Unstated),
        ];
        let problems = dropped(Set::A, &flights);
        assert_eq!(problems.len(), 2, "{problems:?}");
        // The top speed past its transonic mark is withheld by its own rule; no other reading is.
        let transonic = |quantity: Quantity| FlightSaid {
            known_air: Vec::new(),
            day_offset_k: f64::NAN,
            kept_s: 2.0,
            said: vec![(quantity, Said::Withheld(Reason::Transonic))],
            ..flight("altos", Said::Unstated)
        };
        assert!(dropped(Set::A, &[transonic(Quantity::TopSpeed)]).is_empty());
        let liftoff = dropped(Set::A, &[transonic(Quantity::Liftoff)]);
        assert_eq!(liftoff.len(), 1, "{liftoff:?}");
        assert!(
            liftoff[0].contains("liftoff withheld (Transonic)"),
            "{liftoff:?}"
        );
        // A top speed withheld for any other reason is named.
        let noisy = FlightSaid {
            known_air: Vec::new(),
            day_offset_k: f64::NAN,
            kept_s: 2.0,
            said: vec![(Quantity::TopSpeed, Said::Withheld(Reason::NoisySpeed))],
            ..flight("altos", Said::Unstated)
        };
        let noisy = dropped(Set::A, &[noisy]);
        assert_eq!(noisy.len(), 1, "{noisy:?}");
        assert!(
            noisy[0].contains("top speed withheld (NoisySpeed)"),
            "{noisy:?}"
        );
        // What the file can't hold is excused, whichever of its reasons the reader names first, and counted by its logger.
        for (reason, code) in [
            (Reason::SampledTooSlowly, "sampled_too_slowly"),
            (Reason::TrackGap, "track_gap"),
        ] {
            let by_file = |logger: &'static str| FlightSaid {
                said: vec![(Quantity::MainRate, Said::Withheld(reason))],
                ..flight(logger, Said::Unstated)
            };
            let slow = [by_file("eggtimer"), by_file("altos"), flights[2].clone()];
            assert_eq!(dropped(Set::A, &slow[..2]).len(), 1);
            let counted = by_rule(&slow);
            assert_eq!(counted.len(), 1, "{counted:?}");
            assert_eq!((counted[0].withheld, counted[0].flights), (1, 1));
            assert_eq!(counted[0].logger, "eggtimer");
            assert_eq!(counted[0].reason, code);
        }
        // A landing the reader can't place on an RRC3's pad is excused, until more than 1 in 100 are.
        let landings = |lost: usize, of: usize| -> Vec<FlightSaid> {
            (0..of)
                .map(|k| {
                    let said = if k < lost {
                        Said::Withheld(Reason::EndsBeforeLanding)
                    } else {
                        Said::Absent
                    };
                    let mut flight = flight("rrc3", said);
                    flight.said[0].0 = Quantity::Landing;
                    flight
                })
                .collect()
        };
        assert!(dropped(Set::A, &landings(1, 100)).is_empty());
        assert_eq!(by_rule(&landings(1, 100))[0].reason, "ends_before_landing");
        for (lost, of) in [(1, 99), (2, 199), (100, 100)] {
            let problems = dropped(Set::A, &landings(lost, of));
            assert_eq!(problems.len(), 1, "{lost} of {of}: {problems:?}");
            assert!(problems[0].contains("rrc3 flights lose their landing"));
        }
        // So is a top acceleration from a file that starts in the thrust.
        let mut thrust = flight("altos", Said::StartsInThrust);
        thrust.said[0].0 = Quantity::TopAcceleration;
        let thrust = [thrust];
        assert!(dropped(Set::A, &thrust).is_empty());
        assert_eq!(by_rule(&thrust)[0].reason, STARTS_IN_THRUST);
        assert!(problems[0].contains("a flight 7 (altos): apogee height withheld (NoClimb)"));
        assert!(problems[1].contains("(rrc3): apogee height read with no interval"));
    }

    /// The tops: a share of 1 reaches the range, the nearest is the largest share, the flights
    /// set to a lower range are counted against it, and each top read as a floor is named by its
    /// flight's profile, its log and its cause, and counted by cause; with none, the page says so.
    #[test]
    fn the_tops_name_the_nearest_and_each_clipped() {
        let floor = |clip: Option<Clip>| Outcome::Floor {
            error: -1.0,
            bound: 2.0,
            clip,
            thrust_in_part: false,
        };
        let in_part = Outcome::Floor {
            error: -1.0,
            bound: 2.0,
            clip: None,
            thrust_in_part: true,
        };
        let given = Outcome::Given {
            error: 0.5,
            bound: 2.0,
        };
        let lower = held::lower_range_name();
        let flights: Vec<FlightOutcomes> = vec![
            (
                0,
                vec![
                    ("altos".to_owned(), vec![(Quantity::TopAcceleration, given)]),
                    (
                        "its accelerometer at 20 Hz".to_owned(),
                        vec![
                            (Quantity::TopAcceleration, floor(Some(Clip::Flat))),
                            (Quantity::Burnout, floor(None)),
                        ],
                    ),
                ],
            ),
            (
                1,
                vec![("rrc3".to_owned(), vec![(Quantity::Burnout, floor(None))])],
            ),
            (
                2,
                vec![
                    (
                        "imu-500hz".to_owned(),
                        vec![(Quantity::TopAcceleration, given)],
                    ),
                    (
                        lower.clone(),
                        vec![(Quantity::TopAcceleration, floor(Some(Clip::Range)))],
                    ),
                ],
            ),
            (
                3,
                vec![
                    (
                        "imu-500hz".to_owned(),
                        vec![(Quantity::TopAcceleration, in_part)],
                    ),
                    (
                        "its accelerometer at 20 Hz".to_owned(),
                        vec![(Quantity::TopAcceleration, floor(None))],
                    ),
                ],
            ),
        ];
        let each: Vec<FlightTop> = vec![
            (0, "altos", Some(0.25), None),
            (1, "rrc3", None, None),
            (2, "imu-500hz", Some(1.0), Some(4.0)),
            (3, "imu-500hz", Some(0.1), Some(0.4)),
        ];
        let made = tops(&flights, &each);
        assert_eq!(made.reaching, 1);
        let nearest = made.nearest.as_ref().unwrap();
        assert_eq!((nearest.flight, nearest.share), (2, 1.0));
        assert_eq!(
            made.lower,
            Some(Lower {
                log: lower.clone(),
                flights: 2,
                reaching: 1,
            })
        );
        assert_eq!(
            made.floors,
            Floors {
                at_range: 1,
                flat: 1,
                thrust_in_part: 1,
                sampled_too_seldom: 1,
            }
        );
        let causes: Vec<(u64, &str, &str)> = made
            .clipped
            .iter()
            .map(|c| (c.flight, c.log.as_str(), c.cause.as_str()))
            .collect();
        assert_eq!(
            causes,
            [
                (0, "its accelerometer at 20 Hz", "flat"),
                (2, lower.as_str(), "range"),
                (3, "imu-500hz", "thrust_in_part"),
            ]
        );
        let mut page = String::new();
        tops_paragraph(&mut page, &made);
        assert!(
            page.contains("1 tuning flight's true top acceleration reaches"),
            "{page}"
        );
        assert!(
            page.contains(&format!(
                "With {lower}, 1 of the 2 flights logged so have a true top that reaches"
            )),
            "{page}"
        );
        assert!(
            page.contains(
                "Tops read as floors: 4; clipped at the part's range, 1; held flat at the top, 1; \
                 where the accelerometer holds the thrust only in part, with no start or no end to \
                 it, 1; sampled too seldom to be sure of the motor's peak, 1."
            ),
            "{page}"
        );
        assert!(
            page.contains("Held flat at the top: its accelerometer at 20 Hz, altos flights 0."),
            "{page}"
        );
        assert!(
            page.contains(&format!(
                "Clipped at the part's range: {lower}, imu-500hz flights 2."
            )),
            "{page}"
        );
        assert!(
            page.contains("The thrust held in part: imu-500hz, imu-500hz flights 3."),
            "{page}"
        );
        let none = tops(&flights[..1], &[(0, "altos", Some(0.25), None)]);
        let mut page = String::new();
        tops_paragraph(&mut page, &none);
        assert!(
            page.contains("No tuning flight's true top acceleration reaches"),
            "{page}"
        );
        assert!(!page.contains("logged so"), "{page}");
        let mut page = String::new();
        tops_paragraph(&mut page, &tops(&[], &[]));
        assert!(
            page.contains("No tuning flight's logger has an accelerometer"),
            "{page}"
        );
    }

    /// The height track's readings are the first of [`Quantity::ALL`], the table's split.
    #[test]
    fn the_first_table_holds_the_height_tracks_readings() {
        assert_eq!(Quantity::ALL[HEIGHT_READINGS - 1], Quantity::DescentRate);
        assert_eq!(Quantity::ALL[HEIGHT_READINGS], Quantity::TopAcceleration);
    }

    #[test]
    fn a_number_reads_as_the_census_holds_it() {
        assert_eq!(number(4_810.0), "4810");
        assert_eq!(number(0.269), "0.269");
        assert_eq!(number(-14.6), "-14.6");
        assert_eq!(number(-0.0), "0");
        assert_eq!(number(0.000_123), "0.000123");
    }

    #[test]
    fn a_mean_rounded_to_zero_keeps_its_sign() {
        let mean = |x: f64| signed(signed_mean(x, 237.0));
        assert_eq!(mean(0.0742), "+0");
        assert_eq!(mean(-0.0738), "-0");
        assert_eq!(mean(1.07), "+1");
        assert_eq!(mean(-1.6), "-2");
        assert_eq!(mean(f64::NAN), "NaN");
    }
}
