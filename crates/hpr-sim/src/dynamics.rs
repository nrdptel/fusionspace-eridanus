//! The equations of motion: a rigid body of varying mass referred to a point fixed in the body.
//!
//! Source: the RocketPy technical documentation, "Equations of Motion" v0 (Kane's method with the
//! Reynolds transport theorem) and v1 (the form solved), RocketPy 1.13.0, MIT; G. H. Ceotto,
//! R. N. Schmitt, G. F. Alves, L. A. Pezente and B. S. Carmo, "RocketPy: Six Degree-of-Freedom
//! Rocket Trajectory Simulator", *J. Aerosp. Eng.* 34(6), 2021. The nozzle gyration tensor is
//! integrated here from the boxed rotational equation of v0 (a uniform jet over the exit disc).
//! The derivation, the assumptions and every term are in `docs/physics/flight.md`.
//!
//! In body axes, with `O` the nose tip, `r` the center of mass from `O`, `m` the mass, `I` the
//! inertia about `O` and `I_c` about the center of mass, primes body-frame time derivatives and
//! `ṁ_k ≤ 0` each motor's mass rate with its nozzle exit at `n_k`:
//!
//! ```text
//! T20 = −ω×(ω×m r) + ω×(2 Σ ṁ_k (n_k − r) − 2 m r′) + T − m r″ − 2 ṁ r′ + Σ m̈_k (n_k − r) + W + A
//! T21 = −ω×(I ω) + (Σ ṁ_k S_k − I′) ω + r×W + M_A + M_T − ω×h − h′
//! ω̇   = I_c⁻¹ (T21 − r × T20)
//! a_O = T20/m − ω̇ × r
//! ```
//!
//! `T` is the thrust, `W` the weight with the Coriolis force (both acting at the center of mass),
//! `A` and `M_A` the aerodynamic force and its moment about `O`, `M_T` the thrust's moment about
//! `O`, and `S_k = (r_e²/4) diag(1, 1, 2) + |n_k|² 1 − n_k n_kᵀ` the gyration tensor of motor
//! `k`'s exit disc of radius `r_e` about `O`. `a_O` is `O`'s acceleration relative to the launch
//! frame, whose rotation enters only through the Coriolis force (normal gravity already holds the
//! centrifugal term) and not through the rotational equations (the Earth's rate, 7.3e-5 rad/s,
//! left out: the decision record on rigid-body flight, [ADR-011][adr-011]; on a tumbling body
//! of three unequal moments that moves a body rate by more than the Earth's rate, as NASA's
//! check case 2 shows in `docs/physics/flight.md`). `h = Σ_j m_j ρ_j × ρ_j′` is the angular
//! momentum about `O`, relative to the airframe, of the parts moving along it ([`crate::shifts`]),
//! at their centers `ρ_j`: zero for a part on the axis, and zero with no part moving.
//!
//! [adr-011]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/DECISIONS.md#adr-011-rigid-body-flight-equations-of-motion-aerodynamic-coupling-rail-phases-and-termination-2026-09-17

use hpr_aero::{AeroModel, DragConditions, Flow, MOTOR_POD_SETS};
use hpr_core::attitude::quaternion_derivative;
use hpr_core::{DMat3, DQuat, DVec3};
use hpr_design::Assembly;

use crate::environment::Environment;
use crate::error::SimError;
use crate::histories::Histories;
use crate::shifts::Shifts;
use crate::state::{STATE_LEN, State};

/// The half-width of the central differences for the mass properties' time derivatives, s.
const MASS_DERIVATIVE_STEP_S: f64 = 1e-4;

/// Airspeeds below this (m/s) produce no aerodynamic force: the angles are undefined at rest.
const MIN_AIRSPEED_M_S: f64 = 1e-9;

/// Integration intervals shorter than this (s) take no mass-property rates: central differences
/// over them would be rounding noise, and the motors can't change measurably within them.
const MIN_DERIVATIVE_INTERVAL_S: f64 = 2e-5;

/// Where the rocket is in its flight, which decides what it is free to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum Phase {
    /// Held on the pad by gravity and friction: the state doesn't change.
    Pad,
    /// Guided along the rail: one degree of freedom, no rotation.
    Rail,
    /// Tip-off: sliding along the rail on the last guide alone, free to pitch and yaw about it,
    /// roll held (`docs/physics/flight.md`). A rocket with two or more guides at different stations
    /// has this phase unless [`crate::Simulation::without_tip_off`] turns it off.
    TipOff,
    /// Free flight: six degrees of freedom.
    Free,
    /// Descent under recovery devices: a point mass, with the attitude frozen where it deployed
    /// (`docs/physics/recovery.md`).
    Descent,
}

/// What an evaluation needs besides the time and the state.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Conditions {
    /// Which phase the flight is in, which decides the degrees of freedom and the forces.
    pub(crate) phase: Phase,
    /// The integration interval: which motors burn through it, and the bounds the mass-property
    /// difference stencils stay inside.
    pub(crate) window: (f64, f64),
    /// The open recovery devices' drag area, m² (descent phase only).
    pub(crate) drag_area_m2: f64,
    /// Where the rocket pivots and the rail's line (tip-off phase only).
    pub(crate) pivot: Option<crate::rail::Pivot>,
}

/// The burning motors' cross-section, m², by the base it comes off.
#[derive(Debug, Clone, Copy, Default)]
struct BurningAreas {
    /// In the airframe's aft base.
    airframe_m2: f64,
    /// In each pod set holding motor mounts, in [`hpr_design::Layout::motor_pod_sets`]' order,
    /// over its pods.
    pods_m2: [f64; MOTOR_POD_SETS],
}

/// A motor's fixed data for the equations.
#[derive(Debug, Clone, Copy)]
struct MotorTerms {
    /// The nozzle exit in body axes, m.
    nozzle_m: DVec3,
    /// The nozzle exit radius, m (zero when the motor doesn't give one).
    exit_radius_m: f64,
    /// The motor's cross-section, for power-on base drag, m².
    area_m2: f64,
    /// Where its mount's pod set is among those holding motor mounts
    /// ([`hpr_design::Layout::motor_pod_sets`]), if its mount is in a pod: its area then comes off
    /// that set's pods' bases, not the airframe's.
    pod_set: Option<usize>,
    /// When it lights on the flight's clock, s: infinite for a motor that hasn't a known time.
    ignition_s: f64,
    /// The end of its thrust curve on the flight's clock, s: infinite for a motor unlit.
    burnout_s: f64,
}

/// The mass properties at a time and their time derivatives.
#[derive(Debug, Clone, Copy)]
pub(crate) struct MassState {
    pub(crate) mass_kg: f64,
    pub(crate) mass_rate_kg_s: f64,
    pub(crate) cg_m: DVec3,
    pub(crate) cg_rate_m_s: DVec3,
    pub(crate) cg_accel_m_s2: DVec3,
    pub(crate) inertia_cg: DMat3,
    pub(crate) inertia_o: DMat3,
    pub(crate) inertia_o_rate: DMat3,
    /// The moving parts' angular momentum about `O` relative to the airframe, `h`, kg·m²/s.
    pub(crate) relative_momentum: DVec3,
    /// Its body-frame rate, `h′`, N·m.
    pub(crate) relative_momentum_rate: DVec3,
}

/// Everything the equations need from a flight at one instant, besides the derivative.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Evaluation {
    pub(crate) derivative: [f64; STATE_LEN],
    pub(crate) mass: MassState,
    pub(crate) cg_enu_m: DVec3,
    pub(crate) cg_velocity_enu_m_s: DVec3,
    pub(crate) height_above_ground_m: f64,
    pub(crate) vertical_speed_m_s: f64,
    pub(crate) airspeed_m_s: f64,
    pub(crate) mach: f64,
    pub(crate) angle_of_attack_rad: f64,
    pub(crate) dynamic_pressure_pa: f64,
    pub(crate) axial_coefficient: f64,
    pub(crate) thrust_n: f64,
    /// Force along the rail less friction, N (rail and pad phases; the liftoff condition).
    pub(crate) rail_force_n: f64,
    /// The body origin's acceleration relative to `L`, in `L`, m/s².
    pub(crate) acceleration_enu_m_s2: DVec3,
    /// The specific force there: the acceleration less gravity and the Coriolis term, in `L`,
    /// m/s². It is the push of everything but gravity per unit mass, what an accelerometer reads.
    pub(crate) specific_force_enu_m_s2: DVec3,
    /// The drag area of the open recovery devices, m².
    pub(crate) recovery_drag_area_m2: f64,
}

/// The rocket's models: the whole stack's for a flight, or after a powered separation the
/// sustainer's.
#[derive(Debug, Clone)]
pub(crate) struct Vehicle {
    pub(crate) assembly: Assembly,
    pub(crate) aero: AeroModel,
    /// The first fin set's index among the aerodynamic components.
    first_fin_index: usize,
    motors: Vec<MotorTerms>,
    /// Each motor's ignition time on the flight's clock, `None` while it has no known time.
    ignition_s: Vec<Option<f64>>,
    reference_area_m2: f64,
    /// The parts that move along the airframe.
    pub(crate) shifts: Shifts,
    /// The thrust and mass histories flown in place of its own, if any ([`crate::histories`]).
    pub(crate) histories: Histories,
}

impl Vehicle {
    /// The models of `assembly` flying on `aero`, every motor lit at launch.
    #[cfg(test)]
    pub(crate) fn new(assembly: Assembly, aero: AeroModel) -> Result<Self, SimError> {
        let ignition_s = vec![Some(0.0); assembly.motors.len()];
        Self::lit(assembly, aero, ignition_s)
    }

