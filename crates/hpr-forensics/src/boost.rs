//! Apogee predicted from the boost: a log cut after burnout, fitted, and flown on to apogee
//! ([ADR-257][adr-257] §3; [ADR-321][adr-321], amended 2026-11-06).
//!
//! The cut must not read the flight after it. A test replaces every later value and time with
//! noise and the prediction stays bit-identical. Two rules hold that by construction:
//!
//! - [`find_cut`] walks the height track forward and decides at each sample from that sample and
//!   the ones before it. A vertical speed is fitted by least squares over the last
//!   [`SPEED_WINDOW_S`] of samples, leaving out a sample the analyzer's Hampel rule calls bad: one
//!   bad reading of 12 to 100 m put in set A's flights moved a cut by 0.70 s at most (measured).
//!   Liftoff is where that line stands [`LIFTOFF_RISE_M`] above the pad, the line where it last
//!   stood still ([`STILL_M_S`]), or before that the first window's, or lower where the line
//!   has stood lower since: before liftoff the rocket is on the pad, so a line under it is the
//!   barometer's, a step down that stays among them ([#1767][i1767]). For the same reason a run of
//!   readings more than [`LIFTOFF_RISE_M`] under the pad that jumps back to within
//!   [`BACK_ON_PAD_M`] of it is moved to the pad's height before the line is fitted on
//!   ([#2004][i2004]). The cut is at
//!   the first sample where the speed has stood below its top by [`DROP_SHARE`] of it, and by at
//!   least [`DROP_FLOOR_M_S`], for [`HOLD_S`], and is the lowest it has been over the last
//!   [`HOLD_S`]. After burnout gravity takes about 9.8 m/s off the vertical speed every second,
//!   drag more, so the speed keeps falling and the log keeps the coast's start. A barometer's
//!   reading can dip in the boost and catch up: on the public logs the falls that dips gave
//!   recovered within the hold (measured once), and on the synthetic dips a fall that can outlast
//!   it (likely the fall back from a catch-up's overshoot, not traced) had begun to rise again
//!   while the motor burned. A fall still running at the sample before that climbs back from its
//!   lowest by the fall the cut needs is a new climb, and the top is read again there
//!   ([#1441][i1441]), but only if the line that read the top, taken back to its window's first
//!   sample, stood within [`LIFTOFF_RISE_M`] of the pad or below it: that window reads across the
//!   pad. A barometer whose height stalls in the coast swings the speed back up by more than that
//!   fall, and is no new climb ([#1771][i1771]). Bad samples just before ignition can make the
//!   fitted speed read faster than the flight's. Once they leave the window the speed drops to
//!   the climb's own and then rises with it. On a burn shorter than about the window it doesn't
//!   rise, and they stay the top: the log is refused, not cut early, where the window that read
//!   the top reached back to the pad and either its later half reads more than
//!   [`DROP_FLOOR_M_S`] slower, or the window after it, which holds none of the samples before
//!   the top's last, reads more than [`TOP_FROM_PAD_FALL_M_S`] slower ([`NoCut::TopFromPad`],
//!   [#1767][i1767], [#1979][i1979]). The later half holds enough samples to fit only at about
//!   16 Hz or more; the window after reads a slower log too.
//! - Everything after that reads the log cut there: its readings, the fit's observations and so
//!   the fit. The log's own clock is cut at the cut's sample, by position, so a time it logs later
//!   can't enter. A channel on a clock of its own is cut at its first time past the cut or out of
//!   order: a sample it stamps in order at or before the cut is read wherever the file puts it,
//!   as nothing else says when it was logged.
//!
//! The finder refuses the tracks the analyzer distrusts in the boost: a GNSS receiver's, and a
//! barometer's once its speed reaches [`readings::TRANSONIC_SPEED_M_S`] (Mach 0.8 in the coldest
//! air), where the port may read the transonic flow. Without that rule, and with an earlier rule's 1 s
//! hold in the cut, the fitted top speed was over 1.1 times the true one on 57 of set A's first 200
//! synthetic flights, the barometer's jump near Mach 1 read as the top, so the cut's place followed
//! the jump rather than burnout (a sweep run once). So a flight whose fitted climb speed reaches
//! 227.7 m/s gets no prediction from its barometer: on that set the slowest refused had a true top
//! of 221 m/s and the fastest cut a true 233 m/s, its fitted speed under the limit (measured
//! once). An accelerometer's cut isn't built.
//!
//! A motor whose thrust falls below the rocket's weight and drag well before it burns out, as a
//! long tail-off does, slows the climb by the fall the cut needs while still burning, and is cut
//! before its burnout; the cut is checked only on the synthetic flights' motors.
//!
//! The analyzer's own burnout reading isn't used: its spike filter, its burnout mean and its
//! noise span are centered windows, and [`readings::read`] takes the whole log at once.
//!
//! How far to trust it: the cut and the fit are tested for not reading past the cut; how close
//! the predicted apogee comes to a logged one is [not measured yet][plan], on real flights or
//! synthetic ones.
//!
//! [plan]: https://hpr.fusionspace.co/decisions-and-roadmap.html#m7-3d
//!
//! [adr-257]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0257-the-2026-10-13-review-calibrated-intervals-and-the-post-flight-comparison.md
//! [adr-321]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0321-m7-3c4-in-three-the-track-as-a-receiver-reads-it.md
//! [i1441]: https://github.com/nrdptel/fusionspace-eridanus/issues/1441
//! [i1767]: https://github.com/nrdptel/fusionspace-eridanus/issues/1767
//! [i1771]: https://github.com/nrdptel/fusionspace-eridanus/issues/1771
//! [i1979]: https://github.com/nrdptel/fusionspace-eridanus/issues/1979
//! [i2004]: https://github.com/nrdptel/fusionspace-eridanus/issues/2004

use std::borrow::Cow;
use std::collections::VecDeque;

use hpr_flightdata::log::FlightLog;
use hpr_flightdata::readings;
use serde::{Deserialize, Serialize};

use crate::fit::{self, Fit, Forward, Noise, Observations, Stated};
use crate::residuals::HeightKind;

/// How far the window's fitted line must stand above the pad's for liftoff, m: past the
/// largest excursion of a raw height from the track's first on the pad, 6.8 m over sets A and B's
/// first 200 synthetic flights each (their barometers' logs, measured once), while a hobby rocket
/// climbs it in about a second or less. HPR Sim's choice.
pub const LIFTOFF_RISE_M: f64 = 10.0;

/// The fitted speed under which the line stands still, m/s, either way: where it does, the pad is
/// re-read there, and a liftoff, a top speed and a fall read before it are forgotten. A run of bad
/// samples on the pad or a step there that stays can lift the line past [`LIFTOFF_RISE_M`] and
/// read a speed faster than the flight's own top; the line stands still again once they leave the
/// window, or at the step's new level ([#1362][i1362]). Bad samples close enough to ignition
/// leave the line no time to stand still between them and the climb. Then the module's rule for
/// a fall that climbs back reads the top again once they leave the [`SPEED_WINDOW_S`] window
/// ([#1441][i1441]). On a burn shorter than about that window the climb is over before they
/// leave, and such a log is refused where the window after the top doesn't bear it out
/// ([`NoCut::TopFromPad`], [#1979][i1979]). Before liftoff the pad follows the line down, so
/// a step down that stays just before ignition isn't cut late ([#1767][i1767]).
/// A dip in the boost can stand the line still
/// too, and the pad is then read again in the burn: the dip test still finds every cut after
/// burnout. On sets A and B's first 200 synthetic
/// flights' barometer logs with a cut (measured once, not committed), 98.8% and 98.4% of the pad's
/// windows read under it, no stretch of the pad between windows that did lasted over 0.25 s, and
/// no speed from liftoff to the cut read under 17.6 m/s. A climb whose fitted top speed is under about 22 m/s
/// (this speed, the [`DROP_FLOOR_M_S`] fall and [`HOLD_S`] of gravity's 7.4 m/s), or a little more
/// where drag slows it too, reaches this speed before its cut and is refused as never lifting off
/// ([`NoCut::NeverLifted`]); the walk before this rule cut such slow climbs. HPR Sim's choice.
///
/// [i1362]: https://github.com/nrdptel/fusionspace-eridanus/issues/1362
/// [i1441]: https://github.com/nrdptel/fusionspace-eridanus/issues/1441
/// [i1767]: https://github.com/nrdptel/fusionspace-eridanus/issues/1767
/// [i1979]: https://github.com/nrdptel/fusionspace-eridanus/issues/1979
pub const STILL_M_S: f64 = 5.0;

/// The span of the trailing window the vertical speed is fitted over, s: a straight line by
/// least squares through the samples in it. HPR Sim's choice: long enough to average a
/// barometer's noise over about 10 samples at 20 Hz, short against a boost of a few seconds.
pub const SPEED_WINDOW_S: f64 = 0.5;

/// The share of its top the fitted speed must fall below that top for the cut. HPR Sim's choice:
/// 10%, a margin over the window's noise on a fast flight's speed, as a barometer's noise in height
/// grows with altitude. Unmeasured: on set A's first 200 synthetic flights the cut's test passes on
/// [`DROP_FLOOR_M_S`] alone.
pub const DROP_SHARE: f64 = 0.1;

/// The least fall below the top speed for the cut, m/s: about a second of gravity alone, so a
/// slow flight's noise doesn't cut it during the boost. HPR Sim's choice.
pub const DROP_FLOOR_M_S: f64 = 10.0;

/// How long the fall must hold before the cut, s, and the span its speed must be the lowest of:
/// a barometer's fitted speed can fall by [`DROP_FLOOR_M_S`] and more during the boost and
/// recover. On the public flights' logs, the longest such fall inside a burn lasted 0.48 s from
/// its first sample to the one it recovered at, and the deepest went 63.2 m/s below its top (Lince
/// and Juno III, measured once in a run not committed); after burnout gravity and drag keep the speed falling. HPR Sim's
/// choice: about half again the longest, 0.75 s. On set A's first 200 synthetic flights the cuts
/// came 1.09 s to 2.36 s after burnout, 0.33 s to 1.48 s before this rule.
pub const HOLD_S: f64 = 0.75;

/// How much slower than a top read across the pad the window after it may read before the top
/// is refused ([`NoCut::TopFromPad`]), m/s: [`DROP_FLOOR_M_S`] and the 4.9 m/s gravity takes
/// off in the [`SPEED_WINDOW_S`] between the two windows' middles (a little less time where the
/// samples are sparse), 14.9 m/s. The window after the top is the first whose samples all come at or after
/// the top's window's last, so it holds none of the samples before that one. Bad readings before
/// a short burn read a top faster than the flight's that the window after reads far slower; a
/// burn that ends inside the window reads a true top across the pad too, and its next window is
/// slower by what the coast takes off. The top's window's later half is checked as well, against
/// [`DROP_FLOOR_M_S`], where it holds enough samples to fit. On [#1979][i1979]'s sweep (drag-free
/// climbs with 0.3 m of noise) this module's tests pin that no log is cut early. Runs of bad
/// readings reaching past ignition still cut some of [#1774][i1774]'s sweep early or late, a count
/// pinned as a bound. The falls the window after read on the sweeps, measured once, are in
/// [a comment on #1979][m1979]. Drag takes more off in the coast: a rocket that drag slows hard
/// just after a burn shorter than the window, as a light model rocket's may, can be refused; no
/// such flight has been flown through the rule. HPR Sim's choice.
///
/// [i1767]: https://github.com/nrdptel/fusionspace-eridanus/issues/1767
/// [i1774]: https://github.com/nrdptel/fusionspace-eridanus/issues/1774
/// [i1979]: https://github.com/nrdptel/fusionspace-eridanus/issues/1979
/// [m1979]: https://github.com/nrdptel/fusionspace-eridanus/issues/1979#issuecomment-7668335076
pub const TOP_FROM_PAD_FALL_M_S: f64 =
    DROP_FLOOR_M_S + hpr_core::gravity::STANDARD_GRAVITY_MPS2 * SPEED_WINDOW_S;

/// How near the pad, either way, the reading after a low run must stand for the run to be moved
/// back to it, and the most the run's last reading may stand above its lowest, m ([#2004][i2004]).
/// A rocket only climbs after ignition, so wherever the run ends, the rocket stood no higher at
/// each of its readings than at the one after it: within this much of the pad, and that reading's
/// own error. So the rule never takes more than that of a climb away. It is over six times the
/// 0.3 m noise of this module's hand-built logs. On a pad noisier than this the rule acts less
/// often, and the log is cut or refused as it was before the rule. HPR Sim's choice.
///
/// [i2004]: https://github.com/nrdptel/fusionspace-eridanus/issues/2004
pub const BACK_ON_PAD_M: f64 = 2.0;

/// How long the fitted flight is flown to find its apogee, s: past any hobby rocket's climb.
pub const APOGEE_HORIZON_S: f64 = 300.0;

/// Where the boost's log is cut.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Cut {
    /// The index of the last sample the finder read, the cut's: in the log's own clock's samples,
    /// or, on a log of channels alone, in its track's channel up to its first time out of order.
    pub index: usize,
    /// That sample's time on the log's clock, s. The log is kept up to it, inclusive.
    pub time_s: f64,
    /// The end of the window whose fitted speed was the top, s.
    pub top_speed_s: f64,
    /// That top speed, m/s.
    pub top_speed_m_s: f64,
}

/// The slope and intercept of a straight line fitted by least squares through `points`, on times
/// taken from the first point's; `None` where its times don't spread.
fn line(points: &[(f64, f64)]) -> Option<(f64, f64)> {
    let t0 = points.first()?.0;
    #[expect(
        clippy::cast_precision_loss,
        reason = "a window of a second's samples, far below 2^53"
    )]
    let n = points.len() as f64;
    let (st, sh) = points
        .iter()
        .fold((0.0, 0.0), |(st, sh), &(t, h)| (st + (t - t0), sh + h));
    let (mt, mh) = (st / n, sh / n);
    let (num, den) = points.iter().fold((0.0, 0.0), |(num, den), &(t, h)| {
        let dt = t - t0 - mt;
        (num + dt * (h - mh), den + dt * dt)
    });
    let slope = (den > 0.0).then(|| num / den)?;
    let intercept = mh - slope * mt;
    (slope.is_finite() && intercept.is_finite()).then_some((slope, intercept))
}

/// The vertical speed over `window`, m/s, and the height the line gives at its last time, m: a
/// straight line fitted by least squares without each sample whose residual from a first, robust
/// line (the median of the slopes between samples half the window's samples apart) lies further
/// than [`readings::SPIKE_THRESHOLD`] robust standard deviations (1.4826 times the residuals'
/// median absolute deviation) from their median, the analyzer's Hampel rule (Pearson et al.,
/// EUSIPCO 2015, §2). One bad sample that far out, a pulse at the port or a corrupt reading, is so
/// left out of every window that holds it; at 20 Hz three side by side can carry the first line
/// with them (the cut's test measures what that does), and at 8 to 10 Hz, with 5 or 6 samples to
/// a window, two may (untested). Where most residuals are 0, as on a quantized pad, only the samples on the line
/// are kept.
/// `None` where fewer than [`readings::SPEED_MIN_SAMPLES`] are kept or the times don't spread.
fn robust_line(window: &VecDeque<(f64, f64)>, scratch: &mut Scratch) -> Option<(f64, f64)> {
    let Scratch {
        points,
        values,
        residuals,
        kept,
    } = scratch;
    points.clear();
    points.extend(window.iter().copied());
    let t0 = points.first()?.0;
    // The first line, robust to one bad sample: the median of the slopes between samples half the
    // window apart, each sample in at most two of them, and the median of the heights' offsets.
    let apart = (points.len() / 2).max(1);
    values.clear();
    values.extend(
        points
            .iter()
            .zip(points.iter().skip(apart))
            .filter(|(a, b)| b.0 > a.0)
            .map(|(a, b)| (b.1 - a.1) / (b.0 - a.0)),
    );
    let slope = median_of(values);
    values.clear();
    values.extend(points.iter().map(|&(t, h)| h - slope * (t - t0)));
    let intercept = median_of(values);
    if !slope.is_finite() || !intercept.is_finite() {
        return None;
    }
    residuals.clear();
    residuals.extend(
        points
            .iter()
            .map(|&(t, h)| h - (intercept + slope * (t - t0))),
    );
    values.clear();
    values.extend(residuals.iter().copied());
    let center = median_of(values);
    values.clear();
    values.extend(residuals.iter().map(|r| (r - center).abs()));
    let spread = 1.4826 * median_of(values);
    let limit = readings::SPIKE_THRESHOLD * spread;
    kept.clear();
    kept.extend(
        points
            .iter()
            .zip(residuals.iter())
            .filter(|&(_, r)| (r - center).abs() <= limit)
            .map(|(&point, _)| point),
    );
    if kept.len() < readings::SPEED_MIN_SAMPLES {
        return None;
    }
    let (slope, intercept) = line(kept)?;
    let last_s = kept.last()?.0 - kept.first()?.0;
    Some((slope, intercept + slope * last_s))
}

/// The buffers [`robust_line`] fills at each sample, kept from one sample to the next so a walk
/// allocates them once rather than seven times a sample.
#[derive(Default)]
struct Scratch {
    points: Vec<(f64, f64)>,
    values: Vec<f64>,
    residuals: Vec<f64>,
    kept: Vec<(f64, f64)>,
}

/// `log` with each channel kept up to its first time that doesn't follow the one before it: a
/// channel-only log's track is refused whole when any of its times runs back, so a time logged
/// after the cut would decide whether there is one. The log's own clock is left whole; the finder
/// passes over its times out of order one by one.
fn in_order(log: &FlightLog) -> FlightLog {
    let mut ordered = log.clone();
    for channel in &mut ordered.channels {
        let kept = in_order_count(&channel.time_s, f64::INFINITY);
        channel.time_s.truncate(kept);
        channel.values.truncate(kept);
    }
    ordered
}

/// How many of `times` to keep: up to the last time that follows the one before it and isn't
/// past `cut_s`, before the first that is past it or doesn't follow. A time not a number between
/// two kept ones is kept where it stands, as a gap in the clock; one after the last kept isn't.
fn in_order_count(times: &[f64], cut_s: f64) -> usize {
    let mut last_s = f64::NEG_INFINITY;
    let mut kept = 0;
    for (index, &t) in times.iter().enumerate() {
        if t.is_nan() {
            continue;
        }
        if t <= last_s || t > cut_s {
            break;
        }
        last_s = t;
        kept = index + 1;
    }
    kept
}

/// Where the boost's log is cut, decided at each sample of the height track from it and the ones
/// before it (the module's rules); `None` where the log holds no height track, its track is a GNSS
/// receiver's, any [`SPEED_WINDOW_S`] of it holds more samples than the analyzer's fastest rate
/// allows ([`readings::MIN_INTERVAL_S`]), it never lifts off or climbs too slowly ([`STILL_M_S`]), it never holds
/// [`readings::SPEED_MIN_SAMPLES`] in a [`SPEED_WINDOW_S`] window (a log slower than 8 Hz, or one
/// whose samples can't be read), its
/// fitted speed reaches
/// [`readings::TRANSONIC_SPEED_M_S`] before the cut, it never slows by [`DROP_SHARE`] of its
/// top speed and [`DROP_FLOOR_M_S`] for [`HOLD_S`], at a speed the lowest of the last [`HOLD_S`],
/// or the top it slows from was read across the pad and the window after it doesn't bear it out
/// ([`NoCut::TopFromPad`]).
/// The cut stands where the window's line is more than [`LIFTOFF_RISE_M`] above the pad's:
/// three bad samples side by side on the pad can lift the line past that for a sample, and the
/// speed then falls back as it does at burnout. The pad is read again wherever the line stands
/// still ([`STILL_M_S`]), dropping the top speed and fall read before, so a pad spike faster than
/// the flight's own top, or a step up on the pad that stays, doesn't stay the top
/// ([#1362][i1362]). Bad samples too close to ignition for the line to stand still between them
/// and the climb can read a top faster than the flight's. Once they leave the window, the speed
/// drops to the climb's own and rises with it. A fall that climbs back from its lowest by the fall
/// the cut needs, still running at the sample before, is a new climb, and the top is read again
/// there ([#1441][i1441]), when the line that read the top, taken back to its window's first
/// sample, stood within [`LIFTOFF_RISE_M`] of the pad or below it. A top read from a window wholly
/// above the pad isn't read again by this rule: a barometer stalling in the coast swings the speed
/// back up too ([#1771][i1771]). A burn shorter than about [`SPEED_WINDOW_S`] can end before they
/// leave, and the bad samples then stay the top: such a top, read across the pad and more than
/// [`TOP_FROM_PAD_FALL_M_S`] faster than the window after it, refuses the log
/// ([`NoCut::TopFromPad`], [#1979][i1979]). Before liftoff the pad follows the line down, so a step down that
/// stays just before ignition doesn't wait for the climb to make it up ([#1767][i1767]). Nor can a
/// rocket stand under its pad and be back on it a sample later: a run of readings more than
/// [`LIFTOFF_RISE_M`] under the pad, the last of them near the lowest, is the barometer's
/// where the next reading jumps back to within [`BACK_ON_PAD_M`] of the pad, and is moved to the
/// pad's height before the line is fitted on ([#2004][i2004]). A run high by as much, or low by
/// less, is left as it reads, as is one that reaches far enough past ignition that the rocket has
/// left the pad.
///
/// A GNSS receiver's altitude in the boost can drop out at ignition and burnout and lag the
/// climb, by up to 440 m in one flight a flyer reports, while its fix reads valid
/// ([GNSS in boost][gnss]): on set A's first 60 synthetic flights such tracks were cut up to 11 s
/// after burnout or not at all (a sweep run once, with an earlier rule's 1 s hold in the cut). A staged
/// flight is cut at the first burnout whose coast lasts long enough for that fall; untested on
/// one.
///
/// [gnss]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/gnss-in-boost.md
/// [i1362]: https://github.com/nrdptel/fusionspace-eridanus/issues/1362
/// [i1441]: https://github.com/nrdptel/fusionspace-eridanus/issues/1441
/// [i1767]: https://github.com/nrdptel/fusionspace-eridanus/issues/1767
/// [i1771]: https://github.com/nrdptel/fusionspace-eridanus/issues/1771
/// [i1979]: https://github.com/nrdptel/fusionspace-eridanus/issues/1979
/// [i2004]: https://github.com/nrdptel/fusionspace-eridanus/issues/2004
#[must_use]
pub fn find_cut(log: &FlightLog) -> Option<Cut> {
    try_cut(log).ok()
}

/// Why [`find_cut`] finds no cut in a log, in the order it decides.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum NoCut {
    /// The log holds no height track.
    NoTrack,
    /// Its track is a GNSS receiver's.
    Gnss,
    /// A [`SPEED_WINDOW_S`] of it holds more samples than the analyzer's fastest rate allows.
    TooFast,
    /// No [`SPEED_WINDOW_S`] of it holds [`readings::SPEED_MIN_SAMPLES`] whose time and height are
    /// numbers, in order: a log slower than 8 Hz, or a track whose samples can't be read.
    TooSparse,
    /// Its fitted line never stands [`LIFTOFF_RISE_M`] above the pad's, where it last stood still
    /// ([`STILL_M_S`]), or stands still again before any cut, which drops the liftoff: a climb
    /// whose top speed is under about 22 m/s does, and is refused here.
    NeverLifted,
    /// Its fitted speed reached [`readings::TRANSONIC_SPEED_M_S`] before any cut.
    Transonic {
        /// The end of the window that reached it, s on the log's clock.
        time_s: f64,
        /// That window's fitted speed, m/s.
        speed_m_s: f64,
    },
    /// The top its speed fell from was read from a window whose line reached back to the pad, and
    /// either that window's later half reads more than [`DROP_FLOOR_M_S`] slower or the window
    /// after it, the first whose samples all come at or after that window's last, reads more than
    /// [`TOP_FROM_PAD_FALL_M_S`] slower. Bad readings at the window's start read
    /// the jump back up as a climb: just before ignition, or a dip in the burn. Where the speed
    /// never climbs past that top, a burn too short for it or a dip's catch-up faster than the
    /// flight, the cut would come early ([#1767][i1767], [#1979][i1979]).
    ///
    /// [i1767]: https://github.com/nrdptel/fusionspace-eridanus/issues/1767
    /// [i1979]: https://github.com/nrdptel/fusionspace-eridanus/issues/1979
    TopFromPad {
        /// The end of the window that read the top, s on the log's clock.
        time_s: f64,
        /// That window's fitted speed, m/s.
        speed_m_s: f64,
        /// The fitted speed of that window's later half, m/s: `None` where the half holds fewer
        /// than [`readings::SPEED_MIN_SAMPLES`] samples (a log slower than about 16 Hz) or its
        /// line can't be fitted.
        later_half_m_s: Option<f64>,
        /// The fitted speed of the window after it, m/s.
        next_window_m_s: f64,
    },
    /// Its speed never fell by [`DROP_SHARE`] of its top and [`DROP_FLOOR_M_S`] for [`HOLD_S`], at
    /// a speed the lowest of the last [`HOLD_S`].
    NeverSlowed,
}

