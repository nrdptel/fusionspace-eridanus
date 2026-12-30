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
//!   a coast through the gap's ends allows ([`top_in_m`]), the speed by any amount. A second motor
//!   gives the speed another peak, which a gap hides if the speed still rises into it ([`peaks_in`]) or
//!   the climb gains more in it than a coast would ([`first_pushed`]);
//! - a **time** read beside a gap, liftoff's or landing's, may lie anywhere in it;
//! - a **clock** is borne out across a gap by the speeds either side of it ([`Clock`]);
//! - a **rate** is taken with its gaps and without them ([`apart`]).
//!
//! A sensor that stays at one height through the top says as little of it as a gap does ([`stays`]), and one that
//! stops on the way down as little of the canopies ([`stays_on_the_way_down`]).
//! ADR-461 records why, and why a log that slows before its top is read at its rate there
//! ([`about_a_slow_top`]).
//!
//! [page]: https://hpr.fusionspace.co/physics/log-readings.html

use super::{
    DESCENT_TAIL_S, MAX_INTERVAL_S, MEDIAN_WINDOW_S, NOISE_M, SPEED_NOISE_M_S, SPEED_WINDOW_S,
    Track, half_window, local_interval, median,
};
use crate::filter::running_median;
use hpr_core::gravity::STANDARD_GRAVITY_MPS2;

/// How many times longer than the log samples at beside it an interval must be to be a gap in the
/// log and not its rate, HPR Sim's choice: one lost sample doubles an interval, and a logger may
/// switch rates in flight or sample its pad every few seconds.
const GAP_RATIO: f64 = 2.0;
/// The share of an interval a logger's rounding of its clock may add, HPR Sim's choice.
const CLOCK_SHARE: f64 = 1e-3;
/// The intervals either side of a gap whose median is the rate the log samples at there: a dozen more
/// gaps nearby don't move it, nor does a slow stretch as short. HPR Sim's choice.
const RATE_INTERVALS: usize = 25;
/// The most samples the line beside a gap is drawn through ([`at_the_edge`]): two bad ones of nine
/// leave most of the slopes as they were.
const EDGE_SAMPLES: usize = 9;
/// How long after apogee a fall is taken to still gather speed, s, HPR Sim's choice: from rest, under
/// drag alone, it is within 4% of a steady 20 m/s by then, `tanh(g t/v)`.
const SETTLING_S: f64 = 4.0;
/// Half the top speed's fit, the span of each of the two chords the speed into a gap is read from.
const HALF_CHORD_S: f64 = 0.5 * SPEED_WINDOW_S;
/// How far the heights of a sensor that no longer follows the air may wander, m, a step aside, HPR Sim's
/// choice: a part at the end of its range still corrects its reading for its own temperature.
const STUCK_WITHIN_M: f64 = 1.0;
/// About the slowest a canopy lets a rocket down, m/s, HPR Sim's choice.
const SLOWEST_CANOPY_M_S: f64 = 3.0;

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
    /// What hides the rocket between them.
    pub(super) hides: Hides,
}

/// What hides the rocket in a [`Gap`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Hides {
    /// The log holds no sample there, so its clock may have jumped.
    Lost,
    /// Its samples are all there, at about one height, as from a sensor that stopped. The clock ran on.
    Stuck,
    /// The same, with samples lost among them.
    StuckAndLost,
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
        let (from_s, to_s) = (self.from_s, self.to_s);
        if self.hides != Hides::Lost {
            return format!(
                "the track stays at about one height for a time between {from_s:.2} s and {to_s:.2} s, \
                 as a sensor that stops does"
            );
        }
        format!(
            "the track holds no height for {:.2} s, from {from_s:.2} s to {to_s:.2} s",
            self.length_s()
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
    longer(time, values, over_s, f64::max)
}

/// The holes of a trace: its [`gaps`], and the intervals as long for the faster side alone. A log that
/// samples its pad every few seconds and its flight fast has one between the two. That is its rate, and
/// a time read there has the interval in its bound. But whatever the fast samples would have shown is as
/// unseen in it as in a gap: a boost, a top, or the start of a climb a median mixes with the pad.
pub(super) fn holes(time: &[f64], values: &[f64], over_s: f64) -> Vec<Gap> {
    longer(time, values, over_s, f64::min)
}

/// The intervals between neighboring samples of `values` that hold a number longer than `over_s` and than
/// [`GAP_RATIO`] times what `of` makes of the intervals the log samples at before and after it.
fn longer(time: &[f64], values: &[f64], over_s: f64, of: impl Fn(f64, f64) -> f64) -> Vec<Gap> {
    let held: Vec<usize> = (0..time.len()).filter(|&k| values[k].is_finite()).collect();
    let interval = |j: usize| time[held[j + 1]] - time[held[j]];
    let usual = |range: std::ops::Range<usize>| {
        let mut beside: Vec<f64> = range.map(interval).collect();
        median(&mut beside)
    };
    let last = held.len().saturating_sub(1);
    (0..last)
        .filter(|&j| interval(j) > over_s * (1.0 + CLOCK_SHARE))
        .filter(|&j| {
            // Nothing comes before the log's first interval, so the next one stands for it; and after
            // its last, those before.
            let before = if j == 0 && last > 1 {
                Some(interval(1))
            } else {
                usual(j.saturating_sub(RATE_INTERVALS)..j)
            };
            let after = usual(j + 1..(j + 1 + RATE_INTERVALS).min(last)).or(before);
            let (before, after) = (before.unwrap_or(0.0), after.unwrap_or(0.0));
            interval(j) > GAP_RATIO * (1.0 + CLOCK_SHARE) * of(before, after)
        })
        .map(|j| Gap {
            before: held[j],
            after: held[j + 1],
            from_s: time[held[j]],
            to_s: time[held[j + 1]],
            hides: Hides::Lost,
        })
        .collect()
}

/// The first of `gaps`, in time order, that ends after sample `index`, if it starts at or before it:
/// the gap `index` lies in or opens. A log may hold as many gaps as samples, so this searches.
pub(super) fn at(gaps: &[Gap], index: usize) -> Option<&Gap> {
    opening(gaps, index, 0)
}

