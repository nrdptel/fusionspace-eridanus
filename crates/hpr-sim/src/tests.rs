//! Whole-flight tests: the analytic cases of M1.6 and Loft lessons L20, L24 and L25.

use std::f64::consts::PI;

use hpr_aero::Flow;
use hpr_atmos::ConstantWind;
use hpr_core::{DQuat, DVec3};

use crate::environment::Environment;
use crate::error::SimError;
use crate::events::{Direction, find_root};
use crate::flight::{EventKind, FlightSettings, Simulation, Termination, UserEvent};
use crate::rail::Rail;
use crate::recorder::{Channel, Recorder};
use crate::state::State;
use crate::testing::{
    UniformAir, analytic_environment, constant_drag, design, site, windy_environment,
};

const G: f64 = 9.806_65;

/// Valetudo (K400C), whose motor burns out at 3.26 s: the analytic cases fly it from t = 10 s.
fn valetudo(environment: Environment, settings: FlightSettings) -> Simulation {
    Simulation::new(
        &design("rocketpy-valetudo"),
        "example",
        environment,
        Rail::vertical(3.0),
        settings,
    )
    .unwrap()
}

/// Valetudo with its thrust curve taken as measured at standard sea-level pressure, so that a
/// flight in a vacuum carries the pressure term `p_ref A_e`. The design itself, like RocketPy's
/// example, gives no reference pressure and so no correction.
fn valetudo_measured_at_sea_level(
    environment: Environment,
    settings: FlightSettings,
) -> Simulation {
    let mut rocket = serde_json::to_value(design("rocketpy-valetudo")).unwrap();
    rocket["configurations"][0]["motors"][0]["motor"]["nozzle"]["reference_pressure_pa"] =
        serde_json::json!(hpr_motor::motor::STANDARD_SEA_LEVEL_PRESSURE_PA);
    Simulation::new(
        &serde_json::from_value(rocket).unwrap(),
        "example",
        environment,
        Rail::vertical(3.0),
        settings,
    )
    .unwrap()
}

fn capped(max_time_s: f64) -> FlightSettings {
    FlightSettings {
        max_time_s,
        ..FlightSettings::default()
    }
}

/// Column `name` of every row.
fn column(recorder: &Recorder, name: &str) -> Vec<f64> {
    let index = recorder
        .columns()
        .iter()
        .position(|c| c == name)
        .unwrap_or_else(|| panic!("no column {name}"));
    recorder.rows().iter().map(|row| row[index]).collect()
}

#[test]
fn vacuum_ballistic_flight_follows_the_parabola() {
    // In a vacuum under uniform gravity the center of mass follows a parabola whatever the body
    // does, and the angular momentum about it is constant. The rocket starts tumbling and spinning,
    // with the nose tip (the state's reference point) well away from the center of mass.
    let t0 = 10.0;
    let sim = valetudo(
        analytic_environment(UniformAir::vacuum(), G),
        FlightSettings::default(),
    );
    let state = State {
        position_enu_m: DVec3::new(0.0, 0.0, 500.0),
        velocity_enu_m_s: DVec3::new(30.0, -20.0, 80.0),
        attitude: DQuat::from_rotation_z(0.3)
            * DQuat::from_rotation_y(0.4)
            * DQuat::from_rotation_x(0.2),
        body_rate_rad_s: DVec3::new(0.4, -0.3, 3.0),
    };
    let mass = sim.assembly().mass_properties(t0);
    let q = state.unit_attitude();
    let cg0 = state.point_enu_m(mass.cg_m);
    let v_cg0 = state.velocity_enu_m_s + q.mul_vec3(state.body_rate_rad_s.cross(mass.cg_m));
    let h0 = q.mul_vec3(mass.inertia_kg_m2 * state.body_rate_rad_s);
    let parabola = |t: f64| {
        let tau = t - t0;
        cg0 + v_cg0 * tau - DVec3::Z * (0.5 * G * tau * tau)
    };

    let mut recorder = Recorder::new(
        vec![
            Channel::Time,
            Channel::CgPosition,
            Channel::Attitude,
            Channel::BodyRates,
        ],
        Some(0.5),
    )
    .unwrap();
    let result = sim.run_free(t0, state, &mut recorder).unwrap();
    assert_eq!(result.termination, Termination::GroundHit);

    let mut worst_position: f64 = 0.0;
    let mut worst_momentum: f64 = 0.0;
    for row in recorder.rows() {
        let cg = DVec3::new(row[1], row[2], row[3]);
        worst_position = worst_position.max((cg - parabola(row[0])).length());
        let q = DQuat::from_xyzw(row[5], row[6], row[7], row[4]);
        let rates = DVec3::new(row[8], row[9], row[10]);
        let h = q.mul_vec3(mass.inertia_kg_m2 * rates);
        worst_momentum = worst_momentum.max((h - h0).length() / h0.length());
    }

    // Apogee and ground contact on the parabola, from the ellipsoidal height of the closed form.
    let frame = sim.environment().earth.frame();
    let ground_m = frame.origin().height_m;
    let height = |t: f64| frame.geodetic_from_enu(parabola(t)).unwrap().height_m - ground_m;
    let rate = |t: f64| (height(t + 1e-4) - height(t - 1e-4)) / 2e-4;
    let apogee_guess = t0 + v_cg0.z / G;
    let apogee_s = find_root(
        rate,
        apogee_guess - 1.0,
        apogee_guess + 1.0,
        rate(apogee_guess - 1.0),
        rate(apogee_guess + 1.0),
        1e-12,
    )
    .unwrap();
    let ground_s = find_root(
        height,
        apogee_s,
        apogee_s + 60.0,
        height(apogee_s),
        height(apogee_s + 60.0),
        1e-12,
    )
    .unwrap();
    let apogee = result.event(EventKind::Apogee).unwrap().sample;
    let ground = result.event(EventKind::GroundHit).unwrap().sample;
    // Measured at the default tolerances: 1.7e-6 m over 22 s and 700 m, momentum 7.8e-7 after
    // 60 rad of spin, apogee −4.7e-7 s and ground contact 1.1e-8 s from the closed form.
    assert!(worst_position < 5e-6, "{worst_position}");
    assert!(worst_momentum < 2.5e-6, "{worst_momentum}");
    assert!((apogee.time_s - apogee_s).abs() < 1e-6);
    assert!((ground.time_s - ground_s).abs() < 1e-6);
    assert!((ground.cg_enu_m - parabola(ground_s)).length() < 5e-6);
}

#[test]
fn powered_vertical_climb_in_vacuum_integrates_the_axial_equation() {
    // Mid-burn, vertical, in a vacuum under uniform gravity, with no rotation: the nose tip's
    // velocity is v0 + ∫ ((T − m r″ − 2ṁ r′ + m̈(n − r))/m − g) dt along the axis. The integrand
    // comes here from the motor and the assembly directly, and the quadrature splits at the
    // thrust curve's knots.
    let (t0, t1) = (0.5, 3.0);
    let sim =
        valetudo_measured_at_sea_level(analytic_environment(UniformAir::vacuum(), G), capped(t1));
    let assembly = sim.assembly();
    let placed = &assembly.motors[0];
    let motor = &placed.mounted.motor;
    let h = 1e-4;
    let props = |t: f64| assembly.mass_properties(t);
    // Rates by central differences centered inside each knot interval [a, b] and extended
    // linearly to t (exact for the quadratic mass of a linear thrust segment).
    let integrand = |t: f64, a: f64, b: f64| {
        let c = t.clamp(a + h, b - h);
        let (m, r) = (props(t).mass_kg, props(t).cg_m.z);
        let r_mid = props(c).cg_m.z;
        let r2 = (props(c + h).cg_m.z - 2.0 * r_mid + props(c - h).cg_m.z) / (h * h);
        let r1 = (props(c + h).cg_m.z - props(c - h).cg_m.z) / (2.0 * h) + (t - c) * r2;
        let mdot = -motor.state(t).mass_flow_kg_s;
        let mddot =
            -(motor.state(c + h).mass_flow_kg_s - motor.state(c - h).mass_flow_kg_s) / (2.0 * h);
        let thrust = motor.thrust_at_pressure_n(t, 0.0);
        (thrust - m * r2 - 2.0 * mdot * r1 + mddot * (placed.nozzle_m.z - r)) / m - G
    };
    let mut knots: Vec<f64> = motor
        .curve()
        .times_s()
        .iter()
        .copied()
        .filter(|t| *t > t0 && *t < t1)
        .collect();
    knots.insert(0, t0);
    knots.push(t1);
    let tolerance = hpr_core::quadrature::Tolerance {
        relative: 1e-10,
        absolute: 1e-10,
        max_intervals: 4000,
    };
    let delta_v: f64 = knots
        .windows(2)
        .map(|w| {
            hpr_core::quadrature::integrate_scalar(
                |t| integrand(t, w[0], w[1]),
                w[0],
                w[1],
                tolerance,
            )
            .unwrap()
        })
        .sum();
    let v0 = 50.0;
    let state = State {
        position_enu_m: DVec3::new(0.0, 0.0, 300.0),
        velocity_enu_m_s: DVec3::new(0.0, 0.0, v0),
        attitude: DQuat::IDENTITY,
        body_rate_rad_s: DVec3::ZERO,
    };
    let result = sim.run_free(t0, state, &mut ()).unwrap();
    assert_eq!(result.termination, Termination::TimeCap);
    let end = result.final_sample.state;
    assert!(
        end.body_rate_rad_s.length() < 1e-9,
        "{:?}",
        end.body_rate_rad_s
    );
    assert!(end.velocity_enu_m_s.x.abs() + end.velocity_enu_m_s.y.abs() < 1e-9);
    let error = end.velocity_enu_m_s.z - (v0 + delta_v);
    // Measured: 4.3e-8 m/s of 185 m/s. Dropping the m̈(n − r) term alone moves it by about
    // 0.05 m/s.
    assert!(error.abs() < 1.5e-7, "{error} of {}", v0 + delta_v);
}

