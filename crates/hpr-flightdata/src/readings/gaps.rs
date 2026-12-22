//! Gaps in the height track, or in an accelerometer's samples: samples a radio lost, a card that
//! stalled, blank cells, or a clock that jumped on, which looks the same.
//!
//! The log's median interval ([`MAX_INTERVAL_S`]) says nothing of one gap in a fast log, and each
//! reading's bound was checked on logs with none. So each reading asks what a gap could have done
//! to it ([`docs/physics/log-readings.md`][page], *A gap in the heights*):
//!
//! - a **top**, the apogee's or the top speed's, is seen on a side once the track falls from it by
//!   more than its noise ([`beside_top`]). A flight climbs to one apogee, and its speed to one
//!   peak, so a gap past that fall can't hide a higher one. One before it can: the apogee by what
//!   a coast through the gap's ends allows ([`top_in_m`]), the speed by any amount;
//! - a **time** read beside a gap, liftoff's or landing's, may lie anywhere in it;
//! - a **clock** is borne out across a gap by the speeds either side of it ([`unexplained_s`]);
//! - a **rate** is taken with its gaps and without them ([`apart`]).
//!
//! [page]: https://hpr.fusionspace.co/physics/log-readings.html

use super::{DESCENT_TAIL_S, MAX_INTERVAL_S, SPEED_NOISE_M_S, SPEED_WINDOW_S, median};
use crate::filter::running_median;
use hpr_core::gravity::STANDARD_GRAVITY_MPS2;

/// How many times longer than the log samples at beside it an interval must be to be a gap in the
/// log and not its rate, HPR Sim's choice: one lost sample doubles an interval, and a logger may
/// switch rates in flight or sample its pad every few seconds.
const GAP_RATIO: f64 = 2.0;
/// The share of an interval a logger's rounding of its clock may add, HPR Sim's choice.
const CLOCK_SHARE: f64 = 1e-3;
/// The intervals either side of a gap whose median is the rate the log samples at there: a second
/// gap nearby doesn't move it. HPR Sim's choice.
const RATE_INTERVALS: usize = 5;
/// The most samples the line beside a gap is drawn through ([`at_the_edge`]): two bad ones of nine
/// leave most of the slopes as they were.
const EDGE_SAMPLES: usize = 9;
/// How long after apogee a fall is taken to still gather speed, s, HPR Sim's choice: from rest, under
/// drag alone, it is within 4% of a steady 20 m/s by then, `tanh(g t/v)`.
const SETTLING_S: f64 = 4.0;
/// Half the top speed's fit, the span of each of the two chords the speed into a gap is read from.
const HALF_CHORD_S: f64 = 0.5 * SPEED_WINDOW_S;

/// Two neighboring samples that hold a height, by index and by time, with a long interval between
/// them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Gap {
    /// The last sample before the gap that holds a height.
    pub(super) before: usize,
    /// The first after it that does.
    pub(super) after: usize,
    /// `before`'s time, s.
    pub(super) from_s: f64,
    /// `after`'s time, s.
    pub(super) to_s: f64,
}

impl Gap {
    /// How long it lasts, s.
    pub(super) fn length_s(&self) -> f64 {
        self.to_s - self.from_s
    }

    /// Whether it is longer than the bounds were checked at, [`MAX_INTERVAL_S`], by more than the
    /// clock's rounding, [`CLOCK_SHARE`].
    pub(super) fn is_long(&self) -> bool {
        self.length_s() > MAX_INTERVAL_S * (1.0 + CLOCK_SHARE)
    }

    /// The highest a coast through the gap's two ends could have been between them, m: the top of
    /// the parabola through `before_m` and `after_m` that bends down at gravity,
    /// `(h1 + h2)/2 + g G²/8 + (h1 − h2)²/(2 g G²)`, or the higher end where that top lies outside
    /// the gap. A canopy's pull only flattens the curve, which lowers it. Drag on the climb bends
    /// it more ([`top_in_m`]).
    pub(super) fn coast_top_m(&self, before_m: f64, after_m: f64) -> f64 {
        let (length_s, apart_m) = (self.length_s(), (before_m - after_m).abs());
        let from_higher_s =
            (0.5 * length_s - apart_m / (STANDARD_GRAVITY_MPS2 * length_s)).max(0.0);
        before_m.max(after_m) + 0.5 * STANDARD_GRAVITY_MPS2 * from_higher_s * from_higher_s
    }

