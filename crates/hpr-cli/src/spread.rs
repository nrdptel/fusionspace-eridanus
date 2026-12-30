//! The apogee's ranges `hpr sim` prints under the apogee and draws as the plot's band (decision
//! record ADR-387).
//!
//! After its own flight, `hpr sim` flies the same flight [`ScatteredFlights::RUNS`] times more on
//! the spreads of a rocket known only by its design file ([`Dispersion::design_file`]), each as
//! far as its apogee ([`fly`]), and gives the apogee's 50% and 90% ranges over those flights
//! (`hpr_analysis::statistics::Distribution::widest_range`). A run on those spreads, of that
//! size, was counted against logged flights: each of 60 logged flights of fliers' own designs
//! was flown as one, and its logged apogee placed against its run's ranges
//! (`validation/reports/apogee-ranges.json`, decision record ADR-386; ADR-387 decision 5 says
//! how those flights differed from a user's). The counts are here ([`LOGS`], [`LOGS_HELD`]),
//! and a test holds each to the committed report, so a regenerated report that moves one fails
//! until the readout moves with it.
//!
//! A range is never printed without its count beside it: a "90% range" claims a share of real
//! flights, and the share measured is 50 of 60.
//!
//! A scattered flight that reaches no apogee widens the ranges, and never narrows them: it is
//! counted beyond both ends of each, so a range printed lies around every range those flights
//! could have left. Where an edge then falls on such a flight, neither range is given. A range
//! a flier plans by must not look tighter than the flights allow.

use std::collections::BTreeSet;

use hpr::FlightBuilder;
use hpr::hpr_analysis::montecarlo::{Climb, Dispersion};
use hpr::hpr_core::interp::Side;
use hpr::hpr_sim::{BeyondTable, Environment, ProfileTable};
use hpr::ranges::{ApogeeRanges, ScatteredFlights};
pub(crate) use hpr::ranges::{LOGS, LOGS_HELD, SEED, Unranked};

use crate::Out;
use crate::output::{
    InputWarning, McDispersion, SimApogeeRange, SimApogeeSpread, SimRangesIssue, WarningKind,
};
use crate::units::{FOOT_M, fixed};

/// What is scattered, as the note and the figure's caption list it.
pub(crate) const SCATTERED: &str = "the mass without motors, the drag, the motors' impulse and \
                                    burn time and the rail's angles";

/// Why a flight is given no ranges without a run being flown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Skipped {
    /// `--no-spread` was given.
    Asked,
    /// The apogee itself is marked "not a prediction": the rocket is unstable under power.
    Unstable,
    /// A motor lit after the apogee, which is then the first peak and not the flight's top.
    MotorLitAfterApogee,
}

impl Skipped {
    /// The reason, as the readout and the JSON document give it.
    pub(crate) fn reason(self) -> String {
        match self {
            Self::Asked => "--no-spread left out the scattered flights they come from".to_owned(),
            Self::Unstable => hpr::ranges::UNSTABLE.to_owned(),
            Self::MotorLitAfterApogee => hpr::ranges::MOTOR_LIT_AFTER_APOGEE.to_owned(),
        }
    }
}

/// The library's design-file spreads in the units of `hpr mc`'s options.
pub(crate) fn dispersion() -> McDispersion {
    let spreads = Dispersion::design_file();
    McDispersion {
        mass_sd_fraction: spreads.dry_mass_sd_fraction,
        cg_sd_m: spreads.cg_sd_m,
        drag_sd_fraction: spreads.drag_sd_fraction,
        impulse_sd_fraction: spreads.impulse_sd_fraction,
        burn_time_sd_fraction: spreads.burn_time_sd_fraction,
        delay_sd_s: spreads.ejection_delay_sd_s,
        wind_sd_fraction: spreads.wind_speed_sd_fraction,
        wind_from_sd_deg: degrees(spreads.wind_heading_sd_rad),
        inclination_sd_deg: degrees(spreads.rail_elevation_sd_rad),
        heading_sd_deg: degrees(spreads.rail_azimuth_sd_rad),
        deployment_lag_sd_s: spreads.deployment_lag_sd_s,
    }
}

/// An angle in degrees, to the 12 places that give back the whole degrees the library's spreads
/// were written in: 1° turned to radians and back is 1 to within a few parts in 10¹⁶.
fn degrees(rad: f64) -> f64 {
    (rad.to_degrees() * 1e12).round() / 1e12
}

/// Flies the scattered flights of the flight `builder` flies and gives the apogee's ranges, or
/// what was flown and why no range is given. The progress line is `hpr mc`'s.
///
/// Only the climbs are used, so each flight stops once its apogee is decided
/// (`MonteCarlo::sample_climb`, decision record ADR-391). That is the apogee of the same
/// flight flown to the ground, bit for bit, in less time (`docs/perf.md`), and a test holds the
/// ranges to those of the flights flown to the ground. A flight that would stop with an error
/// on its way down, past its apogee, counts with the apogee it reached.
///
/// The third item is each scattered flight's apogee height above the ground, m, `None` for one
/// with no apogee; none where the run wasn't set up. [`past_the_top`] reads them. They hold the
/// apogees no range ranks too, those of flights unstable under power or lit again: such a flight
/// flew in that air all the same.
pub(crate) fn fly(
    builder: &FlightBuilder<'_>,
    to: &mut Out<'_>,
) -> (Option<SimApogeeSpread>, Option<String>, Vec<Option<f64>>) {
    let scattered = match ScatteredFlights::of(builder) {
        Ok(scattered) => scattered,
        Err(why) => return (None, Some(why), Vec::new()),
    };
    let climbs = crate::mc::each_flight(ScatteredFlights::RUNS, to, |index| scattered.climb(index));
    let (spread, not_given) = ranges(&climbs);
    let heights_m = climbs.iter().map(|climb| (*climb)?.apogee_m).collect();
    (spread, not_given, heights_m)
}

/// The note beside the ranges of a rocket of `stages` stages, `mounts` each motor's mount, where more
/// than one stage or more than one mount is scattered. Each stage's mass, and each mount's impulse and
/// burn time, is drawn on its own (`MonteCarlo::draw`), so the whole rocket's spread by less than
/// the figure each is drawn at: two equal stages' masses by 7.6%, not 10.75%. That figure was
/// measured on whole rockets, and no source says how far one stage's error goes with another's.
/// `None` for one stage and one mount.
pub(crate) fn drawn_apart<'a>(
    stages: usize,
    mounts: impl Iterator<Item = &'a str>,
) -> Option<String> {
    let mounts: BTreeSet<&str> = mounts.collect();
    let each = match (stages > 1, mounts.len() > 1) {
        (true, true) => "each stage's mass and each mount's motor",
        (true, false) => "each stage's mass",
        (false, true) => "each mount's motor",
        (false, false) => return None,
    };
    Some(format!(
        "the apogee's ranges scatter {each} on its own. An error they share, such as the same \
         finish left out of every stage or motors of one lot, moves the apogee further than \
         errors that partly cancel, so these ranges may be too narrow"
    ))
}