/// The first of `gaps` that ends after sample `index`, if it starts no more than `half` samples past it.
/// The running median of `half` samples either side reaches across it there, so a time read off the
/// median at `index` may lie anywhere in it.
pub(super) fn opening(gaps: &[Gap], index: usize, half: usize) -> Option<&Gap> {
    gaps.get(gaps.partition_point(|gap| gap.after <= index))
        .filter(|gap| gap.before <= index + half)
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

/// `gaps`, in the order they begin, with each run of those that overlap as one: one stop of the sensor is found
/// from several heights, and a longer stay may hold a shorter.
pub(super) fn joined(gaps: &[Gap]) -> Vec<Gap> {
    let mut joined: Vec<Gap> = Vec::with_capacity(gaps.len());
    for gap in gaps {
        match joined.last_mut() {
            Some(last) if gap.from_s <= last.to_s => {
                if gap.to_s > last.to_s {
                    (last.after, last.to_s) = (gap.after, gap.to_s);
                }
            }
            _ => joined.push(*gap),
        }
    }
    joined
}

/// Whether a gap comes within `reach_s` of time `t`, of `gaps` in time order, none overlapping another.
pub(super) fn within(gaps: &[Gap], t: f64, reach_s: f64) -> bool {
    gaps.get(gaps.partition_point(|gap| gap.to_s + reach_s <= t))
        .is_some_and(|gap| gap.from_s - reach_s < t)
}

/// The longer of the two intervals either side of sample `index` that are no gap, s, or `usual_s` where
/// both are: how fast the log samples there, as the logs the intervals' shares were fitted on do.
pub(super) fn interval_beside(time: &[f64], gaps: &[Gap], index: usize, usual_s: f64) -> f64 {
    let is_gap = |before: usize| gaps.binary_search_by_key(&before, |gap| gap.before).is_ok();
    [index.checked_sub(1), Some(index)]
        .into_iter()
        .flatten()
        .filter(|&before| !is_gap(before))
        .filter_map(|before| Some(time.get(before + 1)? - time[before]))
        .reduce(f64::max)
        .unwrap_or(usual_s)
}

/// The time of the gaps met over `span_s` of the log's samples from time `t`, s: on from it, or back
/// where the span is negative. Each is passed over whole, as the clock may have jumped by it, so
/// one past it may be met too.
pub(super) fn met_s(gaps: &[Gap], t: f64, span_s: f64) -> f64 {
    let mut met_s = 0.0;
    if span_s < 0.0 {
        for gap in gaps[..gaps.partition_point(|gap| gap.from_s < t)]
            .iter()
            .rev()
        {
            if gap.to_s <= t + span_s - met_s {
                break;
            }
            met_s += gap.length_s();
        }
    } else {
        for gap in &gaps[gaps.partition_point(|gap| gap.to_s <= t)..] {
            if gap.from_s >= t + span_s + met_s {
                break;
            }
            met_s += gap.length_s();
        }
    }
    met_s
}

/// The log's clock over a part of the flight: each gap in it, and what of the gap's time the track's
/// speeds don't bear out ([`unexplained_s`]).
#[derive(Debug, Default)]
pub(super) struct Clock {
    /// When each gap starts and its unexplained time, s, in time order.
    gaps: Vec<(f64, f64)>,
    /// The interval the log samples at, s.
    interval_s: f64,
}

impl Clock {
    /// The clock from sample `first` to sample `last` of a log that samples every `interval_s`, but for
    /// a gap that starts or ends at sample `but`, whose own bound holds it. A gap beside the top, within
    /// `top_s`, is unexplained whole: a flight's speed passes through zero there, and at next to no speed
    /// the least height between the gap's ends takes any time.
    ///
    /// Beside a gap `filtered` is a line through five samples or more ([`at_the_edge`]). In a slow log ([`SLOW_LOG_S`]) a
    /// climb bends too much over them for one, and the line's ends stand too far apart. So there the `heights` as logged are
    /// asked too, and the more time they leave unexplained counts.
    pub(super) fn between(
        time: &[f64],
        (heights, filtered): (&[f64], &[f64]),
        gaps: &[Gap],
        (first, last): (usize, usize),
        (but, top_s): (usize, (f64, f64)),
        interval_s: f64,
    ) -> Self {
        let by_the_top = |gap: &Gap| gap.from_s >= top_s.0 && gap.to_s <= top_s.1;
        let slow = interval_s > SLOW_LOG_S;
        Self {
            gaps: (gaps.partition_point(|gap| gap.before < first)..gaps.len())
                .take_while(|&at| gaps[at].after <= last)
                .filter(|&at| gaps[at].before != but && gaps[at].after != but)
                .map(|at| {
                    let unexplained = if by_the_top(&gaps[at]) {
                        gaps[at].length_s()
                    } else {
                        let left_s =
                            |values| unexplained_s(time, values, gaps, at, (first, last), slow);
                        if slow {
                            left_s(filtered).max(left_s(heights))
                        } else {
                            left_s(filtered)
                        }
                    };
                    (gaps[at].from_s, unexplained)
                })
                .collect(),
            interval_s,
        }
    }

    /// The time its gaps leave unexplained, s.
    pub(super) fn unexplained_s(&self) -> f64 {
        self.gaps
            .iter()
            .map(|(_, unexplained_s)| unexplained_s)
            .sum()
    }

    /// Whether the speeds bear it out up to `to_s`, to within the interval the log samples at. The bounds
    /// on two times leave room for that much between them.
    pub(super) fn holds(&self, to_s: f64) -> bool {
        let unexplained_s: f64 = self
            .gaps
            .iter()
            .take_while(|(from_s, _)| *from_s < to_s)
            .map(|(_, unexplained_s)| unexplained_s)
            .sum();
        unexplained_s <= self.interval_s
    }
}

/// The running median of `heights`, `half` samples either side of a log that samples every
/// `interval_s`, its windows cut at each of `gaps`: a median across a long gap mixes heights from
/// either side of whatever happened in it. Next to a gap there is only one side to take a median of,
/// which would lag a climb, so the line through that side's samples is read at the sample instead
/// ([`at_the_edge`]). The rows in a gap hold no height.
///
/// Next to an end, a gap's or the log's own, is as far as the window reaches there in time ([`next_to`]).
/// Where the log samples slower than on the whole, that is fewer samples than `half`. One further off,
/// but not by `half`, takes the median of as many either side as it has: a window of `half` samples,
/// cut at a landing's end, reads the descent seconds before it.
pub(super) fn median_between(
    time: &[f64],
    heights: &[f64],
    (half, interval_s): (usize, f64),
    gaps: &[Gap],
) -> Vec<f64> {
    let reach_s = (number_of_samples(half) + 0.5) * interval_s;
    let mut filtered = vec![f64::NAN; heights.len()];
    let mut from = 0;
    let last = heights.len().saturating_sub(1);
    let ends = gaps
        .iter()
        .map(|gap| (gap.before, gap.after))
        .chain([(last, last)]);
    for (n, (to, next)) in ends.enumerate() {
        let whole = running_median(&heights[from..=to], half);
        let piece = &time[from..=to];
        let within = |reach_s: f64| {
            let after_start = piece.partition_point(|t| *t <= time[from] + reach_s);
            let before_end = piece.len() - piece.partition_point(|t| *t < time[to] - reach_s);
            [after_start, before_end]
        };
        let (once, further) = (within(reach_s), within(GAP_RATIO * reach_s));
        let near = [0, 1].map(|side| next_to((once[side], further[side]), piece.len(), half));
        let at_a_gap = [n > 0, n < gaps.len()];
        for (k, value) in (from..=to).zip(whole) {
            let rooms = [k - from, to - k];
            let side = usize::from(at_a_gap[1] && (!at_a_gap[0] || rooms[1] < rooms[0]));
            if at_a_gap[side] && rooms[side] < near[side] {
                filtered[k] = at_the_edge(time, heights, k, (from, to), near[side]);
                continue;
            }
            // As many as there are to a gap; to the log's own end, or as many as are next to it if more.
            let room = |side: usize| {
                if at_a_gap[side] {
                    rooms[side]
                } else {
                    rooms[side].max(near[side])
                }
            };
            let either_side = half.min(room(0)).min(room(1));
            filtered[k] = if either_side == half {
                value
            } else {
                let window = k.saturating_sub(either_side).max(from)..=(k + either_side).min(to);
                let mut window: Vec<f64> = heights[window]
                    .iter()
                    .copied()
                    .filter(|h| h.is_finite())
                    .collect();
                median(&mut window).unwrap_or(f64::NAN)
            };
        }
        from = next;
    }
    filtered
}

/// How many samples past an end of a piece of `samples` are next to it, given the `within` of them, the
/// end's own with them, that lie as near it as the median's window of `half` either side reaches: those
/// past it, and at least one. It is `half` where they are all of the piece, or where the log samples there at
/// no less than its usual rate over [`GAP_RATIO`] for as many: `further`, those that lie up to that many times
/// as far, then hold them. A log that slows a few samples past a gap holds fewer, and a window of `half`
/// would be mostly the slow ones, seconds away.
fn next_to((within, further): (usize, usize), samples: usize, half: usize) -> usize {
    let past = within.saturating_sub(1);
    let as_usual = GAP_RATIO * number_of_samples(past) >= number_of_samples(half) && further > half;
    if within == samples || as_usual {
        half
    } else {
        past.max(1)
    }
}

/// The height at sample `k`, near the end of the piece `from..=to` of the log: Theil and Sen's line
/// through the window of the piece nearest it, read at `k`. Its slope is the median of the slopes
/// between the window's samples, and its level the median of what they leave. A steady climb reads
/// as it is, and one bad sample beside the gap, such as a sensor's first after a restart, moves it
/// no more than it moves a median. The window is `2 half + 1` places, `half` being how many there are
/// next to the gap, or 5: of fewer, one bad sample takes half the slopes with it. A longer one is read at up to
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
                hides: Hides::Lost,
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

/// A stretch over which the track holds one height longer than a flight can.
#[derive(Debug, Clone, Copy)]
pub(super) struct Stay {
    /// It, as a gap: from the last sample before it to the first after, or to the log's last.
    pub(super) gap: Gap,
    /// The height it holds, m on the track's own scale.
    pub(super) altitude_m: f64,
    /// Whether the log ends in it, so that nothing says how high the rocket went.
    pub(super) to_the_end: bool,
}

/// How [`stays`] takes the climb.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Walk {
    /// As one, from its first sample.
    Whole,
    /// From its first sample, and afresh from each fall past the noise, which ends a stay as a climb does. A height the track
    /// fell from, such as a pad's that moved, hides in the whole a sensor that sticks below it. But a dip parts a stop in two
    /// here, and the later part has no climb into it to say how high the rocket went. So neither walk stands for the other.
    FromEachFall,
}

