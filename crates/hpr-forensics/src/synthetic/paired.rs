//! Two recordings of one synthetic flight, and a logger in each stage of a staged one: the check
//! of [`hpr_flightdata::timeline`]'s clock offset ([two recordings, in the plan for the readings][adr-280]).
//!
//! **What it is for.** A flight's truth says how each logger's clock stood against launch, so the
//! offset two logs' liftoffs recover can be held to the true one. Each flight here carries two
//! loggers, drawn independently from the ranges [`LoggerDraw::draw`] states, with their noise on
//! streams of their own, each clock's zero moved by up to [`MAX_CLOCK_S`] either way, as a board's
//! is by when it was switched on. The offset is counted on the flights whose two loggers may each
//! hold a liftoff ([`flights`]). Its bound must hold on every flight, and its 90%
//! interval must pass [ADR-257][adr-257] §1's test on [`Set::PairA`] and [`Set::PairB`] with its
//! shares fitted on [`Set::PairCalibration`], each on a seed of its own.
//!
//! **Stages** ([`Staged`]) fly `validation/designs/synthetic-two-stage-75mm-54mm.json`, handed in
//! by the caller, as the designs are ([`super::designs`]), with a logger in each stage. The
//! booster's truth after the split is HPR Sim's point-mass descent on the truth's grid, from the
//! integrator's dense output (`docs/physics/staging.md`), so the check says how well two stages' liftoffs line their
//! clocks up, not how well a booster's fall is modeled.
//!
//! **How far to trust it.** Two boards here share a flight and differ only in noise, rate and
//! step. Real boards also sit at different stations, and may see the pad's shock differently; the
//! one real pair checked, RocketPy's Prometheus, is on the guide's page.
//!
//! [adr-257]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0257-the-2026-10-13-review-calibrated-intervals-and-the-post-flight-comparison.md
//! [adr-280]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0280-m7-2-in-seven-the-synthetic-flights-first.md

use std::collections::BTreeMap;

use hpr_flightdata::log::FlightLog;
use hpr_flightdata::readings::interval::{self, Interval, Shares};
use hpr_flightdata::readings::{self, Reading, Reason};
use hpr_flightdata::timeline;
use serde::{Deserialize, Serialize};

use super::held::Quantity;
use super::intervals::{Compared, Counts, FileLimits, Probe, Test, withheld_by_rule};
use super::logger::{self, LoggerDraw, Profile};
use super::noise::between;
use super::truth::{self, StagedTruth};
use super::{Flyer, Key, Set, SyntheticError, draw, stream};

/// The most a logger's clock zero is moved from where its log starts, s, either way: about five
/// minutes on the pad, as a board switched on before the rocket went out to the rail is.
pub const MAX_CLOCK_S: f64 = 300.0;
/// What the second logger's noise streams add to the set's seed, so that two boards on one flight
/// draw independent noise.
const SECOND_LOGGER_STREAMS: u64 = 1_000_000;

/// Two logs of one flight, each on its own clock.
#[derive(Debug, Clone, PartialEq)]
pub struct TwoLogs {
    /// Its index in its set.
    pub index: u64,
    /// The first logger's profile.
    pub first: Profile,
    /// The second logger's profile.
    pub second: Profile,
    /// The first log.
    pub first_log: FlightLog,
    /// The second log.
    pub second_log: FlightLog,
    /// How long before launch each file starts, s ([`LoggerDraw::kept_in`]).
    pub kept_s: (f64, f64),
    /// The second's clock less the first's at one instant, s: the truth an alignment recovers.
    pub true_offset_s: f64,
}

/// `log` with `clock_s` added to every time it holds.
pub fn on_clock(mut log: FlightLog, clock_s: f64) -> FlightLog {
    for t in &mut log.time_s {
        *t += clock_s;
    }
    for channel in &mut log.channels {
        for t in &mut channel.time_s {
            *t += clock_s;
        }
    }
    for event in &mut log.events {
        event.time_s += clock_s;
    }
    log
}