/// The note beside scattered flights whose split may drop a motor of its own stage still burning
/// (`Separation::drops_burning`, ADR-172). Each mount's burn time is drawn on its own, and the split
/// comes at the burnout of the mount that is first in the flight as designed. So another mount's motor
/// may still burn there, though none does in the flight as designed. How many flights drop one isn't
/// known here, and with a long delay after the burnout none does. A dropped
/// part flies with no thrust, so what that motor had left is in no part's flight. `None` where no
/// split may.
pub(crate) fn drops_a_burning_motor(separations: &[hpr::Separation]) -> Option<String> {
    separations
        .iter()
        .any(|separation| separation.drops_burning)
        .then(|| {
            "a scattered flight may drop a motor of a stage while it still burns, as each \
             mount's burn time is scattered on its own, and then leaves out the thrust it had \
             left. Where the split really waits for the last burnout, such a flight's apogee \
             reads low"
                .to_owned()
        })
}

/// The warnings for the scattered flights the apogee's ranges come from that rose past the top
/// of the `--weather` profile's levels (#1727), each at the profile's file `weather`. Each says
/// how many rose past, of how many reached an apogee, how far the highest went, and whether the
/// flight itself did, whose own warning is [`crate::sim::beyond_profile`]'s.
///
/// A scattered flight stops at its apogee (`fly`), so its apogee, `heights_m`, m above the ground,
/// stands for its highest point; `nominal_top_m` is the flight's own highest point. A scattered
/// flight's second climb after a motor lit past its apogee (#1236) is never flown here, so not
/// counted; `hpr mc`, which flies each to the ground, counts it, and the flight's own #1236
/// warning names its own. A NaN height counts as past, as the flight's own check counts it. Above the top the top
/// level's wind is held and the air continued from it, which no measurement or forecast gives,
/// and those flights' apogees are flown in it. None without `--weather`, where the wind and the
/// air are given at every height, or with every scattered flight under the top.
pub(crate) fn past_the_top(
    weather: Option<&str>,
    environment: &Environment,
    nominal_top_m: f64,
    heights_m: &[Option<f64>],
) -> Vec<InputWarning> {
    let Some(path) = weather else {
        return Vec::new();
    };
    // Heights above mean sea level, as the profile is read.
    let ground_msl_m = environment.site().height_m - environment.geoid_undulation_m;
    let read: Vec<f64> = heights_m
        .iter()
        .flatten()
        .map(|height_m| ground_msl_m + height_m)
        .collect();
    let unread = heights_m.len() - read.len();
    let Some(top_msl_m) = read.iter().copied().reduce(|top, height| {
        if top.is_nan() || height.is_nan() {
            f64::NAN
        } else {
            top.max(height)
        }
    }) else {
        return Vec::new();
    };
    let above: Vec<BeyondTable> = environment
        .beyond_tables([ground_msl_m, top_msl_m])
        .into_iter()
        .filter(|end| end.side == Side::Above)
        .collect();
    // The wind's and the air's tops share one message when they share one height.
    let mut levels: Vec<f64> = above.iter().map(|end| end.level_msl_m).collect();
    levels.dedup_by(|a, b| a.to_bits() == b.to_bits());
    levels
        .into_iter()
        .map(|level_msl_m| {
            let at_level = |table: ProfileTable| {
                above.iter().any(|end| {
                    end.table == table && end.level_msl_m.to_bits() == level_msl_m.to_bits()
                })
            };
            let (whose, held) = match (at_level(ProfileTable::Wind), at_level(ProfileTable::Air)) {
                (true, true) => (
                    "the weather profile's",
                    "the top level's wind is held and the air is the standard atmosphere's, \
                     continued from that level",
                ),
                (true, false) => ("the wind table's", "the top level's wind is held"),
                _ => (
                    "the air table's",
                    "the air is the standard atmosphere's, continued from the top level",
                ),
            };
            let past = |height_msl_m: f64| height_msl_m.is_nan() || height_msl_m > level_msl_m;
            let count = read.iter().filter(|&&height| past(height)).count();
            let itself = if past(ground_msl_m + nominal_top_m) {
                "the flight itself rose above it too"
            } else {
                "the flight itself stayed below it"
            };
            let unread = match unread {
                0 => String::new(),
                1 => {
                    ", and 1 more failed or reached no apogee, so its height went unread".to_owned()
                }
                unread => format!(
                    ", and {unread} more failed or reached no apogee, so their heights went unread"
                ),
            };
            InputWarning {
                at: crate::sim::file_name(path),
                kind: WarningKind::Unusual,
                message: format!(
                    "{count} of the {} scattered flights the apogee's ranges come from rose above \
                     {whose} highest level at {level_msl_m:.0} m above sea level, the highest to \
                     {top_msl_m:.0} m, {:.0} m above it; {itself}{unread}. Above that level \
                     {held}, so what those flights met there, up to their apogees, is no \
                     measurement or forecast",
                    read.len(),
                    top_msl_m - level_msl_m,
                ),
            }
        })
        .collect()
}

/// The apogee's ranges over a run's flights, each as far as its apogee, or `None` for one that
/// failed ([`ApogeeRanges::of`]), as the output states them.
fn ranges(climbs: &[Option<Climb>]) -> (Option<SimApogeeSpread>, Option<String>) {
    // No distribution at all: a run of no flights has nothing to state.
    if climbs.is_empty() {
        return (None, ApogeeRanges::of(climbs).not_given);
    }
    stated(ApogeeRanges::of(climbs))
}

/// The library's ranges as the output states them, with the run's seed, its spreads and each
/// issue's address: both ranges with their counts, or neither and why.
fn stated(found: ApogeeRanges) -> (Option<SimApogeeSpread>, Option<String>) {
    let spread = SimApogeeSpread {
        runs: found.runs,
        seed: SEED,
        without_apogee: found.without_apogee,
        unstable: found.unstable,
        motor_lit_after_apogee: found.motor_lit_after_apogee,
        dispersion: dispersion(),
        median_m: found.median_m,
        issues: found
            .issues
            .iter()
            .map(|caution| SimRangesIssue {
                issue: caution.issue,
                message: caution.message.clone(),
                url: format!("{}{}", crate::sim_text::ISSUES_URL, caution.issue),
            })
            .collect(),
        ranges: found
            .ranges
            .iter()
            .map(|range| SimApogeeRange {
                level: range.level,
                low_m: range.low_m,
                high_m: range.high_m,
                logs_held: range.logs_held,
                logs: range.logs,
            })
            .collect(),
    };
    (Some(spread), found.not_given)
}

/// The percent of a level, whole: `90` for 0.9.
pub(crate) fn percent(level: f64) -> String {
    fixed(level * 100.0, 0)
}

/// A range's edges in meters to a tenth and in whole feet, each rounded outward, the low edge
/// down and the high edge up, so the range printed is never narrower than the range found:
/// `239.1 to 441.9 m (784 to 1450 ft)`.
pub(crate) fn edges(range: &SimApogeeRange) -> String {
    let (low_m, high_m) = outward_m(range);
    let (low_ft, high_ft) = outward_ft(range);
    format!(
        "{} to {} m ({} to {} ft)",
        fixed(low_m, 1),
        fixed(high_m, 1),
        fixed(low_ft, 0),
        fixed(high_ft, 0)
    )
}

