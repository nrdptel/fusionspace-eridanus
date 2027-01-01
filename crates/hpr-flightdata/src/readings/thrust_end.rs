//! The times between which a thrust may have ended, by what a coast can't write.
//!
//! After burnout an accelerometer along the axis reads `−D/m`, and at one drag coefficient the drag
//! `D` goes as the speed squared. So the reading over the speed's square, the *apparent drag*, stays
//! level in a coast. A thrust still burning holds the reading up, `(T − D)/m`, so the apparent drag
//! is short by the thrust, and rises as the thrust ends. The trace alone falls too little to show
//! that where the drag eases meanwhile, or not at all.
//!
//! **The speed** is the trace's own, less gravity, summed from the burn's rise ([`Fall::speeds`]). A part
//! that clips, a log that starts in the thrust, an offset or a lean each make that sum fall short, and
//! a speed read too low eases too fast and makes a plain coast look held up. A rocket is still
//! climbing until apogee, so the sum is lifted by what it takes to be no less than zero there.
//!
//! **What a coast can write.** Its drag coefficient isn't quite level. [`least_easing`] is the least its
//! drag is taken to ease as it slows:
//! - Slower than sound, by a drag of turbulent skin friction alone. The friction goes as the Reynolds
//!   number to the −1/5 (Prandtl's power law; H. Schlichting,
//!   *Boundary-Layer Theory*, 7th ed., ch. XXI), so its drag as the speed to the 1.8. Its correction for
//!   compressibility, `1 − 0.1 M²` (S. Niskanen, *Development of an Open Source model rocket simulation
//!   software*, 2009, eq. 3.82), brings that to 1.6 by Mach 0.95. Laminar friction eases less, as the
//!   1.5, but would have to be over four fifths of the drag to matter.
//! - Faster than sound, by a coefficient that falls as `1/M`, as the base's does (`0.25/M`, eq. 3.94
//!   there), so the drag goes as the speed. A fin's wave drag can fall faster near Mach 1. Where that
//!   makes most of a rocket's drag the bound runs on for nothing: too wide, never too narrow.
//!
//! [`steepest_easing`] is the most it is taken to: as the speed squared slower than 236 m/s, Mach 0.8 in the
//! coldest air, and faster as its fifth power, which a coefficient that doubles by Mach 1.1 doesn't reach.
//!
//! The air only thins as the rocket climbs, which eases the drag more. What a coast shows past that is a
//! drag that rose, by a brake, a gust or a tumble, which the trace can't tell from a thrust that
//! ended. So both go in the bound.
//!
//! **What this can't see.**
//! - A thrust that ends by less than twice the averaged trace's noise bound or, where the speed falls much
//!   meanwhile, by less than the part's bias.
//! - One that dies away about as slowly as the drag eases, with no end the trace shows. It may be strong.
//! - One that ends after the rocket has lost half its speed, as a weak sustaining thrust can. The bound
//!   may be seconds short of it.
//! - One that stops, and burns again for less than [`BURN_LEAST_S`]: a charge's jolt reads the same. Faster
//!   than [`DRAG_RISE_M_S`] both widen the bound; slower, neither does.
//! - A drag that rises within about 0.15 s of the thrust's end, before the trace has held level.

use std::collections::VecDeque;

use super::accelerometer::GAP_S;
use super::gaps::Gap;
use super::{BURN_LEAST_S, STANDARD_GRAVITY_MPS2};

/// The share of its speed at the fall through zero down to which a coast is searched for a thrust's
/// end: half, where the drag is a quarter. Past it, a small drag, a charge and a canopy say more than
/// a thrust would. HPR Sim's choice.
const SLOWED_SHARE: f64 = 0.5;
/// The least speed of sound of the standard atmosphere, m/s, from 11 to 20 km (*U.S. Standard
/// Atmosphere, 1976*, Table III): a rocket slower than it is subsonic at any height up to 20 km there.
const LEAST_SOUND_M_S: f64 = 295.07;
/// The least power of the speed a coast's drag goes as, slower than [`LEAST_SOUND_M_S`].
const SUBSONIC_POWER: f64 = 1.6;
/// Mach 0.8 at that speed of sound, m/s: about where a drag coefficient starts to rise toward Mach 1.
const DRAG_RISE_M_S: f64 = 0.8 * LEAST_SOUND_M_S;
/// The greatest power of the speed a coast's drag is taken to go as: 2 at a level coefficient, and under
/// 3 more for one that doubles in a straight line from Mach 0.8 to 1.1, whose steepest is 0.8/0.3 at
/// Mach 0.8. HPR Sim's choice.
const STEEPEST_POWER: i32 = 5;
/// How long the trace must hold level for the thrust to have ended before it, s: twice the average's
/// own span, which spreads a thrust cut off at once. HPR Sim's choice.
const LEVEL_S: f64 = 0.1;
/// How far a clock's float times may put a sample past the end of a span, as a share of the span.
const CLOCK_SHARE: f64 = 1e-9;

/// A trace after its thrust's fall through zero, and what it is read with.
#[derive(Debug, Clone, Copy)]
pub(super) struct Fall<'a> {
    /// The samples' times, s.
    pub time: &'a [f64],
    /// The cleaned trace, gravity in, m/s².
    pub clean: &'a [f64],
    /// Its running mean, m/s².
    pub mean: &'a [f64],
    /// How many samples either side that mean takes in.
    pub half: usize,
    /// The median time between the climb's samples, s.
    pub interval_s: f64,
    /// The noise bound on one averaged sample, m/s².
    pub noise: f64,
    /// How far the part may read from the truth all along, m/s².
    pub bias: f64,
    /// Where the burn rises.
    pub rise: usize,
    /// Where the averaged trace falls through zero.
    pub crossing: usize,
    /// The first sample by the least that follows.
    pub first: usize,
    /// The last sample before apogee.
    pub end: usize,
    /// Apogee's time, s.
    pub apogee_s: f64,
}