/// Flight `index`'s two clock moves, s.
fn clocks(seed: u64, index: u64) -> (f64, f64) {
    let mut rng = stream(seed, index, Key::Clocks);
    let first = between(&mut rng, -MAX_CLOCK_S, MAX_CLOCK_S);
    (first, between(&mut rng, -MAX_CLOCK_S, MAX_CLOCK_S))
}

/// A second logger for flight `index`: its draw, on a stream of its own.
fn second_logger(seed: u64, index: u64) -> LoggerDraw {
    let mut rng = stream(seed, index, Key::SecondLogger);
    let profile = Profile::ALL
        [((rng.uniform() * Profile::ALL.len() as f64) as usize).min(Profile::ALL.len() - 1)];
    LoggerDraw::draw(&mut rng, profile)
}

/// The flights of `set` the offset is counted on, [`Set::count`] of them: the set's first whose two
/// loggers' families both write files that may hold a liftoff ([`Profile::may_hold_liftoff`]).
///
/// An RRC3's file starts in the climb and a GNSS tracker's holds no pressure, so a flight with either gives no
/// offset, whatever is read. The choice is by family alone, never by what the logs say: a file of
/// the others that starts too late for its liftoff to be read stays in, and is counted as withheld.
/// The staged set flies every flight it draws, with either of the two aboard or not.
pub fn flights(set: Set) -> Vec<u64> {
    let both = |index: &u64| {
        draw(set, *index).logger.profile.may_hold_liftoff()
            && second_logger(set.seed(), *index).profile.may_hold_liftoff()
    };
    (0..)
        .filter(|index| set == Set::Staged || both(index))
        .take(set.count() as usize)
        .collect()
}

/// Both logs of a flight whose first logger is `first`, on their clocks.
fn logged(
    set: Set,
    index: u64,
    (first, first_truth): (&LoggerDraw, &truth::Truth),
    (second, second_truth): (&LoggerDraw, &truth::Truth),
) -> Result<TwoLogs, SyntheticError> {
    let seed = set.seed();
    let (first_clock, second_clock) = clocks(seed, index);
    let first_log = logger::log(first, first_truth, seed, index)?;
    let second_log = logger::log(second, second_truth, seed + SECOND_LOGGER_STREAMS, index)?;
    Ok(TwoLogs {
        index,
        first: first.profile,
        second: second.profile,
        kept_s: (first.kept_in(&first_log), second.kept_in(&second_log)),
        first_log: on_clock(first_log, first_clock),
        second_log: on_clock(second_log, second_clock),
        // A log's time is since launch, plus its span on the pad, plus its clock's move.
        true_offset_s: (second.pad_s + second_clock) - (first.pad_s + first_clock),
    })
}

impl Flyer {
    /// Flight `index` of `set`, with two loggers.
    ///
    /// # Errors
    ///
    /// As [`Flyer::flight`].
    pub fn two_logs(&mut self, set: Set, index: u64) -> Result<TwoLogs, SyntheticError> {
        let flight = self.flight(set, index)?;
        let second = second_logger(set.seed(), index);
        logged(
            set,
            index,
            (&flight.draw.logger, &flight.truth),
            (&second, &flight.truth),
        )
    }
}

/// The two-stage design's flights.
#[derive(Debug, Clone)]
pub struct Staged {
    json: String,
}

impl Staged {
    /// Flights of the two-stage design in `json`.
    pub fn new(json: String) -> Self {
        Self { json }
    }

    /// Flight `index` of [`Set::Staged`]: the truth of each stage, and two logs, the sustainer's
    /// first and the booster's second. Its draw's design is unused.
    ///
    /// # Errors
    ///
    /// [`SyntheticError`] as [`truth::fly_staged`] and [`logger::log`].
    pub fn flight(&self, index: u64) -> Result<(StagedTruth, TwoLogs), SyntheticError> {
        let set = Set::Staged;
        let drawn = draw(set, index);
        let flown = truth::fly_staged(&drawn, &self.json)?;
        let second = second_logger(set.seed(), index);
        let logs = logged(
            set,
            index,
            (&drawn.logger, &flown.sustainer),
            (&second, &flown.booster),
        )?;
        Ok((flown, logs))
    }
}

