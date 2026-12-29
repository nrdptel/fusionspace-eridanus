//! The known issues a Monte Carlo run meets, counted over its flights ([`IssueTally`]).
//!
//! A flight's [`crate::Flight::issue_warnings`] say which of HPR Sim's known errors bear on its
//! numbers. A run's flights differ: with its motor's impulse scattered, a design whose nominal
//! flight stays under Mach 1 can pass it on some flights, and those meet the errors of the drag
//! faster than sound. So the nominal flight's warnings aren't the run's. `hpr mc` and Python's
//! `MonteCarlo` give this count beside them (issue
//! [#1264](https://github.com/nrdptel/fusionspace-eridanus/issues/1264)).
//!
//! ```
//! use hpr::FlightBuilder;
//! use hpr::hpr_analysis::montecarlo::{Dispersion, MonteCarlo};
//! use hpr::issue_counts::IssueTally;
//!
//! /// Flies `builder`'s flight 100 times, the impulse scattered 3%, and prints what it meets.
//! fn counts(builder: &FlightBuilder<'_>) -> Result<(), Box<dyn std::error::Error>> {
//!     let nominal = builder.fly()?;
//!     let dispersion = Dispersion {
//!         impulse_sd_fraction: 0.03,
//!         ..Dispersion::default()
//!     };
//!     let monte_carlo = MonteCarlo::new(builder.inputs()?, dispersion)?;
//!     let tally = IssueTally::default();
//!     let run = tally.run(&monte_carlo, 0, 100);
//!     for count in tally.counts(nominal.issue_warnings(), &run) {
//!         println!("#{} in {} of 100 flights", count.warning.number(), count.flights);
//!     }
//!     Ok(())
//! }
//! ```

use std::sync::{Mutex, PoisonError};

use hpr_analysis::montecarlo::{FlownFlight, MonteCarlo, Run, Sample};
use hpr_analysis::statistics::Share;
use hpr_sim::IssueWarning;
use hpr_sim::issues::IssueDetail;

use crate::flight::Flight;

/// Counts the known issues a run's flights meet as they fly, on as many threads as fly them. One
/// tally counts one run: a second run through it adds to the first's counts.
#[derive(Debug, Default)]
pub struct IssueTally {
    tally: Mutex<Tally>,
}

/// What an [`IssueTally`] has counted so far.
#[derive(Debug, Default)]
struct Tally {
    met: Vec<Met>,
    /// Flights that flew, but whose issues couldn't be read.
    unread: usize,
}

/// An issue some flight met.
#[derive(Debug)]
struct Met {
    /// The first flight's warning, by index.
    warning: IssueWarning,
    /// How many flights met it.
    flights: usize,
    /// That flight's index, and where among its warnings this one stood: the order the issues
    /// the nominal flight doesn't meet are given in, whatever order the threads flew them.
    first: (u64, usize),
}

/// A known issue, and how many of a run's flights meet it.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct IssueCount {
    /// The nominal flight's warning, or where it doesn't meet the issue, flight `first_flight`'s:
    /// the figures its message quotes are that flight's.
    pub warning: IssueWarning,
    /// Whether the nominal flight meets it.
    pub nominal: bool,
    /// How many flights that flew to the ground meet it.
    pub flights: usize,
    /// How many flights failed, or flew with their issues unread: each may have met it, so the run
    /// supports anything from `flights` to `flights + unread`.
    pub unread: usize,
    /// The share of all the flights the same scatter could give that meet it is at most this,
    /// with 95% confidence: the one-sided Clopper–Pearson upper bound on `flights + unread` of the
    /// flights tried ([`Share`]).
    pub up_to: f64,
    /// The index of the first flight that meets it; `None` where only the nominal one does.
    pub first_flight: Option<u64>,
}