    /// The gap in words, to open a reason with.
    pub(super) fn words(&self) -> String {
        format!(
            "the track holds no height for {:.2} s, from {:.2} s to {:.2} s",
            self.length_s(),
            self.from_s,
            self.to_s
        )
    }
}

/// The samples that hold a height, each its index, its time and its value in `values`.
pub(super) fn held(time: &[f64], heights: &[f64], values: &[f64]) -> Vec<(usize, f64, f64)> {
    (0..time.len())
        .filter(|&k| heights[k].is_finite())
        .map(|k| (k, time[k], values[k]))
        .collect()
}

/// The gaps of a trace: the intervals between neighboring samples of `values` that hold a number
/// longer than `over_s` and than [`GAP_RATIO`] times the interval the log samples at on either side,
/// the slower. A steady slow rate is no gap: the bounds hold its interval.
pub(super) fn gaps(time: &[f64], values: &[f64], over_s: f64) -> Vec<Gap> {
    let held: Vec<usize> = (0..time.len()).filter(|&k| values[k].is_finite()).collect();
    let interval = |j: usize| time[held[j + 1]] - time[held[j]];
    let usual = |range: std::ops::Range<usize>| {
        let mut beside: Vec<f64> = range.map(interval).collect();
        median(&mut beside).unwrap_or(0.0)
    };
    let last = held.len().saturating_sub(1);
    (0..last)
        .filter(|&j| interval(j) > over_s)
        .filter(|&j| {
            // Nothing comes before the log's first interval, so the next one stands for it.
            let before = if j == 0 && last > 1 {
                interval(1)
            } else {
                usual(j.saturating_sub(RATE_INTERVALS)..j)
            };
            let after = usual(j + 1..(j + 1 + RATE_INTERVALS).min(last));
            interval(j) > GAP_RATIO * (1.0 + CLOCK_SHARE) * before.max(after)
        })
        .map(|j| Gap {
            before: held[j],
            after: held[j + 1],
            from_s: time[held[j]],
            to_s: time[held[j + 1]],
        })
        .collect()
}

/// The first of `gaps`, in time order, that ends after sample `index`, if it starts at or before it:
/// the gap `index` lies in or opens. A log may hold as many gaps as samples, so this searches.
pub(super) fn at(gaps: &[Gap], index: usize) -> Option<&Gap> {
    gaps.get(gaps.partition_point(|gap| gap.after <= index))
        .filter(|gap| gap.before <= index)
}

/// The gaps, of `gaps` in time order, that start by sample `index` and end after sample `since` or
/// within `reach` before it, as one: from the first's start to the last's end. The reach is a time,
/// s, or a count of samples, whichever takes in more, and only what lies between the gaps counts,
/// not their own time. `None` where there is no such gap.
pub(super) fn up_to(
    gaps: &[Gap],
    time: &[f64],
    (since, index): (usize, usize),
    (reach_s, reach): (f64, usize),
) -> Option<Gap> {
    let mut found: Option<Gap> = None;
    let (mut held_s, mut held) = (0.0, 0);
    let (mut from, mut from_s) = (since, time[since]);
    for gap in gaps[..gaps.partition_point(|gap| gap.before <= index)]
        .iter()
        .rev()
    {
        held_s += (from_s - gap.to_s).max(0.0);
        held += from.saturating_sub(gap.after);
        if held_s > reach_s && held > reach {
            break;
        }
        (from, from_s) = (from.min(gap.before), from_s.min(gap.from_s));
        found = Some(Gap {
            before: gap.before,
            from_s: gap.from_s,
            ..found.unwrap_or(*gap)
        });
    }
    found
}

/// Whether a gap comes within `reach_s` of time `t`, of `gaps` in time order.
pub(super) fn within(gaps: &[Gap], t: f64, reach_s: f64) -> bool {
    gaps.get(gaps.partition_point(|gap| gap.to_s + reach_s <= t))
        .is_some_and(|gap| gap.from_s - reach_s < t)
}

/// The time in the gaps of `gaps` that aren't long and lie, in part or whole, between two times, s.
pub(super) fn short_within(gaps: &[Gap], (from_s, to_s): (f64, f64)) -> f64 {
    gaps[gaps.partition_point(|gap| gap.to_s <= from_s)..]
        .iter()
        .take_while(|gap| gap.from_s < to_s)
        .filter(|gap| !gap.is_long())
        .map(Gap::length_s)
        .sum()
}

