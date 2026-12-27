//! Thrust curves: thrust against time, and the impulse, burn time and average thrust derived from
//! them.
//!
//! A [`ThrustCurve`] holds samples `(t_i, F_i)` and joins them with straight lines, which is how
//! the RASP `.eng` and RockSim `.rse` formats are drawn and how RocketPy reads them by default.
//! When the first sample is after `t = 0`, the curve starts from an implicit `(0, 0)`, as the RASP
//! format specifies. After the last sample the thrust is zero. Two samples at the same time make a
//! step: the thrust takes the later sample's value from that time on. Real curves use steps for an
//! abrupt burnout and where times were rounded (`docs/format/eng.md`).
//!
//! **Delivered samples.** A sample is *delivered* when it starts or ends a segment of non-zero
//! width (`t_i < t_{i+1}` or `t_{i−1} < t_i`). Its thrust is then a value the curve takes: at its
//! own instant when it starts a segment ([`ThrustCurve::thrust_n`] returns it there), or as the
//! limit while time rises to its instant when it ends one. A sample strictly inside a run of three
//! or more equal times (`t_{i−1} = t_i = t_{i+1}`) is never delivered: the thrust steps straight
//! past it to the run's last value; so is the first sample of a step at the curve's start and the
//! last of a step at its end, where the thrust is zero outside the curve. The peak and the
//! burn-time crossings use only delivered samples, so the peak is exactly the least upper bound
//! of [`ThrustCurve::thrust_n`] over time.
//!
//! **Impulse.** The integral of the piecewise-linear thrust is exact by the trapezoid rule:
//!
//! ```text
//! I(t) = Σ ½ (F_{i} + F_{i+1}) (t_{i+1} − t_i)   over the intervals before t, plus the partial one
//! ```
//!
//! **Burn time (NFPA 1125).** From the moment the thrust first reaches 5% of its peak to the
//! moment it last falls to 5% of its peak, with the crossings found on the straight segments and
//! the peak taken over delivered samples.
//! ThrustCurve.org's glossary uses this definition. **Average thrust** is the total impulse over
//! that burn time. See `docs/physics/motor.md`.

use serde::{Deserialize, Serialize};

use crate::error::MotorError;

/// The fraction of peak thrust that starts and ends the NFPA 1125 burn time.
pub const NFPA_1125_THRESHOLD: f64 = 0.05;

/// The share of its peak thrust above which a motor file's last point says the curve was cut off,
/// and the `.eng` and `.rse` readers refuse it.
///
/// The RASP format says "the final point must have a thrust of zero" (`docs/format/eng.md`), but
/// real files don't always: of the 3,585 curves the two readers read from 1,294 of the 1,301
/// `.eng` and `.rse` files under the project's reference checkouts on 2026-10-25, 11 end above zero, the
/// highest at 10.5% of its peak (`tests/reference_curves.rs` prints the figures where the
/// checkouts are present). Those stop in the tail-off and are read, with a warning. A file cut
/// off during the burn stops near full thrust, and read as a motor it understates the impulse: a
/// G84 curve cut after 13 of its 29 points reads as an F motor. Half the peak sits nearly five times
/// above the highest real end. A cut where the thrust is under half its peak, in the tail-off or
/// in a boost-sustain motor's sustain phase, isn't caught, and keeps the warning; nor is a file cut
/// inside a number, when the digits left read as a small thrust.
pub const CUT_OFF_SHARE: f64 = 0.5;

/// `Some((last, peak))`, in newtons, when a curve's last thrust is above [`CUT_OFF_SHARE`] of its
/// largest ([`CUT_OFF_SHARE`] says why that refuses the curve); `None` otherwise, and for no
/// points.
pub(crate) fn cut_off(thrusts: impl Iterator<Item = f64>) -> Option<(f64, f64)> {
    let mut last = None;
    let mut peak = f64::NEG_INFINITY;
    for thrust in thrusts {
        // The readers refuse a thrust that isn't a finite number before this runs.
        peak = peak.max(thrust);
        last = Some(thrust);
    }
    // With no positive thrust there's no peak to be cut off below; the readers warn of negative
    // thrust instead.
    last.filter(|&last| peak > 0.0 && last > CUT_OFF_SHARE * peak)
        .map(|last| (last, peak))
}

