//! Whether an accelerometer's samples hold a motor's peak: the evidence for
//! [`PEAK_INTERVAL_S`](hpr_flightdata::readings::PEAK_INTERVAL_S), over every bundled motor with a
//! curve.
//!
//! Each curve is flown as a specific force: the thrust over a mass that falls with the impulse
//! burned, 8 g of mean thrust at liftoff and 15% of it propellant, with no drag or with a drag that
//! grows with the speed's square, given by a terminal speed. A log samples it at a
//! rate from one of 64 even starting phases. The top reading is held to its bound without the
//! part's own noise: a tenth, 0.05 g and the jump to the samples beside it. The *stated* motors
//! are those whose curve peaks within 5% of the peak thrust their ThrustCurve.org record states, so
//! a one-point spike the file alone holds isn't counted.

use hpr_core::gravity::STANDARD_GRAVITY_MPS2 as G;
use hpr_flightdata::log::{Channel, FlightLog, LogFormat, Quantity, Stated};
use hpr_flightdata::readings::{self, ACCEL_BIAS_M_S2, ACCEL_SCALE_SHARE, PEAK_INTERVAL_S};
use hpr_motor::catalog::Catalog;

/// The starting phases tried in a log's first interval.
const PHASES: usize = 64;

/// A motor's specific force from ignition, m/s²: `t_s` rising, `force` straight between.
struct Trace {
    designation: String,
    /// Whether its curve peaks within 5% of its record's peak thrust.
    stated: bool,
    t_s: Vec<f64>,
    force: Vec<f64>,
}

impl Trace {
    /// Every bundled motor with a curve that reads, on a rocket whose drag would equal its weight at
    /// liftoff at `terminal_m_s`, or with no drag.
    fn all(terminal_m_s: Option<f64>) -> Vec<Self> {
        let motors = &Catalog::bundled().unwrap().motors;
        motors
            .iter()
            .filter_map(|motor| {
                let (curve, text) = motor.default_curve_text()?;
                let thrust = motor.thrust_curve(curve, text).ok()?;
                let end = thrust.end_time_s();
                let impulse = thrust.total_impulse_ns();
                let loaded = impulse / end / (8.0 * G);
                let mut t_s: Vec<f64> = (0..4_000).map(|k| f64::from(k) / 3_999.0 * end).collect();
                t_s.extend(thrust.times_s().iter().filter(|t| **t > 0.0 && **t < end));
                t_s.sort_by(f64::total_cmp);
                let mut speed_m_s = 0.0_f64;
                let force = (0..t_s.len())
                    .map(|k| {
                        let t = t_s[k];
                        let mass = loaded * (1.0 - 0.15 * thrust.impulse_ns(t) / impulse);
                        let drag =
                            terminal_m_s.map_or(0.0, |v| loaded * G * (speed_m_s / v).powi(2));
                        let free = (thrust.thrust_n(t) - drag) / mass;
                        // On the pad until the thrust lifts it.
                        let force = if speed_m_s <= 0.0 { free.max(G) } else { free };
                        if let Some(next) = t_s.get(k + 1) {
                            speed_m_s = (speed_m_s + (force - G) * (next - t)).max(0.0);
                        }
                        force
                    })
                    .collect();
                Some(Self {
                    designation: motor.designation.clone(),
                    stated: motor
                        .stated
                        .max_thrust_n
                        .is_some_and(|n| (thrust.peak_thrust_n() / n - 1.0).abs() < 0.05),
                    t_s,
                    force,
                })
            })
            .collect()
    }

    fn end_s(&self) -> f64 {
        *self.t_s.last().unwrap()
    }

    fn top(&self) -> f64 {
        self.force.iter().copied().fold(0.0, f64::max)
    }

    /// The specific force `t` after ignition: 1 g before it, 0 after the burn.
    fn at(&self, t: f64) -> f64 {
        if t < 0.0 {
            return G;
        }
        let k = self.t_s.partition_point(|s| *s <= t);
        if k >= self.t_s.len() {
            return 0.0;
        }
        let (t0, t1) = (self.t_s[k - 1], self.t_s[k]);
        let (f0, f1) = (self.force[k - 1], self.force[k]);
        f0 + (f1 - f0) * (t - t0) / (t1 - t0)
    }