#[test]
fn nose_down_fall_reaches_the_closed_form_terminal_velocity() {
    // A body falling nose down through uniform air with a constant drag coefficient:
    // `v = v_t tanh(g t / v_t)`, `v_t = √(2 m g / (ρ A C_D))`.
    let t0 = 10.0;
    let cd = 0.5;
    let air = UniformAir::sea_level();
    let sim = valetudo(analytic_environment(air, G), capped(t0 + 150.0))
        .with_drag_table(constant_drag(cd));
    let mass = sim.assembly().mass_properties(t0).mass_kg;
    let area = sim.aero().reference_area_m2();
    let terminal = (2.0 * mass * G / (air.0.density_kg_m3 * area * cd)).sqrt();
    let state = State {
        position_enu_m: DVec3::new(0.0, 0.0, 40_000.0),
        velocity_enu_m_s: DVec3::ZERO,
        attitude: DQuat::from_rotation_x(PI),
        body_rate_rad_s: DVec3::ZERO,
    };
    let mut recorder = Recorder::new(vec![Channel::Time, Channel::Velocity], Some(5.0)).unwrap();
    let result = sim.run_free(t0, state, &mut recorder).unwrap();
    assert_eq!(result.termination, Termination::TimeCap);
    let times = column(&recorder, "time_s");
    let fall = column(&recorder, "velocity_up_m_s");
    let mut worst: f64 = 0.0;
    for (t, v) in times.iter().zip(&fall) {
        let expected = -terminal * (G * (t - t0) / terminal).tanh();
        worst = worst.max((v - expected).abs() / terminal);
    }
    let last = fall[fall.len() - 1];
    // Measured: 5.5e-9 of v_t; after 150 s the speed is v_t to 1e-5.
    assert!(worst < 2.5e-8, "{worst}");
    assert!(
        (-last / terminal - 1.0).abs() < 2e-5,
        "{last} vs {terminal}"
    );
}

#[test]
fn torque_free_precession_matches_eulers_solution() {
    // An axisymmetric body with no torque: the spin `ω_z` is constant and the transverse rate
    // turns in body axes at `Ω = (I_a − I_t) ω_z / I_t`; the angular momentum is fixed in the
    // launch frame.
    let t0 = 10.0;
    let sim = valetudo(
        analytic_environment(UniformAir::vacuum(), 0.0),
        capped(t0 + 3.0),
    );
    let mass = sim.assembly().mass_properties(t0);
    let inertia = mass.inertia_kg_m2;
    let (i_t, i_a) = (inertia.x_axis.x, inertia.z_axis.z);
    assert!((inertia.y_axis.y - i_t).abs() <= 1e-12 * i_t);
    assert!(inertia.x_axis.y.abs() + inertia.x_axis.z.abs() + inertia.y_axis.z.abs() <= 1e-15);
    let omega0 = DVec3::new(0.3, 0.1, 25.0);
    let spin_rate = (i_a - i_t) / i_t * omega0.z;
    let state = State {
        position_enu_m: DVec3::new(0.0, 0.0, 1000.0),
        velocity_enu_m_s: DVec3::new(0.0, 0.0, 10.0),
        attitude: DQuat::IDENTITY,
        body_rate_rad_s: omega0,
    };
    let mut recorder = Recorder::new(
        vec![Channel::Time, Channel::Attitude, Channel::BodyRates],
        Some(0.01),
    )
    .unwrap();
    let result = sim.run_free(t0, state, &mut recorder).unwrap();
    assert_eq!(result.termination, Termination::TimeCap);
    let transverse = omega0.x.hypot(omega0.y);
    let phase0 = omega0.y.atan2(omega0.x);
    let h0 = inertia * omega0;
    let (mut worst_rate, mut worst_momentum): (f64, f64) = (0.0, 0.0);
    for row in recorder.rows() {
        let tau = row[0] - t0;
        let expected = DVec3::new(
            transverse * (spin_rate * tau + phase0).cos(),
            transverse * (spin_rate * tau + phase0).sin(),
            omega0.z,
        );
        let rates = DVec3::new(row[5], row[6], row[7]);
        worst_rate = worst_rate.max((rates - expected).length());
        let q = DQuat::from_xyzw(row[2], row[3], row[4], row[1]);
        let h = q.mul_vec3(inertia * rates);
        worst_momentum = worst_momentum.max((h - h0).length() / h0.length());
    }
    // Measured at the default tolerances: 4.7e-7 rad/s (2e-8 of the spin) and a momentum drift
    // of 1.5e-6 after 75 rad of spin, about the tolerance per radian.
    assert!(worst_rate < 1.5e-6, "{worst_rate}");
    assert!(worst_momentum < 5e-6, "{worst_momentum}");
}

#[test]
fn pitch_oscillation_matches_linear_theory() {
    // At constant speed, with no drag and no gravity, a small angle of attack oscillates. With
    // `ℓᵢ` each component's lever arm aft of the center of mass and `q̄A` the dynamic pressure on
    // the reference area, `Z = q̄A Σ C_Nαᵢ`, `K₁ = q̄A Σ C_Nαᵢ ℓᵢ` and `K₂ = q̄A Σ C_Nαᵢ ℓᵢ²`.
    // The angle of attack `α` and pitch rate `θ̇` obey
    //   α̇ = −Z/(mV) α + (1 − K₁/(mV²)) θ̇,   I θ̈ = −K₁ α − K₂/V θ̇
    // (the normal force turning the path, the restoring moment, and the damping from the airspeed
    // the rotation adds at each component), whose eigenvalues give the damped frequency and decay.
    let t0 = 10.0;
    let speed = 100.0;
    let air = UniformAir::sea_level();
    let sim = valetudo(analytic_environment(air, 0.0), capped(t0 + 10.0))
        .with_drag_table(constant_drag(0.0))
        .with_event(UserEvent {
            name: "pitch rate crosses zero".to_owned(),
            direction: Direction::Either,
            function: Box::new(|sample| sample.state.body_rate_rad_s.y),
        });
    let mass = sim.assembly().mass_properties(t0);
    let (m, x_cg, inertia) = (mass.mass_kg, -mass.cg_m.z, mass.inertia_kg_m2.y_axis.y);
    let aero = sim.aero();
    let mach = speed / air.0.speed_of_sound_m_s;
    let q_area = 0.5 * air.0.density_kg_m3 * speed * speed * aero.reference_area_m2();
    let (mut z, mut k1, mut k2) = (0.0, 0.0, 0.0);
    for index in 0..aero.component_count() {
        let slope = aero
            .component_normal_force(index, &Flow::new(mach, 1e-7, 0.0))
            .unwrap()
            .slope_per_rad;
        let lever = aero.component_station_m(index, mach).unwrap() - x_cg;
        z += q_area * slope;
        k1 += q_area * slope * lever;
        k2 += q_area * slope * lever * lever;
    }
    let (a11, a12) = (-z / (m * speed), 1.0 - k1 / (m * speed * speed));
    let (a21, a22) = (-k1 / inertia, -k2 / (inertia * speed));
    let trace = a11 + a22;
    let determinant = a11 * a22 - a12 * a21;
    let damped = (determinant - 0.25 * trace * trace).sqrt();
    let period = 2.0 * PI / damped;

    let state = State {
        position_enu_m: DVec3::new(0.0, 0.0, 1000.0),
        velocity_enu_m_s: DVec3::new(0.0, 0.0, speed),
        attitude: DQuat::from_rotation_y(0.005),
        body_rate_rad_s: DVec3::ZERO,
    };
    let mut recorder = Recorder::new(vec![Channel::Time, Channel::BodyRates], Some(0.001)).unwrap();
    let result = sim.run_free(t0, state, &mut recorder).unwrap();
    let crossings: Vec<f64> = result
        .events
        .iter()
        .filter(|event| event.kind == EventKind::User(0))
        .map(|event| event.sample.time_s)
        .collect();
    assert!(crossings.len() >= 6, "{crossings:?}");
    let measured =
        2.0 * (crossings[crossings.len() - 1] - crossings[0]) / (crossings.len() - 1) as f64;

    // Decay: the largest |θ̇| in each half period falls by exp(trace/2 · period/2) per half.
    let times = column(&recorder, "time_s");
    let rates = column(&recorder, "body_rate_y_rad_s");
    let peaks: Vec<f64> = crossings
        .windows(2)
        .map(|w| {
            times
                .iter()
                .zip(&rates)
                .filter(|(t, _)| **t > w[0] && **t < w[1])
                .fold(0.0_f64, |peak, (_, r)| peak.max(r.abs()))
        })
        .collect();
    let decay = (peaks[peaks.len() - 1] / peaks[0]).ln() / (peaks.len() - 1) as f64;
    let expected_decay = 0.25 * trace * period;
    // Measured: the period 1.44965 s against 1.44954 s (8e-5), the decay 0.2% from the theory's.
    assert!((measured / period - 1.0).abs() < 3e-4);
    assert!((decay / expected_decay - 1.0).abs() < 0.01);
}

/// The measured and predicted motion of Valetudo at 100 m/s, with no drag and no gravity, on a
/// normal-force table of 1.5 times hpr's slope with its center of pressure 5 cm further aft,
/// started 0.005 rad off in pitch (`yaw` false) or in yaw.
struct TableOscillation {
    /// The measured period and its prediction, s.
    period: (f64, f64),
    /// The measured decay per half period and its prediction.
    decay: (f64, f64),
    /// The period predicted with the table's `K₁` in the path equation in place of hpr's, s.
    table_k1_in_path: f64,
    /// The decay predicted with the damping lumped at the table's center of pressure.
    lumped_decay: f64,
}

