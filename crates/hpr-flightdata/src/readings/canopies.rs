//! The descent under each canopy ([M7.2c][m7-2c], the rest of the readings): the main's opening
//! found back from landing as Debrief finds it, then the rate of each leg.
//!
//! **The main's opening.** The rate of descent is the least-squares slope of the filtered track
//! over [`DESCENT_WINDOW_S`]. The main's rate is its median over the last [`DESCENT_TAIL_S`]
//! before landing, or the fit's span where that is longer, the last half of [`DESCENT_GUARD_S`]
//! left out. The mark is [`MAIN_TOLERANCE_SHARE`] of it, or [`MAIN_TOLERANCE_M_S`] more if that is
//! more: a rate within the mark is slow, the main's, and one past it fast. Where the descent's
//! rates go from fast to slow once, the samples back from landing to the first fast one are the
//! main's descent, and the first of them the opening: Debrief's walk. Where they change more often,
//! the main's descent starts at the likeliest place for one change in how often the rate is
//! slow ([`likeliest_split`], [ADR-366][adr-366]): a fast stretch under the main, a swing or a
//! coarse log's scatter, is weighed against the slow rates it would put in the drogue's leg.
//! Debrief's walk stopped at the first of them, however short. The rates are their running
//! median over
//! [`DESCENT_TAIL_S`], or twice the fit where that is longer, in the log's usual intervals, and never
//! over more samples than the fastest log read holds in that time, so a spike of
//! the fit's noise on a long leg is taken out, as a step, the opening, stays where it is under a
//! median. Every rate is
//! compared at the ground's density, scaled by `exp(−h/2H)` for its height `h` above the pad with
//! the least scale height `H`, [`DENSITY_SCALE_HEIGHT_M`]: a canopy falls as the density to the
//! −½, so one canopy from a high apogee would otherwise fall fast enough up high to read as two.
//! A drogue came before
//! it if the descent from apogee to there fell faster than [`DROGUE_RATIO`] times the main's rate,
//! by its median, as Debrief asks, and if, as HPR Sim adds, the [`DESCENT_TAIL_S`] just before the
//! run fell faster than the run's mark: a drogue whose rate crosses the mark leaves the run's
//! start in the drogue's leg. So a drogue no faster than the mark, at the ground's density, reads
//! as one canopy, whatever its ratio to the main, and the main's descent is then the whole
//! descent's ([`Reason::OneCanopy`]). These are Debrief's marks (`lib/analyze/index.ts`, MIT, the project
//! owner's own), set on its corpus of logs.
//!
//! **Time, not samples** ([ADR-478][adr-478]). A logger may drop its rate in the descent, so that the slow first second of a
//! fall holds more samples than the drogue's whole leg. So in every median here, and in the split, a rate counts for the
//! time it stands for, half the interval either side of it, in the log's usual intervals. In a log at one rate each counts
//! one. A gap counts as one interval, as nothing in it was seen. Where a fit's window holds fewer than
//! [`SPEED_MIN_SAMPLES`], it reaches the two samples either side, up to [`DESCENT_WINDOW_MAX_S`]; the rate near the ground
//! still needs the usual one.
//!
//! **A main that opens slowly** may hang near the mark, or swing about it, before it settles, so the [`DESCENT_TAIL_S`]
//! before the run isn't fast. The drogue is then followed back to the last place where the rate falls under the mark after
//! most of a [`DESCENT_TAIL_S`], or of the fit where that is longer, past it, and after more time past it than under it since apogee, if the fall to there is also more than
//! [`DROGUE_RATIO`] times as fast as the main's leg. Its leg ends there, or where the
//! rate last stood nearer the drogue's than the mark, if that is longer before than a fit and a median blur. The bound
//! reaches back over the time between, and the opening's height is a floor.
//!
//! **Its bound.** A fit centered half a window before the opening sees the drogue's descent alone,
//! faster than the mark, so the run starts no sooner than half a window and a sample before the
//! opening. After the opening the main slows the descent as quadratic drag does a falling body,
//! `dv/dt = −g (v²/v_m² − 1)` (J. R. Taylor, *Classical Mechanics*, 2005, §2.4), from any speed
//! to the mark `v₁` within
//! `τ = (v_m / 2g) ln((v₁ + v_m)/(v₁ − v_m))`, where `v_m` is the main's rate at the opening's
//! height, or at the higher place where a main that opened slowly let go of the drogue's rate: the rate near the ground grown by `exp(h/2H)`, since a canopy's rate goes as the air's
//! density to the −½ and the troposphere's density scale height `H` is no less than
//! [`DENSITY_SCALE_HEIGHT_M`]. The rate near the ground is read over the last
//! [`DESCENT_TAIL_S`], and on a coarse log, or under a swinging rocket, its fits can read slow.
//! The main's whole leg gives its rate over far longer, so `v_m` is the faster of the two
//! ([ADR-493][adr-493]). The leg is taken from the walk's start, where every rate to the ground is
//! the main's: from an earlier split it could hold a fast stretch of the drogue. So, but for the
//! rates' own scatter near the mark, the run starts no later than `τ`, half a window and a sample
//! after the opening; the bound adds a second interval as margin. A canopy's filling time isn't in
//! it: the synthetic flights open each canopy at once. Where the rates go from fast to slow once,
//! the split is the walk's start and that is the bound. Where they change more often, the
//! split can be earlier than the walk's start, and either can be the opening: a swing under the
//! main makes the walk's start late
//! ([#903](https://github.com/nrdptel/fusionspace-eridanus/issues/903)), and a drogue slow for a
//! while near the mark makes the split early
//! ([#1593](https://github.com/nrdptel/fusionspace-eridanus/issues/1593)). The bound then adds the
//! time between them, so it holds an opening at either, with the coarser of the two places'
//! sample intervals as its margin ([ADR-374][adr-374]). The drogue's leg ends at the split, so
//! it leaves out the stretch between them: where that stretch falls slower than the leg, as in
//! #1593's shape, the drogue's rate reads fast, and where it falls faster, slow.
//!
//! **Each leg's rate** is the filtered height it loses over the time it takes: the drogue's from
//! apogee to the main's opening, the main's from there to landing, or from apogee when the descent
//! shows one canopy. A leg must lose more than [`LEG_LEAST_M`] and [`LEG_LEAST_SHARE`] of its
//! top's height, as Debrief asks. Its bound is the error two heights of the same track can hold
//! between them, over the leg's time. The leg that ends at landing is taken for how hard the rocket came down,
//! so it is withheld where its last seconds fell faster than its rate and bound allow
//! ([`faster_at_the_end`], ADR-476): a canopy that fails near the ground hides in the mean.
//!
//! **Gaps** ([ADR-457][adr-457]). The rates' running median reaches across a gap by samples, so the
//! start found for the main may come before gaps that each may hold its opening. The main is then rated
//! from the first sample known to be under it, whose rate is slow and so is the median of the rates on
//! its own side of the gaps, once a fall from the top has had twice the time to pass the mark. The drogue
//! is followed through them all, as far as it could have run. The height there is given as a
//! floor ([`Opening::height_is_floor`]). Where the last sample in the air comes a long interval
//! before the landing's, the legs end at it: the rocket may have rested in between.
//! A sensor that stops on the way down leaves a gap too, though its samples are all there
//! ([`gaps::stays_on_the_way_down`]): the readings hand this module the track without them ([`gaps::Falling`]).
//!
//! [m7-2c]: https://hpr.fusionspace.co/decisions-and-roadmap.html#m7-2c
//! [adr-366]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0366-the-mains-opening-at-the-likeliest-split.md
//! [adr-493]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0493-the-mains-opening-bound-takes-the-faster-of-two-rates.md
//! [adr-374]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0374-the-mains-opening-bound-holds-the-split-and-the-walk.md
//! [adr-478]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0478-each-descent-rate-counts-for-its-time.md
//! [adr-457]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0457-a-gap-in-a-flight-log-goes-in-the-bound.md

use super::gaps::{self, Gap, Hides};
use super::interval::{self, Interval, Shares};
use super::{
    Apex, DENSITY_SCALE_HEIGHT_M, DESCENT_FIT_STEPS, DESCENT_GUARD_S, DESCENT_TAIL_S,
    DESCENT_WINDOW_MAX_S, DESCENT_WINDOW_S, DRIFT_M_PER_S, DROGUE_RATIO, Descent, LEG_LEAST_M,
    LEG_LEAST_SHARE, MAIN_TOLERANCE_M_S, MAIN_TOLERANCE_SHARE, MIN_INTERVAL_S, Method, NOISE_M,
    Opening, Provenance, Reading, Reason, SPEED_MIN_SAMPLES, STANDARD_GRAVITY_MPS2,
    TEMPERATURE_SHARE, Track, barometer_gain_slope, local_interval, median, slope_over,
};

/// Where the main's descent starts among a descent's rates, `slow`, in the order of time: each
/// is whether the rate there is no faster than the main's mark. It is the likeliest place for
/// one change in how often the rate is slow, the change-point of a two-valued sequence (D. V.
/// Hinkley and E. A. Hinkley, "Inference about the change-point in a sequence of binomial
/// variables", *Biometrika* 57, 1970, pp. 477–488).
///
/// Were the rates independent, slow with one chance before the split `s` and another after it,
/// the likelihood of the `n` rates would be greatest, over the two chances, at each side's own
/// share of slow rates. Its logarithm is then
///
/// ```text
/// Λ(s) = l(a, s) + l(c, n − s),    l(k, m) = k ln(k/m) + (m − k) ln((m − k)/m)
/// ```
///
/// with `a` slow rates before the split and `c` after it, and `0 ln 0 = 0`. A side all slow or
/// all fast has `l = 0`, its greatest. The split is where `Λ` is greatest among those whose
/// later side holds the larger share of slow rates, since the main is the slower canopy. Of two
/// as likely, it is the one nearer landing. Where no split is likelier than no change at all,
/// the whole descent is the main's if at least half its rates are slow (the answer is 0), and
/// none of it otherwise (`slow.len()`).
///
/// Where the rates go from fast to slow once, after any slow ones of the start from rest at
/// apogee, the split is the first rate back from landing past the mark, the walk Debrief makes
/// (a test tries every such descent of its sizes). Where the rate passes the mark again under
/// the main, as a swing under the canopy or a coarse log's scatter makes it, the walk stopped
/// at the first of them, however short (#903); here a fast stretch among the main's slow rates
/// is weighed against the slow rates before it, which the later split would put among the
/// drogue's fast ones. Which costs more depends on their lengths and on the drogue's leg. The
/// split is never later than the walk's: every rate after the walk's start is slow, and adding
/// slow rates to an earlier side that holds a fast one only lowers `l` there.
///
/// The rates aren't independent, a running median of overlapping fits, so the likelihood is the
/// rule's reason and no stated confidence.
fn likeliest_split(slow: &[bool], weights: &[f64]) -> usize {
    let n = slow.len();
    let all: f64 = weights.iter().sum();
    let all_slow: f64 = slow
        .iter()
        .zip(weights)
        .filter(|(slow, _)| **slow)
        .map(|(_, w)| w)
        .sum();
    // No change at all: one share of slow rates for the whole descent.
    let (mut best, mut most) = (
        if 2.0 * all_slow >= all { 0 } else { n },
        side(all_slow, all),
    );
    let (mut after, mut slow_after) = (0.0_f64, 0.0_f64);
    // Back from landing, so that of two splits as likely the one nearer landing is kept.
    for split in (1..n).rev() {
        after += weights[split];
        if slow[split] {
            slow_after += weights[split];
        }
        let (before, slow_before) = (all - after, all_slow - slow_after);
        // The later side is the main's, the slower: slow_after / after ≥ slow_before / before.
        if slow_after * before < slow_before * after {
            continue;
        }
        let likelihood = side(slow_before, before) + side(slow_after, after);
        // Likelier by more than the logarithm's rounding, which differs between platforms.
        if likelihood > most + SPLIT_TIE * (1.0 + most.abs()) {
            (best, most) = (split, likelihood);
        }
    }
    best
}

/// Where Debrief's walk back from landing starts the main's descent among a descent's rates,
/// `slow`: the first of the slow rates after the last fast one, or `slow.len()` where the last
/// rate is fast. Every rate from it on is slow, so [`likeliest_split`] is never later.
fn walk_start(slow: &[bool]) -> usize {
    slow.len() - slow.iter().rev().take_while(|slow| **slow).count()
}

/// Two splits' log-likelihoods closer than this share of their size are as likely: the
/// logarithm's last bits differ between platforms, and a tie must fall the same way on each.
const SPLIT_TIE: f64 = 1e-9;

/// One side's log-likelihood at its own share of slow rates, `l(k, m)` of [`likeliest_split`]:
/// `k ln k + (m − k) ln(m − k) − m ln m`.
fn side(slow: f64, rates: f64) -> f64 {
    let x_ln_x = |x: f64| if x > 0.0 { x * x.ln() } else { 0.0 };
    x_ln_x(slow) + x_ln_x(rates - slow) - x_ln_x(rates)
}

/// The rate a canopy falls at the top of a leg that loses `drop_m` in `over_s`, m/s: its rate goes
/// as the air's density to the −½, so `v = v_top exp(−u/2H)` a distance `u` below the top, the leg
/// takes `(2H/v_top)(exp(h/2H) − 1)` to lose `h`, and `v_top = (2H/T)(exp(h/2H) − 1)`. `H` is the
/// least scale height, [`DENSITY_SCALE_HEIGHT_M`], which gives the fastest top.
fn rate_at_the_legs_top(drop_m: f64, over_s: f64) -> f64 {
    let twice = 2.0 * DENSITY_SCALE_HEIGHT_M;
    twice / over_s * (drop_m / twice).exp_m1()
}

/// The half window, in samples, of the running median the descent's rates are walked back on: the
/// median spans [`DESCENT_TAIL_S`], or twice the fit's `window_s` where that is longer, so each
/// side is half of that. It is measured in time ([`running_weighed_median`]); this is the count that
/// caps it, in samples at the descent's median `interval`, so that a few samples
/// bunched together don't widen it; never more than the descent's `samples`, nor less than one. The
/// interval is held to the shortest the readings accept, [`MIN_INTERVAL_S`] less a part in a
/// thousand, so that a steady log they read keeps its window: a burst of samples making most of the
/// descent's would otherwise widen the window to the whole descent, and each step of the median
/// would cost the descent's length (#1250).
fn median_half(interval: f64, window_s: f64, samples: usize) -> usize {
    #[expect(
        clippy::cast_precision_loss,
        reason = "a count of samples converts exactly"
    )]
    let samples = samples as f64;
    let half = if interval > 0.0 {
        (0.5 * DESCENT_TAIL_S.max(2.0 * window_s) / interval.max(MIN_INTERVAL_S * (1.0 - 1e-3)))
            .round()
            .min(samples)
    } else {
        samples
    };
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a positive count of samples, rounded, no more than the descent holds"
    )]
    let half = half as usize;
    half.max(1)
}

/// How many of the log's usual `interval` one from `from_s` to `to_s` lasts: a whole number of them, or a whole part of
/// one, so that a clock's rounding doesn't count and a steady log's are all 1.
fn intervals(from_s: f64, to_s: f64, interval: f64) -> f64 {
    let times = (to_s - from_s) / interval;
    if times >= 1.0 {
        times.round()
    } else if times > 0.0 {
        1.0 / (1.0 / times).round()
    } else {
        1.0
    }
}

/// The median of `values`, each counted for its weight; `None` of none. With equal weights it is [`median`]: where the
/// weights below a value and above it are the same, the mean of the two either side.
fn weighed_median(values: &mut [(f64, f64)]) -> Option<f64> {
    values.sort_by(|a, b| a.0.total_cmp(&b.0));
    middle(values)
}

/// The weighed median of `sorted` values.
fn middle(sorted: &[(f64, f64)]) -> Option<f64> {
    let half: f64 = 0.5 * sorted.iter().map(|(_, weight)| weight).sum::<f64>();
    let mut below = 0.0_f64;
    for (at, (value, weight)) in sorted.iter().enumerate() {
        below += weight;
        if (below - half).abs() <= 1e-9 * half {
            return Some(
                sorted
                    .get(at + 1)
                    .map_or(*value, |next| 0.5 * (value + next.0)),
            );
        }
        if below > half {
            return Some(*value);
        }
    }
    None
}

/// The running median of `rates`, each counted for its weight, over those within `half` of the log's usual intervals of
/// each, `steps[k]` of them between `k` and the next: at least one either side, and no more than `most`. In a steady log
/// it is [`running_median`](crate::filter::running_median) at `half` samples.
fn running_weighed_median(
    rates: &[f64],
    weights: &[f64],
    steps: &[f64],
    (half, most): (f64, usize),
) -> Vec<f64> {
    let n = rates.len();
    // How far along each sample stands, in usual intervals.
    let mut along: Vec<f64> = Vec::with_capacity(n);
    let mut at = 0.0_f64;
    for step in steps.iter().take(n) {
        along.push(at);
        at += step;
    }
    let near = half * (1.0 + 1e-9);
    let mut window = Weighed::default();
    let (mut from, mut to) = (0, 0);
    (0..n)
        .map(|k| {
            while to < n && (to <= k + 1 || along[to] - along[k] <= near) && to <= k + most {
                if rates[to].is_finite() {
                    window.insert(rates[to], weights[to]);
                }
                to += 1;
            }
            while (from + 1 < k && along[k] - along[from] > near) || from + most < k {
                if rates[from].is_finite() {
                    window.remove(rates[from], weights[from]);
                }
                from += 1;
            }
            window.median().unwrap_or(f64::NAN)
        })
        .collect()
}