/// A range's edges in meters, to a tenth, rounded outward: the low edge to the tenth at or
/// below it, the high edge to the tenth at or above it, with no allowance for a value a hair
/// off a tenth.
pub(crate) fn outward_m(range: &SimApogeeRange) -> (f64, f64) {
    (
        (range.low_m * 10.0).floor() / 10.0,
        (range.high_m * 10.0).ceil() / 10.0,
    )
}

/// A range's edges in feet, whole, rounded outward the same way.
pub(crate) fn outward_ft(range: &SimApogeeRange) -> (f64, f64) {
    (
        (range.low_m / FOOT_M).floor(),
        (range.high_m / FOOT_M).ceil(),
    )
}

/// What a range's line says after its edges: the count that keeps a level from standing bare.
pub(crate) fn held(range: &SimApogeeRange) -> String {
    format!(
        "such a range held the logged apogee on {} of {} flights",
        range.logs_held, range.logs
    )
}

/// The scattered flights of `spread` that no range could rank, by why.
pub(crate) fn unranked(spread: &SimApogeeSpread) -> Unranked {
    Unranked {
        without_apogee: spread.without_apogee,
        unstable: spread.unstable,
        motor_lit_after_apogee: spread.motor_lit_after_apogee,
    }
}

/// What the readout says of the scattered flights no range could rank, when there are any.
pub(crate) fn unranked_words(spread: &SimApogeeSpread) -> Option<String> {
    unranked(spread).beyond_both_ends(spread.runs, |count| count.to_string())
}

/// The trust note's sentences on the ranges, said when they are shown: what was scattered, what
/// the counts are of, that the 50% range held too few, and which way the misses went.
pub(crate) fn checked() -> String {
    let [(_, half), (_, most)] = LOGS_HELD;
    format!(
        "The apogee's ranges are from this flight flown many times more with {SCATTERED} \
         scattered, as for a rocket known only by its design file. On those {LOGS} flights such \
         a 90% range held the logged apogee on {most} and such a 50% range on {half}, too few \
         for a 50% range; in most misses the logged apogee fell below its range. "
    )
}

#[cfg(test)]
mod tests {
    use hpr::hpr_analysis::AnalysisError;
    use hpr::hpr_analysis::montecarlo::{DESIGN_FILE_SAMPLES, MonteCarlo};
    use hpr::hpr_analysis::statistics::Distribution;
    use hpr::hpr_atmos::{LayeredWind, WindInterpolation, WindLevel};
    use hpr::hpr_core::geodesy::Geodetic;
    use hpr::ranges::{RangesIssue, STEP_LIMIT, not_set_up, past_step_limit, set_up, step_limit};

    use super::*;

    /// The note names what is drawn apart: stages, mounts or both, a mount named twice once. A
    /// rocket of one of each has none.
    #[test]
    fn what_is_drawn_apart_is_named() {
        let named = |stages: usize, mounts: &[&str]| {
            let said = drawn_apart(stages, mounts.iter().copied())?;
            let (_, rest) = said.split_once("the apogee's ranges scatter ").unwrap();
            Some(rest.split_once(" on its own.").unwrap().0.to_owned())
        };
        assert_eq!(named(1, &["aft"]), None);
        assert_eq!(named(1, &["aft", "aft"]), None);
        assert_eq!(named(2, &["aft"]).unwrap(), "each stage's mass");
        assert_eq!(named(1, &["aft", "fore"]).unwrap(), "each mount's motor");
        assert_eq!(
            named(2, &["aft", "fore"]).unwrap(),
            "each stage's mass and each mount's motor"
        );
    }

    /// The note on a motor dropped while it burns comes with a split that may drop one, whichever
    /// of a rocket's splits that is, and with no other.
    #[test]
    fn a_split_that_may_drop_a_burning_motor_is_noted() {
        let plain = hpr::Separation::new(hpr::Trigger::Apogee, 0);
        assert_eq!(drops_a_burning_motor(&[]), None);
        assert_eq!(drops_a_burning_motor(&[plain]), None);
        let note = drops_a_burning_motor(&[plain, plain.dropping_burning()]).unwrap();
        assert!(
            note.starts_with("a scattered flight may drop a motor"),
            "{note}"
        );
    }

    /// Issue #1727: where scattered flights rise past the `--weather` profile's top and the
    /// flight itself stays under it, the warning counts those that did, of those with an apogee,
    /// gives the highest's height and how far past, says the flight stayed below, and names those
    /// it couldn't read. With every scattered flight under the top, or no profile, none.
    #[test]
    fn scattered_flights_past_the_top_are_counted_with_the_flight_under_it() {
        let level = |height_msl_m: f64| WindLevel {
            height_msl_m,
            speed_m_s: 6.0,
            direction_from_rad: 1.0,
        };
        let site = Geodetic::from_degrees(32.99, -106.97, 1400.0).unwrap();
        let environment = Environment::standard(site).unwrap().with_wind(
            LayeredWind::new(
                vec![level(1400.0), level(3000.0)],
                WindInterpolation::default(),
            )
            .unwrap(),
        );
        // The flight to 2,950 m above sea level, under the top at 3,000 m; of the scattered ones,
        // two past it, to 3,120 and 3,010 m, two under, and one with no apogee.
        let heights = [Some(1720.0), Some(1500.0), None, Some(1610.0), Some(1200.0)];
        let warnings = past_the_top(Some("dir/profile.json"), &environment, 1550.0, &heights);
        let [warning] = &warnings[..] else {
            panic!("{warnings:?}")
        };
        assert_eq!(warning.at, "profile.json");
        assert_eq!(warning.kind, WarningKind::Unusual);
        assert_eq!(
            warning.message,
            "2 of the 4 scattered flights the apogee's ranges come from rose above the wind \
             table's highest level at 3000 m above sea level, the highest to 3120 m, 120 m above \
             it; the flight itself stayed below it, and 1 more failed or reached no apogee, so \
             its height went unread. Above that level the top level's wind is held, so what those flights \
             met there, up to their apogees, is no measurement or forecast"
        );
        // The flight past it too, every scattered flight read.
        let warnings = past_the_top(Some("profile.json"), &environment, 1650.0, &[Some(1610.0)]);
        assert!(
            warnings[0].message.starts_with(
                "1 of the 1 scattered flights the apogee's ranges come from rose above the wind \
                 table's highest level at 3000 m above sea level, the highest to 3010 m, 10 m \
                 above it; the flight itself rose above it too. Above"
            ),
            "{}",
            warnings[0].message
        );
        // Every scattered flight under the top, none read, or no profile: no warning, whatever
        // the flight itself did (its own warning is the flight's).
        let under = [Some(1599.0), Some(1200.0)];
        assert!(past_the_top(Some("profile.json"), &environment, 1650.0, &under).is_empty());
        assert!(past_the_top(Some("profile.json"), &environment, 1650.0, &[None]).is_empty());
        assert!(past_the_top(None, &environment, 1550.0, &heights).is_empty());
        // A height that isn't a number counts as past.
        let warnings = past_the_top(Some("p.json"), &environment, 1550.0, &[Some(f64::NAN)]);
        assert!(
            warnings[0]
                .message
                .starts_with("1 of the 1 scattered flights"),
            "{warnings:?}"
        );
    }