impl IssueTally {
    /// Flies sample `index` of a run seeded with `seed`, as [`MonteCarlo::sample`] does, bit for
    /// bit, and counts the issues it meets.
    pub fn sample(&self, monte_carlo: &MonteCarlo, seed: u64, index: u64) -> Sample {
        self.sample_watched(monte_carlo, seed, index, |_| {})
    }

    /// As [`IssueTally::sample`], and shows the flight to `watch` too, before its result is
    /// dropped.
    pub fn sample_watched(
        &self,
        monte_carlo: &MonteCarlo,
        seed: u64,
        index: u64,
        watch: impl FnOnce(&FlownFlight<'_>),
    ) -> Sample {
        monte_carlo.sample_watched(seed, index, |flown| {
            self.count(index, flown);
            watch(flown);
        })
    }

    /// Flies samples `0..count`, as [`MonteCarlo::run`] does, and counts the issues they meet.
    pub fn run(&self, monte_carlo: &MonteCarlo, seed: u64, count: u64) -> Run {
        Run {
            seed,
            samples: (0..count)
                .map(|index| self.sample(monte_carlo, seed, index))
                .collect(),
        }
    }

    /// As [`IssueTally::run`], on the current rayon pool's threads
    /// ([`MonteCarlo::run_parallel`]): the same run and the same counts, whatever the number.
    #[cfg(feature = "parallel")]
    pub fn run_parallel(&self, monte_carlo: &MonteCarlo, seed: u64, count: u64) -> Run {
        monte_carlo.run_parallel_watched(seed, count, |index, flown| self.count(index, flown))
    }

    /// Counts the issues flight `index` meets, as its own [`Flight`] would warn of them.
    fn count(&self, index: u64, flown: &FlownFlight<'_>) {
        let met = Flight::issues_met(
            flown.simulation,
            &flown.inputs.environment,
            flown.inputs.drag.is_some(),
            flown.metrics,
            flown.result,
            flown.summary,
        );
        // A thread that panicked mid-count takes the run down with it, so what it left is never
        // read.
        let mut tally = self.tally.lock().unwrap_or_else(PoisonError::into_inner);
        match met {
            Ok(warnings) => tally.add(index, &warnings),
            Err(_) => tally.unread += 1,
        }
    }

    /// Each known issue the nominal flight or any flight of `run` meets, with how many do: the
    /// nominal flight's first, in its order (`nominal`, its [`Flight::issue_warnings`]), then the
    /// rest by the first flight that meets each. `run` is the one this counted.
    ///
    /// One warning can hold two errors: #1264's, a streamer past its drag's fit and a motor's
    /// thrust curve flown as measured. They are counted apart, each with its own message: the
    /// motor's is on nearly every flight, so one count would hide how often the streamer's is.
    #[must_use]
    pub fn counts(self, nominal: &[IssueWarning], run: &Run) -> Vec<IssueCount> {
        let tally = self
            .tally
            .into_inner()
            .unwrap_or_else(PoisonError::into_inner);
        tally.counts(nominal, run.failed().count(), run.samples.len())
    }
}

impl Tally {
    /// Counts `warnings`, all of flight `index`'s.
    fn add(&mut self, index: u64, warnings: &[IssueWarning]) {
        for (place, warning) in warnings.iter().flat_map(by_cause).enumerate() {
            let first = (index, place);
            match self
                .met
                .iter_mut()
                .find(|met| same_error(&met.warning, &warning))
            {
                Some(met) => {
                    met.flights += 1;
                    if first < met.first {
                        met.first = first;
                        met.warning = warning;
                    }
                }
                None => self.met.push(Met {
                    warning,
                    flights: 1,
                    first,
                }),
            }
        }
    }