/// The stays before the track's top and about it: a sensor at the end of its range, or a logger that writes
/// its last good value, says nothing of what the rocket did there. `points` are the samples in time order,
/// each its index, time and filtered height, `from` the first in flight and `at` the top's place among them.
/// `step_m` is the step the heights are written in, and `fall_m` how far the track falls past its top for sure.
///
/// A flight climbs to its top without a stop. So a stay before the top shows as a highest height so far that
/// the track doesn't pass until it climbs on, by more than a step and [`STUCK_WITHIN_M`]. At each such climb the
/// track is asked how long it stayed at the height before. A smaller one leaves the stay within reach of the
/// next height. The heights asked stand that far apart and each walk back ends `fall_m` below, so a sample is gone
/// over no more than about six times, however long and slow the climb.
///
/// `walk` says whether the climb is taken whole or from each fall.
pub(super) fn stays(
    time: &[f64],
    points: &[(usize, f64, f64)],
    (from, at): (usize, usize),
    lost: &[Gap],
    (step_m, fall_m): (f64, f64),
    walk: Walk,
) -> Vec<Stay> {
    let mut found = Vec::new();
    // The climb's first sample, its highest so far and the last asked. The rise is taken from the last height asked, not from
    // the highest: a sensor that catches up slowly for how fast its log samples never jumps from one sample to the next.
    let (mut first, mut highest, mut asked) = (from, from, from);
    for j in from + 1..=at {
        let falls = walk == Walk::FromEachFall && points[highest].2 - points[j].2 > fall_m;
        let rises = points[j].2 - points[asked].2 > step_m + STUCK_WITHIN_M;
        if falls || rises {
            found.extend(stay(
                time,
                &points[..=j],
                (first, highest),
                lost,
                (step_m, fall_m),
            ));
            asked = j;
        }
        if falls {
            first = j;
        }
        if falls || points[j].2 > points[highest].2 {
            highest = j;
        }
    }
    found.extend(stay(time, points, (from, at), lost, (step_m, fall_m)));
    found
}

/// How long a stretch of the pad gives one level as [`drifted_to_m`] follows it, s: HPR Sim's choice. It outlasts a gust or a
/// spike.
const DRIFT_STRETCH_S: f64 = 10.0;

/// The longest a flight is taken to last, s: HPR Sim's choice. A sensor that stuck in one and lets go before it lands has
/// held its height for less, so a level the track keeps longer began on the pad.
const LONGEST_FLIGHT_S: f64 = 1200.0;

/// The height the pad's own level has drifted to before the climb, m, up or down, or `level_m`, the level read, where it stayed
/// within a step and [`STUCK_WITHIN_M`] of that or can't be followed. It was read over a rest of `rested_s`, which must last a
/// stretch: a shorter one may hold a height in the climb. `points` are the samples from the log's start to the track's top, and
/// `step_m` the step the heights are written in.
///
/// A barometer left on the pad for hours reads the weather, by tens of meters. Past the pad's allowance that is no climb, and
/// what the track stays at there says nothing of a sensor that stuck in one. So the median of each [`DRIFT_STRETCH_S`] is
/// followed, by one rule: the level falls with the track at once, and rises with it by no more than a step and
/// [`STUCK_WITHIN_M`] from one stretch to the next.
///
/// No level followed so from the pad goes up with the rocket past the pad's noise. One stretch may hold the liftoff and lift it
/// by that much, and a sensor stuck just above by that much again, which together stay within that noise. A larger rise may be the climb,
/// or a sensor stuck in it, so the level stays below. The track is followed on from there apart, by the same rule. Once that has
/// lasted over [`LONGEST_FLIGHT_S`] of samples it can't have begun in the flight, and is the pad's: the rocket was carried, or its bay
/// opened. A level left too low makes more of the track count as in flight, which can withhold a sound apogee.
pub(super) fn drifted_to_m(
    points: &[(usize, f64, f64)],
    rested_s: f64,
    level_m: f64,
    step_m: f64,
) -> f64 {
    if rested_s < DRIFT_STRETCH_S {
        return level_m;
    }
    let within_m = step_m + STUCK_WITHIN_M;
    let mut rest = points;
    // The pad's level, and the one the track was last followed to, with how long that has lasted. A gap or a
    // clock's jump holds no samples that say so, and counts for no more than a stretch.
    let mut pad_m: Option<f64> = None;
    let (mut followed_m, mut followed_s) = (f64::NEG_INFINITY, 0.0);
    while let Some(&(_, starts_s, _)) = rest.first() {
        let (stretch, later) =
            rest.split_at(rest.partition_point(|(_, t, _)| *t < starts_s + DRIFT_STRETCH_S));
        let mut heights: Vec<f64> = stretch.iter().map(|(.., h)| *h).collect();
        heights.sort_by(f64::total_cmp);
        let Some(&median_m) = heights.get(heights.len() / 2) else {
            break;
        };
        if median_m > followed_m + within_m {
            followed_s = 0.0;
        }
        followed_m = median_m;
        if pad_m.is_none_or(|pad_m| median_m <= pad_m + within_m) || followed_s > LONGEST_FLIGHT_S {
            pad_m = Some(median_m);
        }
        if let Some(&(_, next_s, _)) = later.first() {
            followed_s += (next_s - starts_s).min(DRIFT_STRETCH_S);
        }
        rest = later;
    }
    pad_m
        .filter(|drifted_m| (drifted_m - level_m).abs() > within_m)
        .unwrap_or(level_m)
}

/// `points`, but beside one of `cuts` none is higher than the highest sample within `half` places of it. There the
/// track is read off a line ([`at_the_edge`]), which carries a climb on past a sensor that has stopped, such as one
/// that stuck half a second before 3 s of its log were lost.
pub(super) fn as_sampled(
    points: &[(usize, f64, f64)],
    heights: &[f64],
    cuts: &[Gap],
    half: usize,
) -> Vec<(usize, f64, f64)> {
    let highest_about = |k: usize| {
        let window = k.saturating_sub(half)..(k + half + 1).min(heights.len());
        heights[window].iter().copied().fold(f64::NAN, f64::max)
    };
    points
        .iter()
        .map(|&(k, t, h)| {
            let beside = opening(cuts, k.saturating_sub(half), 2 * half).is_some();
            (k, t, if beside { h.min(highest_about(k)) } else { h })
        })
        .collect()
}

/// The stay about place `at` of `points`, or `None` where the track is there no longer than a flight can be.
/// `points` end with the jump to a higher height, or with the log.
///
/// Within a height `d` of its top a coast climbs for no more than `√(2d/g)`, as drag only slows it sooner, and
/// a canopy then lets the rocket down through `d` in `d/v`, `v` no less than [`SLOWEST_CANOPY_M_S`]. The heights
/// here lie within a step and [`STUCK_WITHIN_M`] of the top as written, so the true ones lie within a step
/// more. The median's window adds what it flattens. Time in `lost`, the log's [`gaps`], isn't counted, and
/// says nothing of the window. A slow rate that lasts is no gap, and its time counts, from its first interval.
///
/// No canopy holds a rocket at a height that its track then jumps up from, and what rises through it isn't flattened. There
/// the rocket climbed through `d`, or a charge's jolt at its top made the jump and it had fallen through `d` too: `2√(2d/g)` at
/// the most. That matters in a slow log, whose median's window of two intervals would hide a stay of seconds.
///
/// Noise takes the track below that height, but by less than `fall_m`. Only the time at the height counts there, as a
/// noisy track's highest sample stands above a coast's top, and the coast is near it for less time still. But the
/// time within `fall_m` is asked the same, with a `d` of that and a step, as noise leaves few samples near the
/// highest. A stay runs from where the track last stood `fall_m` below to where it next does: a noisy sample
/// just inside would give the speed the track climbs in at as none.
fn stay(
    time: &[f64],
    points: &[(usize, f64, f64)],
    (from, at): (usize, usize),
    lost: &[Gap],
    (step_m, fall_m): (f64, f64),
) -> Option<Stay> {
    let (index, _, altitude_m) = *points.get(at)?;
    let level = altitude_m - step_m - STUCK_WITHIN_M;
    let near = |j: &usize| points[*j].2 > altitude_m - fall_m;
    // The jump that ends a stay before the top is higher than it, and no part of it.
    let jumps = points.last().is_some_and(|last| last.2 > altitude_m);
    let end = points.len() - usize::from(jumps);
    let outer_first = (from..at).rev().take_while(near).last().unwrap_or(at);
    let outer_last = (at + 1..end).take_while(near).last().unwrap_or(at);
    let at_level = |j: &usize| points[*j].2 >= level;
    let first = (outer_first..=at).find(at_level).unwrap_or(at);
    let last = (at..=outer_last).rev().find(at_level).unwrap_or(at);
    let parted = |j: usize| {
        let before = points[j].0;
        self::at(lost, before).is_some_and(|gap| gap.before == before)
    };
    let lasts_s = |j: usize| points[j + 1].1 - points[j].1;
    let half_at_level = |j: usize| if at_level(&j) { 0.5 } else { 0.0 };
    let at_its_top_s: f64 = (first..last)
        .filter(|&j| !parted(j))
        .map(|j| (half_at_level(j) + half_at_level(j + 1)) * lasts_s(j))
        .sum();
    let near_it_s: f64 = (outer_first..outer_last)
        .filter(|&j| !parted(j))
        .map(lasts_s)
        .sum();
    let window_s = MEDIAN_WINDOW_S.max(2.0 * interval_beside(time, lost, index, 0.0));
    let flown_s = |within_m: f64| coasts_s(within_m) + within_m / SLOWEST_CANOPY_M_S + window_s;
    let level_m = 2.0 * step_m + STUCK_WITHIN_M;
    let at_most_s = if jumps {
        flown_s(level_m).min(2.0 * coasts_s(level_m))
    } else {
        flown_s(level_m)
    };
    if at_its_top_s <= at_most_s && near_it_s <= flown_s(fall_m + step_m) {
        return None;
    }
    let to_the_end = !jumps && outer_last + 1 == end;
    let (before, from_s, _) = *points.get(outer_first.checked_sub(1)?)?;
    let (after, to_s, _) = if jumps || to_the_end {
        *points.last()?
    } else {
        *points.get(outer_last + 1)?
    };
    Some(Stay {
        gap: Gap {
            before,
            after,
            from_s,
            to_s,
            hides: Hides::Stuck,
        },
        altitude_m,
        to_the_end,
    })
}