    /// How far the highest sample, every `dt` from `phase` after ignition, is under the true top, as
    /// a share of its bound.
    fn short_by(&self, dt: f64, phase: f64) -> f64 {
        let samples: Vec<f64> = (-2..)
            .map(|k| phase + f64::from(k) * dt)
            .take_while(|t| *t < self.end_s() + 3.0 * dt)
            .map(|t| self.at(t))
            .collect();
        let (k, top) = samples
            .iter()
            .copied()
            .enumerate()
            .max_by(|a, b| a.1.total_cmp(&b.1).then(b.0.cmp(&a.0)))
            .unwrap();
        let jump = (top - samples[k - 1]).max(top - samples[k + 1]);
        (self.top() - top) / (ACCEL_SCALE_SHARE * top + ACCEL_BIAS_M_S2 + jump)
    }

    /// The starting phases of `dt` that read the top past its bound, and the phase that reads it
    /// lowest against it.
    fn past_bound(&self, dt: f64) -> (usize, f64) {
        #[expect(clippy::cast_precision_loss, reason = "under 64 phases")]
        let phases = (0..PHASES).map(|k| (k as f64 + 0.5) / PHASES as f64 * dt);
        let shares: Vec<(f64, f64)> = phases.map(|p| (self.short_by(dt, p), p)).collect();
        let worst = shares
            .iter()
            .copied()
            .fold((0.0, 0.0), |a, b| if b.0 > a.0 { b } else { a });
        (shares.iter().filter(|(s, _)| *s > 1.0).count(), worst.1)
    }

    /// A log of the flight: the heights every 0.05 s, integrated from this trace and coasting in a
    /// vacuum, and the accelerometer every `dt` from `phase` after ignition, 3 s in.
    fn log(&self, dt: f64, phase: f64) -> FlightLog {
        const PAD_S: f64 = 3.0;
        const STEP_S: f64 = 0.001;
        let (mut height, mut speed, mut apogee_s) = (0.0_f64, 0.0_f64, 0.0);
        let mut time_s: Vec<f64> = (0..60).map(|k| f64::from(k) * 0.05).collect();
        let mut altitude_m = vec![0.0; 60];
        for k in 0.. {
            let t = f64::from(k) * STEP_S;
            if k % 50 == 0 {
                time_s.push(PAD_S + t);
                altitude_m.push(height);
            }
            if speed < 0.0 {
                apogee_s = t;
                break;
            }
            speed += (self.at(t) - G) * STEP_S;
            height += speed * STEP_S;
        }
        // Down at 10 m/s, then 3 s on the ground.
        let top = height;
        for k in 1.. {
            let fallen = f64::from(k) * 0.05;
            time_s.push(time_s.last().unwrap() + 0.05);
            altitude_m.push((top - 10.0 * fallen).max(0.0));
            if 10.0 * (fallen - 3.0) > top {
                break;
            }
        }
        let accel_s: Vec<f64> = (0..)
            .map(|k| (PAD_S + phase) % dt + f64::from(k) * dt)
            .take_while(|t| *t < PAD_S + apogee_s + 2.0)
            .collect();
        // Under its canopy a part reads 1 g again.
        let values = accel_s
            .iter()
            .map(|t| {
                if t - PAD_S < apogee_s {
                    self.at(t - PAD_S)
                } else {
                    G
                }
            })
            .collect();
        FlightLog {
            format: LogFormat::GenericTable,
            logger: "test".to_owned(),
            serial_number: None,
            firmware: None,
            flight_number: None,
            stated: Stated::default(),
            time_s,
            altitude_m,
            vertical_speed_m_s: None,
            temperature_k: None,
            battery_v: None,
            channels: vec![Channel::new(
                "Axial accel",
                Quantity::Acceleration,
                accel_s,
                values,
            )],
            events: Vec::new(),
            notes: Vec::new(),
        }
    }
}