    /// The committed ranges report, read from the repository.
    fn report() -> serde_json::Value {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../validation/reports/apogee-ranges.json"
        );
        let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"));
        serde_json::from_str(&text).unwrap_or_else(|e| panic!("{path}: {e}"))
    }

    /// The counts beside the ranges are the committed report's, over every flight it compares,
    /// and the run it counted is the run flown here: its size, and its six standard deviations
    /// in the report's order and units. "Too few" and "most misses ended below the range" are
    /// the report's too: 50% lies outside its bounds, and at each level more logs ended below
    /// their range than above it.
    #[test]
    fn the_counts_and_the_run_are_the_committed_reports() {
        let report = report();
        assert_eq!(report["samples"].as_u64(), Some(DESIGN_FILE_SAMPLES));
        let set = &report["sets"][0];
        assert_eq!(set["name"], "every flight compared");
        let coverage = &set["coverage"];
        assert_eq!(coverage["flights"].as_u64(), Some(LOGS as u64));
        let levels = coverage["levels"].as_array().unwrap();
        assert_eq!(levels.len(), LOGS_HELD.len());
        for (row, (level, held)) in levels.iter().zip(LOGS_HELD) {
            assert_eq!(row["level"].as_f64(), Some(level));
            assert_eq!(row["held"].as_u64(), Some(held as u64));
            assert!(row["log_below"].as_u64() > row["log_above"].as_u64());
        }
        assert_eq!(levels[0]["level_inside"].as_bool(), Some(false));
        assert!(levels[0]["upper_percent"].as_f64().unwrap() < 50.0);
        let given = dispersion();
        let flown = [
            ("mass without motors", "fraction", given.mass_sd_fraction),
            (
                "zero-lift drag coefficient",
                "fraction",
                given.drag_sd_fraction,
            ),
            ("total impulse", "fraction", given.impulse_sd_fraction),
            (
                "burn time, at the same impulse",
                "fraction",
                given.burn_time_sd_fraction,
            ),
            (
                "rail's angle above the horizon",
                "degrees",
                given.inclination_sd_deg,
            ),
            ("rail's heading", "degrees", given.heading_sd_deg),
        ];
        let spreads = report["spreads"].as_array().unwrap();
        assert_eq!(spreads.len(), flown.len());
        for (row, (input, unit, sigma)) in spreads.iter().zip(flown) {
            assert_eq!(row["input"], input);
            assert_eq!(row["unit"], unit);
            assert_eq!(row["sigma"].as_f64(), Some(sigma));
        }
        // Nothing else is scattered.
        assert_eq!(
            McDispersion {
                mass_sd_fraction: 0.0,
                drag_sd_fraction: 0.0,
                impulse_sd_fraction: 0.0,
                burn_time_sd_fraction: 0.0,
                inclination_sd_deg: 0.0,
                heading_sd_deg: 0.0,
                ..given
            },
            McDispersion::default()
        );
    }

    /// A range is printed outward: the low edge down, the high edge up, in meters and in feet,
    /// so the printed range holds the found one. Rounding to the nearest would print 239.2 m and
    /// 441.8 m here, a range narrower than the one found, and fail. An edge a hair past a tenth
    /// still moves a whole tenth outward: no allowance is made for it.
    #[test]
    fn a_ranges_edges_are_rounded_outward() {
        let range = SimApogeeRange {
            level: 0.9,
            low_m: 239.16,
            high_m: 441.83,
            logs_held: 50,
            logs: 60,
        };
        assert_eq!(edges(&range), "239.1 to 441.9 m (784 to 1450 ft)");
        let (low_m, high_m) = outward_m(&range);
        assert!(low_m <= range.low_m && high_m >= range.high_m);
        let (low_ft, high_ft) = outward_ft(&range);
        assert!(low_ft * FOOT_M <= range.low_m && high_ft * FOOT_M >= range.high_m);
        // An edge already on a tenth stays there.
        let even = SimApogeeRange {
            low_m: 100.0,
            high_m: 200.5,
            ..range
        };
        assert_eq!(outward_m(&even), (100.0, 200.5));
        let hair = SimApogeeRange {
            low_m: 100.0 - 1e-10,
            high_m: 200.5 + 1e-10,
            ..range
        };
        assert_eq!(outward_m(&hair), (99.9, 200.6));
        let (low_ft, high_ft) = outward_ft(&SimApogeeRange {
            low_m: 100.0 * FOOT_M - 1e-10,
            high_m: 200.0 * FOOT_M + 1e-10,
            ..range
        });
        assert_eq!((low_ft, high_ft), (99.0, 201.0));
        assert_eq!(percent(0.9), "90");
        assert_eq!(percent(0.5), "50");
    }

    /// Each range's line carries its count, the note says both counts, that the 50% range held
    /// too few and which way the misses went, and the flights with no apogee are said only when
    /// there are some. The note holds no number of four digits, which a readout would print
    /// plain and a figure grouped.
    #[test]
    fn a_level_never_stands_without_its_count() {
        let ranges: Vec<SimApogeeRange> = LOGS_HELD
            .iter()
            .map(|&(level, logs_held)| SimApogeeRange {
                level,
                low_m: 1.0,
                high_m: 2.0,
                logs_held,
                logs: LOGS,
            })
            .collect();
        assert_eq!(
            held(&ranges[0]),
            "such a range held the logged apogee on 18 of 60 flights"
        );
        assert_eq!(
            held(&ranges[1]),
            "such a range held the logged apogee on 50 of 60 flights"
        );
        let note = checked();
        assert!(note.contains("such a 90% range held the logged apogee on 50"));
        assert!(note.contains("such a 50% range on 18, too few for a 50% range"));
        assert!(note.contains("On those 60 flights"));
        assert!(note.contains("in most misses the logged apogee fell below its range"));
        assert!(note.contains("the mass without motors, the drag, the motors' impulse and burn"));
        assert!(!note.contains("1000") && !note.contains("1,000"), "{note}");
        let mut spread = SimApogeeSpread {
            runs: DESIGN_FILE_SAMPLES,
            seed: SEED,
            without_apogee: 0,
            unstable: 0,
            motor_lit_after_apogee: 0,
            dispersion: dispersion(),
            median_m: Some(1.5),
            issues: Vec::new(),
            ranges,
        };
        assert_eq!(unranked_words(&spread), None);
        spread.without_apogee = 12;
        assert_eq!(
            unranked_words(&spread).unwrap(),
            "12 of the 1000 scattered flights failed or reached no apogee; each is counted beyond both \
             ends of a range, so each end is as far out as those flights could have put it"
        );
        // The other two kinds, each beside the first, one flight and more.
        spread.unstable = 25;
        spread.motor_lit_after_apogee = 1;
        assert_eq!(
            unranked_words(&spread).unwrap(),
            "12 of the 1000 scattered flights failed or reached no apogee; 25 more were unstable under \
             power, so their apogees are not a prediction; 1 more lit a motor after its apogee, \
             which is then its first peak and not its top; each is counted beyond both ends of a \
             range, so each end is as far out as those flights could have put it"
        );
        spread.without_apogee = 0;
        spread.unstable = 0;
        spread.motor_lit_after_apogee = 2;
        assert!(unranked_words(&spread).unwrap().starts_with(
            "2 of the 1000 scattered flights lit a motor after their apogees, which are then \
             their first peaks and not their tops; each is counted"
        ));
        assert_eq!(
            Skipped::Asked.reason(),
            "--no-spread left out the scattered flights they come from"
        );
    }

    /// The climb of a stable flight with every motor lit on the way up, to `apogee_m`.
    fn climb(apogee_m: f64) -> Climb {
        Climb {
            apogee_m: Some(apogee_m),
            unstable: false,
            motor_lit_after_apogee: false,
        }
    }

    /// 1,000 flights, the first `flown` with apogees 1 m, 2 m and on, the rest failed.
    fn climbs(flown: usize) -> Vec<Option<Climb>> {
        // Cast: small whole numbers, exact.
        (1..=1000)
            .map(|i| (i <= flown).then(|| climb(i as f64)))
            .collect()
    }

    /// A flight unstable under power, or with a motor lit after its apogee, counts as one with no
    /// apogee: beyond both ends of each range, whatever height it reached, and too many leave no
    /// range, said by kind. Each is counted once, one that is both as unstable. Ranked by their
    /// heights, the 40 below would leave the 90% range at 50.95 to 950.05 m, and 200 of them would
    /// still give both ranges.
    #[test]
    fn flights_whose_apogee_is_no_prediction_are_counted_beyond_both_ends() {
        let marked = |unstable: usize, late: usize| {
            let mut climbs = climbs(1000);
            // Spread through the heights, so that where they'd have ranked can't matter.
            for (index, flight) in climbs.iter_mut().enumerate() {
                let flight = flight.as_mut().unwrap();
                let place = (index * 7) % 1000;
                flight.unstable = place < unstable;
                flight.motor_lit_after_apogee =
                    (unstable..unstable + late).contains(&place) || place == 0;
            }
            climbs
        };
        let (spread, why) = ranges(&marked(30, 10));
        let spread = spread.unwrap();
        assert_eq!(why, None);
        assert_eq!(
            (
                spread.without_apogee,
                spread.unstable,
                spread.motor_lit_after_apogee
            ),
            (0, 30, 10)
        );
        // The same as 40 flights that failed: the ranges of the 960 ranked, 40 beyond each end.
        let failed: Vec<Option<Climb>> = marked(30, 10)
            .into_iter()
            .map(|climb| climb.filter(|climb| climb.predicted_apogee_m().is_some()))
            .collect();
        assert_eq!(spread.ranges, ranges(&failed).0.unwrap().ranges);
        let most = spread.ranges[1];
        assert!(most.low_m < 50.95 && most.high_m > 950.05, "{most:?}");

        let (none, why) = ranges(&marked(200, 0));
        assert_eq!(none.unwrap().ranges, Vec::new());
        assert_eq!(
            why.as_deref(),
            Some(
                "200 of the 1000 scattered flights were unstable under power, so their apogees \
                 are not a prediction, too many to bound both ranges"
            )
        );
        // An apogee that isn't a number is no apogee, stable or not.
        let mut broken = climbs(1000);
        broken[3] = Some(Climb {
            unstable: true,
            ..climb(f64::NAN)
        });
        let broken = ranges(&broken).0.unwrap();
        assert_eq!((broken.without_apogee, broken.unstable), (1, 0));
    }

    /// A flight with no apogee never narrows a range, and too many leave none. Of 1000 flights
    /// with apogees 1 to 1000 m, the 90% range runs from 50.95 m to 950.05 m. With the top 12
    /// without an apogee, each counts below the low edge and above the high one: the low edge
    /// falls 12 flights, to 38.95 m, and the high edge stays, so the range printed lies around
    /// the range of the 988 that flew, 50.35 to 938.65 m, and around the range all 1000 gave.
    /// Placing them the other way round would move the high edge down and fail here. With 49
    /// the 90% range's low edge is still a flight's; with 50 it falls on a flight with no
    /// apogee, and neither range is given, with the reason.
    #[test]
    fn flights_with_no_apogee_widen_the_ranges_and_too_many_leave_none() {
        let apogees = |flown: usize| {
            // Cast: small whole numbers, exact.
            Distribution::new((1..=flown).map(|i| i as f64).collect(), 1000).unwrap()
        };
        let (all, why) = ranges(&climbs(1000));
        let all = all.unwrap();
        assert_eq!(why, None);
        assert_eq!((all.runs, all.without_apogee, all.seed), (1000, 0, SEED));
        assert_eq!(all.median_m, Some(500.5));
        let [half, most] = all.ranges[..] else {
            panic!("{all:?}")
        };
        assert_eq!((half.level, half.logs_held, half.logs), (0.5, 18, 60));
        assert_eq!((most.level, most.logs_held, most.logs), (0.9, 50, 60));
        assert!((most.low_m - 50.95).abs() < 1e-9 && (most.high_m - 950.05).abs() < 1e-9);
        assert!((half.low_m - 250.75).abs() < 1e-9 && (half.high_m - 750.25).abs() < 1e-9);

        let (cut, why) = ranges(&climbs(988));
        let cut = cut.unwrap();
        assert_eq!(why, None);
        assert_eq!(cut.without_apogee, 12);
        let [cut_half, cut_most] = cut.ranges[..] else {
            panic!("{cut:?}")
        };
        // The low edges 12 flights lower; the high edges the same order statistics.
        assert!((cut_most.low_m - 38.95).abs() < 1e-9 && (cut_most.high_m - 950.05).abs() < 1e-9);
        assert!((cut_half.low_m - 238.75).abs() < 1e-9 && (cut_half.high_m - 750.25).abs() < 1e-9);
        // Around the plain range of the 988 that flew, 50.35 to 938.65 m, and around every
        // range of the full 1000.
        let flown = apogees(988);
        let plain = (
            flown.quantile(0.05).unwrap().unwrap(),
            flown.quantile(0.95).unwrap().unwrap(),
        );
        assert!((plain.0 - 50.35).abs() < 1e-9 && (plain.1 - 938.65).abs() < 1e-9);
        assert!(cut_most.low_m < plain.0 && cut_most.high_m > plain.1);
        assert!(cut_most.low_m <= most.low_m && cut_most.high_m >= most.high_m);
        assert!(cut_half.low_m <= half.low_m && cut_half.high_m >= half.high_m);
        assert!(unranked_words(&cut).unwrap().starts_with("12 of the 1000 "));

        // 49 without an apogee: the 5% point is still a flight's, the lowest but one.
        let (edge, why) = ranges(&climbs(951));
        assert_eq!(why, None);
        let edge_most = edge.unwrap().ranges[1];
        assert!((edge_most.low_m - 1.95).abs() < 1e-9 && (edge_most.high_m - 950.05).abs() < 1e-9);

        // 50: the 5% point falls on a flight with no apogee. Both ranges or neither.
        let (none, why) = ranges(&climbs(950));
        let none = none.unwrap();
        assert_eq!(none.ranges, Vec::new());
        assert_eq!(none.without_apogee, 50);
        assert_eq!(
            why.as_deref(),
            Some(
                "50 of the 1000 scattered flights failed or reached no apogee, too many to bound both \
                 ranges"
            )
        );
        // None flew: no ranges, no median.
        let (empty, why) = ranges(&climbs(0));
        let empty = empty.unwrap();
        assert_eq!((empty.ranges.len(), empty.median_m), (0, None));
        assert!(why.unwrap().starts_with("1000 of the 1000 "));
    }

    /// What #1878's warning says of the mass's spread is what the re-checked pairs give: over the
    /// growths in `docs/research/as-built-mass-growth.md` (§1's 16, then §2's 7, in percent of
    /// the file's mass), the standard deviation is 13.6%, wider than the 10.75% drawn, and the
    /// range about the file's mass that holds 90% of the masses drawn holds 18 of the 23, where it
    /// should hold 20.7. Of the 5 outside, 4 are heavier, whose apogees lie low. So the warning
    /// leans to narrow, never to wide, which would flatter.
    #[test]
    fn the_mass_spread_is_said_to_read_narrow() {
        let growths_percent: [f64; 23] = [
            13.0, 20.8, 7.7, 11.3, 39.6, 2.8, 6.2, 1.3, -1.3, 8.2, -20.2, -2.3, -2.9, 14.3, -0.3,
            -7.3, 7.1, 20.7, 1.5, 39.6, 6.8, 13.3, -2.3,
        ];
        let rockets = growths_percent.len() as f64;
        let mean = growths_percent.iter().sum::<f64>() / rockets;
        let squares: f64 = growths_percent.iter().map(|g| (g - mean).powi(2)).sum();
        let deviation_percent = (squares / (rockets - 1.0)).sqrt();
        let drawn_percent = 100.0 * dispersion().mass_sd_fraction;
        assert!(deviation_percent > drawn_percent, "{deviation_percent}");
        // The normal's 95th percentile, 1.645 standard deviations.
        let reach_percent = 1.645 * drawn_percent;
        let heavier = growths_percent.iter().filter(|g| **g > reach_percent);
        let lighter = growths_percent.iter().filter(|g| **g < -reach_percent);
        let (heavier, outside) = (heavier.clone().count(), heavier.count() + lighter.count());
        let held = growths_percent.len() - outside;
        let message = RangesIssue::MassSpreadFromTheFirstReading.message();
        for said in [
            format!("a standard deviation of {deviation_percent:.1}%"),
            format!("90% lie within {reach_percent:.1}% of the file's"),
            format!("only {held} of the {rockets} rockets did"),
            format!("{heavier} of the other {outside} were heavier"),
            "the ranges may read narrow, mostly at the low edge".to_owned(),
        ] {
            assert!(message.contains(&said), "{said}: {message}");
        }
        assert!(!message.contains("wide"), "{message}");
    }

    /// Issues #1814, #1815 and #1878: wherever both ranges are given, the spread carries the
    /// three known issues beside them, in order, each message naming its issue first; where too
    /// many flights reached no apogee to give a range, or none flew, it carries none. Each
    /// message quotes a figure the code holds, the 60 logged flights and the 90% range's 50, the
    /// burn time's 9.2% and the mass's 10.75%, so a change to one fails here until its warning is
    /// looked at again.
    #[test]
    fn the_ranges_carry_their_known_issues_and_no_range_none() {
        let (given, _) = ranges(&climbs(1000));
        let given = given.unwrap();
        assert_eq!(given.ranges.len(), 2);
        let numbers: Vec<u32> = given.issues.iter().map(|issue| issue.issue).collect();
        assert_eq!(numbers, [1814, 1815, 1878]);
        for issue in &given.issues {
            let number = issue.issue;
            assert!(issue.message.starts_with(&format!("issue #{number}: ")));
            assert_eq!(
                issue.url,
                format!("https://github.com/nrdptel/fusionspace-eridanus/issues/{number}")
            );
        }
        let [(_, _), (most_level, most)] = LOGS_HELD;
        assert_eq!((LOGS, most_level, most), (60, 0.9, 50));
        assert!(
            given.issues[0]
                .message
                .contains("treat the 60 flights as independent")
        );
        assert!(given.issues[0].message.contains("90% range's 50 of 60"));
        let spreads = dispersion();
        assert_eq!(spreads.burn_time_sd_fraction, 0.092);
        assert!(
            given.issues[1]
                .message
                .contains("scattered by 9.2%, the low end")
        );
        assert_eq!(spreads.mass_sd_fraction, 0.1075);
        assert!(
            given.issues[2]
                .message
                .contains("scattered by 10.75%, from the quartiles")
        );
        // One flight short of the 50 that leave no range: still both ranges, still warned.
        let (edge, _) = ranges(&climbs(951));
        assert_eq!(edge.unwrap().issues.len(), 3);
        // No range given, no warning beside it.
        for flown in [950, 0] {
            let (none, why) = ranges(&climbs(flown));
            let none = none.unwrap();
            assert!(why.is_some(), "{flown}");
            assert_eq!(none.ranges, Vec::new(), "{flown}");
            assert_eq!(none.issues, Vec::new(), "{flown}");
        }
    }

    /// `hpr sim` stops each scattered flight once its apogee is decided. The ranges it prints
    /// are the same to the last digit as those of the same 1,000 flights flown to the ground,
    /// and so is every flight's apogee, bit for bit. Held on five flights: the guide's Level 1
    /// example; Valetudo, the first rocket in the Monte Carlo guide's table of times; a Level 2
    /// rocket that comes down under a drogue and a main; a rocket so heavy for its motor that
    /// some of its scattered flights never leave the pad and reach no apogee; and a two-stage
    /// rocket parted at a time so soon after its upper motor's burnout that in some scattered
    /// flights that motor still burns then, which the simulator refuses here: those flights
    /// fail.
    #[test]
    fn the_ranges_are_those_of_the_flights_flown_to_the_ground() {
        use clap::Parser;
        use hpr::hpr_analysis::montecarlo::{FlightInputs, Outcome};
        use hpr::hpr_sim::{Device, DeviceDrag, Environment, Rail, Separation, Trigger};
        use rayon::prelude::*;

        // The run flown both ways: why each of its failed flights failed, and its spread.
        let both_ways = |name: &str, monte_carlo: &MonteCarlo| -> (Vec<String>, SimApogeeSpread) {
            let stopped: Vec<Option<Climb>> = (0..DESIGN_FILE_SAMPLES)
                .into_par_iter()
                .map(|index| monte_carlo.sample_climb(SEED, index))
                .collect();
            let run = monte_carlo.run_parallel(SEED, DESIGN_FILE_SAMPLES);
            let grounded: Vec<Option<Climb>> = run
                .samples
                .iter()
                .map(|sample| sample.summary().map(Climb::of))
                .collect();
            let bits = |climbs: &[Option<Climb>]| -> Vec<Option<u64>> {
                climbs
                    .iter()
                    .map(|climb| (*climb)?.apogee_m.map(f64::to_bits))
                    .collect()
            };
            assert_eq!(bits(&stopped), bits(&grounded), "{name}");
            assert_eq!(stopped, grounded, "{name}");
            let (spread, why) = ranges(&stopped);
            assert_eq!((&spread, &why), (&ranges(&grounded).0, &None), "{name}");
            let spread = spread.expect(name);
            assert_eq!(spread.runs, 1000, "{name}");
            // As printed: both ranges, each end to the readout's digits.
            let printed = |heights: &[Option<Climb>]| -> Vec<String> {
                let (spread, _) = ranges(heights);
                spread.expect(name).ranges.iter().map(edges).collect()
            };
            assert_eq!(printed(&stopped), printed(&grounded), "{name}");
            assert_eq!(printed(&stopped).len(), 2, "{name}");
            let failed = run
                .failed()
                .map(|sample| match &sample.outcome {
                    Outcome::Failed { reason, .. } => reason.clone(),
                    Outcome::Flown { .. } => unreachable!("a failed sample"),
                })
                .collect();
            (failed, spread)
        };

        let fixture = |path: &str| format!("{}/../../{path}", env!("CARGO_MANIFEST_DIR"));
        let valetudo = fixture("validation/designs/rocketpy-valetudo.json");
        let folder = tempfile::tempdir().unwrap();
        let heavy = folder.path().join("heavy.json");
        let mut rocket: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&valetudo).unwrap()).unwrap();
        rocket["stages"][0]["overrides"]["mass_kg"] = 36.0.into();
        std::fs::write(&heavy, rocket.to_string()).unwrap();
        let heavy = heavy.to_string_lossy().into_owned();
        let level_1 = fixture("validation/fixtures/ork/guides/level-1.ork");
        let dual_deploy = fixture("validation/fixtures/ork/loft-demo/demo-dual-deploy.ork");
        let flights: [(&str, Vec<&str>, bool); 4] = [
            ("the Level 1 example", vec![&level_1], false),
            ("Valetudo", vec![&valetudo], false),
            (
                "a Level 2 rocket with two parachutes",
                vec![&dual_deploy, "--accept-design-errors"],
                false,
            ),
            ("too heavy for its motor", vec![&heavy], true),
        ];
        for (name, arguments, some_without) in flights {
            let mut line = vec!["hpr", "sim", "--offline"];
            line.extend(arguments);
            let crate::Command::Sim(args) = crate::Cli::parse_from(line).command else {
                unreachable!("a sim command line")
            };
            let setup = crate::sim::Setup::read(&args.flight).expect(name);
            // The run `hpr sim` flies, its limit on steps with it.
            let monte_carlo = set_up(&setup.builder(&args.flight)).expect(name);
            let (failed, spread) = both_ways(name, &monte_carlo);
            assert_eq!(failed, Vec::<String>::new(), "{name}");
            assert_eq!(
                spread.without_apogee > 0,
                some_without,
                "{name}: {spread:?}"
            );
        }

        // Two stages, both motors lit at launch, parted 3 s after it. The upper stage's motor
        // burns 2.5 s as its file has it. With the burn time scattered by 9.2%, a flight that
        // draws a burn over a fifth longer still burns at 3 s. The separation is then a powered
        // one, and the simulator refuses it: the booster's parachute doesn't open as the booster
        // starts flying.
        let two_stage: hpr::hpr_design::Rocket = serde_json::from_str(
            &std::fs::read_to_string(fixture(
                "validation/designs/synthetic-two-stage-75mm-54mm.json",
            ))
            .unwrap(),
        )
        .unwrap();
        let site = hpr::hpr_core::geodesy::Geodetic::from_degrees(32.99, -106.97, 1400.0).unwrap();
        let mut staged = FlightInputs::new(
            two_stage,
            "j760-i175",
            Environment::standard(site).unwrap(),
            Rail::vertical(3.0),
        );
        let chute = |name: &str, body: usize| {
            Device::new(name, DeviceDrag::DragArea { cd_s_m2: 0.5 }, Trigger::Apogee).on_body(body)
        };
        staged.recovery = vec![chute("nose", 0), chute("booster", 1)];
        staged.separations = vec![Separation {
            trigger: Trigger::Time { time_s: 3.0 },
            after_stage: 0,
            drops_burning: false,
        }];
        let monte_carlo = MonteCarlo::new(staged, Dispersion::design_file()).unwrap();
        let (failed, spread) = both_ways("parted while some upper motors still burn", &monte_carlo);
        for reason in &failed {
            assert!(reason.contains("time of a powered separation"), "{reason}");
        }
        // Some, and under the 50 that would leave the 90% range's low edge on a flight with no
        // apogee.
        assert!((1..50).contains(&failed.len()), "{failed:?}");
        assert_eq!(spread.without_apogee, failed.len() as u64);
    }

    /// A scattered flight that needs far more integrator steps than any rocket's climb does is
    /// stopped, and counts as one with no apogee, never as a low one. Here the profile's lowest
    /// pressure is 2.1 GPa, a file's damaged number: the air at the pad is some 20,000 times as
    /// dense as it should be, and one flight through it takes far over 50,000 steps. In the air as
    /// it should be, the same flight's apogee is that of the flight free to take a million steps,
    /// bit for bit.
    #[test]
    fn a_scattered_flight_past_its_step_limit_counts_as_one_with_no_apogee() {
        use clap::Parser;
        use hpr::hpr_analysis::montecarlo::Outcome;
        use hpr::hpr_sim::Termination;

        let folder = tempfile::tempdir().unwrap();
        let design = format!(
            "{}/../../validation/designs/synthetic-54mm-three-fin.json",
            env!("CARGO_MANIFEST_DIR")
        );
        let run_of = |design: &str, pad_pressure_pa: f64| {
            let level = |height_msl_m: f64, temperature_k: f64, pressure_pa: f64| {
                serde_json::json!({
                    "height_msl_m": height_msl_m,
                    "temperature_k": temperature_k,
                    "pressure_pa": pressure_pa,
                    "relative_humidity": 0.2,
                    "wind_speed_m_s": 4.0,
                    "wind_direction_from_rad": 3.5
                })
            };
            let profile = serde_json::json!({
                "levels": [
                    level(0.0, 300.0, pad_pressure_pa),
                    level(200.0, 298.0, 99_000.0),
                    level(1500.0, 290.0, 85_000.0),
                    level(6000.0, 262.0, 47_500.0)
                ],
                "latitude_rad": 0.576,
                "wind_interpolation": "speed_direction"
            });
            let path = folder.path().join("profile.json");
            std::fs::write(&path, profile.to_string()).unwrap();
            let path = path.to_string_lossy().into_owned();
            // The cluster below doesn't fit its tube, which only stops a flight from being flown.
            let accept = "--accept-design-errors";
            let line = [
                "hpr",
                "sim",
                "--offline",
                design,
                accept,
                "--weather",
                &path,
            ];
            let crate::Command::Sim(args) = crate::Cli::parse_from(line).command else {
                unreachable!("a sim command line")
            };
            let setup = crate::sim::Setup::read(&args.flight).unwrap();
            let builder = setup.builder(&args.flight);
            let run = set_up(&builder);
            // What `hpr sim` and the app fly is this run, refused where it can't reach an apogee.
            let refused = match &run {
                Ok(run) => past_step_limit(run),
                Err(why) => Some(why.clone()),
            };
            assert_eq!(ScatteredFlights::of(&builder).err(), refused);
            run
        };
        let run = |pad_pressure_pa: f64| run_of(&design, pad_pressure_pa).unwrap();

        let stuck = run(2_147_483_647.0);
        // The most a design of 20 parts or fewer may use, as this one is.
        assert_eq!(stuck.nominal().settings.step_limit, STEP_LIMIT);
        assert_eq!(
            [1, 20, 21, 71, 256].map(step_limit),
            [50_000, 50_000, 47_619, 14_084, 3_906]
        );
        assert_eq!(stuck.sample_apogee_m(SEED, 0), None);
        let sample = stuck.sample(SEED, 0);
        let Outcome::Flown { summary } = &sample.outcome else {
            panic!("the flight failed: {sample:?}")
        };
        assert_eq!(summary.termination, Termination::StepLimit);
        // The flight itself needs as many, so none of the 1,000 is flown, and the line says why.
        let why = past_step_limit(&stuck).expect("a reason");
        assert!(why.contains("over 50000 integrator steps"), "{why}");

        let whole = run(101_300.0);
        assert_eq!(past_step_limit(&whole), None);
        let mut free = whole.nominal().clone();
        free.settings.step_limit = hpr::hpr_sim::FlightSettings::default().step_limit;
        let free = MonteCarlo::new(free, *whole.dispersion()).unwrap();
        for index in 0..20 {
            let height_m = whole.sample_apogee_m(SEED, index).unwrap();
            let free_m = free.sample_apogee_m(SEED, index).unwrap();
            assert_eq!(height_m.to_bits(), free_m.to_bits(), "{index}");
        }

        // The same rocket, its mount a cluster of `tubes`, with `rings` more rings of no size.
        let crowded = |rings: usize, tubes: usize| {
            let mut rocket: serde_json::Value =
                serde_json::from_str(&std::fs::read_to_string(&design).unwrap()).unwrap();
            let inside = rocket["stages"][0]["components"][1]["children"]
                .as_array_mut()
                .unwrap();
            assert_eq!(inside[0]["id"], "sustainer-motor-mount");
            if tubes > 1 {
                let at: Vec<[f64; 2]> = (0..tubes)
                    .map(|k| [0.05 * (k % 8) as f64, 0.05 * (k / 8) as f64])
                    .collect();
                inside[0]["part"]["inner_tube"]["cluster_m"] = serde_json::json!(at);
            }
            let ring = inside
                .iter()
                .find(|part| part["id"] == "sustainer-ring-aft")
                .unwrap()
                .clone();
            for index in 0..rings {
                let mut ring = ring.clone();
                ring["id"] = format!("ring-{index}").into();
                ring["part"]["centering_ring"]["length_m"] = 1e-9.into();
                inside.push(ring);
            }
            let path = folder.path().join("crowded.json");
            std::fs::write(&path, rocket.to_string()).unwrap();
            run_of(&path.to_string_lossy(), 101_300.0)
        };
        let why = crowded(1_000, 1).unwrap_err();
        assert!(why.contains("flies 1011 parts and motors"), "{why}");
        assert!(why.contains("Past 256 the"), "{why}");
        // Every motor flown counts too: 64 of them in a design of ten parts.
        let cluster = crowded(0, 64).unwrap();
        let nominal = cluster.nominal();
        assert_eq!(nominal.rocket.layout().unwrap().components.len(), 10);
        assert_eq!(nominal.settings.step_limit, 1_000_000 / 74);
        assert!(crowded(182, 64).is_ok());
        let why = crowded(183, 64).unwrap_err();
        assert!(why.contains("flies 257 parts and motors"), "{why}");

        // A part in a pod set counts for every pod: 11 parts of the airframe with the set, one
        // motor, and 64 of each part in it.
        let podded = |fin_sets: usize| {
            let mut rocket: serde_json::Value =
                serde_json::from_str(&std::fs::read_to_string(&design).unwrap()).unwrap();
            let airframe = &mut rocket["stages"][0]["components"][1];
            let mut tube = airframe.clone();
            tube["id"] = "pod-tube".into();
            tube["part"]["body_tube"]["length_m"] = 0.2.into();
            tube["part"]["body_tube"]["outer_radius_m"] = 0.01.into();
            let fins = airframe["children"]
                .as_array()
                .unwrap()
                .iter()
                .find(|part| part["id"] == "sustainer-fins")
                .unwrap()
                .clone();
            let sets: Vec<serde_json::Value> = (0..fin_sets)
                .map(|index| {
                    let mut fins = fins.clone();
                    fins["id"] = format!("pod-fins-{index}").into();
                    fins
                })
                .collect();
            tube["children"] = sets.into();
            let pods = serde_json::json!({
                "id": "pods",
                "name": "",
                "part": {"pod_set": {"count": 64, "radial_offset_m": 0.06}},
                "position": {"from": "bottom", "aft_offset_m": 0.0},
                "children": [tube]
            });
            airframe["children"].as_array_mut().unwrap().push(pods);
            let path = folder.path().join("podded.json");
            std::fs::write(&path, rocket.to_string()).unwrap();
            run_of(&path.to_string_lossy(), 101_300.0)
        };
        let two = podded(2).unwrap();
        assert_eq!(two.nominal().settings.step_limit, 1_000_000 / (12 + 3 * 64));
        let why = podded(3).unwrap_err();
        assert!(why.contains("flies 268 parts and motors"), "{why}");
    }

    /// The reason given when a motor's impulse can't be scaled is one sentence, with single
    /// spaces: a literal broken over two lines keeps its words together.
    #[test]
    fn the_refusal_of_a_motor_that_cant_be_scattered_reads_as_one_sentence() {
        assert_eq!(
            not_set_up(&AnalysisError::Unsupported("a propellant".to_owned())),
            "this motor's propellant model can't have its impulse scaled, so its impulse and \
             burn time can't be scattered"
        );
        let other = AnalysisError::Domain {
            what: "a spread",
            value: -1.0,
        };
        assert_eq!(
            not_set_up(&other),
            format!("the scattered flights couldn't be set up ({other})")
        );
    }

    /// The spreads read back in `hpr mc`'s units as the whole degrees they were written in.
    #[test]
    fn the_rails_spreads_read_back_as_whole_degrees() {
        let given = dispersion();
        assert_eq!(given.inclination_sd_deg, 1.0);
        assert_eq!(given.heading_sd_deg, 5.0);
        assert_eq!(
            crate::mc::dispersion(&given),
            Dispersion::design_file(),
            "hpr mc given these six flies the library's run"
        );
    }
}
