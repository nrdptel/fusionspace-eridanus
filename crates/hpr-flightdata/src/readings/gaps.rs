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
    /// Its samples are all there, as from a sensor that stopped, let go and still had to catch up at the end. The clock ran on.
    Behind,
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
        if self.hides == Hides::Behind {
            return format!(
                "the track stays at one height for a time and then still catches up, between {from_s:.2} s and {to_s:.2} s, as \
                 a sensor that sticks and lets go does"
            );
        }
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

/// The interval past which a log is slow, s: under about 2.2 samples a second, HPR Sim's choice. A clock that jumps in such a log
/// with nothing lost leaves a gap that holds an interval's flight too, and near the top a rocket's speed changes by much of
/// itself in one. The slower of the speeds beside the gap then takes any time to cover that height, and hides the jump. In
/// a faster log what it hides is less than the bounds on the times leave room for.
const SLOW_LOG_S: f64 = 0.45;

/// The share of what gravity alone makes of a coast that one is surely seen to keep ([`caught_up_late`], [`comes_in_straight`]).
/// It is all of it for a coast. The tenth is HPR Sim's choice, room for the end of a burn, as a chord can't show just when the
/// motor stopped.
const LEAST_COAST_SHARE: f64 = 0.9;

/// The slowest steady fall nose first a coast is taken to have, m/s, HPR Sim's choice: the most drag slows a climb by.
const SLOWEST_NOSE_FIRST_M_S: f64 = 30.0;

/// How far under its top a coast is `t` before it, m, with the most drag: `(v²/g) ln sec(g t/v)`, `v` being
/// [`SLOWEST_NOSE_FIRST_M_S`] ([`FASTEST_COAST_SHARE`] has where it comes from). Any distance once `g t/v` is a right angle.
fn most_coast_m(before_s: f64) -> f64 {
    let angle = STANDARD_GRAVITY_MPS2 * before_s / SLOWEST_NOSE_FIRST_M_S;
    if angle < std::f64::consts::FRAC_PI_2 {
        -SLOWEST_NOSE_FIRST_M_S.powi(2) / STANDARD_GRAVITY_MPS2 * angle.cos().ln()
    } else {
        f64::INFINITY
    }
}

/// Whether a sensor that stayed at one height until sample `after` was still catching up as its track reached its top, at
/// place `at` of `points`. The track then climbs into the top as no coast does, in one of two ways. The top is the highest
/// sample, up to half an `interval_s` from the track's own top, and `stirs_m` what noise and steps may have moved the climb by.
///
/// - Further than a coast with the most drag ([`most_coast_m`]) in the same time, from any sample since then.
/// - Less than one with none: from some sample since then, `t` before the top, it climbs less than [`LEAST_COAST_SHARE`] of the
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
    let mut coasts = Coasts::into(points, at, stirs_m);
    (since..at).rev().any(|j| {
        let (_, t, h) = points[j];
        let (climbs_s, climbs_m) = (top_s - t, top_m - h);
        let coasts_s = (climbs_s - 0.5 * interval_s).max(0.0);
        let least_m = LEAST_COAST_SHARE * 0.5 * STANDARD_GRAVITY_MPS2 * coasts_s * coasts_s;
        let slower = coasts.from(j) && climbs_m + stirs_m < least_m;
        slower || climbs_m - stirs_m > most_coast_m(climbs_s + 0.5 * interval_s)
    })
}

/// Whether the track still speeds up on the way to its top, as a motor makes it, asked back from the top.
struct Coasts<'a> {
    points: &'a [(usize, f64, f64)],
    /// The far end of the last chord.
    on: usize,
    fastest_m_s: f64,
    /// What noise and steps can make of a chord's speed, m/s.
    stirs_m_s: f64,
    coasts: bool,
}

impl<'a> Coasts<'a> {
    fn into(points: &'a [(usize, f64, f64)], at: usize, stirs_m: f64) -> Self {
        Self {
            points,
            on: at,
            fastest_m_s: f64::NEG_INFINITY,
            stirs_m_s: stirs_m / SPEED_WINDOW_S,
            coasts: true,
        }
    }

    /// Whether the track no longer speeds up from place `j` on, each `j` before the last one asked. The speed is the chord's to
    /// the first sample [`SPEED_WINDOW_S`] later, if the top isn't sooner.
    fn from(&mut self, j: usize) -> bool {
        let (_, t, h) = self.points[j];
        while self.on > j + 1 && self.points[self.on - 1].1 - t >= SPEED_WINDOW_S {
            self.on -= 1;
        }
        let lasts_s = self.points[self.on].1 - t;
        if lasts_s >= SPEED_WINDOW_S {
            let speed_m_s = (self.points[self.on].2 - h) / lasts_s;
            self.fastest_m_s = self.fastest_m_s.max(speed_m_s);
            self.coasts &= speed_m_s + self.stirs_m_s >= self.fastest_m_s;
        }
        self.coasts
    }
}

/// How much longer than it must a stretch may be over which the track is asked how it bends into its top
/// ([`comes_in_straight`]), s, HPR Sim's choice. The last samples of a catch-up may be the falling rocket's own, which bends it.
const BEND_ROOM_S: f64 = 1.0;

/// A track that comes into its top too straight for a coast ([`comes_in_straight`]).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Straight {
    /// How long before the top the stretch asked starts, s, and how far the track climbs in it, m.
    pub(super) over_s: f64,
    pub(super) climbs_m: f64,
    /// How far the track stands above the straight line from the stretch's start to the top, m, and how far a coast
    /// does at least.
    pub(super) bends_m: f64,
    pub(super) least_m: f64,
}