/// [`find_cut`]'s cut, or why there is none.
///
/// # Errors
///
/// [`NoCut`]: the first of the finder's refusals the log meets.
pub fn try_cut(log: &FlightLog) -> Result<Cut, NoCut> {
    walk(log, HOLD_S, Rules::ALL, &mut |_, _, _| {})
}

/// The three rules for bad readings near ignition ([#1767][i1767], [#2004][i2004]), each on in
/// [`try_cut`]; the tests turn them off to show what each changes.
///
/// [i1767]: https://github.com/nrdptel/fusionspace-eridanus/issues/1767
/// [i2004]: https://github.com/nrdptel/fusionspace-eridanus/issues/2004
#[derive(Debug, Clone, Copy)]
struct Rules {
    /// Before liftoff the pad follows the line down.
    pad_follows_down: bool,
    /// A top read across the pad that its window's later half or the window after it doesn't bear
    /// out refuses the log.
    refuse_top_from_pad: bool,
    /// Before liftoff, a run of readings under the pad that jumps back to it is moved back to it.
    raise_low_runs: bool,
}

impl Rules {
    /// Every rule, as [`try_cut`] walks.
    const ALL: Self = Self {
        pad_follows_down: true,
        refuse_top_from_pad: true,
        raise_low_runs: true,
    };
}

/// A run of readings more than [`LIFTOFF_RISE_M`] under the pad, read before liftoff. A rocket on
/// its pad can't go under it, so the run is the barometer's: bad readings, or a step down that
/// stays and that the climb then starts from. The reading after the run tells the two apart
/// ([`LowRun::ends_back_on_pad`]).
#[derive(Debug, Clone, Copy)]
struct LowRun {
    /// The pad's height when the run began, m.
    pad_m: f64,
    /// The time of its first reading, s.
    from_s: f64,
    /// Its lowest reading, m.
    lowest_m: f64,
    /// Its last reading, m.
    last_m: f64,
}

impl LowRun {
    /// Whether `h` is one of the run's readings: more than [`LIFTOFF_RISE_M`] under its pad.
    fn holds(&self, h: f64) -> bool {
        h < self.pad_m - LIFTOFF_RISE_M
    }

    /// Whether `h`, the reading after the run, shows its readings were bad: it stands within
    /// [`BACK_ON_PAD_M`] of the pad the run began under and more than [`LIFTOFF_RISE_M`] above the
    /// run's last reading, which stands at most [`BACK_ON_PAD_M`] above its lowest. A climb from a
    /// step down that stays passes the pad's height too, but its own readings rise to it. Sampled
    /// every 0.1 s, it would take a steady push of over 800 m/s² (80 g) to rise by 2 m at most up to
    /// one sample and by 10 m more at the next.
    fn ends_back_on_pad(&self, h: f64) -> bool {
        (h - self.pad_m).abs() <= BACK_ON_PAD_M
            && h - self.last_m > LIFTOFF_RISE_M
            && self.last_m - self.lowest_m <= BACK_ON_PAD_M
    }
}

/// The runs of low readings the walk is in, the outermost first, each under a pad the line stood
/// still at more than [`LIFTOFF_RISE_M`] below the last one's. After half a second of low readings
/// the line stands still at them, whether they are bad or a step down that stays. So a reading as
/// far under that level begins a run of its own, and the one around it is kept: the reading after
/// them may come back to either pad.
#[derive(Debug, Default)]
struct LowRuns(Vec<LowRun>);

impl LowRuns {
    /// Takes the reading `h` at `t`, with the line last still at `still_pad_m`, and gives the run
    /// that the reading shows was bad, or `None`. A run the reading isn't in ends with it. One
    /// inside another ends first, and where it didn't end back on its own pad its readings count as
    /// the outer one's, whether that one ends too or goes on: a climb's own rise is kept.
    fn read(&mut self, still_pad_m: Option<f64>, t: f64, h: f64) -> Option<LowRun> {
        if let Some(pad_m) = still_pad_m
            && h < pad_m - LIFTOFF_RISE_M
            && self.0.last().is_none_or(|run| run.holds(pad_m))
        {
            self.0.push(LowRun {
                pad_m,
                from_s: t,
                lowest_m: h,
                last_m: h,
            });
            return None;
        }
        let mut bad = None;
        let mut inner: Option<LowRun> = None;
        while let Some(run) = self.0.last_mut() {
            if run.holds(h) {
                if let Some(inner) = inner.filter(|_| bad.is_none()) {
                    run.lowest_m = run.lowest_m.min(inner.lowest_m);
                }
                run.lowest_m = run.lowest_m.min(h);
                run.last_m = h;
                break;
            }
            let mut ended = *run;
            if let Some(inner) = inner {
                ended.lowest_m = ended.lowest_m.min(inner.lowest_m);
                ended.last_m = inner.last_m;
            }
            if bad.is_none() && ended.ends_back_on_pad(h) {
                bad = Some(ended);
            }
            inner = Some(ended);
            self.0.pop();
        }
        bad
    }
}

/// [`try_cut`]'s walk, with the fall held for `hold_s` before the cut and `rules` on, telling `fell` of each fall
/// that doesn't reach the cut: the time the fall first held, the first time it no longer did or
/// climbed back from its lowest as a new climb (infinite for one still holding where the walk ends
/// without a cut), and how far it went below the top, m/s.
fn walk(
    log: &FlightLog,
    hold_s: f64,
    rules: Rules,
    fell: &mut dyn FnMut(f64, f64, f64),
) -> Result<Cut, NoCut> {
    // On a log with its own clock the track is that clock's: its channels are never read here.
    let ordered = if log.time_s.is_empty() {
        Cow::Owned(in_order(log))
    } else {
        Cow::Borrowed(log)
    };
    if readings::height_track_source(&ordered).ok_or(NoCut::NoTrack)? == readings::Source::Gnss {
        return Err(NoCut::Gnss);
    }
    let (times, heights) = readings::height_track(&ordered).ok_or(NoCut::NoTrack)?;
    let most = most_in(SPEED_WINDOW_S);
    let mut last_s = f64::NEG_INFINITY;
    let mut window: VecDeque<(f64, f64)> = VecDeque::new();
    let mut pad_m: Option<f64> = None;
    // The pad as the line last stood still, or the first window's: before the pad followed the
    // line down. A window reads across the pad when its line, taken back to the window's first
    // sample, stands at most the liftoff rise above this one.
    let mut still_pad_m: Option<f64> = None;
    let mut lifted = false;
    let mut top: Option<(f64, f64)> = None;
    // Whether the line that read the top reached back to the pad at its window's first sample.
    let mut top_from_pad = false;
    // The fitted speed of the later half of the window that read the top, where it reached back to
    // the pad: NaN otherwise, or where the half holds too few samples.
    let mut top_later_half = f64::NAN;
    // The fitted speed of the first window whose samples all come at or after the top's
    // window's last: NaN until the walk reaches it.
    let mut top_next = f64::NAN;
    // Since when, and how deep, the speed has stood below its top by the fall the cut needs.
    let mut falling: Option<(f64, f64)> = None;
    // The speeds of the last `hold_s` since liftoff, to tell a fall still going from one settled.
    let mut recent: VecDeque<(f64, f64)> = VecDeque::new();
    let mut full = false;
    let mut scratch = Scratch::default();
    let mut half: VecDeque<(f64, f64)> = VecDeque::new();
    // The readings under the pad since the last one that wasn't, before liftoff.
    let mut low_runs = LowRuns::default();
    for (index, (&t, &h)) in times.iter().zip(&heights).enumerate() {
        // A sample out of order or not a number is passed over, as it is read.
        if !t.is_finite() || !h.is_finite() || t <= last_s {
            continue;
        }
        last_s = t;
        // Readings under the pad that jump back to it are the barometer's, and the rocket stood at
        // its pad's height all through them, to within the reading after them: they are moved to it,
        // where the window still holds them, before a line is fitted across the jump. Left low, they read the jump as a
        // climb, a top above a short burn's own by too little for the refusal below to tell
        // (#2004).
        if lifted {
            low_runs.0.clear();
        } else if rules.raise_low_runs
            && let Some(run) = low_runs.read(still_pad_m, t, h)
        {
            for (at_s, height_m) in &mut window {
                if *at_s >= run.from_s {
                    *height_m = run.pad_m;
                }
            }
            pad_m = Some(run.pad_m);
            still_pad_m = Some(run.pad_m);
        }
        window.push_back((t, h));
        while window.front().is_some_and(|&(s, _)| s < t - SPEED_WINDOW_S) {
            window.pop_front();
        }
        // Faster than the analyzer reads a log: refused, which also bounds each sample's work.
        if window.len() > most {
            return Err(NoCut::TooFast);
        }
        if window.len() < readings::SPEED_MIN_SAMPLES {
            continue;
        }
        full = true;
        let Some((speed, level)) = robust_line(&window, &mut scratch) else {
            continue;
        };
        // The pad is where the line last stood still: bad samples on it or a step that stays lift
        // the line and read a speed, but it stands still again after them, unless they come too
        // close to ignition for that (#1441, the rule for a fall that climbs back below).
        if speed.abs() < STILL_M_S {
            pad_m = Some(level);
            still_pad_m = Some(level);
            if lifted {
                if let Some((since, deepest)) = falling.take() {
                    fell(since, t, deepest);
                }
                lifted = false;
                top = None;
                top_from_pad = false;
                top_later_half = f64::NAN;
                top_next = f64::NAN;
                recent.clear();
            }
        }
        // Before liftoff the rocket stands on the pad, so a line lower than the pad's is the
        // barometer's, and the pad is read there: a step down that stays just before ignition
        // otherwise leaves the pad above it, and liftoff, and so the top, waits for the climb to
        // make the step up, after burnout (#1767).
        let pad = match pad_m {
            Some(pad) if lifted || level >= pad || !rules.pad_follows_down => pad,
            _ => *pad_m.insert(level),
        };
        let still_pad = *still_pad_m.get_or_insert(pad);
        // The pad only follows the line down from the still pad, so `pad <= still_pad`; the
        // `max` below keeps the test right were that ever not so.
        // Liftoff where the window's line, refitted without its outliers, stands high enough
        // above the pad: one bad sample on the pad doesn't lift it.
        let aloft = level - pad > LIFTOFF_RISE_M;
        lifted = lifted || aloft;
        if !lifted {
            continue;
        }
        // The analyzer's transonic speed: a barometer's speed this fast may be the flow's.
        if speed >= readings::TRANSONIC_SPEED_M_S {
            if let Some((since, deepest)) = falling {
                fell(since, f64::INFINITY, deepest);
            }
            return Err(NoCut::Transonic {
                time_s: t,
                speed_m_s: speed,
            });
        }
        while recent.front().is_some_and(|&(s, _)| s < t - hold_s) {
            recent.pop_front();
        }
        recent.push_back((t, speed));
        // Whether this speed is the lowest of the last `hold_s`, the samples before this one; read
        // only once the fall has held, so a walk with no hold to end it (the tests' `fell` walks,
        // with an infinite hold and so every sample since liftoff kept) doesn't rescan the climb at
        // every sample.
        let lowest = |recent: &VecDeque<(f64, f64)>| {
            recent
                .iter()
                .take(recent.len() - 1)
                .all(|&(_, v)| speed <= v)
        };
        // The window after the top: the first whose samples all come at or after the top's
        // window's last, so it reads none of the samples before that one. A cut comes at least
        // `hold_s` after its top, past this window's end, so it has been read by then.
        if let Some((_, at)) = top
            && top_next.is_nan()
            && window.front().is_some_and(|&(first_s, _)| first_s >= at)
        {
            top_next = speed;
        }
        let needed = top.map(|(best, _)| (DROP_SHARE * best).max(DROP_FLOOR_M_S));
        // The line at the window's first sample, within the liftoff rise of the still pad or
        // below it: the window reads across the pad.
        let from_pad = window.front().is_some_and(|&(first_s, _)| {
            level - speed * (t - first_s) <= still_pad.max(pad) + LIFTOFF_RISE_M
        });
        // A fall still running at the sample before that climbs back from its lowest by the fall
        // the cut needs is a new climb, not a coast: the top is read again from here (#1441). Bad
        // samples just before ignition read a top faster than the flight's and leave no still
        // window; once they leave the window the speed falls to the climb's own and rises with it.
        // Only a top whose line reached back to the pad at its window's first sample: bad samples
        // on the pad lift only a window that reads across it. A top read from a window wholly
        // above the pad isn't read again by this rule: a barometer whose height stalls in the
        // coast swings the speed back up by more than the cut's fall too (NDRT 2020's, #1771).
        if let (Some((since, deepest)), Some((best, _)), Some(needed)) = (falling, top, needed)
            && top_from_pad
            && speed - (best - deepest) >= needed
        {
            fell(since, t, deepest);
            falling = None;
            top = Some((speed, t));
            top_from_pad = from_pad;
            top_later_half = if from_pad {
                later_half(&window, t, &mut half, &mut scratch)
            } else {
                f64::NAN
            };
            top_next = f64::NAN;
            continue;
        }
        match top {
            Some((best, at)) if best - speed >= needed.unwrap_or(f64::INFINITY) => {
                let (since, deepest) = falling.get_or_insert((t, 0.0));
                *deepest = deepest.max(best - speed);
                // Never on the pad: three bad samples side by side there can lift the line past
                // the rise for a sample, and the speed's fall back after it holds as burnout's does.
                if t - *since >= hold_s && lowest(&recent) && aloft {
                    // A top read across the pad that its window's later half or the window after
                    // it doesn't bear out is bad readings before the climb, not the flight's:
                    // refused, not cut early. A NaN compares false: a later half too sparse to fit
                    // leaves the window after to decide, and `top_next` never stands NaN here (the
                    // window after came before).
                    if rules.refuse_top_from_pad
                        && top_from_pad
                        && (best - top_later_half > DROP_FLOOR_M_S
                            || best - top_next > TOP_FROM_PAD_FALL_M_S)
                    {
                        return Err(NoCut::TopFromPad {
                            time_s: at,
                            speed_m_s: best,
                            later_half_m_s: Some(top_later_half).filter(|v| v.is_finite()),
                            next_window_m_s: top_next,
                        });
                    }
                    return Ok(Cut {
                        index,
                        time_s: t,
                        top_speed_s: at,
                        top_speed_m_s: best,
                    });
                }
            }
            // A fall that doesn't hold: a dip in the reading, not burnout.
            Some((best, _)) if speed <= best => {
                if let Some((since, deepest)) = falling.take() {
                    fell(since, t, deepest);
                }
            }
            _ => {
                if let Some((since, deepest)) = falling.take() {
                    fell(since, t, deepest);
                }
                top = Some((speed, t));
                top_from_pad = from_pad;
                top_later_half = if from_pad {
                    later_half(&window, t, &mut half, &mut scratch)
                } else {
                    f64::NAN
                };
                top_next = f64::NAN;
            }
        }
    }
    if let Some((since, deepest)) = falling {
        fell(since, f64::INFINITY, deepest);
    }
    Err(match (full, lifted) {
        (false, _) => NoCut::TooSparse,
        (true, false) => NoCut::NeverLifted,
        (true, true) => NoCut::NeverSlowed,
    })
}

/// The fitted speed over the later half of `window`, which ends at `t`: the samples from half a
/// [`SPEED_WINDOW_S`] before it on, by [`robust_line`]; NaN where that half holds fewer than
/// [`readings::SPEED_MIN_SAMPLES`] (a log slower than about 16 Hz) or the line can't be fitted,
/// and a NaN compares false, so this check refuses no top.
fn later_half(
    window: &VecDeque<(f64, f64)>,
    t: f64,
    half: &mut VecDeque<(f64, f64)>,
    scratch: &mut Scratch,
) -> f64 {
    half.clear();
    half.extend(
        window
            .iter()
            .copied()
            .filter(|&(s, _)| s >= t - SPEED_WINDOW_S / 2.0),
    );
    if half.len() < readings::SPEED_MIN_SAMPLES {
        return f64::NAN;
    }
    robust_line(half, scratch).map_or(f64::NAN, |(speed, _)| speed)
}

/// The most samples a trailing window of `span_s` holds on a log sampled no faster than the
/// analyzer reads ([`readings::MIN_INTERVAL_S`], its clock a part in a thousand fast).
fn most_in(span_s: f64) -> usize {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a small positive count: 0.5 s over 2 ms is 250"
    )]
    let most = (span_s / (readings::MIN_INTERVAL_S * 0.999)).floor() as usize;
    most + 1
}

/// The median of `values`, reordering them: the middle one, or the mean of the middle two, in
/// `f64::total_cmp`'s order. Selection finds the same middle values a full sort would put there.
fn median_of(values: &mut [f64]) -> f64 {
    let count = values.len();
    if count == 0 {
        return f64::NAN;
    }
    let (lower, &mut upper, _) = values.select_nth_unstable_by(count / 2, f64::total_cmp);
    if count % 2 == 1 {
        return upper;
    }
    // The largest of those below the middle is the sorted order's one before it.
    lower
        .iter()
        .copied()
        .max_by(f64::total_cmp)
        .map_or(upper, |below| (below + upper) / 2.0)
}

/// Whether a sample at `t` stays in a log cut at `cut_s`: at or before it, or with no time to
/// place it, as a gap in the clock is kept where it stands.
fn kept_at(t: f64, cut_s: f64) -> bool {
    t <= cut_s || t.is_nan()
}

/// `log` with only its samples up to `cut_s`: its own clock's columns and each channel's samples
/// up to their first time past `cut_s` or out of order, and its events at or before `cut_s` (the
/// readings and the fit read none). What it says of itself is kept.
#[must_use]
pub fn truncated(log: &FlightLog, cut_s: f64) -> FlightLog {
    truncated_at(log, in_order_count(&log.time_s, cut_s), cut_s)
}

/// `log` with the first `kept` samples of its own clock's columns, each channel's samples up to
/// its first past `cut_s` or out of order, and its events at or before `cut_s`. Both clocks are
/// cut by position, so a time logged later can't enter.
fn truncated_at(log: &FlightLog, kept: usize, cut_s: f64) -> FlightLog {
    let cut = |values: &Vec<f64>| values.iter().copied().take(kept).collect::<Vec<f64>>();
    let mut boost = log.clone();
    boost.time_s = cut(&log.time_s);
    boost.altitude_m = cut(&log.altitude_m);
    boost.vertical_speed_m_s = log.vertical_speed_m_s.as_ref().map(cut);
    boost.temperature_k = log.temperature_k.as_ref().map(cut);
    boost.battery_v = log.battery_v.as_ref().map(cut);
    for channel in &mut boost.channels {
        let kept = in_order_count(&channel.time_s, cut_s);
        channel.time_s.truncate(kept);
        channel.values.truncate(kept);
    }
    boost.events.retain(|event| kept_at(event.time_s, cut_s));
    boost
}

/// Apogee predicted from the boost.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Prediction {
    /// Where the log was cut.
    pub cut: Cut,
    /// The fit of the log up to the cut.
    pub fit: Fit,
    /// The fitted flight's apogee, s after its start, on the simulation's clock: the fit's
    /// `clock_offset_s` places it on the log's.
    pub apogee_s: f64,
    /// The fitted flight's apogee, m above the pad: the height climbed, not what a barometer reads
    /// for it.
    pub apogee_above_pad_m: f64,
    /// The fitted flight's height at its apogee as the log's sensor reads it, m above the pad: a
    /// barometer's reading of the day's pressure there, or the height climbed for a sensor of
    /// height. What a log's own apogee is compared with.
    pub apogee_reading_m: f64,
}

/// Why a log gives no prediction.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Unpredicted {
    /// The finder found no cut, and why.
    NoCut(NoCut),
    /// The log up to the cut holds too little to fit: no pad or height track read, a window from
    /// liftoff to the cut that is empty or longer than 1,000 s, or no more bins of
    /// [`fit::BIN_S`] with a sample, from a second before liftoff, than the fit has unknowns (11).
    /// A log with no liftoff read stands its first sample for liftoff, so that alone doesn't
    /// refuse it.
    /// A log cut within 2 s of its liftoff can't hold 12, nor a later one logged from liftoff only.
    NothingToFit(Cut),
    /// The fit came back with what was stated: its residual more than [`fit::MISFIT_SHARE`] of the
    /// spread of the heights it read (`misfit_share`), or a flight it couldn't fly.
    NotFitted {
        /// The cut.
        cut: Cut,
        /// The fit's residual as a share of the heights' spread, where it came to one.
        misfit_share: Option<f64>,
    },
    /// The fitted flight reaches no apogee within [`APOGEE_HORIZON_S`], or can't be flown.
    NoApogee(Cut),
}

/// What the prediction reads of `log`, and the log it read: the log [`truncated`] at the cut
/// and `extra` samples of its track past it (none but in the test's probe).
fn read_to_cut(log: &FlightLog, extra: usize) -> Result<(Cut, Observations), Unpredicted> {
    let cut = try_cut(log).map_err(Unpredicted::NoCut)?;
    Ok((cut, read_at(log, cut, extra)?))
}

/// What a fit reads of `log` up to `cut` and `extra` samples of its track past it.
fn read_at(log: &FlightLog, cut: Cut, extra: usize) -> Result<Observations, Unpredicted> {
    let nothing = Unpredicted::NothingToFit(cut);
    let to_s = match extra {
        0 => cut.time_s,
        _ => {
            let (times, _) = readings::height_track(&in_order(log)).ok_or(nothing)?;
            *times.get(cut.index + extra).ok_or(nothing)?
        }
    };
    // On the log's own clock, the track the finder read, the cut is by position.
    let boost = if log.time_s.is_empty() {
        truncated(log, to_s)
    } else {
        truncated_at(log, cut.index + extra + 1, to_s)
    };
    let read = readings::read(&boost);
    let kind = HeightKind::of(read.source.ok_or(nothing)?);
    // The probe reads its extra sample into the fit, past the whole bins the prediction keeps to.
    fit::observations_until(&boost, &read, to_s.next_up(), kind, extra == 0).ok_or(nothing)
}

/// Apogee predicted from `log` cut after burnout: the boost fitted by [`fit::fit`], each
/// parameter held to what `stated` gives for the boost's observations, then flown on by `forward`
/// to its apogee. The fit's own `converged` says whether it settled.
///
/// # Errors
///
/// [`Unpredicted`]: why there is no prediction, where the log has no cut, the boost says nothing
/// to fit, the fit keeps to what was stated, or the fitted flight doesn't reach an apogee within
/// [`APOGEE_HORIZON_S`].
pub fn predict(
    log: &FlightLog,
    stated: impl FnOnce(&Observations) -> Stated,
    noise: Noise,
    forward: &mut dyn Forward,
) -> Result<Prediction, Unpredicted> {
    predict_reading(log, 0, stated, noise, forward)
}

fn predict_reading(
    log: &FlightLog,
    extra: usize,
    stated: impl FnOnce(&Observations) -> Stated,
    noise: Noise,
    forward: &mut dyn Forward,
) -> Result<Prediction, Unpredicted> {
    let (cut, observed) = read_to_cut(log, extra)?;
    predict_from(cut, &observed, stated, noise, forward)
}