/// Values in order, each with its weight, that keep their place near the middle from one median to the next, so that a long
/// window isn't summed again for each sample.
#[derive(Default)]
struct Weighed {
    sorted: Vec<(f64, f64)>,
    /// The weight of them all.
    total: f64,
    /// A place among them, and the weight of those before it.
    place: usize,
    before: f64,
    /// How many have come and gone since the sums were last made afresh.
    changes: usize,
}

impl Weighed {
    fn first_not_under(&self, value: f64) -> usize {
        self.sorted
            .partition_point(|held| held.0.total_cmp(&value).is_lt())
    }

    fn insert(&mut self, value: f64, weight: f64) {
        let at = self.first_not_under(value);
        self.sorted.insert(at, (value, weight));
        self.total += weight;
        if at < self.place {
            self.place += 1;
            self.before += weight;
        }
        self.changes += 1;
    }

    /// Takes out a value that was put in with this weight.
    fn remove(&mut self, value: f64, weight: f64) {
        let from = self.first_not_under(value);
        let held = self.sorted[from..]
            .iter()
            .position(|held| held.1.total_cmp(&weight).is_eq());
        let Some(at) = held.map(|past| from + past) else {
            return;
        };
        self.sorted.remove(at);
        self.total -= weight;
        if at < self.place {
            self.place -= 1;
            self.before -= weight;
        }
        self.changes += 1;
    }

    /// Their weighed median, as [`middle`] has it.
    fn median(&mut self) -> Option<f64> {
        // The sums' rounding adds up, so they are made afresh now and then.
        if self.changes > 1_000 {
            let weigh = |held: &[(f64, f64)]| held.iter().map(|(_, weight)| weight).sum::<f64>();
            self.total = weigh(&self.sorted);
            self.before = weigh(&self.sorted[..self.place]);
            self.changes = 0;
        }
        let half = 0.5 * self.total;
        let slack = 1e-9 * half;
        // The first whose weight, with those before it, reaches half of the whole.
        while self.place > 0 && self.before >= half - slack {
            self.place -= 1;
            self.before -= self.sorted[self.place].1;
        }
        while let Some((_, weight)) = self.sorted.get(self.place)
            && self.before + weight < half - slack
        {
            self.before += weight;
            self.place += 1;
        }
        let (value, weight) = *self.sorted.get(self.place)?;
        let next = self.sorted.get(self.place + 1);
        if self.before + weight <= half + slack
            && let Some(next) = next
        {
            return Some(0.5 * (value + next.0));
        }
        Some(value)
    }
}

/// The leg from sample `from`, at `from_s`, to sample `to`, or why it is too short to read.
struct Leg {
    from: usize,
    from_s: f64,
    to: usize,
    opening: Option<Opening>,
    /// The long gap the leg's end lies in, as the main opened somewhere in it.
    opening_gap: Option<Gap>,
    /// A later sample it may as well have ended at: a log can't tell a main that opens slowly from a slower drogue after a
    /// faster fall. Its rate to there goes in the bound.
    or_to: Option<usize>,
    /// Whether it ends at landing, so that its rate is taken for the landing's.
    lands: bool,
    /// Whether the descent showed a drogue's leg and a main's. The whole descent, read as one canopy's, may hold both.
    canopies_told: bool,
    shares: Shares,
}

/// The drogue's descent and the main's, from apogee to landing at sample `landing`.
pub(super) fn read(
    track: &Track,
    filtered: &[f64],
    pad: f64,
    apex: &Apex,
    landing: usize,
    peak_bound_m: f64,
    gaps: &[Gap],
) -> (Reading<Descent>, Reading<Descent>) {
    let time = &track.time_s;
    let landing_s = time[landing];
    let both = |reason: Reason, detail: String| {
        (
            Reading::withheld(reason, detail.clone()),
            Reading::withheld(reason, detail),
        )
    };
    // A fit across a step of the track reads a spike in the rate, so the fit must hold
    // [`DESCENT_FIT_STEPS`] of the main's descent: the window is widened to hold that many at the
    // rate of the chord back from landing over that many steps and twice the noise.
    let step = track.step_at(filtered[landing]);
    let climb = DESCENT_FIT_STEPS * step + 2.0 * NOISE_M;
    let Some(back) = (apex.index..landing)
        .rev()
        .find(|&k| filtered[k] - filtered[landing] >= climb)
    else {
        return both(
            Reason::ShortLeg,
            format!(
                "the descent loses less than {climb:.1} m from apogee to landing, too little to \
                 time a canopy's leg by"
            ),
        );
    };
    let near_ground = (filtered[back] - filtered[landing]) / (landing_s - time[back]);
    let window_s = DESCENT_WINDOW_S.max(DESCENT_FIT_STEPS * step / near_ground);
    if window_s > DESCENT_WINDOW_MAX_S {
        return both(
            Reason::StepTooCoarse,
            format!(
                "the track's step, {step:.2} m, is too coarse for the descent near the ground, \
                 {near_ground:.1} m/s. A fit of its rate would span {window_s:.1} s, more than the \
                 {DESCENT_WINDOW_MAX_S} s a canopy's leg is read over"
            ),
        );
    }
    // Each rate at the ground's density: a canopy's rate goes as the density to the −½, so one
    // canopy falls faster up high, and from a high apogee would pass the mark as a drogue does.
    // Scaled by the troposphere's least scale height, it is if anything slowed with height, to
    // 21.3 km above a sea-level pad on a day 15 K cold, 17.7 km above a pad 1,500 m up
    // (docs/physics/log-readings.md, what it leaves out).
    // Where the log samples too slowly for that window to hold a fit, as after it drops its rate, the window reaches the two
    // samples either side, unless one of them lies past a gap.
    let window_at = |k: usize| {
        // A clock that counts from 1970 holds a time to a quarter of a microsecond.
        let slack_s = 1e-9_f64.max(4.0 * f64::EPSILON * time[k].abs());
        let near = |t: f64| time.partition_point(|x| *x < t);
        let held =
            near(time[k] + 0.5 * window_s + slack_s) - near(time[k] - 0.5 * window_s - slack_s);
        if held >= SPEED_MIN_SAMPLES || k < 2 || k + 2 >= time.len() {
            return window_s;
        }
        let gap = gaps::opening(gaps, k - 2, 0)
            .or_else(|| gaps.get(gaps.partition_point(|gap| gap.before < k - 2)));
        if gap.is_some_and(|gap| gap.before < k + 2) {
            return window_s;
        }
        let wide_s = 2.0 * ((time[k] - time[k - 2]).max(time[k + 2] - time[k]) + slack_s);
        if wide_s <= DESCENT_WINDOW_MAX_S {
            wide_s.max(window_s)
        } else {
            window_s
        }
    };
    let rate = |k: usize| {
        slope_over(time, filtered, k, window_at(k))
            .map(|v| -v * (-(filtered[k] - pad).max(0.0) / (2.0 * DENSITY_SCALE_HEIGHT_M)).exp())
    };
    let tail_s = DESCENT_TAIL_S.max(window_s);
    let tail: Vec<usize> = (apex.index + 1..landing)
        .filter(|&k| time[k] >= landing_s - tail_s && time[k] <= landing_s - 0.5 * DESCENT_GUARD_S)
        .collect();
    // Each rate counts for the time it stands for, half the interval either side of it, in the log's usual intervals. A
    // gap counts as one: nothing in it was seen.
    let first = apex.index + 1;
    let mut every: Vec<f64> = (first..landing).map(|k| time[k + 1] - time[k]).collect();
    let interval = median(&mut every).unwrap_or(0.0);
    let steps: Vec<f64> = (apex.index..landing)
        .map(|k| {
            let is_gap = gaps.binary_search_by_key(&k, |gap| gap.before).is_ok();
            if is_gap || interval <= 0.0 {
                1.0
            } else {
                intervals(time[k], time[k + 1], interval)
            }
        })
        .collect();
    let weights: Vec<f64> = steps
        .windows(2)
        .map(|pair| 0.5 * (pair[0] + pair[1]))
        .collect();
    let weight = |k: usize| weights[k - first];
    let mut tail_rates: Vec<(f64, f64)> = tail
        .iter()
        .filter(|&&k| slope_over(time, filtered, k, window_s).is_some())
        .filter_map(|&k| Some((rate(k)?, weight(k))))
        .collect();
    let Some(main_rate) = weighed_median(&mut tail_rates) else {
        // The rate went with the samples a gap took, and a canopy may have opened in it.
        if let Some(gap) = gaps
            .iter()
            .rfind(|gap| gap.from_s < landing_s && gap.to_s > landing_s - tail_s)
        {
            return both(
                Reason::TrackGap,
                format!(
                    "{}, and what is left of the {tail_s:.1} s before landing holds no {window_s:.1} s \
                     fit of the descent's rate. A canopy may have opened in that gap",
                    gap.words()
                ),
            );
        }
        return both(
            Reason::SampledTooSlowly,
            format!(
                "the {tail_s:.1} s before landing hold too few samples for a {window_s:.1} s fit \
                 of the descent's rate"
            ),
        );
    };
    if main_rate <= 1.0 {
        return both(
            Reason::ShortLeg,
            format!(
                "the descent's rate near the ground, {main_rate:.2} m/s, is too slow to tell a \
                 canopy's leg by"
            ),
        );
    }
    let mark = (MAIN_TOLERANCE_SHARE * main_rate).max(main_rate + MAIN_TOLERANCE_M_S);
    // Back from landing while the descent stays near the main's rate, on the rate's running
    // median over [`DESCENT_TAIL_S`], or twice the fit if that is longer: on a long leg the fit's
    // noise spikes past the mark now and then, and a median takes out a spike narrower than half
    // its window while it keeps a step, the opening, where it is.
    let rates: Vec<f64> = (first..landing)
        .map(|k| rate(k).unwrap_or(f64::NAN))
        .collect();
    let half = median_half(interval, window_s, rates.len());
    // The most samples it takes either side, those of the fastest log read, so that a burst doesn't slow it.
    let most = median_half(MIN_INTERVAL_S, window_s, rates.len()).max(half);
    let half_intervals = if interval > 0.0 {
        (0.5 * DESCENT_TAIL_S.max(2.0 * window_s) / interval)
            .round()
            .max(1.0)
    } else {
        f64::INFINITY
    };
    let smoothed = running_weighed_median(&rates, &weights, &steps[1..], (half_intervals, most));
    let steady = |k: usize| {
        smoothed
            .get(k - first)
            .is_some_and(|v| v.is_finite() && *v <= mark)
    };
    let last = tail.last().copied().unwrap_or(landing - 1);
    let slow: Vec<bool> = (first..=last).map(steady).collect();
    // A row with no height starts no leg: the next that holds one does.
    let held_from = |k: usize| {
        (k..landing)
            .find(|&k| filtered[k].is_finite())
            .unwrap_or(landing)
    };
    let split = likeliest_split(&slow, &weights[..slow.len()]).min(walk_start(&slow));
    let start = held_from(first + split);
    // Debrief's walk starts the main no sooner than the split. Where it starts it later, either
    // may be the opening (#1593): a swing under the main makes the walk's start late, a drogue
    // slow for a while near the main's mark makes the split early.
    let walked = held_from((first + walk_start(&slow)).min(landing));
    let walked_s = time[walked];
    // The median of the rates before the main's start, from one time to another.
    let before = |from: f64, to: f64| {
        let from = time.partition_point(|t| *t < from).max(first);
        let to = time.partition_point(|t| *t <= to).min(start);
        let mut rates: Vec<(f64, f64)> = (from..to)
            .filter(|&k| rates[k - first].is_finite())
            .map(|k| (rates[k - first], weight(k)))
            .collect();
        weighed_median(&mut rates)
    };
    let opened_s = time[start.min(landing)];
    let drogue_median = before(f64::NEG_INFINITY, f64::INFINITY);
    // Where the opening may lie in a gap in the heights, anywhere in it, the drogue is looked for
    // before the gap. The main opened since the last rate known to pass the mark: a coarse log may
    // hold none for a while after a gap. And the rates are seen through the fit and the running
    // median, so that one may come after the opening by up to half the fit and half the median's
    // samples.
    let reach_s = 0.5 * window_s + 0.5 * DESCENT_TAIL_S.max(2.0 * window_s);
    let gap_at = |index: usize| {
        let fast = (first..index)
            .rev()
            .find(|k| smoothed.get(k - first).is_some_and(|v| *v > mark))
            .unwrap_or(first);
        gaps::up_to(gaps, time, (fast, index), (reach_s, half + 1))
    };
    let opening_gap = gap_at(start);
    let up_to = |end_s: f64| before(end_s - 0.5 * window_s - tail_s, end_s - 0.5 * window_s);
    let unopened_s = opening_gap.map_or(opened_s, |gap| gap.from_s.min(opened_s));
    // Beside gaps a stretch may hold no rate: the drogue is then looked for before the next gap back.
    let just_before = up_to(unopened_s).or_else(|| {
        gaps[..gaps.partition_point(|gap| gap.to_s <= opened_s)]
            .iter()
            .rev()
            .find_map(|gap| up_to(gap.from_s))
    });
    // Before a gap soon after apogee the drogue still gathers speed. A descent that is fast right up to
    // the opening had a drogue, whatever it did before the gap.
    let drogue_seen = [just_before, up_to(opened_s)]
        .into_iter()
        .flatten()
        .any(|v| v > mark);
    // A main that opens slowly may hang near the mark for seconds before it settles, so that the start is found after
    // a slow stretch. The drogue let go at the last place before it that the descent fell past the mark up to, for most of
    // the time a leg's rate is told by, if up to there it fell past the mark on median too.
    let hung = (!drogue_seen)
        .then(|| {
            // The weight of the rates up to each, and of those past the mark.
            let mut sums = Vec::with_capacity(rates.len() + 1);
            let (mut all, mut fast) = (0.0_f64, 0.0_f64);
            sums.push((all, fast));
            for (rate, weight) in rates.iter().zip(&weights) {
                if rate.is_finite() {
                    all += weight;
                    fast += if *rate > mark { *weight } else { 0.0 };
                }
                sums.push((all, fast));
            }
            let mostly_fast = |from_s: f64, to_s: f64| {
                let from = time.partition_point(|t| *t < from_s).max(first);
                let to = time.partition_point(|t| *t <= to_s).min(start);
                from < to && {
                    let (a, b) = (sums[from - first], sums[to - first]);
                    2.0 * (b.1 - a.1) > b.0 - a.0
                }
            };
            (first + 1..start).rev().find(|&k| {
                let end_s = time[k] - 0.5 * window_s;
                !steady(k - 1)
                    && steady(k)
                    && mostly_fast(end_s - tail_s, end_s)
                    && mostly_fast(f64::NEG_INFINITY, time[k])
            })
        })
        .flatten()
        // One canopy may land slower than it fell, in rising air, and its rates then stand about the mark that the last
        // seconds set. So the drogue's must be faster than the main's whole leg too, by as much as Debrief asks.
        .filter(|&k| {
            let mut after: Vec<(f64, f64)> = (start..landing)
                .filter(|&k| rates[k - first].is_finite())
                .map(|k| (rates[k - first], weight(k)))
                .collect();
            let fell = before(f64::NEG_INFINITY, time[k]);
            fell.zip(weighed_median(&mut after))
                .is_some_and(|(fell, main)| fell > DROGUE_RATIO * main)
        });
    let drogue_seen = drogue_seen || hung.is_some();
    let two = start < landing.saturating_sub(1)
        && opened_s > apex.time_s + DESCENT_GUARD_S
        && drogue_median.is_some_and(|v| v > DROGUE_RATIO * main_rate)
        && drogue_seen;
    let leg = |leg: Leg| descent(track, filtered, pad, apex, &leg, peak_bound_m, gaps);
    // The running median reaches across gaps, so the start may come well before the first rate known to
    // be slow, and what the descent did up to that one isn't seen. That rate is one the median of its own
    // side of the gaps bears out, as one alone may be noise. Soon after the top any fall is slow: a rate
    // tells what holds it once a fall from rest has had twice the time to pass the mark.
    let from_rest_s = apex.within_s.1 + 2.0 * mark / STANDARD_GRAVITY_MPS2;
    let mut parted = Vec::with_capacity(rates.len());
    let ends = gaps
        .iter()
        .map(|gap| gap.before + 1)
        .filter(|end| (first + 1..landing).contains(end));
    for end in ends.chain([landing]) {
        let part = parted.len()..end - first;
        parted.extend(running_weighed_median(
            &rates[part.clone()],
            &weights[part.clone()],
            &steps[1..][part],
            (half_intervals, most),
        ));
    }
    let slows = (start..landing)
        .find(|&k| time[k] >= from_rest_s && rates[k - first] <= mark && parted[k - first] <= mark)
        .unwrap_or(landing);
    if !two && let Some(detail) = drogue_unseen(time, (first, slows), mark, window_s, &rate, gaps) {
        return both(Reason::TrackGap, detail);
    }
    if !two {
        let detail = format!(
            "the descent shows no drogue's leg, which at the ground's density falls faster than \
             {mark:.1} m/s up to the main's opening. That mark is {MAIN_TOLERANCE_SHARE} times the \
             rate near the ground, {main_rate:.1} m/s, or {MAIN_TOLERANCE_M_S} m/s more if that \
             is more. A drogue's leg would also fall on median faster than {DROGUE_RATIO} times \
             the rate near the ground. So the rocket came down under one canopy, or under a drogue no faster \
             than the mark, which reads as one. The main's descent is then the whole descent's, \
             from apogee"
        );
        let whole = leg(Leg {
            from: apex.index,
            from_s: apex.time_s,
            to: landing,
            or_to: None,
            opening: None,
            opening_gap: None,
            lands: true,
            canopies_told: false,
            shares: interval::MAIN_RATE_SHARES,
        });
        // A gap that moves the one leg's rate may hide the main's opening, so the descent can't
        // be said to show one canopy.
        let drogue = match &whole {
            Reading::Withheld(withheld) if withheld.reason == Reason::TrackGap => {
                Reading::Withheld(withheld.clone())
            }
            _ => Reading::withheld(Reason::OneCanopy, detail),
        };
        return (drogue, whole);
    }
    // After a drogue, the main may have opened in any gap between the start and that rate. So it is read
    // from there, the first sample known to be under it, and the opening's bound reaches back to the start.
    let hidden = gaps
        .get(gaps.partition_point(|gap| gap.before < start))
        .is_some_and(|gap| gap.after <= slows);
    let seen = if hidden { slows } else { start };
    let seen_s = time[seen];
    // And the drogue may have held it through all of them.
    let through = opening_gap.map_or(start, |gap| gap.before);
    // Or let go of it as far back as where the main began to open slowly: there, or where the descent last fell nearer the
    // drogue's rate than the mark, if that is longer before it than the rates are seen through.
    let let_go = hung.unwrap_or(start);
    let slowed = (opening_gap.is_none() && !hidden)
        .then(|| {
            let halfway = 0.5 * (before(f64::NEG_INFINITY, time[let_go])? + mark);
            let fast = (first..let_go)
                .rev()
                .find(|k| smoothed[k - first] > halfway)?;
            (time[let_go] - time[fast + 1] > reach_s).then_some(fast + 1)
        })
        .flatten();
    let let_go = slowed.unwrap_or(let_go);
    // Where the log samples too slowly for the usual fit, that place may come after the opening by up to half the wider one,
    // so the drogue's leg ends at the last sample surely under it.
    let wide_s = window_at(let_go);
    let drogue_to = if wide_s > window_s {
        let sure_s = time[let_go] - 0.5 * wide_s;
        time.partition_point(|t| *t <= sure_s)
            .saturating_sub(1)
            .max(first)
            .min(let_go)
    } else {
        let_go
    };
    let opening_gap = opening_gap.filter(|_| !hidden).or(hidden.then(|| Gap {
        before: through,
        after: seen,
        from_s: time[through],
        to_s: seen_s,
        hides: Hides::Lost,
    }));
    // The main's rate at the opening's height, and the time it takes to slow the descent to the
    // mark. Where that rate is past the mark, no time is bounded, and the opening is placed no
    // closer than after apogee: 6.6 km up for a mark of 1.6 times a rate near the ground read true,
    // and lower the slower that rate reads against the leg's. The rate near the ground is read over the
    // last seconds alone and can read slow, which would make the slowing time short. So the faster
    // of it and the main's leg's own rate is taken. The leg runs from the walk's start: from an
    // earlier split it could hold a fast stretch of the drogue, and read no main's rate. Where gaps
    // hide the opening it runs from the first sample known to be under the main, for the same reason.
    // One no longer than those last seconds averages no more of the scatter out, so it isn't asked.
    // A main that opened slowly may have begun as high as where the descent left the drogue's rate, and
    // falls faster there. `f64::max` passes over a height the filter has none for.
    let opens_m = filtered[start].max(filtered[let_go]);
    let height = (opens_m - pad).max(0.0);
    let grown = |up_m: f64| (up_m / (2.0 * DENSITY_SCALE_HEIGHT_M)).exp();
    let by_the_ground = main_rate * grown(height);
    let under = walked.max(seen);
    let by_the_leg = if landing_s - time[under] > tail_s {
        rate_at_the_legs_top(filtered[under] - filtered[landing], landing_s - time[under])
            * grown((opens_m - filtered[under]).max(0.0))
    } else {
        0.0
    };
    let main_there = by_the_ground.max(by_the_leg);
    let bounded = mark > main_there;
    let slowing_s = if bounded {
        main_there / (2.0 * STANDARD_GRAVITY_MPS2)
            * ((mark + main_there) / (mark - main_there)).ln()
    } else {
        opened_s - apex.time_s
    };
    // The bound about one place: the slowing time is the split's, the higher and so the longer
    // (or the time since apogee, which holds the walk's start too); the sampling margin is the
    // coarser of the two places'. Where the walk starts later, or gaps put the reading later than the
    // split, the time between them is added, so the bound holds an opening at either. The walk is
    // never earlier than the split, as `likeliest_split` proves.
    debug_assert!(walked >= start, "the walk starts before the split");
    let sampling_s = [start, walked]
        .iter()
        .map(|&k| {
            let gap_s = gap_at(k).map_or(0.0, |gap| gap.length_s().max(time[k] - gap.from_s));
            local_interval(time, k).max(gap_s)
        })
        .fold(0.0, f64::max);
    let fit_s = window_at(start).max(window_at(walked.min(landing)));
    let about_one_s = slowing_s + 0.5 * fit_s + 2.0 * sampling_s;
    // A drogue may fall nearer the mark than the main does. Then noise and steps may bring the start down to well before the opening,
    // so slow rates tell a main only over as long as they tell a leg, seen through half a fit. A stop or gap sooner after the
    // start than that may hold the opening all the same. So it is read once the rates have been slow for so long, the stops and
    // gaps left out, and so is the main's leg where enough of it is left to tell one.
    let tells_s = tail_s + 0.5 * window_s;
    let near_the_mark = drogue_median.is_some_and(|fell| fell - mark < mark - main_rate);
    let met_s = gaps::met_s(
        &gaps[gaps.partition_point(|gap| gap.before < start)..],
        opened_s,
        tells_s,
    );
    let opens_by = (near_the_mark && (met_s > 0.0 || opening_gap.is_some()))
        .then(|| {
            let from = time
                .partition_point(|t| *t < opened_s + tells_s + met_s)
                .max(seen);
            (from..landing).find(|&k| rates[k - first] <= mark && parted[k - first] <= mark)
        })
        .flatten()
        .unwrap_or(seen);
    let opens_by_s = time[opens_by];
    let main_from = if time[landing] - opens_by_s >= tells_s {
        opens_by
    } else {
        seen
    };
    let between_s = (walked_s - opens_by_s).max(opens_by_s - time[let_go].min(opened_s));
    // The 90% interval's shares were fitted on the bound about one place, which puts it wholly
    // before that place's reading. So it is taken about the split and about the walk's start,
    // and runs from the first's lower end to the second's upper end. They are shares of a slowing
    // time, and say nothing of the time since apogee, so where that is the bound none is given. They
    // were fitted on logs with no gap, so the bound they are taken of holds none; one met on the way
    // back from the split counts whole, as the clock may have jumped by it. The opening may lie
    // anywhere in one it may lie in, or past it: a fit with the samples on one side of its center lost
    // is centered up to a quarter of its span further on, so the reading comes up to that much sooner.
    let shares = interval::MAIN_OPENING_SHARES;
    let own_sampling_s = [start, walked]
        .iter()
        .map(|&k| gaps::interval_beside(time, gaps, k, interval))
        .fold(0.0, f64::max);
    let own_s = slowing_s + 0.5 * fit_s + 2.0 * own_sampling_s;
    let interval_s = shares
        .interval(opened_s, own_s)
        .zip(shares.interval(walked_s, own_s))
        .filter(|_| bounded)
        .map(|(at_split, at_walk)| Interval {
            low: at_split.low - gaps::met_s(gaps, opened_s, at_split.low - opened_s),
            high: at_walk.high,
        })
        .map(|stated| {
            [start, walked]
                .into_iter()
                .filter_map(|k| Some((gap_at(k)?, time[k])))
                .fold(stated, |stated, (gap, read_s)| {
                    stated.reaching(gap.from_s, gap.to_s.max(read_s + 0.25 * window_s))
                })
        })
        .map(|stated| {
            let let_go_s = time[let_go].min(opened_s);
            // The place where a main that opens slowly let go is read late as the split is, so the shares are
            // taken about it too.
            let at_let_go = shares.interval(let_go_s, own_s).filter(|_| let_go < start);
            if hidden || let_go < start || opens_by > seen {
                stated.reaching(
                    at_let_go.map_or(let_go_s, |i| i.low.min(let_go_s)),
                    opens_by_s,
                )
            } else {
                stated
            }
        });
    let opening = Opening {
        time_s: opens_by_s,
        bound_s: about_one_s + between_s,
        interval_s,
        height_m: (filtered[opens_by] - pad).max(0.0),
        height_is_floor: let_go < start
            || opens_by > seen
            || opening_gap.is_some_and(|gap| gap.before < seen),
    };
    let drogue = leg(Leg {
        from: apex.index,
        from_s: apex.time_s,
        to: drogue_to,
        or_to: (drogue_to < start).then_some(start),
        opening: None,
        opening_gap,
        lands: false,
        canopies_told: true,
        shares: interval::DROGUE_RATE_SHARES,
    });
    // A disturbance that holds the track's top falls from it too, faster than the main lets the rocket down. So where the
    // top is past the end of its coast, only a leg long enough to be read past it says there was a drogue.
    if (apex.over_m > 0.0 || apex.off_s > 0.0) && drogue.value().is_none() {
        return both(
            Reason::DisturbedTop,
            format!(
                "the track's top is {:.1} m above and {:.2} s from where its coast could end, and the leg from there to \
                 {opened_s:.2} s can't be read past that. Its fall may be a disturbance's, such as a charge's, so \
                 whether a drogue let the rocket down can't be told",
                apex.over_m, apex.off_s
            ),
        );
    }
    // Nor does a sensor that stood still through the top until just before the opening say what fell so fast in between: a drogue,
    // or a disturbance's end. It takes as long to tell a leg as it takes to miss one ([`drogue_unseen`]).
    let stood = apex
        .beside
        .iter()
        .find(|gap| gap.hides != Hides::Lost && gap.after > apex.index);
    let shown_s = opened_s - apex.within_s.1;
    if let Some(gap) = stood
        && drogue.value().is_none()
        && shown_s < DESCENT_TAIL_S.max(2.0 * window_s)
    {
        return both(
            Reason::TrackGap,
            format!(
                "{}, through its top, and falls fast for only {shown_s:.1} s after. Whether a drogue let the rocket down can't be \
                 told from that",
                gap.words()
            ),
        );
    }
    (
        drogue,
        leg(Leg {
            from: main_from,
            from_s: time[main_from],
            to: landing,
            or_to: None,
            opening: Some(opening),
            opening_gap: None,
            lands: true,
            canopies_told: true,
            shares: interval::MAIN_RATE_SHARES,
        }),
    )
}