/// As `pitch_oscillation_matches_linear_theory`, with a normal-force table in place of hpr's own.
/// The table sets the static force and moment, `Z = q̄A C_Nα,T` and `K₁ = q̄A C_Nα,T (X_T − x_cg)`;
/// the damping stays hpr's, from each component's lever arm: `K₁,h = q̄A Σ C_Nαᵢ ℓᵢ` in the path
/// and `K₂ = q̄A Σ C_Nαᵢ ℓᵢ²` in the moment. So
///   α̇ = −Z/(mV) α + (1 − K₁,h/(mV²)) θ̇,   I θ̈ = −K₁ α − K₂/V θ̇.
fn table_oscillation(yaw: bool) -> TableOscillation {
    use hpr_aero::{NormalForceColumn, NormalForceTable};
    use hpr_core::interp::{Extrapolation, Interpolation, Table1D};

    let t0 = 10.0;
    let speed = 100.0;
    let air = UniformAir::sea_level();
    let own = valetudo(analytic_environment(air, 0.0), capped(t0 + 10.0))
        .with_drag_table(constant_drag(0.0));
    let mass = own.assembly().mass_properties(t0);
    let inertia = if yaw {
        mass.inertia_kg_m2.x_axis.x
    } else {
        mass.inertia_kg_m2.y_axis.y
    };
    let (m, x_cg) = (mass.mass_kg, -mass.cg_m.z);
    let aero = own.aero();
    let mach = speed / air.0.speed_of_sound_m_s;
    let q_area = 0.5 * air.0.density_kg_m3 * speed * speed * aero.reference_area_m2();
    let (mut slope_h, mut k1_h, mut k2) = (0.0, 0.0, 0.0);
    for index in 0..aero.component_count() {
        let slope = aero
            .component_normal_force(index, &Flow::new(mach, 1e-7, 0.0))
            .unwrap()
            .slope_per_rad;
        let lever = aero.component_station_m(index, mach).unwrap() - x_cg;
        slope_h += slope;
        k1_h += q_area * slope * lever;
        k2 += q_area * slope * lever * lever;
    }
    let cp_h = aero
        .normal_force(&Flow::axial(mach))
        .unwrap()
        .cp_station_m
        .unwrap();
    let (slope_t, cp_t) = (1.5 * slope_h, cp_h + 0.05);
    let flat = |value| {
        Table1D::new(
            vec![0.0, 1.0],
            vec![value, value],
            Interpolation::Linear,
            Extrapolation::Clamp,
        )
        .unwrap()
    };
    let table = NormalForceTable::new(vec![NormalForceColumn::new(0.0, flat(slope_t), flat(cp_t))])
        .unwrap();
    let sim = own
        .with_normal_force_table(table)
        .unwrap()
        .with_event(UserEvent {
            name: "body rate crosses zero".to_owned(),
            direction: Direction::Either,
            function: Box::new(move |sample| {
                let rate = sample.state.body_rate_rad_s;
                if yaw { rate.x } else { rate.y }
            }),
        });
    let (z, k1) = (q_area * slope_t, q_area * slope_t * (cp_t - x_cg));
    // The damped period and the decay per half period of the linear system.
    let solve = |a12: f64, a22: f64| {
        let (a11, a21) = (-z / (m * speed), -k1 / inertia);
        let trace = a11 + a22;
        let damped = (a11 * a22 - a12 * a21 - 0.25 * trace * trace).sqrt();
        let period = 2.0 * PI / damped;
        (period, 0.25 * trace * period)
    };
    let (period, expected_decay) = solve(1.0 - k1_h / (m * speed * speed), -k2 / (inertia * speed));
    let (table_k1_in_path, _) = solve(1.0 - k1 / (m * speed * speed), -k2 / (inertia * speed));
    let (_, lumped_decay) = solve(
        1.0 - k1 / (m * speed * speed),
        -q_area * slope_t * (cp_t - x_cg).powi(2) / (inertia * speed),
    );

    let state = State {
        position_enu_m: DVec3::new(0.0, 0.0, 1000.0),
        velocity_enu_m_s: DVec3::new(0.0, 0.0, speed),
        attitude: if yaw {
            DQuat::from_rotation_x(0.005)
        } else {
            DQuat::from_rotation_y(0.005)
        },
        body_rate_rad_s: DVec3::ZERO,
    };
    let mut recorder = Recorder::new(vec![Channel::Time, Channel::BodyRates], Some(0.001)).unwrap();
    let result = sim.run_free(t0, state, &mut recorder).unwrap();
    let crossings: Vec<f64> = result
        .events
        .iter()
        .filter(|event| event.kind == EventKind::User(0))
        .map(|event| event.sample.time_s)
        .collect();
    assert!(crossings.len() >= 6, "{crossings:?}");
    let measured =
        2.0 * (crossings[crossings.len() - 1] - crossings[0]) / (crossings.len() - 1) as f64;
    let times = column(&recorder, "time_s");
    let rates = column(
        &recorder,
        if yaw {
            "body_rate_x_rad_s"
        } else {
            "body_rate_y_rad_s"
        },
    );
    let peaks: Vec<f64> = crossings
        .windows(2)
        .map(|w| {
            times
                .iter()
                .zip(&rates)
                .filter(|(t, _)| **t > w[0] && **t < w[1])
                .fold(0.0_f64, |peak, (_, r)| peak.max(r.abs()))
        })
        .collect();
    let decay = (peaks[peaks.len() - 1] / peaks[0]).ln() / (peaks.len() - 1) as f64;
    TableOscillation {
        period: (measured, period),
        decay: (decay, expected_decay),
        table_k1_in_path,
        lumped_decay,
    }
}

#[test]
fn pitch_oscillation_follows_a_normal_force_table() {
    for yaw in [false, true] {
        let run = table_oscillation(yaw);
        let (measured, period) = run.period;
        let (decay, expected_decay) = run.decay;
        // Measured, the same in both planes: the period 1.1040774 s against 1.1040734 s (1.44965
        // s on hpr's own), 1.1044079 s with the table's `K₁` in the path; the decay −0.24376
        // against −0.24369, −0.13755 lumped.
        assert!((measured / period - 1.0).abs() < 3e-5, "yaw {yaw}");
        assert!((decay / expected_decay - 1.0).abs() < 0.01, "yaw {yaw}");
        // The test tells hpr's damping apart from the table's `K₁` in the path, and from damping
        // lumped at the table's center of pressure.
        assert!(
            (measured / run.table_k1_in_path - 1.0).abs() > 1e-4,
            "yaw {yaw}"
        );
        assert!((decay / run.lumped_decay - 1.0).abs() > 0.05, "yaw {yaw}");
    }
}

#[test]
fn a_table_of_hpr_s_own_normal_force_flies_as_hpr_does() {
    // A dense table of hpr's own whole-rocket normal force (every 0.5° and Mach 0.01), flown in a
    // crosswind, lands its apogee where hpr's own components do: the table's static force at the
    // center of mass's flow and hpr's damping from the components add up to hpr's own. What's left
    // is the table's interpolation. The same at 0°, 2° and 4° only, a RASAero II export's angles,
    // flies past 4° on the table's continuation: hpr's body lift grows as `sin² α`, the form the
    // continuation gives its nonlinear share, so it lands close too.
    let own = valetudo(windy(), FlightSettings::default());
    let aero = own.aero().clone();
    let dense: Vec<f64> = (0..=178).map(|i| 0.5 * f64::from(i)).collect();
    let apogee = |sim: Simulation| {
        sim.run(&mut ())
            .unwrap()
            .event(EventKind::Apogee)
            .unwrap()
            .sample
    };
    let own = apogee(own);
    let gap = |alphas_deg: &[f64]| {
        let tabled = apogee(
            valetudo(windy(), FlightSettings::default())
                .with_normal_force_table(own_table(&aero, alphas_deg))
                .unwrap(),
        );
        tabled.cg_enu_m - own.cg_enu_m
    };
    // Measured: 7.8 mm on a 779 m apogee dense, and 5.5 cm at 0°, 2° and 4°. At 0°, 1°, 2°, 4°,
    // 8°, 16°, 30°, 60° and 89°, every Mach 0.05, the interpolation between the wide columns put
    // it 1.18 m upwind.
    let dense_gap = gap(&dense);
    assert!(dense_gap.length() < 0.05, "{dense_gap:?}");
    let export_gap = gap(&[0.0, 2.0, 4.0]);
    assert!(export_gap.length() < 0.1, "{export_gap:?}");
}

/// Valetudo's windy environment: 5 m/s from the west.
fn windy() -> Environment {
    windy_environment(ConstantWind::new(5.0, 1.5 * PI).unwrap())
}

/// hpr's own whole-rocket normal force as the flight sums it, fin sets' force times `sin α/α`
/// (ADR-011), as a table at `alphas_deg` and every Mach 0.01 to 1.
fn own_table(aero: &hpr_aero::AeroModel, alphas_deg: &[f64]) -> hpr_aero::NormalForceTable {
    use hpr_aero::{NormalForceColumn, NormalForceTable};
    use hpr_core::interp::{Extrapolation, Interpolation, Table1D};

    let machs: Vec<f64> = (0..=100).map(|i| 0.01 * f64::from(i)).collect();
    let mut columns = Vec::new();
    for &alpha_deg in alphas_deg {
        let alpha = alpha_deg.to_radians();
        let (mut slopes, mut cps) = (Vec::new(), Vec::new());
        for &mach in &machs {
            if alpha == 0.0 {
                let force = aero.normal_force(&Flow::axial(mach)).unwrap();
                slopes.push(force.slope_per_rad);
                cps.push(force.cp_station_m.unwrap());
                continue;
            }
            let (mut force, mut moment) = (0.0, 0.0);
            let components = aero.components(&Flow::new(mach, alpha, 0.0)).unwrap();
            for (index, component) in components.iter().enumerate() {
                let scale = if index >= aero.fin_set_start() {
                    alpha.sin() / alpha
                } else {
                    1.0
                };
                force += component.normal_force.coefficient * scale;
                moment += component.normal_force.moment_m * scale;
            }
            slopes.push(force / alpha);
            cps.push(moment / force);
        }
        let table = |ys| {
            Table1D::new(
                machs.clone(),
                ys,
                Interpolation::Linear,
                Extrapolation::Clamp,
            )
            .unwrap()
        };
        columns.push(NormalForceColumn::new(alpha, table(slopes), table(cps)));
    }
    NormalForceTable::new(columns).unwrap()
}