/// The prediction from `observed`, what was read of a log up to `cut`.
fn predict_from(
    cut: Cut,
    observed: &Observations,
    stated: impl FnOnce(&Observations) -> Stated,
    noise: Noise,
    forward: &mut dyn Forward,
) -> Result<Prediction, Unpredicted> {
    let fit = fit::fit(Some(observed), &stated(observed), noise, forward);
    if !fit.fitted {
        return Err(Unpredicted::NotFitted {
            cut,
            misfit_share: fit.misfit_share,
        });
    }
    let no_apogee = Unpredicted::NoApogee(cut);
    let flown = forward
        .fly(&fit.parameters, APOGEE_HORIZON_S)
        .map_err(|_| no_apogee)?;
    let (apogee_s, apogee_above_pad_m) = flown.top().ok_or(no_apogee)?;
    let apogee_reading_m = flown.top_reading_m(observed.kind).ok_or(no_apogee)?;
    Ok(Prediction {
        cut,
        fit,
        apogee_s,
        apogee_above_pad_m,
        apogee_reading_m,
    })
}

/// The exact sign-flip interval on the center of `differences`, at a coverage of at least
/// `level`: the paired difference of two methods' errors on the same flights, where a bootstrap
/// undercovers on a few ([ADR-257][adr-257] §3).
///
/// The sign-flip test of a center `μ` takes the `2ⁿ` ways of flipping the signs of `dᵢ − μ` as
/// equally likely, as they are when each difference is drawn from a distribution symmetric about
/// `μ` and independent. Inverted, it gives Hartigan's interval (J. A. Hartigan, "Using subsample values as typical
/// values", *J. Am. Stat. Assoc.* 64, 1969, pp. 1303–1317, Theorem 1): the means of the `2ⁿ − 1`
/// non-empty subsets of the differences cut the line into `2ⁿ` intervals, each holding the
/// center with probability `2⁻ⁿ`. From the `k`-th smallest subset mean to the `k`-th largest
/// holds it with probability `1 − 2k/2ⁿ`, for independent differences each symmetric about it, so
/// `k` is the largest whole number with
/// `2k/2ⁿ ≤ 1 − level`. Where `k` is 0, no pattern of signs is rare enough to reject anything:
/// the interval is the whole line, `(−∞, ∞)`, as it is at 95% for 5 flights or fewer.
///
/// Returns `None` for no differences, more than 20 (a million subsets), a level not inside 0 to
/// 1, or a difference that isn't a number.
///
/// [adr-257]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0257-the-2026-10-13-review-calibrated-intervals-and-the-post-flight-comparison.md
#[must_use]
pub fn sign_flip_interval(differences: &[f64], level: f64) -> Option<(f64, f64)> {
    let n = differences.len();
    if n == 0
        || n > 20
        || !(level > 0.0 && level < 1.0)
        || differences.iter().any(|d| !d.is_finite())
    {
        return None;
    }
    let patterns = 1_u32 << n;
    // The largest k with 2k ≤ (1 − level)·2ⁿ.
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a count below 2^20, rounded down from a positive product"
    )]
    let k = ((1.0 - level) * f64::from(patterns) / 2.0).floor() as usize;
    if k == 0 {
        return Some((f64::NEG_INFINITY, f64::INFINITY));
    }
    let mut means: Vec<f64> = (1..patterns)
        .map(|subset| {
            let (sum, count) = differences
                .iter()
                .enumerate()
                .filter(|(i, _)| subset & (1 << i) != 0)
                .fold((0.0, 0_u32), |(sum, count), (_, d)| (sum + d, count + 1));
            sum / f64::from(count)
        })
        .collect();
    means.sort_by(f64::total_cmp);
    Some((means[k - 1], means[means.len() - k]))
}

/// The paired bootstrap's percentile interval on the mean of `differences`, at `level`: the
/// paired difference of two methods' errors on the same flights, resampled by flight, as
/// [ADR-257][adr-257] §3 asks for the private collection's flights.
///
/// Each of `resamples` resamples draws `n` of the `n` differences with replacement, each index
/// equally likely, from a xoshiro256++ stream seeded with `seed` (`hpr_core::random`), and takes
/// their mean. The interval runs from the resample means' `(1 − level)/2` quantile to their
/// `(1 + level)/2` quantile, each the smallest mean at or below which that share of the means
/// lies (B. Efron and R. J. Tibshirani, *An Introduction to the Bootstrap*, Chapman & Hall,
/// 1993, §13.3, the percentile interval). Pairing keeps each flight's two errors together, so what
/// the flights share cancels in the difference.
///
/// It is approximate: on a few flights it can cover less than `level` (Efron and Tibshirani,
/// §13.5), which is why the public flights' report, on 7 flights at most, gives
/// [`sign_flip_interval`] instead. Same differences, level, count and seed, same interval, bit for
/// bit.
///
/// It keeps every resample's mean, 8 bytes each: 10,000 resamples take 80 kB. On `n` flights a
/// resample of one flight `n` times comes `(1/n)ⁿ` of the time; where that is at least
/// `(1 − level)/2` (3 flights or fewer at 95%) both ends are the smallest and largest difference,
/// and the interval is only their range.
///
/// Returns `None` for no differences, no resamples, a level not inside 0 to 1, a difference that
/// isn't finite, or an interval end that isn't finite (a mean overflowing in more than the
/// tail's share of the resamples).
///
/// [adr-257]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0257-the-2026-10-13-review-calibrated-intervals-and-the-post-flight-comparison.md
#[must_use]
pub fn paired_bootstrap_interval(
    differences: &[f64],
    level: f64,
    resamples: u32,
    seed: u64,
) -> Option<(f64, f64)> {
    let n = differences.len();
    if n == 0
        || resamples == 0
        || !(level > 0.0 && level < 1.0)
        || differences.iter().any(|d| !d.is_finite())
    {
        return None;
    }
    let count = u64::try_from(n).ok()?;
    // A draw below the largest multiple of n that fits is kept, so each index is exactly as
    // likely as every other; the rest are drawn again.
    let zone = u64::MAX - u64::MAX % count;
    let mut rng = hpr_core::random::SeededRng::seed_from_u64(seed);
    #[expect(
        clippy::cast_precision_loss,
        reason = "a count of flights, far below 2^53"
    )]
    let size = n as f64;
    let mut means: Vec<f64> = (0..resamples)
        .map(|_| {
            let mut sum = 0.0;
            for _ in 0..n {
                let index = loop {
                    let draw = rng.next_u64();
                    if draw < zone {
                        break draw % count;
                    }
                };
                // The index is below n, a usize.
                sum += differences[usize::try_from(index).unwrap_or(0)];
            }
            sum / size
        })
        .collect();
    means.sort_by(f64::total_cmp);
    let tail = (1.0 - level) / 2.0;
    let at = |share: f64| means[percentile_rank(share, resamples) - 1];
    let (low, high) = (at(tail), at(1.0 - tail));
    (low.is_finite() && high.is_finite()).then_some((low, high))
}