/// What a flight's two logs said of the clock offset.
#[derive(Debug, Clone, PartialEq)]
pub struct Said {
    /// Its index in its set.
    pub index: u64,
    /// The two loggers' names, the alphabetically first first.
    pub loggers: (&'static str, &'static str),
    /// The offset against the truth, or why a log has no liftoff: the first log's reason where
    /// neither has one.
    pub offset: Result<Compared, Reason>,
    /// Each log with no liftoff: its own logger's name, why, and whether the readings' own rule says so
    /// of such a file ([`withheld_by_rule`]), or its receiver lost the climb. Any other would take its flight's
    /// misses out of the counts.
    pub withheld: Vec<(&'static str, Reason, bool)>,
    /// Whether the interval is its shares of the bound and nothing more. A pad that drifted, a gap by liftoff or a log's
    /// first samples widen it by what they may add, and then few truths miss it.
    pub by_shares: bool,
}

/// Whether `interval`, on an offset of `offset_s`, is its shares of `bound_s` and nothing more, to a microsecond.
fn made_of_shares(offset_s: f64, bound_s: f64, interval: Interval) -> bool {
    timeline::OFFSET_SHARES
        .interval(offset_s, bound_s)
        .is_some_and(|own| {
            (own.low - interval.low).abs() <= 1e-6 && (own.high - interval.high).abs() <= 1e-6
        })
}

/// Whether a log of a file with `limits` may lose its liftoff for `reason`: by the readings' own rule for such a file
/// ([`withheld_by_rule`]), or where its receiver lost the climb.
fn foreseen(reason: Reason, limits: FileLimits) -> bool {
    reason == Reason::ReceiverDropout || withheld_by_rule(Quantity::Liftoff, reason, limits)
}

/// What `logs` say of the offset, by [`timeline`].
pub fn said(logs: &TwoLogs) -> Said {
    let (a, b) = (logs.first.name(), logs.second.name());
    let loggers = if a <= b { (a, b) } else { (b, a) };
    let first = timeline::place(&readings::read(&logs.first_log));
    let second = timeline::place(&readings::read(&logs.second_log));
    let limits = [
        FileLimits::of(Some(logs.first), logs.kept_s.0),
        FileLimits::of(Some(logs.second), logs.kept_s.1),
    ];
    let mut by_shares = true;
    let offset = match (&first, &second) {
        (Reading::Read(first), Reading::Read(second)) => {
            let offset = timeline::offset(first, second);
            let bound_s = offset.bound_s - offset.unfitted_s;
            match offset.interval_s {
                Some(interval) => {
                    by_shares = made_of_shares(offset.offset_s, bound_s, interval);
                    Ok(Compared {
                        reading: offset.offset_s,
                        bound: bound_s,
                        interval,
                        truth: logs.true_offset_s,
                    })
                }
                None => Err(Reason::BadRecord),
            }
        }
        (Reading::Withheld(withheld), _) | (_, Reading::Withheld(withheld)) => Err(withheld.reason),
    };
    let withheld = [(a, &first, limits[0]), (b, &second, limits[1])]
        .into_iter()
        .filter_map(|(logger, placed, limits)| match placed {
            Reading::Withheld(withheld) => {
                Some((logger, withheld.reason, foreseen(withheld.reason, limits)))
            }
            Reading::Read(_) => None,
        })
        .collect();
    Said {
        index: logs.index,
        loggers,
        offset,
        withheld,
        by_shares,
    }
}

/// How one pair of logger families' offsets did.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct PairCell {
    /// Offsets given.
    pub given: u64,
    /// The largest error as a share of its bound.
    pub largest_share: f64,
}