/// How long a coast takes over its last `within_m`, and a fall from rest over its first, s: `√(2 d/g)`.
fn coasts_s(within_m: f64) -> f64 {
    (2.0 * within_m / STANDARD_GRAVITY_MPS2).sqrt()
}

/// The stays on the way down, among the samples from `from` to `to`: stretches over which the track holds one
/// height while the rocket falls on. [`stays`] finds those before the top and about it.
///
/// A canopy lets a rocket down no slower than [`SLOWEST_CANOPY_M_S`], and as it opens it may throw the rocket up, to
/// fall back. So the track, as written, is within a step and [`STUCK_WITHIN_M`] of a height for no longer than either
/// takes over a step more, and the median's window. Time in `lost`, the log's [`gaps`], isn't counted.
///
/// A rocket may truly stay at a height, in a tree or on a hillside. From there it starts down at rest. Its last sample
/// within `w`, a step and [`STUCK_WITHIN_M`], of that height may come as it falls, no faster than `√(2 g w)`. So by the
/// next, `Δ` later, it is no more than `Δ √(2 g w) + g Δ²/2` lower. A track that drops further, by more than a height
/// may wander, fell on unseen: the sensor stopped, not the rocket. Where the log lost the samples up to the next one,
/// the track can't tell the two apart, so any drop past that wander ends a stay. A stay is looked for back from each
/// such drop, no further than the drop before. The work goes as the samples.
///
/// `step_m` is the step the heights are written in.
pub(super) fn stays_on_the_way_down(
    time: &[f64],
    filtered: &[f64],
    (from, to): (usize, usize),
    lost: &[Gap],
    step_m: f64,
) -> Vec<Gap> {
    let wanders_m = step_m + STUCK_WITHIN_M;
    // How fast a rocket that starts down from rest may already fall at its last sample there.
    let fallen_m_s = (2.0 * STANDARD_GRAVITY_MPS2 * wanders_m).sqrt();
    let held: Vec<usize> = (from..=to).filter(|&k| filtered[k].is_finite()).collect();
    let parted = |before: usize| at(lost, before).is_some_and(|gap| gap.before == before);
    let mut found = Vec::new();
    // The first sample after the last such drop.
    let mut since = 0;
    for next in 1..held.len() {
        let (last, after) = (held[next - 1], held[next]);
        let next_s = time[after] - time[last];
        // Samples lost here hide how it came down, and a fall from rest covers any drop in time.
        let falls_on_m = if parted(last) {
            0.0
        } else {
            (fallen_m_s + 0.5 * STANDARD_GRAVITY_MPS2 * next_s) * next_s
        };
        if filtered[last] - filtered[after] <= wanders_m + falls_on_m {
            continue;
        }
        let (mut first, mut stayed_s) = (next - 1, 0.0);
        while first > since && (filtered[held[first - 1]] - filtered[last]).abs() <= wanders_m {
            first -= 1;
            if !parted(held[first]) {
                stayed_s += time[held[first + 1]] - time[held[first]];
            }
        }
        // It starts at the last sample before it, or at its own first, right when written, just after a drop.
        let before = held[first.saturating_sub(1).max(since)];
        since = next;
        let window_s = MEDIAN_WINDOW_S.max(2.0 * interval_beside(time, lost, last, 0.0));
        let level_m = 2.0 * step_m + STUCK_WITHIN_M;
        let flown_s = (level_m / SLOWEST_CANOPY_M_S).max(2.0 * coasts_s(level_m));
        if stayed_s > flown_s + window_s {
            found.push(Gap {
                before,
                after,
                from_s: time[before],
                to_s: time[after],
                hides: Hides::Stuck,
            });
        }
    }
    found
}

/// A track without the samples of its sensor's [`stays_on_the_way_down`], as if the log had lost them. A window, a
/// rate or a count that took them in would read the sensor, not the rocket.
pub(super) struct Falling {
    pub(super) track: Track,
    pub(super) filtered: Vec<f64>,
    /// The log's gaps and the stays, in time order, between the samples left.
    pub(super) gaps: Vec<Gap>,
    /// The samples left, as the whole track counts them.
    kept: Vec<usize>,
}

impl Falling {
    /// The `track`, its `filtered` heights and the log's `gaps` without the samples in `stays`, both in time order.
    /// A gap inside a stay is part of it.
    pub(super) fn new(track: &Track, filtered: &[f64], gaps: &[Gap], stays: &[Gap]) -> Self {
        let mut all = stays.to_vec();
        for gap in gaps {
            let around = stays.partition_point(|stay| stay.after < gap.after);
            if stays
                .get(around)
                .is_some_and(|stay| stay.before <= gap.before)
            {
                all[around].hides = Hides::StuckAndLost;
            } else {
                all.push(*gap);
            }
        }
        all.sort_by_key(|gap| gap.before);
        let mut ahead = stays.iter().peekable();
        let kept: Vec<usize> = (0..filtered.len())
            .filter(|&k| {
                while ahead.next_if(|stay| stay.after <= k).is_some() {}
                ahead.peek().is_none_or(|stay| k <= stay.before)
            })
            .collect();
        let left = |values: &[f64]| kept.iter().map(|&k| values[k]).collect::<Vec<f64>>();
        let mut falling = Self {
            track: Track {
                time_s: left(&track.time_s),
                height_m: left(&track.height_m),
                ..*track
            },
            filtered: left(filtered),
            gaps: Vec::new(),
            kept,
        };
        for gap in &mut all {
            (gap.before, gap.after) = (falling.upto(gap.before), falling.upto(gap.after));
        }
        falling.gaps = all;
        falling
    }

    /// The last sample left up to sample `index` of the whole track. A stay starts after a sample, so there is one.
    pub(super) fn upto(&self, index: usize) -> usize {
        self.kept
            .partition_point(|kept| *kept <= index)
            .saturating_sub(1)
    }
}

/// The interval past which a log is slow, s: under about 2.2 samples a second, HPR Sim's choice. A clock that jumps in such a log
/// with nothing lost leaves a gap that holds an interval's flight too, and near the top a rocket's speed changes by much of
/// itself in one. The slower of the speeds beside the gap then takes any time to cover that height, and hides the jump. In
/// a faster log what it hides is less than the bounds on the times leave room for.
const SLOW_LOG_S: f64 = 0.45;

/// How long before the track's top a sensor that let go is asked whether it still catches up ([`caught_up_late`]), s, or
/// [`CATCH_UP_INTERVALS`] of a slower log's.
const CATCH_UP_S: f64 = 1.0;