/// Why a descent that shows no drogue's leg may have had one all the same: before sample `slows`, the
/// first with a rate of its slow stretch, it falls into a gap faster than the main's `mark`, or its rates
/// went with the samples for as long as a canopy's leg is told by. `None` where neither is so. A gap past
/// that sample hides no opening before it.
fn drogue_unseen(
    time: &[f64],
    (first, slows): (usize, usize),
    mark: f64,
    window_s: f64,
    rate: &impl Fn(usize) -> Option<f64>,
    gaps: &[Gap],
) -> Option<String> {
    let before = &gaps[..gaps.partition_point(|gap| gap.before < slows)];
    let before = &before[before.partition_point(|gap| gap.after < first)..];
    let falling = before.iter().find_map(|gap| {
        let speed = (first..=gap.before)
            .rev()
            .take_while(|&k| time[k] > gap.from_s - window_s)
            .find_map(rate)?;
        (speed > mark).then_some((gap, speed))
    });
    if let Some((gap, speed)) = falling {
        return Some(format!(
            "{}, and the rocket falls into that gap at {speed:.1} m/s, faster than the {mark:.1} m/s \
             that tells a drogue from the main. The main may have opened in it, so the descent can't be \
             said to show one canopy",
            gap.words()
        ));
    }
    // The longest stretch before it with no rate, from the last sample that has one.
    let (mut known_s, mut unseen_s) = (time[first], 0.0_f64);
    for (k, t) in time.iter().enumerate().take(slows + 1).skip(first) {
        unseen_s = unseen_s.max(t - known_s);
        if rate(k).is_some() {
            known_s = *t;
        }
    }
    let longest = before
        .iter()
        .max_by(|a, b| a.length_s().total_cmp(&b.length_s()))?;
    (unseen_s > DESCENT_TAIL_S.max(2.0 * window_s)).then(|| {
        format!(
            "{}, and the gaps leave no {window_s:.1} s fit of the descent's rate for {unseen_s:.1} s before \
             it slows to {mark:.1} m/s. A drogue may have let the rocket down there, so the descent can't be \
             said to show one canopy",
            longest.words()
        )
    })
}

/// Whether two readings of the canopies, the drogue's and the main's, are one within the first's
/// bounds: each leg read in both or in neither, its two rates no further apart than half the first's
/// bound.
pub(super) fn agree(
    first: &(Reading<Descent>, Reading<Descent>),
    second: &(Reading<Descent>, Reading<Descent>),
) -> bool {
    [(&first.0, &second.0), (&first.1, &second.1)]
        .into_iter()
        .all(|(a, b)| match (a.value(), b.value()) {
            (Some(a), Some(b)) => (a.rate_m_s - b.rate_m_s).abs() <= 0.5 * a.bound_m_s,
            (None, None) => true,
            _ => false,
        })
}

/// The steady speed of a body that loses `drop_m` in `span_s` from rest, m/s: the `v` of
/// `drop = (v²/g) ln cosh(g t/v)`, the fall under quadratic drag (J. R. Taylor, *Classical Mechanics*, 2005,
/// §2.4). It is infinite for a drop no less than free fall's, `g t²/2`.
fn settled_m_s(drop_m: f64, span_s: f64) -> f64 {
    let gained_m_s = STANDARD_GRAVITY_MPS2 * span_s;
    // In `x = g t/v` the law is `ln cosh x/x² = drop/(g t²)`, which falls from a half at rest to 0, and lies
    // under `1/x`.
    let share = drop_m / (gained_m_s * span_s);
    if share.is_nan() || share >= 0.5 {
        return f64::INFINITY;
    }
    let (mut low, mut high) = (0.0_f64, 1.0 / share);
    for _ in 0..100 {
        let x = 0.5 * (low + high);
        let ln_cosh = x + (-2.0 * x).exp().ln_1p() - std::f64::consts::LN_2;
        if ln_cosh > share * x * x {
            low = x;
        } else {
            high = x;
        }
    }
    gained_m_s / high
}

/// The fastest a leg from apogee, `drop_m` lost in `span_s` from rest, may end with its drag the same all the
/// way, m/s, where the drop can be off by `bound_m`.
///
/// It is the steady speed ([`settled_m_s`]) at the top of the drop's bound, which the body lands below. What the
/// drop can be off by goes through the law, not on top of it, as near free fall it moves the speed by more than
/// its own share. Nor can a body gather more than `g t`, read high by the drop's share.
fn fall_lands_by_m_s(drop_m: f64, bound_m: f64, span_s: f64) -> f64 {
    let most_drop_m = drop_m + bound_m;
    settled_m_s(most_drop_m, span_s).min(STANDARD_GRAVITY_MPS2 * span_s * most_drop_m / drop_m)
}

/// The last stretch before sample `to` over which the track falls most surely faster than `most_m_s`: how
/// long it lasts, s, and the height lost in it, m; or `None` where it doesn't. Each stretch lasts
/// [`DESCENT_TAIL_S`] or more, and must lose `noise_m`, what the heights at its ends can be off by, on top of
/// the height it loses at that speed. A swing or a gust shorter than that is no canopy's failure.
fn faster_at_the_end(
    time: &[f64],
    filtered: &[f64],
    (from, to): (usize, usize),
    (most_m_s, noise_m): (f64, f64),
) -> Option<(f64, f64)> {
    (from..to)
        .map(|k| (time[to] - time[k], filtered[k] - filtered[to]))
        .take_while(|(over_s, _)| *over_s >= DESCENT_TAIL_S)
        .map(|(over_s, lost_m)| ((lost_m - noise_m) / over_s, over_s, lost_m))
        .filter(|(surely_m_s, ..)| *surely_m_s > most_m_s)
        .max_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, over_s, lost_m)| (over_s, lost_m))
}