/// One set's check of the offset.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Check {
    /// Offsets given.
    pub given: u64,
    /// Those whose error stayed within the bound stated.
    pub within_bound: u64,
    /// The largest error as a share of its bound.
    pub largest_share: f64,
    /// The median error, s, its size.
    pub median_error_s: f64,
    /// The 90th percentile of its size, s.
    pub p90_error_s: f64,
    /// The largest error, s, its size.
    pub largest_error_s: f64,
    /// The median bound stated, s.
    pub median_bound_s: f64,
    /// The offsets withheld, by reason.
    pub withheld: BTreeMap<Reason, u64>,
    /// By pair of logger families.
    pub by_loggers: BTreeMap<String, PairCell>,
    /// The coverage test on the 90% intervals made of the shares alone ([`Said::by_shares`]): a set's wider ones, whose
    /// truths seldom miss, would let one narrowed to 0.8 of its width pass.
    pub test: Test,
    /// The test on each probe's changed intervals.
    pub probes: BTreeMap<Probe, Test>,
    /// The counts on the wider intervals.
    pub widened: Counts,
}

impl Check {
    /// Whether every offset given stayed within its bound.
    pub fn bound_holds(&self) -> bool {
        self.given > 0 && self.within_bound == self.given
    }

    /// Whether the wider intervals miss no more than they state ([`Counts::no_more_than_stated`]).
    pub fn widened_hold(&self) -> bool {
        self.widened.no_more_than_stated()
    }
}

/// The `share`-th point of `sorted`, the nearest rank.
fn point(sorted: &[f64], share: f64) -> f64 {
    if sorted.is_empty() {
        return f64::NAN;
    }
    let rank = (share * sorted.len() as f64).ceil() as usize;
    sorted[rank.saturating_sub(1).min(sorted.len() - 1)]
}

/// The check of `flights`.
pub fn check(flights: &[Said]) -> Check {
    let mut withheld: BTreeMap<Reason, u64> = BTreeMap::new();
    let mut by_loggers: BTreeMap<String, PairCell> = BTreeMap::new();
    let (mut counts, mut widened) = (Counts::default(), Counts::default());
    let mut probes: BTreeMap<Probe, Counts> =
        Probe::ALL.iter().map(|&p| (p, Counts::default())).collect();
    let mut errors = Vec::new();
    let mut bounds = Vec::new();
    let (mut within_bound, mut largest_share) = (0, 0.0_f64);
    for flight in flights {
        match &flight.offset {
            Err(reason) => *withheld.entry(*reason).or_default() += 1,
            Ok(offset) => {
                let error = (offset.reading - offset.truth).abs();
                let share = error / offset.bound;
                within_bound += u64::from(error <= offset.bound);
                largest_share = largest_share.max(share);
                errors.push(error);
                bounds.push(offset.bound);
                if flight.by_shares {
                    counts.add(offset.interval, offset.truth);
                    for (probe, probed) in &mut probes {
                        probed.add(probe.apply(offset.interval), offset.truth);
                    }
                } else {
                    widened.add(offset.interval, offset.truth);
                }
                let cell = by_loggers
                    .entry(format!("{} + {}", flight.loggers.0, flight.loggers.1))
                    .or_default();
                cell.given += 1;
                cell.largest_share = cell.largest_share.max(share);
            }
        }
    }
    errors.sort_by(f64::total_cmp);
    bounds.sort_by(f64::total_cmp);
    Check {
        given: errors.len() as u64,
        within_bound,
        largest_share,
        median_error_s: point(&errors, 0.5),
        p90_error_s: point(&errors, 0.9),
        largest_error_s: errors.last().copied().unwrap_or(f64::NAN),
        median_bound_s: point(&bounds, 0.5),
        withheld,
        by_loggers,
        test: Test::of(counts),
        probes: probes
            .into_iter()
            .map(|(probe, counts)| (probe, Test::of(counts)))
            .collect(),
        widened,
    }
}

/// The offset's shares fitted again on those of `flights` whose interval is made of them alone ([`Said::by_shares`]);
/// `flights` should be [`Set::PairCalibration`]'s.
pub fn fitted(flights: &[Said]) -> Option<Shares> {
    let shares: Vec<f64> = flights
        .iter()
        .filter(|flight| flight.by_shares)
        .filter_map(|flight| flight.offset.as_ref().ok().map(Compared::share))
        .collect();
    interval::fit(&shares)
}