/// The least a coast's drag eases with its speed: at a speed `v_m_s`, the drag's least-easing law, to a
/// factor. The ratio of two is the most a coast at the lower speed can still drag.
fn least_easing(v_m_s: f64) -> f64 {
    let slower = v_m_s.clamp(0.0, LEAST_SOUND_M_S).powf(SUBSONIC_POWER);
    slower * (v_m_s / LEAST_SOUND_M_S).max(1.0)
}

/// The most a coast's drag eases with its speed, to a factor: at a speed `v_m_s`, the square, and from
/// [`DRAG_RISE_M_S`] up [`STEEPEST_POWER`]. The ratio of two is the least a coast at the lower speed
/// still drags.
fn steepest_easing(v_m_s: f64) -> f64 {
    v_m_s.clamp(0.0, DRAG_RISE_M_S).powi(2) * (v_m_s / DRAG_RISE_M_S).max(1.0).powi(STEEPEST_POWER)
}

/// The greatest of `values` over each sample's window, from the first `from` says to the last `to`
/// does, both rising with the sample.
fn greatest(
    values: &[f64],
    from: impl Fn(usize) -> usize,
    to: impl Fn(usize) -> usize,
) -> Vec<f64> {
    let mut window: VecDeque<usize> = VecDeque::new();
    let mut next = 0;
    (0..values.len())
        .map(|k| {
            while next <= to(k).min(values.len() - 1) {
                while window
                    .back()
                    .is_some_and(|&last| values[last] <= values[next])
                {
                    window.pop_back();
                }
                window.push_back(next);
                next += 1;
            }
            while window.front().is_some_and(|&first| first < from(k)) {
                window.pop_front();
            }
            window
                .front()
                .map_or(f64::NEG_INFINITY, |&first| values[first])
        })
        .collect()
}

/// The last sample of `time` within `span_s` after sample `k`, or the next one where none is.
fn within(time: &[f64], k: usize, span_s: f64) -> usize {
    let until = time[k] + span_s * (1.0 + CLOCK_SHARE);
    time.partition_point(|t| *t <= until)
        .saturating_sub(1)
        .max(k + 1)
}