/// The sample from `first` to `last` that some stretch falls to most surely faster than `most_m_s`: the one whose
/// track lies furthest below a fall at that speed from a sample `from` or later, [`DESCENT_TAIL_S`] or more before.
/// If any end in the range passes [`faster_at_the_end`] at that speed, this one does. One pass over the samples.
fn surest_end(
    time: &[f64],
    filtered: &[f64],
    (from, first, last): (usize, usize, usize),
    most_m_s: f64,
) -> usize {
    // How far above a fall at `most_m_s` through time 0 a sample is, m: a stretch's surplus is the difference.
    let above = |k: usize| filtered[k] + most_m_s * time[k];
    let (mut start, mut highest) = (from, f64::NEG_INFINITY);
    let (mut most_m, mut surest) = (f64::NEG_INFINITY, first);
    for end in first..=last {
        while start < end && time[end] - time[start] >= DESCENT_TAIL_S {
            highest = highest.max(above(start));
            start += 1;
        }
        let surplus_m = highest - above(end);
        if surplus_m > most_m {
            (most_m, surest) = (surplus_m, end);
        }
    }
    surest
}

/// The sample at which the fall that `to` ends stops: `to` itself, or a later one while the track goes on losing
/// more than `noise_m`, what the heights can be off by, in the time ahead. That is [`DESCENT_TAIL_S`], or longer
/// where a fall at the leg's `rate_m_s` takes longer to lose twice `noise_m`. It looks to the first sample at or
/// past that time, however late: one short of it may have lost little more than the noise.
///
/// On ground below the pad the landing is read early, at the pad's level, and the rocket may fall fastest after
/// it. Where the fall runs on, the sample before the one returned is still more than `noise_m` above a later one,
/// so it is no sample at rest. The one returned can be, where the logger slows or loses samples as the rocket lands.
fn end_of_the_fall(
    time: &[f64],
    filtered: &[f64],
    to: usize,
    (rate_m_s, noise_m): (f64, f64),
) -> usize {
    let ahead_s = DESCENT_TAIL_S.max(2.0 * noise_m / rate_m_s);
    let (mut end, mut ahead) = (to, to);
    loop {
        while ahead + 1 < time.len() && time[ahead] - time[end] < ahead_s {
            ahead += 1;
        }
        if ahead == end || filtered[end] - filtered[ahead] <= noise_m {
            return end;
        }
        end += 1;
    }
}

/// One leg's rate, or why it is too short to read, a gap in it moves its rate too far, or it lands
/// faster than its rate says.
fn descent(
    track: &Track,
    filtered: &[f64],
    pad: f64,
    apex: &Apex,
    leg: &Leg,
    peak_bound_m: f64,
    gaps: &[Gap],
) -> Reading<Descent> {
    let time = &track.time_s;
    let to_s = time[leg.to];
    let (top, bottom) = (filtered[leg.from] - pad, filtered[leg.to] - pad);
    let drop = top - bottom;
    let span = to_s - leg.from_s;
    let least = LEG_LEAST_M.max(LEG_LEAST_SHARE * top.abs());
    if span <= 0.0 || drop <= least || drop.is_nan() {
        return Reading::withheld(
            Reason::ShortLeg,
            format!(
                "the leg from {:.2} s to {to_s:.2} s loses {drop:.1} m, no more than {least:.1} m, \
                 too little for its rate to be read",
                leg.from_s
            ),
        );
    }
    let from_apogee = if leg.from == apex.index {
        peak_bound_m
    } else {
        0.0
    };
    let bound_m = (TEMPERATURE_SHARE + barometer_gain_slope(top)) * drop
        + 2.0 * NOISE_M
        + DRIFT_M_PER_S * span
        + track.step_at(filtered[leg.from])
        + track.step_at(filtered[leg.to])
        + from_apogee;
    let (rate_m_s, bound_m_s) = (drop / span, bound_m / span);
    // Where the leg starts at a top past the end of its coast, the rocket was lower there than the track has it: by how far the
    // top is above the coast, and by what the rocket had fallen since, or had still to climb. That goes in the bound, and withholds the rate
    // where it is more than the bound itself.
    let past_m = if leg.from == apex.index {
        apex.over_m + 0.5 * STANDARD_GRAVITY_MPS2 * apex.off_s * apex.off_s
    } else {
        0.0
    };
    let past_m_s = past_m / span;
    if past_m_s > bound_m_s {
        return Reading::withheld(
            Reason::DisturbedTop,
            format!(
                "the leg from {:.2} s to {to_s:.2} s starts at a top {:.1} m above and {:.2} s from where its coast could end. \
                 The rocket could have been {past_m:.0} m lower there, which moves the leg's rate by more than its \
                 {bound_m_s:.1} m/s bound",
                leg.from_s, apex.over_m, apex.off_s
            ),
        );
    }
    // What the leg's gaps could have moved its rate by goes in the bound, and withholds the rate
    // where it is more than the bound itself. Its rate is worked out again:
    // - without its gaps: a clock's jump in one, or the main's opening, moves it;
    // - with the drogue let down as far through the gap its leg ends in as it could have been;
    // - from either end of the gaps beside the top, where the leg starts at apogee.
    let from_top = |at_s: f64| {
        if at_s < to_s {
            (drop + apex.gap_m) / (to_s - at_s)
        } else {
            f64::INFINITY
        }
    };
    let from_apex = leg.from == apex.index && apex.within_s.0 < apex.within_s.1;
    // Each with what moves it, for the reason to name: a gap in the samples, or a sensor's stay. Either end
    // of the time the descent may have begun in is the end of one of the gaps beside the top; where it is
    // apogee itself, the longest is named.
    let longest = |a: &Gap, b: &Gap| a.length_s().total_cmp(&b.length_s());
    let ending = |at_s: f64, end: fn(&Gap) -> f64| {
        let ends = apex.beside.iter().filter(|gap| end(gap) == at_s);
        ends.max_by(|a, b| longest(a, b))
            .or_else(|| apex.beside.iter().max_by(|a, b| longest(a, b)))
            .copied()
    };
    // The opening's gap can be a span with samples in it: the longest gap in it is named, not the span.
    let lost_in = |from: usize, to: usize| {
        gaps.iter()
            .filter(|gap| gap.before < to && from < gap.after)
            .copied()
            .max_by(longest)
    };
    let others = [
        gaps::apart(
            time,
            filtered,
            gaps,
            (leg.from, leg.from_s),
            leg.to,
            leg.canopies_told,
        )
        .map(|rate| (-rate, lost_in(leg.from, leg.to))),
        leg.opening_gap.and_then(|gap| {
            let margin_m = track.step_m + 2.0 * NOISE_M;
            gaps::let_down_through(time, filtered, &gap, (leg.from, leg.from_s), margin_m)
                .map(|rate| (rate, lost_in(gap.before, gap.after)))
        }),
        from_apex.then(|| {
            let from_s = apex.within_s.0;
            (from_top(from_s), ending(from_s, |gap| gap.from_s))
        }),
        from_apex.then(|| {
            let by_s = apex.within_s.1;
            (from_top(by_s), ending(by_s, |gap| gap.to_s))
        }),
    ];
    // Written to fail closed: another rate that isn't a number withholds.
    let (mut slower, mut faster) = (0.0_f64, 0.0_f64);
    let (mut moved, mut cause) = (0.0_f64, None);
    for (other, hidden) in others.into_iter().flatten() {
        let by = other - rate_m_s;
        let by = if by.is_nan() { f64::INFINITY } else { by };
        (slower, faster) = (slower.min(by), faster.max(by));
        if by.abs() > moved.abs() {
            (moved, cause) = (by, hidden);
        }
    }
    if moved.abs() > bound_m_s {
        let other = if moved.is_finite() {
            format!("could have been {:.1} m/s", rate_m_s + moved)
        } else {
            "could have been any rate".to_owned()
        };
        let (what, so) = match cause {
            Some(gap) => (
                gap.words(),
                if gap.hides == Hides::Lost {
                    "The clock may have jumped in that gap, a canopy opened or the rocket topped out"
                } else if apex.beside.contains(&gap) {
                    "When the descent began can't be told from it"
                } else {
                    "A canopy may have opened in that time"
                },
            ),
            None => (
                "the track doesn't show all of this leg".to_owned(),
                "So its rate can't be told",
            ),
        };
        return Reading::withheld(
            Reason::TrackGap,
            format!(
                "{what}. The rate from {:.2} s to {to_s:.2} s is {rate_m_s:.1} m/s as the log has it \
                 and {other}, further off than its {bound_m_s:.1} m/s bound. {so}",
                leg.from_s,
            ),
        );
    }
    // To the later end it may as well have, the log shows all of the leg, so the bound holds the rate to either.
    if let Some(end) = leg.or_to.filter(|end| time[*end] > leg.from_s) {
        let by = (top - (filtered[end] - pad)) / (time[end] - leg.from_s) - rate_m_s;
        if by.is_finite() {
            (slower, faster) = (slower.min(by), faster.max(by));
            moved = moved.abs().max(by.abs());
        }
    }
    let noise_m =
        2.0 * NOISE_M + track.step_at(filtered[leg.from]) + track.step_at(filtered[leg.to]);
    // The ends looked at run from the sample before the leg's end, which can be at rest, to the fall's end. The
    // one the track falls to most surely too fast settles them all at one speed. A leg from apogee is held to a
    // speed that goes with its end, so the range's own ends are tried too.
    let end = if leg.lands {
        end_of_the_fall(time, filtered, leg.to, (rate_m_s, noise_m))
    } else {
        leg.to
    };
    let before = leg.to.saturating_sub(1).max(leg.from);
    let allowed_m_s = rate_m_s + bound_m_s + moved.abs();
    let surest = surest_end(time, filtered, (leg.from, before, end), allowed_m_s);
    let fastest = [
        before,
        leg.to,
        surest,
        end.saturating_sub(1).max(leg.to),
        end,
    ]
    .into_iter()
    .filter(|_| leg.lands)
    .filter_map(|end| {
        // From apogee one canopy, or none, starts from rest, so it lands faster than it falls on the whole.
        let most_m_s = if leg.from == apex.index {
            let whole_m = filtered[leg.from] - filtered[end];
            let whole_bound_m = bound_m * (whole_m / drop).max(1.0);
            fall_lands_by_m_s(whole_m, whole_bound_m, time[end] - leg.from_s)
                .max(rate_m_s + bound_m_s)
        } else {
            rate_m_s + bound_m_s
        } + moved.abs();
        faster_at_the_end(time, filtered, (leg.from, end), (most_m_s, noise_m))
            .map(|(over_s, lost_m)| (end, over_s, lost_m))
    })
    .max_by(|a, b| ((a.2 - noise_m) / a.1).total_cmp(&((b.2 - noise_m) / b.1)));
    if let Some((end, over_s, lost_m)) = fastest {
        // Rounded up, the cautious side of a landing speed, but for the float's last bits.
        let landed_m_s = (10.0 * lost_m / over_s - 1e-6).ceil() / 10.0;
        let opened = leg.opening.map_or_else(String::new, |opening| {
            format!(
                ". The main opened at {:.2} s, {:.1} m above the pad",
                opening.time_s, opening.height_m
            )
        });
        let lower = if filtered[end] < pad - NOISE_M {
            format!(", going on below the pad's level to {:.2} s", time[end])
        } else {
            String::new()
        };
        return Reading::withheld(
            Reason::LandsFaster,
            format!(
                "the track falls {lost_m:.0} m in the last {over_s:.1} s before landing, {landed_m_s:.1} \
                 m/s{lower}, and the rocket may have landed faster still. The leg from {:.2} s falls at \
                 {rate_m_s:.1} m/s on the whole, within {bound_m_s:.1} m/s, so its rate is no landing \
                 speed. A canopy may have failed or tangled on the way down, or rising air held the rocket up \
                 before{opened}",
                leg.from_s
            ),
        );
    }
    Reading::Read(Descent {
        rate_m_s,
        bound_m_s: bound_m_s + moved.abs() + past_m_s,
        interval_m_s: leg
            .shares
            .interval(rate_m_s, bound_m_s)
            .map(|stated| Interval {
                low: stated.low + slower - past_m_s,
                high: stated.high + faster,
            }),
        from_s: leg.from_s,
        to_s,
        from_height_m: top,
        to_height_m: bottom,
        opening: leg.opening,
        source: track.source,
        provenance: Provenance::Derived,
        method: Method::LegChord,
    })
}

#[cfg(test)]
mod tests {
    use super::super::read as read_all;
    use super::*;
    use crate::log::{FlightLog, LogFormat, Stated};

    /// The descent rates' median spans the time it names at a steady log's own interval, a clock
    /// half a part in a thousand fast included, and at a burst's interval no more samples than a
    /// steady log at the fastest rate the readings accept would give it (#1250).
    #[test]
    fn the_median_window_is_held_at_a_bursts_interval() {
        // A 1 s fit: the median spans 2 s, so 1 s either side, 500 samples at 500 a second.
        assert_eq!(median_half(0.002, DESCENT_WINDOW_S, 1_000_000), 500);
        // A clock half a part in a thousand fast keeps its own window: a 2.5 s fit's 2.5 s either
        // side at 0.001999 s is 1,251 samples, where 0.002 s would give 1,250.
        assert_eq!(median_half(0.001_999, 2.5, 1_000_000), 1_251);
        // A burst at a microsecond: 1 s either side over the shortest interval read, 0.001998 s.
        assert_eq!(median_half(1e-6, DESCENT_WINDOW_S, 1_000_000), 501);
        // Never more than the descent, nor less than one.
        assert_eq!(median_half(0.05, DESCENT_WINDOW_S, 7), 7);
        assert_eq!(median_half(0.0, DESCENT_WINDOW_S, 0), 1);
    }

    /// The split of a steady log's rates, each of one weight.
    fn split_of(slow: &[bool]) -> usize {
        likeliest_split(slow, &vec![1.0; slow.len()])
    }

    /// The running median that keeps its place is the weighed median of each window put in order afresh, over rates that jump
    /// about and steps from a hundredth of the usual interval to fifty.
    #[test]
    fn a_weighed_medians_place_is_kept_from_one_to_the_next() {
        let part = |k: u32, of: u32| (k.wrapping_mul(2_654_435_761) >> 16) & (of - 1);
        let n = 3_000_u32;
        let rates: Vec<f64> = (0..n)
            .map(|k| match part(k, 32) {
                0 => f64::NAN,
                r => f64::from(r) - 8.0,
            })
            .collect();
        let steps: Vec<f64> = (0..=n)
            .map(|k| match part(k / 40 + 7, 8) {
                0 => 0.01,
                1 => 50.0,
                2 => 1.0 / 3.0,
                _ => 1.0,
            })
            .collect();
        let weights: Vec<f64> = steps.windows(2).map(|w| 0.5 * (w[0] + w[1])).collect();
        for (half, most) in [(1.0, 1), (5.0, 5), (20.0, 500), (400.0, 1_000)] {
            let kept = running_weighed_median(&rates, &weights, &steps[1..], (half, most));
            let mut along = vec![0.0_f64];
            for step in &steps[1..rates.len()] {
                along.push(along[along.len() - 1] + step);
            }
            for (k, kept) in kept.iter().enumerate() {
                let mut window: Vec<(f64, f64)> = (0..rates.len())
                    .filter(|&j| j.abs_diff(k) <= most)
                    .filter(|&j| {
                        j.abs_diff(k) <= 1 || (along[j] - along[k]).abs() <= half * (1.0 + 1e-9)
                    })
                    .filter(|&j| rates[j].is_finite())
                    .map(|j| (rates[j], weights[j]))
                    .collect();
                let afresh = weighed_median(&mut window).unwrap_or(f64::NAN);
                assert!(
                    kept.total_cmp(&afresh).is_eq(),
                    "{half}, {most} at {k}: {kept} of {afresh}"
                );
            }
        }
    }

    /// On a steady log, at a clock rounded to a hundredth of a second and with rates missing, the weighed running median
    /// is the plain one to the last bit.
    #[test]
    fn a_steady_logs_rates_weigh_alike() {
        let rates: Vec<f64> = (0..400_u32)
            .map(|k| {
                if k % 37 == 5 {
                    f64::NAN
                } else {
                    f64::from(k.wrapping_mul(2_654_435_761) >> 20)
                }
            })
            .collect();
        for every_s in [0.01, 0.03, 0.05, 1.0 / 30.0, 0.2] {
            let time: Vec<f64> = (0..=401_u32)
                .map(|k| (f64::from(k) * every_s * 100.0).round() / 100.0)
                .collect();
            let steps: Vec<f64> = time
                .windows(2)
                .map(|t| intervals(t[0], t[1], every_s))
                .collect();
            assert!(
                steps.iter().all(|step| *step == 1.0),
                "{every_s} s: {steps:?}"
            );
            for half in [1, 2, 7, 50, 1_000] {
                let plain = crate::filter::running_median(&rates, half);
                let weighed = running_weighed_median(
                    &rates,
                    &vec![1.0; rates.len()],
                    &steps[1..],
                    (f64::from(u32::try_from(half).unwrap()), half),
                );
                let same = plain
                    .iter()
                    .zip(&weighed)
                    .all(|(a, b)| a.total_cmp(b).is_eq());
                assert!(same, "every {every_s} s, {half} either side");
            }
        }
    }