    /// As [`IssueTally::counts`], for a run that tried `tried` flights, of which `failed` failed.
    fn counts(mut self, nominal: &[IssueWarning], failed: usize, tried: usize) -> Vec<IssueCount> {
        let unread = failed + self.unread;
        let count = |warning, nominal, flights: usize, first_flight| IssueCount {
            warning,
            nominal,
            flights,
            unread,
            up_to: Share::of(flights, unread, tried).map_or(1.0, |share| share.high_bound),
            first_flight,
        };
        self.met.sort_by_key(|met| met.first);
        let mut counts = Vec::new();
        for warning in nominal.iter().flat_map(by_cause) {
            let met = self
                .met
                .iter()
                .position(|met| same_error(&met.warning, &warning))
                .map(|at| self.met.remove(at));
            counts.push(match met {
                Some(met) => count(warning, true, met.flights, Some(met.first.0)),
                None => count(warning, true, 0, None),
            });
        }
        counts.extend(
            self.met
                .into_iter()
                .map(|met| count(met.warning, false, met.flights, Some(met.first.0))),
        );
        counts
    }
}

/// `warning`, or the two errors #1264's holds, each as a warning of its own.
fn by_cause(warning: &IssueWarning) -> Vec<IssueWarning> {
    let Some(IssueDetail::PastFits {
        streamers,
        motor_curve_as_measured: true,
    }) = &warning.detail
    else {
        return vec![warning.clone()];
    };
    if streamers.is_empty() {
        return vec![warning.clone()];
    }
    let of = |streamers, motor_curve_as_measured| {
        let mut one = warning.clone();
        one.detail = Some(IssueDetail::PastFits {
            streamers,
            motor_curve_as_measured,
        });
        one
    };
    vec![of(streamers.clone(), false), of(Vec::new(), true)]
}

/// Whether two flights' warnings, each split [`by_cause`], are of one error.
fn same_error(one: &IssueWarning, other: &IssueWarning) -> bool {
    let of_a_streamer = |warning: &IssueWarning| {
        matches!(
            &warning.detail,
            Some(IssueDetail::PastFits { streamers, .. }) if !streamers.is_empty()
        )
    };
    one.issue == other.issue && of_a_streamer(one) == of_a_streamer(other)
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::panic,
    reason = "tests state their expectations by unwrapping and panicking"
)]
mod tests {
    use hpr_sim::StreamerModel;
    use hpr_sim::issues::{
        KnownIssue, StreamerPastFit, friction_issue_warnings, top_mach_issue_warnings,
    };
    use hpr_sim::metrics::Peak;

    use super::*;

    fn mach(value: f64) -> Option<Peak> {
        Some(Peak {
            value,
            time_s: 1.0,
            height_above_ground_m: 100.0,
        })
    }

    /// The arithmetic of a count, whatever order the threads report the flights in: ten flights, of
    /// which one failed and one's issues couldn't be read. Seven meet the friction's (#18), which the
    /// nominal flight meets, and two the top Mach number's (#1019), which it doesn't. The bounds
    /// are Clopper and Pearson's on the flights that met it and the two that may have.
    #[test]
    fn a_count_holds_whatever_order_the_flights_come_in() {
        let friction = |value| friction_issue_warnings(mach(value));
        let flights: Vec<(u64, Vec<IssueWarning>)> = (0..8)
            .map(|index| {
                // Cast: a small index.
                let value = 0.5 + 0.01 * index as f64;
                let mut warnings = if index == 0 {
                    Vec::new()
                } else {
                    friction(value)
                };
                if index == 3 || index == 6 {
                    warnings.extend(top_mach_issue_warnings(mach(value)));
                }
                (index, warnings)
            })
            .collect();
        let counted = |order: &[usize]| {
            let mut tally = Tally {
                unread: 1,
                ..Tally::default()
            };
            for &at in order {
                tally.add(flights[at].0, &flights[at].1);
            }
            tally.counts(&friction(0.49), 1, 10)
        };
        let counts = counted(&[0, 1, 2, 3, 4, 5, 6, 7]);
        assert_eq!(counts, counted(&[6, 3, 7, 5, 1, 0, 4, 2]));
        let [friction, top_mach] = &counts[..] else {
            panic!("{counts:?}");
        };
        assert_eq!(friction.warning.issue, KnownIssue::TurbulentFriction);
        assert!(friction.nominal);
        assert_eq!((friction.flights, friction.unread), (7, 2));
        assert_eq!(friction.first_flight, Some(1));
        // The nominal flight's own figures, where it meets the issue.
        assert_eq!(friction.warning.max_mach.value, 0.49);
        assert_eq!(top_mach.warning.issue, KnownIssue::TopMachReadsLow);
        assert!(!top_mach.nominal);
        assert_eq!((top_mach.flights, top_mach.unread), (2, 2));
        // Flight 3's figures, the first to meet it, though flight 6 was counted before it.
        assert_eq!(top_mach.first_flight, Some(3));
        assert_eq!(top_mach.warning.max_mach.value, 0.53);
        // P(X ≤ 9) = 1 − p¹⁰ = 0.05 at p = 0.95^(1/10); and P(X ≤ 4) = 0.05 at 0.696, the
        // one-sided 95% limit Clopper and Pearson's method gives 4 of 10.
        assert!((friction.up_to - 0.95_f64.powf(0.1)).abs() < 1e-9);
        assert!((top_mach.up_to - 0.6965).abs() < 5e-4, "{}", top_mach.up_to);
    }