impl Fall<'_> {
    /// The speed at each sample from the burn's rise to `end`, m/s: the trace less gravity, summed by the
    /// trapezoid rule, as a rocket flying straight up gains it, and lifted by what it takes for the rocket
    /// to be still climbing at apogee, after a free fall from the last sample.
    fn speeds(&self) -> Vec<f64> {
        let mut speed = 0.0;
        let mut speeds = vec![0.0];
        for k in self.rise + 1..=self.end {
            let mean = 0.5 * (self.clean[k] + self.clean[k - 1]) - STANDARD_GRAVITY_MPS2;
            speed += mean * (self.time[k] - self.time[k - 1]);
            speeds.push(speed);
        }
        let left_s = (self.apogee_s - self.time[self.end]).max(0.0);
        let short = (STANDARD_GRAVITY_MPS2 * left_s - speed).max(0.0);
        speeds.iter_mut().for_each(|speed| *speed += short);
        speeds
    }

    /// The first sample from the fall through zero by which the thrust may have ended: the averaged
    /// trace doesn't fall by twice its noise over the next [`LEVEL_S`], as it does while a thrust
    /// falls. No later than the first sample by the least. A drag that rises before the trace has
    /// climbed puts that least after burnout.
    pub fn earliest(&self) -> usize {
        let time = &self.time[self.crossing..=self.end];
        let drag: Vec<f64> = self.mean[self.crossing..=self.end]
            .iter()
            .map(|reading| -reading)
            .collect();
        let most = greatest(&drag, |k| k + 1, |k| within(time, k, LEVEL_S));
        (0..self.first - self.crossing)
            .find(|&k| most[k] <= drag[k] + 2.0 * self.noise)
            .map_or(self.first, |k| self.crossing + k)
    }

    /// The last sample by which the thrust may have ended, if it is one a coast from there on can't
    /// write; `Ok(None)` where a coast wrote it all. An error where the trace gains no speed, or its
    /// samples end while the rocket is fast and still climbing, as a thrust may end after them.
    ///
    /// The trace may still hold a thrust at sample `k` where both hold:
    /// - a later sample reads more drag than a coast from `k` can ([`least_easing`]), by twice the noise
    ///   and with the part's bias either way;
    /// - one within [`BURN_LEAST_S`] reads more drag for its speed ([`steepest_easing`]), by twice the
    ///   noise, than any within [`BURN_LEAST_S`] before `k`. A jolt forward, a charge's or a stage's, lifts the trace and
    ///   lets it back to the coast it left, and a burn is told from a shock by the same time.
    ///
    /// The thrust may have ended as late as the first sample that shows the last such `k`, or the end
    /// of a gap in the samples `holes` that may hide its end ([`Fall::may_hide`]). An average that takes
    /// in samples from both sides of a gap is neither side's, so none is compared.
    pub fn latest(&self, holes: &[Gap]) -> Result<Option<usize>, String> {
        let speeds = self.speeds();
        let speed = |k: usize| speeds[k - self.rise];
        let start = speed(self.crossing);
        if start <= 0.0 {
            return Err(format!(
                "the accelerometer's thrust, from {:.2} s, leaves the rocket no faster by {:.2} s, where \
                 it reads zero. So its coast can't be told from a thrust",
                self.time[self.rise], self.time[self.crossing]
            ));
        }
        let slowed = (self.crossing..=self.end).find(|&k| speed(k) < SLOWED_SHARE * start);
        let stops_s = self.time[self.end];
        if slowed.is_none()
            && self.end + 1 == self.time.len()
            && self.apogee_s - stops_s > GAP_S.max(2.0 * self.interval_s)
        {
            return Err(format!(
                "the accelerometer's samples end at {stops_s:.2} s, {:.2} s before apogee, with the \
                 rocket at over half the speed it had as its thrust fell through zero. A thrust may end \
                 after them",
                self.apogee_s - stops_s
            ));
        }
        let stop = slowed.unwrap_or(self.end);
        let time = &self.time[self.crossing..=stop];
        let mut mixed = vec![false; time.len()];
        for gap in holes {
            let from = (gap.after.saturating_sub(self.half)).max(self.crossing);
            for k in from..=(gap.before + self.half).min(stop) {
                mixed[k - self.crossing] = true;
            }
        }
        // The drag read, less what is taken off it, over a law of the speed, or `unread` where the average
        // is mixed.
        let drag = |off: f64, law: fn(f64) -> f64, unread: f64| -> Vec<f64> {
            (self.crossing..=stop)
                .map(|k| {
                    if mixed[k - self.crossing] {
                        unread
                    } else {
                        (-self.mean[k] - off) / law(speed(k)).max(f64::MIN_POSITIVE)
                    }
                })
                .collect()
        };
        let noise = 2.0 * self.noise;
        let held = drag(self.bias, least_easing, f64::INFINITY);
        let shown = drag(self.bias + noise, least_easing, f64::NEG_INFINITY);
        let span = BURN_LEAST_S * (1.0 + CLOCK_SHARE);
        let before = greatest(
            &drag(0.0, steepest_easing, f64::NEG_INFINITY),
            |k| time.partition_point(|t| *t < time[k] - span),
            |k| k,
        );
        let after = greatest(
            &drag(noise, steepest_easing, f64::NEG_INFINITY),
            |k| k + 1,
            |k| within(time, k, BURN_LEAST_S),
        );
        // Back from the end, the most drag still to come by the least easing: the last sample short of it
        // is the last that may hold a thrust.
        let mut to_come = f64::NEG_INFINITY;
        let mut fallen = None;
        for k in (0..time.len()).rev() {
            if held[k] < to_come && before[k] < after[k] {
                fallen = (k + 1..time.len()).find(|&j| shown[j] > held[k]);
                break;
            }
            to_come = to_come.max(shown[k]);
        }
        let hidden = holes
            .iter()
            .filter(|gap| (self.crossing..=stop).contains(&gap.before) && self.may_hide(gap, speed))
            .map(|gap| gap.after + self.half)
            .next_back();
        Ok(fallen.map(|k| self.crossing + k).max(hidden))
    }

    /// Whether a thrust of over four times the noise could have ended in `gap` unseen, by averages that
    /// don't reach across it. The thrust before the gap is the reading there and the drag, which is no
    /// more than the drag after the gap grown back by [`STEEPEST_POWER`]. Each reading may be off by the
    /// noise, and both by the part's bias. A gap that runs past apogee hides whatever it likes.
    fn may_hide(&self, gap: &Gap, speed: impl Fn(usize) -> f64) -> bool {
        let before = gap.before.saturating_sub(self.half).max(self.crossing);
        let after = gap.after + self.half;
        if after > self.end || speed(after) <= 0.0 {
            return true;
        }
        let ratio = (speed(before) / speed(after)).powi(STEEPEST_POWER);
        let thrust = self.mean[before] - self.mean[after] * ratio;
        !ratio.is_finite()
            || thrust + self.bias * (ratio - 1.0) + self.noise * (ratio + 1.0) > 4.0 * self.noise
    }
}

#[cfg(test)]
mod tests {
    use super::super::accelerometer::tests::log_of;
    use super::super::{ACCEL_BIAS_M_S2, ACCEL_NOISE_SIGMAS, Burnout, Method, interval, read};
    use super::*;
    use crate::log::LogFormat;

    const G: f64 = STANDARD_GRAVITY_MPS2;
    /// The pad's time before each flight, s.
    const PAD_S: f64 = 3.0;

    /// An invented motor, its thrust over the rocket's mass, m/s²: level for `burn_s`, down in 0.05 s
    /// to a hold, and from it to nothing in `ends_in_s`.
    #[derive(Debug, Clone, Copy)]
    struct Motor {
        level: f64,
        burn_s: f64,
        hold: f64,
        hold_s: f64,
        ends_in_s: f64,
    }

    /// The motor with no hold.
    const PLAIN: Motor = Motor {
        level: 80.0,
        burn_s: 2.5,
        hold: 0.0,
        hold_s: 0.0,
        ends_in_s: 0.0,
    };

    impl Motor {
        /// When it ends, s from ignition.
        fn ends_s(self) -> f64 {
            self.burn_s + 0.05 + self.hold_s + self.ends_in_s
        }

        fn thrust(self, t: f64) -> f64 {
            let held = t - self.burn_s - 0.05;
            if t < self.burn_s {
                self.level
            } else if held < 0.0 {
                self.hold - (self.level - self.hold) * held / 0.05
            } else if held < self.hold_s {
                self.hold
            } else if held < self.hold_s + self.ends_in_s {
                self.hold * (1.0 - (held - self.hold_s) / self.ends_in_s)
            } else {
                0.0
            }
        }
    }

    /// A flight straight up at one mass, `v' = T − g − k v²`, in steps of 1 ms: each step's trace,
    /// `T − k v²`, and height, to the top.
    struct Flown {
        trace: Vec<f64>,
        height_m: Vec<f64>,
    }