#[test]
fn stable_rocket_weathercocks_into_crosswind() {
    // Loft lesson L20: a 3-DOF boost drifted downwind. A stable 6-DOF rocket turns into the wind
    // off the rail and flies upwind. Wind 5 m/s from the west (toward +x, east).
    let fly = |environment| {
        valetudo(environment, FlightSettings::default())
            .run(&mut ())
            .unwrap()
    };
    let calm = fly(Environment::standard(site()).unwrap());
    let windy = fly(windy_environment(ConstantWind::new(5.0, 1.5 * PI).unwrap()));
    let at = |result: &crate::flight::FlightResult, kind| result.event(kind).unwrap().sample;
    let calm_apogee = at(&calm, EventKind::Apogee);
    let windy_apogee = at(&windy, EventKind::Apogee);
    let burnout = at(&windy, EventKind::Burnout);
    let axis_east = burnout.state.unit_attitude().mul_vec3(DVec3::Z).x;
    // As `docs/physics/flight.md` and the glossary give them, tip-off flown: calm −0.95 m (the
    // Earth's turn), windy −70.5 m, the axis 0.103 west of vertical at burnout.
    let (calm_m, windy_m) = (calm_apogee.cg_enu_m.x, windy_apogee.cg_enu_m.x);
    assert!((calm_m + 0.95).abs() < 0.05, "{calm_m} m");
    assert!((windy_m + 70.5).abs() < 0.5, "{windy_m} m");
    assert!((axis_east + 0.103).abs() < 0.002, "{axis_east}");
}

#[test]
fn repeated_runs_are_bit_identical() {
    // Loft lesson L24: `simulate()` mutated its inputs, so repeated runs differed. The same
    // simulation run twice, and a second one built the same way, give the same bits.
    let build = || {
        valetudo(
            windy_environment(ConstantWind::new(4.0, 1.0).unwrap()),
            capped(40.0),
        )
    };
    let record = |sim: &Simulation| {
        let mut recorder = Recorder::new(Channel::ALL.to_vec(), None).unwrap();
        let result = sim.run(&mut recorder).unwrap();
        let bits: Vec<Vec<u64>> = recorder
            .rows()
            .iter()
            .map(|row| row.iter().map(|v| v.to_bits()).collect())
            .collect();
        (bits, result)
    };
    let sim = build();
    let first = record(&sim);
    let second = record(&sim);
    let third = record(&build());
    assert!(first.0.len() > 100);
    assert_eq!(first.0, second.0);
    assert_eq!(first.0, third.0);
    assert_eq!(first.1, second.1);
    assert_eq!(first.1, third.1);
}

#[test]
fn termination_reason_distinguishes_no_liftoff_time_cap_and_step_limit() {
    // Loft lesson L25: every stop before the time cap was called "step budget", even a rocket that
    // never lifted off.
    let rocket = design("rocketpy-valetudo");
    let fly = |rail: Rail, settings: FlightSettings| {
        Simulation::new(
            &rocket,
            "example",
            Environment::standard(site()).unwrap(),
            rail,
            settings,
        )
        .unwrap()
        .run(&mut ())
        .unwrap()
    };
    let rail = Rail::vertical(3.0);
    // Friction needs a normal force: on a rail 30° from vertical, the weight's share across the rail.
    let stuck = Rail {
        elevation_rad: PI / 3.0,
        friction_coefficient: 20.0,
        ..rail
    };
    let normal = fly(rail, FlightSettings::default());
    assert_eq!(normal.termination, Termination::GroundHit);
    let no_liftoff = fly(stuck, FlightSettings::default());
    assert_eq!(no_liftoff.termination, Termination::NoLiftoff);
    assert!(no_liftoff.event(EventKind::Liftoff).is_none());
    assert_eq!(no_liftoff.final_sample.state.velocity_enu_m_s, DVec3::ZERO);
    let capped_flight = fly(rail, capped(5.0));
    assert_eq!(capped_flight.termination, Termination::TimeCap);
    assert_eq!(capped_flight.final_sample.time_s, 5.0);
    let limited = fly(
        rail,
        FlightSettings {
            step_limit: 40,
            ..FlightSettings::default()
        },
    );
    assert_eq!(limited.termination, Termination::StepLimit);
    assert!(limited.final_sample.time_s < normal.final_sample.time_s);
    // A rail far longer than the burn: the rocket coasts to a stop on it and settles back.
    let stalled = fly(Rail::vertical(2000.0), FlightSettings::default());
    assert_eq!(stalled.termination, Termination::StalledOnRail);
    let kinds: Vec<EventKind> = stalled.events.iter().map(|e| e.kind).collect();
    assert_eq!(kinds, [EventKind::Liftoff, EventKind::Burnout]);
    assert_eq!(stalled.final_sample.state.velocity_enu_m_s, DVec3::ZERO);
}

#[test]
fn a_calm_vertical_flight_falls_tail_first_and_lands() {
    // With no wind and no Earth rotation the rocket stops at apogee pointing up and falls tail
    // first. The fins' normal force must vanish for that axial flow; a force linear in α would
    // stay large at α = π and flip direction with rounding noise, collapsing the step size.
    use hpr_core::earth::{Earth, EarthRotation, GravityModel};
    use hpr_core::gravity::NormalGravity;
    let earth = Earth::new(
        NormalGravity::wgs84(),
        site(),
        GravityModel::Ellipsoidal,
        EarthRotation::Ignore,
    )
    .unwrap();
    let environment = Environment::new(
        earth,
        hpr_atmos::AtmosphereModel::default(),
        ConstantWind::calm(),
    );
    let result = valetudo(environment, FlightSettings::default())
        .run(&mut ())
        .unwrap();
    assert_eq!(result.termination, Termination::GroundHit);
    assert!(result.stats.evaluations < 20_000, "{:?}", result.stats);
}

#[test]
fn burnout_is_recorded_when_an_event_ends_the_step_on_it() {
    // A user event whose root is exactly the burnout stop time ends the step there as an event.
    let sim = valetudo(Environment::standard(site()).unwrap(), capped(20.0));
    let burnout_s = sim.assembly().motors[0].mounted.motor.burnout_time_s();
    let sim = sim.with_event(UserEvent {
        name: "burnout clock".to_owned(),
        direction: Direction::Rising,
        function: Box::new(move |sample| sample.time_s - burnout_s),
    });
    let result = sim.run(&mut ()).unwrap();
    let burnouts: Vec<f64> = result
        .events
        .iter()
        .filter(|e| e.kind == EventKind::Burnout)
        .map(|e| e.sample.time_s)
        .collect();
    let user: Vec<f64> = result
        .events
        .iter()
        .filter(|e| e.kind == EventKind::User(0))
        .map(|e| e.sample.time_s)
        .collect();
    assert_eq!(burnouts.len(), 1, "{:?}", result.events);
    assert_eq!(user.len(), 1);
    assert!(
        (user[0] - burnouts[0]).abs() < 1e-9,
        "{user:?} {burnouts:?}"
    );
}

#[test]
fn observer_errors_stop_the_flight_and_bad_starts_are_refused() {
    struct Quitter;
    impl crate::recorder::Observer for Quitter {
        fn step(&mut self, step: &dyn crate::recorder::FlightStep) -> Result<(), SimError> {
            if step.end_s() > 2.0 {
                Err(SimError::Domain {
                    what: "observer stop",
                    value: step.end_s(),
                })
            } else {
                Ok(())
            }
        }
    }
    let sim = valetudo(
        Environment::standard(site()).unwrap(),
        FlightSettings::default(),
    );
    let error = sim.run(&mut Quitter).unwrap_err();
    assert!(
        matches!(error, SimError::Domain { what: "observer stop", value } if value > 2.0),
        "{error:?}"
    );
    let state = State {
        position_enu_m: DVec3::new(0.0, 0.0, 100.0),
        velocity_enu_m_s: DVec3::ZERO,
        attitude: DQuat::IDENTITY,
        body_rate_rad_s: DVec3::ZERO,
    };
    assert!(sim.run_free(-1.0, state, &mut ()).is_err());
    let underground = State {
        position_enu_m: DVec3::new(0.0, 0.0, -5.0),
        ..state
    };
    assert!(sim.run_free(10.0, underground, &mut ()).is_err());
}

#[test]
fn rk4_and_dormand_prince_fly_the_same_trajectory() {
    let fly = |method| {
        let settings = FlightSettings {
            method,
            ..FlightSettings::default()
        };
        valetudo(
            windy_environment(ConstantWind::new(3.0, 0.5).unwrap()),
            settings,
        )
        .run(&mut ())
        .unwrap()
    };
    let adaptive = fly(crate::integrator::Method::default());
    let fixed = fly(crate::integrator::Method::Rk4 { step_s: 0.002 });
    assert_eq!(fixed.termination, Termination::GroundHit);
    let apogee = |r: &crate::flight::FlightResult| r.event(EventKind::Apogee).unwrap().sample;
    let (a, b) = (apogee(&adaptive), apogee(&fixed));
    // Measured: 1.2e-5 m and 2.1e-7 s, Dormand–Prince's own error at its tolerance; RK4 gives the
    // same apogee at 2, 1 and 0.5 ms. Before motors were evaluated inside their burn at the
    // interval ends, RK4 converged at first order (5.1 mm at 2 ms).
    assert!((a.height_above_ground_m - b.height_above_ground_m).abs() < 4e-5);
    assert!((a.time_s - b.time_s).abs() < 1e-6);
    assert!((a.cg_enu_m - b.cg_enu_m).length() < 4e-5);
}

#[test]
fn a_recorder_is_cleared_between_flights_and_simulations_are_shareable() {
    fn shareable<T: Send + Sync>() {}
    shareable::<Simulation>();
    shareable::<Recorder>();
    shareable::<Environment>();
    assert!(Recorder::new(vec![Channel::Time], Some(0.0)).is_err());
    // A channel listed twice would name two columns alike, which Parquet readers refuse.
    let twice = std::iter::once(Channel::Time).chain(Channel::ALL.iter().copied());
    assert!(matches!(
        Recorder::new(twice.collect(), None),
        Err(SimError::Unsupported { what }) if what.contains("listed twice")
    ));
    // Nor may two different channels share a column name.
    let columns = Recorder::new(Channel::ALL.to_vec(), None)
        .unwrap()
        .columns();
    let unique: std::collections::BTreeSet<_> = columns.iter().collect();
    assert_eq!(unique.len(), columns.len());
    let sim = valetudo(Environment::standard(site()).unwrap(), capped(8.0));
    let mut recorder = Recorder::new(vec![Channel::Time], Some(0.1)).unwrap();
    sim.run(&mut recorder).unwrap();
    let first = recorder.rows().to_vec();
    recorder.clear();
    sim.run(&mut recorder).unwrap();
    assert_eq!(recorder.rows(), first);
    let times = column(&recorder, "time_s");
    assert!(times.windows(2).all(|w| w[1] > w[0]), "no repeated times");
}