/// The counts [`PEAK_INTERVAL_S`] rests on, and the page quotes: of the 924 motors, 607 peak where
/// their record says. Sampled 100 times a second, none of the 607 has its top past the bound in more
/// than one log of ten; at 75, 4 do, at 50, 10, at 20, 35 and at 10, 49. Of the 59,136 logs of every
/// motor, 34 are past the bound at 100 (0.06%), 358 at 50 (0.6%), 1,564 at 20 (2.6%) and 2,538 at 10
/// (4.3%). The expected figures are a separate Python model's, of the same curves.
#[test]
fn a_motors_peak_is_held_from_100_samples_a_second() {
    let traces = Trace::all(None);
    assert_eq!(traces.len(), 924);
    assert_eq!(traces.iter().filter(|t| t.stated).count(), 607);
    let often = |rate_hz: f64| {
        let mut logs = 0;
        let mut motors = 0;
        for trace in &traces {
            let (past, _) = trace.past_bound(1.0 / rate_hz);
            logs += past;
            motors += usize::from(trace.stated && 10 * past > PHASES);
        }
        (rate_hz, motors, logs)
    };
    let found = [100.0, 75.0, 50.0, 20.0, 10.0].map(often);
    let expected = [
        (100.0, 0, 34),
        (75.0, 4, 100),
        (50.0, 10, 358),
        (20.0, 35, 1_564),
        (10.0, 49, 2_538),
    ];
    for ((rate_hz, motors, logs), expected) in found.into_iter().zip(expected) {
        assert_eq!((rate_hz, motors), (expected.0, expected.1), "{found:?}");
        // One log on the edge of its bound may round either way on another platform.
        assert!(logs.abs_diff(expected.2) <= 1, "{found:?}");
        assert_eq!(1.0 / rate_hz > PEAK_INTERVAL_S, motors > 0, "{rate_hz}/s");
    }
}

/// Drag takes the top away from a burn's end and leaves it on the ignition's spike, so a few of the
/// 607 are missed even at 100 samples a second, and the reading says nothing: 2 in over one log of
/// ten on a rocket with a terminal speed of 180 m/s, and 3 at 300 m/s, AMW's 2245K1075-P in most of
/// its logs. The page says so. The expected motors are the separate Python model's.
#[test]
fn with_drag_a_few_motors_are_missed_at_100_samples_a_second() {
    for (terminal_m_s, expected) in [
        (180.0, &["159G125-14A", "2245K1075-P"][..]),
        (300.0, &["159G125-14A", "2245K1075-P", "2304K815-P"][..]),
    ] {
        let mut missed: Vec<String> = Trace::all(Some(terminal_m_s))
            .into_iter()
            .filter(|trace| trace.stated && 10 * trace.past_bound(0.01).0 > PHASES)
            .map(|trace| trace.designation)
            .collect();
        missed.sort();
        assert_eq!(missed, expected, "{terminal_m_s} m/s");
    }
}

/// The reader itself, on the worst phase of every fourth motor, and of each past its bound at 100. At 100
/// samples a second, the tops it gives as whole hold but for the few motors listed. Every top read at 50, 20
/// and 10 is a floor, and some are far under the truth.
#[test]
fn a_slow_accelerometers_top_reads_as_a_floor() {
    let traces = Trace::all(None);
    let mut past = Vec::new();
    let mut low = [0; 3];
    // Every fourth motor, and every one the count above finds past its bound at 100.
    for (k, trace) in traces.iter().enumerate() {
        let (at_100, phase) = trace.past_bound(0.01);
        if at_100 == 0 && k % 4 != 0 {
            continue;
        }
        let top = |dt: f64, phase: f64| {
            let read = readings::read(&trace.log(dt, phase));
            read.max_acceleration.value().copied()
        };
        if let Some(whole) = top(0.01, phase).filter(|top| !top.is_floor)
            && trace.top() - whole.acceleration_m_s2 > whole.bound_m_s2
        {
            past.push((trace.designation.clone(), trace.stated));
        }
        for (slot, dt) in [0.02, 0.05, 0.1].into_iter().enumerate() {
            let (_, phase) = trace.past_bound(dt);
            if let Some(top) = top(dt, phase) {
                assert!(
                    top.is_floor && top.interval_m_s2.is_none(),
                    "{}: {top:?}",
                    trace.designation
                );
                low[slot] += usize::from(trace.top() - top.acceleration_m_s2 > top.bound_m_s2);
            }
        }
    }
    println!("past at 100: {past:?}; past their bound at 50, 20 and 10: {low:?}");
    assert!(
        past.iter().filter(|(_, stated)| *stated).count() <= 1,
        "{past:?}"
    );
    assert!(low.iter().all(|n| *n > 0), "{low:?}");
}