    /// The models of `assembly` flying on `aero`, its motors lit at `ignition_s` (one per motor,
    /// `None` for one with no known time, which stays loaded and gives no thrust).
    pub(crate) fn lit(
        assembly: Assembly,
        aero: AeroModel,
        ignition_s: Vec<Option<f64>>,
    ) -> Result<Self, SimError> {
        if ignition_s.len() != assembly.motors.len() {
            return Err(SimError::Domain {
                what: "count of ignition times (one per motor)",
                value: ignition_s.len() as f64,
            });
        }
        // The aerodynamic model refuses more motor pod sets than the drag tells apart; this check
        // keeps each motor's place in the list a valid index of [`BurningAreas::pods_m2`] whatever
        // model it flies on.
        let motor_pod_sets = assembly.layout.motor_pod_sets();
        if motor_pod_sets.len() > MOTOR_POD_SETS {
            return Err(SimError::Domain {
                what: "count of pod sets holding motor mounts",
                value: motor_pod_sets.len() as f64,
            });
        }
        let motors = assembly
            .motors
            .iter()
            .zip(&ignition_s)
            .map(|(placed, ignition)| MotorTerms {
                nozzle_m: placed.nozzle_m,
                exit_radius_m: placed
                    .mounted
                    .motor
                    .nozzle()
                    .map_or(0.0, |nozzle| nozzle.exit_radius_m),
                area_m2: std::f64::consts::PI * (0.5 * placed.mounted.diameter_m).powi(2),
                // The assembly places a motor only in a mount it found, so `find` succeeds.
                pod_set: assembly
                    .layout
                    .find(&placed.mount)
                    .and_then(|(index, _)| assembly.layout.pod_set_of(index))
                    .and_then(|set| motor_pod_sets.iter().position(|&s| s == set)),
                ignition_s: ignition.unwrap_or(f64::INFINITY),
                burnout_s: ignition.map_or(f64::INFINITY, |ignition_s| {
                    ignition_s + placed.mounted.motor.burnout_time_s()
                }),
            })
            .collect();
        let reference_area_m2 = aero.reference_area_m2();
        let first_fin_index = aero.fin_set_start();
        Ok(Self {
            assembly,
            aero,
            first_fin_index,
            motors,
            ignition_s,
            reference_area_m2,
            shifts: Shifts::default(),
            histories: Histories::default(),
        })
    }

    /// Each motor's ignition time on the flight's clock, `None` while it has no known time.
    pub(crate) fn ignition_s(&self) -> &[Option<f64>] {
        &self.ignition_s
    }

    /// The time the last motor with a known ignition burns out, s (`0` with none).
    pub(crate) fn burnout_s(&self) -> f64 {
        self.motors
            .iter()
            .map(|m| m.burnout_s)
            .filter(|t| t.is_finite())
            .fold(0.0, f64::max)
    }

    /// The mean of the nozzle exits of the motors lit by a known time, in body axes, m, or
    /// `None` with no such motor: where a thrust history acts ([`crate::histories`]).
    pub(crate) fn lit_nozzle_mean_m(&self) -> Option<DVec3> {
        let lit: Vec<DVec3> = self
            .motors
            .iter()
            .filter(|m| m.ignition_s.is_finite())
            .map(|m| m.nozzle_m)
            .collect();
        (!lit.is_empty()).then(|| lit.iter().copied().sum::<DVec3>() / lit.len() as f64)
    }

    /// The times at which the thrust curves start, have knots or end on the flight's clock, and
    /// the corners of the histories flown in their place ([`Histories::corners_s`]), sorted,
    /// after `0`.
    pub(crate) fn thrust_knots_s(&self) -> Vec<f64> {
        let mut times: Vec<f64> = self
            .assembly
            .motors
            .iter()
            .zip(&self.ignition_s)
            .filter_map(|(placed, ignition)| ignition.map(|ignition_s| (placed, ignition_s)))
            .flat_map(|(placed, ignition_s)| {
                std::iter::once(ignition_s).chain(
                    placed
                        .mounted
                        .motor
                        .curve()
                        .times_s()
                        .iter()
                        .map(move |t| ignition_s + t),
                )
            })
            .filter(|t| *t > 0.0)
            .chain(self.histories.corners_s())
            .collect();
        times.sort_by(f64::total_cmp);
        times.dedup();
        times
    }

    /// The mass properties at `t` and their derivatives, from central differences of
    /// `Assembly::mass_properties` kept inside `window` (the current integration interval), so
    /// that no difference straddles a thrust-curve knot or a burnout. The parts that move along
    /// the airframe are then put where they are, with their own rates in closed form
    /// ([`Shifts::shift_state`]). A mass history ([`crate::histories::MassHistory`]) gives the
    /// mass and the center of mass's axial place, the inertia about the center of mass staying
    /// the assembly's, and is differenced the same way whenever it changes inside `window`.
    pub(crate) fn mass_state(&self, t: f64, window: (f64, f64)) -> MassState {
        let history = self.histories.mass.as_ref();
        let props = |t: f64| {
            let mut mp = self.assembly.mass_properties_lit(t, &self.ignition_s);
            if let Some(history) = history {
                mp.mass_kg = history.mass_kg(t);
                mp.cg_m.z = -history.cg_aft_of_nose_m(t);
            }
            (
                mp.mass_kg,
                mp.cg_m,
                mp.inertia_kg_m2,
                mp.inertia_about(DVec3::ZERO),
            )
        };
        let (mass_kg, cg_m, inertia_cg, inertia_o) = props(t);
        let (a, b) = window;
        let burning = self
            .motors
            .iter()
            .any(|m| a < m.burnout_s && b > m.ignition_s)
            || history.is_some_and(|history| history.varies_within(window));
        let mut state = MassState {
            mass_kg,
            mass_rate_kg_s: 0.0,
            cg_m,
            cg_rate_m_s: DVec3::ZERO,
            cg_accel_m_s2: DVec3::ZERO,
            inertia_cg,
            inertia_o,
            inertia_o_rate: DMat3::ZERO,
            relative_momentum: DVec3::ZERO,
            relative_momentum_rate: DVec3::ZERO,
        };
        let mut mass_second_kg_s2 = 0.0;
        if burning && b - a >= MIN_DERIVATIVE_INTERVAL_S {
            let h = MASS_DERIVATIVE_STEP_S.min(0.5 * (b - a));
            let c = t.max(a + h).min(b - h);
            let (m_minus, r_minus, _, i_minus) = props(c - h);
            let (m_plus, r_plus, _, i_plus) = props(c + h);
            let (m_mid, r_mid) = if c == t {
                (mass_kg, cg_m)
            } else {
                let (m, r, _, _) = props(c);
                (m, r)
            };
            let offset = t - c;
            let m_second = (m_plus - 2.0 * m_mid + m_minus) / (h * h);
            state.mass_rate_kg_s = (m_plus - m_minus) / (2.0 * h) + offset * m_second;
            let r_second = (r_plus - 2.0 * r_mid + r_minus) / (h * h);
            state.cg_rate_m_s = (r_plus - r_minus) / (2.0 * h) + offset * r_second;
            state.cg_accel_m_s2 = r_second;
            state.inertia_o_rate = (i_plus - i_minus) * (0.5 / h);
            mass_second_kg_s2 = m_second;
        }
        if !self.shifts.is_empty() {
            self.shifts.shift_state(&mut state, mass_second_kg_s2, t);
        }
        state
    }

    /// `evaluate`, written over `out` (left as it was on an error), so a caller that keeps one
    /// evaluation doesn't pass a 600-byte value back through two returns and a move.
    pub(crate) fn evaluate_into(
        &self,
        environment: &Environment,
        friction_coefficient: f64,
        conditions: Conditions,
        t: f64,
        y: &[f64; STATE_LEN],
        out: &mut Evaluation,
    ) -> Result<(), SimError> {
        *out = self.evaluate(environment, friction_coefficient, conditions, t, y)?;
        Ok(())
    }