#[test]
fn flight_events_come_in_order_and_the_recorder_keeps_its_interval() {
    let sim = valetudo(
        Environment::standard(site()).unwrap(),
        FlightSettings::default(),
    );
    let mut recorder =
        Recorder::new(vec![Channel::Time, Channel::HeightAboveGround], Some(0.25)).unwrap();
    let result = sim.run(&mut recorder).unwrap();
    let kinds: Vec<EventKind> = result.events.iter().map(|event| event.kind).collect();
    assert_eq!(
        kinds,
        [
            EventKind::Liftoff,
            EventKind::RailExit,
            EventKind::Burnout,
            EventKind::Apogee,
            EventKind::GroundHit
        ]
    );
    let times = column(&recorder, "time_s");
    assert!(times.windows(2).all(|w| w[1] >= w[0]));
    let event_times: Vec<f64> = result.events.iter().map(|e| e.sample.time_s).collect();
    for t in &times {
        let on_grid = ((t / 0.25).round() * 0.25 - t).abs() < 1e-12;
        assert!(on_grid || event_times.contains(t), "{t}");
    }
    let apogee = result.event(EventKind::Apogee).unwrap().sample;
    let heights = column(&recorder, "height_above_ground_m");
    assert!(
        heights
            .iter()
            .all(|h| *h <= apogee.height_above_ground_m + 1e-9)
    );
    assert!(apogee.vertical_speed_m_s.abs() < 1e-6);
    let ground = result.event(EventKind::GroundHit).unwrap().sample;
    assert!(ground.height_above_ground_m.abs() < 1e-6);
}

#[test]
fn a_flight_on_a_drag_table_flies_through_mach_1() {
    // The normal force covers Mach 0 to 5 since M1.8a, so with a drag table in place of the
    // buildup the same rocket passes Mach 1 and lands.
    struct Fastest(f64);
    impl crate::recorder::Observer for Fastest {
        fn step(&mut self, step: &dyn crate::recorder::FlightStep) -> Result<(), SimError> {
            self.0 = self.0.max(step.sample(step.end_s())?.mach);
            Ok(())
        }
    }
    let sim = Simulation::new(
        &design("synthetic-54mm-three-fin"),
        "i175",
        Environment::standard(site()).unwrap(),
        Rail::vertical(2.0),
        FlightSettings::default(),
    )
    .unwrap()
    .with_drag_table(constant_drag(0.5));
    let mut fastest = Fastest(0.0);
    let result = sim.run(&mut fastest).unwrap();
    assert_eq!(result.termination, Termination::GroundHit);
    assert!((1.05..1.6).contains(&fastest.0), "{}", fastest.0);
}

/// A drag coefficient that reads high flies lower and slower: with the drag scaled up the apogee,
/// the top speed and the peak dynamic pressure all come out lower, and scaled down, higher. So a
/// positive drag error, HPR Sim's drag above a reference's, reads an apogee too low, the side
/// that flatters an apogee ceiling, and a max q too low. The drag guide marks that side by this
/// test. Flown on a rocket that passes Mach 1 and on one that stays below it.
#[test]
fn a_higher_drag_reads_a_lower_apogee() {
    use crate::metrics::{FlightMetrics, FlightSummary};
    let fly = |name: &str, motor: &str, scale: f64| -> FlightSummary {
        let sim = Simulation::new(
            &design(name),
            motor,
            Environment::standard(site()).unwrap(),
            Rail::vertical(3.0),
            FlightSettings::default(),
        )
        .unwrap()
        .with_drag_scale(scale)
        .unwrap();
        let mut metrics = FlightMetrics::new();
        let result = sim.run(&mut metrics).unwrap();
        metrics.summary(&result, sim.environment()).unwrap()
    };
    for (name, motor) in [
        ("synthetic-54mm-three-fin", "i175"),
        ("rocketpy-valetudo", "example"),
    ] {
        let read = |scale: f64| {
            let summary = fly(name, motor, scale);
            // The first rocket passes Mach 1 at every scale and the second stays below it.
            let top = summary.max_mach.unwrap().value;
            assert_eq!(
                top > 1.0,
                name == "synthetic-54mm-three-fin",
                "{name}: Mach {top}"
            );
            [
                summary.apogee.unwrap().gain_m.unwrap(),
                summary.max_speed_m_s.unwrap().value,
                summary.max_dynamic_pressure_pa.unwrap().value,
            ]
        };
        let (low, plain, high) = (read(0.9), read(1.0), read(1.1));
        for at in 0..3 {
            assert!(
                high[at] < plain[at],
                "{name} {at}: {} {}",
                high[at],
                plain[at]
            );
            assert!(
                low[at] > plain[at],
                "{name} {at}: {} {}",
                low[at],
                plain[at]
            );
        }
    }
}

#[test]
fn a_supersonic_flight_flies_on_the_drag_buildup() {
    // The drag buildup covers Mach 0 to 5 since M1.8b1 (ADR-028), so the same rocket on its own
    // drag passes Mach 1 and lands, slower than on a constant 0.5, since its own drag rises
    // through Mach 1.
    struct Fastest(f64);
    impl crate::recorder::Observer for Fastest {
        fn step(&mut self, step: &dyn crate::recorder::FlightStep) -> Result<(), SimError> {
            self.0 = self.0.max(step.sample(step.end_s())?.mach);
            Ok(())
        }
    }
    let sim = Simulation::new(
        &design("synthetic-54mm-three-fin"),
        "i175",
        Environment::standard(site()).unwrap(),
        Rail::vertical(2.0),
        FlightSettings::default(),
    )
    .unwrap();
    let mut fastest = Fastest(0.0);
    let result = sim.run(&mut fastest).unwrap();
    assert_eq!(result.termination, Termination::GroundHit);
    let on_table = {
        let mut table = Fastest(0.0);
        Simulation::new(
            &design("synthetic-54mm-three-fin"),
            "i175",
            Environment::standard(site()).unwrap(),
            Rail::vertical(2.0),
            FlightSettings::default(),
        )
        .unwrap()
        .with_drag_table(constant_drag(0.5))
        .run(&mut table)
        .unwrap();
        table.0
    };
    // Measured: Mach 1.065 on the buildup against 1.192 on the table.
    assert!((fastest.0 - 1.065).abs() < 0.005, "{}", fastest.0);
    assert!(
        fastest.0 < on_table - 0.05,
        "{} against {on_table}",
        fastest.0
    );
}

/// Tube fins fly (M2.2e9, ADR-099): six 20 mm tubes 0.1 m long at the foot of the synthetic
/// 54 mm rocket's airframe. On a constant drag coefficient of 3 it stays below Mach 0.8 and lands.
/// On its own drag buildup it reaches Mach 0.8, where the tube-fin model refuses, and the flight
/// stops with that error, not a panic.
#[test]
fn tube_fins_fly_below_mach_0_8_and_stop_the_flight_past_it() {
    struct Fastest(f64);
    impl crate::recorder::Observer for Fastest {
        fn step(&mut self, step: &dyn crate::recorder::FlightStep) -> Result<(), SimError> {
            self.0 = self.0.max(step.sample(step.end_s())?.mach);
            Ok(())
        }
    }
    let material =
        serde_json::json!({ "name": "test", "density": { "kind": "bulk", "kg_m3": 700.0 } });
    let tubes = serde_json::json!({
        "id": "tube-fins",
        "part": { "tube_fin_set": {
            "count": 6, "length_m": 0.1, "outer_radius_m": 0.02, "thickness_m": 0.0005,
            "material": material } },
        "position": { "from": "bottom", "aft_offset_m": 0.0 }
    });
    let mut rocket = serde_json::to_value(design("synthetic-54mm-three-fin")).unwrap();
    rocket["stages"][0]["components"][1]["children"]
        .as_array_mut()
        .unwrap()
        .push(tubes);
    let simulation = || {
        Simulation::new(
            &serde_json::from_value(rocket.clone()).unwrap(),
            "i175",
            Environment::standard(site()).unwrap(),
            Rail::vertical(2.0),
            FlightSettings::default(),
        )
        .unwrap()
    };
    assert_eq!(simulation().aero().tube_fin_sets().len(), 1);
    // Measured: Mach 0.625.
    let mut slow = Fastest(0.0);
    let landed = simulation()
        .with_drag_table(constant_drag(3.0))
        .run(&mut slow)
        .unwrap();
    assert_eq!(landed.termination, Termination::GroundHit);
    assert!((slow.0 - 0.625).abs() < 0.005, "{}", slow.0);
    let mut fast = Fastest(0.0);
    let error = simulation().run(&mut fast).unwrap_err();
    assert!(
        matches!(
            error,
            SimError::Aero(hpr_aero::AeroError::Mach { limit, model, .. })
                if limit == 0.8 && model == "the tube-fin model"
        ),
        "{error}"
    );
    assert!(fast.0 < 0.8 && fast.0 > 0.79, "{}", fast.0);
}