/// Whether the track comes into its top, at place `at` of `points`, as only a sensor that catches up does: straighter than
/// gravity lets a coast, and with a corner at the top ([`turns_a_corner`]).
///
/// Gravity bends a coast: `a` after one sample and `b` before another, it stands `g a b/2` above the straight line between the
/// two, and further with drag, which only slows it more. A sensor that stuck or fell behind and catches up at a steady speed
/// comes in straight, at whatever speed, until it meets the rocket on its way down. The rocket was then higher than the
/// track's top. Neither sign is enough alone. A weak motor that burned until a second or two before the top comes in straight,
/// but turns there no sooner than gravity turns it. A canopy that stops the climb turns it sooner, but bends it further.
///
/// A charge that fires at a coast's top can lift the track for a moment, and that makes a straight end and a corner of it. So a
/// stretch that the track coasts into ([`coasts_into`]) isn't a sensor's.
///
/// The bend is asked over the last stretch in which [`LEAST_COAST_SHARE`] of a coast's, at its middle, is more than the
/// `stirs_m` noise and steps may make of it, and up to [`BEND_ROOM_S`] longer. The stretch starts no sooner than place `from`,
/// the first in flight, nor where the track still speeds up ([`Coasts`]), as in a disturbance's swing or in a logger's repeated
/// heights. The corner is asked at every sample back to there, of the `logged` heights where they are given: a median of three
/// samples `interval_s` apart cuts a corner off.
pub(super) fn comes_in_straight(
    points: &[(usize, f64, f64)],
    logged: Option<&[f64]>,
    (from, at): (usize, usize),
    interval_s: f64,
    stirs_m: f64,
) -> Option<Straight> {
    let &(_, top_s, top_m) = points.get(at)?;
    let mut coasts = Coasts::into(points, at, stirs_m);
    let mut first_s = None;
    // The samples the corner is asked of, and the place of their top, which the median puts up to a sample late or two early.
    let turning: Vec<(usize, f64, f64)> = points
        .iter()
        .map(
            |&(k, t, h)| match logged.and_then(|heights| heights.get(k)) {
                Some(&as_logged) if as_logged.is_finite() => (k, t, as_logged),
                _ => (k, t, h),
            },
        )
        .collect();
    let turns_at = (at.saturating_sub(1)..points.len().min(at + 3)).fold(at, |top, k| {
        if turning[k].2 > turning[top].2 {
            k
        } else {
            top
        }
    });
    let mut corner = false;
    for j in (from..at).rev() {
        let (_, t, h) = points[j];
        let over_s = top_s - t;
        if first_s.is_some_and(|first_s| over_s > first_s + BEND_ROOM_S) || !coasts.from(j) {
            return None;
        }
        corner = corner
            || (j < turns_at && turns_a_corner(&turning, (j, turns_at), interval_s, stirs_m));
        let middle = nearest(points, (j + 1, at), 0.5 * (t + top_s));
        let (_, middle_s, middle_m) = points[middle];
        let (a, b) = (middle_s - t, top_s - middle_s);
        let least_m = LEAST_COAST_SHARE * 0.5 * STANDARD_GRAVITY_MPS2 * a * b;
        if least_m <= stirs_m {
            continue;
        }
        first_s.get_or_insert(over_s);
        let bends_m = middle_m - (h * b + top_m * a) / over_s;
        if corner && bends_m + stirs_m < least_m && !coasts_into(points, (from, j), interval_s) {
            return Some(Straight {
                over_s,
                climbs_m: top_m - h,
                bends_m,
                least_m,
            });
        }
    }
    None
}

/// How long each of the two chords is that show a coast before a straight stretch ([`coasts_into`]), s, and how much the rocket
/// slows from one to the next, in g. HPR Sim's choices: it slows by 1 g without drag, the half is room for noise, and a coast
/// with more drag than the most isn't told. Without it a charge at the top costs more sound flights their apogee.
const COAST_SEEN_S: f64 = 1.0;
const COAST_SLOWS_G: std::ops::RangeInclusive<f64> = 0.5..=2.5;

/// Whether the track slows into place `j` of `points`, from place `from` on, as a coast does. A sensor that catches up at a
/// steady speed doesn't slow, and one that lets go speeds up.
pub(super) fn coasts_into(
    points: &[(usize, f64, f64)],
    (from, j): (usize, usize),
    interval_s: f64,
) -> bool {
    let over_s = COAST_SEEN_S.max(interval_s);
    let (_, last_s, last_m) = points[j];
    // A quarter of a chord short is still two chords.
    if points[from].1 > last_s - 1.75 * over_s {
        return false;
    }
    let (_, middle_s, middle_m) = points[nearest(points, (from, j), last_s - over_s)];
    let (_, first_s, first_m) = points[nearest(points, (from, j), last_s - 2.0 * over_s)];
    let slows_by_m_s =
        (middle_m - first_m) / (middle_s - first_s) - (last_m - middle_m) / (last_s - middle_s);
    // Two samples at one place or time give no number, and that is no coast.
    let slows = slows_by_m_s / (0.5 * (last_s - first_s));
    if !COAST_SLOWS_G.contains(&(slows / STANDARD_GRAVITY_MPS2)) {
        return false;
    }
    // A sensor that stuck for a moment in there and then climbed on slows over the whole of it too, but climbs faster in a later
    // half of a chord than in the one before. Where the samples are too far apart for halves, only the chords are asked.
    let ends = [2.0, 1.5, 1.0, 0.5, 0.0].map(|chords| {
        let (_, t, m) = points[nearest(points, (from, j), last_s - chords * over_s)];
        (t, m)
    });
    let climbs = |k: usize| {
        let ((from_s, from_m), (to_s, to_m)) = (ends[k], ends[k + 1]);
        (to_s - from_s > 0.25 * over_s).then(|| (to_m - from_m) / (to_s - from_s))
    };
    let most_m_s = 0.5 * STANDARD_GRAVITY_MPS2 * over_s;
    !(0..3).any(|k| {
        climbs(k)
            .zip(climbs(k + 1))
            .is_some_and(|(before, after)| after - before > most_m_s)
    })
}

/// The place in `first..=last` of the sample nearest to `at_s`, s.
fn nearest(points: &[(usize, f64, f64)], (first, last): (usize, usize), at_s: f64) -> usize {
    let after = points.partition_point(|(_, t, _)| *t < at_s).min(last);
    if after > first && points[after].1 - at_s > at_s - points[after - 1].1 {
        after - 1
    } else {
        after.max(first)
    }
}