    /// An issue only the nominal flight meets keeps its place with no flight, and a run with every
    /// flight unread claims nothing.
    #[test]
    fn an_issue_no_flight_meets_is_still_the_nominal_flights() {
        let nominal = friction_issue_warnings(mach(0.5));
        let counts = Tally::default().counts(&nominal, 0, 59);
        assert_eq!(counts.len(), 1);
        assert!(counts[0].nominal);
        assert_eq!((counts[0].flights, counts[0].first_flight), (0, None));
        // None of 59 allows up to 1 − 0.05^(1/59), 4.95%.
        assert!((counts[0].up_to - (1.0 - 0.05_f64.powf(1.0 / 59.0))).abs() < 1e-9);
        let counts = Tally::default().counts(&nominal, 10, 10);
        assert_eq!((counts[0].unread, counts[0].up_to), (10, 1.0));
    }

    /// #1264's warning holds two errors, counted apart: a streamer past its fit on one flight of
    /// two, and a motor's curve flown as measured on both.
    #[test]
    fn a_streamer_past_its_fit_is_counted_apart_from_the_motors_curve() {
        let past = StreamerPastFit::of(
            "Drogue",
            StreamerModel::Filippone,
            [0.5, 0.1, 0.04],
            Some((30.0, 30.0)),
        )
        .unwrap();
        let warning = |streamers, motor_curve_as_measured| {
            let mut warning = friction_issue_warnings(mach(0.5)).remove(0);
            warning.issue = KnownIssue::PastItsFit;
            warning.detail = Some(IssueDetail::PastFits {
                streamers,
                motor_curve_as_measured,
            });
            vec![warning]
        };
        let mut tally = Tally::default();
        tally.add(0, &warning(Vec::new(), true));
        tally.add(1, &warning(vec![past], true));
        let counts = tally.counts(&warning(Vec::new(), true), 0, 2);
        let [motor, streamer] = &counts[..] else {
            panic!("{counts:?}");
        };
        assert_eq!((motor.nominal, motor.flights), (true, 2));
        assert_eq!((streamer.nominal, streamer.flights), (false, 1));
        assert_eq!(streamer.first_flight, Some(1));
        let (motor, streamer) = (motor.warning.message(), streamer.warning.message());
        assert!(
            motor.contains("a motor's thrust is flown as its curve was measured"),
            "{motor}"
        );
        assert!(!motor.contains("streamer"), "{motor}");
        assert!(
            streamer.contains("the streamer `Drogue` flies"),
            "{streamer}"
        );
        assert!(!streamer.contains("a motor's thrust"), "{streamer}");
    }
}