/// Pods fly (M1.13c1, ADR-092): three pods on Valetudo's tube, each a cone 10 mm in radius on a
/// tube, 70 mm from the axis. Their cones' normal force damps the roll by
/// `C_lp = −2 N C_Nα ρ²/d²`, so the canted fins spin the rocket to a slower balance, by the ratio
/// of the airframe's damping to the whole's.
#[test]
fn pods_damp_the_spin_of_canted_fins_by_their_cones() {
    let (t0, speed, cant) = (10.0, 100.0, 1f64.to_radians());
    let air = UniformAir::sea_level();
    let material =
        serde_json::json!({ "name": "test", "density": { "kind": "bulk", "kg_m3": 1000.0 } });
    let pods = serde_json::json!({
        "id": "pods",
        "part": { "pod_set": { "count": 3, "radial_offset_m": 0.07, "angle_rad": 0.2 } },
        "position": { "from": "top", "aft_offset_m": 0.3 },
        "children": [
            { "id": "pod-nose", "part": { "nose_cone": {
                "shape": { "kind": "conical" }, "length_m": 0.05, "base_radius_m": 0.01,
                "wall": { "kind": "filled" }, "shoulder": null, "material": material } } },
            { "id": "pod-tube", "part": { "body_tube": {
                "length_m": 0.2, "outer_radius_m": 0.01, "thickness_m": 0.001,
                "material": material } } }
        ]
    });
    let mut rocket = serde_json::to_value(design("rocketpy-valetudo")).unwrap();
    rocket["stages"][0]["components"][1]["children"][1]["part"]["fin_set"]["cant_rad"] =
        serde_json::json!(cant);
    let bare = rocket.clone();
    rocket["stages"][0]["components"][1]["children"]
        .as_array_mut()
        .unwrap()
        .push(pods);
    let simulation = |rocket: serde_json::Value| {
        Simulation::new(
            &serde_json::from_value(rocket).unwrap(),
            "example",
            analytic_environment(air, 0.0),
            Rail::vertical(3.0),
            capped(t0 + 12.0),
        )
        .unwrap()
        .with_drag_table(constant_drag(0.0))
    };
    let (sim, bare) = (simulation(rocket), simulation(bare));
    let mach = speed / air.0.speed_of_sound_m_s;
    let (with, without) = (
        sim.aero().roll(mach).unwrap(),
        bare.aero().roll(mach).unwrap(),
    );
    // By hand: each cone's slope is `2 (0.01/0.04045)²` on Valetudo's 80.9 mm reference.
    let slope = 2.0 * (0.01_f64 / 0.04045).powi(2);
    let pods_damping = -2.0 * 3.0 * slope * 0.07 * 0.07 / (0.0809 * 0.0809);
    assert!(
        (with.damping - without.damping - pods_damping).abs() < 1e-12 * pods_damping.abs(),
        "{} against {pods_damping}",
        with.damping - without.damping
    );
    assert_eq!(with.forcing, without.forcing);
    let p_bare = bare.aero().steady_roll_rate_rad_s(mach, speed).unwrap();
    let p_eq = p_bare * without.damping / (without.damping + pods_damping);
    let steady = sim.aero().steady_roll_rate_rad_s(mach, speed).unwrap();
    assert!(
        ((steady - p_eq) / p_eq).abs() < 1e-12,
        "{steady} against {p_eq}"
    );

    let state = State {
        position_enu_m: DVec3::new(0.0, 0.0, 1000.0),
        velocity_enu_m_s: DVec3::new(0.0, 0.0, speed),
        attitude: DQuat::IDENTITY,
        body_rate_rad_s: DVec3::ZERO,
    };
    let mut recorder = Recorder::new(vec![Channel::Time, Channel::BodyRates], Some(0.001)).unwrap();
    sim.run_free(t0, state, &mut recorder).unwrap();
    let last = *column(&recorder, "body_rate_z_rad_s").last().unwrap();
    assert!(
        p_eq < 0.0 && ((last - p_eq) / p_eq).abs() < 1e-6,
        "{last} against {p_eq}"
    );
}

/// M1.8's roll bullet: canted fins spin the rocket to the roll rate where their forcing and their
/// damping balance. At constant speed, with no drag and no gravity and the axis along the flight,
/// the roll obeys `I ṗ = q A d (C_l0 + C_lp p d/2V)`, so `p` rises as `p_eq (1 − e^(−kt))`. For a
/// trapezoid in subsonic flow the fin's slope cancels between the two (Barrowman 1967 eq. 3-35
/// and 3-48, Niskanen 2009 eq. 3.73 with the fin's own slope in both):
/// `p_eq = −δ V A_fin (r_t + y_MAC) k_T(B) / (k_R(B) Σ)`, with `Σ = ∫ξ² c dξ` (Niskanen eq. 3.70),
/// and `k = q N a Σ k_R(B)/(V I)`, `a` the fin's slope per unit of its area (Barrowman eq. 3-6).
/// Positive cant turns fin 0's leading edge toward `−y_B`, so the rocket rolls toward `−z_B`.
#[test]
fn canted_fins_spin_to_the_analytic_balance() {
    let (t0, speed, cant) = (10.0, 100.0, 1f64.to_radians());
    let air = UniformAir::sea_level();
    let mut rocket = serde_json::to_value(design("rocketpy-valetudo")).unwrap();
    rocket["stages"][0]["components"][1]["children"][1]["part"]["fin_set"]["cant_rad"] =
        serde_json::json!(cant);
    let sim = Simulation::new(
        &serde_json::from_value(rocket).unwrap(),
        "example",
        analytic_environment(air, 0.0),
        Rail::vertical(3.0),
        capped(t0 + 12.0),
    )
    .unwrap()
    .with_drag_table(constant_drag(0.0));

    // The closed forms for Valetudo's three trapezoidal fins.
    let (c_r, c_t, s, x_t, n) = (0.058, 0.018, 0.077, 0.04, 3.0);
    let aero = sim.aero();
    let set = &aero.fin_sets()[0];
    assert_eq!(set.cant_rad, cant);
    let r = set.body_radius_m;
    let area = 0.5 * s * (c_r + c_t);
    let y_mac = s * (c_r + 2.0 * c_t) / (3.0 * (c_r + c_t));
    let sigma = 0.5 * (c_r + c_t) * r * r * s
        + (c_r + 2.0 * c_t) / 3.0 * r * s * s
        + (c_r + 3.0 * c_t) / 12.0 * s * s * s;
    let k_t = hpr_aero::roll_forcing_interference(s, r).unwrap();
    let k_r = hpr_aero::roll_damping_interference(s, r, c_t / c_r).unwrap();
    let p_eq = -cant * speed * area * (r + y_mac) * k_t / (k_r * sigma);
    let mach = speed / air.0.speed_of_sound_m_s;
    let beta = (1.0 - mach * mach).sqrt();
    let midchord = ((x_t + 0.5 * c_t - 0.5 * c_r) / s).atan();
    let f = beta * s * s / (area * midchord.cos());
    let per_area = 2.0 * PI * s * s / area / (1.0 + (1.0 + f * f).sqrt());
    let q = 0.5 * air.0.density_kg_m3 * speed * speed;
    let inertia = sim.assembly().mass_properties(t0).inertia_kg_m2.z_axis.z;
    let k = q * n * per_area * sigma * k_r / (speed * inertia);
    let steady = aero.steady_roll_rate_rad_s(mach, speed).unwrap();
    assert!(
        ((steady - p_eq) / p_eq).abs() < 1e-12,
        "{steady} against {p_eq}"
    );
    // The guide's worked example (docs/physics/aero.md, Roll: forcing and damping).
    assert!(
        (k_t - 0.935).abs() < 5e-4 && (k_r - 1.228).abs() < 5e-4,
        "{k_t} {k_r}"
    );
    assert!(
        (p_eq + 16.948).abs() < 5e-4 && (1.0 / k - 0.476).abs() < 5e-4,
        "{p_eq} {k}"
    );

    let state = State {
        position_enu_m: DVec3::new(0.0, 0.0, 1000.0),
        velocity_enu_m_s: DVec3::new(0.0, 0.0, speed),
        attitude: DQuat::IDENTITY,
        body_rate_rad_s: DVec3::ZERO,
    };
    let mut recorder = Recorder::new(vec![Channel::Time, Channel::BodyRates], Some(0.001)).unwrap();
    sim.run_free(t0, state, &mut recorder).unwrap();
    let times = column(&recorder, "time_s");
    let rates = column(&recorder, "body_rate_z_rad_s");
    // Settled: over 20 time constants on, within 1e-6 of the balance. Measured: −16.948242838
    // rad/s against −16.948242838 (1e-11), and 2e-10 one time constant in.
    assert!(12.0 * k > 20.0, "k = {k}");
    let last = *rates.last().unwrap();
    assert!(
        p_eq < 0.0 && ((last - p_eq) / p_eq).abs() < 1e-6,
        "{last} against {p_eq}"
    );
    // On the way: one time constant in, `1 − 1/e` of the way, sampled at the nearest millisecond.
    let at = t0 + 1.0 / k;
    let i = times
        .iter()
        .position(|&t| t >= at)
        .unwrap_or(times.len() - 1);
    let want = p_eq * (1.0 - (-k * (times[i] - t0)).exp());
    assert!(
        ((rates[i] - want) / p_eq).abs() < 1e-5,
        "{} against {want}",
        rates[i]
    );
    // No pitch or yaw appears.
    for axis in ["body_rate_x_rad_s", "body_rate_y_rad_s"] {
        assert!(
            column(&recorder, axis).iter().all(|w| w.abs() < 1e-9),
            "{axis}"
        );
    }
}

