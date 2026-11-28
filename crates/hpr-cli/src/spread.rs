//! The apogee's ranges `hpr sim` prints under the apogee and draws as the plot's band (decision
//! record ADR-387).
//!
//! After its own flight, `hpr sim` flies the same flight [`DESIGN_FILE_SAMPLES`] times more on
//! the spreads of a rocket known only by its design file ([`Dispersion::design_file`]) and gives
//! the apogee's 50% and 90% ranges over those flights
//! (`hpr_analysis::statistics::Distribution::narrowest_range`). That run is the one counted
//! against logged flights: each of 60 logged flights of fliers' own designs was flown the same
//! way, and its logged apogee placed against its run's ranges
//! (`validation/reports/apogee-ranges.json`, decision record ADR-386). The counts are here
//! ([`LOGS`], [`LOGS_HELD`]), and a test holds each to the committed report, so a regenerated
//! report that moves one fails until the readout moves with it.
//!
//! A level is never printed without its count beside it: a "90% range" claims a share of real
//! flights, and the share measured is 50 of 60.

use hpr::FlightBuilder;
use hpr::hpr_analysis::AnalysisError;
use hpr::hpr_analysis::montecarlo::{DESIGN_FILE_SAMPLES, Dispersion, MonteCarlo};
use hpr::hpr_analysis::statistics::Distribution;

use crate::Out;
use crate::output::{McDispersion, SimApogeeRange, SimApogeeSpread};
use crate::units::{FOOT_M, fixed, rounded_up};

/// The logged flights the ranges were counted against: those the collection's report compares.
pub(crate) const LOGS: usize = 60;

/// Each range's level and, of [`LOGS`] logged flights, how many had their logged apogee inside
/// their run's range at that level.
pub(crate) const LOGS_HELD: [(f64, usize); 2] = [(0.5, 18), (0.9, 50)];

/// The run's seed: `hpr mc`'s default, so that `hpr mc --runs 1000` with the six standard
/// deviations flies the same flights.
pub(crate) const SEED: u64 = 0;

/// Why a flight is given no ranges without a run being flown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Skipped {
    /// `--no-spread` was given.
    Asked,
    /// The apogee itself is marked "not a prediction": the rocket is unstable under power.
    Unstable,
}