    /// A logger that drops from 100 samples a second to 5: a rate read at the slow rate counts for twenty of the fast
    /// ones, and the median spans the same time throughout.
    #[test]
    fn a_rate_counts_for_the_time_it_stands_for() {
        assert_eq!(intervals(0.0, 0.2, 0.01), 20.0);
        assert_eq!(intervals(0.0, 0.01, 0.2), 0.05);
        // 1.1 s of a slow fall at 100 samples a second, then 4 s of a fast one at 5.
        let mut falls = vec![(5.0, 1.0); 110];
        falls.extend([(23.0, 20.0); 20]);
        assert_eq!(weighed_median(&mut falls), Some(23.0));
        assert_eq!(weighed_median(&mut []), None);
        // As much either side: the mean of the two, as the plain median's.
        assert_eq!(
            weighed_median(&mut [(4.0, 2.0), (1.0, 1.0), (2.0, 1.0)]),
            Some(3.0)
        );
    }

    fn rates(runs: &[(bool, usize)]) -> Vec<bool> {
        runs.iter()
            .flat_map(|(slow, count)| std::iter::repeat_n(*slow, *count))
            .collect()
    }

    /// The split by itself. One change is found where the walk back from landing found it. A
    /// fast moment under the main moves nothing, and a slow one in the drogue's leg nothing.
    #[test]
    fn the_split_is_the_likeliest_single_change() {
        let (fast, slow) = (false, true);
        assert_eq!(split_of(&[]), 0);
        // One canopy: the whole descent. No main near the ground: none of it.
        assert_eq!(split_of(&rates(&[(slow, 20)])), 0);
        assert_eq!(split_of(&rates(&[(fast, 20)])), 20);
        // A drogue, then a main: where the rate changes.
        assert_eq!(split_of(&rates(&[(fast, 5), (slow, 10)])), 5);
        // The rocket slow at apogee, the drogue, the main; and the drogue's leg the shorter.
        assert_eq!(split_of(&rates(&[(slow, 2), (fast, 5), (slow, 10)])), 7);
        assert_eq!(split_of(&rates(&[(slow, 4), (fast, 3), (slow, 5)])), 7);
        // A fast moment under the main: the walk back from landing stopped at it, at 16.
        assert_eq!(
            split_of(&rates(&[(fast, 5), (slow, 10), (fast, 1), (slow, 10)])),
            5
        );
        // A slow moment in the drogue's leg.
        assert_eq!(
            split_of(&rates(&[(fast, 10), (slow, 1), (fast, 10), (slow, 10)])),
            21
        );
        // A change the wrong way, slow then fast, is no main's opening: none of it is the main's.
        assert_eq!(split_of(&rates(&[(slow, 3), (fast, 10)])), 13);
        // And with most of it slow, all of it.
        assert_eq!(split_of(&rates(&[(slow, 10), (fast, 3)])), 0);
    }

    /// Cases by hand. The main opens, falls fast again for a moment and settles: F20 s4 F6 s20.
    /// After the fast moment (30), `Λ = l(4, 30) + l(20, 20)`
    /// `= 4 ln(4/30) + 26 ln(26/30) + 0 = −11.780`. At the first slowing (20),
    /// `Λ = 0 + l(24, 30) = 24 ln(24/30) + 6 ln(6/30) = −15.012`. The fast moment, 6 rates, is
    /// longer than the 4 slow ones before it, and the later split is the likelier. With the slow
    /// stretch at 12, F20 s12 F6 s20, the earlier is: `l(32, 38) = 32 ln(32/38) + 6 ln(6/38)`
    /// `= −16.574` against `l(12, 38) = 12 ln(12/38) + 26 ln(26/38) = −23.699`.
    ///
    /// After a long drogue's leg a fast moment longer than the slow rates before it doesn't
    /// move the split either, the shape of #903's flight: F100 s8 F10 s30 splits at 100, with
    /// `l(38, 48) = −24.564` against `l(8, 118) = −29.252` at 118. Counting the rates on the
    /// wrong side of each split would take the later: 8 against 10.
    ///
    /// Two splits as likely: F3 s3 F3 s3 at 3, `0 + l(6, 9)`, and at 9, `l(3, 9) + 0`, each
    /// `3 ln(3/9) + 6 ln(6/9) = −5.729`. The one nearer landing is kept.
    #[test]
    fn a_bounce_moves_the_split_only_if_the_slow_stretch_before_it_is_short() {
        let (fast, slow) = (false, true);
        let l = |k: f64, m: f64| k * (k / m).ln() + (m - k) * ((m - k) / m).ln();
        assert!((l(4.0, 30.0) - -11.780).abs() < 5e-4);
        assert!((l(24.0, 30.0) - -15.012).abs() < 5e-4);
        assert!((l(32.0, 38.0) - -16.574).abs() < 5e-4);
        assert!((l(12.0, 38.0) - -23.699).abs() < 5e-4);
        assert!((l(38.0, 48.0) - -24.564).abs() < 5e-4);
        assert!((l(8.0, 118.0) - -29.252).abs() < 5e-4);
        assert_eq!(
            split_of(&rates(&[(fast, 100), (slow, 8), (fast, 10), (slow, 30)])),
            100
        );
        assert!((side(4.0, 30.0) - l(4.0, 30.0)).abs() < 1e-12);
        assert!((side(32.0, 38.0) - l(32.0, 38.0)).abs() < 1e-12);
        assert_eq!(
            split_of(&rates(&[(fast, 20), (slow, 4), (fast, 6), (slow, 20)])),
            30
        );
        assert_eq!(
            split_of(&rates(&[(fast, 20), (slow, 12), (fast, 6), (slow, 20)])),
            20
        );
        assert!((l(6.0, 9.0) - -5.729).abs() < 5e-4);
        assert!((l(3.0, 9.0) - -5.729).abs() < 5e-4);
        assert_eq!(
            split_of(&rates(&[(fast, 3), (slow, 3), (fast, 3), (slow, 3)])),
            9
        );
    }

    /// Slow at apogee, fast under the drogue, slow under the main: for every such descent of up
    /// to 19, 40 and 40 rates the split is the walk's, the first rate back from landing past the
    /// mark.
    #[test]
    fn one_change_from_fast_to_slow_splits_where_the_walk_did() {
        for start in 0..20 {
            for drogue in 1..=40 {
                for main in 1..=40 {
                    let made = rates(&[(true, start), (false, drogue), (true, main)]);
                    assert_eq!(split_of(&made), start + drogue, "{start} {drogue} {main}");
                }
            }
        }
    }

    /// A descent long enough for the products of its counts to pass 32 bits: 70,000 fast rates and 70,000 slow split at
    /// 70,000.
    #[test]
    fn a_long_descents_counts_do_not_wrap() {
        let made = rates(&[(false, 70_000), (true, 70_000)]);
        assert_eq!(split_of(&made), 70_000);
    }