/// The largest share of a curve's impulse the ramp added before its first point may hold before
/// its reader warns: 5%. A curve that starts after ignition is joined to zero thrust at time zero,
/// as the `.eng` format has it. Of the curves in the 1,706 bundled files, 3 pass 5%, the largest at
/// 11.6%. A recording with a second of dead time before ignition gives the ramp 24% of a 1.6 s burn.
pub(crate) const RAMP_SHARE: f64 = 0.05;

/// What a reader warns of in the shape of a curve it read, from its points as the file gives them,
/// `(time s, thrust N)`: a stretch of zero thrust between two of thrust, and a start so late that
/// the ramp joined to it holds over [`RAMP_SHARE`] of the impulse. Neither changes the curve. A
/// zero and a thrust at one time are no stretch: two bundled files end so, their last two points
/// the other way round, and their impulse is the same either way.
pub(crate) fn shape_warnings(points: &[(f64, f64)]) -> Vec<String> {
    let mut warnings = Vec::new();
    let mut fell_to_zero = None;
    let mut lit = false;
    for &(time_s, thrust_n) in points {
        if thrust_n > 0.0 {
            if let Some(zero_s) = fell_to_zero.filter(|&zero_s| time_s > zero_s) {
                warnings.push(format!(
                    "the curve falls to zero thrust at {zero_s} s and rises again by {time_s} s. A \
                     solid motor doesn't relight: a point may have lost its digits, or two curves \
                     been joined"
                ));
                break;
            }
            lit = true;
            fell_to_zero = None;
        } else if lit && fell_to_zero.is_none() {
            fell_to_zero = Some(time_s);
        }
    }
    let area = |a: &(f64, f64), b: &(f64, f64)| 0.5 * (b.0 - a.0) * (a.1 + b.1);
    if let Some(first) = points.first() {
        let ramp_ns = area(&(0.0, 0.0), first);
        let read_ns: f64 = points.windows(2).map(|pair| area(&pair[0], &pair[1])).sum();
        let share = ramp_ns / (ramp_ns + read_ns);
        if share > RAMP_SHARE {
            warnings.push(format!(
                "the curve starts at {} s and {} N, and the straight ramp from zero at ignition \
                 to there holds {:.0}% of its impulse. If the recording began before ignition, take \
                 that time off",
                first.0,
                first.1,
                100.0 * share
            ));
        }
    }
    warnings
}

/// A thrust curve: thrust in newtons against time in seconds from ignition, joined by straight
/// lines.
///
/// Built through [`ThrustCurve::new`], which checks the samples; it serializes as its samples and
/// re-checks them when deserialized.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(try_from = "CurveData", into = "CurveData")]
pub struct ThrustCurve {
    /// Sample times, s, non-decreasing and starting at 0.
    times_s: Vec<f64>,
    /// Thrust at each time, N, non-negative.
    thrusts_n: Vec<f64>,
    /// `I(t_i)`, the impulse delivered by each sample time, N·s.
    impulse_ns: Vec<f64>,
}

/// The serialized form of a [`ThrustCurve`]: its samples as given.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
struct CurveData {
    times_s: Vec<f64>,
    thrusts_n: Vec<f64>,
}

impl TryFrom<CurveData> for ThrustCurve {
    type Error = MotorError;

    fn try_from(data: CurveData) -> Result<Self, Self::Error> {
        Self::new(data.times_s, data.thrusts_n)
    }
}

impl From<ThrustCurve> for CurveData {
    fn from(curve: ThrustCurve) -> Self {
        Self {
            times_s: curve.times_s,
            thrusts_n: curve.thrusts_n,
        }
    }
}