/// The running median of `heights`, its windows cut at each of `gaps`: a median across a long gap
/// mixes heights from either side of whatever happened in it. Next to a gap there is only one side
/// to take a median of, which would lag a climb, so the line through that side's samples is read
/// at the sample instead ([`at_the_edge`]). The rows in a gap hold no height.
pub(super) fn median_between(time: &[f64], heights: &[f64], half: usize, gaps: &[Gap]) -> Vec<f64> {
    if gaps.is_empty() {
        return running_median(heights, half);
    }
    let mut filtered = vec![f64::NAN; heights.len()];
    let mut from = 0;
    let last = heights.len().saturating_sub(1);
    let ends = gaps
        .iter()
        .map(|gap| (gap.before, gap.after))
        .chain([(last, last)]);
    for (n, (to, next)) in ends.enumerate() {
        let whole = running_median(&heights[from..=to], half);
        for (k, value) in (from..=to).zip(whole) {
            // The places to the nearer gap; the log's own ends cut a window on one side alone.
            let room = (if n > 0 { k - from } else { half }).min(if n < gaps.len() {
                to - k
            } else {
                half
            });
            filtered[k] = if room < half {
                at_the_edge(time, heights, k, (from, to), half)
            } else {
                value
            };
        }
        from = next;
    }
    filtered
}

/// The height at sample `k`, near the end of the piece `from..=to` of the log: Theil and Sen's line
/// through the window of the piece nearest it, read at `k`. Its slope is the median of the slopes
/// between the window's samples, and its level the median of what they leave. A steady climb reads
/// as it is, and one bad sample beside the gap, such as a sensor's first after a restart, moves it
/// no more than it moves a median. The window is the median's own, `2 half + 1` places, or 5: of
/// fewer, one bad sample takes half the slopes with it. A longer one is read at up to
/// [`EDGE_SAMPLES`] places spread over it, as the slopes grow with their square. It reaches no
/// further in time than [`GAP_RATIO`] times what its samples span at their usual interval: a pad
/// sampled every 5 s and a climb every 0.05 s share a piece of the log, and the climb's line says nothing
/// of the pad.
fn at_the_edge(
    time: &[f64],
    heights: &[f64],
    k: usize,
    (from, to): (usize, usize),
    half: usize,
) -> f64 {
    let places = (2 * half + 1).max(5);
    let first = k
        .saturating_sub(half)
        .min((to + 1).saturating_sub(places))
        .max(from);
    let last = (first + places - 1).min(to);
    // Spread over the window so that `k` is one of them: next to a slow pad it may be the only one near.
    let step = (last + 1 - first).div_ceil(EDGE_SAMPLES);
    let mut window: Vec<(f64, f64)> = (first + (k - first) % step..=last)
        .step_by(step)
        .filter(|&j| heights[j].is_finite())
        .map(|j| (time[j] - time[k], heights[j]))
        .collect();
    let mut intervals: Vec<f64> = window.windows(2).map(|w| w[1].0 - w[0].0).collect();
    if let Some(usual_s) = median(&mut intervals) {
        let reach_s = GAP_RATIO * usual_s * number_of_samples(window.len());
        window.retain(|(t, _)| t.abs() <= reach_s);
    }
    let mut slopes: Vec<f64> = Vec::with_capacity(window.len() * window.len() / 2);
    for (j, (t, h)) in window.iter().enumerate() {
        slopes.extend(window[j + 1..].iter().map(|(u, g)| (g - h) / (u - t)));
    }
    let slope = median(&mut slopes).unwrap_or(0.0);
    let mut levels: Vec<f64> = window.iter().map(|(t, h)| h - slope * t).collect();
    median(&mut levels).unwrap_or(f64::NAN)
}

/// A count of a window's samples as a number.
#[expect(
    clippy::cast_precision_loss,
    reason = "at most a few hundred samples converts exactly"
)]
fn number_of_samples(count: usize) -> f64 {
    count as f64
}