    /// The flight of `motor` with `drag` the `k` at a time and a speed, per meter.
    fn fly(motor: Motor, drag: impl Fn(f64, f64) -> f64) -> Flown {
        let step = 0.001;
        let (mut t, mut v, mut h) = (0.0, 0.0, 0.0);
        let (mut trace, mut height_m) = (Vec::new(), Vec::new());
        while trace.is_empty() || v > 0.0 {
            let force = |t: f64, v: f64| motor.thrust(t) - drag(t, v) * v * v;
            trace.push(force(t, v));
            height_m.push(h);
            let middle = v + 0.5 * step * (force(t, v) - G);
            let next = v + step * (force(t + 0.5 * step, middle) - G);
            h += 0.5 * step * (v + next);
            v = next;
            t += step;
        }
        Flown { trace, height_m }
    }

    impl Flown {
        fn top_s(&self) -> f64 {
            PAD_S + at(self.trace.len() - 1)
        }

        /// What is read of burnout off an accelerometer sampling this flight at `clock`, with uniform noise
        /// `jitter_m_s2` wide, and its heights every 0.05 s.
        fn read(&self, clock: &[f64], jitter_m_s2: f64) -> Burnout {
            self.read_by(clock, jitter_m_s2, |value| value, 0.0)
        }

        /// The same off a part that writes `part` of each reading, by a log that starts at `from_s`. One that
        /// starts in the climb takes its zero there, and is by a logger that takes gravity out: a log that
        /// starts in the thrust says which way up its part reads only so.
        fn read_by(
            &self,
            clock: &[f64],
            jitter_m_s2: f64,
            part: impl Fn(f64) -> f64,
            from_s: f64,
        ) -> Burnout {
            let on_pad = |t: f64| t < PAD_S || t >= self.top_s();
            let climbing = from_s > PAD_S;
            let (zero_m, out_m_s2) = if climbing {
                (between(&self.height_m, from_s), G)
            } else {
                (0.0, 0.0)
            };
            let values = clock
                .iter()
                .enumerate()
                .map(|(k, &t)| {
                    let held = if on_pad(t) {
                        G
                    } else {
                        between(&self.trace, t)
                    };
                    part(held + jitter(k, jitter_m_s2)) - out_m_s2
                })
                .collect();
            let heights: Vec<f64> = (0..)
                .map(|k| f64::from(k) * 0.05)
                .skip_while(|t| *t < from_s)
                .take_while(|t| *t < self.top_s() + 20.0)
                .collect();
            let top_m = self.height_m.last().copied().unwrap_or(0.0);
            let height_m = heights
                .iter()
                .map(|&t| match t {
                    t if t < PAD_S => 0.0,
                    t if t < self.top_s() => between(&self.height_m, t) - zero_m,
                    t => (top_m - zero_m - 15.0 * (t - self.top_s())).max(0.0),
                })
                .collect();
            let mut log = log_of((heights, height_m), (clock.to_vec(), values));
            if climbing {
                log.format = LogFormat::Marsa;
                log.channels[0].column = "acceleration".to_owned();
            }
            let read = read(&log).burnout;
            *read.value().unwrap_or_else(|| panic!("{read:?}"))
        }
    }

    /// A drag coefficient that doubles in a straight line from Mach 0.8 to 1.1 and falls as `1/M` past it, on a
    /// rocket whose `k` is `slow` below that.
    fn peaked(slow: f64) -> impl Fn(f64, f64) -> f64 {
        move |_, v| {
            let mach = v / 340.0;
            slow * match mach {
                m if m <= 0.8 => 1.0,
                m if m <= 1.1 => 1.0 + (m - 0.8) / 0.3,
                m => 2.0 * 1.1 / m,
            }
        }
    }