impl ThrustCurve {
    /// Builds a curve from sample times (s) and thrusts (N). A `(0, 0)` sample is prepended when
    /// the first time is after zero.
    ///
    /// # Errors
    ///
    /// - [`MotorError::Inconsistent`] if the columns differ in length or are empty.
    /// - [`MotorError::Domain`] for a time or thrust that is not finite, a negative time, or a
    ///   negative thrust.
    /// - [`MotorError::TimesDecreasing`] if a time is before its predecessor. Equal times are a
    ///   step.
    /// - [`MotorError::NoThrust`] if the total impulse or the NFPA 1125 burn time is not positive
    ///   (no positive thrust, or thrust only at a single instant).
    pub fn new(times_s: Vec<f64>, thrusts_n: Vec<f64>) -> Result<Self, MotorError> {
        if times_s.len() != thrusts_n.len() || times_s.is_empty() {
            return Err(MotorError::Inconsistent(format!(
                "a thrust curve needs matching, non-empty columns; got {} times and {} thrusts",
                times_s.len(),
                thrusts_n.len()
            )));
        }
        for (&t, &f) in times_s.iter().zip(&thrusts_n) {
            if !(t.is_finite() && t >= 0.0) {
                return Err(MotorError::Domain {
                    what: "thrust-curve time (s)",
                    value: t,
                });
            }
            if !(f.is_finite() && f >= 0.0) {
                return Err(MotorError::Domain {
                    what: "thrust-curve thrust (N)",
                    value: f,
                });
            }
        }
        if let Some(index) = times_s.windows(2).position(|w| w[1] < w[0]) {
            return Err(MotorError::TimesDecreasing {
                index: index + 1,
                time_s: times_s[index + 1],
            });
        }
        if !thrusts_n.iter().any(|&f| f > 0.0) {
            return Err(MotorError::NoThrust);
        }
        let (mut times_s, mut thrusts_n) = (times_s, thrusts_n);
        if times_s[0] > 0.0 {
            times_s.insert(0, 0.0);
            thrusts_n.insert(0, 0.0);
        }
        let mut impulse_ns = Vec::with_capacity(times_s.len());
        let mut total = 0.0;
        impulse_ns.push(total);
        for i in 1..times_s.len() {
            total += 0.5 * (thrusts_n[i - 1] + thrusts_n[i]) * (times_s[i] - times_s[i - 1]);
            impulse_ns.push(total);
        }
        if !total.is_finite() {
            return Err(MotorError::Domain {
                what: "total impulse (N·s)",
                value: total,
            });
        }
        let curve = Self {
            times_s,
            thrusts_n,
            impulse_ns,
        };
        // Zero impulse would make the exhaust velocity zero and the mass flow infinite; zero burn
        // time would make the average thrust infinite.
        if !(total > 0.0 && curve.burn_time_s() > 0.0) {
            return Err(MotorError::NoThrust);
        }
        Ok(curve)
    }

    /// The sample times, s, starting at 0 (including a prepended `(0, 0)`).
    pub fn times_s(&self) -> &[f64] {
        &self.times_s
    }

    /// The thrust at each sample time, N.
    pub fn thrusts_n(&self) -> &[f64] {
        &self.thrusts_n
    }

    /// The last sample time, s. The thrust is zero from here on, this instant included.
    pub fn end_time_s(&self) -> f64 {
        self.times_s.last().copied().unwrap_or(0.0)
    }

    /// The peak thrust, N: the largest delivered sample (see the module docs), which is the least
    /// upper bound of [`ThrustCurve::thrust_n`] over time. A sample the thrust steps past inside a
    /// run of three or more equal times does not count.
    pub fn peak_thrust_n(&self) -> f64 {
        self.delivered()
            .map(|i| self.thrusts_n[i])
            .fold(0.0, f64::max)
    }

    /// Whether sample `i` is delivered: it starts or ends a segment of non-zero width.
    fn is_delivered(&self, i: usize) -> bool {
        let t = &self.times_s;
        (i + 1 < t.len() && t[i] < t[i + 1]) || (i > 0 && t[i - 1] < t[i])
    }