    /// Evaluates the equations of motion at `(t, y)` under `conditions`: the phase, the motors
    /// burning as its integration interval decides, and the recovery devices open.
    #[inline(always)]
    pub(crate) fn evaluate(
        &self,
        environment: &Environment,
        friction_coefficient: f64,
        conditions: Conditions,
        t: f64,
        y: &[f64; STATE_LEN],
    ) -> Result<Evaluation, SimError> {
        let Conditions {
            phase,
            window,
            drag_area_m2: recovery_drag_area_m2,
            pivot,
        } = conditions;
        let state = State::from_array(y);
        let norm = state.attitude.length();
        if !(norm.is_finite() && norm > 0.0) {
            return Err(SimError::Domain {
                what: "attitude quaternion norm",
                value: norm,
            });
        }
        let q: DQuat = state.attitude / norm;
        let to_body = q.conjugate();
        let mass = self.mass_state(t, window);
        let m = mass.mass_kg;
        let r = mass.cg_m;
        let omega = if matches!(phase, Phase::Free | Phase::TipOff) {
            state.body_rate_rad_s
        } else {
            DVec3::ZERO
        };

        // Where the center of mass is, and the air there.
        let v_o = state.velocity_enu_m_s;
        let cg_enu_m = state.position_enu_m + q.mul_vec3(r);
        let cg_velocity_enu_m_s = v_o + q.mul_vec3(omega.cross(r) + mass.cg_rate_m_s);
        let frame = environment.earth.frame();
        let geodetic = frame.geodetic_from_enu(cg_enu_m)?;
        let height_above_ground_m = geodetic.height_m - frame.origin().height_m;
        let up_ecef = DVec3::new(
            geodetic.latitude_rad.cos() * geodetic.longitude_rad.cos(),
            geodetic.latitude_rad.cos() * geodetic.longitude_rad.sin(),
            geodetic.latitude_rad.sin(),
        );
        let up_enu = frame.ecef_from_enu_rotation().transpose() * up_ecef;
        let vertical_speed_m_s = up_enu.dot(cg_velocity_enu_m_s);
        let height_msl_m = geodetic.height_m - environment.geoid_undulation_m;
        let air = environment.air_at(height_msl_m)?;
        let wind_enu = environment.wind_enu_m_s(height_msl_m)?;

        // Weight and the Coriolis force, at the center of mass.
        let gravity_enu = environment.earth.gravity_enu_mps2(cg_enu_m)?;
        let coriolis_enu = environment
            .earth
            .rotation_acceleration_enu_mps2(cg_velocity_enu_m_s);
        let weight = to_body.mul_vec3((gravity_enu + coriolis_enu) * m);

        // Thrust and the motors' mass terms. A motor burns during the interval if the interval
        // ends by its burnout.
        let (a, b) = window;
        let pressure_pa = air.pressure_pa;
        let mut thrust = DVec3::ZERO;
        let mut thrust_moment = DVec3::ZERO;
        let mut t03_jet = DVec3::ZERO;
        let mut t04_jet = DVec3::ZERO;
        let mut jet_gyration = DMat3::ZERO;
        // The burning motors' cross-section in the airframe's base, and in each motor pod set's
        // pods' bases.
        let mut burning = BurningAreas::default();
        for (terms, placed) in self.motors.iter().zip(&self.assembly.motors) {
            if a >= terms.burnout_s || b <= terms.ignition_s {
                continue;
            }
            let motor = &placed.mounted.motor;
            // On the motor's own clock, from its ignition. Ignitions and burnouts are stop times,
            // so the motor burns throughout this interval, and a stage evaluated on its ends
            // (ignition or burnout, where the pressure correction switches) takes the one-sided
            // limit inside the burn.
            let (a, b) = (a - terms.ignition_s, b - terms.ignition_s);
            let t = (t - terms.ignition_s)
                .max(0.0_f64.next_up())
                .min(motor.burnout_time_s().next_down());
            let force = DVec3::Z * motor.thrust_at_pressure_n(t, pressure_pa);
            thrust += force;
            thrust_moment += terms.nozzle_m.cross(force);
            match terms.pod_set {
                None => burning.airframe_m2 += terms.area_m2,
                Some(set) => burning.pods_m2[set] += terms.area_m2,
            }
            let mdot = -motor.mass_flow_kg_s(t);
            let mddot = if b - a < MIN_DERIVATIVE_INTERVAL_S {
                0.0
            } else {
                let h = MASS_DERIVATIVE_STEP_S.min(0.5 * (b - a));
                let c = t.max(a + h).min(b - h);
                -(motor.mass_flow_kg_s(c + h) - motor.mass_flow_kg_s(c - h)) / (2.0 * h)
            };
            let lever = terms.nozzle_m - r;
            t03_jet += lever * (2.0 * mdot);
            t04_jet += lever * mddot;
            let n = terms.nozzle_m;
            let disc = 0.25 * terms.exit_radius_m * terms.exit_radius_m;
            let gyration = DMat3::from_diagonal(DVec3::new(disc, disc, 2.0 * disc))
                + DMat3::from_diagonal(DVec3::splat(n.length_squared()))
                - outer(n, n);
            jet_gyration += gyration * mdot;
        }

        // A thrust history takes the motors' place, at the mean of their nozzle exits; their mass
        // flow and the base area they free stay theirs ([`crate::histories`]).
        if let Some(history) = &self.histories.thrust {
            thrust = DVec3::Z * history.thrust_n(t);
            thrust_moment = self.histories.nozzle_m.cross(thrust);
        }

        // Aerodynamics: the airframe in flight, the open canopies during the descent.
        let aero = if phase == Phase::Descent {
            canopy_drag(
                &air,
                to_body.mul_vec3(cg_velocity_enu_m_s - wind_enu),
                recovery_drag_area_m2,
            )
        } else {
            self.aerodynamics(&air, to_body.mul_vec3(v_o - wind_enu), omega, r, burning)?
        };

        // The equations.
        let forces = aero.force + weight;
        let t03 = t03_jet - mass.cg_rate_m_s * (2.0 * m);
        let t04 = thrust - mass.cg_accel_m_s2 * m - mass.cg_rate_m_s * (2.0 * mass.mass_rate_kg_s)
            + t04_jet;
        let mut derivative = [0.0; STATE_LEN];
        let mut acceleration_enu_m_s2 = DVec3::ZERO;
        let mut rail_force_n = 0.0;
        match phase {
            Phase::Free => {
                let (a_body, omega_dot) = free_motion(
                    &mass,
                    omega,
                    [t03, t04, forces],
                    jet_gyration,
                    [r.cross(weight), aero.moment, thrust_moment],
                )?;
                acceleration_enu_m_s2 = q.mul_vec3(a_body);
                let q_dot = quaternion_derivative(state.attitude, omega);
                derivative = [
                    v_o.x,
                    v_o.y,
                    v_o.z,
                    acceleration_enu_m_s2.x,
                    acceleration_enu_m_s2.y,
                    acceleration_enu_m_s2.z,
                    q_dot.w,
                    q_dot.x,
                    q_dot.y,
                    q_dot.z,
                    omega_dot.x,
                    omega_dot.y,
                    omega_dot.z,
                ];
            }
            Phase::TipOff => {
                // The free equations, and what the last guide adds to keep its pivot on the
                // rail's line and the roll held.
                let Some(pivot) = pivot else {
                    return Err(SimError::Domain {
                        what: "tip-off without a last guide to pivot about",
                        value: f64::NAN,
                    });
                };
                let (free_acceleration, free_angular) = free_motion(
                    &mass,
                    omega,
                    [t03, t04, forces],
                    jet_gyration,
                    [r.cross(weight), aero.moment, thrust_moment],
                )?;
                let rail_body = to_body.mul_vec3(pivot.rail_enu);
                // Which way the pivot slides: up the rail unless it has turned back.
                let pivot_velocity = to_body.mul_vec3(v_o) + omega.cross(pivot.point_m);
                let sliding = if pivot_velocity.dot(rail_body) < 0.0 {
                    -1.0
                } else {
                    1.0
                };
                let (a_body, omega_dot) = crate::rail::pivot_motion(
                    (m, r, mass.inertia_cg),
                    omega,
                    (free_acceleration, free_angular),
                    (pivot.point_m, rail_body),
                    (friction_coefficient, sliding),
                )?;
                // The force along the rail, as the rail phase gives it: the pivot's acceleration
                // there times the mass.
                let pivot_acceleration = a_body
                    + omega_dot.cross(pivot.point_m)
                    + omega.cross(omega.cross(pivot.point_m));
                rail_force_n = m * pivot_acceleration.dot(rail_body);
                acceleration_enu_m_s2 = q.mul_vec3(a_body);
                let q_dot = quaternion_derivative(state.attitude, omega);
                derivative = [
                    v_o.x,
                    v_o.y,
                    v_o.z,
                    acceleration_enu_m_s2.x,
                    acceleration_enu_m_s2.y,
                    acceleration_enu_m_s2.z,
                    q_dot.w,
                    q_dot.x,
                    q_dot.y,
                    q_dot.z,
                    omega_dot.x,
                    omega_dot.y,
                    omega_dot.z,
                ];
            }
            Phase::Descent => {
                // A point mass: the canopies' drag and the weight, with no rotation. The mass
                // terms of `T04` stay, so a device that opens while a motor burns still feels the
                // thrust along the axis it froze at.
                let t20 = t04 + forces;
                acceleration_enu_m_s2 = q.mul_vec3(t20 / m);
                derivative[..3].copy_from_slice(&v_o.to_array());
                derivative[3..6].copy_from_slice(&acceleration_enu_m_s2.to_array());
            }
            Phase::Rail | Phase::Pad => {
                // No rotation: the rail supplies the moments and the force across the axis.
                let t20 = t04 + forces;
                let across = (t20.x * t20.x + t20.y * t20.y).sqrt();
                rail_force_n = t20.z - friction_coefficient * across;
                if phase == Phase::Rail {
                    let along = q.mul_vec3(DVec3::Z);
                    acceleration_enu_m_s2 = along * (rail_force_n / m);
                    derivative[..3].copy_from_slice(&v_o.to_array());
                    derivative[3..6].copy_from_slice(&acceleration_enu_m_s2.to_array());
                }
            }
        }

        Ok(Evaluation {
            derivative,
            mass,
            cg_enu_m,
            cg_velocity_enu_m_s,
            height_above_ground_m,
            vertical_speed_m_s,
            airspeed_m_s: aero.airspeed_m_s,
            mach: aero.mach,
            angle_of_attack_rad: aero.angle_of_attack_rad,
            dynamic_pressure_pa: aero.dynamic_pressure_pa,
            axial_coefficient: aero.axial_coefficient,
            thrust_n: thrust.z,
            rail_force_n,
            acceleration_enu_m_s2,
            specific_force_enu_m_s2: acceleration_enu_m_s2 - (gravity_enu + coriolis_enu),
            recovery_drag_area_m2: if phase == Phase::Descent {
                recovery_drag_area_m2
            } else {
                0.0
            },
        })
    }

    /// The aerodynamic force (body axes) and its moment about the nose tip.
    ///
    /// - The axial force is `−q A C_A z_B` from the whole rocket's drag at the center of mass's
    ///   airspeed; it acts along the axis, so it has no moment about the nose tip.
    /// - Each component's normal and side force comes from its own local flow: the nose tip's air
    ///   velocity plus `ω × p` at the component's small-angle center of pressure `p` (at the
    ///   center of mass's Mach number), which gives the aerodynamic damping in pitch and yaw.
    ///   `C_N` acts along the crossing air `ŵ`, `C_Y` along `z_B × ŵ`, at the stations their
    ///   moments give (`docs/physics/frames.md`).
    /// - Fin sets use `sin α` in place of their model's `α`, so their force vanishes when the air
    ///   comes from the tail as well as from the nose.
    /// - With a normal-force table ([`hpr_aero::NormalForceTable`]), the table's normal force at
    ///   the center of mass's airflow acts at its center of pressure, and each component adds only
    ///   its force in its local flow less its force in the center of mass's: the damping, which
    ///   stays HPR Sim's (ADR-032).
    /// - The rolling moment about `z_B` is `q A d (C_l0 cos α + C_lp p d/2V)` from the fins' cant
    ///   and the roll rate `p = ω_z` at the center of mass's Mach number
    ///   ([`hpr_aero::AeroModel::roll`]); the cant's forcing follows the axial flow.
    fn aerodynamics(
        &self,
        air: &hpr_atmos::AirState,
        air_velocity_o_body: DVec3,
        omega: DVec3,
        cg_m: DVec3,
        burning: BurningAreas,
    ) -> Result<Aerodynamics, SimError> {
        let rho = air.density_kg_m3;
        let sound = air.speed_of_sound_m_s;
        let area = self.reference_area_m2;
        let v_cg = air_velocity_o_body + omega.cross(cg_m);
        let speed = v_cg.length();
        let mut out = Aerodynamics {
            airspeed_m_s: speed,
            mach: speed / sound,
            ..Aerodynamics::default()
        };
        if rho <= 0.0 || speed < MIN_AIRSPEED_M_S {
            return Ok(out);
        }
        let angles = flow_angles(v_cg);
        let (alpha, roll) = (angles.alpha_rad, angles.roll_rad);
        out.angle_of_attack_rad = alpha;
        let q = 0.5 * rho * speed * speed;
        out.dynamic_pressure_pa = q;
        let reynolds_per_m = speed / air.kinematic_viscosity_m2_s();
        let conditions = if burning.airframe_m2 > 0.0 || burning.pods_m2.iter().any(|&a| a > 0.0) {
            DragConditions::thrusting(reynolds_per_m, burning.airframe_m2)
                .with_pod_motors(burning.pods_m2)
        } else {
            DragConditions::coasting(reynolds_per_m)
        };
        let flow = Flow::new(out.mach, alpha, roll);
        let drag = self.aero.drag(&flow, &conditions)?;
        out.axial_coefficient = drag.axial_coefficient;
        out.force = DVec3::new(0.0, 0.0, -q * area * drag.axial_coefficient);

        // The normal force's range, checked once here, before the components' stations.
        flow.validate()?;
        // With a normal-force table, the table gives the static normal force at the center of
        // mass's flow, and each component only the difference its rotation makes: its force in
        // its own local flow less its force in the center of mass's. That difference is hpr's
        // pitch and yaw damping, which a table doesn't carry (ADR-032).
        let table = self.aero.normal_force_table().is_some();
        if table {
            let normal = self.aero.normal_force(&flow)?;
            let across = DVec3::new(angles.cos_roll, angles.sin_roll, 0.0);
            let side = DVec3::Z.cross(across);
            out.force += across * (normal.coefficient * q * area);
            out.moment += side * (-normal.moment_m * q * area);
        }
        for index in 0..self.aero.component_count() {
            // A fin set's station moves with Mach, and so does a body's faster than sound. It is
            // the component's center of pressure where one model carries it, and between the two
            // models it is not (issue #106).
            let station = self.aero.component_station_m(index, out.mach)?;
            let p = DVec3::new(0.0, 0.0, -station);
            let (force, moment) =
                self.component_force(index, air_velocity_o_body + omega.cross(p), rho, sound)?;
            out.force += force;
            out.moment += moment;
            if table {
                let (force, moment) = self.component_force(index, v_cg, rho, sound)?;
                out.force -= force;
                out.moment -= moment;
            }
        }
        // Roll about the axis, from the fins' cant and against the roll rate:
        // `q A d (C_l0 cos α + C_lp p d/2V)`, the damping written as `ρ V A d² C_lp p/4`. The
        // cant meets the air as it runs along the axis, so its forcing follows the axial flow,
        // `cos α`: none broadside, reversed tail first, as the fins' normal force follows
        // `sin α` (ADR-011).
        let roll = self.aero.roll(out.mach)?;
        let d = self.aero.reference_diameter_m();
        out.moment.z += q * area * d * roll.forcing * angles.cos_alpha
            + 0.25 * rho * speed * area * d * d * roll.damping * omega.z;
        Ok(out)
    }
}