#[cfg(test)]
mod tests {
    use super::super::designs::DesignFiles;
    use super::*;

    const TWO_STAGE: &str =
        include_str!("../../../../validation/designs/synthetic-two-stage-75mm-54mm.json");

    #[test]
    fn moving_a_clock_moves_each_reading_by_as_much_and_changes_nothing_else() {
        let mut flyer = Flyer::new(DesignFiles::committed());
        for index in 0..6 {
            let flight = flyer.flight(Set::PairA, index).unwrap();
            let before = readings::read(&flight.log);
            let after = readings::read(&on_clock(flight.log.clone(), 137.25));
            let (Reading::Read(b), Reading::Read(a)) = (&before.liftoff, &after.liftoff) else {
                assert_eq!(before.liftoff.reason(), after.liftoff.reason());
                continue;
            };
            assert!(
                (a.time_s - b.time_s - 137.25).abs() < 1e-9,
                "flight {index}"
            );
            assert!((a.bound_s - b.bound_s).abs() < 1e-9, "flight {index}");
        }
    }

    /// A log may lose its liftoff only to its own file's start or its receiver: an RRC3's file starts in the climb, and
    /// another's keeps under three rows of the pad. One that kept its pad has lost a liftoff it could show.
    #[test]
    fn a_liftoff_is_lost_only_to_a_files_start_or_a_receiver() {
        let of = |profile, kept_s| FileLimits::of(Some(profile), kept_s);
        for (reason, limits, lost) in [
            (Reason::ShortPad, of(Profile::Rrc3, -0.8), true),
            (Reason::ShortPad, of(Profile::Altos, -0.2), true),
            (Reason::ShortPad, of(Profile::Altos, 0.3), false),
            (Reason::ShortPad, of(Profile::PerfectFlite, 0.1), true),
            (Reason::ShortPad, of(Profile::PerfectFlite, 0.5), false),
            (Reason::ReceiverDropout, of(Profile::GnssTracker, 5.0), true),
            (Reason::NoClimb, of(Profile::Rrc3, -0.8), false),
            (Reason::DisturbedPad, of(Profile::PerfectFlite, 0.1), false),
        ] {
            assert_eq!(foreseen(reason, limits), lost, "{reason:?} {limits:?}");
        }
    }

    /// An interval made wider than its shares, as a pad that drifted makes it, is counted apart: with such in, one narrowed
    /// to 0.8 of its width would pass. It must still miss no more than it states.
    #[test]
    fn a_wider_interval_is_counted_apart() {
        let own = |offset_s: f64| {
            let interval = timeline::OFFSET_SHARES.interval(offset_s, 1.5).unwrap();
            (interval, made_of_shares(offset_s, 1.5, interval))
        };
        let (interval, by_shares) = own(117.0);
        assert!(by_shares);
        let wide = Interval {
            low: interval.low - 0.3,
            ..interval
        };
        assert!(!made_of_shares(117.0, 1.5, wide));
        let said = |index: u64, by_shares: bool, truth: f64| Said {
            index,
            loggers: ("altos", "altos"),
            offset: Ok(Compared {
                reading: 117.0,
                bound: 1.5,
                interval: if by_shares { interval } else { wide },
                truth,
            }),
            by_shares,
            withheld: Vec::new(),
        };
        let mut flights: Vec<Said> = (0..60).map(|k| said(k, k % 3 != 0, 117.0)).collect();
        let made = check(&flights);
        assert_eq!((made.given, made.test.counts.given), (60, 40));
        assert_eq!((made.widened.given, made.widened.inside), (20, 20));
        assert!(made.widened_hold());
        // One truth in 20 below is what it states; two is more.
        for (index, holds) in [(0, true), (3, false)] {
            flights[index] = said(index as u64, false, 110.0);
            assert_eq!(check(&flights).widened_hold(), holds, "{index}");
        }
        // The shares are fitted on the others alone.
        let mut shifted = flights.clone();
        for flight in shifted.iter_mut().filter(|flight| !flight.by_shares) {
            flight.offset.as_mut().unwrap().truth = 90.0;
        }
        assert_eq!(fitted(&shifted), fitted(&flights));
    }