impl Skipped {
    /// The reason, as the readout and the JSON document give it.
    pub(crate) fn reason(self) -> String {
        match self {
            Self::Asked => format!(
                "--no-spread left out the {} scattered flights they come from",
                count(DESIGN_FILE_SAMPLES)
            ),
            Self::Unstable => {
                "the apogee is not a prediction, so a range of it would be none either".to_owned()
            }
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
pub(crate) fn fly(
    builder: &FlightBuilder<'_>,
    to: &mut Out<'_>,
) -> (Option<SimApogeeSpread>, Option<String>) {
    // The nominal flight flew, so its inputs build; a refusal here is said, not hidden.
    let inputs = match builder.inputs() {
        Ok(inputs) => inputs,
        Err(error) => {
            return (
                None,
                Some(format!(
                    "the scattered flights couldn't be set up ({error})"
                )),
            );
        }
    };
    let monte_carlo = match MonteCarlo::new(inputs, Dispersion::design_file()) {
        Ok(monte_carlo) => monte_carlo,
        Err(AnalysisError::Unsupported(_)) => {
            return (
                None,
                Some(
                    "this motor's curve can't be scaled, so its impulse and burn time can't be \
                     scattered"
                        .to_owned(),
                ),
            );
        }
        Err(error) => {
            return (
                None,
                Some(format!(
                    "the scattered flights couldn't be set up ({error})"
                )),
            );
        }
    };
    let run = crate::mc::fly(&monte_carlo, SEED, DESIGN_FILE_SAMPLES, to);
    // A flight with no apogee, or one that isn't a finite number, is a failed one: it has no
    // height to place in a range.
    let apogees = run.distribution(|summary| {
        summary
            .apogee
            .as_ref()
            .map(|apogee| apogee.height_above_ground_m)
            .filter(|height_m| height_m.is_finite())
    });
    let apogees = match apogees {
        Ok(apogees) => apogees,
        Err(error) => {
            return (
                None,
                Some(format!(
                    "the scattered flights' apogees can't be ranked ({error})"
                )),
            );
        }
    };
    of(&apogees)
}

/// The spread of a run's `apogees`, m above the site, a failed flight counted as tried with no
/// value: both ranges with their counts, or neither and why. A range is the narrowest the failed
/// flights could have left (`Distribution::narrowest_range`).
fn of(apogees: &Distribution) -> (Option<SimApogeeSpread>, Option<String>) {
    let ranges: Vec<SimApogeeRange> = LOGS_HELD
        .iter()
        .filter_map(|&(level, logs_held)| {
            // The levels are inside (0, 1), so a refusal can't come; no range is `None` either way.
            let (low_m, high_m) = apogees.narrowest_range(level).ok().flatten()?;
            Some(SimApogeeRange {
                level,
                low_m,
                high_m,
                logs_held,
                logs: LOGS,
            })
        })
        .collect();
    let failed = apogees.missing();
    // Cast: a count of flights, far below 2⁶⁴.
    let runs = apogees.attempted() as u64;
    // Both ranges or neither: a 50% range alone would read as the whole answer.
    let whole = ranges.len() == LOGS_HELD.len();
    let spread = SimApogeeSpread {
        runs,
        seed: SEED,
        failed,
        dispersion: dispersion(),
        // The probability is inside [0, 1], so a refusal can't come.
        median_m: apogees.quantile(0.5).ok().flatten(),
        ranges: if whole { ranges } else { Vec::new() },
    };
    let why = (!whole).then(|| {
        format!(
            "{} of the {} scattered flights failed, too many to leave both ranges",
            count(failed as u64),
            count(runs)
        )
    });
    (Some(spread), why)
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

/// A range's edges in meters, to a tenth, rounded outward.
pub(crate) fn outward_m(range: &SimApogeeRange) -> (f64, f64) {
    (-rounded_up(-range.low_m, 1), rounded_up(range.high_m, 1))
}

/// A range's edges in feet, whole, rounded outward.
pub(crate) fn outward_ft(range: &SimApogeeRange) -> (f64, f64) {
    (
        -rounded_up(-range.low_m / FOOT_M, 0),
        rounded_up(range.high_m / FOOT_M, 0),
    )
}

/// A count of flights as a sentence reads it, its digits grouped in threes from four digits
/// (`product/data.md`'s numbers): 1,000.
pub(crate) fn count(n: u64) -> String {
    let digits = n.to_string();
    if digits.len() < 4 {
        return digits;
    }
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// What a range's line says after its edges: the count that keeps a level from standing bare.
pub(crate) fn held(range: &SimApogeeRange) -> String {
    format!(
        "such a range held the logged apogee on {} of {} flights",
        range.logs_held, range.logs
    )
}

/// What the readout says of the failed flights, when there are any.
pub(crate) fn failed_words(spread: &SimApogeeSpread) -> Option<String> {
    (spread.failed > 0).then(|| {
        format!(
            "{} of the {} scattered flights failed; each counts against both ends, so the ranges \
             are the narrowest those flights could have left",
            count(spread.failed as u64),
            count(spread.runs)
        )
    })
}

/// The trust note's sentence on the ranges, said when they are shown: what was scattered, what
/// the counts are of, and that the 50% range held too few.
pub(crate) fn checked() -> String {
    let [(_, half), (_, most)] = LOGS_HELD;
    format!(
        "The apogee's ranges are from {} more flights with the mass, drag, motor impulse, burn \
         time and rail angles scattered as for a rocket known only by its design file. On those \
         {LOGS} flights such a 90% range held the logged apogee on {most} and such a 50% range on \
         {half}, too few for a 50% range; most misses ended below the range. ",
        count(DESIGN_FILE_SAMPLES)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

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
    /// 441.8 m here, a range narrower than the one found, and fail.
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
        assert_eq!(percent(0.9), "90");
        assert_eq!(percent(0.5), "50");
    }

    /// Each range's line carries its count, the note says both counts and that the 50% range
    /// held too few, and failed flights are said only when there are some.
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
        let mut spread = SimApogeeSpread {
            runs: DESIGN_FILE_SAMPLES,
            seed: SEED,
            failed: 0,
            dispersion: dispersion(),
            median_m: Some(1.5),
            ranges,
        };
        assert_eq!(failed_words(&spread), None);
        spread.failed = 12;
        assert!(
            failed_words(&spread)
                .unwrap()
                .starts_with("12 of the 1,000 scattered flights failed; each counts against both")
        );
    }

    /// A count's digits are grouped in threes from four digits, and not before.
    #[test]
    fn a_count_is_grouped_from_four_digits() {
        for (n, words) in [
            (0, "0"),
            (27, "27"),
            (999, "999"),
            (1_000, "1,000"),
            (12_345, "12,345"),
            (123_456, "123,456"),
            (1_234_567, "1,234,567"),
        ] {
            assert_eq!(count(n), words);
        }
    }

    /// A failed flight never widens a range, and too many leave none. Of 1000 flights with
    /// apogees 1 to 1000 m, the 90% range runs from 50.95 m to 950.05 m. With the top 100
    /// failed, each counts above the low edge and below the high one: the low edge stays and the
    /// high edge falls to the 850th of the 900 that flew, so the range printed lies inside the
    /// range of the flights that flew, and the failed are counted. Placing them the other way
    /// round would move the low edge down and fail here. With 500 failed the 50% range's edges
    /// cross, and neither range is given, with the reason.
    #[test]
    fn failed_flights_narrow_the_ranges_and_too_many_leave_none() {
        let apogees = |flown: usize| {
            // Cast: small whole numbers, exact.
            Distribution::new((1..=flown).map(|i| i as f64).collect(), 1000).unwrap()
        };
        let (all, why) = of(&apogees(1000));
        let all = all.unwrap();
        assert_eq!(why, None);
        assert_eq!((all.runs, all.failed, all.seed), (1000, 0, SEED));
        assert_eq!(all.median_m, Some(500.5));
        let [half, most] = all.ranges[..] else {
            panic!("{all:?}")
        };
        assert_eq!((half.level, half.logs_held, half.logs), (0.5, 18, 60));
        assert_eq!((most.level, most.logs_held, most.logs), (0.9, 50, 60));
        assert!((most.low_m - 50.95).abs() < 1e-9 && (most.high_m - 950.05).abs() < 1e-9);
        assert!((half.low_m - 250.75).abs() < 1e-9 && (half.high_m - 750.25).abs() < 1e-9);

        let (cut, why) = of(&apogees(900));
        let cut = cut.unwrap();
        assert_eq!(why, None);
        assert_eq!(cut.failed, 100);
        let [cut_half, cut_most] = cut.ranges[..] else {
            panic!("{cut:?}")
        };
        // The low edges are the same order statistics; the high edges 100 flights lower.
        assert!((cut_most.low_m - 50.95).abs() < 1e-9 && (cut_most.high_m - 850.05).abs() < 1e-9);
        assert!((cut_half.low_m - 250.75).abs() < 1e-9 && (cut_half.high_m - 650.25).abs() < 1e-9);
        // Inside the plain range of the 900 that flew: 45.95 to 855.05 m.
        let flown = apogees(900);
        let plain = (
            flown.quantile(0.05).unwrap().unwrap(),
            flown.quantile(0.95).unwrap().unwrap(),
        );
        assert!(cut_most.low_m >= plain.0 && cut_most.high_m <= plain.1);
        assert!(failed_words(&cut).unwrap().starts_with("100 of the 1,000 "));

        let (none, why) = of(&apogees(500));
        let none = none.unwrap();
        assert_eq!(none.ranges, Vec::new());
        assert_eq!(none.failed, 500);
        assert_eq!(
            why.as_deref(),
            Some("500 of the 1,000 scattered flights failed, too many to leave both ranges")
        );
        // One fewer failed and both ranges are back: the rule is both or neither.
        assert_eq!(of(&apogees(501)).0.unwrap().ranges.len(), 2);
        assert_eq!(of(&apogees(501)).1, None);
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