impl Vehicle {
    /// Component `index`'s normal and side force (body axes) and their moment about the nose tip,
    /// in the local air velocity `local` (body axes); zero below [`MIN_AIRSPEED_M_S`].
    fn component_force(
        &self,
        index: usize,
        local: DVec3,
        rho: f64,
        sound: f64,
    ) -> Result<(DVec3, DVec3), SimError> {
        let local_speed = local.length();
        if local_speed < MIN_AIRSPEED_M_S {
            return Ok((DVec3::ZERO, DVec3::ZERO));
        }
        let angles = flow_angles(local);
        let alpha_i = angles.alpha_rad;
        let normal = self.aero.component_normal_force(
            index,
            &Flow::new(local_speed / sound, alpha_i, angles.roll_rad),
        )?;
        // Fin normal force follows the crossflow `V sin α`, as the body terms do: the small-angle
        // slope times `sin α` rather than `α`, so it vanishes for axial flow either way (ADR-011).
        let fin_scale = if index >= self.first_fin_index && alpha_i > 0.0 {
            angles.sin_alpha / alpha_i
        } else {
            1.0
        };
        let q_i = 0.5 * rho * local_speed * local_speed * self.reference_area_m2 * fin_scale;
        let across = DVec3::new(angles.cos_roll, angles.sin_roll, 0.0);
        let side = DVec3::Z.cross(across);
        Ok((
            (across * normal.coefficient + side * normal.side_coefficient) * q_i,
            (side * -normal.moment_m + across * normal.side_moment_m) * q_i,
        ))
    }
}

/// The aerodynamic results of one evaluation.
#[derive(Debug, Clone, Copy, Default)]
struct Aerodynamics {
    force: DVec3,
    moment: DVec3,
    airspeed_m_s: f64,
    mach: f64,
    angle_of_attack_rad: f64,
    dynamic_pressure_pa: f64,
    axial_coefficient: f64,
}

/// The free-flight equations solved for the nose tip's acceleration `a_O` and the angular
/// acceleration `ω̇`, both in body axes: `T20` from `[T03, T04, F]` (the Coriolis-like term's
/// vector, the terms along the axis, and the external force), and `T21` from the jets' gyration
/// and the moments about `O`, less the moving parts' `ω × h + h′`.
pub(crate) fn free_motion(
    mass: &MassState,
    omega: DVec3,
    [t03, t04, forces]: [DVec3; 3],
    jet_gyration: DMat3,
    [weight_moment, aero_moment, thrust_moment]: [DVec3; 3],
) -> Result<(DVec3, DVec3), SimError> {
    let (m, r) = (mass.mass_kg, mass.cg_m);
    let t20 = -omega.cross(omega.cross(r * m)) + omega.cross(t03) + t04 + forces;
    let mut t21 = -omega.cross(mass.inertia_o * omega)
        + (jet_gyration - mass.inertia_o_rate) * omega
        + weight_moment
        + aero_moment
        + thrust_moment;
    if mass.relative_momentum != DVec3::ZERO || mass.relative_momentum_rate != DVec3::ZERO {
        t21 -= omega.cross(mass.relative_momentum) + mass.relative_momentum_rate;
    }
    let determinant = mass.inertia_cg.determinant();
    if !(determinant.is_finite() && determinant > 0.0) {
        return Err(SimError::Domain {
            what: "determinant of the inertia about the center of mass",
            value: determinant,
        });
    }
    let omega_dot = mass.inertia_cg.inverse() * (t21 - r.cross(t20));
    Ok((t20 / m - omega_dot.cross(r), omega_dot))
}

/// The drag of the open recovery devices: `D = −½ ρ (C_D S) |v| v` on the center of mass's air
/// velocity `air_velocity_cg_body` (body axes), with no moment about it.
///
/// Source: Knacke's steady drag on the drag area `C_D S` (`docs/physics/recovery.md`), the same
/// form RocketPy's parachute phase uses (`flight.py:2770-2774`, MIT). The airframe's own drag is
/// left out, as RocketPy leaves it out: the rocket's attitude under a canopy is not modeled.
fn canopy_drag(
    air: &hpr_atmos::AirState,
    air_velocity_cg_body: DVec3,
    drag_area_m2: f64,
) -> Aerodynamics {
    let speed = air_velocity_cg_body.length();
    let rho = air.density_kg_m3;
    let mut out = Aerodynamics {
        airspeed_m_s: speed,
        mach: speed / air.speed_of_sound_m_s,
        ..Aerodynamics::default()
    };
    if rho <= 0.0 || speed < MIN_AIRSPEED_M_S || drag_area_m2 <= 0.0 {
        return out;
    }
    out.angle_of_attack_rad = flow_angles(air_velocity_cg_body).alpha_rad;
    out.dynamic_pressure_pa = 0.5 * rho * speed * speed;
    out.force = air_velocity_cg_body * (-0.5 * rho * drag_area_m2 * speed);
    out
}

/// The total angle of attack and the flow roll of a body moving at `v` (body axes) through still
/// air, with their cosines and sines (`docs/physics/frames.md`).
#[derive(Debug, Clone, Copy, PartialEq)]
struct FlowAngles {
    /// `α`, rad in `[0, π]`: the angle between `z_B` and `v`.
    alpha_rad: f64,
    /// `φ`, rad in `[−π, π]`: the direction the air crosses the body, from `x_B` toward `y_B`,
    /// opposite the lateral velocity; zero when there is none.
    roll_rad: f64,
    /// `cos α = v_z/|v|`: within a few ulps of `cos(alpha_rad)`, as are the three below.
    cos_alpha: f64,
    /// `sin α = w/|v|`, `w` the crossflow. `w` comes from `hypot` and `|v|` from a square root of
    /// the sum of squares, which round apart, so it can exceed 1 by an ulp near α = 90°: clamp it
    /// before any `asin` or `sqrt(1 − sin²α)`.
    sin_alpha: f64,
    /// `cos φ = −v_x/w`.
    cos_roll: f64,
    /// `sin φ = −v_y/w`.
    sin_roll: f64,
}

/// The speed below which [`flow_angles`] takes the cosines and sines from the angles, `2⁻⁵⁰⁰`:
/// above it `|v|`'s squares lose nothing to underflow that a last bit would show.
const FLOW_RATIO_MIN_SPEED: f64 = 3.054_936_363_499_605e-151;

/// The flow angles of a body moving at `v` (body axes) through still air
/// (`docs/physics/frames.md`): with the crossflow `w = √(v_x² + v_y²)`,
///
/// - `α = atan2(w, v_z)`, and `cos α = v_z / |v|`, `sin α = w / |v|`;
/// - `φ = atan2(−v_y, −v_x)`, and `cos φ = −v_x / w`, `sin φ = −v_y / w`; with no crossflow
///   (`v_x = v_y = 0`) `φ = 0`, so `cos φ = 1` and `sin φ = 0`.
///
/// The cosines and sines are the same numbers as `cos` and `sin` of the angles, taken from the
/// components without the round trip through `atan2` (issue #285); they agree with that round trip
/// to a few units in the last place of 1. When `|v|` or `w` is too small or too large for the
/// quotients to hold every digit (zero, subnormal, overflowing or NaN), they come from the angles
/// as before, so the degenerate cases (`atan2(±0, ±0)`) give what they always gave.
fn flow_angles(v: DVec3) -> FlowAngles {
    let crossflow = v.x.hypot(v.y);
    // `atan2` keeps full precision near 0 and π, where `acos` loses half the digits.
    let alpha_rad = crossflow.atan2(v.z);
    let speed = v.length();
    let (cos_alpha, sin_alpha) = if (FLOW_RATIO_MIN_SPEED..=f64::MAX).contains(&speed) {
        (v.z / speed, crossflow / speed)
    } else {
        (alpha_rad.cos(), alpha_rad.sin())
    };
    let (roll_rad, cos_roll, sin_roll) = if v.x == 0.0 && v.y == 0.0 {
        (0.0, 1.0, 0.0)
    } else {
        let roll = (-v.y).atan2(-v.x);
        if (f64::MIN_POSITIVE..=f64::MAX).contains(&crossflow) {
            (roll, -v.x / crossflow, -v.y / crossflow)
        } else {
            (roll, roll.cos(), roll.sin())
        }
    };
    FlowAngles {
        alpha_rad,
        roll_rad,
        cos_alpha,
        sin_alpha,
        cos_roll,
        sin_roll,
    }
}