/// The observers' evaluations, shared within a step (each time evaluated once, the end state taken
/// from the integrator's last evaluation and the start from the step before's when it is that
/// state), change no output bit: the flight metrics and every recorded channel match the path that
/// evaluates every instant afresh. Flown in a crosswind past Mach 1; to the ground under a drogue
/// and a main that open over time, so a canopy's drag changes within a step; on the fixed-step RK4,
/// whose dense output is cubic; held on the pad, where the state repeats at other times; and as a
/// two-stage stack.
#[test]
fn shared_step_evaluations_change_no_output_bit() {
    use crate::flight::STEP_MEMO_OFF;
    use crate::metrics::FlightMetrics;
    use crate::recovery::{CanopyType, Device, DeviceDrag, Inflation};
    use crate::{Method, Trigger};
    /// Turns the shared path off for its life, and back on even if the flight panics.
    struct Fresh;
    impl Fresh {
        fn new() -> Self {
            STEP_MEMO_OFF.with(|off| off.set(true));
            Fresh
        }
    }
    impl Drop for Fresh {
        fn drop(&mut self) {
            STEP_MEMO_OFF.with(|off| off.set(false));
        }
    }
    let read = |sim: &Simulation, every_s: f64| -> (String, String, Vec<u64>) {
        let mut metrics = FlightMetrics::new();
        let result = sim.run(&mut metrics).unwrap();
        let summary = metrics.summary(&result, sim.environment()).unwrap();
        let mut recorder = Recorder::new(Channel::ALL.to_vec(), Some(every_s)).unwrap();
        sim.run(&mut recorder).unwrap();
        let bits = recorder
            .rows()
            .iter()
            .flatten()
            .map(|v| v.to_bits())
            .collect();
        (format!("{metrics:?}"), format!("{summary:?}"), bits)
    };
    let flight = |name: &str, motor: &str, method: Method| {
        Simulation::new(
            &design(name),
            motor,
            windy_environment(ConstantWind::new(6.0, 4.0).unwrap()),
            Rail::vertical(3.0),
            FlightSettings {
                method,
                ..FlightSettings::default()
            },
        )
        .unwrap()
    };
    let canopy = |name: &str, diameter_m: f64, trigger: Trigger, lag_s: f64| {
        Device::new(
            name,
            DeviceDrag::canopy(CanopyType::FlatCircular, diameter_m),
            trigger,
        )
        .with_lag_s(lag_s)
        .with_inflation(Inflation::knacke(CanopyType::FlatCircular).unwrap())
    };
    let recovered = flight("rocketpy-valetudo", "example", Method::default())
        .with_recovery(vec![
            canopy("drogue", 0.6, Trigger::Apogee, 0.5).with_release_by(1),
            canopy(
                "main",
                2.4,
                Trigger::Altitude {
                    height_above_ground_m: 150.0,
                },
                1.0,
            ),
        ])
        .unwrap();
    let flights = [
        (
            "past Mach 1",
            flight("synthetic-54mm-three-fin", "i175", Method::default()),
            0.01,
        ),
        (
            "Valetudo",
            flight("rocketpy-valetudo", "example", Method::default()),
            0.01,
        ),
        ("opening canopies", recovered, 0.01),
        (
            "RK4",
            flight("rocketpy-valetudo", "example", Method::Rk4 { step_s: 0.01 }),
            0.01,
        ),
        // The pad holds the state still to the bit while the thrust rises, so an evaluation there
        // can be asked again at another time with the same state: 1 ms steps, sampled inside them.
        (
            "on the pad, sampled inside its steps",
            Simulation::new(
                &design("rocketpy-valetudo"),
                "example",
                windy_environment(ConstantWind::new(6.0, 4.0).unwrap()),
                Rail::vertical(3.0),
                FlightSettings {
                    method: Method::Rk4 { step_s: 0.001 },
                    max_time_s: 0.5,
                    ..FlightSettings::default()
                },
            )
            .unwrap(),
            0.0003,
        ),
        (
            "two stages",
            flight(
                "synthetic-two-stage-75mm-54mm",
                "j760-i175",
                Method::default(),
            ),
            0.01,
        ),
    ];
    for (name, sim, every_s) in &flights {
        let shared = read(sim, *every_s);
        let fresh = {
            let _fresh = Fresh::new();
            read(sim, *every_s)
        };
        assert!(!shared.2.is_empty(), "{name}: nothing recorded");
        assert_eq!(shared.0, fresh.0, "{name}: metrics");
        assert_eq!(shared.1, fresh.1, "{name}: summary");
        assert!(shared.2 == fresh.2, "{name}: recorded channels differ");
    }
}

/// A structure's mass scale changes the structure's mass and inertia and nothing else: a scale of
/// one flies bit for bit the same, more mass is slower off the motor (and on this light, fast rocket
/// higher, carrying further against drag: mass has an apogee's optimum, so speed is what's pinned),
/// and a scale that can't be one is refused.
#[test]
fn a_structure_mass_scale_scales_the_mass_it_says() {
    let design = design("synthetic-54mm-three-fin");
    let motor = "i175";
    let simulation = || {
        Simulation::new(
            &design,
            motor,
            Environment::standard(site()).unwrap(),
            Rail::vertical(3.0),
            FlightSettings::default(),
        )
        .unwrap()
    };
    let fly = |sim: Simulation| {
        let mut metrics = crate::metrics::FlightMetrics::new();
        let result = sim.run(&mut metrics).unwrap();
        metrics
            .summary(&result, sim.environment())
            .unwrap()
            .max_speed_m_s
            .unwrap()
            .value
    };
    let flown = fly(simulation());
    let at_one = fly(simulation().with_structure_mass_scale(1.0).unwrap());
    assert_eq!(flown.to_bits(), at_one.to_bits());
    let heavier = fly(simulation().with_structure_mass_scale(1.1).unwrap());
    let lighter = fly(simulation().with_structure_mass_scale(0.9).unwrap());
    assert!(
        heavier < flown && flown < lighter,
        "{heavier} {flown} {lighter}"
    );

    let plain = simulation();
    let structure = plain.assembly().layout.structure.mass_kg;
    let inertia = plain.assembly().layout.structure.inertia_kg_m2;
    let scaled = simulation().with_structure_mass_scale(1.25).unwrap();
    let layout = &scaled.assembly().layout.structure;
    assert_eq!(layout.mass_kg, structure * 1.25);
    assert_eq!(layout.inertia_kg_m2, inertia * 1.25);
    assert_eq!(layout.cg_m, plain.assembly().layout.structure.cg_m);

    for bad in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert!(matches!(
            simulation().with_structure_mass_scale(bad),
            Err(SimError::Domain {
                what: "structure mass scale",
                ..
            })
        ));
    }
}

// Thrust and mass histories given from outside (M2.3c11, ADR-349).

/// Valetudo from t = 10 s, long after its motor burned out, rising at 50 m/s with its axis
/// vertical in a vacuum under uniform gravity, flown on a constant thrust history and a mass
/// falling at a constant rate with its center of mass moving aft at a constant rate. With no
/// rotation and no air, the nose tip's acceleration along the axis is `(F − 2ṁ r′)/m − g`
/// (`docs/physics/flight.md`), so with `m = m0 − q τ`, `ṁ = −q` and `r′` the axial rate of the
/// center of mass in body axes:
///
/// `v(τ) = v0 + ((F + 2 q r′)/q) ln(m0 / (m0 − q τ)) − g τ`.
#[test]
fn histories_fly_the_closed_form_of_a_varying_mass_under_constant_thrust() {
    use crate::histories::{MassHistory, ThrustHistory};

    let (t0, t1) = (10.0, 12.0);
    let (thrust_n, m0, q) = (300.0, 10.0, 1.5);
    let (x0, x_rate) = (1.2, 0.05);
    let thrust =
        ThrustHistory::new(vec![0.0, t1, t1 + 0.5], vec![thrust_n, thrust_n, 0.0]).unwrap();
    let mass = MassHistory::new(
        vec![0.0, t0, t1, 30.0],
        vec![m0, m0, m0 - q * (t1 - t0), m0 - q * (t1 - t0)],
        vec![x0, x0, x0 + x_rate * (t1 - t0), x0 + x_rate * (t1 - t0)],
    )
    .unwrap();
    let sim = valetudo(analytic_environment(UniformAir::vacuum(), G), capped(t1))
        .with_thrust_history(thrust)
        .unwrap()
        .with_mass_history(mass)
        .unwrap();
    let v0 = 50.0;
    let state = State {
        position_enu_m: DVec3::new(0.0, 0.0, 500.0),
        velocity_enu_m_s: DVec3::new(0.0, 0.0, v0),
        attitude: DQuat::IDENTITY,
        body_rate_rad_s: DVec3::ZERO,
    };
    let mut recorder = Recorder::new(vec![Channel::Time, Channel::Velocity], None).unwrap();
    sim.run_free(t0, state, &mut recorder).unwrap();
    // The center of mass moves aft, along −z_B: r′ is negative.
    let r_rate = -x_rate;
    let closed =
        |tau: f64| v0 + ((thrust_n + 2.0 * q * r_rate) / q) * (m0 / (m0 - q * tau)).ln() - G * tau;
    let rows = recorder.rows();
    let mut worst: f64 = 0.0;
    for row in rows {
        worst = worst.max((row[3] - closed(row[0] - t0)).abs());
        assert!(row[1].abs() < 1e-9 && row[2].abs() < 1e-9, "{row:?}");
    }
    let last = rows.last().unwrap();
    assert_eq!(last[0], t1);
    // 50 m/s to 101.686 m/s; without the mass term 2q r′ it would be 101.722 m/s, so a center
    // of mass whose rate was lost would miss by 3.6e5 times the bound below.
    assert!(
        (closed(t1 - t0) - 101.686_021).abs() < 1e-6,
        "{}",
        closed(t1 - t0)
    );
    assert!(worst < 1e-7, "{worst}");
}