/// The 1-based rank in `resamples` sorted values of the `share` quantile: the smallest `r` with
/// `r ≥ share · resamples`, at least 1 and at most `resamples`. A product within `1e-9 ·
/// resamples` of a whole number counts as that number, so `(1 − 0.95)/2` of 10,000 is rank 250,
/// not 251.
fn percentile_rank(share: f64, resamples: u32) -> usize {
    let total = f64::from(resamples);
    let product = share * total;
    let rounded = product.round();
    let rank = if (product - rounded).abs() <= 1e-9 * total {
        rounded
    } else {
        product.ceil()
    };
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a rank clamped to 1..=resamples, below 2^32"
    )]
    let rank = rank.clamp(1.0, total) as usize;
    rank
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;
    use crate::synthetic::designs::DesignFiles;
    use crate::synthetic::fits::{Flown, stated_for, weighed_factor};
    use crate::synthetic::logger::{self, LoggerDraw, Profile};
    use crate::synthetic::{Flight, Flyer, Set};

    /// Every rule but the one that moves a low run on the pad back to it ([#2004][i2004]).
    ///
    /// [i2004]: https://github.com/nrdptel/fusionspace-eridanus/issues/2004
    const LOW_RUNS_KEPT: Rules = Rules {
        raise_low_runs: false,
        ..Rules::ALL
    };

    /// A draw far from anything a flight logs, in any column's unit: ±2,500.
    fn draws() -> impl FnMut() -> f64 {
        draws_from(0)
    }

    /// [`draws`] from another seed: `seed` 0 gives [`draws`]' own.
    fn draws_from(seed: u64) -> impl FnMut() -> f64 {
        let mut state: u64 = 0x9E37_79B9_7F4A_7C15 ^ seed;
        move || {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            #[expect(clippy::cast_precision_loss, reason = "a draw's top bits, to a float")]
            let unit = (state >> 11) as f64 / (1_u64 << 53) as f64;
            5_000.0 * (unit - 0.5)
        }
    }

    /// `log` with every value after `cut_s` replaced by a draw, or with `nudge` moved by a
    /// thousandth of one (±2.5 in its unit); with `clocks`, each clock's later times noise too.
    /// On the log's own clock, cut by position, they fall around the cut, the first a millisecond
    /// before it. A channel on a clock of its own is cut by its times, so its first
    /// later time repeats the one before it, out of order, and the rest fall after the cut.
    fn noisy_after(log: &FlightLog, cut_s: f64, clocks: bool, nudge: bool) -> FlightLog {
        let mut draw = draws();
        let value = |v: f64, draw: f64| if nudge { v + draw / 1_000.0 } else { draw };
        let mut noisy = log.clone();
        let later = |times: &[f64]| times.iter().position(|&t| t > cut_s);
        let own = log.time_s.clone();
        for column in [
            Some(&mut noisy.altitude_m),
            noisy.vertical_speed_m_s.as_mut(),
            noisy.temperature_k.as_mut(),
            noisy.battery_v.as_mut(),
        ]
        .into_iter()
        .flatten()
        {
            for (t, v) in own.iter().zip(column.iter_mut()) {
                if *t > cut_s {
                    *v = value(*v, draw());
                }
            }
        }
        if clocks && let Some(first) = later(&own) {
            for t in &mut noisy.time_s[first..] {
                *t = cut_s + draw() / 1_000.0;
            }
            noisy.time_s[first] = cut_s - 1e-3;
        }
        for channel in &mut noisy.channels {
            let Some(first) = later(&channel.time_s) else {
                continue;
            };
            for v in &mut channel.values[first..] {
                *v = value(*v, draw());
            }
            if clocks {
                for t in &mut channel.time_s[first..] {
                    *t = cut_s + 1e-3 + draw().abs() / 1_000.0;
                }
                if first > 0 {
                    channel.time_s[first] = channel.time_s[first - 1];
                }
            }
        }
        noisy
    }

    /// `log` without its own clock's columns, as a log of channels alone; `None` if it has no
    /// pressure channel to keep its track.
    fn channels_only(log: &FlightLog) -> Option<FlightLog> {
        log.channels_of(hpr_flightdata::log::Quantity::Pressure)
            .next()?;
        let mut only = log.clone();
        only.time_s.clear();
        only.altitude_m.clear();
        only.vertical_speed_m_s = None;
        only.temperature_k = None;
        only.battery_v = None;
        Some(only)
    }

    /// The log of set A's `flight` written again to hold all the time its logger ran on the pad, 2 to
    /// 10 s, on the same clock with the same noise. For a test that needs the pad: most families'
    /// files start within a second of liftoff, before or after it ([`LoggerDraw::kept_s`]).
    fn holding_its_pad(flight: &Flight) -> FlightLog {
        let draw = LoggerDraw {
            kept_s: Some(flight.draw.logger.pad_s),
            ..flight.draw.logger
        };
        logger::log(&draw, &flight.truth, Set::A.seed(), flight.draw.index)
            .expect("the flight's logger writes its log again")
    }

    /// The first of set A's first 60 flights with a cut that `pick` takes, as it takes it.
    fn first_cut(flyer: &mut Flyer, pick: impl Fn(Flight) -> Option<Flight>) -> (u64, Flight) {
        (0..60)
            .find_map(|k| {
                let flight = pick(flyer.flight(Set::A, k).ok()?)?;
                find_cut(&flight.log).map(|_| (k, flight))
            })
            .expect("one of set A's first 60 flights of each kind has a cut")
    }

    /// Apogee predicted from a synthetic flight's log cut after burnout stays bit-identical
    /// when every later value and time is noise; a probe that lets the prediction read a whole bin
    /// past the cut, the values noise but the times kept, doesn't. Run on three of set A's flights:
    /// the first with a cut; the first with a cut whose logger, like a TeleMetrum, writes channels
    /// besides the track (pressure, an accelerometer and a GNSS receiver's fixes); and the first
    /// with a pressure channel and a cut, its own clock's columns taken out so that the channel's
    /// clock is the track's. The last two hold all their pad: the receiver's track is measured from
    /// its fixes there, and a pressure alone has only its samples there to place the pad by. The
    /// finder decides from the samples up to the cut: on the log cut
    /// there it finds the same cut, and on the log cut one sample sooner none.
    #[test]
    fn the_prediction_from_the_boost_reads_nothing_past_its_cut() {
        let files = DesignFiles::committed();
        let mut flyer = Flyer::new(DesignFiles::committed());
        let mut tables = BTreeMap::new();
        let logs = [
            first_cut(&mut flyer, Some),
            first_cut(&mut flyer, |mut flight| {
                if flight.draw.logger.profile != Profile::Altos {
                    return None;
                }
                flight.log = holding_its_pad(&flight);
                Some(flight)
            }),
            first_cut(&mut flyer, |mut flight| {
                flight.log = channels_only(&holding_its_pad(&flight))?;
                Some(flight)
            }),
        ];
        assert!(logs[1].1.log.channels.len() >= 3, "the TeleMetrum-like log");
        for (index, flight) in logs {
            let weighed = weighed_factor(Set::A, index);
            let mut predicted = |log: &FlightLog, extra: usize| {
                let mut forward = Flown::new(&flight.draw, &files, weighed, &mut tables);
                predict_reading(
                    log,
                    extra,
                    |observed| stated_for(Some(observed)),
                    Noise::FromResiduals,
                    &mut forward,
                )
            };
            let clean = predicted(&flight.log, 0).expect("the flight's boost predicts an apogee");
            let cut = clean.cut;
            let read = readings::read(&flight.log);
            let apogee_s = match &read.apogee {
                readings::Reading::Read(apogee) => apogee.time_s,
                readings::Reading::Withheld(_) => panic!("the synthetic log reads its apogee"),
            };
            assert!(cut.time_s < apogee_s, "flight {index}: {cut:?}");
            assert_eq!(find_cut(&truncated(&flight.log, cut.time_s)), Some(cut));
            let (times, _) = readings::height_track(&in_order(&flight.log)).expect("a track");
            let sooner = times[..cut.index]
                .iter()
                .rev()
                .copied()
                .find(|t| t.is_finite())
                .expect("samples before the cut");
            assert_eq!(find_cut(&truncated(&flight.log, sooner)), None);
            let noisy_log = noisy_after(&flight.log, cut.time_s, true, false);
            assert_ne!(noisy_log, flight.log);
            let noisy = predicted(&noisy_log, 0).expect("the noisy log predicts as well");
            assert_eq!(noisy.cut, cut, "flight {index}");
            assert_eq!(
                noisy.apogee_above_pad_m.to_bits(),
                clean.apogee_above_pad_m.to_bits(),
                "flight {index}"
            );
            assert_eq!(noisy.apogee_s.to_bits(), clean.apogee_s.to_bits());
            assert_eq!(
                noisy.apogee_reading_m.to_bits(),
                clean.apogee_reading_m.to_bits()
            );
            assert_eq!(
                noisy.fit.parameters.to_array().map(f64::to_bits),
                clean.fit.parameters.to_array().map(f64::to_bits)
            );
            // The probe: the track's samples up to two bins past the cut, so that a whole bin is
            // read; with the values moved by noise of ±2.5 in each unit, the prediction sees it.
            let bin = times[cut.index + 1..]
                .iter()
                .take_while(|&&t| t <= cut.time_s + 2.0 * fit::BIN_S)
                .count();
            let values_noisy = noisy_after(&flight.log, cut.time_s, false, true);
            let probed = (
                predicted(&flight.log, bin).expect("the probe predicts"),
                predicted(&values_noisy, bin).expect("the probe predicts on noise"),
            );
            assert_ne!(
                probed.0.apogee_above_pad_m.to_bits(),
                probed.1.apogee_above_pad_m.to_bits(),
                "flight {index}: the probe must see the noise"
            );
        }
    }

    /// Over set A's first 200 synthetic flights: no GNSS tracker's log is cut, nor any whose fitted
    /// speed reaches the transonic speed; every other flight whose true top vertical speed stays
    /// 10% below that speed is cut (the fitted speed can read above the true one by its noise and
    /// the port's error). Every cut falls after the true peak of the vertical speed and after
    /// burnout, before apogee, and within 2.83 s of burnout: the time the largest fall the cut
    /// needs takes under gravity alone, plus a window. Each cut found on a log with one bad sample
    /// put in, or two or three side by side, passes the same checks: 100 m or 15 m up halfway
    /// through the burn, 30 m down at four fifths of it, 12 m up on the pad, or 15 m down at the
    /// first. The last two, and the steps below, go in the flight's log written with all its pad, as
    /// most files start too near liftoff to hold one; that log's own cut passes the checks too.
    /// A cut the bad samples lose is refused for its speed. A GNSS log is refused as one, and
    /// any other uncut log for its speed. Measured, not asserted: 52 cut,
    /// 1.09 s to 2.30 s after burnout; 43 GNSS logs and 105 fast ones refused (the slowest of those
    /// at 221.3 m/s on the forces before ADR-490). Of the 785 spiked logs of each run's length, 260 of flights that are cut: one
    /// bad sample made or lost no cut and moved 6 by 0.70 s at most; two side by side, 9 by 0.10 s
    /// at most, one lost; three side by side moved 22 by 1.35 s at most and lost 41, their
    /// speed read past the transonic one (100 m up halfway through the burn, or 30 m down at four
    /// fifths). Measured once on the earlier rule, before a cut had to stand above the pad by
    /// [`LIFTOFF_RISE_M`]: three 12 m up on the pad gave 33 cuts before the speed's peak, 32 of them
    /// before ignition, 2.37 s to 7.85 s before burnout. A step halfway through the pad that stays,
    /// of 8, 12, 30, 60 or 100 m, is cut as the flight is or refused for its speed. Measured, not
    /// asserted: 52 cut and 105 refused for each step to 60 m, all 157 refused at 100 m; steps of 12
    /// to 60 m cut 142 before the peak before [`STILL_M_S`] ([#1362][i1362], measured once).
    ///
    /// Set B's first 200, run once before the [`HOLD_S`] rule, not in the test: 57 cut, 0.35 s to
    /// 1.55 s after burnout, 34 GNSS and 109 fast refused.
    ///
    /// [i1362]: https://github.com/nrdptel/fusionspace-eridanus/issues/1362
    #[test]
    fn the_cut_falls_just_after_the_true_burnout() {
        let latest_s = (DROP_SHARE * readings::TRANSONIC_SPEED_M_S).max(DROP_FLOOR_M_S)
            / hpr_core::gravity::STANDARD_GRAVITY_MPS2
            + SPEED_WINDOW_S;
        let mut flyer = Flyer::new(DesignFiles::committed());
        let (mut cut_count, mut on_pad_count) = (0_usize, 0_usize);
        let (mut early, mut late) = (f64::INFINITY, 0.0_f64);
        #[derive(Default)]
        struct Spiked {
            logs: usize,
            moved: usize,
            made: usize,
            lost: usize,
            moved_most_s: f64,
        }
        let mut runs: [Spiked; 3] = Default::default();
        const STEPS_M: [f64; 5] = [8.0, 12.0, 30.0, 60.0, 100.0];
        // Of each step's logs, those cut and those refused as transonic.
        let mut steps = [(0_usize, 0_usize); STEPS_M.len()];
        for k in 0..200 {
            let flight = flyer.flight(Set::A, k).expect("set A's flights fly");
            let cut = find_cut(&flight.log);
            if flight.draw.logger.profile == Profile::GnssTracker {
                assert_eq!(try_cut(&flight.log), Err(NoCut::Gnss), "flight {k}");
                continue;
            }
            let peak = flight
                .truth
                .samples
                .iter()
                .max_by(|a, b| a.vertical_speed_m_s.total_cmp(&b.vertical_speed_m_s))
                .expect("the truth has samples");
            let pad_s = flight.draw.logger.pad_s;
            let events = &flight.truth.events;
            let check = |cut: &Cut, what: &str| {
                let after_burnout_s = cut.time_s - (pad_s + events.burnout_s);
                assert!(
                    cut.time_s > pad_s + peak.time_s,
                    "flight {k}{what}: cut before the speed's peak"
                );
                assert!(
                    after_burnout_s > 0.0 && after_burnout_s <= latest_s,
                    "flight {k}{what}: cut {after_burnout_s} s after burnout"
                );
                assert!(
                    cut.time_s < pad_s + events.apogee_s,
                    "flight {k}{what}: cut at or past apogee"
                );
                assert!(cut.top_speed_m_s < readings::TRANSONIC_SPEED_M_S);
                assert!(
                    cut.top_speed_s > pad_s,
                    "flight {k}{what}: top speed read before ignition"
                );
            };
            match &cut {
                Some(cut) => {
                    cut_count += 1;
                    let after = cut.time_s - (pad_s + events.burnout_s);
                    early = early.min(after);
                    late = late.max(after);
                    check(cut, "");
                }
                None => {
                    assert!(
                        peak.vertical_speed_m_s >= 0.9 * readings::TRANSONIC_SPEED_M_S,
                        "flight {k}, its top {} m/s, has no cut",
                        peak.vertical_speed_m_s
                    );
                    assert!(
                        matches!(try_cut(&flight.log), Err(NoCut::Transonic { speed_m_s, .. })
                            if speed_m_s >= readings::TRANSONIC_SPEED_M_S),
                        "flight {k}: refused, but not for its speed"
                    );
                }
            }
            let on_pad = holding_its_pad(&flight);
            let on_pad_cut = find_cut(&on_pad);
            if let Some(cut) = &on_pad_cut {
                on_pad_count += 1;
                check(cut, " with all its pad");
            }
            let burn_s = pad_s + events.burnout_s;
            let half_burn_s = pad_s + 0.5 * events.burnout_s;
            for (log, clean, at_s, by_m) in [
                (&flight.log, &cut, half_burn_s, 100.0),
                (&flight.log, &cut, half_burn_s, 15.0),
                (&flight.log, &cut, pad_s + 0.8 * events.burnout_s, -30.0),
                (&on_pad, &on_pad_cut, 0.5 * pad_s, 12.0),
                (&on_pad, &on_pad_cut, f64::NEG_INFINITY, -15.0),
            ] {
                let Some(i) = log.time_s.iter().position(|&t| t >= at_s) else {
                    continue;
                };
                for run in 1..=3 {
                    let mut spiked = log.clone();
                    let Some(bad) = spiked.altitude_m.get_mut(i..i + run) else {
                        continue;
                    };
                    for h in bad {
                        *h += by_m;
                    }
                    let what = format!(" with {by_m} m on {run} at {at_s} s (burnout {burn_s} s)");
                    let spiked_found = find_cut(&spiked);
                    if let Some(spiked_cut) = &spiked_found {
                        check(spiked_cut, &what);
                    }
                    let tally = &mut runs[run - 1];
                    tally.logs += 1;
                    match (clean, &spiked_found) {
                        (Some(a), Some(b)) if a.time_s != b.time_s => {
                            tally.moved += 1;
                            tally.moved_most_s =
                                tally.moved_most_s.max((a.time_s - b.time_s).abs());
                        }
                        (Some(_), None) => {
                            assert!(
                                matches!(try_cut(&spiked), Err(NoCut::Transonic { .. })),
                                "flight {k}{what}: cut lost, but not for its speed"
                            );
                            tally.lost += 1;
                        }
                        (None, Some(_)) => tally.made += 1,
                        _ => {}
                    }
                }
            }
            // A step halfway through the pad that stays, every later sample raised.
            for (j, by_m) in STEPS_M.into_iter().enumerate() {
                let mut stepped = on_pad.clone();
                for (t, h) in stepped.time_s.iter().zip(&mut stepped.altitude_m) {
                    if *t >= 0.5 * pad_s {
                        *h += by_m;
                    }
                }
                let what = format!(" with a {by_m} m step from {} s", 0.5 * pad_s);
                match try_cut(&stepped) {
                    Ok(stepped_cut) => {
                        check(&stepped_cut, &what);
                        assert_eq!(
                            on_pad_cut.map(|c| c.index),
                            Some(stepped_cut.index),
                            "flight {k}{what}: not cut where its log is without the step"
                        );
                        steps[j].0 += 1;
                    }
                    Err(NoCut::Transonic { .. }) => steps[j].1 += 1,
                    Err(why) => panic!("flight {k}{what}: refused, {why:?}"),
                }
            }
        }
        println!(
            "set A: {cut_count} cut, {early:.2} s to {late:.2} s after burnout; {on_pad_count} cut \
             with all their pad"
        );
        for (run, tally) in runs.iter().enumerate() {
            println!(
                "{} bad side by side: of {} spiked logs {} moved, by {:.3} s at most, {} made, {} lost",
                run + 1,
                tally.logs,
                tally.moved,
                tally.moved_most_s,
                tally.made,
                tally.lost
            );
        }
        for (by_m, (cut, refused)) in STEPS_M.iter().zip(steps) {
            println!(
                "a {by_m} m step on the pad that stays: {cut} cut, {refused} refused as transonic"
            );
        }
        assert!(cut_count >= 51, "{cut_count} cut");
        assert!(on_pad_count >= 51, "{on_pad_count} cut with all their pad");
    }

    /// A barometer's log every 0.05 s, on the pad until 3.0 s with 0.3 m of noise on every
    /// sample (uniform, its standard deviation 0.3 m), then a climb at net acceleration `climb`
    /// of the time since ignition until `burn_s` after it, then a coast in gravity alone; with
    /// `bad_m` added to the three samples from 1.5 s on, or to every sample from 1.5 s on when
    /// `stays`. Built to [#1362][i1362]'s account of its hand-built logs.
    ///
    /// [i1362]: https://github.com/nrdptel/fusionspace-eridanus/issues/1362
    fn pad_spiked_log(
        climb: &dyn Fn(f64) -> f64,
        burn_s: f64,
        bad_m: f64,
        stays: bool,
    ) -> FlightLog {
        pad_spiked_log_at(climb, burn_s, bad_m, stays, 1.5)
    }

    /// [`pad_spiked_log`] with its bad samples from `at_s` on.
    fn pad_spiked_log_at(
        climb: &dyn Fn(f64) -> f64,
        burn_s: f64,
        bad_m: f64,
        stays: bool,
        at_s: f64,
    ) -> FlightLog {
        pad_bad_log(climb, burn_s, bad_m, stays, at_s, 3, 0.05)
    }

    /// [`pad_spiked_log_at`] sampled every `step_s` over the same 25 s, with `run` bad samples
    /// side by side from `at_s` (or every sample from `at_s` on when `stays`).
    fn pad_bad_log(
        climb: &dyn Fn(f64) -> f64,
        burn_s: f64,
        bad_m: f64,
        stays: bool,
        at_s: f64,
        run: u32,
        step_s: f64,
    ) -> FlightLog {
        pad_bad_log_seeded(climb, burn_s, bad_m, stays, at_s, run, step_s, 0, 0.0)
    }

    /// A run of readings 20 m low beside ignition is still moved after an earlier step down that
    /// stays on the pad, 15 m a second into the log or from a start 30 m high: the cut is the clean
    /// log's. Held to the step as one long run, the low readings were left where they were, and the
    /// jump back read as a climb: the cut came early.
    #[test]
    fn a_low_run_after_a_step_down_on_the_pad_is_still_moved() {
        let climb = |_tau: f64| 640.0;
        let clean = try_cut(&pad_bad_log(&climb, 0.125, 0.0, false, 0.0, 0, 0.05))
            .expect("the clean log is cut");
        for (high_m, until_s) in [(15.0, 1.0), (30.0, 0.6)] {
            let mut log = pad_bad_log(&climb, 0.125, -20.0, false, 2.8, 4, 0.05);
            for (t, h) in log.time_s.iter().zip(&mut log.altitude_m) {
                if *t < until_s - 1e-9 {
                    *h += high_m;
                }
            }
            let cut = try_cut(&log);
            assert!(
                cut.as_ref().is_ok_and(|cut| cut.index == clean.index),
                "{high_m} m: {cut:?}, clean {clean:?}"
            );
        }
    }

    /// A run of low readings that deepens is moved back whole. After half a second at 20 m low the
    /// line stands still there, and a reading 15 m lower begins a run under that level. The next
    /// reading is back on the pad, not on that level, so the outer run ends too, and both are the
    /// barometer's.
    #[test]
    fn a_low_run_that_deepens_is_moved_back_to_the_first_pad() {
        let climb = |_tau: f64| 640.0;
        let clean = try_cut(&pad_bad_log(&climb, 0.125, 0.0, false, 0.0, 0, 0.05))
            .expect("the clean log is cut");
        let mut log = pad_bad_log(&climb, 0.125, -20.0, false, 2.5, 10, 0.05);
        let low = |heights: &[f64]| heights.iter().filter(|h| **h < -10.0).count();
        assert_eq!(low(&log.altitude_m), 10);
        let last = log.altitude_m.iter().rposition(|h| *h < -10.0).unwrap();
        log.altitude_m[last] -= 15.0;
        let cut = try_cut(&log);
        assert!(
            cut.as_ref().is_ok_and(|cut| cut.index == clean.index),
            "{cut:?}, clean {clean:?}"
        );
    }

    /// The runs' own rule, by hand. A step down of 15 m that stays, then a dip under it, comes back
    /// to the step's level: the dip was bad and the step's run goes on. A dip that comes back to the
    /// first pad ends both, and the outer one is bad. A climb through either ends them, and neither
    /// is.
    #[test]
    fn a_low_run_inside_another_ends_on_its_own_pad_or_the_outer_ones() {
        let read = |heights: &[(f64, f64)]| {
            let mut runs = LowRuns::default();
            let mut bad = Vec::new();
            for (i, &(still, h)) in heights.iter().enumerate() {
                let run = runs.read(Some(still), i as f64, h);
                bad.push(run.map(|run| (run.pad_m, run.from_s)));
            }
            (bad, runs.0.len())
        };
        let step = [(0.0, -15.0), (0.0, -15.0), (-15.0, -35.0)];
        let then = |rest: &[(f64, f64)]| read(&[&step[..], rest].concat());
        assert_eq!(
            then(&[(-15.0, -15.0)]),
            (vec![None, None, None, Some((-15.0, 2.0))], 1)
        );
        assert_eq!(
            then(&[(-15.0, 0.0)]),
            (vec![None, None, None, Some((0.0, 0.0))], 0)
        );
        assert_eq!(
            then(&[(-15.0, -30.0), (-15.0, -20.0), (-15.0, -8.0)]),
            (vec![None; 6], 0)
        );
        // A dip that had begun to climb doesn't jump back to the first pad; the step's own run,
        // once the dip has ended on its level, does.
        assert_eq!(then(&[(-15.0, -30.0), (-15.0, 0.0)]), (vec![None; 5], 0));
        assert_eq!(
            then(&[(-15.0, -15.0), (-15.0, 0.0)]),
            (
                vec![None, None, None, Some((-15.0, 2.0)), Some((0.0, 0.0))],
                0
            )
        );
        // The outer run goes on through a climb's first readings and keeps the lowest of them, so
        // the rise shows that the next, near the first pad, isn't a jump back to it.
        assert_eq!(
            then(&[(-15.0, -30.0), (-15.0, -13.0), (-15.0, -1.0)]),
            (vec![None; 6], 0)
        );
    }

    /// Two steps down that stay, the second just before a hard climb, are not a low run: the climb
    /// ends the inner one off its own pad, and passes the first pad's height at the sample after.
    /// Each log is cut where the walk without the rule cuts it.
    #[test]
    fn two_steps_down_before_a_hard_climb_are_not_taken_for_a_low_run() {
        let mut logs = 0;
        for step_s in [0.1, 0.07] {
            for climb_m_s2 in [400.0, 480.0, 560.0, 640.0] {
                for top_m_s in [80.0, 120.0, 200.0] {
                    let burn_s = top_m_s / climb_m_s2;
                    let climb = |_tau: f64| climb_m_s2;
                    for second_s in [2.75, 2.85, 2.95] {
                        for (first_m, second_m) in [
                            (11.0, 10.5),
                            (11.0, 18.0),
                            (12.0, 14.0),
                            (14.0, 11.0),
                            (16.0, 12.0),
                        ] {
                            for seed in 0..2_u64 {
                                let mut log = pad_bad_log_seeded(
                                    &climb, burn_s, -first_m, true, 1.5, 0, step_s, seed, 0.0,
                                );
                                for (t, h) in log.time_s.iter().zip(&mut log.altitude_m) {
                                    if *t >= second_s - 1e-9 {
                                        *h -= second_m;
                                    }
                                }
                                logs += 1;
                                assert_eq!(
                                    try_cut(&log),
                                    walk(&log, HOLD_S, LOW_RUNS_KEPT, &mut |_, _, _| {}),
                                    "{climb_m_s2} m/s² to {top_m_s} m/s every {step_s} s, draw \
                                     {seed}, {first_m} m down, then {second_m} m from {second_s} s"
                                );
                            }
                        }
                    }
                }
            }
        }
        assert_eq!(logs, 720);
    }

    /// [`pad_bad_log`] with its noise drawn from `seed` ([`draws_from`]), on a climb that loses
    /// `drag_per_m v²` to drag, 1/m.
    #[expect(
        clippy::too_many_arguments,
        reason = "a test's log, each argument one of its settings"
    )]
    fn pad_bad_log_seeded(
        climb: &dyn Fn(f64) -> f64,
        burn_s: f64,
        bad_m: f64,
        stays: bool,
        at_s: f64,
        run: u32,
        step_s: f64,
        seed: u64,
        drag_per_m: f64,
    ) -> FlightLog {
        const SUBSTEPS: u32 = 50;
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a small positive count: 25 s over 0.01 s is 2,500"
        )]
        let samples = (25.0 / step_s).round() as u32;
        let g = hpr_core::gravity::STANDARD_GRAVITY_MPS2;
        let mut draw = draws_from(seed);
        let (mut v, mut h) = (0.0_f64, 0.0_f64);
        let mut time_s = Vec::new();
        let mut altitude_m = Vec::new();
        for i in 0..samples {
            let t = f64::from(i) * step_s;
            if i > 0 {
                // The climb by the midpoint rule in small steps: a millimeter's error at most.
                let dt = step_s / f64::from(SUBSTEPS);
                for j in 0..SUBSTEPS {
                    let tau = t - step_s + (f64::from(j) + 0.5) * dt - 3.0;
                    let a = if tau <= 0.0 {
                        0.0
                    } else {
                        let push = if tau < burn_s { climb(tau) } else { -g };
                        push - drag_per_m * v * v.abs()
                    };
                    h += v * dt + 0.5 * a * dt * dt;
                    v += a * dt;
                }
                h = h.max(0.0);
            }
            // A draw is uniform over ±2,500: scaled to ±0.3·√3 m, its deviation is 0.3 m.
            let noise = draw() / 2_500.0 * 0.3 * 3.0_f64.sqrt();
            let bad = if (at_s - 1e-9..at_s + f64::from(run) * step_s - 1e-9).contains(&t)
                || (stays && t >= at_s - 1e-9)
            {
                bad_m
            } else {
                0.0
            };
            time_s.push(t);
            altitude_m.push(h + noise + bad);
        }
        FlightLog {
            format: hpr_flightdata::log::LogFormat::GenericTable,
            logger: "a test's".to_owned(),
            serial_number: None,
            firmware: None,
            flight_number: None,
            stated: hpr_flightdata::log::Stated::default(),
            time_s,
            altitude_m,
            vertical_speed_m_s: None,
            temperature_k: None,
            battery_v: None,
            channels: Vec::new(),
            events: Vec::new(),
            notes: Vec::new(),
        }
    }

    /// [#1362][i1362]'s logs: three bad samples side by side on the pad, faster than the flight's
    /// own top speed, don't stay its top, and a 15 m step on the pad that stays doesn't cut the
    /// flight early. Ignition is at 3.0 s. A 2.0 s burn at 40 m/s² to 80 m/s with 45 m on the
    /// pad, a 1.25 s burn to 50 m/s with 30 m, and a long tail-off, its thrust falling through the
    /// weight 4.95 s into a 6.0 s burn and to nothing at its end, with 100 m; then the first flight with 15 m from 1.5 s on.
    /// Each is cut where its clean log is: the cut after its true peak and its burnout, its top speed
    /// read after ignition. Before [`STILL_M_S`] the spiked three were cut at 5.90, 5.05 and 8.75 s
    /// (their clean logs at 7.25, 6.50 and 10.60 s), each top read at 1.6 s on the pad, the
    /// tail-off's cut before its burnout; the step was cut at 3.05 s, 0.05 s after ignition. Two
    /// harder climbs to 80 m/s, at 80 m/s² for 1 s and 160 m/s² for 0.5 s, each with 60 m on the
    /// pad, are cut the same way ([#1441][i1441]). The sweep then moves six spikes and two steps
    /// across the pad, starting from 1.50 s to 2.95 s, on all six flights: 1,440 logs, each cut
    /// where its clean log is, its top the clean log's, or refused as transonic (a count printed,
    /// not asserted).
    ///
    /// [i1441]: https://github.com/nrdptel/fusionspace-eridanus/issues/1441
    /// [i1362]: https://github.com/nrdptel/fusionspace-eridanus/issues/1362
    #[test]
    fn a_bad_sample_on_the_pad_is_not_the_top_speed() {
        let g = hpr_core::gravity::STANDARD_GRAVITY_MPS2;
        // The tail-off's net push falls in a line, through nothing at 4.95 s to the weight's pull
        // alone at its burnout, 6.0 s in.
        let tail_off = move |tau: f64| g / 1.05 * (4.95 - tau);
        let constant = |_tau: f64| 40.0;
        /// The net push, as a function of the time since ignition.
        type Climb<'a> = &'a dyn Fn(f64) -> f64;
        // (what, net push, burn, true peak's time, bad meters, a step that stays)
        let hard = |_tau: f64| 80.0;
        let harder = |_tau: f64| 160.0;
        let cases: [(&str, Climb, f64, f64, f64, bool); 6] = [
            ("80 m/s", &constant, 2.0, 5.0, 45.0, false),
            ("50 m/s", &constant, 1.25, 4.25, 30.0, false),
            ("the tail-off", &tail_off, 6.0, 7.95, 100.0, false),
            ("80 m/s, a step", &constant, 2.0, 5.0, 15.0, true),
            ("80 m/s² for 1 s", &hard, 1.0, 4.0, 60.0, false),
            ("160 m/s² for 0.5 s", &harder, 0.5, 3.5, 60.0, false),
        ];
        let found: Vec<_> = cases
            .iter()
            .map(|&(what, climb, burn_s, _, bad_m, stays)| {
                let clean = try_cut(&pad_spiked_log(climb, burn_s, 0.0, false));
                let spiked = try_cut(&pad_spiked_log(climb, burn_s, bad_m, stays));
                println!("{what}: clean {clean:?}, {bad_m} m on the pad: {spiked:?}");
                (clean, spiked)
            })
            .collect();
        for ((what, _, burn_s, peak_s, _, _), (clean, spiked)) in cases.into_iter().zip(found) {
            let clean = clean.unwrap_or_else(|why| panic!("{what}, clean: refused, {why:?}"));
            for (cut, which) in [(Ok(clean), "clean"), (spiked, "with the bad samples")] {
                let cut = cut.unwrap_or_else(|why| panic!("{what}, {which}: refused, {why:?}"));
                assert!(
                    cut.top_speed_s > 3.0,
                    "{what}, {which}: top read at {} s",
                    cut.top_speed_s
                );
                assert!(
                    cut.time_s > peak_s,
                    "{what}, {which}: cut at {} s",
                    cut.time_s
                );
                assert!(
                    cut.time_s > 3.0 + burn_s,
                    "{what}, {which}: cut at {} s",
                    cut.time_s
                );
                assert_eq!(
                    cut.index, clean.index,
                    "{what}, {which}: moved from the clean cut"
                );
            }
        }
        // The bad samples anywhere on the pad from 1.50 s to 2.95 s, ignition at 3.0 s: each log is
        // cut where its clean log is, after its true peak and burnout, its top read after ignition,
        // or refused as transonic (#1441 took the sweep past 2.75 s).
        let mut refused = 0_usize;
        let mut flown = 0_usize;
        const STARTS: u32 = 30;
        for (what, climb, burn_s, peak_s, _, _) in cases {
            let clean = try_cut(&pad_spiked_log(climb, burn_s, 0.0, false))
                .unwrap_or_else(|why| panic!("{what}, clean: refused, {why:?}"));
            // Six spikes, then two steps that stay.
            for (j, bad_m) in [-100.0, -60.0, -30.0, 30.0, 60.0, 100.0, 15.0, 60.0]
                .into_iter()
                .enumerate()
            {
                for start in 0..STARTS {
                    let at_s = 1.5 + 0.05 * f64::from(start);
                    let stays = j >= 6;
                    let log = pad_spiked_log_at(climb, burn_s, bad_m, stays, at_s);
                    flown += 1;
                    let which = format!("{what}, {bad_m} m from {at_s:.2} s (stays: {stays})");
                    match try_cut(&log) {
                        Ok(cut) => {
                            assert!(cut.top_speed_s > 3.0, "{which}: top at {}", cut.top_speed_s);
                            assert!(cut.time_s > peak_s, "{which}: cut at {} s", cut.time_s);
                            assert!(
                                cut.time_s > 3.0 + burn_s,
                                "{which}: cut at {} s",
                                cut.time_s
                            );
                            assert_eq!(cut.index, clean.index, "{which}: moved from the clean cut");
                            // The clean log's top, its speed to rounding: a step moves every later
                            // height alike.
                            assert!(
                                cut.top_speed_s == clean.top_speed_s
                                    && (cut.top_speed_m_s - clean.top_speed_m_s).abs() < 1e-9,
                                "{which}: not the clean log's top: {cut:?}, clean {clean:?}"
                            );
                        }
                        Err(NoCut::Transonic { .. }) => refused += 1,
                        Err(why) => panic!("{which}: refused, {why:?}"),
                    }
                }
            }
        }
        println!("{flown} logs with bad samples on the pad, {refused} refused as transonic");
        // A slow climb stands still again before its cut: at 12 m/s² for 1.5 s, its top 18 m/s,
        // it is refused as never lifting off; at 15 m/s² for 2.0 s, its top 30 m/s, it is cut
        // after its burnout.
        assert_eq!(
            try_cut(&pad_spiked_log(&|_| 12.0, 1.5, 0.0, false)),
            Err(NoCut::NeverLifted)
        );
        let cut = try_cut(&pad_spiked_log(&|_| 15.0, 2.0, 0.0, false));
        assert!(
            cut.is_ok_and(|cut| cut.time_s > 5.0),
            "a 30 m/s climb: {cut:?}"
        );
    }

    /// [#1767][i1767]'s logs: a step down that stays, and bad samples before a burn shorter than
    /// [`SPEED_WINDOW_S`], just before ignition. Steps of −30, −60 and −100 m that stay, from
    /// 1.50 to 2.95 s, on [`a_bad_sample_on_the_pad_is_not_the_top_speed`]'s five climbs and on
    /// three short burns, 320 m/s² for 0.25 s, 240 m/s² for a third of a second and 640 m/s² for
    /// 0.125 s, each to about 80 m/s; on the short burns, that sweep's six spikes and two steps up
    /// too. Each log is cut at its clean log's sample, its top read after ignition, or refused as
    /// transonic, or refused as [`NoCut::TopFromPad`]. Of the 1,440 logs, 1,421 are cut there with
    /// the clean log's top and 3 with a top 0.2 m/s faster read 0.1 s earlier (spikes of 30, 60
    /// and 100 m from 2.95 s before the shortest burn); 13 are refused as transonic and 3 as
    /// [`NoCut::TopFromPad`], each before the shortest burn: spikes of −30 and −60 m from 2.95 s,
    /// which reach past ignition, and a 60 m step up there (the counts pinned). Before a low run on
    /// the pad was moved back to it ([#2004][i2004]), 40 and 15 were refused. The test
    /// also walks each log with every rule off ([`Rules`]): then 40, steps of −60 and −100 m from
    /// 2.80 s on, are cut 0.05 to 1.50 s late, and 15 are cut 1.00 to 1.35 s early, their tops
    /// 102.0 to 197.4 m/s against the clean logs' 77.9 to 78.0 (the two counts pinned). Each of
    /// the 3, with the refusal alone off, is cut before its clean log's sample from a top more than
    /// [`DROP_FLOOR_M_S`] faster than the clean log's: the early cut the refusal stands in for.
    ///
    /// [i1767]: https://github.com/nrdptel/fusionspace-eridanus/issues/1767
    /// [i2004]: https://github.com/nrdptel/fusionspace-eridanus/issues/2004
    #[test]
    fn a_step_down_or_a_short_burn_just_after_bad_readings_is_cut_clean_or_refused() {
        let g = hpr_core::gravity::STANDARD_GRAVITY_MPS2;
        let tail_off = move |tau: f64| g / 1.05 * (4.95 - tau);
        let constant = |_tau: f64| 40.0;
        let hard = |_tau: f64| 80.0;
        let harder = |_tau: f64| 160.0;
        let short = |_tau: f64| 320.0;
        let shorter = |_tau: f64| 240.0;
        let shortest = |_tau: f64| 640.0;
        /// The net push, as a function of the time since ignition.
        type Climb<'a> = &'a dyn Fn(f64) -> f64;
        // (what, net push, burn, true peak's time, a short burn)
        let flights: [(&str, Climb, f64, f64, bool); 8] = [
            ("80 m/s", &constant, 2.0, 5.0, false),
            ("50 m/s", &constant, 1.25, 4.25, false),
            ("the tail-off", &tail_off, 6.0, 7.95, false),
            ("80 m/s² for 1 s", &hard, 1.0, 4.0, false),
            ("160 m/s² for 0.5 s", &harder, 0.5, 3.5, false),
            ("320 m/s² for 0.25 s", &short, 0.25, 3.25, true),
            ("240 m/s² for 1/3 s", &shorter, 1.0 / 3.0, 3.33, true),
            ("640 m/s² for 0.125 s", &shortest, 0.125, 3.125, true),
        ];
        let downs = [(-30.0, true), (-60.0, true), (-100.0, true)];
        let others = [
            (-100.0, false),
            (-60.0, false),
            (-30.0, false),
            (30.0, false),
            (60.0, false),
            (100.0, false),
            (15.0, true),
            (60.0, true),
        ];
        let (mut logs, mut same, mut other_top) = (0_usize, 0_usize, 0_usize);
        let (mut transonic, mut from_pad) = (0_usize, 0_usize);
        // Without the rules: how many are cut late and early, and by how much (s).
        let (mut late, mut early) = (0_usize, 0_usize);
        let (mut late_s, mut early_s) = ((f64::INFINITY, 0.0_f64), (f64::INFINITY, 0.0_f64));
        let mut early_top = (f64::INFINITY, 0.0_f64);
        let mut clean_top = (f64::INFINITY, 0.0_f64);
        let none = Rules {
            pad_follows_down: false,
            refuse_top_from_pad: false,
            raise_low_runs: false,
        };
        let pad_only = Rules {
            refuse_top_from_pad: false,
            ..Rules::ALL
        };
        for (what, climb, burn_s, peak_s, short_burn) in flights {
            let clean = try_cut(&pad_spiked_log(climb, burn_s, 0.0, false))
                .unwrap_or_else(|why| panic!("{what}, clean: refused, {why:?}"));
            assert!(
                clean.time_s > peak_s && clean.time_s > 3.0 + burn_s,
                "{what}: {clean:?}"
            );
            let kinds = downs
                .iter()
                .chain(if short_burn { &others[..] } else { &[] });
            for &(bad_m, stays) in kinds {
                for start in 0..30_u32 {
                    let at_s = 1.5 + 0.05 * f64::from(start);
                    logs += 1;
                    let which = format!("{what}, {bad_m} m from {at_s:.2} s (stays: {stays})");
                    let log = pad_spiked_log_at(climb, burn_s, bad_m, stays, at_s);
                    if let Ok(cut) = walk(&log, HOLD_S, none, &mut |_, _, _| {}) {
                        let off_s = cut.time_s - clean.time_s;
                        if cut.index > clean.index {
                            assert!(
                                stays && bad_m <= -60.0 && at_s > 2.8 - 1e-9,
                                "{which}: late without the rules, {cut:?}"
                            );
                            late += 1;
                            late_s = (late_s.0.min(off_s), late_s.1.max(off_s));
                        } else if cut.index < clean.index {
                            early += 1;
                            early_s = (early_s.0.min(-off_s), early_s.1.max(-off_s));
                            early_top = (
                                early_top.0.min(cut.top_speed_m_s),
                                early_top.1.max(cut.top_speed_m_s),
                            );
                            clean_top = (
                                clean_top.0.min(clean.top_speed_m_s),
                                clean_top.1.max(clean.top_speed_m_s),
                            );
                        }
                    }
                    match try_cut(&log) {
                        Ok(cut) => {
                            assert_eq!(cut.index, clean.index, "{which}: {cut:?}, clean {clean:?}");
                            assert!(cut.top_speed_s > 3.0, "{which}: {cut:?}");
                            if cut.top_speed_s == clean.top_speed_s
                                && (cut.top_speed_m_s - clean.top_speed_m_s).abs() < 1e-9
                            {
                                same += 1;
                            } else {
                                println!("{which}: {cut:?}, clean {clean:?}");
                                other_top += 1;
                            }
                        }
                        Err(NoCut::Transonic { .. }) => transonic += 1,
                        Err(why @ NoCut::TopFromPad { .. }) => {
                            println!("{which}: {why:?}");
                            from_pad += 1;
                            // The cut the refusal stands in for: early, from a top faster than
                            // the flight's.
                            let cut = walk(&log, HOLD_S, pad_only, &mut |_, _, _| {});
                            assert!(
                                cut.as_ref().is_ok_and(|cut| cut.index < clean.index
                                    && cut.top_speed_m_s > clean.top_speed_m_s + DROP_FLOOR_M_S),
                                "{which}: without the refusal {cut:?}, clean {clean:?}"
                            );
                        }
                        Err(why) => panic!("{which}: refused, {why:?}"),
                    }
                }
            }
        }
        println!(
            "{logs} logs: {same} cut where the clean log is with its top, {other_top} there with \
             another top, {transonic} refused as transonic, {from_pad} refused for a top read \
             across the pad; without the rules {late} cut {:.2} to {:.2} s late and {early} \
             {:.2} to {:.2} s early, their tops {:.1} to {:.1} m/s against their clean logs' {:.1} \
             to {:.1}",
            late_s.0,
            late_s.1,
            early_s.0,
            early_s.1,
            early_top.0,
            early_top.1,
            clean_top.0,
            clean_top.1
        );
        assert_eq!((late, early), (40, 15), "without the rules");
        assert_eq!(logs, 1_440);
        assert!(
            same >= 1_421 && other_top <= 3 && transonic <= 13 && from_pad <= 3,
            "{same} cut with the clean top, {other_top} with another top, {transonic} refused as \
             transonic, {from_pad} refused for a top read across the pad"
        );
    }

    /// A smooth dip on the pad that recovers just before ignition: the
    /// pad follows the line down into it, and a window in its recovery then stands more than
    /// [`LIFTOFF_RISE_M`] above the lowered pad. Whether a window reads across the pad is judged
    /// against the pad before it followed the line down, so the rule for a fall that climbs back
    /// and [`NoCut::TopFromPad`] still apply there. Dips `depth · sin²(π (t − start) / span)` of
    /// 20, 40 and 80 m over 0.5, 1.0 and 1.5 s, ending 0.05 to 0.30 s before ignition, on
    /// [`a_step_down_or_a_short_burn_just_after_bad_readings_is_cut_clean_or_refused`]'s eight
    /// flights: each log is cut at its clean log's sample or refused as transonic or as
    /// [`NoCut::TopFromPad`] (the test prints the counts and pins the refusals as a bound).
    #[test]
    fn a_smooth_dip_just_before_ignition_is_cut_clean_or_refused() {
        let g = hpr_core::gravity::STANDARD_GRAVITY_MPS2;
        let tail_off = move |tau: f64| g / 1.05 * (4.95 - tau);
        let constant = |_tau: f64| 40.0;
        let hard = |_tau: f64| 80.0;
        let harder = |_tau: f64| 160.0;
        let short = |_tau: f64| 320.0;
        let shorter = |_tau: f64| 240.0;
        let shortest = |_tau: f64| 640.0;
        /// The net push, as a function of the time since ignition.
        type Climb<'a> = &'a dyn Fn(f64) -> f64;
        let flights: [(&str, Climb, f64); 8] = [
            ("80 m/s", &constant, 2.0),
            ("50 m/s", &constant, 1.25),
            ("the tail-off", &tail_off, 6.0),
            ("80 m/s² for 1 s", &hard, 1.0),
            ("160 m/s² for 0.5 s", &harder, 0.5),
            ("320 m/s² for 0.25 s", &short, 0.25),
            ("240 m/s² for 1/3 s", &shorter, 1.0 / 3.0),
            ("640 m/s² for 0.125 s", &shortest, 0.125),
        ];
        let (mut logs, mut same, mut transonic, mut from_pad) =
            (0_usize, 0_usize, 0_usize, 0_usize);
        for (what, climb, burn_s) in flights {
            let clean_log = pad_spiked_log(climb, burn_s, 0.0, false);
            let clean =
                try_cut(&clean_log).unwrap_or_else(|why| panic!("{what}, clean: refused, {why:?}"));
            for depth_m in [20.0, 40.0, 80.0] {
                for span_s in [0.5, 1.0, 1.5] {
                    for k in 1..=6_u32 {
                        let end_s = 3.0 - 0.05 * f64::from(k);
                        let start_s = end_s - span_s;
                        let mut log = clean_log.clone();
                        for (t, h) in log.time_s.iter().zip(&mut log.altitude_m) {
                            if (start_s..=end_s).contains(t) {
                                *h -= depth_m
                                    * (std::f64::consts::PI * (t - start_s) / span_s)
                                        .sin()
                                        .powi(2);
                            }
                        }
                        logs += 1;
                        let which = format!("{what}, {depth_m} m over {span_s} s to {end_s:.2} s");
                        match try_cut(&log) {
                            Ok(cut) => {
                                assert_eq!(
                                    cut.index, clean.index,
                                    "{which}: {cut:?}, clean {clean:?}"
                                );
                                same += 1;
                            }
                            Err(NoCut::Transonic { .. }) => transonic += 1,
                            Err(NoCut::TopFromPad { .. }) => from_pad += 1,
                            Err(why) => panic!("{which}: refused, {why:?}"),
                        }
                    }
                }
            }
        }
        println!(
            "{logs} dipped logs: {same} cut where the clean log is, {transonic} refused as \
             transonic, {from_pad} refused for a top read across the pad"
        );
        assert!(
            logs == 432 && same >= 431 && from_pad <= 1,
            "{logs} logs: {same} cut where the clean log is, {from_pad} refused for a top read \
             across the pad"
        );
    }

    /// [#1979][i1979]'s logs: bad samples before the three short burns of
    /// [`a_step_down_or_a_short_burn_just_after_bad_readings_is_cut_clean_or_refused`], sampled
    /// every 0.1, 0.07, 0.05 and 0.02 s. One to four samples side by side, ±30, ±60 or ±100 m,
    /// from 2.40 to 2.95 s, each run ending by ignition. Each log with low readings is cut
    /// at its clean log's sample. Each with high ones is cut there or refused, and the test prints
    /// each refusal by its name.
    /// Measured: 2,808 logs, 2,670 cut at the clean log's sample and 138 refused as transonic, each
    /// with high readings. Before a low run on the pad was moved back to it ([#2004][i2004]), 2,492
    /// were cut and 290 refused as transonic. When only the window's later half checked the top
    /// ([ADR-421][adr-421]), 19 were cut early, 12 every 0.1 s, 6 every 0.07 s and 1 every 0.05 s,
    /// all on the 0.125 s burn: a quarter second sampled every 0.1 or 0.07 s holds fewer than the
    /// [`readings::SPEED_MIN_SAMPLES`] its fit needs. The window after the top refused each of
    /// them, and 7 more, as [`NoCut::TopFromPad`]; none of the 26 is refused so now.
    /// The counts at each rate are pinned: the cuts at the clean sample as floors, the refusals
    /// as bounds.
    ///
    /// [adr-421]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0421-the-boost-cut-s-pad-and-a-bad-top.md
    /// [i1979]: https://github.com/nrdptel/fusionspace-eridanus/issues/1979
    /// [i2004]: https://github.com/nrdptel/fusionspace-eridanus/issues/2004
    #[test]
    fn bad_readings_before_the_shortest_burns_are_cut_clean_or_refused_at_any_rate() {
        let short = |_tau: f64| 320.0;
        let shorter = |_tau: f64| 240.0;
        let shortest = |_tau: f64| 640.0;
        /// The net push, as a function of the time since ignition.
        type Climb<'a> = &'a dyn Fn(f64) -> f64;
        let flights: [(&str, Climb, f64); 3] = [
            ("320 m/s² for 0.25 s", &short, 0.25),
            ("240 m/s² for 1/3 s", &shorter, 1.0 / 3.0),
            ("640 m/s² for 0.125 s", &shortest, 0.125),
        ];
        // (interval, fewest at the clean cut, most refused for a top read across the pad, most
        // refused otherwise): as printed.
        for (step_s, least_same, most_from_pad, most_other) in [
            (0.1, 513, 0, 63),
            (0.07, 603, 0, 45),
            (0.05, 726, 0, 30),
            (0.02, 828, 0, 0),
        ] {
            let (mut logs, mut same, mut from_pad, mut other) = (0, 0, 0, 0);
            let mut why_other = std::collections::BTreeMap::new();
            for (what, climb, burn_s) in flights {
                let clean = try_cut(&pad_bad_log(climb, burn_s, 0.0, false, 0.0, 0, step_s))
                    .unwrap_or_else(|why| panic!("{what} every {step_s} s, clean: {why:?}"));
                for bad_m in [-100.0, -60.0, -30.0, 30.0, 60.0, 100.0] {
                    for run in 1..=4_u32 {
                        for k in 0..12_u32 {
                            let at_s = 2.4 + 0.05 * f64::from(k);
                            if at_s + f64::from(run) * step_s > 3.0 + 1e-9 {
                                continue;
                            }
                            logs += 1;
                            let log = pad_bad_log(climb, burn_s, bad_m, false, at_s, run, step_s);
                            match try_cut(&log) {
                                Ok(cut) => {
                                    assert_eq!(
                                        cut.index, clean.index,
                                        "{what} every {step_s} s, {run} samples {bad_m} m from \
                                         {at_s:.2} s: {cut:?}, clean {clean:?}"
                                    );
                                    same += 1;
                                }
                                Err(why) if bad_m < 0.0 => panic!(
                                    "{what} every {step_s} s, {run} samples {bad_m} m from \
                                     {at_s:.2} s: refused, {why:?}"
                                ),
                                Err(NoCut::TopFromPad { .. }) => from_pad += 1,
                                Err(why) => {
                                    other += 1;
                                    let name = format!("{why:?}");
                                    let name = name.split([' ', '{']).next().unwrap_or_default();
                                    *why_other.entry(name.to_owned()).or_insert(0) += 1;
                                }
                            }
                        }
                    }
                }
            }
            println!(
                "every {step_s} s: {logs} logs, {same} cut where the clean log is, {from_pad} \
                 refused for a top read across the pad, {other} refused otherwise {why_other:?}"
            );
            assert!(
                same >= least_same && from_pad <= most_from_pad && other <= most_other,
                "every {step_s} s: {same} at the clean cut, {from_pad} refused for a top read \
                 across the pad, {other} refused otherwise"
            );
        }
    }

    /// [#1979][i1979]'s logs with smaller bad readings, ±4 to ±25 m, which lift the window's line
    /// less than the 30 m and more of the sweep above: 5,616 logs, each cut at its clean log's
    /// sample. Before a low run on the pad was moved back to it ([#2004][i2004]), 12 were cut 0.10
    /// to 1.05 s early, each with readings 12 to 20 m low on the 0.125 s burn, and 19 refused as
    /// [`NoCut::TopFromPad`]. With that rule off the test counts those 12 again.
    ///
    /// [i1979]: https://github.com/nrdptel/fusionspace-eridanus/issues/1979
    /// [i2004]: https://github.com/nrdptel/fusionspace-eridanus/issues/2004
    #[test]
    fn small_bad_readings_before_the_shortest_burns_are_cut_where_the_clean_log_is() {
        let short = |_tau: f64| 320.0;
        let shorter = |_tau: f64| 240.0;
        let shortest = |_tau: f64| 640.0;
        /// The net push, as a function of the time since ignition.
        type Climb<'a> = &'a dyn Fn(f64) -> f64;
        let flights: [(&str, Climb, f64); 3] = [
            ("320 m/s² for 0.25 s", &short, 0.25),
            ("240 m/s² for 1/3 s", &shorter, 1.0 / 3.0),
            ("640 m/s² for 0.125 s", &shortest, 0.125),
        ];
        let (mut logs, mut early_without) = (0, 0);
        // Of those early ones: by how much, s, and how far their tops stand over the clean log's,
        // m/s.
        let mut by_s = (f64::INFINITY, 0.0_f64);
        let mut over_m_s = (f64::INFINITY, 0.0_f64);
        for step_s in [0.1, 0.07, 0.05, 0.02] {
            for (what, climb, burn_s) in flights {
                let clean = try_cut(&pad_bad_log(climb, burn_s, 0.0, false, 0.0, 0, step_s))
                    .unwrap_or_else(|why| panic!("{what} every {step_s} s, clean: {why:?}"));
                for bad_m in [
                    -25.0, -20.0, -15.0, -12.0, -8.0, -4.0, 4.0, 8.0, 12.0, 15.0, 20.0, 25.0,
                ] {
                    for run in 1..=4_u32 {
                        for k in 0..12_u32 {
                            let at_s = 2.4 + 0.05 * f64::from(k);
                            if at_s + f64::from(run) * step_s > 3.0 + 1e-9 {
                                continue;
                            }
                            logs += 1;
                            let log = pad_bad_log(climb, burn_s, bad_m, false, at_s, run, step_s);
                            let found = try_cut(&log);
                            assert!(
                                found.as_ref().is_ok_and(|cut| cut.index == clean.index),
                                "{what} every {step_s} s, {run} samples {bad_m} m from {at_s:.2} \
                                 s: {found:?}, clean {clean:?}"
                            );
                            let without = walk(&log, HOLD_S, LOW_RUNS_KEPT, &mut |_, _, _| {});
                            if let Ok(cut) = without
                                && cut.index < clean.index
                            {
                                assert!(
                                    burn_s == 0.125 && (-20.0..=-12.0).contains(&bad_m),
                                    "{what} every {step_s} s, {run} samples {bad_m} m from \
                                     {at_s:.2} s: {cut:?}"
                                );
                                early_without += 1;
                                let early_s = clean.time_s - cut.time_s;
                                by_s = (by_s.0.min(early_s), by_s.1.max(early_s));
                                let over = cut.top_speed_m_s - clean.top_speed_m_s;
                                over_m_s = (over_m_s.0.min(over), over_m_s.1.max(over));
                            }
                        }
                    }
                }
            }
        }
        println!(
            "{logs} logs, each cut where its clean log is; without the rule {early_without} cut \
             {:.2} to {:.2} s early, their tops {:.1} to {:.1} m/s over the clean log's",
            by_s.0, by_s.1, over_m_s.0, over_m_s.1
        );
        assert_eq!((logs, early_without), (5_616, 12));
    }

    /// The rule for a low run on the pad ([`LowRun`], [#2004][i2004]) on depths, lengths and noise
    /// its 12 logs don't hold: runs of 1 to 8 samples 6 to 60 m low, all before ignition, on four
    /// burns of 0.125 to 0.5 s sampled at four rates, each on 21 draws of the noise. Every log
    /// whose run is 11 m low or deeper, past [`LIFTOFF_RISE_M`], is cut at its own draw's clean
    /// sample. A run within [`LIFTOFF_RISE_M`] of the pad isn't moved: on the 0.125 s burn some of
    /// those are still cut early, by 0.50 s at most ([#1774][i1774]): that count and the most are
    /// pinned as bounds. With the rule off, the test prints how many of the deeper runs are cut
    /// early or refused, all on that burn or the 0.25 s one.
    ///
    /// [i1774]: https://github.com/nrdptel/fusionspace-eridanus/issues/1774
    /// [i2004]: https://github.com/nrdptel/fusionspace-eridanus/issues/2004
    #[test]
    fn a_low_run_on_the_pad_is_moved_back_to_it_on_any_noise_draw() {
        /// The net push, as a function of the time since ignition.
        type Climb<'a> = &'a (dyn Fn(f64) -> f64 + Sync);
        let flights: [(&str, Climb, f64); 4] = [
            ("640 m/s² for 0.125 s", &|_| 640.0, 0.125),
            ("320 m/s² for 0.25 s", &|_| 320.0, 0.25),
            ("240 m/s² for 1/3 s", &|_| 240.0, 1.0 / 3.0),
            ("160 m/s² for 0.5 s", &|_| 160.0, 0.5),
        ];
        // For each flight and rate: deep logs, shallow logs, shallow ones cut early and by how
        // much at most (s), and the deep ones early and refused with the rule off.
        let sweep = |what: &str, climb: Climb, burn_s: f64, step_s: f64| {
            let (mut deep, mut shallow, mut early, mut most_s) = (0, 0, 0, 0.0_f64);
            let (mut early_without, mut refused_without) = (0, 0);
            for seed in 0..=20_u64 {
                let made = |bad_m: f64, at_s: f64, run: u32| {
                    pad_bad_log_seeded(climb, burn_s, bad_m, false, at_s, run, step_s, seed, 0.0)
                };
                let clean = try_cut(&made(0.0, 0.0, 0))
                    .unwrap_or_else(|why| panic!("{what}, draw {seed}, clean: {why:?}"));
                for low_m in [6.0, 8.0, 10.0, 11.0, 12.0, 15.0, 20.0, 30.0, 60.0] {
                    for run in [1, 2, 3, 4, 6, 8_u32] {
                        for k in 0..12_u32 {
                            let at_s = 2.4 + 0.05 * f64::from(k);
                            if at_s + f64::from(run) * step_s > 3.0 + 1e-9 {
                                continue;
                            }
                            let log = made(-low_m, at_s, run);
                            let found = try_cut(&log);
                            let same = found.as_ref().is_ok_and(|cut| cut.index == clean.index);
                            let which = format!(
                                "{what} every {step_s} s, draw {seed}, {run} samples {low_m} m \
                                 low from {at_s:.2} s: {found:?}, clean {clean:?}"
                            );
                            if low_m > LIFTOFF_RISE_M {
                                assert!(same, "{which}");
                                deep += 1;
                                match walk(&log, HOLD_S, LOW_RUNS_KEPT, &mut |_, _, _| {}) {
                                    Ok(cut) if cut.index < clean.index => early_without += 1,
                                    Ok(_) => continue,
                                    Err(_) => refused_without += 1,
                                }
                                assert!(burn_s <= 0.25, "{which}: not cut clean without the rule");
                                continue;
                            }
                            shallow += 1;
                            if !same {
                                let cut = found.unwrap_or_else(|_| panic!("{which}"));
                                assert!(
                                    cut.index < clean.index
                                        && cut.time_s > 3.0 + burn_s
                                        && burn_s == 0.125,
                                    "{which}"
                                );
                                early += 1;
                                most_s = most_s.max(clean.time_s - cut.time_s);
                            }
                        }
                    }
                }
            }
            (deep, shallow, early, most_s, early_without, refused_without)
        };
        let sweep = &sweep;
        let found: Vec<_> = std::thread::scope(|scope| {
            let workers: Vec<_> = flights
                .iter()
                .flat_map(|&(what, climb, burn_s)| {
                    [0.1, 0.07, 0.05, 0.02]
                        .map(|step_s| scope.spawn(move || sweep(what, climb, burn_s, step_s)))
                })
                .collect();
            workers
                .into_iter()
                .map(|worker| worker.join().expect("a worker's assertion failed"))
                .collect()
        });
        let (deep, shallow, early, most_s, early_without, refused_without) = found
            .iter()
            .fold((0, 0, 0, 0.0_f64, 0, 0), |(a, b, c, d, e, f), x| {
                (a + x.0, b + x.1, c + x.2, d.max(x.3), e + x.4, f + x.5)
            });
        println!(
            "{deep} logs with a run 11 to 60 m low on the pad, each cut where its clean log is \
             (without the rule {early_without} cut early and {refused_without} refused); {shallow} \
             with one 6 to 10 m low, {early} cut early, by {most_s:.2} s at most"
        );
        assert!(
            early <= 145 && most_s <= 0.5 + 1e-9,
            "{early} of the shallow runs cut early, by {most_s} s at most"
        );
        assert_eq!((deep, shallow), (97_272, 48_636));
        assert!(early_without > 0 && refused_without > 0);
    }

    /// What tells a low run on the pad from a step down the climb starts from
    /// ([`LowRun::ends_back_on_pad`]): the reading after it must stand within [`BACK_ON_PAD_M`] of
    /// the pad and more than [`LIFTOFF_RISE_M`] over the run's last, and that last at most
    /// [`BACK_ON_PAD_M`] over the run's lowest. Each condition is failed alone.
    #[test]
    fn a_low_run_ends_only_where_the_reading_jumps_back_to_the_pad() {
        let run_of = |heights: &[f64]| {
            let mut runs = LowRuns::default();
            for &h in heights {
                assert!(runs.read(Some(100.0), 1.0, h).is_none());
            }
            runs.0.pop().expect("a run of at least one reading")
        };
        let low = run_of(&[85.0, 84.6, 85.3]);
        assert!(low.ends_back_on_pad(100.0));
        assert!(low.ends_back_on_pad(98.0) && low.ends_back_on_pad(102.0));
        // Not back on the pad, under it or over.
        assert!(!low.ends_back_on_pad(97.9) && !low.ends_back_on_pad(102.1));
        // Bad readings needn't be even, only not rising at the end.
        assert!(run_of(&[70.0, 86.0, 71.9]).ends_back_on_pad(100.0));
        // A climb from a step down of 12 m, at the pad's height again: it rose there from close
        // under it.
        let step = run_of(&[88.0, 88.2, 89.5]);
        assert!(!step.ends_back_on_pad(98.5) && step.ends_back_on_pad(99.6));
        // Climbs from steps down of 14 and 60 m, fast enough to jump the last 11 and 12 m: their
        // own readings rose.
        assert!(!run_of(&[86.0, 86.2, 88.3]).ends_back_on_pad(99.4));
        assert!(!run_of(&[40.0, 40.2, 75.0, 88.0]).ends_back_on_pad(100.0));
        assert!(!low.ends_back_on_pad(f64::NAN));
    }

    /// A step down that stays isn't taken for a low run where the climb from it is hard enough to
    /// jump more than [`LIFTOFF_RISE_M`] between samples as it passes the pad's old height: steps
    /// of 11 to 30 m on climbs at 400 to 640 m/s² to 80 to 200 m/s, sampled every 0.1 and 0.07 s.
    /// Each log is cut where it is with the rule for low runs off, after burnout.
    #[test]
    fn a_step_down_before_a_hard_climb_is_not_taken_for_a_low_run() {
        let mut logs = 0;
        for step_s in [0.1, 0.07] {
            for climb_m_s2 in [400.0, 480.0, 560.0, 640.0] {
                for top_m_s in [80.0, 120.0, 160.0, 200.0] {
                    let burn_s = top_m_s / climb_m_s2;
                    let climb = |_tau: f64| climb_m_s2;
                    for low_m in 11..=30_u32 {
                        for at_s in [1.5, 2.0, 2.5, 2.8, 2.9] {
                            for seed in 0..3_u64 {
                                let low = -f64::from(low_m);
                                let log = pad_bad_log_seeded(
                                    &climb, burn_s, low, true, at_s, 0, step_s, seed, 0.0,
                                );
                                logs += 1;
                                let cut = try_cut(&log);
                                let which = format!(
                                    "{climb_m_s2} m/s² to {top_m_s} m/s every {step_s} s, draw \
                                     {seed}, {low_m} m down from {at_s} s: {cut:?}"
                                );
                                assert_eq!(
                                    cut,
                                    walk(&log, HOLD_S, LOW_RUNS_KEPT, &mut |_, _, _| {}),
                                    "{which}"
                                );
                                assert!(cut.is_ok_and(|cut| cut.time_s > 3.0 + burn_s), "{which}");
                            }
                        }
                    }
                }
            }
        }
        assert_eq!(logs, 9_600);
    }

    /// [#1441][i1441]'s logs: bad samples so close to ignition, on [`pad_spiked_log_at`]'s
    /// flights, that the line never stands still between them and the climb. Their leaving the
    /// window reads a climb faster than the flight's own; the speed then falls to the climb's and
    /// rises with it by more than the cut's fall, so the top is read again there. Each log is cut
    /// at its clean log's sample, after its true peak and burnout, its top read after ignition.
    /// Before that rule a test pinned two of them cut early, their tops the bad samples': the
    /// tail-off 60 m low from 2.80 s at 8.75 s, before its 9.0 s burnout, its top 133.9 m/s at
    /// 3.30 s, and with a 60 m step from 2.95 s at 8.75 s too, its top 164.0 m/s at 3.20 s (its
    /// clean log at 10.60 s).
    ///
    /// [i1441]: https://github.com/nrdptel/fusionspace-eridanus/issues/1441
    #[test]
    fn a_bad_sample_just_before_ignition_is_not_the_top_speed() {
        let g = hpr_core::gravity::STANDARD_GRAVITY_MPS2;
        let tail_off = move |tau: f64| g / 1.05 * (4.95 - tau);
        let constant = |_tau: f64| 40.0;
        let hard = |_tau: f64| 80.0;
        let harder = |_tau: f64| 160.0;
        /// The net push, as a function of the time since ignition.
        type Climb<'a> = &'a dyn Fn(f64) -> f64;
        // (what, net push, burn, true peak's time, bad meters, a step that stays, from)
        let cases: [(&str, Climb, f64, f64, f64, bool, f64); 7] = [
            ("the tail-off", &tail_off, 6.0, 7.95, -60.0, false, 2.80),
            ("the tail-off", &tail_off, 6.0, 7.95, -100.0, false, 2.80),
            ("the tail-off", &tail_off, 6.0, 7.95, 60.0, true, 2.95),
            ("80 m/s", &constant, 2.0, 5.0, -45.0, false, 2.80),
            ("80 m/s", &constant, 2.0, 5.0, 50.0, true, 2.95),
            ("80 m/s² for 1 s", &hard, 1.0, 4.0, -60.0, false, 2.70),
            ("160 m/s² for 0.5 s", &harder, 0.5, 3.5, -60.0, false, 2.65),
        ];
        for (what, climb, burn_s, peak_s, bad_m, stays, at_s) in cases {
            let clean = try_cut(&pad_spiked_log(climb, burn_s, 0.0, false))
                .unwrap_or_else(|why| panic!("{what}, clean: refused, {why:?}"));
            let which = format!("{what}, {bad_m} m from {at_s:.2} s (stays: {stays})");
            let cut = try_cut(&pad_spiked_log_at(climb, burn_s, bad_m, stays, at_s));
            println!("{which}: {cut:?}, clean {clean:?}");
            let cut = cut.unwrap_or_else(|why| panic!("{which}: refused, {why:?}"));
            assert!(
                cut.top_speed_s > 3.0,
                "{which}: top at {} s",
                cut.top_speed_s
            );
            assert!(cut.time_s > peak_s, "{which}: cut at {} s", cut.time_s);
            assert!(
                cut.time_s > 3.0 + burn_s,
                "{which}: cut at {} s",
                cut.time_s
            );
            assert_eq!(cut.index, clean.index, "{which}: moved from the clean cut");
            // The clean log's top, its speed to rounding: a step moves every later height alike.
            assert!(
                cut.top_speed_s == clean.top_speed_s
                    && (cut.top_speed_m_s - clean.top_speed_m_s).abs() < 1e-9,
                "{which}: not the clean log's top: {cut:?}, clean {clean:?}"
            );
        }
    }

    /// [`median_of`] gives exactly what sorting by `f64::total_cmp` and taking the middle gives,
    /// on odd and even counts, repeats, signed zeros, infinities and NaN.
    #[test]
    fn the_median_by_selection_is_the_sorted_one() {
        let sorted_median = |values: &[f64]| {
            let mut sorted = values.to_vec();
            sorted.sort_by(f64::total_cmp);
            let mid = sorted.len() / 2;
            match (sorted.len() % 2, sorted.get(mid)) {
                (1, Some(&middle)) => middle,
                (_, Some(&upper)) => sorted
                    .get(mid.wrapping_sub(1))
                    .map_or(upper, |&lower| (lower + upper) / 2.0),
                (_, None) => f64::NAN,
            }
        };
        let mut state = 0x9e37_79b9_7f4a_7c15_u64;
        let specials = [
            0.0,
            -0.0,
            1.0,
            f64::INFINITY,
            f64::NEG_INFINITY,
            f64::NAN,
            1e-300,
        ];
        for count in 0..40 {
            for round in 0..50 {
                let values: Vec<f64> = (0..count)
                    .map(|_| {
                        state ^= state << 13;
                        state ^= state >> 7;
                        state ^= state << 17;
                        let pick = usize::try_from(state % 64).unwrap_or(0);
                        if round % 5 == 0 && pick < specials.len() {
                            specials[pick]
                        } else {
                            // Coarse values repeat often.
                            f64::from(u32::try_from(state % 7).unwrap_or(0)) - 3.0
                        }
                    })
                    .collect();
                let want = sorted_median(&values);
                let got = median_of(&mut values.clone());
                assert_eq!(want.to_bits(), got.to_bits(), "{values:?}");
            }
        }
    }

    /// A barometer's dip in the boost isn't burnout. Over set A's first 200 synthetic flights, on
    /// each one cut, a dip is put in the height, `depth · sin²(π (t − start) / span)` below it, its
    /// start at ignition or 0.3 or 0.6 of the way through the burn, its span 0.2 to 0.6 s and its
    /// depth 10, 20 or 40 m. Every dipped log whose fitted speed falls before burnout by what the
    /// cut needs is cut after burnout, within the 2.83 s of
    /// [`the_cut_falls_just_after_the_true_burnout`], before apogee, or refused: for the transonic
    /// speed its catch-up can read, or as [`NoCut::TopFromPad`] where its catch-up read a top that
    /// walked without that refusal is cut before the dipless flight's sample (ADR-421 amends
    /// ADR-327 decision 3 so). Among the logs whose falls each last 0.5 s at most and recover
    /// before burnout, as the public logs' did, the falls reach the public logs' deepest, 63.2 m/s, and
    /// last at least the public logs' longest, 0.48 s. Each flight's log is written twice: with all the 2 to 10 s
    /// its logger ran on the pad, where the counts below were measured, and as its family's files start, most
    /// within a second of liftoff ([`LoggerDraw::kept_s`]).
    ///
    /// Measured with all their pad: 1,826 dipped logs give such a fall; 1,586 are cut, 0.14 s to 2.30 s after
    /// burnout, 1,256 of them at the sample the flight without its dip is cut at and none later; 150 are refused as
    /// transonic and 90 as [`NoCut::TopFromPad`]; 324 have a longer fall, 220 one still running at burnout, and the deepest of
    /// the rest goes 95.8 m/s. Those are the counts pinned, flown on the forces of ADR-490, ADR-491 and ADR-494. On the forces before them
    /// it was 1,794 of 51 flights: 1,560, 1,236, 145, 89, 311 and 215. The next ones were measured before ADR-483 gave the Blue
    /// Raven-like barometer its 50 Hz and the Eggtimer-like one its 2 Hz after apogee: of 51 flights, 1,801 dipped logs
    /// give such a fall; 1,561 are cut, 0.14 s to 2.36 s after burnout, 1,240 of them at the sample
    /// the flight without its dip is cut at, none later and the rest earlier; 150 are refused as
    /// transonic and 90 as [`NoCut::TopFromPad`] ([#1767][i1767], [#1979][i1979]). Walked without
    /// that refusal, each of the 90 is cut 0.76 to 1.73 s earlier than the flight without its dip,
    /// its top 1.43 to 2.14 times that flight's (the test asserts the early cut and prints both
    /// ranges). When only the window's later half checked the top, 1,570 were cut and 81
    /// refused; the window after the top refuses 9 more, each one of those earlier cuts. Pinned then:
    /// the 1,240 as a floor, the 90 as a bound, and the floor of 1,600 on cuts before that rule as
    /// one on cuts and those refusals together. As their files start, 1,617 give such a fall: 1,361 are cut
    /// after burnout, 1,047 at the dipless sample and none later, 149 are refused as transonic and 107 as
    /// [`NoCut::TopFromPad`], pinned alike.
    /// Before the pad followed the line down, 1,793 dipped logs gave such a fall, 1,643 cut and
    /// 1,232 of them at the dipless sample.
    /// 1,274 (1,801 less the next two) hold every fall to 0.5 s and recover in the burn, up to
    /// 98.9 m/s deep; 213 have a fall still running at burnout, whose depth takes in the coast's,
    /// so it isn't counted; the other 314 have a fall that lasts longer (likely the fall back from
    /// a catch-up's overshoot, not traced). The other 494 dipped logs give no such fall. A fall
    /// ends once the speed climbs back from its lowest by the fall the cut needs, when the line
    /// that read its top reached back to the pad ([#1441][i1441], [#1771][i1771]). With that rule
    /// on every fall, as #1768 merged it, the test printed 1,242 at the dipless flight's sample,
    /// 213 running at burnout and 280 longer, 1,300 holding every fall to 0.5 s; before any such
    /// rule, 217 running at burnout and 779 longer, leaving 797 holding every fall to 0.5 s, and
    /// the same 1,643 cut and 150 refused (this comment's older run said 1,642, 151, 218
    /// and 778). A dip can bring the fitted speed under
    /// [`STILL_M_S`] in the burn, so that the pad is read again there; before that rule the counts
    /// were 1,787, 1,635, 152, 791 and 508. With the hold alone, not the lowest speed, 416 of the
    /// 778 then with a longer fall were cut in the burn (run once, before the [`STILL_M_S`] rule).
    ///
    /// [i1441]: https://github.com/nrdptel/fusionspace-eridanus/issues/1441
    /// [i1767]: https://github.com/nrdptel/fusionspace-eridanus/issues/1767
    /// [i1771]: https://github.com/nrdptel/fusionspace-eridanus/issues/1771
    /// [i1979]: https://github.com/nrdptel/fusionspace-eridanus/issues/1979
    /// [i2004]: https://github.com/nrdptel/fusionspace-eridanus/issues/2004
    #[test]
    fn a_dip_in_the_boost_is_not_burnout() {
        let latest_s = (DROP_SHARE * readings::TRANSONIC_SPEED_M_S).max(DROP_FLOOR_M_S)
            / hpr_core::gravity::STANDARD_GRAVITY_MPS2
            + SPEED_WINDOW_S;
        /// One worker's counts; each is a sum, a least or a most, so the order the workers' flights
        /// are taken in can't change the totals.
        #[derive(Clone, Copy)]
        struct Tally {
            dipped: usize,
            cut: usize,
            at_clean: usize,
            later: usize,
            refused: usize,
            from_pad: usize,
            // For those: how much earlier each was cut without the refusal, s, and its top's
            // share of the dipless flight's, each least and most.
            from_pad_early_s: (f64, f64),
            from_pad_ratio: (f64, f64),
            longer: usize,
            running: usize,
            longest_s: f64,
            deepest_m_s: f64,
            earliest_s: f64,
            latest_s: f64,
        }
        let empty = Tally {
            dipped: 0,
            cut: 0,
            at_clean: 0,
            later: 0,
            refused: 0,
            from_pad: 0,
            from_pad_early_s: (f64::INFINITY, 0.0),
            from_pad_ratio: (f64::INFINITY, 0.0),
            longer: 0,
            running: 0,
            longest_s: 0.0,
            deepest_m_s: 0.0,
            earliest_s: f64::INFINITY,
            latest_s: 0.0,
        };
        // The 200 flights are independent: each worker flies every `workers`-th one with a flyer
        // of its own, so the test's wall time is a share of its 2,340 dipped logs, every one still
        // flown and held to the same assertions.
        let fly = |whole_pad: bool, worker: u64, workers: u64| -> Tally {
            let mut flyer = Flyer::new(DesignFiles::committed());
            let mut tally = empty;
            for k in (0..200_u64).filter(|k| k % workers == worker) {
                let mut flight = flyer.flight(Set::A, k).expect("set A's flights fly");
                if whole_pad {
                    flight.log = holding_its_pad(&flight);
                }
                let Some(clean) = find_cut(&flight.log) else {
                    continue;
                };
                let pad_s = flight.draw.logger.pad_s;
                let events = &flight.truth.events;
                let burnout_s = pad_s + events.burnout_s;
                for start in [0.0, 0.3, 0.6] {
                    for span_s in [0.2, 0.3, 0.4, 0.5, 0.6] {
                        for depth_m in [10.0, 20.0, 40.0] {
                            let start_s = pad_s + start * events.burnout_s;
                            let mut dipped = flight.log.clone();
                            for (t, h) in dipped.time_s.iter().zip(&mut dipped.altitude_m) {
                                if (start_s..=start_s + span_s).contains(t) {
                                    *h -= depth_m
                                        * (std::f64::consts::PI * (t - start_s) / span_s)
                                            .sin()
                                            .powi(2);
                                }
                            }
                            // Each fall's time before burnout, a fall still holding at the walk's
                            // end included, and whether it still runs at burnout: its depth then
                            // takes in the coast's, so it isn't a dip's.
                            let mut falls = Vec::new();
                            let _ = walk(
                                &dipped,
                                f64::INFINITY,
                                Rules::ALL,
                                &mut |since, until, deepest| {
                                    if since < burnout_s {
                                        falls.push((
                                            until.min(burnout_s) - since,
                                            deepest,
                                            until > burnout_s,
                                        ));
                                    }
                                },
                            );
                            if falls.is_empty() {
                                continue;
                            }
                            tally.dipped += 1;
                            if falls.iter().any(|&(held_s, _, _)| held_s > 0.5) {
                                tally.longer += 1;
                            } else if falls.iter().any(|&(_, _, running)| running) {
                                tally.running += 1;
                            } else {
                                for &(held_s, deepest, _) in &falls {
                                    tally.longest_s = tally.longest_s.max(held_s);
                                    tally.deepest_m_s = tally.deepest_m_s.max(deepest);
                                }
                            }
                            let what = format!(
                                "flight {k}, a {depth_m} m dip over {span_s} s from {start_s} s \
                             (burnout {burnout_s} s)"
                            );
                            match try_cut(&dipped) {
                                Ok(cut) => {
                                    tally.cut += 1;
                                    tally.at_clean += usize::from(cut.index == clean.index);
                                    tally.later += usize::from(cut.index > clean.index);
                                    let after_s = cut.time_s - burnout_s;
                                    assert!(
                                        after_s > 0.0 && after_s <= latest_s,
                                        "{what}: cut {after_s} s after burnout"
                                    );
                                    assert!(cut.time_s < pad_s + events.apogee_s, "{what}");
                                    tally.earliest_s = tally.earliest_s.min(after_s);
                                    tally.latest_s = tally.latest_s.max(after_s);
                                }
                                Err(NoCut::Transonic { .. }) => tally.refused += 1,
                                Err(NoCut::TopFromPad { .. }) => {
                                    tally.from_pad += 1;
                                    // The cut the refusal stands in for: earlier than the dipless
                                    // flight's, from a top faster than its.
                                    let rules = Rules {
                                        refuse_top_from_pad: false,
                                        ..Rules::ALL
                                    };
                                    let cut = walk(&dipped, HOLD_S, rules, &mut |_, _, _| {})
                                        .unwrap_or_else(|why| panic!("{what}: {why:?}"));
                                    assert!(cut.index < clean.index, "{what}: {cut:?}");
                                    let early_s = clean.time_s - cut.time_s;
                                    let ratio = cut.top_speed_m_s / clean.top_speed_m_s;
                                    let (e, r) = (tally.from_pad_early_s, tally.from_pad_ratio);
                                    tally.from_pad_early_s = (e.0.min(early_s), e.1.max(early_s));
                                    tally.from_pad_ratio = (r.0.min(ratio), r.1.max(ratio));
                                }
                                Err(why) => panic!("{what}: refused, {why:?}"),
                            }
                        }
                    }
                }
            }
            tally
        };
        let workers =
            std::thread::available_parallelism().map_or(1, |n| u64::try_from(n.get()).unwrap_or(1));
        let fly = &fly;
        for (whole_pad, least_cut, most_from_pad, least_at_clean) in
            [(true, 1600, 90, 1256), (false, 1443, 107, 1047)]
        {
            let tallies: Vec<Tally> = std::thread::scope(|scope| {
                let handles: Vec<_> = (0..workers)
                    .map(|worker| scope.spawn(move || fly(whole_pad, worker, workers)))
                    .collect();
                handles
                    .into_iter()
                    .map(|handle| {
                        handle
                            .join()
                            .expect("a worker's assertion failed; see its message")
                    })
                    .collect()
            });
            let mut all = empty;
            for tally in tallies {
                all.dipped += tally.dipped;
                all.cut += tally.cut;
                all.at_clean += tally.at_clean;
                all.later += tally.later;
                all.refused += tally.refused;
                all.from_pad += tally.from_pad;
                let (e, r) = (tally.from_pad_early_s, tally.from_pad_ratio);
                all.from_pad_early_s = (
                    all.from_pad_early_s.0.min(e.0),
                    all.from_pad_early_s.1.max(e.1),
                );
                all.from_pad_ratio = (all.from_pad_ratio.0.min(r.0), all.from_pad_ratio.1.max(r.1));
                all.longer += tally.longer;
                all.running += tally.running;
                all.longest_s = all.longest_s.max(tally.longest_s);
                all.deepest_m_s = all.deepest_m_s.max(tally.deepest_m_s);
                all.earliest_s = all.earliest_s.min(tally.earliest_s);
                all.latest_s = all.latest_s.max(tally.latest_s);
            }
            let Tally {
                dipped,
                cut,
                at_clean,
                later,
                refused,
                from_pad,
                from_pad_early_s,
                from_pad_ratio,
                longer,
                running,
                longest_s,
                deepest_m_s,
                earliest_s,
                latest_s: latest_found_s,
            } = all;
            println!(
                "whole pad {whole_pad}: {dipped} dipped logs, {cut} cut {earliest_s:.2} s to {latest_found_s:.2} s \
             after burnout ({at_clean} at the sample the flight without its dip is cut at, \
             {later} later), {refused} refused as transonic, {from_pad} for a top read across the \
             pad (without that refusal cut {:.2} to {:.2} s early, their tops {:.2} to {:.2} \
             times the dipless flight's); falls up to {longest_s:.2} s and \
             {deepest_m_s:.1} m/s in those whose falls each held 0.5 s at most and recovered in \
             the burn; {longer} with a longer one; {running} with one still running at burnout",
                from_pad_early_s.0, from_pad_early_s.1, from_pad_ratio.0, from_pad_ratio.1
            );
            assert!(
                longest_s >= 0.48,
                "the longest fall kept held {longest_s} s"
            );
            assert!(
                deepest_m_s >= 63.2,
                "the deepest fall kept went {deepest_m_s} m/s"
            );
            // A refusal for a top read across the pad stands where an early cut stood (the doc
            // comment's count): the floor on logs cut or so refused is the one on cuts before it.
            assert!(
                cut + from_pad >= least_cut
                    && from_pad <= most_from_pad
                    && at_clean >= least_at_clean,
                "whole pad {whole_pad}: {cut} dipped logs cut, {at_clean} at the clean sample, {from_pad} refused for a top \
             read across the pad"
            );
        }
    }

    /// A hostile log is refused without a panic, and each refusal names its reason: no samples, one,
    /// times all equal, not numbers or infinite, heights at the float's edge, and a log sampled
    /// every microsecond, faster than the analyzer reads, 200,000 samples refused at its first
    /// window; a log of channels alone is refused too, naming its reason: too sparse with its track
    /// emptied, its times or values not numbers, or its values infinite; too fast with its samples a
    /// microsecond apart. A log at the
    /// analyzer's fastest rate fills a
    /// window to the most it allows, 251 samples, and is read.
    #[test]
    fn a_hostile_log_is_refused_without_a_panic() {
        let mut flyer = Flyer::new(DesignFiles::committed());
        let base = flyer.flight(Set::A, 1).expect("a flight").log;
        let with = |time_s: Vec<f64>, altitude_m: Vec<f64>| {
            let mut log = base.clone();
            log.channels.clear();
            log.vertical_speed_m_s = None;
            log.temperature_k = None;
            log.battery_v = None;
            log.time_s = time_s;
            log.altitude_m = altitude_m;
            log
        };
        #[expect(clippy::cast_precision_loss, reason = "small counts")]
        let climb = |n: usize, dt: f64| {
            let times: Vec<f64> = (0..n).map(|i| i as f64 * dt).collect();
            let heights = times.iter().map(|t| 100.0 * t).collect();
            (times, heights)
        };
        let (dense_t, dense_h) = climb(200_000, 1e-6);
        let cases = [
            with(Vec::new(), Vec::new()),
            with(vec![0.0], vec![0.0]),
            with(vec![1.0; 50], (0..50).map(f64::from).collect()),
            with(
                (0..50)
                    .map(|i| if i % 2 == 0 { f64::NAN } else { f64::INFINITY })
                    .collect(),
                vec![0.0; 50],
            ),
            with(
                (0..50).map(|i| 1e300 * f64::from(i)).collect(),
                (0..50).map(|i| 1e308 * f64::from(i % 2)).collect(),
            ),
            with(dense_t, dense_h),
        ];
        for log in &cases {
            assert_eq!(find_cut(log), None);
        }
        // And says why: an empty log holds no track; one sample, times all equal, not numbers, or
        // a lifetime apart are too few to a window; the dense log reads too fast.
        let why: Vec<_> = cases.iter().map(try_cut).collect();
        assert_eq!(
            why,
            [
                Err(NoCut::NoTrack),
                Err(NoCut::TooSparse),
                Err(NoCut::TooSparse),
                Err(NoCut::TooSparse),
                Err(NoCut::TooSparse),
                Err(NoCut::TooFast),
            ]
        );
        // A steady climb logged at 5 Hz is too sparse, at 20 Hz never slowing, and a log at rest
        // at 20 Hz never lifts off.
        let (t, h) = climb(100, 0.2);
        assert_eq!(try_cut(&with(t, h)), Err(NoCut::TooSparse));
        let (t, h) = climb(400, 0.05);
        assert_eq!(try_cut(&with(t.clone(), h)), Err(NoCut::NeverSlowed));
        assert_eq!(try_cut(&with(t, vec![0.0; 400])), Err(NoCut::NeverLifted));
        // At the analyzer's fastest rate, 500 Hz, and with intervals a part in a thousand shorter,
        // a window holds 251 samples, the most allowed, and is read; with intervals 0.6% or 2%
        // shorter it holds 252 or 256 and is refused.
        assert_eq!(most_in(SPEED_WINDOW_S), 251);
        for (dt, held, why) in [
            (readings::MIN_INTERVAL_S, 251, NoCut::NeverSlowed),
            (readings::MIN_INTERVAL_S * 0.999, 251, NoCut::NeverSlowed),
            (readings::MIN_INTERVAL_S * 0.994, 252, NoCut::TooFast),
            (readings::MIN_INTERVAL_S * 0.98, 256, NoCut::TooFast),
        ] {
            let (t, h) = climb(1_000, dt);
            let last = t[t.len() - 1];
            let most = t.iter().filter(|&&s| s >= last - SPEED_WINDOW_S).count();
            assert_eq!(most, held, "{dt} s");
            assert_eq!(try_cut(&with(t, h)), Err(why), "{dt} s");
        }
        // A log of channels alone, with no clock of its own, its pressure channel the track: emptied,
        // its times or values not numbers, or its values infinite, the track holds no window of
        // samples it can read; its samples 1 µs apart, it reads too fast. An emptied channel is
        // still the log's track, so it is too sparse, where a log with no columns has none.
        let only = (0..60)
            .find_map(|k| channels_only(&holding_its_pad(&flyer.flight(Set::A, k).ok()?)))
            .expect("one of set A's first 60 flights logs pressure");
        let channeled = |change: &dyn Fn(&mut hpr_flightdata::log::Channel)| {
            let mut log = only.clone();
            for channel in &mut log.channels {
                if channel.quantity == hpr_flightdata::log::Quantity::Pressure {
                    change(channel);
                }
            }
            log
        };
        let refused = [
            channeled(&|c| {
                c.time_s.clear();
                c.values.clear();
            }),
            channeled(&|c| c.time_s.fill(f64::NAN)),
            channeled(&|c| c.values.fill(f64::NAN)),
            channeled(&|c| c.values.fill(f64::INFINITY)),
            channeled(&|c| {
                #[expect(clippy::cast_precision_loss, reason = "small counts")]
                for (i, t) in c.time_s.iter_mut().enumerate() {
                    *t = i as f64 * 1e-6;
                }
            }),
        ];
        let why: Vec<_> = refused.iter().map(try_cut).collect();
        assert_eq!(
            why,
            [
                Err(NoCut::TooSparse),
                Err(NoCut::TooSparse),
                Err(NoCut::TooSparse),
                Err(NoCut::TooSparse),
                Err(NoCut::TooFast),
            ]
        );
    }

    /// A forward model that flies as the flight's own does but refuses each flight `refuses`
    /// takes, by the time it is flown to.
    struct Refusing<'a, 'b> {
        inner: &'a mut Flown<'b>,
        refuses: fn(f64) -> bool,
    }

    impl Forward for Refusing<'_, '_> {
        fn fly(
            &mut self,
            p: &fit::Parameters,
            until_s: f64,
        ) -> Result<crate::residuals::Simulated, String> {
            if (self.refuses)(until_s) {
                return Err("refused".to_owned());
            }
            self.inner.fly(p, until_s)
        }

        fn fly_sheared(
            &mut self,
            p: &fit::Parameters,
            until_s: f64,
            exponent: f64,
        ) -> Result<crate::residuals::Simulated, String> {
            if (self.refuses)(until_s) {
                return Err("refused".to_owned());
            }
            self.inner.fly_sheared(p, until_s, exponent)
        }
    }

    /// Each variant of [`Unpredicted`] is matched by one case: a log with no cut says why the finder
    /// found none; a boost cut within 2 s of liftoff holds too little to fit; a flight that can't be
    /// flown keeps the fit to what was stated; and a fitted flight that can't be flown to its apogee
    /// reaches none. The flight that predicts is set A's first with a cut. Not pinned: the other
    /// ways a boost holds too little, and a fit refused for its misfit share.
    #[test]
    fn each_refusal_of_a_prediction_names_its_reason() {
        let files = DesignFiles::committed();
        let mut flyer = Flyer::new(DesignFiles::committed());
        let mut tables = BTreeMap::new();
        let (index, flight) = first_cut(&mut flyer, Some);
        let weighed = weighed_factor(Set::A, index);
        let mut flown = Flown::new(&flight.draw, &files, weighed, &mut tables);
        let mut predicted = |log: &FlightLog, refuses: fn(f64) -> bool| {
            let mut forward = Refusing {
                inner: &mut flown,
                refuses,
            };
            predict(
                log,
                |observed| stated_for(Some(observed)),
                Noise::FromResiduals,
                &mut forward,
            )
        };
        let cut = find_cut(&flight.log).expect("the flight is cut");
        assert!(predicted(&flight.log, |_| false).is_ok());
        assert_eq!(
            predicted(&flight.log, |_| true),
            Err(Unpredicted::NotFitted {
                cut,
                misfit_share: None
            })
        );
        assert_eq!(
            predicted(&flight.log, |until_s| until_s >= APOGEE_HORIZON_S),
            Err(Unpredicted::NoApogee(cut))
        );
        // A log at rest, and a short boost: 2 s on the pad at 20 Hz, 0.5 s at 200 m/s², then a
        // coast slowing at 60 m/s².
        let mut log = flight.log.clone();
        log.channels.clear();
        log.vertical_speed_m_s = None;
        log.temperature_k = None;
        log.battery_v = None;
        log.time_s = (0..100).map(|i| f64::from(i) * 0.05).collect();
        log.altitude_m = vec![0.0; 100];
        assert_eq!(
            predicted(&log, |_| false),
            Err(Unpredicted::NoCut(NoCut::NeverLifted))
        );
        log.altitude_m = log
            .time_s
            .iter()
            .map(|&t| match t {
                t if t <= 2.0 => 0.0,
                t if t <= 2.5 => 100.0 * (t - 2.0).powi(2),
                t => 25.0 + 100.0 * (t - 2.5) - 30.0 * (t - 2.5).powi(2),
            })
            .collect();
        let short = find_cut(&log).expect("the short boost is cut");
        assert!(short.time_s < 4.0, "{short:?}");
        assert_eq!(
            predicted(&log, |_| false),
            Err(Unpredicted::NothingToFit(short))
        );
    }

    /// The two one-sided p-values of the sign-flip test of the center `mu`, every pattern of signs
    /// counted: the share of patterns whose sum of `dᵢ − μ` is at most the observed one's, and at
    /// least.
    fn sign_flip_p(differences: &[f64], mu: f64) -> (f64, f64) {
        let n = differences.len();
        let observed: f64 = differences.iter().map(|d| d - mu).sum();
        let (mut low, mut high) = (0_u32, 0_u32);
        for pattern in 0..(1_u32 << n) {
            let sum: f64 = differences
                .iter()
                .enumerate()
                .map(|(i, d)| {
                    if pattern & (1 << i) == 0 {
                        d - mu
                    } else {
                        mu - d
                    }
                })
                .sum();
            low += u32::from(sum <= observed);
            high += u32::from(sum >= observed);
        }
        let all = f64::from(1_u32 << n);
        (f64::from(low) / all, f64::from(high) / all)
    }

    /// Up to 5 differences no pattern of signs is rare enough at 95%: the whole line. At 6 the
    /// interval runs from the least to the greatest, holding the center with probability
    /// `1 − 2/64`. At 7 and 9 each end is where the test, every pattern counted, first rejects at
    /// 2.5% a side: a center just inside holds both p-values above 2.5%, one just outside doesn't.
    #[test]
    fn the_sign_flip_interval_is_the_tests_inversion() {
        let five = [1.0, -2.0, 3.5, 0.25, 7.0];
        assert_eq!(
            sign_flip_interval(&five, 0.95),
            Some((f64::NEG_INFINITY, f64::INFINITY))
        );
        let six = [1.0, -2.0, 3.5, 0.25, 7.0, -0.5];
        assert_eq!(sign_flip_interval(&six, 0.95), Some((-2.0, 7.0)));
        for differences in [
            vec![-3.1, 0.4, 2.2, -0.7, 5.3, 1.9, -1.2],
            vec![0.3, -4.2, 1.1, 2.7, -0.2, 3.3, 6.1, -2.4, 0.9],
        ] {
            let (low, high) = sign_flip_interval(&differences, 0.95).expect("an interval");
            assert!(low.is_finite() && high.is_finite() && low < high);
            let step = 1e-9;
            for (mu, inside) in [
                (low + step, true),
                (high - step, true),
                (low - step, false),
                (high + step, false),
            ] {
                let (p_low, p_high) = sign_flip_p(&differences, mu);
                assert_eq!(
                    p_low > 0.025 && p_high > 0.025,
                    inside,
                    "{differences:?} at {mu}: p {p_low}, {p_high}"
                );
            }
        }
        assert_eq!(sign_flip_interval(&[], 0.95), None);
        assert_eq!(sign_flip_interval(&[1.0, f64::NAN], 0.95), None);
        assert_eq!(sign_flip_interval(&six, 1.0), None);
    }

    /// On 20,000 draws of 7 differences from a symmetric distribution about 0.3 (a uniform one, on
    /// a fixed stream), the interval holds the center about `1 − 6/128 = 95.3%` of the time:
    /// within 0.8 points, five standard errors. Narrowed by one subset mean a side it would hold
    /// it `1 − 8/128 = 93.75%` of the time, which the band excludes.
    #[test]
    fn the_sign_flip_interval_covers_as_it_states() {
        let mut draw = draws();
        let trials = 20_000;
        let mut held = 0_u32;
        for _ in 0..trials {
            let differences: Vec<f64> = (0..7).map(|_| 0.3 + draw() / 2_500.0).collect();
            let (low, high) = sign_flip_interval(&differences, 0.95).expect("an interval");
            held += u32::from(low <= 0.3 && 0.3 <= high);
        }
        let share = f64::from(held) / f64::from(trials);
        assert!((share - (1.0 - 6.0 / 128.0)).abs() < 0.008, "held {share}");
        assert!(share > 1.0 - 8.0 / 128.0 + 0.008, "held {share}");
    }

    /// The quantile's rank: 2.5% and 97.5% of 10,000 are ranks 250 and 9,750 (as `(1 − 0.95)/2`
    /// computes them too, a hair above 0.025), a share between two ranks takes the higher, a share
    /// of 0 takes the first rank (clamped up from 0) and a share of 1 the last.
    #[test]
    fn the_percentile_rank_is_the_smallest_reaching_the_share() {
        assert_eq!(percentile_rank(0.025, 10_000), 250);
        assert_eq!(percentile_rank((1.0 - 0.95) / 2.0, 10_000), 250);
        assert_eq!(percentile_rank(1.0 - (1.0 - 0.95) / 2.0, 10_000), 9_750);
        assert_eq!(percentile_rank(0.5, 3), 2);
        assert_eq!(percentile_rank(0.0001, 100), 1);
        assert_eq!(percentile_rank(0.0, 100), 1);
        assert_eq!(percentile_rank(1.0, 100), 100);
    }

    /// Exact cases, whatever the stream draws. One difference: every resample is it. Equal ones:
    /// the same. Two, `a` and `b`: a resample's mean is `a` a quarter of the time, so both 2.5%
    /// tails sit on the ends. Four zeros and a 10: a resample's mean is 2k for k ~ Binomial(5, 1/5),
    /// P(k ≤ 2) = 0.942 and P(k ≤ 3) = 0.9933, so the 97.5% quantile is 6 and the 2.5% one is 0
    /// (P(k = 0) = 0.328); on 10,000 resamples each share sits more than 11 standard errors from 97.5%.
    #[test]
    fn the_paired_bootstrap_takes_the_percentiles() {
        for seed in [1, 7, 2_026] {
            assert_eq!(
                paired_bootstrap_interval(&[3.5], 0.95, 10_000, seed),
                Some((3.5, 3.5))
            );
            assert_eq!(
                paired_bootstrap_interval(&[-1.25; 6], 0.95, 10_000, seed),
                Some((-1.25, -1.25))
            );
            assert_eq!(
                paired_bootstrap_interval(&[-2.0, 5.0], 0.95, 10_000, seed),
                Some((-2.0, 5.0))
            );
            assert_eq!(
                paired_bootstrap_interval(&[0.0, 0.0, 10.0, 0.0, 0.0], 0.95, 10_000, seed),
                Some((0.0, 6.0))
            );
        }
        assert_eq!(paired_bootstrap_interval(&[], 0.95, 10_000, 1), None);
        assert_eq!(paired_bootstrap_interval(&[1.0], 0.95, 0, 1), None);
        assert_eq!(paired_bootstrap_interval(&[1.0], 1.0, 10_000, 1), None);
        assert_eq!(
            paired_bootstrap_interval(&[1.0, f64::NAN], 0.95, 10, 1),
            None
        );
        // Finite differences whose sum overflows.
        assert_eq!(paired_bootstrap_interval(&[f64::MAX; 3], 0.95, 10, 1), None);
    }

    /// On 2 resamples the 2.5% point is rank 1, the lower mean, and the 97.5% point rank 2, the
    /// higher: an off-by-one in the rank would put both ends on one mean. Seed 3 draws two
    /// different resample means of these two differences (a resample's mean is −2, 1.5 or 5).
    #[test]
    fn the_paired_bootstrap_takes_each_rank_from_the_sorted_means() {
        let (low, high) = paired_bootstrap_interval(&[-2.0, 5.0], 0.95, 2, 3).expect("an interval");
        assert!(low < high, "{low}, {high}");
        for end in [low, high] {
            assert!([-2.0, 1.5, 5.0].contains(&end), "{end}");
        }
    }

    /// Same differences and seed, same interval bit for bit; another seed moves it a little.
    #[test]
    fn the_paired_bootstrap_is_its_seeds() {
        let differences = [-3.1, 0.4, 2.2, -0.7, 5.3, 1.9, -1.2, 0.8, -2.6, 4.4];
        let one = paired_bootstrap_interval(&differences, 0.95, 2_000, 11).expect("an interval");
        let again = paired_bootstrap_interval(&differences, 0.95, 2_000, 11).expect("an interval");
        let other = paired_bootstrap_interval(&differences, 0.95, 2_000, 12).expect("an interval");
        assert_eq!(
            (one.0.to_bits(), one.1.to_bits()),
            (again.0.to_bits(), again.1.to_bits())
        );
        assert_ne!(one, other);
        assert!(one.0 < 0.74 && 0.74 < one.1, "{one:?} holds the mean");
    }

    /// On 2,000 draws of 40 differences from a symmetric distribution about 0.3 (a uniform one, on
    /// a fixed stream), the 95% interval holds the center 92% to 96.5% of the time: the percentile
    /// interval's coverage on 40 is near its level. Against 95% the band runs about 6 standard
    /// errors of the share below and 3 above. Taking a 90% interval instead held it 89.25% of the
    /// time, outside the band (a probe, run once).
    #[test]
    fn the_paired_bootstrap_covers_near_its_level() {
        let mut draw = draws();
        let trials = 2_000;
        let mut held = 0_u32;
        for trial in 0..trials {
            let differences: Vec<f64> = (0..40).map(|_| 0.3 + draw() / 2_500.0).collect();
            let (low, high) =
                paired_bootstrap_interval(&differences, 0.95, 1_000, trial).expect("an interval");
            held += u32::from(low <= 0.3 && 0.3 <= high);
        }
        let share = f64::from(held) / 2_000.0;
        assert!((0.92..=0.965).contains(&share), "held {share}");
    }

    /// A barometer's log every 0.05 s whose height stalls in the coast, as NDRT 2020's does
    /// (RocketPy's flight data, its altitude rising far slower than before and after for about
    /// three samples every 0.65 s): 0.3 m of noise (a standard deviation) on every sample, on the
    /// pad until 3.0 s, a climb at 60 m/s² for 2.8 s to 168 m/s, then a coast in gravity alone.
    /// From burnout on, three samples in every thirteen rise at a third of the true height's
    /// rate. The reading then keeps that lag, or with `catch_up` makes it up over the next three
    /// samples. Either way the window's speed swings down and back up by more than the cut's fall
    /// all through the coast.
    fn stalling_log(stalls: bool, catch_up: bool) -> FlightLog {
        stalling_log_of(60.0, 2.8, 0.0, stalls, catch_up)
    }

    /// The height a steady net push of `climb_m_s2` for `burn_s`, then gravity alone, reaches by
    /// `tau` after ignition, m, losing `drag_per_m v²` to drag, 1/m: in closed form, up and back
    /// down.
    fn height_after_m(climb_m_s2: f64, burn_s: f64, drag_per_m: f64, tau: f64) -> f64 {
        let (a, g, k) = (
            climb_m_s2,
            hpr_core::gravity::STANDARD_GRAVITY_MPS2,
            drag_per_m,
        );
        let (burning, coast) = (tau.clamp(0.0, burn_s), (tau - burn_s).max(0.0));
        if k == 0.0 {
            return 0.5 * a * burning * burning + a * burn_s * coast - 0.5 * g * coast * coast;
        }
        let boosted = ((a * k).sqrt() * burning).cosh().ln() / k;
        if coast == 0.0 {
            return boosted;
        }
        let burnout_m_s = burnout_speed_m_s(a, burn_s, k);
        let rate = (g * k).sqrt();
        let up = (burnout_m_s * (k / g).sqrt()).atan();
        let left = up - rate * coast;
        let climbed = if left > 0.0 {
            (left.cos() / up.cos()).ln()
        } else {
            -up.cos().ln() - left.cosh().ln()
        };
        boosted + climbed / k
    }

    /// The apogee of [`height_after_m`]'s climb, m.
    fn apogee_after_m(climb_m_s2: f64, burn_s: f64, drag_per_m: f64) -> f64 {
        let (g, k) = (hpr_core::gravity::STANDARD_GRAVITY_MPS2, drag_per_m);
        let boosted = height_after_m(climb_m_s2, burn_s, k, burn_s);
        if k == 0.0 {
            return boosted + (climb_m_s2 * burn_s).powi(2) / (2.0 * g);
        }
        boosted + (1.0 + k * burnout_speed_m_s(climb_m_s2, burn_s, k).powi(2) / g).ln() / (2.0 * k)
    }

    /// The speed of [`height_after_m`]'s climb at burnout, m/s, with drag.
    fn burnout_speed_m_s(climb_m_s2: f64, burn_s: f64, drag_per_m: f64) -> f64 {
        (climb_m_s2 / drag_per_m).sqrt() * ((climb_m_s2 * drag_per_m).sqrt() * burn_s).tanh()
    }

    /// [`stalling_log`]'s flight climbing at `climb_m_s2` for `burn_s`, losing `drag_per_m v²` to
    /// drag, 1/m.
    fn stalling_log_of(
        climb_m_s2: f64,
        burn_s: f64,
        drag_per_m: f64,
        stalls: bool,
        catch_up: bool,
    ) -> FlightLog {
        const STEP_S: f64 = 0.05;
        let mut draw = draws();
        let mut time_s = Vec::new();
        let mut altitude_m = Vec::new();
        let (mut lag_m, mut previous_m, mut back_m) = (0.0_f64, 0.0_f64, 0.0_f64);
        for i in 0..500_u32 {
            let t = f64::from(i) * STEP_S;
            let tau = (t - 3.0).max(0.0);
            let h = height_after_m(climb_m_s2, burn_s, drag_per_m, tau);
            if stalls && tau > burn_s {
                if i % 13 < 3 {
                    lag_m += (h - previous_m) * 2.0 / 3.0;
                    back_m = lag_m / 3.0;
                } else if catch_up && i % 13 < 6 {
                    lag_m -= back_m;
                }
            }
            previous_m = h;
            let noise = draw() / 2_500.0 * 0.3 * 3.0_f64.sqrt();
            time_s.push(t);
            altitude_m.push(h - lag_m + noise);
        }
        FlightLog {
            format: hpr_flightdata::log::LogFormat::GenericTable,
            logger: "a test's".to_owned(),
            serial_number: None,
            firmware: None,
            flight_number: None,
            stated: hpr_flightdata::log::Stated::default(),
            time_s,
            altitude_m,
            vertical_speed_m_s: None,
            temperature_k: None,
            battery_v: None,
            channels: Vec::new(),
            events: Vec::new(),
            notes: Vec::new(),
        }
    }

    /// A barometer stalling in the coast doesn't read a new climb ([#1771][i1771]).
    /// [`stalling_log`]'s flight that keeps its lag is cut at its clean log's sample, and the one
    /// that catches up within three samples of it; each top is read within [`SPEED_WINDOW_S`] of
    /// the clean log's (the catching-up log's top is its catch-up's overshoot, faster than the
    /// clean log's). The rule for a fall that climbs back reads the top again only for a top
    /// whose line reached back to the pad, and these tops are read far above it. With that rule
    /// reading every fall's climb back (main at 865619f0) the coast's swings read a new top at
    /// each stall: the log that keeps its lag was cut at 19.65 s, its top 50.8 m/s at 18.1 s,
    /// 3.3 s before its apogee (run once, not committed). So was NDRT 2020's log, 3.1 s before
    /// its apogee, where its committed report cuts it at 7.39 s.
    ///
    /// [i1771]: https://github.com/nrdptel/fusionspace-eridanus/issues/1771
    #[test]
    fn a_barometer_stalling_in_the_coast_is_not_a_new_climb() {
        let clean = try_cut(&stalling_log(false, false)).expect("the clean log is cut");
        for (catch_up, samples) in [(false, 0), (true, 3)] {
            let stalled = try_cut(&stalling_log(true, catch_up)).expect("the stalling log is cut");
            assert!(
                stalled.index.abs_diff(clean.index) <= samples,
                "catching up {catch_up}: {stalled:?}, clean {clean:?}"
            );
            assert!(
                (stalled.top_speed_s - clean.top_speed_s).abs() <= SPEED_WINDOW_S,
                "catching up {catch_up}: top read at {} s, the clean log's at {} s",
                stalled.top_speed_s,
                clean.top_speed_s
            );
        }
    }

    /// Bad samples near ignition at any rate and in any run, [#1771][i1771]'s sweep. A form of the
    /// rule for a fall that climbs back that asked for the window to hold where the line last
    /// stood still lost these three, each cut early with a bad top; each is cut where its clean log
    /// is. Six samples 40 m low from 2.65 s and seven 60 m low from 3.0 s, across ignition, on the
    /// 80 m/s flight of [`a_bad_sample_on_the_pad_is_not_the_top_speed`]; five 15 m low from
    /// 2.95 s on its 160 m/s² climb for 0.5 s.
    ///
    /// The sweep then flies those six flights every 0.1, 0.07 (ignition between samples), 0.05 and
    /// 0.02 s, with 1 to 8 bad samples side by side, up and down by the flight's bad meters, from
    /// 2.40 to 3.15 s: 6,144 logs. Every log with every bad sample on the pad is cut where its
    /// clean log is or refused as transonic. Measured: 5,474 cut where the clean log is and 467
    /// refused as transonic; of those with bad samples reaching ignition, 163 are refused as
    /// [`NoCut::TopFromPad`] and 40 cut elsewhere, 13 early and 27 late (the test prints them),
    /// pinned as bounds, and the 5,474 as a floor: a change that loses #1441's protection fails
    /// here, as the form above did. Before a low run on the pad was moved back to it
    /// ([#2004][i2004]), 5,257 were cut there and 684 refused as transonic. When only the window's later half checked the top
    /// ([#1767][i1767]), 21 were refused and 182 cut elsewhere, 155 early and 27 late; the window
    /// after the top ([#1979][i1979]) refuses 142 of those 155.
    /// Before the pad followed the line down and [`NoCut::TopFromPad`] ([#1767][i1767]), 5,174
    /// were cut where the clean log is, and 24 with every bad sample on the pad (runs of five or
    /// more 60 m high on the two hardest climbs) and 262 reaching ignition were cut elsewhere; the
    /// 40 still cut elsewhere are open ([#1774][i1774]).
    ///
    /// [i1767]: https://github.com/nrdptel/fusionspace-eridanus/issues/1767
    /// [i1774]: https://github.com/nrdptel/fusionspace-eridanus/issues/1774
    /// [i1771]: https://github.com/nrdptel/fusionspace-eridanus/issues/1771
    /// [i1979]: https://github.com/nrdptel/fusionspace-eridanus/issues/1979
    /// [i2004]: https://github.com/nrdptel/fusionspace-eridanus/issues/2004
    #[test]
    fn bad_samples_near_ignition_at_any_rate_keep_the_clean_cut() {
        let g = hpr_core::gravity::STANDARD_GRAVITY_MPS2;
        let tail_off = move |tau: f64| g / 1.05 * (4.95 - tau);
        let constant = |_tau: f64| 40.0;
        let hard = |_tau: f64| 80.0;
        let harder = |_tau: f64| 160.0;
        /// The net push, as a function of the time since ignition.
        type Climb<'a> = &'a dyn Fn(f64) -> f64;
        // (what, net push, burn, bad meters, bad from, how many side by side, sample interval)
        let named: [(&str, Climb, f64, f64, f64, u32, f64); 3] = [
            ("80 m/s, six", &constant, 2.0, -40.0, 2.65, 6, 0.05),
            (
                "80 m/s, seven across ignition",
                &constant,
                2.0,
                -60.0,
                3.0,
                7,
                0.05,
            ),
            (
                "160 m/s² for 0.5 s, five",
                &harder,
                0.5,
                -15.0,
                2.95,
                5,
                0.05,
            ),
        ];
        for (what, climb, burn_s, bad_m, at_s, run, step_s) in named {
            let clean = try_cut(&pad_bad_log(climb, burn_s, 0.0, false, 0.0, 0, step_s))
                .unwrap_or_else(|why| panic!("{what}, clean: refused, {why:?}"));
            let bad = try_cut(&pad_bad_log(climb, burn_s, bad_m, false, at_s, run, step_s));
            assert!(
                bad.as_ref().is_ok_and(|cut| cut.index == clean.index),
                "{what}: {bad:?}, clean {clean:?}"
            );
        }
        // (what, net push, burn, bad meters, a step that stays)
        let flights: [(&str, Climb, f64, f64, bool); 6] = [
            ("80 m/s", &constant, 2.0, 45.0, false),
            ("50 m/s", &constant, 1.25, 30.0, false),
            ("the tail-off", &tail_off, 6.0, 100.0, false),
            ("80 m/s, a step", &constant, 2.0, 15.0, true),
            ("80 m/s² for 1 s", &hard, 1.0, 60.0, false),
            ("160 m/s² for 0.5 s", &harder, 0.5, 60.0, false),
        ];
        let (mut logs, mut same, mut transonic, mut on_pad, mut into_climb) = (0, 0, 0, 0, 0);
        let (mut from_pad, mut into_early, mut into_late) = (0, 0, 0);
        for step_s in [0.1, 0.07, 0.05, 0.02] {
            for (what, climb, burn_s, bad_m, stays) in flights {
                let clean = try_cut(&pad_bad_log(climb, burn_s, 0.0, false, 0.0, 0, step_s))
                    .unwrap_or_else(|why| panic!("{what} every {step_s} s, clean: {why:?}"));
                for run in 1..=8_u32 {
                    for sign in [1.0, -1.0] {
                        for k in 0..16_u32 {
                            let at_s = 2.4 + 0.05 * f64::from(k);
                            logs += 1;
                            let log =
                                pad_bad_log(climb, burn_s, sign * bad_m, stays, at_s, run, step_s);
                            let reaching = stays || at_s + f64::from(run) * step_s > 3.0 - 1e-9;
                            match try_cut(&log) {
                                Ok(cut) if cut.index == clean.index => same += 1,
                                Err(NoCut::Transonic { .. }) => transonic += 1,
                                Err(NoCut::TopFromPad { .. }) if reaching => from_pad += 1,
                                found if reaching => {
                                    into_climb += 1;
                                    if let Ok(cut) = found {
                                        if cut.index < clean.index {
                                            into_early += 1;
                                        } else {
                                            into_late += 1;
                                        }
                                    }
                                }
                                _ => on_pad += 1,
                            }
                        }
                    }
                }
            }
        }
        println!(
            "{logs} logs with bad samples near ignition: {same} cut where the clean log is, \
             {transonic} refused as transonic; with them reaching ignition, {from_pad} refused for \
             a top read across the pad and {into_climb} cut elsewhere or refused otherwise \
             ({into_early} cut early, {into_late} late); {on_pad} with every bad sample on the pad \
             cut elsewhere or refused otherwise"
        );
        assert!(
            on_pad == 0 && same >= 5474 && into_climb <= 40 && transonic <= 467 && from_pad <= 163,
            "{on_pad} on the pad, {into_climb} reaching, {from_pad} refused for a top read across \
             the pad"
        );
    }

    /// What drag takes off a small rocket's climb, a share of `v²`, 1/m: a 54 mm (2.1 in) rocket of
    /// 1 kg (2.2 lb) at a drag coefficient of 0.5 in sea-level air loses `v² / 1,430 m`.
    const SMALL_DRAG_PER_M: f64 = 1.0 / 1_430.0;

    /// The same for a 98 mm (3.9 in) rocket of 10 kg (22 lb): `v² / 4,330 m`.
    const LARGE_DRAG_PER_M: f64 = 1.0 / 4_330.0;

    /// A hand-built climb: a steady net push for a burn, then gravity alone, straight up in no
    /// wind, losing `drag_per_m v²` to drag.
    #[derive(Debug, Clone, Copy)]
    struct Climb {
        push_m_s2: f64,
        burn_s: f64,
        drag_per_m: f64,
    }

    /// A [`Climb`] as a fit's forward model. The impulse's scale, the burn's length and the mass
    /// scale the push, and drag takes `(drag's scale × told_per_m - missing_per_m) v²` off it.
    struct Climber {
        climb: Climb,
        told_per_m: f64,
        missing_per_m: f64,
    }

    impl Climber {
        /// The model told a drag `off` of the climb's own too high; for a climb with no drag,
        /// `off` of [`SMALL_DRAG_PER_M`].
        fn told(climb: Climb, off: f64) -> Self {
            let (told_per_m, missing_per_m) = if climb.drag_per_m > 0.0 {
                ((1.0 + off) * climb.drag_per_m, 0.0)
            } else {
                (SMALL_DRAG_PER_M, (1.0 - off) * SMALL_DRAG_PER_M)
            };
            Self {
                climb,
                told_per_m,
                missing_per_m,
            }
        }
    }

    impl Forward for Climber {
        fn fly(
            &mut self,
            p: &fit::Parameters,
            until_s: f64,
        ) -> Result<crate::residuals::Simulated, String> {
            const STEP_S: f64 = 0.01;
            const SUBSTEPS: u32 = 2;
            let g = hpr_core::gravity::STANDARD_GRAVITY_MPS2;
            if !(p.impulse_scale > 0.0 && p.burn_time_scale > 0.0 && p.mass_scale > 0.0) {
                return Err("no push".to_owned());
            }
            let burn_s = self.climb.burn_s * p.burn_time_scale;
            let push_m_s2 =
                (self.climb.push_m_s2 + g) * p.impulse_scale / (p.burn_time_scale * p.mass_scale);
            let drag_per_m = self.told_per_m * p.drag_scale - self.missing_per_m;
            let gained = |t: f64, v: f64| {
                let push = if t < burn_s { push_m_s2 } else { 0.0 };
                push - g - drag_per_m * v * v.abs()
            };
            let (mut v, mut h) = (0.0_f64, 0.0_f64);
            let mut heights = Vec::new();
            let mut t = 0.0;
            while t <= until_s + 2.0 * STEP_S {
                heights.push(h);
                let dt = STEP_S / f64::from(SUBSTEPS);
                for j in 0..SUBSTEPS {
                    let a = gained(t + (f64::from(j) + 0.5) * dt, v);
                    h += v * dt + 0.5 * a * dt * dt;
                    v += a * dt;
                }
                if h < 0.0 {
                    (h, v) = (0.0, 0.0);
                }
                t += STEP_S;
            }
            let heights = std::cell::RefCell::new(heights.into_iter());
            // Asked for each 0.01 s in turn, from 0.
            Ok(crate::residuals::tests_support::simulated_of(
                until_s,
                |_| (heights.borrow_mut().next().unwrap_or(0.0), 0.0, 0.0),
            ))
        }

        fn fly_sheared(
            &mut self,
            p: &fit::Parameters,
            until_s: f64,
            _exponent: f64,
        ) -> Result<crate::residuals::Simulated, String> {
            self.fly(p, until_s)
        }
    }

    /// A range of percentages, each the least and the most: none yet where the least is over the
    /// most.
    type Percents = (f64, f64);

    const NO_PERCENTS: Percents = (f64::INFINITY, f64::NEG_INFINITY);

    fn wider(a: Percents, b: Percents) -> Percents {
        (a.0.min(b.0), a.1.max(b.1))
    }

    /// Whether `held` holds a range, and from `least` to `most` at the widest.
    fn within(held: Percents, least: f64, most: f64) -> bool {
        least <= held.0 && held.0 <= held.1 && held.1 <= most
    }

    /// How far a set of logs' predicted apogees stand from their clean logs', percent.
    #[derive(Debug, Clone, Copy)]
    struct ApogeeMoves {
        /// The logs, and those of them whose cut was refused.
        logs: usize,
        refused: usize,
        /// Logs whose cut moved from the clean log's sample, and by how much, s.
        moved: usize,
        by_s: (f64, f64),
        /// The clean log, cut where the bad log is: what moving the cut does alone.
        cut_alone: Percents,
        /// The moved logs whose clean log holds too little to fit up to that cut.
        cut_alone_too_short: usize,
        /// The moved logs themselves: the moved cut, and the bad readings the fit still reads.
        moved_as_logged: Percents,
        /// The moved logs with no prediction.
        moved_unpredicted: usize,
        /// The same for the logs cut at the clean sample.
        at_clean: usize,
        at_clean_as_logged: Percents,
        at_clean_unpredicted: usize,
        /// Of the logs with no prediction, those the fit refused ([`Unpredicted::NotFitted`]).
        not_fitted: usize,
        /// The clean logs' own predictions against their climbs' true apogees, with the drag told
        /// right.
        clean_off: Percents,
    }

    impl ApogeeMoves {
        const NONE: Self = Self {
            logs: 0,
            refused: 0,
            moved: 0,
            by_s: NO_PERCENTS,
            cut_alone: NO_PERCENTS,
            cut_alone_too_short: 0,
            moved_as_logged: NO_PERCENTS,
            moved_unpredicted: 0,
            at_clean: 0,
            at_clean_as_logged: NO_PERCENTS,
            at_clean_unpredicted: 0,
            not_fitted: 0,
            clean_off: NO_PERCENTS,
        };

        fn with(self, o: Self) -> Self {
            Self {
                logs: self.logs + o.logs,
                refused: self.refused + o.refused,
                moved: self.moved + o.moved,
                by_s: wider(self.by_s, o.by_s),
                cut_alone: wider(self.cut_alone, o.cut_alone),
                cut_alone_too_short: self.cut_alone_too_short + o.cut_alone_too_short,
                moved_as_logged: wider(self.moved_as_logged, o.moved_as_logged),
                moved_unpredicted: self.moved_unpredicted + o.moved_unpredicted,
                at_clean: self.at_clean + o.at_clean,
                at_clean_as_logged: wider(self.at_clean_as_logged, o.at_clean_as_logged),
                at_clean_unpredicted: self.at_clean_unpredicted + o.at_clean_unpredicted,
                not_fitted: self.not_fitted + o.not_fitted,
                clean_off: wider(self.clean_off, o.clean_off),
            }
        }

        /// Every cut log's prediction, its cut moved or not.
        fn as_logged(&self) -> Percents {
            wider(self.moved_as_logged, self.at_clean_as_logged)
        }

        fn unpredicted(&self) -> usize {
            self.moved_unpredicted + self.at_clean_unpredicted
        }
    }

    /// `bad`'s logs, each against `clean`'s prediction, through `forward`. Each cut falls after
    /// burnout.
    fn apogee_moves(
        clean: &FlightLog,
        bad: &mut dyn Iterator<Item = FlightLog>,
        forward: &mut Climber,
        true_apogee_m: Option<f64>,
    ) -> ApogeeMoves {
        let stated = |seen: &Observations| stated_for(Some(seen));
        let noise = Noise::FromResiduals;
        let clean_cut = try_cut(clean).expect("the clean log is cut");
        let burnout_s = 3.0 + forward.climb.burn_s;
        assert!(clean_cut.time_s > burnout_s, "{clean_cut:?}");
        let of_clean = predict(clean, stated, noise, forward)
            .expect("the clean log is predicted")
            .apogee_above_pad_m;
        let off = |p: Prediction| 100.0 * (p.apogee_above_pad_m / of_clean - 1.0);
        let at = |range: &mut Percents, percent: f64| *range = wider(*range, (percent, percent));
        // Many bad logs are cut at the same sample, where the clean log's prediction is the same.
        let mut alone = BTreeMap::new();
        let mut all = ApogeeMoves::NONE;
        if let Some(apogee_m) = true_apogee_m {
            at(&mut all.clean_off, 100.0 * (of_clean / apogee_m - 1.0));
        }
        for log in bad {
            all.logs += 1;
            let Ok(cut) = try_cut(&log) else {
                all.refused += 1;
                continue;
            };
            assert!(cut.time_s > burnout_s, "{cut:?}, burnout at {burnout_s} s");
            let logged = predict(&log, stated, noise, forward);
            all.not_fitted += usize::from(matches!(logged, Err(Unpredicted::NotFitted { .. })));
            let logged = logged.ok().map(off);
            if cut.index == clean_cut.index {
                all.at_clean += 1;
                match logged {
                    Some(percent) => at(&mut all.at_clean_as_logged, percent),
                    None => all.at_clean_unpredicted += 1,
                }
                continue;
            }
            all.moved += 1;
            at(&mut all.by_s, cut.time_s - clean_cut.time_s);
            match logged {
                Some(percent) => at(&mut all.moved_as_logged, percent),
                None => all.moved_unpredicted += 1,
            }
            let percent = *alone.entry(cut.index).or_insert_with(|| {
                let seen = match read_at(clean, cut, 0) {
                    Ok(seen) => seen,
                    Err(Unpredicted::NothingToFit(_)) => return None,
                    Err(why) => panic!("the clean log up to {cut:?}: {why:?}"),
                };
                let found = predict_from(cut, &seen, stated, noise, forward);
                Some(off(
                    found.expect("the clean log is predicted from the moved cut")
                ))
            });
            match percent {
                Some(percent) => at(&mut all.cut_alone, percent),
                None => all.cut_alone_too_short += 1,
            }
        }
        all
    }

    /// What a cut moved within the coast does to the predicted apogee ([#2004][i2004],
    /// [#1774][i1774]): each log is fitted up to its cut and flown on by [`predict`], with
    /// [`Climber`] as the forward model and the fit told a drag right, 20% too high and 20% too low,
    /// and set against its clean log's prediction told the same. Every cut falls after burnout. The
    /// sets:
    ///
    /// - runs of bad readings 8 to 60 m low, and as many high, that reach past ignition, sampled
    ///   every 0.1 and 0.05 s, on six climbs to 79 to 194 m/s with a small or a large rocket's drag;
    ///   and the same runs ending by ignition;
    /// - [`stalling_log`]'s stalls after six burns of 0.3 to 2.8 s, with a small rocket's drag and
    ///   with none;
    /// - the logs of [`bad_samples_near_ignition_at_any_rate_keep_the_clean_cut`]'s hardest climb,
    ///   160 m/s² for 0.5 s with readings 60 m off and no drag, which hold all 40 that test finds
    ///   cut elsewhere.
    ///
    /// Moving the cut alone, the clean log read up to the bad log's cut, moves the apogee by 2.1%
    /// low to 2.6% high: the fit still reads a coast. Some of the low runs are cut so early that the
    /// clean log holds too little to fit up to there either. The bad readings themselves, which the fit
    /// reads too, move it more: low runs past ignition by 3.0% low to 13.1% high, high ones by
    /// 12.0% low to 2.3% high, and the fit refuses some of each. It refuses each of the 40. A
    /// stalled barometer that keeps its lag reads every later height low, its apogee too, so its
    /// logs' predictions stand up to 27.5% under the clean log's, at the clean log's cut as well.
    /// Runs all on the pad move no cut; the fit alone reads those 3.0% low to 4.2% high. The clean
    /// logs' own predictions, told the drag right, stand within 0.8% of their climbs' apogees in
    /// closed form. The test prints each range and pins those here, rounded outward, some a tenth of a
    /// point wider. The climbs go straight up with their drag known to 20%, so a real flight's move
    /// may be larger, and other climbs can move the cut further.
    ///
    /// [i1774]: https://github.com/nrdptel/fusionspace-eridanus/issues/1774
    /// [i2004]: https://github.com/nrdptel/fusionspace-eridanus/issues/2004
    #[test]
    fn a_moved_cut_moves_the_predicted_apogee_little_and_the_bad_readings_more() {
        // How far off the drag the fit is told, a share of it.
        const OFF: [f64; 3] = [0.0, 0.2, -0.2];
        const LOW: [f64; 4] = [-60.0, -30.0, -15.0, -8.0];
        const HIGH: [f64; 4] = [8.0, 15.0, 30.0, 60.0];
        const LENGTHS: [u32; 5] = [1, 2, 4, 6, 8];
        let climb = |push_m_s2: f64, burn_s: f64, drag_per_m: f64| Climb {
            push_m_s2,
            burn_s,
            drag_per_m,
        };
        let flights = [
            climb(640.0, 0.125, SMALL_DRAG_PER_M),
            climb(160.0, 0.5, SMALL_DRAG_PER_M),
            climb(200.0, 1.0, SMALL_DRAG_PER_M),
            climb(100.0, 2.0, SMALL_DRAG_PER_M),
            climb(100.0, 2.0, LARGE_DRAG_PER_M),
            climb(60.0, 3.0, LARGE_DRAG_PER_M),
        ];
        let burnout_m_s = flights.map(|c| burnout_speed_m_s(c.push_m_s2, c.burn_s, c.drag_per_m));
        println!("burnout speeds, m/s: {burnout_m_s:.1?}");
        assert!(burnout_m_s.iter().all(|v| (79.0..=194.5).contains(v)));
        // A clean log's true apogee, asked only where the drag is told right: the model is then the
        // log's own climb.
        let truth = |c: Climb, off: f64| {
            (off == 0.0).then(|| apogee_after_m(c.push_m_s2, c.burn_s, c.drag_per_m))
        };
        // Runs of bad readings, those whose last is before ignition or the others.
        let runs = |c: Climb,
                    off: f64,
                    step_s: f64,
                    on_pad: bool,
                    offs: &[f64],
                    lengths: &[u32],
                    starts: &[f64]| {
            let push = |_tau: f64| c.push_m_s2;
            let made = |bad_m: f64, at_s: f64, run: u32| {
                let drag = c.drag_per_m;
                pad_bad_log_seeded(&push, c.burn_s, bad_m, false, at_s, run, step_s, 0, drag)
            };
            let made = &made;
            let mut bad = offs.iter().flat_map(|&bad_m| {
                lengths.iter().flat_map(move |&run| {
                    starts
                        .iter()
                        .filter(move |&&at_s| {
                            (at_s + f64::from(run) * step_s <= 3.0 + 1e-9) == on_pad
                        })
                        .map(move |&at_s| made(bad_m, at_s, run))
                })
            });
            let clean = made(0.0, 0.0, 0);
            apogee_moves(&clean, &mut bad, &mut Climber::told(c, off), truth(c, off))
        };
        let stalled = |drag_per_m: f64, off: f64| {
            let burns = [
                (150.0, 0.3),
                (150.0, 0.5),
                (150.0, 1.0),
                (60.0, 1.5),
                (60.0, 2.0),
                (60.0, 2.8),
            ];
            burns
                .iter()
                .fold(ApogeeMoves::NONE, |all, &(push_m_s2, burn_s)| {
                    let c = climb(push_m_s2, burn_s, drag_per_m);
                    let made = |stalls: bool, catch_up: bool| {
                        stalling_log_of(push_m_s2, burn_s, drag_per_m, stalls, catch_up)
                    };
                    let mut bad = [false, true]
                        .into_iter()
                        .map(|catch_up| made(true, catch_up));
                    let clean = made(false, false);
                    all.with(apogee_moves(
                        &clean,
                        &mut bad,
                        &mut Climber::told(c, off),
                        truth(c, off),
                    ))
                })
        };
        let every = |step_s: f64, count: u32| -> Vec<f64> {
            (0..count).map(|k| 2.4 + step_s * f64::from(k)).collect()
        };
        let (fine, coarse) = (every(0.05, 16), every(0.1, 12));
        let (runs, stalled, climb, fine, coarse) = (&runs, &stalled, &climb, &fine, &coarse);
        let [low, high, on_pad, stalls, free_stalls, free_sweep] = std::thread::scope(|scope| {
            let mut sets: [Vec<std::thread::ScopedJoinHandle<'_, ApogeeMoves>>; 6] =
                std::array::from_fn(|_| Vec::new());
            for off in OFF {
                for flight in flights {
                    for step_s in [0.1, 0.05] {
                        for (set, bad) in [(0, &LOW), (1, &HIGH)] {
                            sets[set].push(scope.spawn(move || {
                                runs(flight, off, step_s, false, bad, &LENGTHS, coarse)
                            }));
                            sets[2].push(scope.spawn(move || {
                                runs(flight, off, step_s, true, bad, &[2, 6], coarse)
                            }));
                        }
                    }
                }
                sets[3].push(scope.spawn(move || stalled(SMALL_DRAG_PER_M, off)));
                sets[4].push(scope.spawn(move || stalled(0.0, off)));
                for step_s in [0.1, 0.07, 0.05, 0.02] {
                    sets[5].push(scope.spawn(move || {
                        let (bad, lengths) = ([60.0, -60.0], [1, 2, 3, 4, 5, 6, 7, 8]);
                        runs(
                            climb(160.0, 0.5, 0.0),
                            off,
                            step_s,
                            false,
                            &bad,
                            &lengths,
                            fine,
                        )
                    }));
                }
            }
            sets.map(|set| {
                set.into_iter()
                    .map(|worker| worker.join().expect("a worker's assertion failed"))
                    .fold(ApogeeMoves::NONE, ApogeeMoves::with)
            })
        });
        for (what, set) in [
            ("low runs past ignition", low),
            ("high runs past ignition", high),
            ("bad readings on the pad", on_pad),
            ("stalls in the coast", stalls),
            ("stalls in the coast, no drag", free_stalls),
            ("the 160 m/s² sweep, no drag", free_sweep),
        ] {
            println!("{what}: {set:.3?}");
        }
        // The figures the page and the reports' warning quote, rounded outward.
        let moved = [low, high, stalls, free_stalls, free_sweep]
            .into_iter()
            .fold(ApogeeMoves::NONE, ApogeeMoves::with);
        assert!(
            within(moved.by_s, -1.1 - 1e-9, 1.4 + 1e-9) && within(moved.cut_alone, -2.1, 2.6),
            "{moved:?}"
        );
        assert!(
            within(low.as_logged(), -3.1, 13.1) && within(high.as_logged(), -12.0, 2.4),
            "{low:?}, {high:?}"
        );
        assert!(
            within(stalls.as_logged(), -18.5, 0.4) && within(free_stalls.as_logged(), -27.5, 6.5),
            "{stalls:?}, {free_stalls:?}"
        );
        assert!(
            on_pad.moved == 0 && within(on_pad.as_logged(), -3.1, 4.2),
            "{on_pad:?}"
        );
        assert!(
            within(moved.with(on_pad).clean_off, -0.8, 0.2),
            "{moved:?}, {on_pad:?}"
        );
        // Most of the logs with runs past ignition are predicted, so the ranges above are of more
        // than a few of them.
        for set in [low, high, on_pad] {
            assert!(
                4 * set.unpredicted() < set.moved + set.at_clean,
                "{set:?}: more than a quarter not predicted"
            );
        }
        // None of the rate sweep's logs cut elsewhere is predicted at all.
        assert!(
            (1..=40 * OFF.len()).contains(&free_sweep.moved)
                && free_sweep.moved_unpredicted == free_sweep.moved
                && free_sweep.not_fitted == free_sweep.unpredicted(),
            "{free_sweep:?}"
        );
    }
}