/// `u vᵀ`.
fn outer(u: DVec3, v: DVec3) -> DMat3 {
    DMat3::from_cols(u * v.x, u * v.y, u * v.z)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{UniformAir, analytic_environment, analytic_wind_environment, design};
    use hpr_atmos::ConstantWind;

    fn valetudo() -> Vehicle {
        let assembly = design("rocketpy-valetudo").assemble("example").unwrap();
        let aero = AeroModel::new(&assembly.layout).unwrap();
        Vehicle::new(assembly, aero).unwrap()
    }

    /// The engine's pitch damping is [`AeroModel::pitch_damping`]'s `C_mq` (M1.14b2): the Basic
    /// Finner with no motor, pitching slowly about its center of mass with the air straight along
    /// its axis there, feels `q̄ A d C_mq (q d/(2V))` about the center of mass, below and above
    /// Mach 1. The read-out is what the comparison with DREV's range fits uses, so it must be the
    /// engine's damping and not a model beside it.
    #[expect(
        clippy::approx_constant,
        reason = "the range table's fifth Mach number is 2.718: a Mach number, not e"
    )]
    #[test]
    fn the_engine_s_pitch_damping_is_the_model_s_read_out() {
        let mut rocket = serde_json::to_value(design("range-basic-finner")).unwrap();
        rocket["configurations"] = serde_json::json!([{ "id": "coast", "motors": [] }]);
        let rocket: hpr_design::Rocket = serde_json::from_value(rocket).unwrap();
        let assembly = rocket.assemble("coast").unwrap();
        let aero = AeroModel::new(&assembly.layout).unwrap();
        let vehicle = Vehicle::new(assembly, aero).unwrap();
        let air = UniformAir::sea_level().0;
        let cg = vehicle.assembly.mass_properties(0.0).cg_m;
        let d = vehicle.aero.reference_diameter_m();
        // A pitch rate of `q d/(2V)` = 1e-5. The body lift grows as the angle times its size, so
        // the two part by a share that falls with the rate; at this one it is inside the 1e-4
        // held below.
        let rate = 1e-5;
        for mach in [0.5, 1.077, 1.293, 1.832, 2.375, 2.718, 3.147] {
            let speed = mach * air.speed_of_sound_m_s;
            let omega = DVec3::new(2.0 * rate * speed / d, 0.0, 0.0);
            let along = DVec3::new(0.0, 0.0, speed);
            let out = vehicle
                .aerodynamics(
                    &air,
                    along - omega.cross(cg),
                    omega,
                    cg,
                    BurningAreas::default(),
                )
                .unwrap();
            assert_eq!(out.angle_of_attack_rad, 0.0, "Mach {mach}");
            let about_cg = out.moment - cg.cross(out.force);
            let q_area_d = 0.5 * air.density_kg_m3 * speed * speed * vehicle.reference_area_m2 * d;
            let engine = about_cg.x / (q_area_d * rate);
            let read_out = vehicle.aero.pitch_damping(mach, -cg.z).unwrap();
            assert!(read_out < 0.0, "Mach {mach}: {read_out}");
            assert!(
                (engine / read_out - 1.0).abs() < 1e-4,
                "Mach {mach}: the engine's {engine}, the read-out's {read_out}"
            );
            // Nothing in yaw or roll from a pure pitch rate.
            assert!(about_cg.y.abs() < 1e-9 * about_cg.x.abs(), "Mach {mach}");
            assert!(about_cg.z.abs() < 1e-9 * about_cg.x.abs(), "Mach {mach}");
        }
    }

    /// A motor in a pod burns into its pod's base, not the airframe's (ADR-092): Valetudo with
    /// two pods, each its own motor tube, takes the pods' two motors apart from its own.
    #[test]
    fn a_pod_s_motors_burn_into_the_pod_s_base() {
        let mut rocket = serde_json::to_value(design("rocketpy-valetudo")).unwrap();
        let material =
            serde_json::json!({ "name": "test", "density": { "kind": "bulk", "kg_m3": 1000.0 } });
        let pods = serde_json::json!({
            "id": "pods",
            "part": { "pod_set": { "count": 2, "radial_offset_m": 0.1, "angle_rad": 0.0 } },
            "position": { "from": "top", "aft_offset_m": 0.8 },
            "children": [{
                "id": "pod-tube",
                "part": { "body_tube": {
                    "length_m": 0.9, "outer_radius_m": 0.02, "thickness_m": 0.002,
                    "material": material } },
                "motor_mount": { "overhang_m": 0.0 }
            }]
        });
        rocket["stages"][0]["components"][1]["children"]
            .as_array_mut()
            .unwrap()
            .push(pods);
        let mut pod_motor = rocket["configurations"][0]["motors"][0].clone();
        pod_motor["mount"] = serde_json::json!("pod-tube");
        rocket["configurations"][0]["motors"]
            .as_array_mut()
            .unwrap()
            .push(pod_motor);
        let rocket: hpr_design::Rocket = serde_json::from_value(rocket).unwrap();
        let assembly = rocket.assemble("example").unwrap();
        let aero = AeroModel::new(&assembly.layout).unwrap();
        let vehicle = Vehicle::new(assembly, aero).unwrap();
        let pod_sets: Vec<_> = vehicle.motors.iter().map(|m| m.pod_set).collect();
        assert_eq!(pod_sets, [None, Some(0), Some(0)]);
        let area = vehicle.motors[1].area_m2;
        assert!(area > 0.0 && vehicle.motors[2].area_m2 == area);

        // The engine hands the pods' area to the pods' bases: its axial coefficient is the drag
        // model's with the two pod motors, and not with them on the airframe's base. A base's drag
        // is linear in its area until the base runs out, so the pods are narrower than their
        // motors here, for the two to differ.
        let air = UniformAir::sea_level().0;
        let speed = 50.0;
        let v = DVec3::new(0.0, 0.0, speed);
        let cg = vehicle.assembly.mass_properties(0.0).cg_m;
        let axial = |[airframe_m2, pods_m2]: [f64; 2]| {
            let areas = BurningAreas {
                airframe_m2,
                pods_m2: [pods_m2, 0.0, 0.0, 0.0],
            };
            vehicle
                .aerodynamics(&air, v, DVec3::ZERO, cg, areas)
                .unwrap()
                .axial_coefficient
        };
        let flow = Flow::new(speed / air.speed_of_sound_m_s, 0.0, 0.0);
        let reynolds_per_m = speed / air.kinematic_viscosity_m2_s();
        let pods = DragConditions::thrusting(reynolds_per_m, 0.0).with_pod_motors([
            2.0 * area,
            0.0,
            0.0,
            0.0,
        ]);
        let expected = vehicle.aero.drag(&flow, &pods).unwrap().axial_coefficient;
        assert_eq!(axial([0.0, 2.0 * area]), expected);
        assert!(std::f64::consts::PI * 0.02_f64.powi(2) < area);
        assert!((axial([2.0 * area, 0.0]) - expected).abs() > 1e-3);
    }

    /// Motors in two pod sets burn into their own sets' bases (ADR-168): Valetudo with a pair of
    /// pods narrower than their motors and a single pod wider than its. Each set's area comes off
    /// its own pods, so moving area between the sets moves the drag; past [`MOTOR_POD_SETS`] sets
    /// the aerodynamic model refuses the rocket by name.
    #[test]
    fn two_pod_sets_motors_burn_into_their_own_bases() {
        let material =
            serde_json::json!({ "name": "test", "density": { "kind": "bulk", "kg_m3": 1000.0 } });
        let pod_set = |id: &str, count: u32, radius_m: f64, angle_rad: f64| {
            serde_json::json!({
                "id": id,
                "part": { "pod_set": {
                    "count": count, "radial_offset_m": 0.15, "angle_rad": angle_rad } },
                "position": { "from": "top", "aft_offset_m": 0.8 },
                "children": [{
                    "id": format!("{id}-tube"),
                    "part": { "body_tube": {
                        "length_m": 0.9, "outer_radius_m": radius_m, "thickness_m": 0.002,
                        "material": material } },
                    "motor_mount": { "overhang_m": 0.0 }
                }]
            })
        };
        let with_sets = |sets: &[(&str, u32, f64)]| {
            let mut rocket = serde_json::to_value(design("rocketpy-valetudo")).unwrap();
            for (k, &(id, count, radius_m)) in sets.iter().enumerate() {
                rocket["stages"][0]["components"][1]["children"]
                    .as_array_mut()
                    .unwrap()
                    .push(pod_set(id, count, radius_m, 0.3 * k as f64));
                let mut motor = rocket["configurations"][0]["motors"][0].clone();
                motor["mount"] = serde_json::json!(format!("{id}-tube"));
                rocket["configurations"][0]["motors"]
                    .as_array_mut()
                    .unwrap()
                    .push(motor);
            }
            serde_json::from_value::<hpr_design::Rocket>(rocket).unwrap()
        };
        let rocket = with_sets(&[("pair", 2, 0.02), ("single", 1, 0.06)]);
        let assembly = rocket.assemble("example").unwrap();
        let aero = AeroModel::new(&assembly.layout).unwrap();
        let vehicle = Vehicle::new(assembly, aero).unwrap();
        let pod_sets: Vec<_> = vehicle.motors.iter().map(|m| m.pod_set).collect();
        assert_eq!(pod_sets, [None, Some(0), Some(0), Some(1)]);
        let area = vehicle.motors[1].area_m2;
        assert!(std::f64::consts::PI * 0.02_f64.powi(2) < area);
        assert!(area < std::f64::consts::PI * 0.06_f64.powi(2) - area);

        let air = UniformAir::sea_level().0;
        let speed = 50.0;
        let v = DVec3::new(0.0, 0.0, speed);
        let cg = vehicle.assembly.mass_properties(0.0).cg_m;
        let axial = |pods_m2: [f64; MOTOR_POD_SETS]| {
            let areas = BurningAreas {
                airframe_m2: 0.0,
                pods_m2,
            };
            vehicle
                .aerodynamics(&air, v, DVec3::ZERO, cg, areas)
                .unwrap()
                .axial_coefficient
        };
        let flow = Flow::new(speed / air.speed_of_sound_m_s, 0.0, 0.0);
        let reynolds_per_m = speed / air.kinematic_viscosity_m2_s();
        let split = [2.0 * area, area, 0.0, 0.0];
        let conditions = DragConditions::thrusting(reynolds_per_m, 0.0).with_pod_motors(split);
        let expected = vehicle
            .aero
            .drag(&flow, &conditions)
            .unwrap()
            .axial_coefficient;
        assert_eq!(axial(split), expected);
        // All of it in the pair, whose bases are already used up, leaves the single pod's base
        // whole; all of it in the single pod overfills that base.
        assert!(axial([3.0 * area, 0.0, 0.0, 0.0]) - expected > 1e-4);
        assert!((axial([0.0, 3.0 * area, 0.0, 0.0]) - expected).abs() > 1e-4);
        // The single pod's own area moves its base; more on the pair, already used up, moves
        // nothing.
        assert!(axial([2.0 * area, 0.0, 0.0, 0.0]) > expected);
        assert_eq!(axial([5.0 * area, area, 0.0, 0.0]), expected);

        let five: Vec<(String, u32, f64)> = (0..5).map(|k| (format!("set-{k}"), 1, 0.06)).collect();
        let five: Vec<(&str, u32, f64)> = five
            .iter()
            .map(|(id, n, r)| (id.as_str(), *n, *r))
            .collect();
        let layout = with_sets(&five).assemble("example").unwrap().layout;
        match AeroModel::new(&layout) {
            Err(hpr_aero::AeroError::Unsupported(why)) => {
                assert!(why.contains("motor mounts in 5 pod sets"), "{why}");
            }
            other => panic!("not refused: {other:?}"),
        }
    }

    #[test]
    fn a_supersonic_flow_takes_the_body_s_terms_at_its_mach_number() {
        // Faster than sound the nose and the cylinder behind it take the shock-expansion shares at
        // the flow's Mach number (ADR-034). With no rotation every component sees the same flow,
        // so the normal force is `q A Σ C_N,i` and its moment `q A Σ C_N,i X_i`, fins at
        // `sin α/α` (ADR-011).
        let vehicle = valetudo();
        let aero = &vehicle.aero;
        let covered = aero
            .supersonic_body()
            .expect("Valetudo's ogive nose is pointed")
            .covered;
        let air = UniformAir::sea_level().0;
        let alpha: f64 = 0.02;
        let cg = vehicle.assembly.mass_properties(10.0).cg_m;
        let normal = |mach: f64| {
            let speed = mach * air.speed_of_sound_m_s;
            let v = DVec3::new(alpha.sin(), 0.0, alpha.cos()) * speed;
            let out = vehicle
                .aerodynamics(&air, v, DVec3::ZERO, cg, BurningAreas::default())
                .unwrap();
            let q_area = 0.5 * air.density_kg_m3 * speed * speed * vehicle.reference_area_m2;
            let angles = flow_angles(v);
            let (a, roll) = (angles.alpha_rad, angles.roll_rad);
            let flow = Flow::new(mach, a, roll);
            let (mut force, mut moment, mut body) = (0.0, 0.0, 0.0);
            for index in 0..aero.component_count() {
                let n = aero.component_normal_force(index, &flow).unwrap();
                let scale = if index >= vehicle.first_fin_index {
                    a.sin() / a
                } else {
                    body += n.coefficient * f64::from(u8::from(index < covered));
                    1.0
                };
                force += n.coefficient * scale;
                moment += n.moment_m * scale;
            }
            let got = (
                out.force.truncate().length() / q_area,
                out.moment.truncate().length() / q_area,
            );
            (got, (force, moment), body)
        };
        for mach in [1.0, 2.0, 3.0] {
            let (got, want, _) = normal(mach);
            assert!(
                (got.0 - want.0).abs() <= 1e-12 * want.0,
                "Mach {mach}: {got:?} {want:?}"
            );
            assert!(
                (got.1 - want.1).abs() <= 1e-12 * want.1,
                "Mach {mach}: {got:?} {want:?}"
            );
        }
        // The nose and cylinder lift more at Mach 2 than slender-body theory's Mach-free terms.
        let (_, _, slender) = normal(1.0);
        let (_, _, supersonic) = normal(2.0);
        assert!(supersonic > 1.1 * slender, "{supersonic} vs {slender}");
    }

    #[test]
    fn mass_rates_match_the_motor_and_stay_inside_the_interval() {
        // The mass rate from the differences is the motor's `−F/c`; a window ending just after `t`
        // keeps the stencil inside it without losing accuracy.
        let vehicle = valetudo();
        let motor = &vehicle.assembly.motors[0].mounted.motor;
        for (t, window) in [
            (1.5, (1.4, 1.6)),
            (1.5, (1.0, 1.50001)),
            (0.00002, (0.0, 0.1)),
        ] {
            let state = vehicle.mass_state(t, window);
            let expected = -motor.state(t).mass_flow_kg_s;
            assert!(
                (state.mass_rate_kg_s - expected).abs() <= 1e-6 * expected.abs(),
                "t {t}: {} vs {expected}",
                state.mass_rate_kg_s
            );
        }
        let coasting = vehicle.mass_state(10.0, (9.0, 11.0));
        assert_eq!(coasting.mass_rate_kg_s, 0.0);
        assert_eq!(coasting.inertia_o_rate, DMat3::ZERO);
    }

    /// Under a mass history the inertia about the nose tip is the assembly's own about its
    /// center of mass, moved there by the parallel-axis theorem with the history's mass and
    /// center, `I_O = I_c + m (|r|² E − r rᵀ)`, and its rate is that expression's derivative:
    /// `ṁ (|r|² E − r rᵀ) + m (2 (r·r′) E − r′ rᵀ − r r′ᵀ)` with `I_c` fixed after burnout.
    #[test]
    fn a_mass_history_moves_the_assembly_s_inertia_by_the_parallel_axis_theorem() {
        let mut vehicle = valetudo();
        let own = vehicle
            .assembly
            .mass_properties_lit(10.0, &vehicle.ignition_s);
        // 20 kg falling to 16 kg and a center moving 1.0 m to 1.2 m aft over 20 s: at 10 s,
        // 18 kg at 1.1 m, ṁ = −0.2 kg/s and r′_z = −0.01 m/s (the center moves aft, −z_B).
        let history =
            crate::histories::MassHistory::new(vec![0.0, 20.0], vec![20.0, 16.0], vec![1.0, 1.2])
                .unwrap();
        vehicle.histories.mass = Some(history);
        let state = vehicle.mass_state(10.0, (9.0, 11.0));

        let (m, m_rate) = (18.0, -0.2);
        let r = DVec3::new(own.cg_m.x, own.cg_m.y, -1.1);
        let r_rate = DVec3::new(0.0, 0.0, -0.01);
        let outer = |a: DVec3, b: DVec3| DMat3::from_cols(a * b.x, a * b.y, a * b.z);
        let transfer = DMat3::IDENTITY * r.length_squared() - outer(r, r);
        let expected = own.inertia_kg_m2 + transfer * m;
        let expected_rate = transfer * m_rate
            + (DMat3::IDENTITY * (2.0 * r.dot(r_rate)) - outer(r_rate, r) - outer(r, r_rate)) * m;

        assert_eq!(state.inertia_cg, own.inertia_kg_m2);
        let close = |a: DMat3, b: DMat3, tolerance: f64| {
            (0..3).all(|i| (a.col(i) - b.col(i)).abs().max_element() <= tolerance)
        };
        assert!(
            close(state.inertia_o, expected, 1e-12 * expected.col(0).x.abs()),
            "{:?} vs {expected:?}",
            state.inertia_o
        );
        assert!(
            close(
                state.inertia_o_rate,
                expected_rate,
                1e-6 * expected_rate.col(0).x.abs()
            ),
            "{:?} vs {expected_rate:?}",
            state.inertia_o_rate
        );
        assert!((state.mass_rate_kg_s - m_rate).abs() < 1e-9);
        assert!((state.cg_rate_m_s - r_rate).length() < 1e-9);
    }

    #[test]
    fn rail_friction_is_coulomb_on_the_force_across_the_rail() {
        // In a vacuum on a rail at 60°, friction removes exactly μ g cos E from the acceleration
        // along the rail: the weight's share across the rail is the only normal force, and the
        // mass terms act along the axis.
        let vehicle = valetudo();
        let environment = analytic_environment(UniformAir::vacuum(), 9.806_65);
        let elevation = std::f64::consts::FRAC_PI_3;
        let state = State {
            position_enu_m: DVec3::new(0.0, 0.0, 10.0),
            velocity_enu_m_s: DVec3::ZERO,
            attitude: crate::rail::Rail {
                elevation_rad: elevation,
                ..crate::rail::Rail::vertical(3.0)
            }
            .attitude(),
            body_rate_rad_s: DVec3::ZERO,
        };
        let along = |mu: f64| {
            vehicle
                .evaluate(
                    &environment,
                    mu,
                    Conditions {
                        phase: Phase::Rail,
                        window: (1.0, 2.0),
                        drag_area_m2: 0.0,
                        pivot: None,
                    },
                    1.5,
                    &state.to_array(),
                )
                .unwrap()
        };
        let (free, rubbing) = (along(0.0), along(0.3));
        let mass = vehicle.mass_state(1.5, (1.0, 2.0)).mass_kg;
        let expected = 0.3 * mass * 9.806_65 * elevation.cos();
        assert!((free.rail_force_n - rubbing.rail_force_n - expected).abs() < 1e-9 * expected);
        let direction = state.unit_attitude().mul_vec3(DVec3::Z);
        let difference = free.acceleration_enu_m_s2 - rubbing.acceleration_enu_m_s2;
        assert!((difference - direction * (expected / mass)).length() < 1e-12);
    }

    /// The tip-off phase's state for [`valetudo`] on a rail at `elevation_rad` heading north,
    /// sliding at `speed_m_s` with its axis along the rail and no turning rate, and the pivot:
    /// the middle of its last guide, on the rail's line.
    fn tipping(elevation_rad: f64, speed_m_s: f64) -> (Vehicle, State, crate::rail::Pivot) {
        let vehicle = valetudo();
        let rail = crate::rail::Rail {
            elevation_rad,
            ..crate::rail::Rail::vertical(5.0)
        };
        let guides = crate::rail::Guides::of(&vehicle.assembly);
        let pivot = crate::rail::Pivot {
            point_m: DVec3::new(0.0, 0.0, -guides.pivot_station_m.unwrap()),
            rail_enu: rail.direction_enu(),
        };
        let state = State {
            position_enu_m: DVec3::new(0.0, 0.0, 10.0),
            velocity_enu_m_s: rail.direction_enu() * speed_m_s,
            attitude: rail.attitude(),
            body_rate_rad_s: DVec3::ZERO,
        };
        (vehicle, state, pivot)
    }

    fn tip_off_at(
        vehicle: &Vehicle,
        environment: &Environment,
        (state, pivot): (&State, crate::rail::Pivot),
        (friction, t): (f64, f64),
    ) -> Evaluation {
        vehicle
            .evaluate(
                environment,
                friction,
                Conditions {
                    phase: Phase::TipOff,
                    window: (t - 0.5, t + 0.5),
                    drag_area_m2: 0.0,
                    pivot: Some(pivot),
                },
                t,
                &state.to_array(),
            )
            .unwrap()
    }

    #[test]
    fn tip_off_turns_a_fixed_mass_as_a_pendulum_about_its_last_guide() {
        // ADR-357 decision 4, M1.14b9: at the instant the forward guide leaves, a body of fixed
        // mass with no thrust and no air turns nose-down at m g r cos θ / (I + m r²), with r the
        // distance along the axis from the last guide to the center of mass, I the inertia about
        // the center of mass for a turn in the rail's vertical plane and θ the rail's angle above
        // the horizontal. Long after burnout the mass is fixed and nothing pushes; the rail leans
        // 5° to 60° off the vertical, and the rocket slides up it or sits still.
        let g = 9.806_65;
        let environment = analytic_environment(UniformAir::vacuum(), g);
        for (elevation_deg, speed_m_s) in
            [(85.0_f64, 25.0), (84.0, 0.0), (60.0, 12.0), (30.0, 40.0)]
        {
            let theta = elevation_deg.to_radians();
            let (vehicle, state, pivot) = tipping(theta, speed_m_s);
            let t = vehicle.burnout_s() + 100.0;
            let evaluation = tip_off_at(&vehicle, &environment, (&state, pivot), (0.0, t));
            let mass = evaluation.mass;
            assert_eq!(mass.mass_rate_kg_s, 0.0);
            assert_eq!(evaluation.thrust_n, 0.0);
            assert_eq!(evaluation.dynamic_pressure_pa, 0.0);
            // The center of mass is on the axis, so r is a distance along it.
            assert!(mass.cg_m.x.abs() < 1e-12 && mass.cg_m.y.abs() < 1e-12);
            let r = mass.cg_m.z - pivot.point_m.z;
            assert!(
                r > 0.3,
                "the center of mass is ahead of the last guide by {r} m"
            );
            // The turn's axis: horizontal, square to the rail's vertical plane, nose-down by
            // the right-hand rule.
            let to_body = state.unit_attitude().conjugate();
            let axis = to_body.mul_vec3(DVec3::Z.cross(pivot.rail_enu).normalize());
            let inertia = axis.dot(mass.inertia_cg * axis);
            let expected = mass.mass_kg * g * r * theta.cos() / (inertia + mass.mass_kg * r * r);
            let turning = DVec3::from_slice(&evaluation.derivative[10..13]);
            assert!(
                (turning - axis * expected).length() <= 1e-9 * expected,
                "rail at {elevation_deg} deg: {turning:?} against {expected} rad/s² about {axis:?}"
            );
            // Nose-down: the nose's direction gains a downward rate.
            let nose_rate = state.unit_attitude().mul_vec3(turning.cross(DVec3::Z));
            assert!(nose_rate.z < 0.0);
            // And the pivot keeps to the rail's line: its acceleration has no part across it.
            let rail_body = to_body.mul_vec3(pivot.rail_enu);
            let pivot_acceleration =
                to_body.mul_vec3(evaluation.acceleration_enu_m_s2) + turning.cross(pivot.point_m);
            let across = pivot_acceleration - rail_body * pivot_acceleration.dot(rail_body);
            assert!(across.length() < 1e-12, "{across:?}");
            // Along it, gravity alone: −g sin θ.
            assert!((pivot_acceleration.dot(rail_body) + g * theta.sin()).abs() < 1e-12);
        }
    }

    #[test]
    fn tip_off_holds_the_pivot_and_the_roll_under_thrust_air_and_a_turning_rate() {
        // The three conditions, checked from the outside on a burning rocket in a crosswind
        // that already turns and rolls: the pivot's acceleration has no part across the rail,
        // the roll acceleration is zero, and what the guide adds is a force through the pivot
        // (its moment about the pivot is along the long axis alone).
        let environment = analytic_wind_environment(
            UniformAir::sea_level(),
            9.806_65,
            ConstantWind::new(8.0, 1.2).unwrap(),
        );
        let (vehicle, mut state, pivot) = tipping(84.0_f64.to_radians(), 22.0);
        state.body_rate_rad_s = DVec3::new(0.05, -0.03, 0.0);
        // Turned a little off the rail already.
        state.attitude =
            (state.attitude * DQuat::from_scaled_axis(DVec3::new(0.002, -0.001, 0.0))).normalize();
        let t = 0.4;
        let window = (0.0, 1.0);
        let at = |phase: Phase, friction: f64| {
            vehicle
                .evaluate(
                    &environment,
                    friction,
                    Conditions {
                        phase,
                        window,
                        drag_area_m2: 0.0,
                        pivot: (phase == Phase::TipOff).then_some(pivot),
                    },
                    t,
                    &state.to_array(),
                )
                .unwrap()
        };
        let free = at(Phase::Free, 0.0);
        assert!(free.thrust_n > 100.0 && free.dynamic_pressure_pa > 100.0);
        let to_body = state.unit_attitude().conjugate();
        let rail_body = to_body.mul_vec3(pivot.rail_enu);
        let omega = state.body_rate_rad_s;
        let p = pivot.point_m;
        for friction in [0.0, 0.3] {
            let held = at(Phase::TipOff, friction);
            let turning = DVec3::from_slice(&held.derivative[10..13]);
            assert_eq!(turning.z, 0.0);
            let acceleration = to_body.mul_vec3(held.acceleration_enu_m_s2);
            let pivot_acceleration = acceleration + turning.cross(p) + omega.cross(omega.cross(p));
            let across = pivot_acceleration - rail_body * pivot_acceleration.dot(rail_body);
            assert!(across.length() < 1e-10, "μ = {friction}: {across:?}");
            // What the guide adds, from the two evaluations: a force (the center of mass's
            // acceleration changes by F/m) and a moment about the center of mass.
            let r = held.mass.cg_m;
            let free_turning = DVec3::from_slice(&free.derivative[10..13]);
            let center = |a: DVec3, w: DVec3| a + w.cross(r) + omega.cross(omega.cross(r));
            let force = (center(acceleration, turning)
                - center(to_body.mul_vec3(free.acceleration_enu_m_s2), free_turning))
                * held.mass.mass_kg;
            let moment = held.mass.inertia_cg * (turning - free_turning);
            // About the pivot, only the roll moment is left.
            let about_pivot = moment - (p - r).cross(force);
            assert!(
                about_pivot.truncate().length() < 1e-9 * force.length().max(1.0),
                "μ = {friction}: {about_pivot:?}"
            );
            // Friction: μ times the force across the rail, against the sliding.
            let along = force.dot(rail_body);
            let normal = (force - rail_body * along).length();
            assert!(normal > 1.0, "the guide carries {normal} N");
            assert!(
                (along + friction * normal).abs() < 1e-9 * normal,
                "μ = {friction}: {along} N along the rail against {normal} N across"
            );
        }
    }

    #[test]
    fn jet_damping_matches_the_classical_form() {
        // For an axisymmetric rocket turning slowly about a transverse axis in a vacuum, the
        // equations about the nose tip reduce to the classical jet-damping result about the center
        // of mass: I_c ω̇ = [ṁ (r_e²/4 + l²) − İ_c] ω, with l from the center of mass to the nozzle
        // exit and ṁ < 0. Every term on the right is computed here independently of the equations.
        let vehicle = valetudo();
        let environment = analytic_environment(UniformAir::vacuum(), 0.0);
        let placed = &vehicle.assembly.motors[0];
        let motor = &placed.mounted.motor;
        let exit_radius = motor.nozzle().map_or(0.0, |n| n.exit_radius_m);
        assert!(exit_radius > 0.0);
        let t = 1.5;
        let window = (1.0, 2.0);
        let rate = 0.2;
        let state = State {
            position_enu_m: DVec3::new(0.0, 0.0, 1000.0),
            velocity_enu_m_s: DVec3::new(0.0, 0.0, 50.0),
            attitude: DQuat::IDENTITY,
            body_rate_rad_s: DVec3::new(0.0, rate, 0.0),
        };
        let evaluation = vehicle
            .evaluate(
                &environment,
                0.0,
                Conditions {
                    phase: Phase::Free,
                    window,
                    drag_area_m2: 0.0,
                    pivot: None,
                },
                t,
                &state.to_array(),
            )
            .unwrap();
        let omega_dot = DVec3::from_slice(&evaluation.derivative[10..13]);

        let props = vehicle.assembly.mass_properties(t);
        let h = 1e-4;
        let inertia_rate = (vehicle
            .assembly
            .mass_properties(t + h)
            .inertia_kg_m2
            .y_axis
            .y
            - vehicle
                .assembly
                .mass_properties(t - h)
                .inertia_kg_m2
                .y_axis
                .y)
            / (2.0 * h);
        let mdot = -motor.state(t).mass_flow_kg_s;
        let lever = placed.nozzle_m.z - props.cg_m.z;
        let inertia = props.inertia_kg_m2.y_axis.y;
        let expected = (mdot * (0.25 * exit_radius * exit_radius + lever * lever) - inertia_rate)
            * rate
            / inertia;
        assert!(expected < 0.0, "jet damping must damp: {expected}");
        assert!(
            (omega_dot.y - expected).abs() <= 1e-6 * expected.abs(),
            "{} vs {expected}",
            omega_dot.y
        );
        assert!(omega_dot.x.abs() + omega_dot.z.abs() < 1e-12);
    }

    #[test]
    fn flow_angles_follow_the_frames_conventions() {
        // Moving along +z_B: no angle of attack.
        let alpha = flow_angles(DVec3::Z).alpha_rad;
        assert_eq!(alpha, 0.0);
        // Moving along +z_B and +x_B: the air crosses the body toward −x_B (φ = π).
        let angles = flow_angles(DVec3::new(1.0, 0.0, 1.0));
        assert!((angles.alpha_rad - std::f64::consts::FRAC_PI_4).abs() < 1e-15);
        assert!((angles.roll_rad.abs() - std::f64::consts::PI).abs() < 1e-15);
        // Moving along −y_B only: the air crosses toward +y_B (φ = π/2), α = 90°.
        let angles = flow_angles(-DVec3::Y);
        assert!((angles.alpha_rad - std::f64::consts::FRAC_PI_2).abs() < 1e-15);
        assert!((angles.roll_rad - std::f64::consts::FRAC_PI_2).abs() < 1e-15);
        // Tail first.
        let alpha = flow_angles(-DVec3::Z).alpha_rad;
        assert!((alpha - std::f64::consts::PI).abs() < 1e-15);
    }

    /// The flow angles as they were taken before issue #285: `atan2`, then `cos` and `sin` of the
    /// angles.
    fn flow_angles_by_atan2(v: DVec3) -> FlowAngles {
        let alpha_rad = v.x.hypot(v.y).atan2(v.z);
        let roll_rad = if v.x == 0.0 && v.y == 0.0 {
            0.0
        } else {
            (-v.y).atan2(-v.x)
        };
        FlowAngles {
            alpha_rad,
            roll_rad,
            cos_alpha: alpha_rad.cos(),
            sin_alpha: alpha_rad.sin(),
            cos_roll: roll_rad.cos(),
            sin_roll: roll_rad.sin(),
        }
    }

    /// The fields' bits, so that `+0` and `−0` differ.
    fn flow_bits(a: FlowAngles) -> [u64; 6] {
        [
            a.alpha_rad,
            a.roll_rad,
            a.cos_alpha,
            a.sin_alpha,
            a.cos_roll,
            a.sin_roll,
        ]
        .map(f64::to_bits)
    }

    /// How far the cosines and sines taken from the components may sit from `cos` and `sin` of
    /// the `atan2` angles, absolute (they are at most 1): `atan2`'s error of up to one unit in the
    /// last place of an angle up to π (`2ε`), the `cos` or `sin` rounding (`ε/2`), and the
    /// quotient's own (`|v|` or `w` and the division, under `2ε`).
    const FLOW_TRIG_TOLERANCE: f64 = 5.0 * f64::EPSILON;

    #[test]
    fn flow_angles_cut_off_where_v_s_squares_stop_underflowing() {
        assert_eq!(FLOW_RATIO_MIN_SPEED, 2f64.powi(-500));
    }

    /// Zero velocity, with every sign of zero, and the purely axial flows give what the `atan2`
    /// path gave, bit for bit, except where that path's `sin(fl(π))` and `cos(fl(π/2))` leave
    /// `1.2e-16` and `6.1e-17` in place of zero: there the quotients give the exact zero.
    #[test]
    fn flow_angles_keep_the_degenerate_cases() {
        let zeros = [0.0, -0.0];
        for x in zeros {
            for y in zeros {
                // No velocity: `atan2(0, ±0)` gives `α = 0` or `π`, and `φ = 0`, as before.
                for z in zeros {
                    let v = DVec3::new(x, y, z);
                    assert_eq!(
                        flow_bits(flow_angles(v)),
                        flow_bits(flow_angles_by_atan2(v))
                    );
                }
                // Nose first along the axis: α = 0, φ = 0, exactly as before.
                for z in [1e-300, 1.0, 340.0, 1e300] {
                    let v = DVec3::new(x, y, z);
                    assert_eq!(
                        flow_bits(flow_angles(v)),
                        flow_bits(flow_angles_by_atan2(v))
                    );
                }
                // Tail first along the axis: α = π and φ = 0 as before, `cos α = −1` and
                // `sin α = +0`, where the `atan2` path gave `sin(fl(π)) = 1.2e-16`.
                for z in [-1.0, -340.0] {
                    let v = DVec3::new(x, y, z);
                    let (got, was) = (flow_angles(v), flow_angles_by_atan2(v));
                    assert_eq!(got.alpha_rad.to_bits(), was.alpha_rad.to_bits());
                    assert_eq!(got.roll_rad.to_bits(), was.roll_rad.to_bits());
                    assert_eq!(got.alpha_rad, std::f64::consts::PI);
                    assert_eq!(got.roll_rad.to_bits(), 0.0f64.to_bits());
                    assert_eq!(got.cos_alpha, -1.0);
                    assert_eq!(got.sin_alpha.to_bits(), 0.0f64.to_bits());
                    assert_eq!((got.cos_roll, got.sin_roll.to_bits()), (1.0, 0));
                    assert_eq!(was.sin_alpha, std::f64::consts::PI.sin());
                }
            }
        }
        // Crossflow along ±x_B only, with either zero along y_B: φ keeps `atan2`'s ±π or ±0,
        // and `sin φ` its sign, now an exact zero where `sin(±fl(π))` was ∓1.2e-16.
        for (x, y) in [(1.0, 0.0), (1.0, -0.0), (-1.0, 0.0), (-1.0, -0.0)] {
            let v = DVec3::new(x, y, 0.0);
            let (got, was) = (flow_angles(v), flow_angles_by_atan2(v));
            assert_eq!(got.alpha_rad.to_bits(), was.alpha_rad.to_bits());
            assert_eq!(got.roll_rad.to_bits(), was.roll_rad.to_bits());
            assert_eq!(got.cos_roll, -x);
            assert_eq!(got.sin_roll, 0.0);
            assert_eq!(
                got.sin_roll.is_sign_negative(),
                was.sin_roll.is_sign_negative()
            );
            // Broadside: `cos α` is the exact zero, where `cos(fl(π/2))` was 6.1e-17.
            assert_eq!(got.cos_alpha.to_bits(), 0.0f64.to_bits());
            assert_eq!(got.sin_alpha, 1.0);
            assert_eq!(was.cos_alpha, std::f64::consts::FRAC_PI_2.cos());
        }
        // A subnormal crossflow, or a speed whose squares underflow, would cost the quotients
        // their digits (`hypot(5e-324, 5e-324)` rounds to `5e-324`): there `cos φ` and `sin φ`,
        // or `cos α` and `sin α`, come from the angles, bit for bit as before.
        let tiny = f64::from_bits(1);
        for v in [
            DVec3::new(tiny, tiny, 1.0),
            DVec3::new(-tiny, 3.0 * tiny, -1.0),
            DVec3::new(tiny, -tiny, 0.0),
        ] {
            let (got, was) = (
                flow_bits(flow_angles(v)),
                flow_bits(flow_angles_by_atan2(v)),
            );
            assert_eq!(
                [got[0], got[1], got[4], got[5]],
                [was[0], was[1], was[4], was[5]]
            );
        }
        let v = DVec3::new(1e-160, -1e-160, 1e-160);
        let (got, was) = (flow_angles(v), flow_angles_by_atan2(v));
        assert_eq!(flow_bits(got)[..4], flow_bits(was)[..4]);
    }

    /// One velocity component for [`flow_angles_match_the_atan2_path`]: zeros of both signs,
    /// flight-sized values, tiny ones, subnormals and the full range of normal numbers.
    fn flow_component() -> impl proptest::strategy::Strategy<Value = f64> {
        use proptest::prelude::*;
        prop_oneof![
            Just(0.0),
            Just(-0.0),
            -1e3..1e3,
            -1e-6..1e-6,
            -1e-150..1e-150,
            proptest::num::f64::SUBNORMAL
                | proptest::num::f64::POSITIVE
                | proptest::num::f64::NEGATIVE,
            proptest::num::f64::NORMAL
                | proptest::num::f64::SUBNORMAL
                | proptest::num::f64::POSITIVE
                | proptest::num::f64::NEGATIVE,
        ]
    }

    proptest::proptest! {
        #![proptest_config(proptest::prelude::ProptestConfig::with_cases(20_000))]

        /// The angles are the `atan2` path's, bit for bit, and the cosines and sines are within
        /// [`FLOW_TRIG_TOLERANCE`] of its `cos` and `sin`, on the unit circle, and of the sign the
        /// components give.
        #[test]
        fn flow_angles_match_the_atan2_path(
            x in flow_component(),
            y in flow_component(),
            z in flow_component(),
        ) {
            let v = DVec3::new(x, y, z);
            let (got, was) = (flow_angles(v), flow_angles_by_atan2(v));
            proptest::prop_assert_eq!(got.alpha_rad.to_bits(), was.alpha_rad.to_bits());
            proptest::prop_assert_eq!(got.roll_rad.to_bits(), was.roll_rad.to_bits());
            let pairs = [
                (got.cos_alpha, was.cos_alpha),
                (got.sin_alpha, was.sin_alpha),
                (got.cos_roll, was.cos_roll),
                (got.sin_roll, was.sin_roll),
            ];
            for (new, old) in pairs {
                proptest::prop_assert!(
                    (new - old).abs() <= FLOW_TRIG_TOLERANCE,
                    "{v:?}: {new:e} against {old:e}"
                );
            }
            for (c, s) in [(got.cos_alpha, got.sin_alpha), (got.cos_roll, got.sin_roll)] {
                proptest::prop_assert!((c.hypot(s) - 1.0).abs() <= 2.0 * f64::EPSILON);
            }
            // The signs the components give: `sin α ≥ 0`; `cos α` goes with `v_z`, `cos φ` with
            // `−v_x` and `sin φ` with `−v_y` wherever the quotients are taken.
            proptest::prop_assert!(got.sin_alpha.is_sign_positive());
            let speed = v.length();
            if (FLOW_RATIO_MIN_SPEED..=f64::MAX).contains(&speed) && z != 0.0 {
                proptest::prop_assert_eq!(got.cos_alpha.is_sign_negative(), z < 0.0);
            }
            let crossflow = x.hypot(y);
            if (f64::MIN_POSITIVE..=f64::MAX).contains(&crossflow) {
                proptest::prop_assert_eq!(got.cos_roll.is_sign_negative(), x.is_sign_positive());
                proptest::prop_assert_eq!(got.sin_roll.is_sign_negative(), y.is_sign_positive());
            }
        }
    }

    #[test]
    fn outer_product_is_u_v_transpose() {
        let m = outer(DVec3::new(1.0, 2.0, 3.0), DVec3::new(4.0, 5.0, 6.0));
        assert_eq!(m.row(1), DVec3::new(8.0, 10.0, 12.0));
        assert_eq!(m.col(2), DVec3::new(6.0, 12.0, 18.0));
    }
}