    /// The indices of the delivered samples, in order.
    fn delivered(&self) -> impl DoubleEndedIterator<Item = usize> + '_ {
        (0..self.times_s.len()).filter(|&i| self.is_delivered(i))
    }

    /// The total impulse `I = ∫ F dt`, N·s.
    pub fn total_impulse_ns(&self) -> f64 {
        self.impulse_ns.last().copied().unwrap_or(0.0)
    }

    /// The thrust at time `t` (s after ignition), N: linear between samples, zero before ignition
    /// and from the last sample on. A NaN time gives NaN.
    ///
    /// Like any step, the end of the curve takes the later value at its own instant: a curve that
    /// ends above zero thrust gives zero at its last sample time, when all the propellant is gone.
    pub fn thrust_n(&self, t: f64) -> f64 {
        if t.is_nan() {
            return f64::NAN;
        }
        match self.segment(t) {
            Some(i) => {
                let (t0, t1) = (self.times_s[i], self.times_s[i + 1]);
                let (f0, f1) = (self.thrusts_n[i], self.thrusts_n[i + 1]);
                f0 + (f1 - f0) * (t - t0) / (t1 - t0)
            }
            None => 0.0,
        }
    }

    /// The impulse delivered by time `t`, `I(t) = ∫₀ᵗ F dt`, N·s: exact for the piecewise-linear
    /// thrust, zero before ignition and the total impulse after the last sample. A NaN time gives
    /// NaN.
    pub fn impulse_ns(&self, t: f64) -> f64 {
        if t.is_nan() {
            return f64::NAN;
        }
        if t <= 0.0 {
            return 0.0;
        }
        match self.segment(t) {
            Some(i) => {
                let (t0, t1) = (self.times_s[i], self.times_s[i + 1]);
                let (f0, f1) = (self.thrusts_n[i], self.thrusts_n[i + 1]);
                let dt = t - t0;
                let f = f0 + (f1 - f0) * dt / (t1 - t0);
                self.impulse_ns[i] + 0.5 * (f0 + f) * dt
            }
            None => self.total_impulse_ns(),
        }
    }

    /// The NFPA 1125 burn window `(start, end)`, s: when the thrust first reaches, and last falls
    /// to, [`NFPA_1125_THRESHOLD`] of its peak, interpolated on the straight segments. Only
    /// delivered samples (see the module docs) are compared with the threshold.
    pub fn burn_window_s(&self) -> (f64, f64) {
        let level = NFPA_1125_THRESHOLD * self.peak_thrust_n();
        let n = self.times_s.len();
        let above = |&i: &usize| self.thrusts_n[i] >= level;
        // `new` checks the impulse is positive before asking for the window, so some segment of
        // non-zero width has a positive end, the delivered peak is positive, and some delivered
        // sample reaches the level. The segment before the first such sample either has non-zero
        // width, so its start is delivered and below the level and the crossing is inside it, or
        // is a step, where the crossing is the step's instant; the same holds after the last one.
        let first = self.delivered().find(above).unwrap_or(0);
        let start = if first == 0 {
            self.times_s[0]
        } else {
            self.crossing(first - 1, level)
        };
        let last = self.delivered().rev().find(above).unwrap_or(n - 1);
        let end = if last == n - 1 {
            self.times_s[n - 1]
        } else {
            self.crossing(last, level)
        };
        (start, end)
    }

    /// The NFPA 1125 burn time, s: the length of [`ThrustCurve::burn_window_s`].
    pub fn burn_time_s(&self) -> f64 {
        let (start, end) = self.burn_window_s();
        end - start
    }

    /// The average thrust, N: the total impulse over the NFPA 1125 burn time.
    pub fn average_thrust_n(&self) -> f64 {
        self.total_impulse_ns() / self.burn_time_s()
    }

    /// The index `i` of the segment `[t_i, t_{i+1})` holding `t`, or `None` outside
    /// `[0, end_time)`. Zero-width segments (steps) never hold a time: the last sample at or
    /// before `t` starts the segment.
    fn segment(&self, t: f64) -> Option<usize> {
        if !(t >= 0.0 && t < self.end_time_s()) {
            return None;
        }
        // The first sample is at 0 <= t, so at least one time is <= t.
        Some(self.times_s.partition_point(|&ti| ti <= t) - 1)
    }

    /// The time on segment `i` where the thrust equals `level`, which lies between its ends.
    fn crossing(&self, i: usize, level: f64) -> f64 {
        let (t0, t1) = (self.times_s[i], self.times_s[i + 1]);
        let (f0, f1) = (self.thrusts_n[i], self.thrusts_n[i + 1]);
        if f1 == f0 {
            return t0;
        }
        (t0 + (t1 - t0) * (level - f0) / (f1 - f0)).clamp(t0, t1)
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    fn triangle() -> ThrustCurve {
        ThrustCurve::new(vec![0.0, 1.0, 2.0], vec![0.0, 100.0, 0.0]).unwrap()
    }

    #[test]
    fn triangle_impulse_burn_time_and_average() {
        let curve = triangle();
        assert_eq!(curve.total_impulse_ns(), 100.0);
        assert_eq!(curve.peak_thrust_n(), 100.0);
        assert_eq!(curve.thrust_n(0.5), 50.0);
        assert_eq!(curve.thrust_n(1.5), 50.0);
        assert_eq!(curve.impulse_ns(1.0), 50.0);
        assert_eq!(curve.impulse_ns(0.5), 12.5);
        assert_eq!(curve.impulse_ns(1.5), 87.5);
        // 5% of the 100 N peak is reached at 0.05 s and left at 1.95 s.
        let (start, end) = curve.burn_window_s();
        assert!((start - 0.05).abs() < 1e-15 && (end - 1.95).abs() < 1e-15);
        assert!((curve.burn_time_s() - 1.9).abs() < 1e-15);
        assert!((curve.average_thrust_n() - 100.0 / 1.9).abs() < 1e-12);
    }

    #[test]
    fn thrust_is_zero_outside_the_curve_and_nan_propagates() {
        let curve = triangle();
        assert_eq!(curve.thrust_n(-1.0), 0.0);
        assert_eq!(curve.thrust_n(2.0), 0.0);
        assert_eq!(curve.thrust_n(3.0), 0.0);
        assert_eq!(curve.impulse_ns(-1.0), 0.0);
        assert_eq!(curve.impulse_ns(5.0), 100.0);
        assert!(curve.thrust_n(f64::NAN).is_nan());
        assert!(curve.impulse_ns(f64::NAN).is_nan());
    }

    #[test]
    fn late_first_sample_starts_from_an_implicit_origin() {
        let curve = ThrustCurve::new(vec![0.5, 1.0], vec![10.0, 0.0]).unwrap();
        assert_eq!(curve.times_s(), &[0.0, 0.5, 1.0]);
        assert_eq!(curve.thrusts_n(), &[0.0, 10.0, 0.0]);
        assert_eq!(curve.total_impulse_ns(), 5.0);
        assert_eq!(curve.thrust_n(0.25), 5.0);
    }

    #[test]
    fn thrust_at_ignition_starts_the_burn_window_at_zero() {
        let curve = ThrustCurve::new(vec![0.0, 1.0, 1.1], vec![20.0, 20.0, 0.0]).unwrap();
        let (start, end) = curve.burn_window_s();
        assert_eq!(start, 0.0);
        assert!((end - 1.095).abs() < 1e-12);
        // A curve that ends above 5% of peak ends its burn at the last sample.
        let cut = ThrustCurve::new(vec![0.0, 1.0], vec![20.0, 20.0]).unwrap();
        assert_eq!(cut.burn_window_s(), (0.0, 1.0));
        // It holds its thrust up to the end and steps to zero there, with the propellant gone.
        assert_eq!(cut.thrust_n(1.0 - 1e-12), 20.0);
        assert_eq!(cut.thrust_n(1.0), 0.0);
    }

    #[test]
    fn equal_times_make_a_step() {
        // A plateau that stops dead at 1 s, then a step up and a ramp down.
        let curve = ThrustCurve::new(
            vec![0.0, 1.0, 1.0, 2.0, 2.0, 3.0],
            vec![10.0, 10.0, 0.0, 0.0, 6.0, 0.0],
        )
        .unwrap();
        assert_eq!(curve.thrust_n(0.999), 10.0);
        assert_eq!(curve.thrust_n(1.0), 0.0);
        assert_eq!(curve.thrust_n(1.5), 0.0);
        assert_eq!(curve.thrust_n(2.0), 6.0);
        assert_eq!(curve.thrust_n(2.5), 3.0);
        assert_eq!(curve.total_impulse_ns(), 13.0);
        assert_eq!(curve.impulse_ns(1.0), 10.0);
        assert_eq!(curve.impulse_ns(2.0), 10.0);
        let (start, end) = curve.burn_window_s();
        assert_eq!(start, 0.0);
        // 5% of 10 N is 0.5 N, last passed on the final ramp at 3 − 0.5/6 s.
        assert!((end - (3.0 - 0.5 / 6.0)).abs() < 1e-12);
        // A step down at the end holds its last value only at that instant.
        let cut = ThrustCurve::new(vec![0.0, 1.0, 1.0], vec![10.0, 10.0, 0.0]).unwrap();
        assert_eq!(cut.thrust_n(1.0), 0.0);
        assert_eq!(cut.burn_window_s(), (0.0, 1.0));
    }

    #[test]
    fn rejects_bad_samples() {
        let bad = [
            (vec![], vec![]),
            (vec![0.0, 1.0], vec![1.0]),
            (vec![0.0, 2.0, 1.0], vec![0.0, 5.0, 0.0]),
            (vec![-0.1, 1.0], vec![5.0, 0.0]),
            (vec![0.0, 1.0], vec![-5.0, 0.0]),
            (vec![0.0, f64::NAN], vec![5.0, 0.0]),
            (vec![0.0, 1.0], vec![f64::INFINITY, 0.0]),
            (vec![0.0, 1.0], vec![0.0, 0.0]),
            // Thrust at a single instant: no impulse.
            (vec![0.0], vec![5.0]),
            (vec![0.5, 0.5], vec![0.0, 100.0]),
            (vec![0.0, 0.0], vec![5.0, 5.0]),
            // Thrust only at samples the steps skip: no impulse.
            (
                vec![0.0, 1.0, 1.0, 1.0, 2.0],
                vec![0.0, 0.0, 100.0, 0.0, 0.0],
            ),
        ];
        for (times, thrusts) in bad {
            assert!(
                ThrustCurve::new(times.clone(), thrusts.clone()).is_err(),
                "{times:?} {thrusts:?}"
            );
        }
        assert_eq!(
            ThrustCurve::new(vec![0.0, 2.0, 1.0], vec![0.0, 5.0, 0.0]),
            Err(MotorError::TimesDecreasing {
                index: 2,
                time_s: 1.0
            })
        );
    }

    #[test]
    fn an_undelivered_spike_neither_sets_the_peak_nor_blocks_the_curve() {
        // The issue #10 example: the 1000 N sample sits inside a run of three equal times, so the
        // thrust steps from 10 N to 10 N past it. Counting it made the 5% level 50 N, above
        // everything the curve delivers, and the curve was refused.
        let curve = ThrustCurve::new(
            vec![0.0, 1.0, 1.0, 1.0, 2.0],
            vec![10.0, 10.0, 1000.0, 10.0, 0.0],
        )
        .unwrap();
        assert_eq!(curve.thrust_n(1.0), 10.0);
        assert_eq!(curve.peak_thrust_n(), 10.0);
        assert_eq!(curve.total_impulse_ns(), 15.0);
        let (start, end) = curve.burn_window_s();
        assert_eq!(start, 0.0);
        // 5% of 10 N is 0.5 N, passed on the final ramp at 2 − 0.5/10 s.
        assert!((end - 1.95).abs() < 1e-12);
        assert!((curve.average_thrust_n() - 15.0 / 1.95).abs() < 1e-12);
        // A spike with only a 1% trickle after it, which this test once refused for having no
        // burn time: the curve delivers the 1 N trickle and nothing else.
        let trickle = ThrustCurve::new(
            vec![0.0, 1.0, 1.0, 1.0, 2.0],
            vec![0.0, 0.0, 100.0, 0.0, 1.0],
        )
        .unwrap();
        assert_eq!(trickle.peak_thrust_n(), 1.0);
        let (start, end) = trickle.burn_window_s();
        assert!((start - 1.05).abs() < 1e-12 && end == 2.0);
    }

    #[test]
    fn a_milder_undelivered_spike_neither_inflates_the_peak_nor_shortens_the_burn() {
        // A triangle to 100 N with a 400 N sample the step skips at its apex.
        let curve = ThrustCurve::new(
            vec![0.0, 1.0, 1.0, 1.0, 2.0],
            vec![0.0, 100.0, 400.0, 100.0, 0.0],
        )
        .unwrap();
        assert_eq!(curve.peak_thrust_n(), 100.0);
        assert_eq!(curve.total_impulse_ns(), 100.0);
        // The window of the plain triangle, not the 20 N level's 0.2 s to 1.8 s.
        let (start, end) = curve.burn_window_s();
        assert!((start - 0.05).abs() < 1e-15 && (end - 1.95).abs() < 1e-15);
    }

    #[test]
    fn crossings_skip_undelivered_samples() {
        // A 50 N sample skipped at ignition: the thrust ramps from 0 at t = 0, so the burn starts
        // on the ramp at 5 N, not at the skipped sample.
        let early = ThrustCurve::new(
            vec![0.0, 0.0, 0.0, 1.0, 2.0],
            vec![0.0, 50.0, 0.0, 100.0, 0.0],
        )
        .unwrap();
        let (start, end) = early.burn_window_s();
        assert!((start - 0.05).abs() < 1e-15 && (end - 1.95).abs() < 1e-15);
        // A 50 N sample skipped at burnout: the burn ends on the ramp down.
        let late = ThrustCurve::new(
            vec![0.0, 1.0, 2.0, 2.0, 2.0],
            vec![0.0, 100.0, 0.0, 50.0, 0.0],
        )
        .unwrap();
        let (start, end) = late.burn_window_s();
        assert!((start - 0.05).abs() < 1e-15 && (end - 1.95).abs() < 1e-15);
        // A step up through a skipped 30 N sample: the burn starts at the step's instant, and
        // the peak is the 20 N the step lands on.
        let step = ThrustCurve::new(
            vec![0.0, 1.0, 1.0, 1.0, 2.0],
            vec![0.0, 0.0, 30.0, 20.0, 0.0],
        )
        .unwrap();
        assert_eq!(step.peak_thrust_n(), 20.0);
        assert_eq!(step.burn_window_s().0, 1.0);
    }

    #[test]
    fn serde_round_trips_and_rechecks() {
        let curve = ThrustCurve::new(vec![0.1, 0.3, 1.7], vec![12.5, 30.25, 0.0]).unwrap();
        let json = serde_json::to_string(&curve).unwrap();
        assert_eq!(serde_json::from_str::<ThrustCurve>(&json).unwrap(), curve);
        let bad = r#"{"times_s":[0.0,1.0],"thrusts_n":[0.0,0.0]}"#;
        assert!(serde_json::from_str::<ThrustCurve>(bad).is_err());
    }

    fn curves() -> impl Strategy<Value = ThrustCurve> {
        prop::collection::vec((1e-3..1.0f64, 0.0..5000.0f64), 1..40).prop_filter_map(
            "needs positive thrust",
            |steps| {
                let mut t = 0.0;
                let (times, thrusts): (Vec<f64>, Vec<f64>) = steps
                    .into_iter()
                    .map(|(dt, f)| {
                        t += dt;
                        (t, f)
                    })
                    .unzip();
                ThrustCurve::new(times, thrusts).ok()
            },
        )
    }

    /// Curves with steps: about a third of the time gaps are zero, so runs of two, three or more
    /// equal times occur.
    fn stepped_curves() -> impl Strategy<Value = ThrustCurve> {
        let gap = prop_oneof![
            Just(0.0),
            Just(0.0),
            1e-3..1.0f64,
            1e-3..1.0f64,
            1e-3..1.0f64
        ];
        prop::collection::vec((gap, 0.0..5000.0f64), 1..40).prop_filter_map(
            "needs impulse and a burn time",
            |steps| {
                let mut t = 0.0;
                let (times, thrusts): (Vec<f64>, Vec<f64>) = steps
                    .into_iter()
                    .map(|(dt, f)| {
                        t += dt;
                        (t, f)
                    })
                    .unzip();
                ThrustCurve::new(times, thrusts).ok()
            },
        )
    }

    /// The thrust at a dense grid of times, at every sample time and just before it (where a
    /// segment's end value is approached): the values a check of the peak compares against.
    fn evaluated(curve: &ThrustCurve) -> Vec<(f64, f64)> {
        let end = curve.end_time_s();
        let mut times: Vec<f64> = (0..=4000).map(|k| end * f64::from(k) / 4000.0).collect();
        for &t in curve.times_s() {
            times.push(t);
            if t > 0.0 {
                times.push(t.next_down());
            }
        }
        times.into_iter().map(|t| (t, curve.thrust_n(t))).collect()
    }

    proptest! {
        #[test]
        fn peak_is_the_most_the_evaluator_delivers(curve in stepped_curves()) {
            let peak = curve.peak_thrust_n();
            let most = evaluated(&curve).into_iter().map(|(_, f)| f).fold(0.0, f64::max);
            // `thrust_n` interpolates, so a value a hair past a segment's end is rounding; and
            // just before a segment's end it reaches that end's thrust to within rounding.
            prop_assert!(most <= peak * (1.0 + 1e-12), "evaluator {most} above peak {peak}");
            prop_assert!(most >= peak * (1.0 - 1e-9), "peak {peak} never delivered (max {most})");
        }

        #[test]
        fn stepped_burn_window_holds_every_time_above_the_level(curve in stepped_curves()) {
            let (start, end) = curve.burn_window_s();
            prop_assert!(0.0 <= start && start < end && end <= curve.end_time_s());
            let level = NFPA_1125_THRESHOLD * curve.peak_thrust_n();
            for (t, f) in evaluated(&curve) {
                prop_assert!(
                    f <= level * (1.0 + 1e-9) || (start <= t && t <= end),
                    "{f} N at {t} s is outside the window {start}..{end} (level {level})"
                );
            }
        }

        #[test]
        fn impulse_integrates_thrust_exactly(curve in curves(), u in 0.0..1.0f64, v in 0.0..1.0f64) {
            let end = curve.end_time_s();
            let (a, b) = if u < v { (u * end, v * end) } else { (v * end, u * end) };
            let (ia, ib) = (curve.impulse_ns(a), curve.impulse_ns(b));
            prop_assert!(ib >= ia);
            // Simpson's rule is exact for the linear pieces, so split [a, b] at the samples.
            let mut knots = vec![a];
            knots.extend(curve.times_s().iter().copied().filter(|&t| t > a && t < b));
            knots.push(b);
            let quadrature: f64 = knots
                .windows(2)
                .map(|w| {
                    let m = 0.5 * (w[0] + w[1]);
                    (w[1] - w[0]) / 6.0
                        * (curve.thrust_n(w[0]) + 4.0 * curve.thrust_n(m) + right(&curve, w[1]))
                })
                .sum();
            let scale = curve.total_impulse_ns().max(1e-9);
            prop_assert!((ib - ia - quadrature).abs() <= 1e-9 * scale);
        }

        #[test]
        fn burn_window_is_inside_the_curve(curve in curves()) {
            let (start, end) = curve.burn_window_s();
            prop_assert!(0.0 <= start && start <= end && end <= curve.end_time_s());
            let level = NFPA_1125_THRESHOLD * curve.peak_thrust_n();
            prop_assert!(curve.times_s().iter().zip(curve.thrusts_n())
                .all(|(&t, &f)| f < level || (start <= t && t <= end)));
        }
    }

    /// The thrust approaching `t` from the left. The generated curves have no steps, so this
    /// differs from [`ThrustCurve::thrust_n`] only from the last sample on.
    fn right(curve: &ThrustCurve, t: f64) -> f64 {
        if t >= curve.end_time_s() {
            curve.thrusts_n().last().copied().unwrap_or(0.0)
        } else {
            curve.thrust_n(t)
        }
    }

    #[test]
    fn a_curve_cut_above_half_its_peak_is_cut_off() {
        let cut = |thrusts: &[f64]| cut_off(thrusts.iter().copied());
        assert_eq!(cut(&[0.0, 100.0, 60.0]), Some((60.0, 100.0)));
        assert_eq!(cut(&[100.0]), Some((100.0, 100.0)));
        // Exactly half isn't, nor a tail-off end like a real file's, nor an invented end at 16%.
        assert_eq!(cut(&[0.0, 100.0, 50.0]), None);
        assert_eq!(cut(&[0.0, 3081.74, 14.3561]), None);
        assert_eq!(cut(&[0.0, 2200.0, 350.0]), None);
        assert_eq!(cut(&[0.0, 100.0, 0.0]), None);
        // No points, no thrust, or none positive: no peak to be cut below.
        assert_eq!(cut(&[]), None);
        assert_eq!(cut(&[0.0, 0.0]), None);
        assert_eq!(cut(&[-1.0, -0.2]), None);
    }
}