/// The gaps longer than `over_s` that may hide a higher top than the one found, on either side of
/// it. `points` are samples in time order, each its index, time and value, and `at` is the top's
/// place among them. Going out from it, a side is seen once a value stands `fall` or more below
/// `top`: a flight has one top, so a gap past there hides no higher one.
pub(super) fn beside_top(
    points: &[(usize, f64, f64)],
    at: usize,
    top: f64,
    fall: f64,
    over_s: f64,
) -> Vec<Gap> {
    let mut found = Vec::new();
    // Keeps the pair's gap, if it is one, and says whether the side is still unseen past it.
    let mut unseen = |earlier: usize, later: usize, outer: usize| {
        let ((before, from_s, _), (after, to_s, _)) = (points[earlier], points[later]);
        if to_s - from_s > over_s {
            found.push(Gap {
                before,
                after,
                from_s,
                to_s,
            });
        }
        points[outer].2 > top - fall
    };
    let at = at.min(points.len().saturating_sub(1));
    for j in (1..=at).rev() {
        if !unseen(j - 1, j, j - 1) {
            break;
        }
    }
    for j in at + 1..points.len() {
        if !unseen(j - 1, j, j) {
            break;
        }
    }
    found
}

/// The speed the track climbs into a gap at.
#[derive(Debug, Clone, Copy)]
struct Entry {
    /// The last chord of at least [`HALF_CHORD_S`], less what gravity alone takes off it by the
    /// chord's end, m/s.
    speed_m_s: f64,
    /// Whether it climbs, and faster than over the chord before, by more than a fit's noise.
    speeds_up: bool,
}

/// The speed the track climbs into `gap` at, or `None` with too little before the gap to say.
///
/// It is taken from the filtered track and from the samples, and the faster is kept. At a few
/// samples a second the filter's window is seconds long, and can take the first of the boost for a bad
/// sample.
fn entry(time: &[f64], heights: &[f64], filtered: &[f64], gap: &Gap) -> Option<Entry> {
    // The last sample that holds a height at least half a chord before sample `k`.
    let back = |k: usize| {
        let reach = time.partition_point(|t| *t <= time[k] - HALF_CHORD_S + 1e-9);
        (0..reach).rev().find(|&j| heights[j].is_finite())
    };
    let middle = back(gap.before)?;
    let first = back(middle);
    let along = |values: &[f64]| {
        let chord = |from: usize, to: usize| (values[to] - values[from]) / (time[to] - time[from]);
        let last = chord(middle, gap.before);
        Entry {
            speed_m_s: last - 0.5 * STANDARD_GRAVITY_MPS2 * (time[gap.before] - time[middle]),
            speeds_up: last > 0.0
                && first.is_some_and(|first| last > chord(first, middle) + SPEED_NOISE_M_S),
        }
    };
    let (smooth, raw) = (along(filtered), along(heights));
    Some(Entry {
        speed_m_s: smooth.speed_m_s.max(raw.speed_m_s),
        speeds_up: smooth.speeds_up || raw.speeds_up,
    })
}

/// Whether the track ends `gap` higher than a body with no thrust could have climbed in it from
/// `speed_m_s` and a fit's noise more: `v t − g t²/2`, with `t` the gap or the climb's `v/g`, the
/// shorter. A motor burned in it, or the clock and the heights can't be used there.
fn pushed(filtered: &[f64], gap: &Gap, speed_m_s: f64) -> bool {
    let g = STANDARD_GRAVITY_MPS2;
    let speed = speed_m_s.max(0.0) + SPEED_NOISE_M_S;
    let climbing_s = gap.length_s().min(speed / g);
    let climbed_m = filtered[gap.after] - filtered[gap.before];
    climbed_m > speed * climbing_s - 0.5 * g * climbing_s * climbing_s
}

/// The first of `gaps` in which a motor burned, as [`pushed`] tells it: its speed there was seen by no
/// sample.
pub(super) fn first_pushed<'a>(
    time: &[f64],
    heights: &[f64],
    filtered: &[f64],
    gaps: &'a [Gap],
) -> Option<&'a Gap> {
    gaps.iter().find(|gap| {
        entry(time, heights, filtered, gap)
            .is_some_and(|entry| pushed(filtered, gap, entry.speed_m_s))
    })
}