/// As above, but the mass history turns a corner at 11 s, mid-flight: the mass falls at 1.5 kg/s
/// and then 0.75 kg/s, and the center of mass moves aft at 0.05 m/s and then 0.02 m/s. The
/// integration stops at the corner, so each piece follows its own closed form, the second
/// starting from the first's end, with no step or difference stencil across it.
#[test]
fn a_mass_history_s_corner_mid_flight_keeps_each_piece_on_its_closed_form() {
    use crate::histories::{MassHistory, ThrustHistory};

    let (t0, tc, t1) = (10.0, 11.0, 12.0);
    let (thrust_n, m0) = (300.0, 10.0);
    let ((q1, x_rate_1), (q2, x_rate_2)) = ((1.5, 0.05), (0.75, 0.02));
    let x0 = 1.2;
    let (mc, xc) = (m0 - q1 * (tc - t0), x0 + x_rate_1 * (tc - t0));
    let (m1, x1) = (mc - q2 * (t1 - tc), xc + x_rate_2 * (t1 - tc));
    let thrust =
        ThrustHistory::new(vec![0.0, t1, t1 + 0.5], vec![thrust_n, thrust_n, 0.0]).unwrap();
    let mass = MassHistory::new(
        vec![0.0, t0, tc, t1, 30.0],
        vec![m0, m0, mc, m1, m1],
        vec![x0, x0, xc, x1, x1],
    )
    .unwrap();
    let sim = valetudo(analytic_environment(UniformAir::vacuum(), G), capped(t1))
        .with_thrust_history(thrust)
        .unwrap()
        .with_mass_history(mass)
        .unwrap();
    let v0 = 50.0;
    let state = State {
        position_enu_m: DVec3::new(0.0, 0.0, 500.0),
        velocity_enu_m_s: DVec3::new(0.0, 0.0, v0),
        attitude: DQuat::IDENTITY,
        body_rate_rad_s: DVec3::ZERO,
    };
    let mut recorder = Recorder::new(vec![Channel::Time, Channel::Velocity], None).unwrap();
    sim.run_free(t0, state, &mut recorder).unwrap();
    // On a piece starting at speed `v`, mass `m`, mass flow `q` and r′ = −x_rate (aft is −z_B).
    let piece = |v: f64, m: f64, q: f64, x_rate: f64, tau: f64| {
        v + ((thrust_n - 2.0 * q * x_rate) / q) * (m / (m - q * tau)).ln() - G * tau
    };
    let vc = piece(v0, m0, q1, x_rate_1, tc - t0);
    let closed = |t: f64| {
        if t <= tc {
            piece(v0, m0, q1, x_rate_1, t - t0)
        } else {
            piece(vc, mc, q2, x_rate_2, t - tc)
        }
    };
    let rows = recorder.rows();
    assert!(
        rows.iter().any(|row| row[0] == tc),
        "no step ends at the corner"
    );
    let mut worst: f64 = 0.0;
    for row in rows {
        worst = worst.max((row[3] - closed(row[0])).abs());
    }
    assert_eq!(rows.last().unwrap()[0], t1);
    assert!(worst < 1e-7, "{worst}");
}

/// Valetudo from t = 10 s as above, rising at 50 m/s in a vacuum, on the histories given: the
/// time and the nose tip's velocity at each step's end, the last at 12 s.
fn climb_on(
    thrust: Option<crate::histories::ThrustHistory>,
    mass: Option<crate::histories::MassHistory>,
) -> (Simulation, Vec<Vec<f64>>) {
    let mut sim = valetudo(analytic_environment(UniformAir::vacuum(), G), capped(12.0));
    if let Some(thrust) = thrust {
        sim = sim.with_thrust_history(thrust).unwrap();
    }
    if let Some(mass) = mass {
        sim = sim.with_mass_history(mass).unwrap();
    }
    let state = State {
        position_enu_m: DVec3::new(0.0, 0.0, 500.0),
        velocity_enu_m_s: DVec3::new(0.0, 0.0, 50.0),
        attitude: DQuat::IDENTITY,
        body_rate_rad_s: DVec3::ZERO,
    };
    let mut recorder = Recorder::new(vec![Channel::Time, Channel::Velocity], None).unwrap();
    sim.run_free(10.0, state, &mut recorder).unwrap();
    let rows = recorder.rows().to_vec();
    assert_eq!(rows.last().unwrap()[0], 12.0);
    (sim, rows)
}

/// A thrust history alone, on the design's own mass long after burnout (fixed, as is its center
/// of mass): the nose tip speeds up at `F/m − g`, so `v(τ) = v0 + (F/m − g) τ`.
#[test]
fn a_thrust_history_alone_gives_the_closed_form_of_a_constant_acceleration() {
    use crate::histories::ThrustHistory;

    let thrust = ThrustHistory::new(vec![0.0, 12.0, 12.5], vec![300.0, 300.0, 0.0]).unwrap();
    let (sim, rows) = climb_on(Some(thrust), None);
    let m = sim.assembly().mass_properties(10.0).mass_kg;
    let closed = |tau: f64| 50.0 + (300.0 / m - G) * tau;
    let worst = rows
        .iter()
        .map(|row| (row[3] - closed(row[0] - 10.0)).abs())
        .fold(0.0, f64::max);
    // 53.0 m/s gained in 2 s on Valetudo's burnt-out 8.26 kg, where it would lose 19.6 m/s with
    // no thrust.
    assert!((m - 8.26).abs() < 0.005, "{m}");
    assert!(
        (closed(2.0) - closed(0.0) - 53.04).abs() < 0.01,
        "{}",
        closed(2.0)
    );
    assert!(worst < 1e-7, "{worst}");
}

/// A mass history alone, with no thrust after burnout: only its rates push, through `−2ṁ r′`,
/// so `v(τ) = v0 + 2 r′ ln(m0 / (m0 − q τ)) − g τ`, the closed form above with `F = 0`.
#[test]
fn a_mass_history_alone_gives_the_closed_form_of_its_rates() {
    use crate::histories::MassHistory;

    let (m0, q, x_rate) = (10.0, 1.5, 0.05);
    let mass = MassHistory::new(
        vec![0.0, 10.0, 12.0, 30.0],
        vec![m0, m0, m0 - 2.0 * q, m0 - 2.0 * q],
        vec![1.2, 1.2, 1.2 + 2.0 * x_rate, 1.2 + 2.0 * x_rate],
    )
    .unwrap();
    let (_, rows) = climb_on(None, Some(mass));
    let r_rate = -x_rate;
    let closed = |tau: f64| 50.0 + 2.0 * r_rate * (m0 / (m0 - q * tau)).ln() - G * tau;
    let worst = rows
        .iter()
        .map(|row| (row[3] - closed(row[0] - 10.0)).abs())
        .fold(0.0, f64::max);
    // The rates' push, 2 r′ ln(10/7) = −0.036 m/s over 2 s, is 3.6e5 times the bound.
    assert!((2.0 * r_rate * (10.0_f64 / 7.0).ln() + 0.035_668).abs() < 1e-6);
    assert!(worst < 1e-7, "{worst}");
}

/// The same flight's mass properties, read back at a time inside a piece: the history's mass
/// and center, the design's inertia about the center of mass.
#[test]
fn a_mass_history_replaces_the_mass_and_the_axial_center_only() {
    use crate::histories::MassHistory;

    let sim = valetudo(
        Environment::standard(site()).unwrap(),
        FlightSettings::default(),
    );
    let own = sim.mass_properties(&sim.run(&mut ()).unwrap(), 1.0);
    let history = MassHistory::new(vec![0.0, 2.0], vec![20.0, 18.0], vec![1.0, 1.1]).unwrap();
    let sim = sim.with_mass_history(history).unwrap();
    let flown = sim.mass_properties(&sim.run(&mut ()).unwrap(), 1.0);
    assert!((flown.mass_kg - 19.0).abs() < 1e-12);
    assert!((flown.cg_m.z + 1.05).abs() < 1e-12);
    assert_eq!((flown.cg_m.x, flown.cg_m.y), (own.cg_m.x, own.cg_m.y));
    assert_eq!(flown.inertia_kg_m2, own.inertia_kg_m2);
}

#[test]
fn a_flight_that_splits_or_moves_a_part_refuses_a_history_in_either_order() {
    use crate::histories::{MassHistory, ThrustHistory};
    use crate::recovery::{Separation, Trigger};
    use crate::shifts::MassShift;

    let thrust = || ThrustHistory::new(vec![0.0, 1.0], vec![100.0, 0.0]).unwrap();
    let mass = || MassHistory::new(vec![0.0], vec![10.0], vec![1.0]).unwrap();
    let splits = "the flight splits, by a separation or an ejection, and a history is the whole \
                  stack's, with no part's own";
    let moves = "the flight moves or releases a part, and a history is the whole stack's mass, \
                 with no part's own";
    let why = |error: SimError| match error {
        SimError::History { history, why } => (history, why),
        other => panic!("not a history's refusal: {other:?}"),
    };
    // A two-stage design, separating at the booster's burnout.
    let two_stage = || {
        Simulation::new(
            &design("synthetic-two-stage-75mm-54mm"),
            "j760-i175",
            Environment::standard(site()).unwrap(),
            Rail::vertical(6.0),
            FlightSettings::default(),
        )
        .unwrap()
    };
    let separation = |sim: &Simulation| {
        let booster = sim
            .assembly()
            .motors
            .iter()
            .position(|m| m.mount == "booster-motor-mount")
            .unwrap();
        Separation::new(
            Trigger::Burnout {
                motor: booster,
                delay_s: 0.5,
            },
            0,
        )
    };
    let sim = two_stage();
    let split = separation(&sim);
    let separated = sim.with_separation(split).unwrap();
    assert_eq!(
        why(separated.with_thrust_history(thrust()).unwrap_err()),
        ("thrust", splits)
    );
    let sim = two_stage();
    let split = separation(&sim);
    let error = sim
        .with_mass_history(mass())
        .unwrap()
        .with_separation(split)
        .unwrap_err();
    assert_eq!(why(error), ("mass", splits));

    let ballasted = || {
        Simulation::new(
            &crate::testing::with_ballast(0.0),
            "i175",
            Environment::standard(site()).unwrap(),
            Rail::vertical(3.0),
            FlightSettings::default(),
        )
        .unwrap()
    };
    let shift = || {
        vec![MassShift::new(
            Trigger::Time { time_s: 5.0 },
            "ballast",
            0.3,
            1.0,
        )]
    };
    let shifted = ballasted().with_shifts(shift()).unwrap();
    assert_eq!(
        why(shifted.with_mass_history(mass()).unwrap_err()),
        ("mass", moves)
    );
    let error = ballasted()
        .with_thrust_history(thrust())
        .unwrap()
        .with_shifts(shift())
        .unwrap_err();
    assert_eq!(why(error), ("thrust", moves));
    let release = || {
        vec![crate::releases::MassRelease::new(
            Trigger::Apogee,
            "ballast",
            0.01,
        )]
    };
    let released = ballasted().with_releases(release()).unwrap();
    assert_eq!(
        why(released.with_thrust_history(thrust()).unwrap_err()),
        ("thrust", moves)
    );
    let error = ballasted()
        .with_mass_history(mass())
        .unwrap()
        .with_releases(release())
        .unwrap_err();
    assert_eq!(why(error), ("mass", moves));
}