/// Whether the track turns at its top, at place `at` of `points`, more sharply than gravity turns a coast, judged by how far it
/// climbs from place `j` and falls in as long after.
///
/// A coast that tops out `d` after its highest sample climbs `g (t + d)²/2 - g d²/2` in the `t` before that sample, and falls
/// `g (t - d)²/2 - g d²/2` in the `t` after it: `g t²` in all, whatever `d` is, up to half an `interval_s`. Drag makes the climb
/// more, by no more than [`most_coast_m`] has it. A motor that burned since makes it less, and drag or a canopy the fall. A
/// sensor that meets the falling rocket at a steady `u` climbs `u t`, and is past `g t²` for some `t` unless `u` is slow.
///
/// Steps and noise count twice at the top. They are allowed a step, and [`STUCK_WITHIN_M`] at each.
fn turns_a_corner(
    points: &[(usize, f64, f64)],
    (j, at): (usize, usize),
    interval_s: f64,
    stirs_m: f64,
) -> bool {
    let (_, from_s, from_m) = points[j];
    let (_, top_s, top_m) = points[at];
    let climbs_s = top_s - from_s;
    let to = nearest(points, (at, points.len() - 1), top_s + climbs_s);
    // With no height after the top, or none for longer than that, nothing says how it turned.
    if to == at {
        return false;
    }
    let (_, to_s, to_m) = points[to];
    let falls_s = to_s - top_s;
    // What the noise leaves of `stirs_m`, which counts both twice.
    let step_m = 0.5 * stirs_m - NOISE_M;
    let falls = |t: f64| 0.5 * STANDARD_GRAVITY_MPS2 * t.max(0.0).powi(2);
    // The top is latest or soonest where the two times differ.
    let late_s = 0.5 * interval_s;
    let most_m = [late_s, -late_s]
        .map(|d| most_coast_m((climbs_s + d).max(0.0)) + falls(falls_s - d) - 2.0 * falls(late_s));
    let turns_m = (top_m - from_m) + (top_m - to_m);
    turns_m - (2.0 * STUCK_WITHIN_M + step_m) > most_m[0].max(most_m[1])
}

/// How long a coast takes over its last `within_m`, and a fall from rest over its first, s: `√(2 d/g)`.
fn coasts_s(within_m: f64) -> f64 {
    (2.0 * within_m / STANDARD_GRAVITY_MPS2).sqrt()
}

/// How many times the level of a stay that was told is read again ([`stays_on_the_way_down`]), HPR Sim's choice.
const LEVEL_READS: usize = 2;

/// How many times as long as a height lasts a stay that ends on the ground must be ([`stays_on_the_way_down`]), HPR Sim's choice. Two
/// samples a second in 0.8 m of noise bring two heights of a sound descent together, then a drop past any fall's: it took 2 of the 2,000
/// synthetic flights of sets A and B for stopped sensors at 1.
const LANDS_AFTER: f64 = 2.0;