/// The highest the rocket could have been in `gap`, m on the filtered track.
///
/// With no drag it is [`Gap::coast_top_m`] through the heights at the gap's ends. Drag bends the
/// climb more sharply, so the speed `v` the track climbs into the gap at says more ([`entry`],
/// [`climbed_and_fell_m`]). Two cases say no speed that can be used:
///
/// - A motor burned in the gap, or may have: the track still speeds up into it, or ends it higher than
///   a coast can ([`pushed`]). It may have reached any speed, so only the fall binds: from rest,
///   `g G²/2` in all of the gap.
/// - The track climbs in faster than that coast by the noise of two fits. Either the drag was
///   large or the clock stood still, and `G` can't be used. It is as high as that speed takes a
///   body with no drag, `v²/(2g)` above the gap's start.
pub(super) fn top_in_m(time: &[f64], heights: &[f64], filtered: &[f64], gap: &Gap) -> f64 {
    let g = STANDARD_GRAVITY_MPS2;
    let (h1, h2, length_s) = (filtered[gap.before], filtered[gap.after], gap.length_s());
    let coast_m = gap.coast_top_m(h1, h2);
    let Some(entry) = entry(time, heights, filtered, gap) else {
        return coast_m;
    };
    let speed = entry.speed_m_s;
    if entry.speeds_up || pushed(filtered, gap, speed) {
        return coast_m.max(h2 + 0.5 * g * length_s * length_s);
    }
    let coasting = (h2 - h1) / length_s + 0.5 * g * length_s;
    if speed > coasting + 2.0 * SPEED_NOISE_M_S {
        coast_m.max(h1 + speed.powi(2) / (2.0 * g))
    } else if speed > coasting {
        coast_m.max(climbed_and_fell_m((h1, h2), speed, length_s))
    } else {
        coast_m
    }
}

/// The highest a body could have been between heights `h1` and `h2`, `length_s` apart, that starts
/// up at `speed`. Gravity slows the climb by at least `g`, and the fall gathers no more than `g`.
/// So with its top `τ` into the gap, it is no higher than `h1 + v τ − g τ²/2`, nor than
/// `h2 + g (G − τ)²/2`. The first grows with `τ` up to `v/g` and the second shrinks, so the highest
/// both allow is where they meet: `g τ² − (v + g G) τ + h2 − h1 + g G²/2 = 0`.
fn climbed_and_fell_m((h1, h2): (f64, f64), speed: f64, length_s: f64) -> f64 {
    let g = STANDARD_GRAVITY_MPS2;
    let b = speed + g * length_s;
    let meet = b * b - 4.0 * g * (h2 - h1 + 0.5 * g * length_s * length_s);
    let highest_s = speed / g;
    let at_s = if meet < 0.0 {
        highest_s
    } else {
        ((b - meet.sqrt()) / (2.0 * g)).clamp(0.0, highest_s.max(0.0))
    };
    h1 + speed * at_s - 0.5 * g * at_s * at_s
}

/// The time of the gap `at` in `gaps`, in time order, that the track's own speeds don't bear out, s:
/// what is left of it once the height between its ends is covered at the slower of the speeds
/// before and after it. A flight's speed between two moments mostly lies between its speeds at
/// them, or passes both as a motor burns, so samples lost on a clock that ran on leave nothing. A
/// clock that jumped leaves the jump, as the height it passes over is nil. The speeds are chords
/// over up to [`DESCENT_TAIL_S`] either side, no further than the next of `gaps` nor back past sample
/// `first`: the top, for a gap in the descent, as a chord across it is near level. With no such chord,
/// or the two of opposite signs, the whole gap is unexplained.
pub(super) fn unexplained_s(
    time: &[f64],
    filtered: &[f64],
    gaps: &[Gap],
    at: usize,
    first: usize,
) -> f64 {
    let gap = &gaps[at];
    let start = at
        .checked_sub(1)
        .and_then(|k| gaps.get(k))
        .map_or(0, |other| other.after)
        .max(first);
    let end = gaps
        .get(at + 1)
        .map_or(time.len() - 1, |other| other.before);
    let chord = |from: usize, to: usize| (filtered[to] - filtered[from]) / (time[to] - time[from]);
    let from = time
        .partition_point(|t| *t < gap.from_s - DESCENT_TAIL_S)
        .max(start);
    let to = time
        .partition_point(|t| *t <= gap.to_s + DESCENT_TAIL_S)
        .saturating_sub(1)
        .min(end);
    let speeds = (from < gap.before && gap.after < to)
        .then(|| (chord(from, gap.before), chord(gap.after, to)));
    let covered = filtered[gap.after] - filtered[gap.before];
    match speeds {
        Some((v1, v2)) if v1 * v2 > 0.0 => {
            let slower = v1.abs().min(v2.abs()) * v1.signum();
            (gap.length_s() - (covered / slower).max(0.0)).max(0.0)
        }
        _ => gap.length_s(),
    }
}