    /// The offset's flights are the set's first whose loggers' families may both hold a liftoff, as many
    /// as the set counts, and no other draw of theirs is looked at; the staged set's are all it draws.
    #[test]
    fn the_offsets_flights_leave_out_the_loggers_that_never_hold_a_liftoff() {
        for set in [Set::PairCalibration, Set::PairA, Set::PairB] {
            let flown = flights(set);
            assert_eq!(flown.len() as u64, set.count());
            assert!(flown.windows(2).all(|pair| pair[0] < pair[1]));
            let mut kept = 0;
            for index in 0..=flown[flown.len() - 1] {
                let loggers = [draw(set, index).logger, second_logger(set.seed(), index)];
                let without = loggers
                    .iter()
                    .any(|l| matches!(l.profile, Profile::Rrc3 | Profile::GnssTracker));
                assert_eq!(flown.binary_search(&index).is_err(), without, "{loggers:?}");
                kept += u64::from(!without);
            }
            assert_eq!(kept, set.count());
            // Four of the six families may, so four pairs in nine do: about 2.25 draws a flight.
            let drawn = (flown[flown.len() - 1] + 1) as f64 / set.count() as f64;
            assert!((drawn - 2.25).abs() < 0.25, "{drawn}");
        }
        assert!(flights(Set::Staged).into_iter().eq(0..Set::Staged.count()));
    }

    #[test]
    fn the_true_offset_is_each_clock_less_the_other_and_the_flight_redraws_the_same() {
        let mut flyer = Flyer::new(DesignFiles::committed());
        let once = flyer.two_logs(Set::PairB, 4).unwrap();
        let again = flyer.two_logs(Set::PairB, 4).unwrap();
        assert_eq!(once, again);
        let first = draw(Set::PairB, 4).logger;
        let second = second_logger(Set::PairB.seed(), 4);
        let (a, b) = clocks(Set::PairB.seed(), 4);
        assert_eq!(once.true_offset_s, (second.pad_s + b) - (first.pad_s + a));
        // The second board's noise is on streams of its own, not the first's.
        let flight = flyer.flight(Set::PairB, 4).unwrap();
        let seed = Set::PairB.seed();
        let own = logger::log(&second, &flight.truth, seed + SECOND_LOGGER_STREAMS, 4).unwrap();
        let shared = logger::log(&second, &flight.truth, seed, 4).unwrap();
        assert_eq!(once.second_log, on_clock(own.clone(), b));
        assert_ne!(own, shared);
    }

    #[test]
    fn a_flight_says_its_offset_and_the_bound_holds_on_a_few() {
        let mut flyer = Flyer::new(DesignFiles::committed());
        let flown: Vec<Said> = flights(Set::PairCalibration)[..12]
            .iter()
            .map(|&k| said(&flyer.two_logs(Set::PairCalibration, k).unwrap()))
            .collect();
        let checked = check(&flown);
        assert!(checked.given > 0, "{checked:?}");
        assert!(checked.bound_holds(), "{checked:?}");
    }

    #[test]
    fn an_offset_off_by_a_bound_and_a_bit_fails_the_bound() {
        // The check can fail: a reading moved past its bound isn't counted as within.
        let mut flyer = Flyer::new(DesignFiles::committed());
        let mut flown: Vec<Said> = flights(Set::PairCalibration)[..12]
            .iter()
            .map(|&k| said(&flyer.two_logs(Set::PairCalibration, k).unwrap()))
            .collect();
        let offset = flown
            .iter_mut()
            .find_map(|f| f.offset.as_mut().ok())
            .unwrap();
        offset.reading = offset.truth + offset.bound * 1.01;
        assert!(!check(&flown).bound_holds());
    }