/// The stays on the way down, among the samples from `from` to `to`: stretches over which the track holds one
/// height while the rocket falls on. [`stays`] finds those before the top and about it.
///
/// Nothing falls faster than gravity lets it. So a rocket that stood `h` higher a time `T` ago falls at no more than
/// `h/T + g T/2`, and in the `Δ` to the next height it comes no more than `Δ (h/T + g T/2) + g Δ²/2` lower. Every sample of the
/// stay asks that, and the least counts. To each `h` a step and [`STUCK_WITHIN_M`] are added, `w`. A track that drops further
/// than that, by more than `w` again, fell on unseen: the sensor stopped, not the rocket.
///
/// A stay is looked for back from each such drop, twice. The first look asks for samples within `w` of the last height,
/// and a drop of more than `w` and [`NOISE_M`]. In loud noise the last height is no level: the running median takes it from both
/// sides of the drop, so it is the stay's lowest. So the second look takes the median of the last [`MEDIAN_WINDOW_S`] for the
/// level and lets each sample stand `w` and [`NOISE_M`] from it. The drop must then be more than twice that, out of the noise on both
/// sides. In the last [`DESCENT_TAIL_S`], the least the main's rate is read over, once is enough: a stop there reads as the main. And the
/// track must come down more slowly than the slowest canopy lets a rocket ([`SLOWEST_CANOPY_M_S`]): a sound track in a gust falls
/// behind and catches up too.
///
/// The first look ends at the last drop, the second at the last that was as large as it asks. So the work goes as the samples.
///
/// The ground cuts the last drop short, so there the stay must instead last longer than the slowest canopy takes through `w`, and
/// at least [`LANDS_AFTER`] times as long as a height lasts. And a
/// logger may write each height several times before the next. So a stay lasts a height longer than the heights beside it do
/// ([`heights_last_s`]), and `Δ` is no less than they last. Nor is one shorter than the median's window told.
///
/// Where the log lost the samples up to the next height, a fall from rest covers any drop in time, so how the track came
/// down can't be told. Any drop past `w` then ends a stay, but it must last longer than a canopy could hold the rocket at
/// one height, or a rocket hang there as its canopy throws it up: `d/v` for [`SLOWEST_CANOPY_M_S`] or `2√(2 d/g)`, `d` a step more
/// than `w`, and the median's window. So must one whose drop is no more than noise makes. Time in
/// `lost`, the log's [`gaps`], isn't counted.
///
/// What is left of a stay would read as a slow canopy. So once one is told, its level is read again over all of it, and its start with
/// it, up to [`LEVEL_READS`] times, back past any drop to the last stay's end: the first sample within `w` of the level, with none
/// further off between than `w` and [`NOISE_M`].
///
/// `step_m` is the step the heights are written in.
pub(super) fn stays_on_the_way_down(
    time: &[f64],
    filtered: &[f64],
    (from, to): (usize, usize),
    lost: &[Gap],
    step_m: f64,
) -> Vec<Gap> {
    let g = STANDARD_GRAVITY_MPS2;
    let wanders_m = step_m + STUCK_WITHIN_M;
    let near_m = wanders_m + NOISE_M;
    let points: Vec<(usize, f64, f64)> = (from..=to)
        .filter(|&k| filtered[k].is_finite())
        .map(|k| (k, time[k], filtered[k]))
        .collect();
    let parted = |j: usize| at(lost, points[j].0).is_some_and(|gap| gap.before == points[j].0);
    // The time from one sample to the next, but for what the log lost.
    let logged_s = |j: usize| {
        if parted(j) {
            0.0
        } else {
            points[j + 1].1 - points[j].1
        }
    };
    let changes: Vec<(usize, f64)> = (1..points.len())
        .filter(|&j| points[j].2 - points[j - 1].2 != 0.0)
        .map(|j| (j, points[j].1))
        .collect();
    let falls_on_m = |speed_m_s: f64, over_s: f64| (speed_m_s + 0.5 * g * over_s) * over_s;
    // The first sample within `wanders_m` of a level, back from place `at` to `since` with none between further off than `most_m`.
    let back_to = |level_m: f64, most_m: f64, at: usize, since: usize| {
        (since..at)
            .rev()
            .map(|j| (j, (points[j].2 - level_m).abs()))
            .take_while(|(_, off_m)| *off_m <= most_m)
            .filter(|(_, off_m)| *off_m <= wanders_m)
            .last()
            .map_or(at, |(j, _)| j)
    };
    let mut found = Vec::new();
    // The first sample after the last drop, after the last as large as the second look asks, and after the last stay.
    let (mut past_any, mut past_large, mut past_stay) = (0, 0, 0);
    for next in 1..points.len() {
        let last = next - 1;
        let ((before, last_s, last_m), (after, after_s, after_m)) = (points[last], points[next]);
        let (next_s, drop_m) = ((after_s - last_s).max(0.0), last_m - after_m);
        // No stay lets a rocket fall less than this. Where samples are lost, a fall from rest covers any drop in time.
        let least_m = if parted(last) {
            0.0
        } else {
            falls_on_m(g * coasts_s(wanders_m), next_s)
        };
        if drop_m <= wanders_m + least_m {
            continue;
        }
        let lands = next + 1 == points.len();
        let level_m = |from: usize, over_s: f64| {
            let mut stood: Vec<f64> = points[from..next]
                .iter()
                .rev()
                .take_while(|(_, t, _)| last_s - t <= over_s)
                .map(|(.., h)| *h)
                .collect();
            median(&mut stood).unwrap_or(last_m)
        };
        let stayed_s = |first: usize| (first..last).map(logged_s).sum::<f64>();
        // Whether the drop is one that no fall from the stay back to place `first` makes.
        let falls_too_far = |first: usize| {
            let usual_s = heights_last_s(&changes, (first, next)).max(next_s);
            let stood_s = stayed_s(first) + next_s - usual_s;
            // The fastest the rocket may fall by the last height, by each sample of the stay.
            let mut ago_s = next_s - usual_s;
            let mut fastest_m_s = f64::INFINITY;
            for j in (first..last).rev() {
                ago_s += logged_s(j);
                if ago_s > 0.0 {
                    let fell_m = (points[j].2 - last_m).max(0.0) + wanders_m;
                    fastest_m_s = fastest_m_s.min(fell_m / ago_s + 0.5 * g * ago_s);
                }
            }
            !parted(last)
                && stood_s >= MEDIAN_WINDOW_S.max(usual_s * (1.0 - CLOCK_SHARE))
                && drop_m > wanders_m + falls_on_m(fastest_m_s, usual_s)
                // The ground cuts the last drop short, so there it is the time stood that tells it from noise. In a slow log two
                // samples stand that long, and noise alone brings two together.
                && (!lands
                    || (stood_s > wanders_m / SLOWEST_CANOPY_M_S
                        && stood_s >= LANDS_AFTER * usual_s * (1.0 - CLOCK_SHARE)))
        };
        let mut first = back_to(last_m, wanders_m, last, past_any);
        let window_s = MEDIAN_WINDOW_S.max(2.0 * interval_beside(time, lost, before, 0.0));
        let hangs_m = 2.0 * step_m + STUCK_WITHIN_M;
        let flown_s = (hangs_m / SLOWEST_CANOPY_M_S).max(2.0 * coasts_s(hangs_m));
        let mut told = stayed_s(first) > flown_s + window_s
            || ((lands || drop_m > near_m) && falls_too_far(first));
        let in_tail = points[points.len() - 1].1 - after_s < DESCENT_TAIL_S;
        if drop_m > if in_tail { near_m } else { 2.0 * near_m } {
            if !told {
                first = back_to(
                    level_m(past_large, MEDIAN_WINDOW_S),
                    near_m,
                    last,
                    past_large,
                );
                told =
                    falls_too_far(first) && falls_at_m_s(&points[first..next]) < SLOWEST_CANOPY_M_S;
            }
            past_large = next;
        }
        past_any = next;
        if !told {
            continue;
        }
        for _ in 0..LEVEL_READS {
            let sooner = back_to(level_m(first, f64::INFINITY), near_m, last, past_stay);
            if sooner >= first {
                break;
            }
            first = sooner;
        }
        // It starts at the last sample before it, or at its own first, right when written, just after a drop.
        let (before, from_s, _) = points[first.saturating_sub(1).max(past_stay)];
        found.push(Gap {
            before,
            after,
            from_s,
            to_s: after_s,
            hides: Hides::Stuck,
        });
        (past_large, past_stay) = (next, next);
    }
    found
}

/// How fast the track falls over `points`, m/s: the least-squares line's, or none where they span no time.
fn falls_at_m_s(points: &[(usize, f64, f64)]) -> f64 {
    let many = number_of_samples(points.len());
    let mean = |of: fn(&(usize, f64, f64)) -> f64| points.iter().map(of).sum::<f64>() / many;
    let (mean_s, mean_m) = (mean(|p| p.1), mean(|p| p.2));
    let (down, over) = points.iter().fold((0.0, 0.0), |(down, over), (_, t, h)| {
        (
            down - (t - mean_s) * (h - mean_m),
            over + (t - mean_s).powi(2),
        )
    });
    if over > 0.0 { down / over } else { 0.0 }
}