/// The rate of a leg from sample `from` at `from_s` to sample `to` over the parts of it outside
/// `gaps`, height over time as the track gives them; `None` when no gap lies in the leg. Infinite
/// when the gaps leave none of it.
pub(super) fn apart(
    time: &[f64],
    filtered: &[f64],
    gaps: &[Gap],
    (from, from_s): (usize, f64),
    to: usize,
) -> Option<f64> {
    let (mut lost_s, mut lost_m) = (0.0, 0.0);
    for gap in gaps {
        let (a, b) = (gap.before.max(from), gap.after.min(to));
        if a < b {
            lost_s += time[b] - time[a];
            lost_m += filtered[b] - filtered[a];
        }
    }
    let left_s = time[to] - from_s - lost_s;
    (lost_s > 0.0).then(|| {
        if left_s > 0.0 {
            (filtered[to] - filtered[from] - lost_m) / left_s
        } else {
            f64::INFINITY
        }
    })
}

/// The fastest mean rate, m/s, positive down, a canopy's leg from sample `from` at `from_s` could
/// have if it ran on into `gap`, in which the next canopy opened: `None` where the track isn't
/// falling into the gap. The leg goes on through the gap at the speed it had over the last
/// [`DESCENT_TAIL_S`] before it, until it has lost the gap's height or used its time. A leg that
/// starts from rest at apogee averages less than that speed, so to stop it at the gap, or to take
/// in the next canopy's part of it, reads slow.
///
/// Infinite where it still gathers speed into the gap, as how fast it went on can't be told: with
/// less than [`SETTLING_S`] from the top to the gap, or where that fall's second half is faster
/// than its first by more than `margin_m` of noise.
pub(super) fn let_down_through(
    time: &[f64],
    filtered: &[f64],
    gap: &Gap,
    (from, from_s): (usize, f64),
    margin_m: f64,
) -> Option<f64> {
    let start = time
        .partition_point(|t| *t < gap.from_s - DESCENT_TAIL_S)
        .max(from);
    let lost_m = filtered[gap.before] - filtered[gap.after];
    if lost_m > 0.0 && gap.from_s - from_s < SETTLING_S {
        return Some(f64::INFINITY);
    }
    let start = (start..gap.before).find(|&k| filtered[k].is_finite())?;
    let speed = (filtered[start] - filtered[gap.before]) / (gap.from_s - time[start]);
    if !(speed > 0.0 && lost_m > 0.0) {
        return None;
    }
    // The half chords' speeds, each over half the fall's time: a steady fall's differ by the noise at
    // their ends alone.
    let half = time.partition_point(|t| *t < 0.5 * (time[start] + gap.from_s));
    let half = (start + 1..=half)
        .rev()
        .find(|&k| k < gap.before && filtered[k].is_finite());
    let gathers = half.is_some_and(|half| {
        let first = (filtered[start] - filtered[half]) / (time[half] - time[start]);
        let second = (filtered[half] - filtered[gap.before]) / (gap.from_s - time[half]);
        second - first > margin_m / (0.5 * (gap.from_s - time[start]))
    });
    if gathers {
        return Some(f64::INFINITY);
    }
    let on_s = gap.length_s().min(lost_m / speed);
    Some((filtered[from] - filtered[gap.before] + speed * on_s) / (gap.from_s + on_s - from_s))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn number(k: usize) -> f64 {
        f64::from(u32::try_from(k).unwrap())
    }

    /// A log of `heights` at one a second, those in `rows` lost.
    fn gapped(n: usize, rows: std::ops::Range<usize>) -> (Vec<f64>, Vec<f64>) {
        (0..n)
            .map(|k| {
                (
                    number(k),
                    if rows.contains(&k) {
                        f64::NAN
                    } else {
                        3.0 * number(k)
                    },
                )
            })
            .unzip()
    }

    /// Next to a gap a steady climb reads as it is, one sample from either end of the log or many;
    /// the rows in the gap read nothing.
    #[test]
    fn the_median_keeps_a_climb_up_to_a_gap() {
        for n in 8..30 {
            for from in 1..n - 5 {
                for to in from + 4..n {
                    let (time, heights) = gapped(n, from..to);
                    let gaps = gaps(&time, &heights, 0.5);
                    assert_eq!(gaps.len(), 1, "{n} {from} {to}");
                    for half in [1, 3, 40] {
                        let filtered = median_between(&time, &heights, half, &gaps);
                        assert_eq!(filtered.len(), n);
                        for (k, value) in filtered.iter().enumerate() {
                            assert_eq!(value.is_nan(), (from..to).contains(&k), "{n} {from} {to}");
                        }
                        let beside = (filtered[from - 1], filtered[to]);
                        assert_eq!(beside, (heights[from - 1], heights[to]), "{n} {from} {to}");
                    }
                }
            }
        }
    }

    /// The coast's top between two heights: `g G²/8` above two equal ones, nothing above two that
    /// a coast passes with its top outside them, and the parabola's own top between.
    #[test]
    fn a_coast_tops_out_where_the_parabola_does() {
        let gap = Gap {
            before: 0,
            after: 1,
            from_s: 10.0,
            to_s: 14.0,
        };
        let g = STANDARD_GRAVITY_MPS2;
        assert!((gap.coast_top_m(100.0, 100.0) - (100.0 + 2.0 * g)).abs() < 1e-9);
        assert_eq!(gap.coast_top_m(100.0, 100.0 - 8.0 * g), 100.0);
        assert_eq!(gap.coast_top_m(20.0, 200.0), 200.0);
        // Up for 3 s to 500 m and down for 1 s.
        let (before, after) = (500.0 - 4.5 * g, 500.0 - 0.5 * g);
        assert!((gap.coast_top_m(before, after) - 500.0).abs() < 1e-9);
        assert!((gap.coast_top_m(after, before) - 500.0).abs() < 1e-9);
    }

    /// A logger that samples the pad every 5 s and the climb every 0.05 s, with only three samples of
    /// the pad: the first interval is its rate and no gap. And beside a gap that does start there,
    /// the climb's line isn't carried back to the pad, 100 m under it.
    #[test]
    fn a_climb_says_nothing_of_the_pad_seconds_before_it() {
        let climb = |k: usize| 40.0 * (0.05 * number(k)).powi(2);
        let mut time = vec![1.0, 6.0, 11.0];
        let mut heights = vec![0.0; 3];
        time.extend((1..13).map(|k| 11.0 + 0.05 * number(k)));
        heights.extend((1..13).map(climb));
        assert_eq!(gaps(&time, &heights, 0.5), []);
        // Four seconds lost from there, with the climb past them.
        time.extend((93..113).map(|k| 11.0 + 0.05 * number(k)));
        heights.extend((93..113).map(climb));
        let found = gaps(&time, &heights, 0.5);
        assert_eq!(found.len(), 1);
        let cut = Gap {
            before: 0,
            after: 1,
            from_s: 1.0,
            to_s: 6.0,
        };
        for gaps in [vec![found[0]], vec![cut, found[0]]] {
            for half in [1, 2, 7, 40] {
                let filtered = median_between(&time, &heights, half, &gaps);
                for (k, height) in filtered.iter().enumerate().take(4) {
                    assert!(height.abs() < 3.0, "{half}, {k}: {height}");
                }
            }
        }
    }

    /// One bad sample beside a gap, 100 m or 1 km off a climb: the line through the rest reads the
    /// climb there, on either side of the gap and at any rate. A half window of 75 is 500 a second.
    #[test]
    fn one_bad_sample_beside_a_gap_is_passed_over() {
        for half in [1, 2, 3, 7, 75] {
            for off_m in [100.0, -1000.0] {
                for bad in [59, 90] {
                    let (time, mut heights) = gapped(400, 60..90);
                    let truth = heights[bad];
                    heights[bad] += off_m;
                    let gaps = gaps(&time, &heights, 0.5);
                    let filtered = median_between(&time, &heights, half, &gaps);
                    assert!(
                        (filtered[bad] - truth).abs() < 1e-6,
                        "{half}, {bad}: {} of {truth}",
                        filtered[bad]
                    );
                }
            }
        }
    }

    /// A track every 0.05 s, `height` at each, less its samples from `from_s` to `to_s`, and that
    /// gap.
    fn around(
        (from_s, to_s): (f64, f64),
        height: impl Fn(f64) -> f64,
    ) -> (Vec<f64>, Vec<f64>, Gap) {
        let (time, heights): (Vec<f64>, Vec<f64>) = (0..2_000)
            .map(|k| 0.05 * number(k))
            .filter(|t| *t <= from_s || *t >= to_s)
            .map(|t| (t, height(t)))
            .unzip();
        let after = time.partition_point(|t| *t <= from_s);
        let gap = Gap {
            before: after - 1,
            after,
            from_s: time[after - 1],
            to_s: time[after],
        };
        (time, heights, gap)
    }

    /// The top a gap hides on a climb with drag, by its closed form: a rocket that would fall at
    /// `v`, seen `s` before its top, is `v²/g ln(1/cos(g s/v))` below it, and falling without a
    /// canopy, `v²/g ln(cosh(g s/v))`. The drag-free coast through the gap's ends falls short of it
    /// by up to 45 m here; the speed into the gap holds it.
    #[test]
    fn a_top_with_drag_is_no_higher_than_the_gap_allows() {
        let g = STANDARD_GRAVITY_MPS2;
        let top_s = 50.0;
        let mut short_m: f64 = 0.0;
        for v in [35.0, 45.0, 60.0, 100.0, 150.0] {
            let height = |t: f64| {
                let angle = g * (top_s - t) / v;
                if t < top_s {
                    // Further below than the climb reaches from any speed, before it starts.
                    v * v / g * angle.min(1.5).cos().ln()
                } else {
                    -v * v / g * angle.cosh().ln()
                }
            };
            for before in 1..=40 {
                for after in 0..=20 {
                    let (before_s, after_s) = (0.2 * number(before), 0.2 * number(after));
                    // The last half second's chords must be on the climb too.
                    if g * (before_s + 0.6) / v >= 1.5 || before_s + after_s < 0.5 {
                        continue;
                    }
                    let (time, heights, gap) = around((top_s - before_s, top_s + after_s), height);
                    let allowed = top_in_m(&time, &heights, &heights, &gap);
                    assert!(
                        allowed >= -0.05,
                        "falls at {v}, {before_s} s before, {after_s} s after: {allowed}"
                    );
                    let coast = gap.coast_top_m(heights[gap.before], heights[gap.after]);
                    short_m = short_m.max(-coast);
                }
            }
        }
        assert!(short_m > 40.0 && short_m < 60.0, "{short_m}");
    }

    /// With no drag the speed into a gap adds nothing to the coast through its ends, but for what
    /// half a millimeter of rounding does; while the motor still speeds the rocket up, only the
    /// fall from the top bounds it.
    #[test]
    fn a_speed_with_no_drag_adds_nothing_and_a_boost_leaves_only_the_fall() {
        let g = STANDARD_GRAVITY_MPS2;
        let coast = |t: f64| -0.5 * g * (t - 50.0) * (t - 50.0);
        let (time, heights, gap) = around((47.0, 52.0), coast);
        assert!(top_in_m(&time, &heights, &heights, &gap).abs() < 1e-6);
        // 100 m/s² from 45 s to 47 s, the gap from 46 s on: 200 m/s at burnout.
        let boost = |t: f64| {
            let burn = (t - 45.0).clamp(0.0, 2.0);
            let coast = (t - 47.0).max(0.0);
            50.0 * burn * burn + 200.0 * coast - 0.5 * g * coast * coast
        };
        let (time, heights, gap) = around((46.0, 69.0), boost);
        let true_top = 200.0 + 200.0 * 200.0 / (2.0 * g);
        let allowed = top_in_m(&time, &heights, &heights, &gap);
        assert!(allowed > true_top, "{allowed} of {true_top}");
        assert!((allowed - heights[gap.after] - 0.5 * g * gap.length_s().powi(2)).abs() < 1e-9);
    }

    /// The gap at a sample, and within a reach of a time, as a scan of them all finds them.
    #[test]
    fn a_search_finds_the_gap_a_scan_does() {
        let gaps: Vec<Gap> = [(2, 5), (5, 6), (9, 12)]
            .into_iter()
            .map(|(before, after)| Gap {
                before,
                after,
                from_s: number(before),
                to_s: number(after),
            })
            .collect();
        for index in 0..15 {
            let scan = gaps
                .iter()
                .find(|gap| gap.before <= index && index < gap.after);
            assert_eq!(at(&gaps, index), scan, "{index}");
            let t = number(index);
            let near = gaps
                .iter()
                .any(|gap| gap.from_s - 0.4 < t && t < gap.to_s + 0.4);
            assert_eq!(within(&gaps, t, 0.4), near, "{index}");
        }
    }
}