    #[test]
    fn the_staged_sets_draws_stay_inside_their_ranges_and_fly_hpr_sims_model() {
        // 200 draws leave a gap at a range's end too often for the larger sets' test that each
        // range fills: only that they stay inside. They come from the same `draw`.
        for index in 0..Set::Staged.count() {
            let d = draw(Set::Staged, index);
            assert!((-15.0..=15.0).contains(&d.temperature_offset_k), "{d:?}");
            assert!((0.0..=1_500.0).contains(&d.elevation_m), "{d:?}");
            assert!(
                (0.0..=crate::synthetic::MAX_WIND_M_S).contains(&d.wind_speed_m_s),
                "{d:?}"
            );
            assert!((0.8..=1.2).contains(&d.drag_scale), "{d:?}");
            assert!((0.94..=1.06).contains(&d.impulse_scale), "{d:?}");
            assert!((0.90..=1.10).contains(&d.burn_time_scale), "{d:?}");
            assert_eq!(d.model, crate::synthetic::Model::Same);
        }
    }

    #[test]
    fn a_staged_flight_parts_and_each_stage_has_its_own_truth_and_log() {
        let staged = Staged::new(TWO_STAGE.to_owned());
        let (truth, logs) = staged.flight(0).unwrap();
        // The sustainer lights and goes higher; the booster falls alone from the split.
        assert!(truth.separation_s > truth.booster.events.liftoff_s);
        assert!(truth.sustainer.apogee_above_pad_m() > truth.booster.apogee_above_pad_m());
        assert!(truth.booster.events.apogee_s > truth.separation_s);
        assert_eq!(
            truth.sustainer.events.liftoff_s,
            truth.booster.events.liftoff_s
        );
        // Before the split the two truths are one stack; after it they part.
        let before = truth.separation_s - 0.1;
        assert_eq!(
            truth.sustainer.at(before).unwrap().height_m,
            truth.booster.at(before).unwrap().height_m
        );
        let after = truth.booster.events.apogee_s;
        assert!(
            (truth.sustainer.at(after).unwrap().height_m
                - truth.booster.at(after).unwrap().height_m)
                .abs()
                > 1.0
        );
        // Its fall is the integrator's path on the truth's grid, not a few events' chords: from the
        // split to the ground, each height is the last plus the speeds' mean over the time between,
        // and the speed's rate is the specific force less gravity, away from the split's step.
        let fall: Vec<_> = truth
            .booster
            .samples
            .iter()
            .filter(|s| s.time_s >= truth.separation_s)
            .collect();
        let span = truth.booster.events.landing_s - truth.separation_s;
        assert!(
            fall.len() as f64 > 0.9 * span / truth::TRUTH_STEP_S,
            "{}",
            fall.len()
        );
        for pair in fall.windows(2) {
            let dt = pair[1].time_s - pair[0].time_s;
            assert!(
                dt <= truth::TRUTH_STEP_S * 1.5,
                "{dt} s at {}",
                pair[0].time_s
            );
            let by_speed = 0.5 * (pair[0].vertical_speed_m_s + pair[1].vertical_speed_m_s) * dt;
            assert!(
                (pair[1].height_m - pair[0].height_m - by_speed).abs() < 0.01,
                "at {}: {pair:?}",
                pair[0].time_s
            );
        }
        // Well into the tumble it falls near its terminal speed: the force on it near its weight.
        let settled = fall[fall.len() - 10];
        assert!(
            (settled.axial_specific_force_m_s2 - 9.8).abs() < 0.5,
            "{settled:?}"
        );
        // The booster reaches the ground where its truth says.
        let landing = truth.booster.at(truth.booster.events.landing_s).unwrap();
        assert!(landing.height_m.abs() < 1.0, "{landing:?}");
        // Its two logs, or the next flight's where one starts too late to say when it lifted off,
        // give the clocks' offset within its bound.
        let offset = std::iter::once(logs)
            .chain((1..12).map(|index| staged.flight(index).unwrap().1))
            .find_map(|logs| {
                let said = said(&logs);
                let foreseen = !said.withheld.is_empty() && said.withheld.iter().all(|log| log.2);
                assert!(said.offset.is_ok() || foreseen, "{said:?}");
                said.offset.ok()
            })
            .unwrap();
        assert!(
            (offset.reading - offset.truth).abs() <= offset.bound,
            "{offset:?}"
        );
    }
}
