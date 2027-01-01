//! Burnout read off an accelerometer, on every bundled motor whose curve lasts from 0.1 to 12 s.
//!
//! A motor's tail is where burnout is hard to read: some fall at once, some hold for a moment, some die away over
//! a second or more. Here each curve pushes three invented rockets straight up, at one mass and one drag
//! coefficient, and the accelerometer's trace is read. The true burnout is the curve's last point.
//!
//! The counts are what `docs/physics/log-readings.md` states under *The accelerometer*. A curve that lies outside
//! dies away so slowly that its trace reads as a drag coefficient that rises while the rocket slows would, or goes on
//! until the rocket has lost half its speed.

use hpr_core::gravity::STANDARD_GRAVITY_MPS2 as G;
use hpr_flightdata::log::{Channel, FlightLog, LogFormat, Quantity, Stated};
use hpr_flightdata::readings::{self, Burnout, Method};
use hpr_motor::catalog::Catalog;
use hpr_motor::curve::ThrustCurve;

/// The pad's time before each flight, s.
const PAD_S: f64 = 3.0;
/// The flight's step, and the accelerometer's, s.
const STEP_S: f64 = 0.002;
const SAMPLE_S: f64 = 0.01;

/// Each rocket's average thrust over its weight, and its drag over its mass and the speed's square, per meter: a
/// middling one, a slow one with much drag, a fast one with little.
const ROCKETS: [(f64, f64); 3] = [(8.0, 0.0007), (6.0, 0.002), (14.0, 0.0004)];

/// Uniform noise in ±`amplitude`/2, the same on every run.
fn jitter(k: usize, amplitude: f64) -> f64 {
    let x = (k as f64 * 12.9898).sin() * 43_758.545_3;
    amplitude * (x - x.floor() - 0.5)
}

/// The log of `curve`'s flight on `rocket`: its heights every 0.05 s and its accelerometer 100 times a second, gravity in.
fn flown(curve: &ThrustCurve, (weights, drag_per_m): (f64, f64), noise_m_s2: f64) -> FlightLog {
    let mass_kg = curve.average_thrust_n() / (weights * G);
    let force = |t: f64, v: f64| {
        let thrust_n = if t > curve.end_time_s() {
            0.0
        } else {
            curve.thrust_n(t)
        };
        thrust_n / mass_kg - drag_per_m * v * v.abs()
    };
    let (mut t, mut v, mut h) = (0.0, 0.0_f64, 0.0);
    let (mut trace, mut height_m) = (Vec::new(), Vec::new());
    while t < curve.end_time_s() || v > 0.0 {
        // The pad holds the rocket until its thrust beats its weight.
        let on_pad = h <= 0.0 && force(t, v) < G;
        trace.push(if on_pad { G } else { force(t, v) });
        height_m.push(h);
        if on_pad {
            v = 0.0;
        } else {
            let middle = v + 0.5 * STEP_S * (force(t, v) - G);
            let next = v + STEP_S * (force(t + 0.5 * STEP_S, middle) - G);
            h += 0.5 * STEP_S * (v + next);
            v = next;
        }
        t += STEP_S;
    }
    let top_s = PAD_S + t;
    let top_m = h;
    let sampled = |values: &[f64], every_s: f64, down: &dyn Fn(f64) -> f64, pad: f64| {
        let time: Vec<f64> = (0..)
            .map(|k| f64::from(k) * every_s)
            .take_while(|t| *t < top_s + 20.0)
            .collect();
        let read = time
            .iter()
            .map(|&t| {
                if t < PAD_S {
                    pad
                } else {
                    let k = ((t - PAD_S) / STEP_S).round() as usize;
                    values.get(k).copied().unwrap_or_else(|| down(t))
                }
            })
            .collect::<Vec<f64>>();
        (time, read)
    };
    let (time_s, altitude_m) = sampled(
        &height_m,
        0.05,
        &|t| (top_m - 15.0 * (t - top_s)).max(0.0),
        0.0,
    );
    let (accel_s, mut accel) = sampled(&trace, SAMPLE_S, &|_| G, G);
    for (k, value) in accel.iter_mut().enumerate() {
        *value += jitter(k, noise_m_s2);
    }
    FlightLog {
        format: LogFormat::GenericTable,
        logger: "invented".to_owned(),
        serial_number: None,
        firmware: None,
        flight_number: None,
        stated: Stated::default(),
        altitude_m,
        time_s,
        vertical_speed_m_s: None,
        temperature_k: None,
        battery_v: None,
        channels: vec![Channel::new(
            "Axial accel",
            Quantity::Acceleration,
            accel_s,
            accel,
        )],
        events: Vec::new(),
        notes: Vec::new(),
    }
}

/// Of 5,342 burnouts read off the accelerometer, 145 lie outside their bounds, each read early. No floor lies past the
/// truth. A bound about the trace's first least alone, as release 0.2.2's is, missed about three times as many.
#[test]
fn burnout_lies_within_its_bound_on_nearly_every_motor() {
    let curves: Vec<ThrustCurve> = Catalog::bundled()
        .unwrap()
        .motors
        .iter()
        .filter_map(|motor| {
            let (curve, text) = motor.default_curve_text()?;
            motor.thrust_curve(curve, text).ok()
        })
        .filter(|curve| (0.1..=12.0).contains(&curve.end_time_s()))
        .collect();
    let (mut given, mut outside, mut latest_s) = (0, 0, 0.0_f64);
    for curve in &curves {
        for rocket in ROCKETS {
            for noise_m_s2 in [0.07, 1.0] {
                let log = flown(curve, rocket, noise_m_s2);
                let ends_s = PAD_S + curve.end_time_s();
                let read = readings::read(&log).burnout;
                let Some(Burnout {
                    time_s,
                    bound_s,
                    method,
                    ..
                }) = read.value().copied()
                else {
                    continue;
                };
                let late_s = ends_s - time_s;
                if method == Method::LeastAfterThrust {
                    given += 1;
                    if late_s.abs() > bound_s + 1e-9 {
                        outside += 1;
                        latest_s = latest_s.max(late_s - bound_s);
                        assert!(late_s > 0.0, "read late: {read:?}, true {ends_s}");
                    }
                } else {
                    assert!(
                        late_s >= -bound_s,
                        "a floor past the truth: {read:?}, true {ends_s}"
                    );
                }
            }
        }
    }
    println!(
        "{} curves: {given} burnouts off the accelerometer, {outside} outside their bounds, by up to {latest_s:.2} s",
        curves.len()
    );
    assert_eq!((curves.len(), given, outside), (910, 5342, 145));
}