/// The least of a log's intervals [`CATCH_UP_S`] spans. The last interval into a top is near level whatever came before it.
/// HPR Sim's choice.
const CATCH_UP_INTERVALS: f64 = 2.5;

/// The share of `g t²/2` a coast is surely under its top `t` before it ([`caught_up_late`]). It is all of it for a coast. The
/// tenth is HPR Sim's choice, room for the end of a burn, as a chord can't show just when the motor stopped.
const LEAST_COAST_SHARE: f64 = 0.9;

/// Whether a sensor that stayed at one height until sample `after` was still catching up as its track reached its top, at
/// place `at` of `points`. The track then climbs into the top as no coast does, in one of two ways. The top is the highest
/// sample, up to half an `interval_s` from the track's own top, and `stirs_m` what noise and steps may have moved the climb by.
///
/// - Sooner than a coast ([`least_coast_s`]), from any sample since then within [`CATCH_UP_S`] of it, or a slow log's few intervals, or from the last.
/// - Slower than one: from some sample since then, `t` before the top, it climbs less than [`LEAST_COAST_SHARE`] of the
///   `g t²/2` a coast without drag does. Drag only makes a coast climb more in its last `t`. A motor that burned since makes it climb less, so no sample is
///   asked from which the track still speeds up, by more than `stirs_m` could make of a chord over [`SPEED_WINDOW_S`].
///
/// A sensor that lets go does not stand at the rocket's height at once. If it is still behind when it meets the rocket
/// coming down, the track's top is that meeting, and the rocket was higher.
pub(super) fn caught_up_late(
    points: &[(usize, f64, f64)],
    (after, at): (usize, usize),
    interval_s: f64,
    stirs_m: f64,
) -> bool {
    let Some(&(_, top_s, top_m)) = points.get(at) else {
        return false;
    };
    let since = points.partition_point(|(k, ..)| *k < after);
    let asked_s = CATCH_UP_S.max(CATCH_UP_INTERVALS * interval_s);
    // The chord from place `j` to the first sample a good while later, if the top isn't sooner.
    let speed_from = |j: usize, on: &mut usize| {
        let (_, t, h) = points[j];
        while *on > j + 1 && points[*on - 1].1 - t >= SPEED_WINDOW_S {
            *on -= 1;
        }
        let lasts_s = points[*on].1 - t;
        (lasts_s >= SPEED_WINDOW_S).then(|| (points[*on].2 - h) / lasts_s)
    };
    let (mut on, mut fastest_m_s, mut coasts) = (at, f64::NEG_INFINITY, true);
    (since..at).rev().enumerate().any(|(back, j)| {
        let (_, t, h) = points[j];
        if let Some(speed_m_s) = speed_from(j, &mut on) {
            fastest_m_s = fastest_m_s.max(speed_m_s);
            coasts &= speed_m_s + stirs_m / SPEED_WINDOW_S >= fastest_m_s;
        }
        let (climbs_s, climbs_m) = (top_s - t, top_m - h);
        let coasts_s = (climbs_s - 0.5 * interval_s).max(0.0);
        let sooner =
            climbs_s + 0.5 * interval_s < least_coast_s((climbs_m - stirs_m).max(0.0), 0.0);
        let least_m = LEAST_COAST_SHARE * 0.5 * STANDARD_GRAVITY_MPS2 * coasts_s * coasts_s;
        let slower = coasts && climbs_m + stirs_m < least_m;
        slower || (sooner && (back == 0 || climbs_s <= asked_s))
    })
}

/// The highest the rocket could have been while its sensor stayed at one height ([`stays`]), m on the filtered
/// track. The clock ran on, so the speed `v` the track climbs in at binds on its own, with a fit's noise
/// more, or what a step of `step_m` at either end of its chord makes of it: the rocket is no higher than
/// [`climbed_and_fell_m`] allows. If a motor still burned as the sensor stuck, no speed binds, and only the
/// fall does: `g G²/2` in all of the time `G`. The track then still speeds up into the stay, or ends it higher
/// than a coast from that speed climbs, as for a gap ([`pushed`]). Nor does a speed bind that is taken from
/// `on_pad`, the last sample at the pad's level, or before: the motor may have lit since.
pub(super) fn top_while_stuck_m(
    time: &[f64],
    heights: &[f64],
    filtered: &[f64],
    gap: &Gap,
    step_m: f64,
    on_pad: Option<usize>,
) -> f64 {
    let (h1, h2, length_s) = (filtered[gap.before], filtered[gap.after], gap.length_s());
    let g = STANDARD_GRAVITY_MPS2;
    let coasts_at = entry(time, heights, filtered, gap)
        .filter(|entry| !entry.speeds_up && on_pad.is_none_or(|pad| entry.from > pad))
        .map(|entry| entry.speed_m_s.max(0.0) + SPEED_NOISE_M_S.max(step_m / HALF_CHORD_S))
        .filter(|speed| {
            let climbing_s = length_s.min(speed / g);
            h2 - h1 <= speed * climbing_s - 0.5 * g * climbing_s * climbing_s
        });
    coasts_at.map_or(h2 + 0.5 * g * length_s * length_s, |speed| {
        climbed_and_fell_m((h1, h2), speed, length_s)
    })
}

/// The share of a coast's time without drag that one with drag still takes ([`least_coast_s`]). With `v` its steady
/// fall nose first, a coast is `(v²/g) ln sec(g t/v)` under its top `t` before it, from `dv/dt = −g (1 + (u/v)²)` for
/// its speed `u`. In steps of up to 10 m, climbing for up to [`MAX_INTERVAL_S`], it takes 0.6 of the time or more
/// where `v` is 30 m/s or more. HPR Sim's choice.
const FASTEST_COAST_SHARE: f64 = 0.6;

/// The least time, s, a coast takes to climb `climbed_m` and be no more than `short_m` under its top. Without drag it
/// is `√(2d/g)` from its top when `d` under it. A motor that still burned would only have made the rocket slower
/// before, and so take longer.
pub(super) fn least_coast_s(climbed_m: f64, short_m: f64) -> f64 {
    let from_top_s = |under_m: f64| (2.0 * under_m / STANDARD_GRAVITY_MPS2).sqrt();
    FASTEST_COAST_SHARE * (from_top_s(climbed_m + short_m) - from_top_s(short_m))
}

/// How many samples either side of sample `k` the median takes in a log steady at the rate it has there, by
/// the longer interval beside `k`; no more than the log's own `half`.
pub(super) fn places_at(time: &[f64], k: usize, half: usize) -> usize {
    half_window(local_interval(time, k)).min(half)
}

/// How far from sample `k` half of the median's window lies, s: `half + 1` of its samples, `k`'s own with
/// them, are no further off. At `k` the median reads no lower than a coast does that long from its top.
fn half_the_window_s(time: &[f64], k: usize, half: usize) -> f64 {
    let (mut first, mut last, mut reach_s) = (k, k, 0.0);
    for _ in 0..half {
        let back = first.checked_sub(1).map(|j| time[k] - time[j]);
        let on = time.get(last + 1).map(|t| t - time[k]);
        match (back, on) {
            (Some(back), on) if on.is_none_or(|on| back <= on) => {
                (first, reach_s) = (first - 1, back);
            }
            (_, Some(on)) => (last, reach_s) = (last + 1, on),
            _ => break,
        }
    }
    reach_s
}