    /// The split against every split tried in turn with the likelihood written out, over 3,000
    /// invented descents of 60 to 71 rates in runs of 1 to 12. None is later than the walk back
    /// from landing.
    #[test]
    fn the_split_is_the_greatest_likelihood_of_every_split_tried() {
        let l = |k: usize, m: usize| {
            let term = |count: usize| {
                if count == 0 {
                    0.0
                } else {
                    let (c, m) = (
                        f64::from(u32::try_from(count).unwrap()),
                        f64::from(u32::try_from(m).unwrap()),
                    );
                    c * (c / m).ln()
                }
            };
            term(k) + term(m - k)
        };
        let mut state = 0x2545_f491_4f6c_dd1d_u64;
        let mut draw = |below: u64| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            usize::try_from(state % below).unwrap()
        };
        let mut moved = 0;
        for _ in 0..3_000 {
            let mut made = Vec::new();
            let mut slow = draw(2) == 0;
            while made.len() < 60 {
                made.extend(std::iter::repeat_n(slow, 1 + draw(12)));
                slow = !slow;
            }
            let n = made.len();
            let count = |from: usize, to: usize| made[from..to].iter().filter(|s| **s).count();
            let all = count(0, n);
            let (mut best, mut most) = (if 2 * all >= n { 0 } else { n }, l(all, n));
            for split in (1..n).rev() {
                let (before, after) = (count(0, split), count(split, n));
                if after * split < before * (n - split) {
                    continue;
                }
                let likelihood = l(before, split) + l(after, n - split);
                if likelihood > most + 1e-9 * (1.0 + most.abs()) {
                    (best, most) = (split, likelihood);
                }
            }
            assert_eq!(split_of(&made), best, "{made:?}");
            // Never later than the walk back from landing.
            let walk = n - made.iter().rev().take_while(|s| **s).count();
            assert!(best <= walk, "{made:?}");
            moved += usize::from(best != walk);
        }
        assert!(moved > 300, "{moved}");
    }

    const G: f64 = STANDARD_GRAVITY_MPS2;

    /// A climb at 4 g from 1 s to 3 s (78.5 m, 78.5 m/s), a vacuum coast to apogee at 11 s
    /// (392 m), then down at `drogue` m/s to `main_m`, and at `main` m/s to the pad.
    fn flight(drogue: f64, main_m: f64, main: f64) -> impl Fn(f64) -> f64 {
        move |t| {
            let top = 2.0 * G * 4.0 + 0.5 * 8.0 * G * 8.0;
            if t <= 1.0 {
                0.0
            } else if t < 3.0 {
                2.0 * G * (t - 1.0).powi(2)
            } else if t < 11.0 {
                let c = t - 3.0;
                8.0 * G + 8.0 * G * c - 0.5 * G * c * c
            } else {
                let opened = 11.0 + (top - main_m) / drogue;
                let h = if t < opened {
                    top - drogue * (t - 11.0)
                } else {
                    main_m - main * (t - opened)
                };
                h.max(0.0)
            }
        }
    }

    /// A log of `flight` every `dt` s to 200 s, its heights rounded to `step_m` where that is
    /// positive.
    fn log(dt: f64, step_m: f64, flight: impl Fn(f64) -> f64) -> FlightLog {
        let time_s: Vec<f64> = (0..)
            .map(|i| f64::from(i) * dt)
            .take_while(|t| *t <= 200.0 + 1e-9)
            .collect();
        let altitude_m = time_s
            .iter()
            .map(|t| {
                let h = flight(*t);
                if step_m > 0.0 {
                    (h / step_m).round() * step_m
                } else {
                    h
                }
            })
            .collect();
        FlightLog {
            format: LogFormat::PerfectFlitePf2,
            logger: "PerfectFlite Pnut".to_owned(),
            serial_number: None,
            firmware: None,
            flight_number: None,
            stated: Stated::default(),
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

    /// A canopy that fails on the way down: a main at 6 m/s torn at 40 m or 100 m to let the rocket down at 12, or
    /// one canopy at 8 m/s lost at 60 m to land at 20. Each leg's mean read far under how fast it landed, with no
    /// word. The rates are the flight's own.
    #[test]
    fn a_canopy_that_fails_gives_no_landing_speed() {
        for (drogue, main_m, main, fails_m, lands) in [
            // Issue #2214's: the main opens at 200 m and fails 40 m up.
            (25.0, 200.0, 6.0, 40.0, 12.0),
            (25.0, 150.0, 6.0, 40.0, 12.0),
            (25.0, 150.0, 6.0, 100.0, 12.0),
            (25.0, 200.0, 6.0, 60.0, 25.0),
            (8.0, 60.0, 8.0, 60.0, 20.0),
            (15.0, 60.0, 15.0, 60.0, 25.0),
        ] {
            let whole = flight(drogue, main_m, main);
            // When the canopy fails, and from then on.
            let top = 2.0 * G * 4.0 + 0.5 * 8.0 * G * 8.0;
            let fails_s = 11.0 + (top - main_m) / drogue + (main_m - fails_m) / main;
            let failed = |t: f64| {
                if t < fails_s {
                    whole(t)
                } else {
                    (fails_m - lands * (t - fails_s)).max(0.0)
                }
            };
            for (dt, step_m) in [(0.05, 0.0), (0.05, 0.3048), (0.2, 0.3048), (0.1, 1.0)] {
                let what =
                    format!("{main} m/s to {fails_m} m, then {lands}, every {dt} s to {step_m} m");
                let read = read_all(&log(dt, step_m, failed));
                assert_eq!(
                    read.main_descent.reason(),
                    Some(Reason::LandsFaster),
                    "{what}"
                );
                let Reading::Withheld(withheld) = &read.main_descent else {
                    unreachable!("just held withheld")
                };
                // The reason states how fast it came down, within the step its few seconds hold.
                let stated = withheld.detail.split("before landing, ").nth(1).unwrap();
                let stated: f64 = stated.split(" m/s").next().unwrap().parse().unwrap();
                assert!(
                    (stated - lands).abs() < 0.1 + step_m,
                    "{what}: {}",
                    withheld.detail
                );
                // The rest of the descent stands as it did.
                assert!(read.landing.value().is_some(), "{what}");
            }
        }
    }

    /// On ground below the pad the landing is read at the pad's level, and the fall goes on. A main at 6 m/s that
    /// fails 15 m above the pad to fall at 12 is withheld on ground 20 to 60 m down, its last seconds the fall's
    /// own. A sound main keeps its rate there, and so does a fall under no canopy.
    #[test]
    fn a_canopy_that_fails_over_lower_ground_gives_no_landing_speed() {
        let top = 2.0 * G * 4.0 + 0.5 * 8.0 * G * 8.0;
        let (main_m, main) = (200.0, 6.0);
        let opens_s = 11.0 + (top - main_m) / 25.0;
        let climb = flight(25.0, main_m, main);
        for ground_m in [-20.0, -30.0, -60.0] {
            for (fails_m, lands) in [(15.0, 12.0), (15.0, 15.0), (5.0, 15.0), (-99.0, 6.0)] {
                let fails_s = opens_s + (main_m - fails_m) / main;
                let flown = |t: f64| {
                    if t < opens_s {
                        climb(t)
                    } else if t < fails_s {
                        (main_m - main * (t - opens_s)).max(ground_m)
                    } else {
                        (fails_m - lands * (t - fails_s)).max(ground_m)
                    }
                };
                for (dt, step_m) in [(0.05, 0.0), (0.05, 0.3048), (0.1, 0.3048)] {
                    let what = format!("{fails_m} m, {lands} m/s to {ground_m}, {dt}, {step_m}");
                    let read = read_all(&log(dt, step_m, flown));
                    if fails_m < ground_m {
                        assert!(
                            read.main_descent.value().is_some(),
                            "{what}: {:?}",
                            read.main_descent
                        );
                        continue;
                    }
                    let Reading::Withheld(withheld) = &read.main_descent else {
                        panic!("{what}: {:?}", read.main_descent)
                    };
                    assert_eq!(withheld.reason, Reason::LandsFaster, "{what}");
                    assert!(
                        withheld.detail.contains("below the pad's level to"),
                        "{what}"
                    );
                    let stated = withheld.detail.split("before landing, ").nth(1).unwrap();
                    let stated: f64 = stated.split(" m/s").next().unwrap().parse().unwrap();
                    // Faster than the leg's mean by more than its bound, and no faster than it fell.
                    assert!(
                        (main + 1.0..lands + 1.0).contains(&stated),
                        "{what}: {}",
                        withheld.detail
                    );
                }
            }
            for v in [35.0_f64, 90.0] {
                let bare = |t: f64| {
                    if t < 11.0 {
                        climb(t)
                    } else {
                        (top - v * v / G * (G * (t - 11.0) / v).cosh().ln()).max(ground_m)
                    }
                };
                let read = read_all(&log(0.05, 0.3048, bare));
                assert_ne!(
                    read.main_descent.reason(),
                    Some(Reason::LandsFaster),
                    "{v} m/s to {ground_m}: {:?}",
                    read.main_descent
                );
            }
        }
    }

    /// `log` with its logger slowed: from the first sample no higher than `from_m` after `opens_s`, one kept every
    /// `every_s` s for `for_s` s.
    fn slowed(
        mut log: FlightLog,
        opens_s: f64,
        from_m: f64,
        (every_s, for_s): (f64, f64),
    ) -> FlightLog {
        let (mut time_s, mut altitude_m) = (Vec::new(), Vec::new());
        let (mut slows_s, mut last_s) = (None, 0.0);
        for (&t, &h) in log.time_s.iter().zip(&log.altitude_m) {
            let slow = slows_s.is_some_and(|from_s: f64| t - from_s < for_s + 1e-6);
            if slow && t - last_s < every_s - 1e-6 {
                continue;
            }
            if slows_s.is_none() && t > opens_s && h <= from_m {
                slows_s = Some(t);
            }
            last_s = t;
            time_s.push(t);
            altitude_m.push(h);
        }
        (log.time_s, log.altitude_m) = (time_s, altitude_m);
        log
    }

    /// A main that fails is withheld too where the logger slows or loses samples as the rocket lands, so that the last
    /// sample of its fall is one at rest. The reason names no ground below the pad where there is none.
    #[test]
    fn a_canopy_that_fails_as_the_logger_slows_gives_no_landing_speed() {
        let top = 2.0 * G * 4.0 + 0.5 * 8.0 * G * 8.0;
        let opens_s = 11.0 + (top - 200.0) / 25.0;
        let climb = flight(25.0, 200.0, 6.0);
        for (fails_m, slows_m, every_s, for_s) in [
            (30.0, 8.0, 1.5, f64::INFINITY),
            (30.0, 7.0, 1.9, 1.9),
            (40.0, 10.0, 1.9, f64::INFINITY),
            (40.0, 10.0, 0.8, 0.8),
            (40.0, 8.0, 1.0, f64::INFINITY),
        ] {
            let fails_s = opens_s + (200.0 - fails_m) / 6.0;
            let flown = |t: f64| {
                if t < fails_s {
                    climb(t)
                } else {
                    (fails_m - 12.0 * (t - fails_s)).max(0.0)
                }
            };
            let slow = slowed(log(0.05, 0.0, flown), opens_s, slows_m, (every_s, for_s));
            let what = format!("fails at {fails_m} m, every {every_s} s from {slows_m} m");
            let read = read_all(&slow);
            let Reading::Withheld(withheld) = &read.main_descent else {
                panic!("{what}: {:?}", read.main_descent)
            };
            assert_eq!(withheld.reason, Reason::LandsFaster, "{what}");
            let detail = &withheld.detail;
            assert!(!detail.contains("below the pad"), "{what}: {detail}");
        }
    }

    /// The invented logs here, slowed to a sample every 2.1 to 3 s, give no rate for a main that failed 3.5 s or more
    /// before landing, on ground level with the pad and below it: the next sample is always looked at, however late.
    #[test]
    fn a_canopy_that_fails_in_a_slow_log_gives_no_landing_speed() {
        let top = 2.0 * G * 4.0 + 0.5 * 8.0 * G * 8.0;
        let opens_s = 11.0 + (top - 200.0) / 25.0;
        let climb = flight(25.0, 200.0, 6.0);
        let mut faster = 0;
        for ground_m in [0.0, -20.0, -60.0] {
            for before_s in [3.5, 5.0, 7.0] {
                let fails_m = ground_m + 12.0 * before_s;
                let fails_s = opens_s + (200.0 - fails_m) / 6.0;
                let flown = |t: f64| {
                    if t < opens_s {
                        climb(t)
                    } else if t < fails_s {
                        200.0 - 6.0 * (t - opens_s)
                    } else {
                        (fails_m - 12.0 * (t - fails_s)).max(ground_m)
                    }
                };
                for slows_m in [10.0, 25.0] {
                    for every_s in [2.1, 2.5, 3.0] {
                        let what = format!(
                            "fails {before_s} s before {ground_m} m, every {every_s} s from {slows_m} m"
                        );
                        let slow = slowed(
                            log(0.05, 0.0, flown),
                            opens_s,
                            slows_m,
                            (every_s, f64::INFINITY),
                        );
                        let given = read_all(&slow).main_descent;
                        assert!(given.value().is_none(), "{what}: {given:?}");
                        faster += u32::from(given.reason() == Some(Reason::LandsFaster));
                    }
                }
            }
        }
        // The rest are withheld for another reason.
        assert!(faster >= 45, "{faster} of 54");
    }

    /// `log` with Box and Muller's normal deviates (Ann. Math. Stat. 29:610, 1958) of `size_m` on its heights.
    fn with_noise(mut log: FlightLog, size_m: f64, seed: u64) -> FlightLog {
        let mut state = 0x9e37_79b9_7f4a_7c15_u64.wrapping_mul(seed);
        let mut draw = || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            f64::from(u32::try_from(state >> 32).unwrap()) / f64::from(u32::MAX)
        };
        for h in &mut log.altitude_m {
            let size = (-2.0 * (1.0 - draw()).max(1e-12).ln()).sqrt();
            *h += size_m * size * (std::f64::consts::TAU * draw()).cos();
        }
        log
    }

    /// Mains of 3 to 6 m/s that fail 5 to 7 s before landing 60 m or 100 m down are withheld at these sample
    /// intervals.
    #[test]
    fn a_canopy_that_fails_far_below_the_pad_gives_no_landing_speed() {
        let top = 2.0 * G * 4.0 + 0.5 * 8.0 * G * 8.0;
        let opens_s = 11.0 + (top - 150.0) / 25.0;
        let mut faster = 0;
        for (main, before_s, ground_m, noise_m, every_s) in [
            (4.0, 5.0, -60.0, 0.3, 1.69),
            (5.0, 5.0, -60.0, 0.3, 1.34),
            (6.0, 7.0, -100.0, 0.3, 1.13),
            (3.0, 7.0, -60.0, 0.3, 2.25),
            (4.0, 7.0, -100.0, 0.6, 1.69),
        ] {
            let climb = flight(25.0, 150.0, main);
            let fails_m = ground_m + 2.0 * main * before_s;
            let fails_s = opens_s + (150.0 - fails_m) / main;
            let flown = |t: f64| {
                if t < opens_s {
                    climb(t)
                } else if t < fails_s {
                    150.0 - main * (t - opens_s)
                } else {
                    (fails_m - 2.0 * main * (t - fails_s)).max(ground_m)
                }
            };
            for slows_m in [5.0, 10.0, 20.0] {
                for seed in 1..=10 {
                    let noisy = with_noise(log(0.05, 0.0, flown), noise_m, seed);
                    let slow = slowed(noisy, opens_s, slows_m, (every_s, f64::INFINITY));
                    let given = read_all(&slow).main_descent;
                    assert!(
                        given.value().is_none(),
                        "{main} m/s to {ground_m} m, every {every_s} s from {slows_m} m, seed {seed}: \
                         {given:?}"
                    );
                    faster += u32::from(given.reason() == Some(Reason::LandsFaster));
                }
            }
        }
        // The rest slow too far up for the main's rate to be fitted at all.
        assert!(faster >= 85, "{faster} of 150");
    }

    /// A log that stops for 30 s soon after landing and comes back lower: the fall seems to go on across the gap, and
    /// the samples at rest before it slow every stretch that ends past them. The moment of landing is still tried.
    #[test]
    fn a_gap_after_landing_does_not_hide_a_canopy_that_failed() {
        let top = 2.0 * G * 4.0 + 0.5 * 8.0 * G * 8.0;
        let opens_s = 11.0 + (top - 200.0) / 25.0;
        let climb = flight(25.0, 200.0, 9.0);
        let (ground_m, before_s) = (-100.0, 3.5);
        let fails_m = ground_m + 14.0 * before_s;
        let fails_s = opens_s + (200.0 - fails_m) / 9.0;
        let lands_s = fails_s + before_s;
        for (gap_s, lower_m) in [(1.0, 8.0), (1.0, 10.0), (1.0, 20.0), (1.9, 10.0)] {
            for fails in [true, false] {
                let flown = |t: f64| {
                    let sound_m = 200.0 - 9.0 * (t - opens_s);
                    if t < opens_s {
                        climb(t)
                    } else if t > lands_s + gap_s + 15.0 {
                        ground_m - lower_m
                    } else if t < fails_s || !fails {
                        sound_m.max(ground_m)
                    } else {
                        (fails_m - 14.0 * (t - fails_s)).max(ground_m)
                    }
                };
                let mut gapped = log(0.05, 0.0, flown);
                let kept: Vec<(f64, f64)> = gapped
                    .time_s
                    .iter()
                    .copied()
                    .zip(gapped.altitude_m.iter().copied())
                    .filter(|(t, _)| !(lands_s + gap_s..lands_s + gap_s + 30.0).contains(t))
                    .collect();
                (gapped.time_s, gapped.altitude_m) = kept.into_iter().unzip();
                let given = read_all(&gapped).main_descent;
                let what = format!("gap {gap_s} s after landing, back {lower_m} m lower");
                if fails {
                    assert_eq!(
                        given.reason(),
                        Some(Reason::LandsFaster),
                        "{what}: {given:?}"
                    );
                } else {
                    assert!(given.value().is_some(), "{what}: {given:?}");
                }
            }
        }
    }

    /// The end found is the one some stretch falls to most surely too fast, by trying every pair.
    #[test]
    fn the_surest_end_is_the_best_of_every_pair() {
        let mut state = 0x2545_f491_4f6c_dd1d_u64;
        let mut draw = || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            f64::from(u32::try_from(state >> 32).unwrap()) / f64::from(u32::MAX)
        };
        for _ in 0..500 {
            let (mut at_s, mut at_m) = (0.0, 100.0);
            let (mut time, mut heights) = (Vec::new(), Vec::new());
            for _ in 0..40 {
                at_s += 0.05 + 1.5 * draw();
                at_m -= 12.0 * draw() - 2.0;
                time.push(at_s);
                heights.push(at_m);
            }
            let past = |i: usize, j: usize| heights[i] - heights[j] - 5.0 * (time[j] - time[i]);
            let most = |j: usize| {
                (3..j)
                    .filter(|&i| time[j] - time[i] >= DESCENT_TAIL_S)
                    .map(|i| past(i, j))
                    .fold(f64::NEG_INFINITY, f64::max)
            };
            let best = (20..=39).map(most).fold(f64::NEG_INFINITY, f64::max);
            let found = surest_end(&time, &heights, (3, 20, 39), 5.0);
            assert!(
                (most(found) - best).abs() < 1e-9,
                "{found}: {} {best}",
                most(found)
            );
        }
    }

    /// Noise can take the leg's own end past the fall, to the first sample at rest. The sample before it is tried
    /// too: with 1.5 m of noise and a logger that slows at 6 m, a main that failed 2.7 s before landing reads in none
    /// of the logs here.
    #[test]
    fn a_canopy_that_fails_under_noise_gives_no_landing_speed() {
        let top = 2.0 * G * 4.0 + 0.5 * 8.0 * G * 8.0;
        let opens_s = 11.0 + (top - 200.0) / 25.0;
        let climb = flight(25.0, 200.0, 6.0);
        let fails_s = opens_s + (200.0 - 40.0) / 6.0;
        let flown = |t: f64| {
            if t < fails_s {
                climb(t)
            } else {
                (40.0 - 15.0 * (t - fails_s)).max(0.0)
            }
        };
        for every_s in [1.0, 1.5, 1.9] {
            for seed in 1..=30_u64 {
                let slow = slowed(
                    log(0.05, 0.0, flown),
                    opens_s,
                    6.0,
                    (every_s, f64::INFINITY),
                );
                let noisy = with_noise(slow, 1.5, seed);
                let given = read_all(&noisy).main_descent;
                assert!(
                    given.value().is_none(),
                    "every {every_s} s, seed {seed}: {given:?}"
                );
            }
        }
    }

    /// A slow main that fails below the pad's level is withheld too: at 3 m/s it takes more than 2 s to lose what the
    /// heights can be off by.
    #[test]
    fn a_slow_main_that_fails_over_lower_ground_gives_no_landing_speed() {
        let top = 2.0 * G * 4.0 + 0.5 * 8.0 * G * 8.0;
        let opens_s = 11.0 + (top - 200.0) / 25.0;
        for (main, step_m) in [(3.0, 0.3048), (4.5, 1.524), (5.5, 3.048)] {
            let climb = flight(25.0, 200.0, main);
            for (fails_m, reads) in [(-10.0, false), (-25.0, false), (-60.0, true)] {
                let fails_s = opens_s + (200.0 - fails_m) / main;
                let flown = |t: f64| {
                    if t < opens_s {
                        climb(t)
                    } else if t < fails_s {
                        200.0 - main * (t - opens_s)
                    } else {
                        (fails_m - 14.0 * (t - fails_s)).max(-60.0)
                    }
                };
                let read = read_all(&log(0.05, step_m, flown));
                let what = format!("{main} m/s, {step_m} m steps, fails at {fails_m} m");
                let given = &read.main_descent;
                if reads {
                    assert!(given.value().is_some(), "{what}: {given:?}");
                } else {
                    assert_eq!(
                        given.reason(),
                        Some(Reason::LandsFaster),
                        "{what}: {given:?}"
                    );
                }
            }
        }
    }

    /// Where a gust starts to cost a sound main its rate: 4 m/s more for the last second is under the heights'
    /// noise, and for the last 3 s it isn't. The track can't tell it from a canopy that failed.
    #[test]
    fn a_long_gust_down_withholds_a_sound_main() {
        let top = 2.0 * G * 4.0 + 0.5 * 8.0 * G * 8.0;
        let (main_m, main) = (150.0, 6.0);
        let calm = flight(25.0, main_m, main);
        let opens_s = 11.0 + (top - main_m) / 25.0;
        for (gust_s, reads) in [(1.0, true), (3.0, false)] {
            let gust_from_s = opens_s + (main_m - (main + 4.0) * gust_s) / main;
            let flown = |t: f64| {
                if t < gust_from_s {
                    calm(t)
                } else {
                    ((main + 4.0) * (gust_from_s + gust_s - t)).max(0.0)
                }
            };
            let read = read_all(&log(0.05, 0.3048, flown));
            let given = read.main_descent.value().is_some();
            assert_eq!(given, reads, "{gust_s} s: {:?}", read.main_descent);
            if !reads {
                assert_eq!(read.main_descent.reason(), Some(Reason::LandsFaster));
            }
        }
    }

    /// Descents that land no faster than their rate says still give it: a main slower than its drogue, one canopy
    /// all the way, a gust of 4 m/s for the last second, a wobble of 1 m, and a fall under no canopy, which gathers
    /// speed from rest: `(v²/g) ln cosh(g t/v)` (#780 is that it reads as a canopy's).
    #[test]
    fn a_steady_canopy_keeps_its_rate() {
        let top = 2.0 * G * 4.0 + 0.5 * 8.0 * G * 8.0;
        let plain = flight(25.0, 150.0, 6.0);
        let higher = flight(25.0, 200.0, 6.0);
        let one = flight(6.0, 100.0, 6.0);
        let lands_s = 11.0 + top / 6.0;
        let gust =
            |t: f64| one(t) + 4.0 * (lands_s - t).clamp(0.0, 1.0) * f64::from(u8::from(t > 11.0));
        let wobbles = |t: f64| one(t) + if t > 11.0 { (9.0 * t).sin() } else { 0.0 };
        let bare = |v: f64| {
            let climb = flight(6.0, 100.0, 6.0);
            move |t: f64| {
                if t < 11.0 {
                    climb(t)
                } else {
                    (top - v * v / G * (G * (t - 11.0) / v).cosh().ln()).max(0.0)
                }
            }
        };
        let (light, dense) = (bare(35.0), bare(90.0));
        let flights: [(&str, &dyn Fn(f64) -> f64); 7] = [
            ("two canopies", &plain),
            ("two canopies, the main at 200 m", &higher),
            ("one", &one),
            ("a gust", &gust),
            ("a wobble", &wobbles),
            ("no canopy, 35 m/s", &light),
            ("no canopy, 90 m/s", &dense),
        ];
        for (name, flown) in flights {
            for (dt, step_m) in [(0.05, 0.0), (0.05, 0.3048), (0.1, 1.0), (0.2, 0.3048)] {
                let read = read_all(&log(dt, step_m, flown));
                assert!(
                    read.main_descent.value().is_some(),
                    "{name}, {dt}, {step_m}: {:?}",
                    read.main_descent
                );
            }
        }
    }

    /// The steady speed of a fall from rest gives back the fall it was made from, from a canopy's to one near free
    /// fall, and none does past free fall. A height read off by its bound moves the limit through the law: 0.1 m/s
    /// for a canopy at 6 m/s from 392 m, and 27 m/s, not the mean's 7, for 3,838 m lost in 33 s at 6% of it.
    #[test]
    fn a_falls_steady_speed_is_its_laws_own() {
        let fallen = |v: f64, t: f64| v * v / G * (G * t / v).cosh().ln();
        for v in [2.0, 6.0, 20.0, 60.0, 190.0, 400.0] {
            for t in [6.0, 15.0, 33.0, 60.0] {
                let back = settled_m_s(fallen(v, t), t);
                assert!((back / v - 1.0).abs() < 1e-6, "{v} m/s for {t} s: {back}");
                // The body lands below it, and below `g t`.
                let lands = v * (G * t / v).tanh();
                let by = fall_lands_by_m_s(fallen(v, t), 0.0, t);
                assert!(
                    lands <= by * (1.0 + 1e-9) && by <= v.min(G * t) * (1.0 + 1e-6),
                    "{v}, {t}: {lands}, {by}"
                );
            }
        }
        assert_eq!(settled_m_s(0.5 * G * 100.0, 10.0), f64::INFINITY);
        assert_eq!(settled_m_s(f64::NAN, 10.0), f64::INFINITY);
        let moves = |v: f64, t: f64, bound_m: f64| {
            let drop = fallen(v, t);
            fall_lands_by_m_s(drop, bound_m, t) - fall_lands_by_m_s(drop, 0.0, t)
        };
        let slow = moves(6.0, 66.0, 6.0);
        assert!((0.09..0.11).contains(&slow), "{slow}");
        let fast = moves(190.0, 33.0, 0.06 * fallen(190.0, 33.0));
        assert!((25.0..29.0).contains(&fast), "{fast}");
    }

    /// A fall under no canopy whose drag drops as the nose comes down: from 2,452 m, side-on toward 60 m/s for 9 s
    /// and then toward 220, or toward 80 for 11 s and then 180. Each lands faster than any fall of one drag that
    /// loses the same height in the time, and past that by more than the mean's own bound. Its rate still reads
    /// (#780 is that such a fall reads as a canopy's). One that stays side-on for 12 s, toward 50 m/s, is withheld.
    #[test]
    fn a_fall_that_turns_nose_down_keeps_its_rate() {
        let top = 10.0 * G * 25.0;
        for (side_on, turns_s, nose_down, reads) in [
            (60.0_f64, 9.0, 220.0_f64, true),
            (80.0, 11.0, 180.0, true),
            (50.0, 12.0, 220.0, false),
        ] {
            // `(v²/g) ln cosh(g t/v)` from rest, then the same law from the speed it has.
            let fallen = |v: f64, t: f64| v * v / G * (G * t / v).cosh().ln();
            let turned_m_s = side_on * (G * turns_s / side_on).tanh();
            let already_s = nose_down / G * (turned_m_s / nose_down).atanh();
            let lost = move |t: f64| {
                if t < turns_s {
                    fallen(side_on, t)
                } else {
                    fallen(side_on, turns_s) + fallen(nose_down, t - turns_s + already_s)
                        - fallen(nose_down, already_s)
                }
            };
            let climb = high_flight(6.0, 100.0, 6.0, |_| 0.0);
            // A warm day's altimeter reads 1.2% low.
            let flown = move |t: f64| {
                0.988
                    * if t < 26.0 {
                        climb(t)
                    } else {
                        (top - lost(t - 26.0)).max(0.0)
                    }
            };
            for (dt, step_m) in [(0.05, 0.0), (0.05, 0.3048), (0.1, 1.0)] {
                let read = read_all(&long_log(dt, step_m, 80.0, &flown));
                let what = format!("{side_on} then {nose_down} m/s, every {dt} s to {step_m} m");
                if !reads {
                    assert_eq!(
                        read.main_descent.reason(),
                        Some(Reason::LandsFaster),
                        "{what}"
                    );
                    continue;
                }
                let main = read.main_descent.value();
                let main = main.unwrap_or_else(|| panic!("{what}: {:?}", read.main_descent));
                // The mean's bound on top of the law would not be enough, or the case shows nothing.
                let drop_m = main.from_height_m - main.to_height_m;
                let steady_m_s = settled_m_s(drop_m, main.to_s - main.from_s);
                let tail_m_s =
                    (flown(main.to_s - 2.0) - flown(main.to_s) - 2.0 * NOISE_M - 2.0 * step_m)
                        / 2.0;
                assert!(
                    tail_m_s > steady_m_s + main.bound_m_s,
                    "{what}: {tail_m_s}, {steady_m_s}, {main:?}"
                );
            }
        }
    }

    /// A drogue to 150 m at 25 m/s, then a main at 6 m/s: each leg's rate within its bound, the
    /// main's opening found back from landing within its own, and the flight time.
    #[test]
    fn two_canopies_read_each_leg_and_the_opening() {
        let top = 2.0 * G * 4.0 + 0.5 * 8.0 * G * 8.0;
        let opened = 11.0 + (top - 150.0) / 25.0;
        let readings = read_all(&log(0.05, 0.0, flight(25.0, 150.0, 6.0)));
        let drogue = readings.drogue_descent.value().unwrap();
        assert!(
            (drogue.rate_m_s - 25.0).abs() <= drogue.bound_m_s,
            "{drogue:?}"
        );
        assert_eq!(drogue.method, Method::LegChord);
        assert_eq!(drogue.provenance, Provenance::Derived);
        assert!(drogue.opening.is_none());
        let main = readings.main_descent.value().unwrap();
        assert!((main.rate_m_s - 6.0).abs() <= main.bound_m_s, "{main:?}");
        let opening = main.opening.unwrap();
        assert!(
            (opening.time_s - opened).abs() <= opening.bound_s,
            "{opening:?} vs {opened}"
        );
        assert!((opening.height_m - 150.0).abs() < 3.0, "{opening:?}");
        assert!((drogue.to_s - opening.time_s).abs() < 1e-9);
        // Each states the 90% interval its own shares make; no two share theirs.
        assert_eq!(
            drogue.interval_m_s,
            interval::DROGUE_RATE_SHARES.interval(drogue.rate_m_s, drogue.bound_m_s)
        );
        assert_eq!(
            main.interval_m_s,
            interval::MAIN_RATE_SHARES.interval(main.rate_m_s, main.bound_m_s)
        );
        assert_eq!(
            opening.interval_s,
            interval::MAIN_OPENING_SHARES.interval(opening.time_s, opening.bound_s)
        );
        assert_ne!(interval::DROGUE_RATE_SHARES, interval::MAIN_RATE_SHARES);
        assert!(drogue.interval_m_s.is_some() && main.interval_m_s.is_some());
        // The opening is read late, so its interval lies wholly before the reading.
        assert!(opening.interval_s.unwrap().high < opening.time_s);
        // The bound's slowing time: the main's 6 m/s grown by exp(150/14000), slowing the descent
        // to its mark, 9.6 m/s, 1.6 times its rate, from any speed above it; and half the fit
        // beside it, which the bound would hold without the slowing time.
        let v_m = 6.0 * (opening.height_m / (2.0 * DENSITY_SCALE_HEIGHT_M)).exp();
        let mark = (6.0 * MAIN_TOLERANCE_SHARE).max(6.0 + MAIN_TOLERANCE_M_S);
        assert!((mark - 9.6).abs() < 1e-12);
        let slowing = v_m / (2.0 * G) * ((mark + v_m) / (mark - v_m)).ln();
        assert!(
            opening.bound_s >= slowing + 0.5 * DESCENT_WINDOW_S,
            "{opening:?}, {slowing}"
        );
        let flight_time = readings.flight_time.value().unwrap();
        let landed = opened + 150.0 / 6.0;
        assert!(((flight_time.time_s) - (landed - 1.0)).abs() <= flight_time.bound_s);
        assert_eq!(flight_time.method, Method::LiftoffToLanding);
    }

    /// The last seconds read slower than the main's leg: a main at 8 m/s that slows the drogue's
    /// 25 m/s as quadratic drag does, its last 3 s at 5.2 m/s, as a coarse log's scatter can read
    /// them. The mark is then 8.32 m/s, 4% over the main's true rate, which the fall takes long
    /// to reach. A slowing time from the 5.2 m/s bounds the opening within 1.00 s, and it reads
    /// 1.31 s late. The bound takes the leg's own rate, and holds it.
    #[test]
    fn a_last_stretch_read_slow_keeps_the_opening_in_its_bound() {
        let (drogue, main, last) = (25.0_f64, 8.0_f64, 5.2_f64);
        let (opened, falls) = (11.0 + (40.0 * G - 250.0) / drogue, 250.0);
        // The main's fall since it opened: `v = v_m coth(φ + g t/v_m)` and its integral.
        let phase = (main / drogue).atanh();
        let fallen = move |since: f64| {
            main * main / G * ((phase + G * since / main).sinh() / phase.sinh()).ln()
        };
        // The last stretch starts where 3 s at its rate are left to the ground.
        let mut slows = 0.0;
        while fallen(slows) < falls - 3.0 * last {
            slows += 1e-3;
        }
        let before = flight(drogue, 250.0, main);
        let flown = move |t: f64| {
            let since = t - opened;
            if since <= 0.0 {
                before(t)
            } else if since <= slows {
                falls - fallen(since)
            } else {
                (falls - fallen(slows) - last * (since - slows)).max(0.0)
            }
        };
        let readings = read_all(&log(0.05, 0.0, flown));
        let leg = readings.main_descent.value().unwrap();
        let opening = leg.opening.unwrap();
        let late = opening.time_s - opened;
        assert!((1.2..1.4).contains(&late), "{late}, {opening:?}");
        assert!(late <= opening.bound_s, "{late}, {opening:?}");
        // The slowing time from each rate at the opening's height, to the mark. The bound is the
        // leg's: its mean, 7.76 m/s with its slow last 3 s, at its top.
        let grown = (opening.height_m / (2.0 * DENSITY_SCALE_HEIGHT_M)).exp();
        let mark = (last * MAIN_TOLERANCE_SHARE).max(last + MAIN_TOLERANCE_M_S);
        let bound =
            |v: f64| v / (2.0 * G) * ((mark + v) / (mark - v)).ln() + 0.5 * DESCENT_WINDOW_S + 0.1;
        assert!(bound(last * grown) < late, "{}", bound(last * grown));
        let top = rate_at_the_legs_top(leg.from_height_m - leg.to_height_m, leg.to_s - leg.from_s);
        assert!((7.7..main).contains(&top), "{top}, {leg:?}");
        assert!(
            (bound(top) - opening.bound_s).abs() < 0.05,
            "{} against {opening:?}, {leg:?}",
            bound(top)
        );
    }

    /// A main opened 3,000 m up falls at 7 m/s near the ground, but its last 3 s read 5.2 m/s. The
    /// mark is then 8.32 m/s, and the leg's rate at the opening's height is past it, so no slowing
    /// time is bounded. The bound holds the time since apogee, and no 90% interval is given: the shares
    /// of 62 s would put it seconds before the opening.
    #[test]
    fn a_main_past_its_mark_where_it_opened_gets_no_interval() {
        let (climbed, opened, from_m, last) = (26.0, 26.0 + 60.0, 3000.0_f64, 5.2_f64);
        // One canopy in air of a 9 km scale height: `dh/dt = −7 exp(h/18,000)`.
        let twice = 18_000.0;
        let slows = twice / 7.0 * ((-3.0 * last / twice).exp() - (-from_m / twice).exp());
        let top = from_m + 25.0 * 60.0;
        let flown = move |t: f64| {
            let h = if t <= 1.0 {
                0.0
            } else if t < climbed {
                top * (1.0 - ((climbed - t) / 25.0).powi(2))
            } else if t < opened {
                top - 25.0 * (t - climbed)
            } else if t - opened < slows {
                -twice * ((-from_m / twice).exp() + 7.0 * (t - opened) / twice).ln()
            } else {
                last * (3.0 - (t - opened - slows))
            };
            h.max(0.0)
        };
        let readings = read_all(&long_log(0.2, 0.0, opened + slows + 25.0, flown));
        let opening = readings.main_descent.value().unwrap().opening.unwrap();
        assert!((opening.time_s - opened).abs() < 1.0, "{opening:?}");
        assert!(opening.bound_s > opening.time_s - 27.0, "{opening:?}");
        assert_eq!(opening.interval_s, None);
    }

    /// The rate at a leg's top by hand: 700 m lost in 100 s under one canopy, 7 m/s on average,
    /// is `140 (e^0.05 − 1)` = 7.178 m/s at the top; near the ground, the leg's mean itself.
    #[test]
    fn a_legs_top_falls_faster_than_its_mean() {
        assert!((rate_at_the_legs_top(700.0, 100.0) - 7.177_95).abs() < 1e-5);
        assert!((rate_at_the_legs_top(1.0, 0.2) - 5.0).abs() < 1e-3);
    }

    /// One canopy all the way down: no drogue, and the main's rate from apogee.
    #[test]
    fn one_canopy_withholds_the_drogue() {
        let readings = read_all(&log(0.05, 0.0, flight(10.0, 0.0, 10.0)));
        assert_eq!(readings.drogue_descent.reason(), Some(Reason::OneCanopy));
        let main = readings.main_descent.value().unwrap();
        assert!((main.rate_m_s - 10.0).abs() <= main.bound_m_s, "{main:?}");
        assert!(main.opening.is_none());
        let apogee = readings.apogee.value().unwrap();
        assert!((main.from_s - apogee.time_s).abs() < 1e-9);
    }

    /// A drogue at 15 m/s over a main at 10 m/s, no faster than the main's mark, 16 m/s, 1.6 times
    /// its rate, reads as one canopy, though Debrief's ratio of 1.4 alone would tell them apart:
    /// 15 m/s is 1.5 times the main's.
    #[test]
    fn close_rates_are_one_canopy() {
        let readings = read_all(&log(0.05, 0.0, flight(15.0, 150.0, 10.0)));
        assert_eq!(readings.drogue_descent.reason(), Some(Reason::OneCanopy));
        assert!(readings.main_descent.value().unwrap().opening.is_none());
    }

    /// A main opened 20 m below apogee leaves the drogue's leg too short to read; the main's
    /// still reads.
    #[test]
    fn a_short_drogue_leg_is_withheld() {
        let top = 2.0 * G * 4.0 + 0.5 * 8.0 * G * 8.0;
        let readings = read_all(&log(0.05, 0.0, flight(25.0, top - 20.0, 6.0)));
        assert_eq!(readings.drogue_descent.reason(), Some(Reason::ShortLeg));
        let main = readings.main_descent.value().unwrap();
        assert!((main.rate_m_s - 6.0).abs() <= main.bound_m_s, "{main:?}");
    }

    /// A drogue at 9 m/s, no faster than the mark of a main at 6 m/s (9.6 m/s), whose rate passes
    /// the mark for 0.8 s at 12 m/s, a gust's: the walk back from landing stops there, but the 2 s
    /// just before it fell slower than the mark, so no main is named there, and the descent
    /// reads as one canopy's.
    #[test]
    fn a_drogue_passing_the_mark_for_a_moment_names_no_main() {
        let top = 2.0 * G * 4.0 + 0.5 * 8.0 * G * 8.0;
        let (gust_s, gust_end_s) = (16.0, 16.8);
        let at_gust = top - 9.0 * (gust_s - 11.0);
        let after_gust = at_gust - 12.0 * (gust_end_s - gust_s);
        let opened_s = gust_end_s + (after_gust - 150.0) / 9.0;
        let readings = read_all(&log(0.05, 0.0, |t| {
            let h = if t < 11.0 {
                flight(25.0, 150.0, 6.0)(t)
            } else if t < gust_s {
                top - 9.0 * (t - 11.0)
            } else if t < gust_end_s {
                at_gust - 12.0 * (t - gust_s)
            } else if t < opened_s {
                after_gust - 9.0 * (t - gust_end_s)
            } else {
                150.0 - 6.0 * (t - opened_s)
            };
            h.max(0.0)
        }));
        assert_eq!(
            readings.drogue_descent.reason(),
            Some(Reason::OneCanopy),
            "{:?}",
            readings.drogue_descent
        );
        assert!(readings.main_descent.value().unwrap().opening.is_none());
    }

    /// One canopy from 8.6 km, falling as the air's density to the −½ with a scale height of
    /// [`DENSITY_SCALE_HEIGHT_M`]: 1.85 times its rate near the ground at apogee, past the mark,
    /// 1.6 times. At the ground's density its rate is one all the way down, and no main is named.
    #[test]
    fn one_canopy_from_high_up_reads_as_one_at_the_grounds_density() {
        // A climb at 10 g from 1 s to 5 s (784.5 m, 392.3 m/s), a vacuum coast to apogee at 45 s.
        let boost_s = 4.0;
        let v = 10.0 * G * boost_s;
        let burnout_m = 0.5 * 10.0 * G * boost_s * boost_s;
        let coast_s = v / G;
        let apogee_s = 1.0 + boost_s + coast_s;
        let apogee_m = burnout_m + 0.5 * v * coast_s;
        let (ground_m_s, scale_m) = (10.0, 2.0 * DENSITY_SCALE_HEIGHT_M);
        let height = |t: f64| {
            if t <= 1.0 {
                0.0
            } else if t < 1.0 + boost_s {
                0.5 * 10.0 * G * (t - 1.0).powi(2)
            } else if t < apogee_s {
                let c = t - 1.0 - boost_s;
                burnout_m + v * c - 0.5 * G * c * c
            } else {
                // dh/dt = −v₀ exp(h/2H): exp(−h/2H) grows by v₀/2H a second.
                let grown = (-apogee_m / scale_m).exp() + ground_m_s * (t - apogee_s) / scale_m;
                (-scale_m * grown.ln()).max(0.0)
            }
        };
        let time_s: Vec<f64> = (0..7_500).map(|i| f64::from(i) * 0.1).collect();
        let mut descent = log(0.05, 0.0, |_| 0.0);
        descent.altitude_m = time_s.iter().map(|t| height(*t)).collect();
        descent.time_s = time_s;
        let readings = read_all(&descent);
        assert!(readings.landing.value().is_some(), "{:?}", readings.landing);
        assert!(apogee_m > 8_600.0, "{apogee_m}");
        assert_eq!(
            readings.drogue_descent.reason(),
            Some(Reason::OneCanopy),
            "{:?}",
            readings.drogue_descent
        );
        let main = readings.main_descent.value().unwrap();
        assert!(main.opening.is_none(), "{main:?}");
    }

    /// Samples 1e-9 s apart at landing don't stretch the walk's running median over the whole
    /// descent: its window is set by the descent's own interval, and the drogue and the main's
    /// opening read as on an even clock.
    #[test]
    fn samples_bunched_at_landing_leave_the_median_its_window() {
        let top = 2.0 * G * 4.0 + 0.5 * 8.0 * G * 8.0;
        let opened = 11.0 + (top - 150.0) / 25.0;
        let mut bunched = log(0.05, 0.0, flight(25.0, 150.0, 6.0));
        let landed_s = read_all(&bunched).landing.value().unwrap().time_s;
        let k = bunched.time_s.iter().position(|t| *t == landed_s).unwrap();
        bunched.time_s[k - 1] = landed_s - 1e-9;
        bunched.time_s[k + 1] = landed_s + 1e-9;
        let readings = read_all(&bunched);
        assert_eq!(readings.landing.value().unwrap().time_s, landed_s);
        let drogue = readings
            .drogue_descent
            .value()
            .unwrap_or_else(|| panic!("{:?}", readings.drogue_descent));
        assert!(
            (drogue.rate_m_s - 25.0).abs() <= drogue.bound_m_s,
            "{drogue:?}"
        );
        let opening = readings.main_descent.value().unwrap().opening.unwrap();
        assert!(
            (opening.time_s - opened).abs() <= opening.bound_s,
            "{opening:?} vs {opened}"
        );
    }

    /// A track in 10 m steps over a main at 3 m/s needs a fit over 13 s to hold four steps: more
    /// than a leg is read over, so neither canopy is.
    #[test]
    fn a_step_too_coarse_for_the_main_withholds_both() {
        let mut stepped = log(0.05, 10.0, flight(25.0, 150.0, 3.0));
        // A format that states no step of its own: the track's is measured, 10 m.
        stepped.format = LogFormat::GenericTable;
        let readings = read_all(&stepped);
        assert!(readings.landing.value().is_some(), "{:?}", readings.landing);
        assert_eq!(readings.main_descent.reason(), Some(Reason::StepTooCoarse));
        assert_eq!(
            readings.drogue_descent.reason(),
            Some(Reason::StepTooCoarse)
        );
    }

    /// A climb at 4 g for 5 s (2,452 m at apogee, 26 s in), then down at `drogue` m/s to
    /// `main_m`, and at `main` m/s to the pad, with `under_main(seconds since the opening)` m
    /// added to the height under the main.
    fn high_flight(
        drogue: f64,
        main_m: f64,
        main: f64,
        under_main: impl Fn(f64) -> f64,
    ) -> impl Fn(f64) -> f64 {
        move |t| {
            let top = 10.0 * G * 25.0;
            if t <= 1.0 {
                0.0
            } else if t < 6.0 {
                2.0 * G * (t - 1.0).powi(2)
            } else if t < 26.0 {
                let c = t - 6.0;
                50.0 * G + 20.0 * G * c - 0.5 * G * c * c
            } else {
                let opened = 26.0 + (top - main_m) / drogue;
                let h = if t < opened {
                    top - drogue * (t - 26.0)
                } else {
                    main_m - main * (t - opened) + under_main(t - opened)
                };
                h.max(0.0)
            }
        }
    }

    /// When [`high_flight`]'s main opens, s.
    fn high_opening(drogue: f64, main_m: f64) -> f64 {
        26.0 + (10.0 * G * 25.0 - main_m) / drogue
    }

    /// [`log`], to `end_s`.
    fn long_log(dt: f64, step_m: f64, end_s: f64, flight: impl Fn(f64) -> f64) -> FlightLog {
        let mut made = log(dt, step_m, |_| 0.0);
        made.time_s = (0..)
            .map(|i| f64::from(i) * dt)
            .take_while(|t| *t <= end_s + 1e-9)
            .collect();
        made.altitude_m = made
            .time_s
            .iter()
            .map(|t| {
                let h = flight(*t);
                if step_m > 0.0 {
                    (h / step_m).round() * step_m
                } else {
                    h
                }
            })
            .collect();
        made
    }

    /// #903, on a coarse and noisy log: at 5 Hz in 0.93 m steps, the size of 10 Pa on the tuning
    /// flight's log that showed it, under
    /// a barometer's noise of about 1 m, a one-second fit holds five samples and its rate
    /// scatters by 1.6 m/s. A rate past the mark for a moment, far down the main's leg, is not
    /// the main's opening. Over a sweep of the main's rate and of the noise, 732 logs, each
    /// reads two canopies, with each leg's rate and the opening inside its bound. How the walk
    /// back from landing read them is in ADR-366.
    #[test]
    fn a_coarse_logs_scatter_under_the_main_is_not_its_opening() {
        let opened = high_opening(18.0, 750.0);
        let mut logs = 0;
        let mut missed = Vec::new();
        for hundredths in (400..=700).step_by(5) {
            for seed in 0..12 {
                let main = f64::from(hundredths) / 100.0;
                let end_s = opened + 750.0 / main + 20.0;
                // The noise, the same on every run: even within 1.7 m either way (a standard
                // deviation of 0.98 m), a sample's own by its place in the log and the seed.
                let noise = |since: f64| {
                    let sample = (since / 0.2).round() + 1000.0 * f64::from(seed);
                    3.4 * ((sample * 12.9898).sin() * 43_758.545_3).rem_euclid(1.0) - 1.7
                };
                let flown = high_flight(18.0, 750.0, main, noise);
                let readings = read_all(&long_log(0.2, 0.93, end_s, flown));
                let held = match (
                    readings.drogue_descent.value(),
                    readings.main_descent.value(),
                ) {
                    (Some(drogue), Some(leg)) => leg.opening.as_ref().is_some_and(|opening| {
                        (opening.time_s - opened).abs() <= opening.bound_s
                            && (leg.rate_m_s - main).abs() <= leg.bound_m_s
                            && (drogue.rate_m_s - 18.0).abs() <= drogue.bound_m_s
                    }),
                    _ => false,
                };
                logs += 1;
                if !held {
                    missed.push((main, seed, readings.drogue_descent.reason()));
                }
            }
        }
        assert_eq!(logs, 732);
        assert!(missed.is_empty(), "missed (rate, seed, reason): {missed:?}");
    }

    /// #1593's sequence: slow at apogee, the drogue, a slow stretch near the main's mark, a short
    /// fast one, then the main. The walk back from landing starts the main at 355, where it
    /// opened; the likeliest split is 230, before the slow stretch, 125 rates early.
    #[test]
    fn a_split_before_the_walks_start_is_the_slow_stretchs_start() {
        let (fast, slow) = (false, true);
        let made = rates(&[
            (slow, 30),
            (fast, 200),
            (slow, 100),
            (fast, 25),
            (slow, 1000),
        ]);
        assert_eq!(walk_start(&made), 355);
        assert_eq!(split_of(&made), 230);
        // The walk's start at the edges: none, all slow, the last rate fast, one fast moment.
        assert_eq!(walk_start(&[]), 0);
        assert_eq!(walk_start(&rates(&[(slow, 5)])), 0);
        assert_eq!(walk_start(&rates(&[(slow, 5), (fast, 1)])), 6);
        assert_eq!(walk_start(&rates(&[(slow, 3), (fast, 1), (slow, 4)])), 4);
    }

    /// The split is never later than the walk's start, which `read` asserts: on every sequence of
    /// up to 12 rates.
    #[test]
    fn the_split_is_never_after_the_walks_start() {
        for n in 0..=12_usize {
            for bits in 0..(1_u32 << n) {
                let slow: Vec<bool> = (0..n).map(|k| bits >> k & 1 == 1).collect();
                assert!(split_of(&slow) <= walk_start(&slow), "{slow:?}");
            }
        }
    }

    /// #1593's shape in a flight: the drogue at 18 m/s, then 8 s at 6 m/s, under the main's mark,
    /// then 3 s at 18 m/s again before the main opens at 750 m. The split falls at the slow
    /// stretch's start, about 11 s early, and the walk at the opening: the opening lies within
    /// its bound, which holds both, and the drogue's rate reads fast.
    #[test]
    fn a_slow_stretch_in_the_drogues_leg_keeps_the_opening_in_its_bound() {
        let top = 10.0 * G * 25.0;
        // The drogue's leg: 18 m/s to 1,000 m above the main, 8 s at 6 m/s, then 18 m/s again.
        let slow_from = 26.0 + (top - 750.0 - 102.0) / 18.0;
        let slow_to = slow_from + 8.0;
        let opened = slow_to + 3.0;
        let flight = move |t: f64| -> f64 {
            let h = if t <= 1.0 {
                0.0
            } else if t < 6.0 {
                2.0 * G * (t - 1.0).powi(2)
            } else if t < 26.0 {
                let c = t - 6.0;
                50.0 * G + 20.0 * G * c - 0.5 * G * c * c
            } else if t < slow_from {
                top - 18.0 * (t - 26.0)
            } else if t < slow_to {
                750.0 + 102.0 - 6.0 * (t - slow_from)
            } else if t < opened {
                750.0 + 54.0 - 18.0 * (t - slow_to)
            } else {
                750.0 - 5.0 * (t - opened)
            };
            h.max(0.0)
        };
        let end_s = opened + 750.0 / 5.0 + 20.0;
        for (dt, step_m) in [(0.05, 0.0), (0.05, 0.3048), (0.2, 0.0)] {
            let readings = read_all(&long_log(dt, step_m, end_s, flight));
            let main = readings.main_descent.value().unwrap();
            let opening = main.opening.as_ref().unwrap();
            assert!(
                (opening.time_s - opened).abs() <= opening.bound_s,
                "{dt} s, {step_m} m: {opening:?} against {opened}"
            );
            // The split reads the slow stretch's start, and the bound reaches the opening by no
            // more than a bound about one place, 2 s here, past it.
            assert!(
                (opening.time_s - slow_from).abs() < 1.0,
                "{dt} s, {step_m} m: {opening:?}"
            );
            assert!(
                opening.time_s + opening.bound_s < opened + 2.0,
                "{dt} s, {step_m} m: {opening:?} against {opened}"
            );
            // The 90% interval runs from before the split to the walk's start, the opening.
            let interval = opening.interval_s.unwrap();
            assert!(
                interval.low < opening.time_s,
                "{dt} s, {step_m} m: {opening:?}"
            );
            assert!(
                (interval.high - opened).abs() < 1.0,
                "{dt} s, {step_m} m: {opening:?} against {opened}"
            );
            // The drogue's leg ends at the split, before the slow stretch, so its rate leaves
            // that stretch out and reads faster than the leg's own, apogee to the opening: the
            // side a descent's energy errs high on, not the flattering one.
            let drogue = readings.drogue_descent.value().unwrap();
            let leg_m_s = (top - 750.0) / (opened - 26.0);
            assert!(
                drogue.rate_m_s > leg_m_s + 0.5,
                "{dt} s, {step_m} m: {drogue:?} against {leg_m_s}"
            );
        }
    }

    /// The same shape with the main low: 40 s under a drogue at 30 m/s, 8 s at 5 m/s, 5 s at
    /// 30 m/s, then the main at 5 m/s from 120 m. From the split to the ground is 310 m, 150 m of
    /// it that fast stretch, and the mean rate over it is past the main's mark. Taken as the main's
    /// rate it would bound no slowing time, and end the 90% interval 5 s before the opening. The leg
    /// from the walk's start is the main's alone, and the bound and the interval hold the opening.
    #[test]
    fn a_fast_stretch_of_the_drogue_is_not_in_the_mains_leg() {
        let (climbed, slow_from) = (26.0, 26.0 + 40.0);
        let slow_to = slow_from + 8.0;
        let opened = slow_to + 5.0;
        let top = 30.0 * 40.0 + 5.0 * 8.0 + 30.0 * 5.0 + 120.0;
        let phase = (5.0_f64 / 30.0).atanh();
        let flown = move |t: f64| {
            let h = if t <= 1.0 {
                0.0
            } else if t < climbed {
                top * (1.0 - ((climbed - t) / 25.0).powi(2))
            } else if t < slow_from {
                top - 30.0 * (t - climbed)
            } else if t < slow_to {
                120.0 + 150.0 + 40.0 - 5.0 * (t - slow_from)
            } else if t < opened {
                120.0 + 150.0 - 30.0 * (t - slow_to)
            } else {
                let turned = phase + G * (t - opened) / 5.0;
                120.0 - 25.0 / G * (turned.sinh() / phase.sinh()).ln()
            };
            h.max(0.0)
        };
        let readings = read_all(&long_log(0.05, 0.0, opened + 45.0, flown));
        let main = readings.main_descent.value().unwrap();
        let opening = main.opening.unwrap();
        assert!((opening.time_s - slow_from).abs() < 1.0, "{opening:?}");
        let past = main.rate_m_s;
        assert!(past > 5.0 + MAIN_TOLERANCE_M_S, "{main:?}");
        assert!(
            opening.time_s + opening.bound_s >= opened
                && opening.time_s + opening.bound_s < opened + 2.0,
            "{opening:?} against {opened}"
        );
        let interval = opening.interval_s.unwrap();
        assert!(
            interval.low < opening.time_s && (opened..opened + 1.0).contains(&interval.high),
            "{opening:?} against {opened}"
        );
    }

    /// #903's shape: under the open main the rocket holds its height for 2.25 s and then falls
    /// 4.5 m/s faster than the main's rate for 2.5 s, a swing past the mark 40 s after the
    /// opening. The opening stays where the drogue's leg ends, and each leg's rate in its bound.
    #[test]
    fn a_swing_under_the_main_is_not_its_opening() {
        let opened = high_opening(18.0, 750.0);
        let swing = |since: f64| {
            let t = since - 40.0;
            if t <= 0.0 {
                0.0
            } else if t < 2.25 {
                5.0 * t
            } else if t < 4.75 {
                11.25 - 4.5 * (t - 2.25)
            } else {
                0.0
            }
        };
        let end_s = opened + 750.0 / 5.0 + 20.0;
        for (dt, step_m) in [(0.05, 0.0), (0.05, 0.3048), (0.2, 0.0)] {
            let readings = read_all(&long_log(
                dt,
                step_m,
                end_s,
                high_flight(18.0, 750.0, 5.0, swing),
            ));
            let drogue = readings.drogue_descent.value().unwrap();
            let main = readings.main_descent.value().unwrap();
            let opening = main.opening.as_ref().unwrap();
            assert!(
                (opening.time_s - opened).abs() <= opening.bound_s,
                "{dt} s, {step_m} m: {opening:?} against {opened}"
            );
            assert!(
                (drogue.rate_m_s - 18.0).abs() <= drogue.bound_m_s,
                "{dt} s, {step_m} m: {drogue:?}"
            );
            assert!(
                (main.rate_m_s - 5.0).abs() <= main.bound_m_s,
                "{dt} s, {step_m} m: {main:?}"
            );
        }
    }

    /// Each leg's bound is its parts' sum over the time it takes, worked here by hand: the day's
    /// air, the sensor's gain at the leg's top, where it is largest, 3 m of noise at each of its
    /// ends, the drift between them, the log's step of a foot at each end and, from apogee, what
    /// the median takes off the peak.
    #[test]
    fn a_legs_bound_adds_up_its_parts() {
        let readings = read_all(&long_log(
            0.05,
            0.0,
            400.0,
            high_flight(25.0, 300.0, 6.0, |_| 0.0),
        ));
        // A median of seven samples 0.05 s apart, two and a half of them from its middle.
        let off_the_peak_m = 0.5 * G * 0.125 * 0.125;
        for (leg, off_m) in [
            (readings.drogue_descent.value().unwrap(), off_the_peak_m),
            (readings.main_descent.value().unwrap(), 0.0),
        ] {
            let (drop_m, span_s) = (leg.from_height_m - leg.to_height_m, leg.to_s - leg.from_s);
            let gain = 0.0025 * (leg.from_height_m / 6_341.6).exp();
            let by_hand_m =
                (15.0 / 216.65 + gain) * drop_m + 2.0 * 3.0 + 0.015 * span_s + 2.0 * 0.3048 + off_m;
            assert!(
                (leg.bound_m_s - by_hand_m / span_s).abs() < 1e-3,
                "{leg:?} against {}",
                by_hand_m / span_s
            );
        }
    }

    /// A main's opening is given above the pad, from a track that counts from sea level as from one
    /// that counts from the pad: 150 m up from a field at 1,200 m, not 1,350 m.
    #[test]
    fn a_mains_opening_is_above_a_high_pad() {
        let mut above_the_sea = log(0.05, 0.0, flight(25.0, 150.0, 6.0));
        above_the_sea.format = LogFormat::GenericTable;
        above_the_sea.channels = vec![crate::log::Channel::new(
            "track",
            crate::log::Quantity::AltitudeMsl,
            std::mem::take(&mut above_the_sea.time_s),
            std::mem::take(&mut above_the_sea.altitude_m)
                .iter()
                .map(|h| 1200.0 + h)
                .collect(),
        )];
        let readings = read_all(&above_the_sea);
        assert!((readings.pad_altitude_m.unwrap() - 1200.0).abs() < 0.1);
        let opening = readings.main_descent.value().unwrap().opening.unwrap();
        assert!((opening.height_m - 150.0).abs() < 3.0, "{opening:?}");
    }
}