/// How long the heights beside a stay last before the next, s: the median of [`RATE_INTERVALS`], on the side where they last
/// longer. A logger that samples its sensor more slowly than it writes gives each height several times. `changes` are the
/// samples whose height isn't the one before's, each its place and its time, and the stay runs from place `first` up to `next`.
fn heights_last_s(changes: &[(usize, f64)], (first, next): (usize, usize)) -> f64 {
    let last_s = |changes: &[(usize, f64)]| {
        let mut lasts: Vec<f64> = changes
            .windows(2)
            .map(|pair| pair[1].1 - pair[0].1)
            .collect();
        median(&mut lasts).unwrap_or(0.0)
    };
    let before = changes.partition_point(|(j, _)| *j <= first);
    let after = changes.partition_point(|(j, _)| *j < next);
    let until = (after + RATE_INTERVALS + 1).min(changes.len());
    let from = before.saturating_sub(RATE_INTERVALS + 1);
    last_s(&changes[from..before]).max(last_s(&changes[after..until]))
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
        .filter(|gap| !canopies_told || !matches!(gap.hides, Hides::Stuck | Hides::Behind))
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

    /// The samples of `flight`, `every_s` apart from `phase` of an interval on, in steps of `step_m`, for 20 s.
    fn sampled(
        (every_s, step_m, phase): (f64, f64, f64),
        flight: impl Fn(f64) -> f64,
    ) -> (Vec<f64>, Vec<f64>) {
        (0..)
            .map(|k: u32| (f64::from(k) + phase) * every_s)
            .take_while(|t| *t < 20.0)
            .map(|t| {
                let height = flight(t);
                let written = if step_m > 0.0 {
                    (height / step_m).round() * step_m
                } else {
                    height
                };
                (t, written)
            })
            .unzip()
    }

    /// A stop of a second is told in a fall at 6 m/s or more, at 4 samples a second and up, by its drop alone. A rocket
    /// thrown up at up to 9 m/s that falls back under gravity makes no such drop, nor does a logger that writes each height
    /// for half a second.
    #[test]
    fn a_short_stop_is_told_by_a_drop_no_fall_makes() {
        for every_s in [0.01, 0.02, 0.05, 0.1, 0.2, 0.25] {
            for step_m in [0.0, 0.304_8, 1.0] {
                for quarters in 0..4_u32 {
                    let logger = (every_s, step_m, 0.25 * f64::from(quarters));
                    let stays = |flight: &dyn Fn(f64) -> f64| {
                        let (time, heights) = sampled(logger, flight);
                        let to = time.len() - 1;
                        stays_on_the_way_down(&time, &heights, (0, to), &[], step_m)
                    };
                    for falls_m_s in [6.0, 9.0, 15.0, 30.0] {
                        let steady = |t: f64| 900.0 - falls_m_s * t;
                        let stopped =
                            |t: f64| steady(if (5.0..6.0).contains(&t) { 5.0 } else { t });
                        let what = format!("{falls_m_s} m/s, {logger:?}");
                        let told = stays(&stopped);
                        assert_eq!(told.len(), 1, "{what}: {told:?}");
                        assert!(
                            told[0].from_s <= 5.0 + every_s && told[0].to_s >= 6.0 - 1e-9,
                            "{what}: {told:?}"
                        );
                        assert!(stays(&steady).is_empty(), "{what}");
                        // One that loses no more than noise may is not told: 3 m, a step and a meter.
                        let half_a_second =
                            |t: f64| steady(if (5.0..5.5).contains(&t) { 5.0 } else { t });
                        let lost_m = falls_m_s * (0.5 + every_s) + 0.5 * step_m;
                        if lost_m < NOISE_M + step_m + STUCK_WITHIN_M {
                            assert!(stays(&half_a_second).is_empty(), "{what}, half a second");
                        }
                        let repeats = |t: f64| steady((t / 0.5).floor() * 0.5);
                        assert!(stays(&repeats).is_empty(), "{what}, repeated");
                    }
                    for up_m_s in [1.0, 3.0, 5.0, 7.0, 9.0] {
                        let thrown = |t: f64| {
                            let since = t - 5.0;
                            if since < 0.0 {
                                900.0 - 20.0 * t
                            } else {
                                800.0 + up_m_s * since - 0.5 * STANDARD_GRAVITY_MPS2 * since * since
                            }
                        };
                        assert!(stays(&thrown).is_empty(), "up at {up_m_s} m/s, {logger:?}");
                    }
                }
            }
        }
    }

    /// Noise that ends the look back inside a stop leaves none of it for the rocket's fall: the stop starts at the first height it
    /// stood at. Without noise it starts at the last sample more than a meter above, and takes in none of the fall before.
    #[test]
    fn a_stop_in_noise_starts_at_the_first_height_it_stood_at() {
        for every_s in [0.05, 0.1, 0.2] {
            for falls_m_s in [5.0, 9.0, 20.0] {
                for swings_m in [0.0, 3.0, -3.0] {
                    let steady = |t: f64| 900.0 - falls_m_s * t;
                    let flight = |t: f64| {
                        let part = (t - 5.5).clamp(0.0, 1.0);
                        let swing_m = swings_m * (std::f64::consts::PI * part).sin().powi(2);
                        steady(if (5.0..8.0).contains(&t) { 5.0 } else { t }) + swing_m
                    };
                    let (time, heights) = sampled((every_s, 0.0, 0.0), flight);
                    let to = time.len() - 1;
                    let told = stays_on_the_way_down(&time, &heights, (0, to), &[], 0.0);
                    let what =
                        format!("{falls_m_s} m/s every {every_s} s, a swing of {swings_m} m");
                    assert_eq!(told.len(), 1, "{what}: {told:?}");
                    let soonest_s = 5.0 - STUCK_WITHIN_M / falls_m_s - every_s;
                    assert!(
                        (soonest_s - 1e-9..=5.0 + 1e-9).contains(&told[0].from_s)
                            && told[0].to_s >= 8.0 - 1e-9,
                        "{what}: {told:?}"
                    );
                }
            }
        }
    }

    /// `heights` with noise of up to `most_m` either way, the same for the same `seed`, as the running median reads them.
    fn in_noise(every_s: f64, heights: &[f64], (most_m, seed): (f64, usize)) -> Vec<f64> {
        let noisy: Vec<f64> = heights
            .iter()
            .enumerate()
            .map(|(k, h)| {
                let mixed = (k + 7_919 * seed + 1).wrapping_mul(2_654_435_761) >> 16 & 0xffff;
                h + most_m * (number(mixed) / 32_767.5 - 1.0)
            })
            .collect();
        running_median(&noisy, half_window(every_s))
    }

    /// Noise of up to 1.75 m, a standard deviation of 1 m, hides no stop of 2 s in a fall at 15 m/s or more, though the running
    /// median's last height before the drop is then the stop's lowest. The stop is told whole: it starts within a sample and a
    /// tenth of a second of where it did, but for one in a hundred. In the same noise a fall with no stop shows none.
    #[test]
    fn a_stop_in_loud_noise_is_told_whole_and_a_fall_in_it_is_none() {
        let (mut late, mut asked) = (0, 0);
        for every_s in [0.01, 0.02, 0.05, 0.1, 0.2] {
            for falls_m_s in [15.0, 25.0, 40.0] {
                for seed in 0..40 {
                    let noise = (1.75, seed);
                    let steady = |t: f64| 900.0 - falls_m_s * t;
                    let what = format!("{falls_m_s} m/s every {every_s} s, noise {seed}");
                    let (time, heights) = sampled((every_s, 0.0, 0.0), steady);
                    let to = time.len() - 1;
                    let sound = in_noise(every_s, &heights, noise);
                    let none = stays_on_the_way_down(&time, &sound, (0, to), &[], 0.0);
                    assert!(none.is_empty(), "{what}: {none:?}");
                    let (time, heights) = sampled((every_s, 0.0, 0.0), |t| {
                        steady(if (5.0..7.0).contains(&t) { 5.0 } else { t })
                    });
                    let stopped = in_noise(every_s, &heights, noise);
                    let told = stays_on_the_way_down(&time, &stopped, (0, to), &[], 0.0);
                    assert_eq!(told.len(), 1, "{what}: {told:?}");
                    let (from_s, to_s) = (told[0].from_s, told[0].to_s);
                    // The median carries a drop up to half its window.
                    assert!((to_s - 7.0).abs() <= 0.15 + every_s, "{what}: {told:?}");
                    assert!(
                        from_s > 5.0 - 0.15 - 2.0 * every_s - 4.0 / falls_m_s,
                        "{what}: {told:?}"
                    );
                    late += usize::from(from_s > 5.1 + every_s);
                    asked += 1;
                }
            }
        }
        println!("{late} of {asked} stops in loud noise start late");
        assert!(100 * late <= asked, "{late} of {asked}");
    }

    /// A track that falls as a canopy does and then drops by 9 m at once, as a charge's jolt or a gust moves it, didn't stand
    /// still, so no sensor stopped. One that stood still before the same drop did.
    #[test]
    fn a_drop_out_of_a_steady_fall_ends_no_stay() {
        for every_s in [0.02, 0.05, 0.1] {
            for falls_m_s in [4.0, 5.0, 7.0, 10.0] {
                let what = format!("{falls_m_s} m/s every {every_s} s");
                let dropped = |t: f64| 900.0 - falls_m_s * t - if t > 5.0 { 9.0 } else { 0.0 };
                let (time, heights) = sampled((every_s, 0.0, 0.0), dropped);
                let to = time.len() - 1;
                let told = stays_on_the_way_down(&time, &heights, (0, to), &[], 0.0);
                assert!(told.is_empty(), "{what}: {told:?}");
                let (time, heights) = sampled((every_s, 0.0, 0.0), |t| {
                    dropped(if (4.0..=5.0).contains(&t) { 4.0 } else { t })
                });
                let told = stays_on_the_way_down(&time, &heights, (0, to), &[], 0.0);
                assert_eq!(told.len(), 1, "{what}: {told:?}");
            }
        }
    }

    /// A stop that noise hides from the first look is told by a drop of 6 m only in the last 2 s, where it would read as the main.
    /// Higher up a drop that small may be a gust's or a swing's, and only one of more than 8 m tells it.
    #[test]
    fn a_small_drop_out_of_noise_ends_a_stay_only_in_the_mains_tail() {
        for every_s in [0.02, 0.05, 0.1] {
            for (drops_m, lands_s, stays) in [
                (6.0, 1.5, 1),
                (6.0, 2.5, 0),
                (6.0, 10.0, 0),
                (10.0, 1.5, 1),
                (10.0, 10.0, 1),
            ] {
                // Down at 6 m/s, level from 6 s to 7 s but for its last sample, which stands 2.5 m lower.
                let (time, heights) = sampled((every_s, 0.0, 0.0), |t| {
                    if t < 6.0 {
                        506.0 - 6.0 * t
                    } else if t < 7.0 - 1.5 * every_s {
                        470.0
                    } else if t < 7.0 - 0.5 * every_s {
                        467.5
                    } else {
                        467.5 - drops_m - 6.0 * (t - 7.0)
                    }
                });
                let to = time.partition_point(|t| *t <= 7.0 + lands_s);
                let told = stays_on_the_way_down(&time, &heights, (0, to), &[], 0.0);
                let what =
                    format!("{drops_m} m, {lands_s} s before the end, every {every_s} s: {told:?}");
                assert_eq!(told.len(), stays, "{what}");
            }
        }
    }

    /// A stop's level is read twice. Its last 0.4 s stand 3 m lower than the rest, with heights of both between. The first level is
    /// that of the end, and carries the start back only to those. The second is that of most of the stop, and carries it back whole.
    #[test]
    fn a_stops_level_is_read_again_from_where_it_started() {
        let every_s = 0.05;
        let falls_m = 25.0 * every_s;
        let mut heights: Vec<f64> = (1..=100_u32)
            .rev()
            .map(|k| 303.0 + falls_m * f64::from(k))
            .collect();
        let starts = heights.len();
        heights.extend([303.0; 30]);
        heights.extend([301.9, 300.9, 303.0, 303.0, 303.0, 303.0].repeat(8));
        heights.extend([301.9, 300.9]);
        heights.extend([300.0; 8]);
        let ends = heights.len();
        heights.extend((1..=100_u32).map(|k| 280.0 - 0.5 * falls_m * f64::from(k)));
        let time: Vec<f64> = (0_u32..)
            .map(|k| f64::from(k) * every_s)
            .take(heights.len())
            .collect();
        let told = stays_on_the_way_down(&time, &heights, (0, time.len() - 1), &[], 0.0);
        assert_eq!(told.len(), 1, "{told:?}");
        assert_eq!(
            (told[0].before, told[0].after),
            (starts - 1, ends),
            "{told:?}"
        );
    }

    /// A last drop of 3.75 m to the ground, in steps of 1 m, out of a fall at 5 m/s. The track passes a step and 1 m in 0.4 s, less than
    /// the slowest canopy takes, so no sensor stopped. One that stood for a second before the same drop did.
    #[test]
    fn a_drop_to_the_ground_ends_a_stay_only_after_longer_than_a_canopy_takes() {
        for (stands_s, stays) in [(0.0, 0), (1.0, 1)] {
            let (time, mut heights) =
                sampled((0.05, 0.0, 0.0), |t| 100.0 - 5.0 * t.min(10.0 - stands_s));
            let to = time.partition_point(|t| *t <= 10.01);
            heights[to] = heights[to - 1] - 3.75;
            let told = stays_on_the_way_down(&time, &heights, (0, to), &[], 1.0);
            assert_eq!(told.len(), stays, "{stands_s} s: {told:?}");
        }
    }

    /// Two descents of the synthetic census, sampled twice a second in about half a meter of noise. The last two heights above the
    /// ground came together by chance, and then a drop larger than any fall's. Neither sensor stopped. A stay of three heights at
    /// one level before that drop is one.
    #[test]
    fn two_heights_that_noise_brings_together_above_the_ground_are_no_stop() {
        let last_of = |heights: &[f64]| {
            let time: Vec<f64> = (0..heights.len()).map(|k| 0.5 * number(k)).collect();
            stays_on_the_way_down(&time, heights, (0, heights.len() - 1), &[], 0.304_8).len()
        };
        let a_895 = [19.51, 15.85, 12.19, 8.23, 7.32, 1.22];
        let b_426 = [16.76, 13.41, 10.06, 8.23, 6.4, 3.96, 3.96, -1.22];
        assert_eq!((last_of(&a_895), last_of(&b_426)), (0, 0));
        let stopped = [19.51, 15.85, 12.19, 8.23, 7.32, 7.62, 1.22];
        assert_eq!(last_of(&stopped), 1);
    }

    /// Two stops with a tenth to half a second of the fall between them, in noise and without, are told as one or two stays, in
    /// order, and neither starts before the other ends. Between them they hold every sample the sensor was stopped at, but for one
    /// flight in a hundred in the loudest noise.
    #[test]
    fn two_stops_close_together_never_overlap() {
        let (mut asked, mut short) = (0, 0);
        for every_s in [0.02, 0.05, 0.1] {
            for tenths in 1..=5_u32 {
                for seed in 0..20 {
                    let again_s = 6.0 + 0.1 * f64::from(tenths);
                    let (time, heights) = sampled((every_s, 0.0, 0.0), |t| {
                        let seen_s = if (5.0..6.0).contains(&t) {
                            5.0
                        } else if (again_s..again_s + 1.0).contains(&t) {
                            again_s
                        } else {
                            t
                        };
                        900.0 - 25.0 * seen_s
                    });
                    let to = time.len() - 1;
                    for most_m in [0.0, 1.0, 1.75] {
                        let heights = in_noise(every_s, &heights, (most_m, seed));
                        let told = stays_on_the_way_down(&time, &heights, (0, to), &[], 0.0);
                        let what = format!(
                            "{tenths} tenths apart every {every_s} s, {most_m} m, {seed}: {told:?}"
                        );
                        assert!((1..=2).contains(&told.len()), "{what}");
                        for pair in told.windows(2) {
                            assert!(pair[0].after <= pair[1].before, "{what}");
                        }
                        let (first, last) = (told[0], told[told.len() - 1]);
                        let window_s = 0.15 + every_s;
                        let whole = first.from_s <= 5.1 + window_s
                            && (last.to_s - again_s - 1.0).abs() <= window_s;
                        assert!(whole || most_m > 1.0, "{what}");
                        (asked, short) = (asked + 1, short + u32::from(!whole));
                    }
                }
            }
        }
        println!("{short} of {asked} pairs of stops aren't told whole");
        assert!(100 * short <= asked, "{short} of {asked}");
    }

    /// A main that throws the rocket up as it opens is no sensor that stopped, however slowly it is logged. The rocket is back at
    /// the height it was thrown from only by falling from its top, so it may fall further by the next sample than one that hung.
    #[test]
    fn a_rocket_thrown_up_in_a_slow_log_is_no_stop() {
        for twentieths in 2..=24_u32 {
            let every_s = 0.05 * f64::from(twentieths);
            for step_m in [0.0, 0.304_8, 1.0] {
                for eighths in 0..8_u32 {
                    for halves in 2..=20_u32 {
                        let up_m_s = 0.5 * f64::from(halves);
                        let logger = (every_s, step_m, 0.125 * f64::from(eighths));
                        let (time, heights) = sampled(logger, |t| {
                            let since = t - 5.0;
                            if since < 0.0 {
                                800.0 - 20.0 * since
                            } else {
                                800.0 + up_m_s * since - 0.5 * STANDARD_GRAVITY_MPS2 * since * since
                            }
                        });
                        let to = time.len() - 1;
                        let told = stays_on_the_way_down(&time, &heights, (0, to), &[], step_m);
                        assert!(told.is_empty(), "up at {up_m_s} m/s, {logger:?}: {told:?}");
                    }
                }
            }
        }
    }

    /// The highest place of a track, and whether it comes into it as only a sensor that catches up does.
    fn straight_into_its_top(
        (every_s, step_m, phase): (f64, f64, f64),
        flight: impl Fn(f64) -> f64,
    ) -> Option<Straight> {
        let (time, heights) = sampled((every_s, step_m, phase), flight);
        let points: Vec<_> = (0..time.len()).map(|k| (k, time[k], heights[k])).collect();
        let at = super::super::arg_max(&heights).unwrap();
        comes_in_straight(&points, None, (0, at), every_s, 2.0 * (NOISE_M + step_m))
    }

    /// A coast to a top at 10 s, one after a motor that pushed the rocket up at a steady speed until 0.5 to 3 s before it, and
    /// one a canopy cuts short don't come in as a sensor does that catches up. One that does at 10 m/s or more is told, whether
    /// the rocket it meets falls free or under a canopy, and as straight.
    #[test]
    fn a_track_that_comes_into_its_top_straight_and_turns_there_is_no_coasts() {
        let g = STANDARD_GRAVITY_MPS2;
        for every_s in [0.01, 0.05, 0.1, 0.2] {
            for step_m in [0.0, 0.304_8, 1.0] {
                for quarters in 0..4_u32 {
                    let logger = (every_s, step_m, 0.25 * f64::from(quarters));
                    let coast = |t: f64| 800.0 - 0.5 * g * (t - 10.0).powi(2);
                    assert_eq!(straight_into_its_top(logger, coast), None, "{logger:?}");
                    for burns_to_s in [7.0, 8.0, 8.5, 9.0, 9.5] {
                        let steady_m_s = g * (10.0 - burns_to_s);
                        let pushed = |t: f64| {
                            coast(t.max(burns_to_s)) - steady_m_s * (burns_to_s - t).max(0.0)
                        };
                        let what = format!("a motor to {burns_to_s} s, {logger:?}");
                        assert_eq!(straight_into_its_top(logger, pushed), None, "{what}");
                    }
                    for cut_short_at_m_s in [15.0, 30.0, 60.0] {
                        // It coasts to 10 s, where a canopy stops it at once.
                        let cut = |t: f64| {
                            let to = t - 10.0;
                            800.0
                                + if to < 0.0 {
                                    cut_short_at_m_s * to - 0.5 * g * to * to
                                } else {
                                    -20.0 * to
                                }
                        };
                        let what = format!("a canopy at {cut_short_at_m_s} m/s, {logger:?}");
                        assert_eq!(straight_into_its_top(logger, cut), None, "{what}");
                    }
                    for catches_up_m_s in [10.0, 20.0, 50.0, 100.0] {
                        for falls_m_s in [5.0, 20.0, 60.0] {
                            // The sample nearest the corner may be this far from it, and that bends the track.
                            if (catches_up_m_s + falls_m_s) * every_s > 12.0 {
                                continue;
                            }
                            let behind = |t: f64| {
                                let to = t - 10.0;
                                800.0
                                    + if to < 0.0 {
                                        catches_up_m_s * to
                                    } else {
                                        -falls_m_s * to
                                    }
                            };
                            let what = format!("{catches_up_m_s} m/s into {falls_m_s}, {logger:?}");
                            let straight = straight_into_its_top(logger, behind);
                            let bends_m = straight.map(|straight| straight.bends_m.abs());
                            let least_m = catches_up_m_s.max(falls_m_s) * every_s + 2.0 * step_m;
                            assert!(
                                bends_m.is_some_and(|m| m <= least_m),
                                "{what}: {straight:?}"
                            );
                        }
                    }
                }
            }
        }
    }

    /// A coast turns no corner at its top, however much drag it has down to a steady fall nose first of 30 m/s and whether it
    /// then falls free or under a canopy, wherever its top lies between two samples. A sensor that
    /// meets the falling rocket at 15 m/s or more turns one, at 5 samples a second and more.
    #[test]
    fn only_a_sensor_that_catches_up_turns_a_corner_at_its_top() {
        let g = STANDARD_GRAVITY_MPS2;
        let turns = |every_s: f64, phase: f64, flight: &dyn Fn(f64) -> f64| {
            let (time, heights) = sampled((every_s, 0.0, phase), flight);
            let points: Vec<_> = (0..time.len()).map(|k| (k, time[k], heights[k])).collect();
            let at = super::super::arg_max(&heights).unwrap();
            let from = points.partition_point(|(_, t, _)| *t < points[at].1 - 3.5);
            (from..at).any(|j| turns_a_corner(&points, (j, at), every_s, 2.0 * NOISE_M))
        };
        for every_s in [0.01, 0.1, 0.2, 0.5, 1.0] {
            for tenths in 0..10_u32 {
                let phase = 0.1 * f64::from(tenths);
                for nose_first_m_s in [30.0_f64, 45.0, 80.0, 200.0] {
                    for falls_m_s in [5.0, 25.0, f64::INFINITY] {
                        let v = nose_first_m_s;
                        let coast = |t: f64| {
                            let to = t - 12.0;
                            if to < 0.0 {
                                let angle = (-g * to / v).min(1.5);
                                900.0 + v * v / g * angle.cos().ln()
                            } else {
                                900.0 - (0.5 * g * to * to).min(falls_m_s * to)
                            }
                        };
                        let what = format!("{v} m/s, then {falls_m_s}, every {every_s} s, {phase}");
                        assert!(!turns(every_s, phase, &coast), "{what}");
                    }
                }
                for catches_up_m_s in [15.0, 40.0, 100.0] {
                    if every_s > 0.2 {
                        continue;
                    }
                    for falls_m_s in [5.0, 25.0] {
                        let behind = |t: f64| {
                            let to = t - 12.0;
                            900.0
                                + if to < 0.0 {
                                    catches_up_m_s * to
                                } else {
                                    -falls_m_s * to
                                }
                        };
                        let what = format!(
                            "{catches_up_m_s} m/s into {falls_m_s}, every {every_s} s, {phase}"
                        );
                        assert!(turns(every_s, phase, &behind), "{what}");
                    }
                }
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