/// The heights' median about a top the log samples slower than most of its length, or `None` where it doesn't.
///
/// The median takes `half` samples either side, a count set by the log's median interval. A log that slows
/// down before its top has them reach seconds from it, where a coast is well below its top. So about the top,
/// each window is worked out again as a steady log's at the rate there ([`places_at`]). It is from the first
/// sample whose own such window stands at `risen_m` or higher, the climb's mark, from sample `head` on: the
/// window by count can mix the climb with the pad, or the descent with it, and pass the mark late. It is to
/// `half` past the highest of `filtered`, at `top_at` and as long as it holds.
///
/// It is used only where it stands no lower than the top by count, at a sample whose window by count lost a
/// coast more than [`NOISE_M`]. And the track must stay within [`STUCK_WITHIN_M`] of that top from one to the other:
/// a log that slows as a charge fires falls in between, and shows the charge's jolt, not a higher top. A top by
/// count before the climb's mark is the pad's samples mixed with later ones, and has no such say.
pub(super) fn about_a_slow_top(
    time: &[f64],
    heights: &[f64],
    filtered: &[f64],
    (head, risen_m, top_at): (usize, f64, usize),
    half: usize,
) -> Option<Vec<f64>> {
    if half < 2 {
        return None;
    }
    let top = filtered[top_at];
    let holds = |k: &usize| filtered[*k].total_cmp(&top).is_eq();
    let top_to = (top_at..time.len())
        .take_while(holds)
        .last()
        .unwrap_or(top_at);
    let at_rate = |k: usize| {
        let places = places_at(time, k, half);
        let window = k.saturating_sub(places)..(k + places + 1).min(time.len());
        let parted = time[window.clone()]
            .windows(2)
            .any(|pair| pair[1] - pair[0] > MAX_INTERVAL_S * (1.0 + CLOCK_SHARE));
        if places == half || parted || !filtered[k].is_finite() {
            return filtered[k];
        }
        let mut window: Vec<f64> = heights[window]
            .iter()
            .copied()
            .filter(|h| h.is_finite())
            .collect();
        median(&mut window).unwrap_or(filtered[k])
    };
    let past = |k: usize| (k + half + 1).min(time.len());
    // How low a window by count can read a coast's top, when it is `half` of the log's longest intervals
    // to either side. A log that keeps its rate is done with here.
    let loses = |reach_s: f64| 0.5 * STANDARD_GRAVITY_MPS2 * reach_s * reach_s > NOISE_M;
    let longest_s = time[head..past(top_to)]
        .windows(2)
        .map(|pair| pair[1] - pair[0])
        .fold(0.0, f64::max);
    if !loses((number_of_samples(half) + 0.5) * longest_s) {
        return None;
    }
    let from = (head..past(top_to)).find(|&k| at_rate(k) >= risen_m)?;
    let to = past(top_to.max(from));
    let mut by_rate = filtered.to_vec();
    for (k, height_m) in by_rate.iter_mut().enumerate().take(to).skip(from) {
        *height_m = at_rate(k);
    }
    let reads_low = |k: usize| {
        by_rate[k] >= top && loses(half_the_window_s(time, k, half) + 0.5 * local_interval(time, k))
    };
    let stays = |k: &usize| by_rate[*k] > top - STUCK_WITHIN_M;
    let slows = if from > top_at {
        (from..to).any(reads_low)
    } else {
        (from..=top_at).rev().take_while(stays).any(reads_low)
            || (top_at..to).take_while(stays).any(reads_low)
    };
    slows.then_some(by_rate)
}

/// The most the median can read a coast's top low, m, in a log that slows about it and whose windows still go by
/// count, `half` samples either side ([`about_a_slow_top`] leaves them so where that loses little). `first` to
/// `last` is the median's top, at `top`. The true top lies nearest one of the samples beside it that stand no lower
/// than it, out to where the track leaves it by more than [`NOISE_M`], as at a charge. There the median reads no lower
/// than a coast does [`half_the_window_s`] and half an interval from its top, which for a steady log is
/// [`peak_bound_m`](super::peak_bound_m). 0 for a log that keeps its rate there, and where one of `gaps` lies near,
/// whose own term says more. So too past the longest interval the median reaches across.
pub(super) fn lost_by_count_m(
    time: &[f64],
    heights: &[f64],
    gaps: &[Gap],
    (first, last, top): (usize, usize, f64),
    half: usize,
) -> f64 {
    let loses = |reach_s: f64| 0.5 * STANDARD_GRAVITY_MPS2 * reach_s * reach_s;
    let (from, to) = (
        first.saturating_sub(2 * half),
        (last + 2 * half + 1).min(time.len()),
    );
    // Two long intervals: one alone is a few samples lost, and the log keeps its rate.
    let (_, longest_s) = time[from..to]
        .windows(2)
        .map(|pair| pair[1] - pair[0])
        .fold((0.0_f64, 0.0_f64), |(most, next), s| {
            (most.max(s), next.max(s.min(most)))
        });
    if loses((number_of_samples(half) + 0.5) * longest_s) <= NOISE_M
        || longest_s > MAX_INTERVAL_S * (1.0 + CLOCK_SHARE)
        || opening(gaps, from, to - from).is_some()
    {
        return 0.0;
    }
    let near = |k: &usize| heights[*k].is_nan() || (heights[*k] - top).abs() <= NOISE_M;
    let back = (first.saturating_sub(half)..=first).rev().take_while(near);
    let on = (first + 1..(last + half + 1).min(time.len())).take_while(near);
    back.chain(on)
        .filter(|&k| heights[k] >= top)
        .map(|k| loses(half_the_window_s(time, k, half) + 0.5 * local_interval(time, k)))
        .fold(0.0, f64::max)
}

/// The most the median can read a coast's top low by about samples `first` to `last`, m, at the times the log
/// samples there. With `places` either side, it reads no lower than the `places + 1` samples nearest the top
/// do. The top is furthest from those midway between two samples `places + 1` apart, so it is half their
/// span `s` away at most, and a coast is `g s²/8` lower there. A span with a long gap in it is left out: the
/// median doesn't reach across one.
pub(super) fn lost_at_a_top_m(time: &[f64], (first, last): (usize, usize), places: usize) -> f64 {
    let spans = first.saturating_sub(places + 1)..=last;
    let widest_s = spans
        .filter_map(|k| time.get(k..=k + places + 1))
        .filter(|span| {
            span.windows(2)
                .all(|pair| pair[1] - pair[0] <= MAX_INTERVAL_S * (1.0 + CLOCK_SHARE))
        })
        .map(|span| span[places + 1] - span[0])
        .fold(0.0, f64::max);
    0.125 * STANDARD_GRAVITY_MPS2 * widest_s * widest_s
}