    /// The time of a flight's step, s.
    fn at(step: usize) -> f64 {
        #[expect(
            clippy::cast_precision_loss,
            reason = "a count of steps converts exactly"
        )]
        let steps = step as f64;
        steps * 0.001
    }

    /// `values`, one a step, at `t` on the log's clock.
    fn between(values: &[f64], t: f64) -> f64 {
        let steps = (t - PAD_S) / 0.001;
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a time after the pad's, in steps"
        )]
        let k = (steps.max(0.0) as usize).min(values.len() - 1);
        let next = values[(k + 1).min(values.len() - 1)];
        values[k] + (next - values[k]) * (steps - at(k) * 1000.0)
    }

    /// Uniform noise in ±`amplitude`/2, the same on every run: σ is `amplitude`/√12.
    fn jitter(k: usize, amplitude: f64) -> f64 {
        #[expect(
            clippy::cast_precision_loss,
            reason = "a sample's index converts exactly"
        )]
        let x = (k as f64 * 12.9898).sin() * 43_758.545_3;
        amplitude * (x - x.floor() - 0.5)
    }

    /// Samples every `before_s` to about `change_s`, then every `after_s`, to 30 s.
    fn clock(before_s: f64, after_s: f64, change_s: f64) -> Vec<f64> {
        let mut time: Vec<f64> = (0..)
            .map(|k| f64::from(k) * before_s)
            .take_while(|t| *t <= change_s + 1e-9)
            .collect();
        let from = time.last().copied().unwrap_or(0.0);
        time.extend(
            (1..)
                .map(|k| from + f64::from(k) * after_s)
                .take_while(|t| *t <= 30.0),
        );
        time
    }

    /// Samples every `step_s`, but none between the two times of `lost`, s.
    fn even(step_s: f64, lost: Option<(f64, f64)>) -> Vec<f64> {
        let mut time = clock(step_s, step_s, 0.0);
        if let Some((from_s, to_s)) = lost {
            time.retain(|t| *t <= from_s || *t >= to_s);
        }
        time
    }

    /// Whether burnout, truly at `ends_s`, lies within its bound, or no sooner than a floor's.
    fn holds(burnout: &Burnout, ends_s: f64) -> bool {
        if burnout.is_floor {
            ends_s >= burnout.time_s - burnout.bound_s
        } else {
            (burnout.time_s - ends_s).abs() <= burnout.bound_s + 1e-9
        }
    }

    /// The bound on a plain burn's burnout, s: about one least alone.
    fn alone(burnout: &Burnout, step_s: f64) -> bool {
        burnout.bound_s < 0.06 + 4.0 * step_s
    }

    /// The five kinds of trace that put burnout outside the bound of release 0.2.2, which was about the
    /// first least alone: each now lies within it. The reading is still by the first least, as far off as it was.
    #[test]
    fn each_known_kind_of_trace_holds_burnout() {
        let steady = |k: f64| move |_: f64, _: f64| k;
        let hold = |hold, hold_s, ends_in_s| Motor {
            hold,
            hold_s,
            ends_in_s,
            ..PLAIN
        };
        // A hold at 4% of the thrust that falls by less than the drag, 31 m/s², has eased.
        let tail = hold(3.2, 0.2, 0.08);
        // A hold just under a drag of 18 m/s², whose least is shallow.
        let shallow = hold(16.0, 0.2, 0.05);
        // A hold whose fall is lost with 0.6 s of samples.
        let lost = hold(10.0, 0.3, 0.05);
        let cases = [
            ("a slow tail", tail, 0.01, None, 0.28),
            ("a shallow least", shallow, 0.01, None, 0.25),
            (
                "a fall lost in a gap",
                lost,
                0.01,
                Some((PAD_S + 2.75, PAD_S + 3.35)),
                0.35,
            ),
        ];
        for (kind, motor, step_s, gap, early_s) in cases {
            let k = if kind == "a slow tail" {
                0.0015
            } else {
                0.0007
            };
            let burnout = fly(motor, steady(k)).read(&even(step_s, gap), 0.02);
            let ends_s = PAD_S + motor.ends_s();
            assert_eq!(
                burnout.method,
                Method::LeastAfterThrust,
                "{kind}: {burnout:?}"
            );
            assert!(
                (ends_s - burnout.time_s - early_s).abs() < 0.03,
                "{kind}: {burnout:?}"
            );
            assert!(
                holds(&burnout, ends_s),
                "{kind}: {burnout:?}, true {ends_s}"
            );
            // It runs no further than the first averages past the fall, or past the gap.
            let seen_s = gap.map_or(ends_s, |(_, to_s)| to_s) + 0.1;
            assert!(
                burnout.time_s + burnout.bound_s < seen_s,
                "{kind}: {burnout:?}"
            );
            // The 90% interval holds it too, and runs to the bound's late end.
            let stated = burnout.interval_s.unwrap();
            assert!(
                (stated.low..=stated.high).contains(&ends_s),
                "{kind}: {burnout:?}"
            );
            assert!(
                (stated.high - burnout.time_s - burnout.bound_s).abs() < 1e-9,
                "{kind}"
            );
        }
        // Brakes that open 1 s after burnout, before a noisy trace has climbed: read late.
        let ends_s = PLAIN.ends_s();
        let braked = fly(PLAIN, |t, _| {
            if (ends_s + 1.0..ends_s + 2.0).contains(&t) {
                0.000_54
            } else {
                0.0003
            }
        });
        let burnout = braked.read(&even(0.01, None), 1.2);
        assert_eq!(burnout.method, Method::LeastAfterThrust, "{burnout:?}");
        assert!(burnout.time_s - PAD_S - ends_s > 0.9, "{burnout:?}");
        assert!(holds(&burnout, PAD_S + ends_s), "{burnout:?}");
        let stated = burnout.interval_s.unwrap();
        assert!(
            (stated.low..=stated.high).contains(&(PAD_S + ends_s)),
            "{burnout:?}"
        );
        // A clock that goes from 100 samples a second to 500 in the 0.1 s after burnout: read late.
        let plain = fly(PLAIN, steady(0.0007));
        let burnout = plain.read(&clock(0.01, 0.002, PAD_S + ends_s + 0.1), 0.02);
        assert_eq!(burnout.method, Method::LeastAfterThrust, "{burnout:?}");
        assert!(burnout.time_s - PAD_S - ends_s > 0.06, "{burnout:?}");
        assert!(holds(&burnout, PAD_S + ends_s), "{burnout:?}");
        assert!(
            burnout.interval_s.unwrap().low <= PAD_S + ends_s,
            "{burnout:?}"
        );
    }

    /// A plain burn's bound stays about its one least, whether the drag coefficient is level, rises as the
    /// speed falls as fast as friction alone's does, or peaks past Mach 1. So does one with a charge's jolt
    /// forward in its coast, over 0.2 s, which lets the trace back to the coast it left.
    #[test]
    fn a_plain_coast_leaves_the_bound_alone() {
        let fast = Motor {
            level: 230.0,
            ..PLAIN
        };
        // Slower than sound all along, a drag that goes as the speed to the 1.6: 19 m/s² at burnout.
        let slowest = |_: f64, v: f64| 0.006 * v.max(1.0).powf(-0.4);
        for step_s in [0.002, 0.01, 0.02] {
            let read = |flown: &Flown| flown.read(&even(step_s, None), 0.02);
            for (name, burnout) in [
                ("level", read(&fly(PLAIN, |_, _| 0.0007))),
                ("least easing", read(&fly(PLAIN, slowest))),
                ("peaked", read(&fly(fast, peaked(0.0003)))),
            ] {
                assert!(
                    alone(&burnout, step_s),
                    "{name}, every {step_s} s: {burnout:?}"
                );
                assert!(
                    holds(&burnout, PAD_S + PLAIN.ends_s()),
                    "{name}: {burnout:?}"
                );
                let own = interval::BURNOUT_SHARES.interval(burnout.time_s, burnout.bound_s);
                assert_eq!(burnout.interval_s, own, "{name}");
            }
            // Brakes 3 s after burnout, once the rocket has lost half its speed.
            let braked = fly(PLAIN, |t, _| {
                if (5.6..6.6).contains(&t) {
                    0.0045
                } else {
                    0.0015
                }
            });
            let burnout = read(&braked);
            assert!(
                alone(&burnout, step_s),
                "late brakes, every {step_s} s: {burnout:?}"
            );
            // 1.5 g forward, from 1 s after burnout.
            let mut jolted = fly(PLAIN, |_, _| 0.0007);
            for value in &mut jolted.trace[3550..3750] {
                *value += 1.5 * G;
            }
            let burnout = read(&jolted);
            assert!(
                alone(&burnout, step_s),
                "jolted, every {step_s} s: {burnout:?}"
            );
        }
    }

    /// The sweep: holds of 10% to 90% of the drag, 0.1 to 0.8 s long, that end at once or slowly, whole or with
    /// their last fall in a gap; and brakes, from 0.2 to 2 s after burnout. At two drags, two noises and two
    /// rates, burnout lies within its bound on every one, even the holds too weak to be promised, whose thrust is
    /// under four times the averaged trace's noise bound or under the part's bias.
    #[test]
    fn a_sweep_of_holds_gaps_and_brakes_holds_burnout() {
        let (mut read, mut unseen) = (0, 0);
        for k in [0.0003, 0.0015] {
            let speed = fly(PLAIN, |_, _| k).trace;
            let drag = -speed[2551];
            for step_s in [0.01, 0.02] {
                for noise in [0.02, 1.0] {
                    let mut check = |flown: &Flown,
                                     clock: &[f64],
                                     ends_s: f64,
                                     hold: f64,
                                     what: &str| {
                        let burnout = flown.read(clock, noise);
                        read += 1;
                        let ends_s = PAD_S + ends_s;
                        let averaged = 2.0 * (0.025_f64 / step_s * (1.0 + 1e-9)).round() + 1.0;
                        let bound = ACCEL_NOISE_SIGMAS * noise / 12.0_f64.sqrt() / averaged.sqrt();
                        if hold > 0.0 && hold < (4.0 * bound).max(ACCEL_BIAS_M_S2) {
                            unseen += usize::from(!holds(&burnout, ends_s));
                        } else {
                            assert!(
                                holds(&burnout, ends_s),
                                "{what}, drag {k}, every {step_s} s, noise {noise}: {burnout:?}, true {ends_s}"
                            );
                        }
                    };
                    for share in [0.1, 0.3, 0.6, 0.9] {
                        for hold_s in [0.1, 0.3, 0.8] {
                            for ends_in_s in [0.03, 0.15] {
                                let hold = share * drag;
                                let motor = Motor {
                                    hold,
                                    hold_s,
                                    ends_in_s,
                                    ..PLAIN
                                };
                                let flown = fly(motor, |_, _| k);
                                let ends_s = motor.ends_s();
                                let what = format!(
                                    "{share} of the drag for {hold_s} s, over {ends_in_s} s"
                                );
                                check(&flown, &even(step_s, None), ends_s, hold, &what);
                                if hold_s > 0.2 {
                                    let from_s = PAD_S + 2.65;
                                    for long_s in [0.8, 1.2] {
                                        let lost = even(step_s, Some((from_s, from_s + long_s)));
                                        check(
                                            &flown,
                                            &lost,
                                            ends_s,
                                            hold,
                                            &format!("{what}, lost {long_s} s"),
                                        );
                                    }
                                }
                            }
                        }
                    }
                    for times in [1.3, 1.8, 3.0] {
                        for after_s in [0.2, 1.0, 2.0] {
                            let from_s = PLAIN.ends_s() + after_s;
                            let flown = fly(PLAIN, |t, _| {
                                if (from_s..from_s + 1.0).contains(&t) {
                                    times * k
                                } else {
                                    k
                                }
                            });
                            let what = format!("{times} times the drag from {after_s} s after");
                            check(&flown, &even(step_s, None), PLAIN.ends_s(), 0.0, &what);
                        }
                    }
                }
            }
        }
        // Nor does one of those lie outside.
        assert_eq!((read, unseen), (520, 0));
    }

    /// A thrust that leaves the rocket no faster than it found it shows no coast to read.
    #[test]
    fn a_trace_that_gains_no_speed_is_refused() {
        let time: Vec<f64> = (0..100).map(|k| f64::from(k) * 0.01).collect();
        let trace: Vec<f64> = (0..100)
            .map(|k| match k {
                10 => 20.0,
                0..=20 => -5.0,
                _ => 30.0,
            })
            .collect();
        let fall = Fall {
            time: &time,
            clean: &trace,
            mean: &trace,
            half: 3,
            interval_s: 0.01,
            noise: 0.1,
            bias: 0.0,
            rise: 10,
            crossing: 20,
            first: 20,
            end: 99,
            apogee_s: 1.0,
        };
        assert!(fall.latest(&[]).unwrap_err().contains("no faster"));
        assert_eq!(fall.earliest(), 20);
    }

    /// A speed read too low makes a plain coast look held up. A part that clips at 16 g, one that reads
    /// 0.1 g or more off all along, and a log that starts 0.5 s into the thrust each do so, and each
    /// leaves the bound about the one least.
    #[test]
    fn a_speed_read_low_leaves_a_plain_coast_alone() {
        let steady = |_: f64, _: f64| 0.0007;
        let every = even(0.01, None);
        let plain = fly(PLAIN, steady);
        let peaked = Motor {
            level: 250.0,
            burn_s: 0.6,
            hold: 120.0,
            hold_s: 1.35,
            ends_in_s: 0.05,
        };
        let slippery = fly(PLAIN, |_, _| 0.0003);
        let clip = |value: f64| value.min(16.0 * G);
        let late: Vec<f64> = every.iter().copied().filter(|t| *t >= 3.5).collect();
        for (name, motor, burnout) in [
            (
                "clipped",
                peaked,
                fly(peaked, steady).read_by(&every, 0.02, clip, 0.0),
            ),
            (
                "low",
                PLAIN,
                plain.read_by(&every, 0.02, |value| value - 0.1 * G, 0.0),
            ),
            (
                "low, with little drag",
                PLAIN,
                slippery.read_by(&every, 0.02, |value| value - 0.15 * G, 0.0),
            ),
            (
                "high",
                PLAIN,
                plain.read_by(&every, 0.02, |value| value + 0.1 * G, 0.0),
            ),
            (
                "from 0.5 s",
                PLAIN,
                plain.read_by(&late, 0.02, |value| value, 3.5),
            ),
        ] {
            assert_eq!(
                burnout.method,
                Method::LeastAfterThrust,
                "{name}: {burnout:?}"
            );
            assert!(alone(&burnout, 0.01), "{name}: {burnout:?}");
            assert!(
                holds(&burnout, PAD_S + motor.ends_s()),
                "{name}: {burnout:?}"
            );
        }
    }

    /// A hold in a log that starts late in the thrust, and holds of 0.7 to 1.5 m/s², from 1.4 times the part's
    /// bias, or for 1.5 s, on a rocket with a lot of drag: the reading is early by the hold, within its bound.
    #[test]
    fn a_hold_is_seen_with_the_thrust_cut_short_or_a_lot_of_drag() {
        for (hold, hold_s, ends_in_s, k, from_s) in [
            (10.0, 1.5, 0.05, 0.0007, 5.0),
            (10.0, 0.6, 0.05, 0.0007, 4.8),
            (0.7, 0.8, 0.3, 0.0015, 0.0),
            (1.0, 0.4, 0.05, 0.002, 0.0),
            (1.5, 0.4, 0.05, 0.003, 0.0),
            (1.25, 0.8, 0.05, 0.003, 0.0),
            // One that outlasts a third of the speed.
            (3.0, 1.5, 0.05, 0.0015, 0.0),
        ] {
            let motor = Motor {
                hold,
                hold_s,
                ends_in_s,
                ..PLAIN
            };
            let mut every = even(0.01, None);
            every.retain(|t| *t >= from_s);
            let burnout = fly(motor, |_, _| k).read_by(&every, 0.02, |value| value, from_s);
            let ends_s = PAD_S + motor.ends_s();
            assert_eq!(burnout.method, Method::LeastAfterThrust, "{burnout:?}");
            assert!(ends_s - burnout.time_s > 0.8 * hold_s, "{burnout:?}");
            assert!(
                holds(&burnout, ends_s),
                "{hold} for {hold_s} s, drag {k}, from {from_s} s: {burnout:?}, true {ends_s}"
            );
        }
    }

    /// Lost samples. On a fast coast they may hide the end of a thrust the drag's own easing would cover, so
    /// the bound runs to their end. On a trace too loud to show such a thrust anyway they widen nothing.
    #[test]
    fn a_gap_widens_burnout_only_where_it_may_hide_a_thrust() {
        let fast = |hold, hold_s| Motor {
            level: 200.0,
            burn_s: 3.0,
            hold,
            hold_s,
            ends_in_s: 0.03,
        };
        for (motor, k, lost) in [
            (fast(17.9, 0.3), 0.0007, (6.3, 6.9)),
            (fast(7.24, 0.3), 0.0003, (6.3, 7.5)),
        ] {
            let burnout = fly(motor, |_, _| k).read(&even(0.01, Some(lost)), 1.0);
            assert_eq!(burnout.method, Method::LeastAfterThrust, "{burnout:?}");
            assert!(holds(&burnout, PAD_S + motor.ends_s()), "{burnout:?}");
            assert!(
                burnout.time_s + burnout.bound_s > lost.1 - 1e-9,
                "{burnout:?}"
            );
        }
        // One whose drag coefficient falls to half as it slows through Mach 1, and one where averages that
        // reach across the gap would hide the hold after it.
        let near_mach_1 = Motor {
            level: 170.0,
            hold: 2.5,
            hold_s: 0.35,
            ends_in_s: 0.03,
            ..PLAIN
        };
        let long = Motor {
            hold: 2.0,
            hold_s: 0.8,
            ends_in_s: 0.05,
            ..PLAIN
        };
        for (flown, ends_s, lost) in [
            (
                fly(near_mach_1, peaked(0.0005)),
                near_mach_1.ends_s(),
                (5.8, 6.4),
            ),
            (fly(long, |_, _| 0.0015), long.ends_s(), (5.7, 6.1)),
        ] {
            let burnout = flown.read(&even(0.01, Some(lost)), 0.02);
            assert_eq!(burnout.method, Method::LeastAfterThrust, "{burnout:?}");
            assert!(
                holds(&burnout, PAD_S + ends_s),
                "{burnout:?}, true {ends_s} s in"
            );
        }
        let plain = fly(PLAIN, |_, _| 0.0007);
        let own = |burnout: &Burnout| {
            interval::BURNOUT_SHARES.interval(burnout.time_s, burnout.bound_s) == burnout.interval_s
        };
        for (jitter_m_s2, widens) in [(0.02, true), (3.5, false)] {
            let whole = plain.read(&even(0.01, None), jitter_m_s2);
            let burnout = plain.read(&even(0.01, Some((7.0, 7.15))), jitter_m_s2);
            assert_eq!(burnout.method, Method::LeastAfterThrust, "{burnout:?}");
            assert!(own(&whole), "{whole:?}");
            assert_eq!(own(&burnout), !widens, "{jitter_m_s2}: {burnout:?}");
        }
    }

    /// Samples that end while the rocket is fast, or that stop from there to past its top, may have lost a
    /// thrust's end. The accelerometer gives no burnout, and the top speed's floor stands in.
    #[test]
    fn a_trace_that_stops_in_a_fast_coast_gives_no_burnout() {
        let motor = Motor {
            hold: 18.9,
            hold_s: 0.8,
            ends_in_s: 0.05,
            ..PLAIN
        };
        let flown = fly(motor, |_, _| 0.0015);
        let every = even(0.01, None);
        let ends: Vec<f64> = every.iter().copied().filter(|t| *t <= 6.2).collect();
        let resumes = even(0.01, Some((6.2, flown.top_s() + 2.0)));
        for clock in [&ends, &resumes] {
            let burnout = flown.read(clock, 0.35);
            assert_eq!(burnout.method, Method::SpeedPeak, "{burnout:?}");
            assert!(holds(&burnout, PAD_S + motor.ends_s()), "{burnout:?}");
        }
        // Whole, the same thrust gives one that holds it.
        let burnout = flown.read(&every, 0.35);
        assert_eq!(burnout.method, Method::LeastAfterThrust, "{burnout:?}");
        assert!(holds(&burnout, PAD_S + motor.ends_s()), "{burnout:?}");
    }

    /// Holds near Mach 1, of 10% to 70% of a drag whose coefficient falls to half as the rocket slows: the
    /// trace climbs through many of their ends, and each lies within the bound.
    #[test]
    fn a_hold_near_mach_1_is_within_the_bound() {
        let mut read = 0;
        for slow in [0.0004, 0.0008] {
            for level in [170.0, 230.0] {
                let plain = Motor { level, ..PLAIN };
                let drag = -fly(plain, peaked(slow)).trace[2551];
                for share in [0.1, 0.2, 0.4, 0.7] {
                    for hold_s in [0.3, 0.8] {
                        for ends_in_s in [0.03, 0.15] {
                            let motor = Motor {
                                hold: share * drag,
                                hold_s,
                                ends_in_s,
                                ..plain
                            };
                            let burnout = fly(motor, peaked(slow)).read(&even(0.01, None), 0.02);
                            let ends_s = PAD_S + motor.ends_s();
                            read += 1;
                            assert!(
                                holds(&burnout, ends_s),
                                "{motor:?}, drag {slow}: {burnout:?}, true {ends_s}"
                            );
                        }
                    }
                }
            }
        }
        assert_eq!(read, 64);
    }

    /// What the module says it can't see, as it is. A thrust that stops for 0.15 s and burns again for 0.3 s
    /// lies outside the bound, as it reads as a charge's jolt does. So does a weak one that sustains until the
    /// rocket has lost half its speed.
    #[test]
    fn a_thrust_the_module_says_it_cant_see_is_outside() {
        let sustains = Motor {
            hold: 4.0,
            hold_s: 5.0,
            ends_in_s: 0.3,
            ..PLAIN
        };
        let burnout = fly(sustains, |_, _| 0.0015).read(&even(0.01, None), 0.02);
        assert!(
            burnout.time_s + burnout.bound_s < PAD_S + sustains.ends_s() - 4.0,
            "{burnout:?}"
        );
        let mut flown = fly(PLAIN, |_, _| 0.0007);
        let ends = 2700..3000;
        for value in &mut flown.trace[ends.clone()] {
            *value += 10.0;
        }
        let burnout = flown.read(&even(0.01, None), 0.02);
        assert!(alone(&burnout, 0.01), "{burnout:?}");
        assert!(!holds(&burnout, PAD_S + at(ends.end)), "{burnout:?}");
    }

    /// The two easings' powers each side of the speeds they change at: 1.6 then 1 about 295.07 m/s, and
    /// 2 then 5 about 236.06 m/s.
    #[test]
    fn each_easing_follows_its_power_on_both_sides() {
        let ratio = |law: fn(f64) -> f64, fast: f64, slow: f64| law(fast) / law(slow);
        for (got, power, over) in [
            (ratio(least_easing, 295.07, 147.535), 1.6, 2.0_f64),
            (ratio(least_easing, 590.14, 295.07), 1.0, 2.0),
            (ratio(steepest_easing, 236.056, 118.028), 2.0, 2.0),
            (ratio(steepest_easing, 472.112, 236.056), 5.0, 2.0),
        ] {
            let expected = over.powf(power);
            assert!((got / expected - 1.0).abs() < 1e-9, "{got} for {expected}");
        }
        assert!(
            least_easing(0.0).abs() < f64::EPSILON && steepest_easing(0.0).abs() < f64::EPSILON
        );
    }

    /// The window's greatest, against a plain search of each window.
    #[test]
    fn the_greatest_is_each_windows() {
        let values: Vec<f64> = (0..200).map(|k| jitter(k, 10.0)).collect();
        for (back, on) in [(0, 0), (3, 0), (0, 5), (7, 11)] {
            let found = greatest(&values, |k| k.saturating_sub(back), |k| k + on);
            for (k, found) in found.iter().enumerate() {
                let window = &values[k.saturating_sub(back)..=(k + on).min(199)];
                let most = window.iter().copied().fold(f64::NEG_INFINITY, f64::max);
                assert!((found - most).abs() < 1e-15, "{back}, {on}: {k}");
            }
        }
        // A window past the end holds nothing.
        assert_eq!(
            greatest(&values, |k| k + 1, |k| k + 1)[199],
            f64::NEG_INFINITY
        );
    }
}