/// The speed the track climbs into a gap at.
#[derive(Debug, Clone, Copy)]
struct Entry {
    /// The last chord of at least [`HALF_CHORD_S`], less what gravity alone takes off it by the
    /// chord's end, m/s.
    speed_m_s: f64,
    /// Whether it climbs, and faster than over the chord before, by more than a fit's noise.
    speeds_up: bool,
    /// The sample the chord starts from.
    from: usize,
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
            from: middle,
        }
    };
    let (smooth, raw) = (along(filtered), along(heights));
    Some(Entry {
        speed_m_s: smooth.speed_m_s.max(raw.speed_m_s),
        speeds_up: smooth.speeds_up || raw.speeds_up,
        from: middle,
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

/// Whether the climb's speed peaks in `gap`: it still rises as the gap opens, and doesn't as it ends. A
/// motor burned out there, and how fast it took the rocket no sample shows. The speed at either end is the
/// samples' chord over [`HALF_CHORD_S`] or just more, as the median reaches across a short gap, and `fits` are
/// the climb's fits clear of any, each its sample, its time and its speed. Going away from the gap, the speed
/// rises to it once a fit is slower than that chord by more than the noise of two, and falls to it once one is
/// as much faster.
pub(super) fn peaks_in(
    time: &[f64],
    heights: &[f64],
    fits: &[(usize, f64, f64)],
    gap: &Gap,
) -> bool {
    let chord = |from: usize, to: usize| (heights[to] - heights[from]) / (time[to] - time[from]);
    let first_change = |speed: f64, (_, _, fit): &(usize, f64, f64)| {
        Some(fit - speed).filter(|change| change.abs() > 2.0 * SPEED_NOISE_M_S)
    };
    let rises_in = time
        .partition_point(|t| *t <= gap.from_s - HALF_CHORD_S + 1e-9)
        .checked_sub(1)
        .and_then(|from| {
            let speed = chord(from, gap.before);
            let before = &fits[..fits.partition_point(|(k, ..)| *k < gap.before)];
            before.iter().rev().find_map(|fit| first_change(speed, fit))
        })
        .is_some_and(|change| change < 0.0);
    let to = time.partition_point(|t| *t < gap.to_s + HALF_CHORD_S - 1e-9);
    let rises_out = (to < time.len())
        .then(|| chord(gap.after, to))
        .and_then(|speed| {
            let after = &fits[fits.partition_point(|(k, ..)| *k <= gap.after)..];
            after.iter().find_map(|fit| first_change(speed, fit))
        })
        .is_some_and(|change| change > 0.0);
    rises_in && !rises_out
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
        return coast_m.max(fell_from_m(filtered, gap));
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

/// The highest a body could have been in `gap`, however it climbed in: nothing falls faster than from rest at
/// `g`, so `g G²/2` above the height it ends at, m on the filtered track.
pub(super) fn fell_from_m(filtered: &[f64], gap: &Gap) -> f64 {
    let length_s = gap.length_s();
    filtered[gap.after] + 0.5 * STANDARD_GRAVITY_MPS2 * length_s * length_s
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
/// clock that jumped leaves the jump, as the height it passes over is nil. In a `slow` log ([`SLOW_LOG_S`]) the height is
/// covered at the mean of the two, or at the faster where the fall slows. The speeds are chords
/// over up to [`DESCENT_TAIL_S`] either side, no further than the next of `gaps`, and between samples
/// `first` and `last`: the climb's ends or the descent's, as a chord across the top is near level.
/// With no such chord, or the two of opposite signs, the whole gap is unexplained.
fn unexplained_s(
    time: &[f64],
    heights: &[f64],
    gaps: &[Gap],
    at: usize,
    (first, last): (usize, usize),
    slow: bool,
) -> f64 {
    let gap = &gaps[at];
    let start = at
        .checked_sub(1)
        .map_or(first, |before| gaps[before].after.max(first));
    let end = gaps
        .get(at + 1)
        .map_or(last, |after| after.before.min(last));
    let chord = |from: usize, to: usize| (heights[to] - heights[from]) / (time[to] - time[from]);
    let from = time
        .partition_point(|t| *t < gap.from_s - DESCENT_TAIL_S)
        .max(start);
    let to = time
        .partition_point(|t| *t <= gap.to_s + DESCENT_TAIL_S)
        .saturating_sub(1)
        .min(end);
    let speeds = (from < gap.before && gap.after < to)
        .then(|| (chord(from, gap.before), chord(gap.after, to)));
    let covered = heights[gap.after] - heights[gap.before];
    match speeds {
        Some((v1, v2)) if v1 * v2 > 0.0 => {
            // In a slow log, how fast it went on the way, at the most the two bear out. Gravity slows a climb evenly, and
            // drag sooner than that, so their mean. A fall that slows may have opened its canopy anywhere in the gap, so
            // the faster of the two.
            let (before, after) = (v1.abs(), v2.abs());
            let speed = if !slow {
                before.min(after)
            } else if v1 < 0.0 && after < before {
                before
            } else {
                0.5 * (before + after)
            } * v1.signum();
            (gap.length_s() - (covered / speed).max(0.0)).max(0.0)
        }
        _ => gap.length_s(),
    }
}

/// The rate of a leg from sample `from` at `from_s` to sample `to` over the parts of it outside
/// `gaps`, height over time as the track gives them; `None` when no gap lies in the leg. Infinite
/// when the gaps leave none of it. A sensor's stay is left in where `canopies_told`: its samples are all there,
/// so the clock ran on, and the heights at the leg's ends still give one canopy's rate. Where the leg may hold
/// two canopies, a stay may hide the first, so it counts as any gap does.
pub(super) fn apart(
    time: &[f64],
    filtered: &[f64],
    gaps: &[Gap],
    (from, from_s): (usize, f64),
    to: usize,
    canopies_told: bool,
) -> Option<f64> {
    let (mut lost_s, mut lost_m) = (0.0, 0.0);
    for gap in gaps
        .iter()
        .filter(|gap| !canopies_told || gap.hides != Hides::Stuck)
    {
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
/// falling into the gap. The leg goes on through the gap at the speed the fall over the last
/// [`DESCENT_TAIL_S`] before it settles to ([`settles_at`]), until it has lost the gap's height or used
/// its time. A leg that starts from rest at apogee averages less than that speed, so to stop it at the
/// gap, or to take in the next canopy's part of it, reads slow.
///
/// Infinite where it still gathers speed into the gap, as how fast it went on can't be told: with
/// less than [`SETTLING_S`] from the top to the gap, where that fall's second half is faster than its
/// first by more than `margin_m` of noise, or where it falls as fast as a free one.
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
    let speed = settles_at(speed, 0.5 * (time[start] + gap.from_s) - from_s);
    if gathers || speed.is_infinite() {
        return Some(f64::INFINITY);
    }
    let on_s = gap.length_s().min(lost_m / speed);
    Some((filtered[from] - filtered[gap.before] + speed * on_s) / (gap.from_s + on_s - from_s))
}

/// The steady speed, m/s, that a fall from rest under drag settles to, if it falls at `speed` after
/// `fallen_s`: the `v` of `speed = v tanh(g t/v)`, found by halving. Infinite where that is no slower
/// than a free fall.
fn settles_at(speed: f64, fallen_s: f64) -> f64 {
    let free = STANDARD_GRAVITY_MPS2 * fallen_s;
    if speed.is_nan() || speed >= free {
        return f64::INFINITY;
    }
    let (mut below, mut above) = (0.0, 1.0);
    // Halved in `speed / v`, which lies between 0, a free fall, and 1, a steady one.
    for _ in 0..40 {
        let middle = 0.5 * (below + above);
        if (middle * free / speed).tanh() / middle > 1.0 {
            below = middle;
        } else {
            above = middle;
        }
    }
    speed / above
}

#[cfg(test)]
mod tests {
    use super::*;

    fn number(k: usize) -> f64 {
        f64::from(u32::try_from(k).unwrap())
    }

    /// A track that falls at 20 m/s to 40 m, holds that height for 20 s and falls on from rest, its samples `every_s`
    /// apart and in steps of `step_m`, the fall starting `phase` of an interval after a sample.
    fn from_a_tree(every_s: f64, step_m: f64, phase: f64) -> (Vec<f64>, Vec<f64>) {
        let let_go_s = 5.0 + ((20.0 / every_s).round() + phase) * every_s;
        (0..)
            .map(|k: u32| f64::from(k) * every_s)
            .map(|t| {
                let free_s = (t - let_go_s).max(0.0);
                let height = 40.0 + 20.0 * (5.0 - t).max(0.0)
                    - 0.5 * STANDARD_GRAVITY_MPS2 * free_s * free_s;
                let written = if step_m > 0.0 {
                    (height / step_m).round() * step_m
                } else {
                    height
                };
                (t, written)
            })
            .take_while(|(_, height)| *height > 0.0)
            .unzip()
    }

    /// In a slow log the height in a gap is covered at the mean of the speeds beside it. A climb from 58 to 10 m/s over 5 s of lost
    /// samples covers 170 m, which the slower speed takes 17 s for, so a clock that jumped 3 s on would pass. Where the fall
    /// slows, as a canopy opens, it is covered at the faster speed. A fast log keeps the slower one.
    #[test]
    fn a_slow_logs_gap_is_covered_at_the_speeds_beside_it() {
        let gap = |time: &[f64]| Gap {
            before: 2,
            after: 3,
            from_s: time[2],
            to_s: time[3],
            hides: Hides::Lost,
        };
        let left_s = |time: &[f64], heights: &[f64], slow: bool| {
            unexplained_s(time, heights, &[gap(time)], 0, (0, 5), slow)
        };
        // 58 m/s before and 10 after, 170 m between, at their mean of 34 m/s: 5 s of flight, in 8 s.
        let climb = [0.0, 58.0, 116.0, 286.0, 296.0, 306.0];
        let time = [0.0, 1.0, 2.0, 10.0, 11.0, 12.0];
        assert!((left_s(&time, &climb, true) - 3.0).abs() < 1e-9);
        assert!(left_s(&time, &climb, false) <= 0.0);
        // Down at 30 m/s, then at 6 under a main: 120 m between, at the faster 4 s of 8.
        let fall = [400.0, 370.0, 340.0, 220.0, 214.0, 208.0];
        assert!((left_s(&time, &fall, true) - 4.0).abs() < 1e-9);
        assert!(left_s(&time, &fall, false) <= 0.0);
    }

    /// A rocket that comes loose from a tree falls from rest, whatever part of the fall the log's samples catch, so its
    /// stay there is never told as a sensor's. At the same rates, a sensor that stops for 10 s of a fall at 10 m/s is.
    #[test]
    fn a_fall_from_rest_ends_no_stay_and_a_sensor_let_go_does() {
        for every_s in [0.02, 0.05, 0.1, 0.2, 0.3, 0.35, 0.4, 0.45, 0.5, 0.7, 1.0] {
            for step_m in [0.0, 0.304_8, 1.0] {
                for tenths in 0..10_u32 {
                    let (time, heights) = from_a_tree(every_s, step_m, 0.1 * f64::from(tenths));
                    let to = time.len() - 1;
                    let stays = stays_on_the_way_down(&time, &heights, (0, to), &[], step_m);
                    let what = format!("every {every_s} s in {step_m} m, phase {tenths}");
                    assert!(stays.is_empty(), "{what}: {stays:?}");
                }
                let count = (10.0 / every_s).round();
                let (time, heights): (Vec<f64>, Vec<f64>) = (0..)
                    .map(f64::from)
                    .take_while(|k| *k < 2.0 * count)
                    .map(|k| (k * every_s, 400.0 - 10.0 * every_s * k))
                    .map(|(t, h)| (t, if (5.0..15.0).contains(&t) { 350.0 } else { h }))
                    .unzip();
                let to = time.len() - 1;
                let stays = stays_on_the_way_down(&time, &heights, (0, to), &[], step_m);
                assert_eq!(stays.len(), 1, "every {every_s} s in {step_m} m: {stays:?}");
                assert!(
                    stays[0].from_s <= 5.0 && stays[0].to_s >= 15.0 - 1e-9,
                    "{stays:?}"
                );
            }
        }
    }

    /// `v tanh(g t/v)` solved for `v`: what a fall from rest falls at gives back what it settles to, to a part in a
    /// million, and a fall as fast as a free one settles to nothing.
    #[test]
    fn a_fall_settles_to_its_steady_speed() {
        let g = STANDARD_GRAVITY_MPS2;
        for steady in [5.0_f64, 20.0, 36.0, 60.0] {
            for fallen_s in [1.0, 2.0, 4.0, 10.0] {
                let speed = steady * (g * fallen_s / steady).tanh();
                let settled = settles_at(speed, fallen_s);
                assert!((settled / steady - 1.0).abs() < 1e-6, "{steady}: {settled}");
            }
        }
        assert_eq!(settles_at(g * 2.0, 2.0), f64::INFINITY);
        assert_eq!(settles_at(f64::NAN, 2.0), f64::INFINITY);
    }

    /// A drogue of 36 m/s let go at the top, its samples lost from 4.25 s on: it falls at 29 m/s into the gap and
    /// settles in it. A leg that held it all the way averages no more than the one followed through the gap.
    #[test]
    fn a_drogue_followed_into_a_gap_goes_on_to_its_steady_speed() {
        let (g, steady) = (STANDARD_GRAVITY_MPS2, 36.0_f64);
        let fallen = |t: f64| steady * steady / g * (g * t / steady).cosh().ln();
        for to in [60, 80, 120] {
            let time: Vec<f64> = (0..=200).map(|k| 0.1 * number(k)).collect();
            let heights: Vec<f64> = time.iter().map(|t| 500.0 - fallen(*t)).collect();
            let gap = Gap {
                before: 42,
                after: to,
                from_s: time[42],
                to_s: time[to],
                hides: Hides::Lost,
            };
            let held = (heights[0] - heights[to]) / time[to];
            let read = let_down_through(&time, &heights, &gap, (0, 0.0), 6.3).unwrap();
            assert!(
                read > 0.995 * held && read < 1.03 * held,
                "{read} for {held}"
            );
        }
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
                        let filtered = median_between(&time, &heights, (half, 1.0), &gaps);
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

    /// A log that samples its pad every 0.1 s and its flight every 0.01 s holds no interval longer than
    /// 0.1 s, whatever the rounding of its clock. With a pad every 0.12 s the pad's last intervals are
    /// holes, up to the flight's first sample, and none is a gap.
    #[test]
    fn a_pad_sampled_at_the_threshold_opens_no_hole() {
        for (pad_s, ends_at) in [(0.1, None), (0.12, Some(40))] {
            for from_s in [-7.3, 0.0, 0.7, 1338.0] {
                let slow_s = |k: usize| pad_s * number(k);
                let time: Vec<f64> = (0..200)
                    .map(|k| from_s + slow_s(k.min(40)) + 0.01 * number(k.max(40) - 40))
                    .collect();
                let heights = vec![0.0; 200];
                let last = holes(&time, &heights, 0.1).last().map(|hole| hole.after);
                assert_eq!(last, ends_at, "{pad_s} {from_s}");
                assert_eq!(gaps(&time, &heights, 0.1).len(), 0, "{pad_s} {from_s}");
            }
        }
    }

    /// A log that slows from 50 samples a second to 1 a few samples past a gap at a flight's top: the line
    /// next to the gap is the fast samples', and not the later fall's carried back over the top.
    #[test]
    fn a_log_that_slows_past_a_gap_reads_no_higher_top() {
        // A coast to its top at 0 s, then a fall that a drogue holds from 3 s on.
        let height = |t: f64| {
            let held_s = (t - 3.0).max(0.0);
            1_000.0 - 0.5 * STANDARD_GRAVITY_MPS2 * (t * t - held_s * held_s)
        };
        for fast in 2..12 {
            let coast = (0..200).map(|k| 0.02 * number(k) - 6.0);
            let past = (0..fast).map(|k| 1.0 + 0.02 * number(k));
            let slow = (1..20).map(|k| 0.98 + 0.02 * number(fast) + number(k));
            let time: Vec<f64> = coast.chain(past).chain(slow).collect();
            let heights: Vec<f64> = time.iter().map(|t| height(*t)).collect();
            let gaps = gaps(&time, &heights, 0.5);
            let after = gaps.first().map(|gap| gap.after);
            assert_eq!(after, Some(200), "{fast}: {gaps:?}");
            for half in [3, 6, 12] {
                let filtered = median_between(&time, &heights, (half, 0.02), &gaps);
                for k in 200..200 + fast {
                    let past_m = filtered[k] - heights[k];
                    assert!(past_m.abs() < 3.0, "{fast} {half} {k}: {past_m}");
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
            hides: Hides::Lost,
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
            hides: Hides::Lost,
        };
        for gaps in [vec![found[0]], vec![cut, found[0]]] {
            for half in [1, 2, 7, 40] {
                let filtered = median_between(&time, &heights, (half, 0.05), &gaps);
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
                    let filtered = median_between(&time, &heights, (half, 1.0), &gaps);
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
            hides: Hides::Lost,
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

    /// A coast with drag, worked out from the speed's own closed form: `(v²/g) ln sec(g t/v)` under its top `t` before
    /// it. With a steady fall of 30 m/s or more none climbs into its top sooner than [`least_coast_s`], at any
    /// step and interval the readings take. At 20 m/s one in 10 m steps does.
    #[test]
    fn no_coast_climbs_into_its_top_sooner() {
        let g = STANDARD_GRAVITY_MPS2;
        let under_m = |t: f64, v: f64| -v * v / g * (g * t / v).cos().ln();
        let sooner = |v: f64, short_m: f64, over_s: f64| {
            let short_s = v / g * (-g * short_m / (v * v)).exp().acos();
            let from_s = short_s + over_s;
            let climbed_m = under_m(from_s, v) - short_m;
            assert!((under_m(short_s, v) - short_m).abs() < 1e-9);
            over_s < least_coast_s(climbed_m, short_m)
        };
        for v in [30.0, 40.0, 60.0, 120.0, 400.0] {
            for step_m in [0.0, 0.3048, 1.0, 3.0, 10.0] {
                for over_s in [0.002, 0.05, 0.2, 0.5, 1.0, 2.0] {
                    let short_m = 2.0 * (NOISE_M + step_m);
                    assert!(!sooner(v, short_m, over_s), "{v}, {step_m}, {over_s}");
                }
            }
        }
        assert!(sooner(20.0, 26.0, 1.0));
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
                hides: Hides::Lost,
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

    /// Stays may overlap: a short one starts with a longer or lies inside it. Joined, a search still finds what a scan does.
    #[test]
    fn a_search_of_joined_stays_finds_what_a_scan_does() {
        let gaps: Vec<Gap> = [
            (2, 9),
            (2, 4),
            (3, 5),
            (8, 11),
            (14, 15),
            (18, 24),
            (19, 20),
        ]
        .into_iter()
        .map(|(before, after)| Gap {
            before,
            after,
            from_s: number(before),
            to_s: number(after),
            hides: Hides::Stuck,
        })
        .collect();
        let joined = joined(&gaps);
        let ends: Vec<(usize, usize)> = joined.iter().map(|gap| (gap.before, gap.after)).collect();
        assert_eq!(ends, [(2, 11), (14, 15), (18, 24)]);
        for index in 0..60 {
            let t = 0.5 * number(index) + 0.1;
            let near = gaps
                .iter()
                .any(|gap| gap.from_s - 0.7 < t && t < gap.to_s + 0.7);
            assert_eq!(within(&joined, t, 0.7), near, "{t}");
        }
    }
}
