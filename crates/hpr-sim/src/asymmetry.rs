//! Small asymmetries of a rocket as built: a motor whose thrust runs off the axis, and fins glued
//! on a fraction of a degree off. A design file draws the rocket true, so a flight takes these from
//! outside ([`crate::Simulation::with_asymmetries`]); with none, it flies as drawn.
//!
//! The third asymmetry, a center of gravity off the axis, is a design's own field
//! ([`hpr_design::Overrides::cg_xy_m`]) and needs nothing here.
//!
//! **Thrust.** Motor `k`'s thrust `T_k` acts along `u_k` through the point `n_k + e_k`, with `n_k`
//! the center of its nozzle exit, `e_k = (e_x, e_y, 0)` the offset and `δ = (δ_x, δ_y)` the tilt
//! ([`ThrustMisalignment`]):
//!
//! ```text
//! u_k = (sin|δ| δ_x/|δ|, sin|δ| δ_y/|δ|, cos|δ|)
//! T   = Σ T_k u_k,      M_T = Σ (n_k + e_k) × T_k u_k
//! ```
//!
//! about the nose tip `O`, in body axes (`docs/physics/frames.md`). The nozzle's mass-flow terms,
//! jet damping among them, keep the nominal exit `n_k`. They would change by about the offset over
//! the nozzle's distance from the center of mass. That is 0.2% for 1 mm on a rocket whose nozzle is
//! 0.5 m behind it. An offset alone has the moment `e × T ẑ` RocketPy gives its thrust
//! eccentricity (`Rocket.add_thrust_eccentricity`, RocketPy 1.13.0, MIT). The problem's form is a jet
//! malalignment of a small angle and an arm. It is Rosser, Newton and Gross's, in *Mathematical
//! Theory of Rocket Flight* (1947), chapter III.
//!
//! **Fins.** Fin `k` of a set stands at `θ_k = θ_0 + 2πk/N` from `x_B` toward `y_B`, and is set at
//! `δ_k` more than the set's cant ([`FinMisalignment`]). It lifts as at that angle of attack
//! (Barrowman 1967 §3.13; [`hpr_aero::FinSetAero::incidence`]), along its own normal
//! `t_k = (−sin θ_k, cos θ_k, 0)`, in the set's local air of speed `V_i` and angle `α_i`:
//!
//! ```text
//! F   = −½ ρ V_i² A cos α_i (C_Nα1 f_N K_T(B)) Σ δ_k t_k       at the set's center of pressure
//! M_z = −½ ρ V² A d cos α (C_lδ k_T(B)) Σ δ_k
//! ```
//!
//! The signs are the cant's: a positive incidence turns fin 0's leading edge toward `−y_B` and
//! rolls the rocket toward `−z_B`. Fins all turned alike sum to no force and to the cant's roll.
//! A set can be given its own force slope against Mach number in place of `C_Nα1 f_N K_T(B)`
//! ([`FinMisalignment::slope_per_rad`]). [`crate::Simulation::with_normal_force_table`] does the same
//! for the drawn rocket's normal force. The same lift spins the rocket and slows its spin. So the
//! set's roll scales whole, the forcing `C_lδ` and the damping `C_lp` alike
//! ([`hpr_aero::AeroModel::roll`]). On a rocket with no other fins or pods the spin then settles
//! where it would have, at `p = −(C_l/C_lp)(2V/d)`, sooner or later.
//!
//! **Left out.** The drag of a fin's incidence (second order in `δ`) and a stalled fin. A pod's fins
//! and a tube fin set are refused. The moment the rail's guides hold on the rail is left out too.
//! Limits and evidence: `docs/physics/asymmetries.md`.

use hpr_aero::{AeroModel, FinIncidence, MAX_CANT_RAD, Roll};
use hpr_core::DVec3;
use hpr_core::interp::{Extrapolation, Interpolation, Table1D};
use serde::{Deserialize, Serialize};

use crate::error::SimError;

/// The largest thrust tilt a flight takes, 15°, as the largest fin cant: far past any motor mount
/// that holds a motor, so a larger one is a slip of units.
pub const MAX_THRUST_TILT_RAD: f64 = MAX_CANT_RAD;

/// A rocket's asymmetries as built. The default has none, and flies bit for bit as a flight given
/// no asymmetries.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Asymmetries {
    /// Each motor's thrust line, in the order of the assembly's motors
    /// ([`hpr_design::Assembly::motors`]); empty when every thrust runs down the axis of its
    /// nozzle.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub thrust: Vec<ThrustMisalignment>,
    /// The fin sets whose fins are off their cant, each named once; a set not named has none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fins: Vec<FinMisalignment>,
}

/// Where a motor's thrust runs against its drawn line: straight forward, along `+z_B`, through the
/// center of its nozzle exit.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ThrustMisalignment {
    /// The thrust's tilt from `+z_B` toward `x_B` and toward `y_B`, rad, about the center of the
    /// nozzle exit. The two are one tilt's components: its size is `√(δ_x² + δ_y²)`.
    #[serde(default)]
    pub tilt_rad: [f64; 2],
    /// How far the thrust's line is moved at the nozzle exit, along `x_B` and `y_B`, m.
    #[serde(default)]
    pub offset_m: [f64; 2],
}

/// How far each fin of a set is turned from the set's own cant.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FinMisalignment {
    /// The fin set's id in the design.
    pub fin_set: String,
    /// Each fin's incidence beyond the set's cant, rad, one per fin from fin 0 round toward
    /// `y_B`; positive as a cant is ([`hpr_design::FinSet::cant_rad`]).
    pub incidence_rad: Vec<f64>,
    /// One fin's force per radian of its own incidence, on the rocket's reference area and with the
    /// body's part, against Mach number: rows of `[Mach, slope]`, two or more, straight between
    /// them and held past the ends. It stands in for HPR Sim's own
    /// ([`hpr_aero::FinSetAero::incidence`]), for a slope measured or taken from another program,
    /// and scales the set's roll with it: the errors', the cant's and a spin's damping. The set's
    /// normal force at an angle of attack stays as it is. Empty, the default, flies HPR Sim's own.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub slope_per_rad: Vec<[f64; 2]>,
}

impl FinMisalignment {
    /// Whether it changes nothing.
    fn is_none(&self) -> bool {
        self.slope_per_rad.is_empty() && self.incidence_rad.iter().all(|&delta| delta == 0.0)
    }

    /// Its force slope against Mach number, `None` for HPR Sim's own, moved to a reference area
    /// `1/area_ratio` times the one it was given on.
    fn slope_table(&self, area_ratio: f64) -> Result<Option<Table1D>, SimError> {
        if self.slope_per_rad.is_empty() {
            return Ok(None);
        }
        let (machs, slopes): (Vec<f64>, Vec<f64>) =
            self.slope_per_rad.iter().map(|&[m, s]| (m, s)).unzip();
        let below = |values: &[f64]| values.iter().copied().find(|value| *value < 0.0);
        for (what, value) in [
            ("a fin's force slope's Mach number", below(&machs)),
            ("a fin's force slope, per rad", below(&slopes)),
        ] {
            if let Some(value) = value {
                return Err(SimError::Domain { what, value });
            }
        }
        Ok(Some(Table1D::new(
            machs,
            slopes.iter().map(|slope| slope * area_ratio).collect(),
            Interpolation::Linear,
            Extrapolation::Clamp,
        )?))
    }
}

impl ThrustMisalignment {
    /// Whether it moves nothing.
    fn is_none(&self) -> bool {
        self.tilt_rad == [0.0; 2] && self.offset_m == [0.0; 2]
    }

    /// The thrust's unit vector, in body axes.
    fn direction(&self) -> DVec3 {
        let [x, y] = self.tilt_rad;
        let tilt = x.hypot(y);
        if tilt == 0.0 {
            return DVec3::Z;
        }
        let across = tilt.sin() / tilt;
        DVec3::new(x * across, y * across, tilt.cos())
    }

    /// Checks that the offset is finite and the tilt within [`MAX_THRUST_TILT_RAD`].
    fn validate(&self) -> Result<(), SimError> {
        let tilt = self.tilt_rad[0].hypot(self.tilt_rad[1]);
        if !(tilt.is_finite() && tilt <= MAX_THRUST_TILT_RAD) {
            return Err(SimError::Domain {
                what: "thrust tilt, rad (at most 15°)",
                value: tilt,
            });
        }
        for value in self.offset_m {
            if !value.is_finite() {
                return Err(SimError::Domain {
                    what: "thrust offset, m",
                    value,
                });
            }
        }
        Ok(())
    }
}

/// A motor's thrust line as the equations take it: along `direction` through `point_m`, both in
/// body axes.
#[derive(Debug, Clone, Copy)]
pub(crate) struct ThrustLine {
    pub(crate) direction: DVec3,
    pub(crate) point_m: DVec3,
}

impl ThrustLine {
    /// Straight forward through the center of the nozzle exit.
    pub(crate) fn nominal(nozzle_m: DVec3) -> Self {
        Self {
            direction: DVec3::Z,
            point_m: nozzle_m,
        }
    }
}

/// A fin set's misalignment as the equations take it.
#[derive(Debug, Clone)]
pub(crate) struct FinTrim {
    /// The set's index in [`AeroModel::fin_sets`].
    pub(crate) set: usize,
    /// `Σ δ_k t_k`, rad: which way, and how much, the fins' incidences push the tail (before the
    /// sign), in body axes.
    pub(crate) push_rad: DVec3,
    /// `Σ δ_k`, rad: what is left as a cant of one fin.
    pub(crate) sum_rad: f64,
    /// One fin's force slope against Mach number in place of the set's own.
    slope: Option<Table1D>,
}

impl FinTrim {
    /// At `mach`: one fin's force, station and roll per radian of incidence, on the given slope
    /// where there is one, and what that slope adds to the roll of the set as drawn, its cant's and
    /// its damping (none on the model's own).
    pub(crate) fn incidence(
        &self,
        aero: &AeroModel,
        mach: f64,
    ) -> Result<(FinIncidence, Roll), SimError> {
        let set = &aero.fin_sets()[self.set];
        let mut fin = set.incidence(mach)?;
        let mut drawn = Roll::default();
        if let Some(slope) = &self.slope {
            let given = slope.lookup(mach)?.value;
            // A fin's own slope is above zero at every Mach number.
            let ratio = given / fin.slope_per_rad;
            let more = f64::from(set.count) * (ratio - 1.0);
            drawn.forcing = -more * fin.roll_forcing_per_rad * set.cant_rad;
            drawn.damping = more * fin.roll_damping;
            fin.slope_per_rad = given;
            fin.roll_forcing_per_rad *= ratio;
            fin.roll_damping *= ratio;
        }
        Ok((fin, drawn))
    }
}

impl Asymmetries {
    /// Whether it changes nothing: no misaligned motor, no fin off its cant and no fin given a
    /// force slope.
    #[must_use]
    pub fn is_none(&self) -> bool {
        self.thrust.iter().all(ThrustMisalignment::is_none)
            && self.fins.iter().all(FinMisalignment::is_none)
    }

    /// Whether any motor's thrust is off its drawn line.
    pub(crate) fn moves_thrust(&self) -> bool {
        self.thrust.iter().any(|line| !line.is_none())
    }

    /// Each of `nozzles_m`'s thrust lines, `motors` giving each one's index among the whole
    /// stack's motors.
    ///
    /// # Errors
    ///
    /// [`SimError::Domain`] for a list that isn't one per motor of the stack (`stack_motors`), a
    /// tilt past [`MAX_THRUST_TILT_RAD`] or a value that isn't finite.
    pub(crate) fn thrust_lines(
        &self,
        stack_motors: usize,
        nozzles_m: impl Iterator<Item = (usize, DVec3)>,
    ) -> Result<Vec<ThrustLine>, SimError> {
        if !self.thrust.is_empty() && self.thrust.len() != stack_motors {
            return Err(SimError::Domain {
                what: "count of thrust misalignments (one per motor, or none)",
                value: self.thrust.len() as f64,
            });
        }
        self.thrust
            .iter()
            .try_for_each(ThrustMisalignment::validate)?;
        Ok(nozzles_m
            .map(|(motor, nozzle_m)| match self.thrust.get(motor) {
                Some(line) if !line.is_none() => ThrustLine {
                    direction: line.direction(),
                    point_m: nozzle_m + DVec3::new(line.offset_m[0], line.offset_m[1], 0.0),
                },
                _ => ThrustLine::nominal(nozzle_m),
            })
            .collect())
    }

    /// The trims of the fin sets `aero` flies, less those that change nothing. A set `aero` hasn't
    /// got is an error where `whole` (the launch stack), and otherwise went with a stage dropped.
    /// A force slope is given on the stack's reference area, `stack_area_m2`: a sustainer can take a
    /// smaller one, on which the same force is a larger slope.
    ///
    /// # Errors
    ///
    /// [`SimError::Asymmetry`] for a set that isn't in the design, is named twice, is in a pod or
    /// isn't of flat fins, and for a list that isn't one per fin; [`SimError::Domain`] for an
    /// incidence that isn't finite or takes a fin past [`MAX_CANT_RAD`] with the set's cant, and for
    /// a force slope or its Mach number below zero; [`SimError::Core`] for a force slope that isn't a
    /// table: fewer than two rows, Mach numbers that don't rise, a value that isn't finite.
    pub(crate) fn fin_trims(
        &self,
        aero: &AeroModel,
        whole: bool,
        stack_area_m2: f64,
    ) -> Result<Vec<FinTrim>, SimError> {
        let mut trims = Vec::new();
        for (index, fins) in self.fins.iter().enumerate() {
            let refuse = |why: &'static str| SimError::Asymmetry {
                why,
                component: fins.fin_set.clone(),
            };
            if self.fins[..index].iter().any(|f| f.fin_set == fins.fin_set) {
                return Err(refuse("a fin set's misalignment is given twice"));
            }
            let Some(set) = aero.fin_sets().iter().position(|s| s.id == fins.fin_set) else {
                if whole {
                    return Err(refuse("the design has no set of flat fins with this id"));
                }
                continue;
            };
            let terms = &aero.fin_sets()[set];
            if terms.pods.is_some() {
                return Err(refuse("a pod's fins take no misalignment"));
            }
            if fins.incidence_rad.len() != terms.count as usize {
                return Err(refuse(
                    "a fin set's misalignment needs one incidence for each fin",
                ));
            }
            let mut push_rad = DVec3::ZERO;
            let mut sum_rad = 0.0;
            for (k, &delta) in fins.incidence_rad.iter().enumerate() {
                let whole_rad = terms.cant_rad + delta;
                if !(whole_rad.is_finite() && whole_rad.abs() <= MAX_CANT_RAD) {
                    return Err(SimError::Domain {
                        what: "a fin's incidence with its set's cant, rad (at most 15°)",
                        value: whole_rad,
                    });
                }
                let theta = terms.base_angle_rad
                    + 2.0 * std::f64::consts::PI * k as f64 / f64::from(terms.count);
                push_rad += DVec3::new(-theta.sin(), theta.cos(), 0.0) * delta;
                sum_rad += delta;
            }
            let slope = fins.slope_table(stack_area_m2 / aero.reference_area_m2())?;
            if !fins.is_none() {
                // The model gives this set an incidence at all: a wrong one fails here, not in
                // flight.
                terms.incidence(0.0)?;
                trims.push(FinTrim {
                    set,
                    push_rad,
                    sum_rad,
                    slope,
                });
            }
        }
        Ok(trims)
    }
}

#[cfg(test)]
mod tests {
    use hpr_aero::Flow;
    use hpr_design::{Component, FinPlanform, Ignition, Overrides, Part, PodSet, Position, Rocket};

    use super::*;
    use crate::dynamics::{Conditions, Evaluation, Phase, Vehicle};
    use crate::environment::Environment;
    use crate::flight::{FlightResult, FlightSettings, Simulation};
    use crate::histories::ThrustHistory;
    use crate::rail::Rail;
    use crate::recorder::Sample;
    use crate::recovery::{CanopyType, Device, DeviceDrag, Separation, Trigger};
    use crate::state::State;
    use crate::testing::{Ends, UniformAir, analytic_environment, design, site};

    const SMALL: &str = "synthetic-54mm-three-fin";

    fn assembled(rocket: &Rocket, configuration: &str) -> Vehicle {
        let assembly = rocket.assemble(configuration).unwrap();
        let aero = AeroModel::new(&assembly.layout).unwrap();
        Vehicle::new(assembly, aero).unwrap()
    }

    fn first_configuration(rocket: &Rocket) -> &str {
        &rocket.configurations[0].id
    }

    /// The 54 mm design without its rail buttons, the only parts off its axis: with them its center
    /// of gravity sits up to 0.08 mm off, and thrust and drag as drawn turn it.
    fn on_axis() -> Rocket {
        let mut rocket = design(SMALL);
        let airframe = &mut rocket.stages[0].components[1].children;
        let before = airframe.len();
        airframe.retain(|child| !matches!(child.part, Part::RailButton(_)));
        assert!(airframe.len() < before, "the design has rail buttons");
        rocket
    }

    /// The 54 mm design, on its axis, with `asymmetries`, every motor lit at launch.
    fn small(asymmetries: &Asymmetries) -> Vehicle {
        let rocket = on_axis();
        let mut vehicle = assembled(&rocket, first_configuration(&rocket));
        let stack = (
            vehicle.assembly.motors.len(),
            vehicle.aero.reference_area_m2(),
        );
        vehicle
            .misalign(asymmetries, stack, 0..stack.0, true)
            .unwrap();
        vehicle
    }

    fn one_motor(tilt_rad: [f64; 2], offset_m: [f64; 2]) -> Asymmetries {
        Asymmetries {
            thrust: vec![ThrustMisalignment { tilt_rad, offset_m }],
            ..Asymmetries::default()
        }
    }

    fn fins(incidence_rad: &[f64]) -> Asymmetries {
        Asymmetries {
            fins: vec![FinMisalignment {
                fin_set: fin_set_id(),
                incidence_rad: incidence_rad.to_vec(),
                slope_per_rad: Vec::new(),
            }],
            ..Asymmetries::default()
        }
    }

    fn fin_set_id() -> String {
        let rocket = on_axis();
        let vehicle = assembled(&rocket, first_configuration(&rocket));
        vehicle.aero.fin_sets()[0].id.clone()
    }

    /// The equations at `t`, 0.1 s either side of it inside the interval, pointing up at
    /// `velocity_body` with no turning rate.
    fn at(
        vehicle: &Vehicle,
        environment: &Environment,
        (phase, friction): (Phase, f64),
        t: f64,
        velocity_body: DVec3,
    ) -> Evaluation {
        turning_at(
            vehicle,
            environment,
            (phase, friction),
            t,
            velocity_body,
            DVec3::ZERO,
        )
    }

    /// [`at`], turning at `body_rate`, rad/s.
    fn turning_at(
        vehicle: &Vehicle,
        environment: &Environment,
        (phase, friction): (Phase, f64),
        t: f64,
        velocity_body: DVec3,
        body_rate_rad_s: DVec3,
    ) -> Evaluation {
        let state = State {
            position_enu_m: DVec3::new(0.0, 0.0, 10.0),
            velocity_enu_m_s: velocity_body,
            attitude: hpr_core::DQuat::IDENTITY,
            body_rate_rad_s,
        };
        vehicle
            .evaluate(
                environment,
                friction,
                Conditions {
                    phase,
                    window: (t - 0.1, t + 0.1),
                    drag_area_m2: 0.0,
                    pivot: None,
                },
                t,
                &state.to_array(),
            )
            .unwrap()
    }

    /// The whole force and the moment about the center of mass an evaluation in free flight with
    /// no turning rate amounts to: `F = m (a_O + ω̇ × r)` and `M = I_c ω̇`.
    fn force_and_moment(e: &Evaluation) -> (DVec3, DVec3) {
        let turning = DVec3::from_slice(&e.derivative[10..13]);
        (
            (e.acceleration_enu_m_s2 + turning.cross(e.mass.cg_m)) * e.mass.mass_kg,
            e.mass.inertia_cg * turning,
        )
    }

    /// A tilted thrust off the nozzle's center adds the closed form's force and moment: in a
    /// vacuum with no gravity, `F = T (sin δ cos ψ, sin δ sin ψ, cos δ)` and, with the nozzle `L`
    /// behind the center of mass, `M = (e_x, e_y, −L) × F`. The sides are written out: a thrust
    /// line moved toward `+x_B`, like a thrust leaning toward `+x_B`, swings the nose toward
    /// `−x_B`, so an offset and a tilt the same way add.
    #[test]
    fn a_misaligned_thrust_has_the_closed_form_s_force_and_moment() {
        let environment = analytic_environment(UniformAir::vacuum(), 0.0);
        let free = (Phase::Free, 0.0);
        let t = 0.6;
        let drawn = at(
            &small(&Asymmetries::default()),
            &environment,
            free,
            t,
            DVec3::ZERO,
        );
        let thrust = drawn.thrust_n;
        assert!(thrust > 100.0, "{thrust}");
        let (nominal, turned) = force_and_moment(&drawn);
        assert!(turned.length() < 1e-9, "{turned:?}");
        let nozzle = small(&Asymmetries::default()).assembly.motors[0].nozzle_m;
        let behind = drawn.mass.cg_m.z - nozzle.z;
        assert!(behind > 0.2, "{behind}");

        let (tilt, side) = (0.02_f64, 0.7_f64);
        let (ex, ey) = (0.0011, -0.0007);
        let built = small(&one_motor([tilt * side.cos(), tilt * side.sin()], [ex, ey]));
        let e = at(&built, &environment, free, t, DVec3::ZERO);
        // The thrust reported is what the motor pushes with, whichever way.
        assert_eq!(e.thrust_n, thrust);
        let (force, moment) = force_and_moment(&e);
        let push = DVec3::new(
            thrust * tilt.sin() * side.cos(),
            thrust * tilt.sin() * side.sin(),
            thrust * tilt.cos(),
        );
        let gained = force - nominal;
        let expected = push - DVec3::Z * thrust;
        assert!((gained - expected).length() < 1e-9 * thrust, "{gained:?}");
        let expected = DVec3::new(
            ey * push.z + behind * push.y,
            -behind * push.x - ex * push.z,
            ex * push.y - ey * push.x,
        );
        assert!(
            (moment - expected).length() < 1e-9 * expected.length(),
            "{moment:?} against {expected:?}"
        );
        // Which way the nose goes: `ẑ_B' = ω × z_B`, against the offset and against the tilt.
        for one in [
            one_motor([0.01, 0.0], [0.0; 2]),
            one_motor([0.0; 2], [0.001, 0.0]),
        ] {
            let e = at(&small(&one), &environment, free, t, DVec3::ZERO);
            let nose = DVec3::from_slice(&e.derivative[10..13]).cross(DVec3::Z);
            assert!(
                nose.x < 0.0 && nose.y.abs() < 1e-9 * nose.x.abs(),
                "{nose:?}"
            );
        }
    }

    /// On the rail the tilt's side push is carried by the guides, so it adds Coulomb friction:
    /// `T cos δ − μ T sin δ` along the rail, in a vacuum with no gravity.
    #[test]
    fn a_tilted_thrust_rubs_on_the_rail() {
        let environment = analytic_environment(UniformAir::vacuum(), 0.0);
        let tilt = 0.02_f64;
        let vehicle = small(&one_motor([0.0, tilt], [0.0; 2]));
        let e = at(
            &vehicle,
            &environment,
            (Phase::Rail, 0.25),
            0.6,
            DVec3::ZERO,
        );
        let jet = at(&vehicle, &environment, (Phase::Rail, 0.0), 0.6, DVec3::ZERO);
        let rubbed = jet.rail_force_n - e.rail_force_n;
        let expected = 0.25 * e.thrust_n * tilt.sin();
        assert!(
            (rubbed - expected).abs() < 1e-6 * expected,
            "{rubbed} against {expected}"
        );
    }

    /// One fin set at an incidence pushes the tail with Barrowman's force for that fin, written out
    /// here from his thesis (1967, eq. 3-6 and 3-31 to 3-33 in the subsonic form Niskanen gives,
    /// 2009 eq. 3.40 and 3.56): with fin 0 along `x_B`, a positive incidence pushes toward `−y_B`
    /// and rolls toward `−z_B`.
    #[test]
    fn a_fin_s_incidence_pushes_and_rolls_as_barrowman_s_fin() {
        let rocket = on_axis();
        let environment = analytic_environment(UniformAir::sea_level(), 0.0);
        let vehicle = small(&Asymmetries::default());
        let set = &vehicle.aero.fin_sets()[0];
        assert_eq!(set.count, 3);
        let mach = 0.3;
        let air = UniformAir::sea_level().0;
        let speed = mach * air.speed_of_sound_m_s;
        let t = vehicle.burnout_s() + 5.0;

        fn find<'a>(components: &'a [Component], id: &str) -> Option<&'a Component> {
            components.iter().find_map(|c| {
                if c.id == id {
                    Some(c)
                } else {
                    find(&c.children, id)
                }
            })
        }
        let component = find(&rocket.stages[0].components, &set.id).unwrap();
        let Part::FinSet(drawn) = &component.part else {
            panic!("a fin set");
        };
        let FinPlanform::Trapezoidal {
            root_chord_m: root,
            tip_chord_m: tip,
            span_m: span,
            sweep_m: sweep,
        } = drawn.planform
        else {
            panic!("a trapezoidal fin");
        };
        let area = 0.5 * (root + tip) * span;
        let aspect = 2.0 * span * span / area;
        // The sweep of the line through the middle of the chords.
        let across = (sweep + 0.5 * tip - 0.5 * root) / span;
        let cos_sweep = 1.0 / across.hypot(1.0);
        let beta = (1.0_f64 - mach * mach).sqrt();
        let slope = 2.0 * std::f64::consts::PI * aspect / vehicle.aero.reference_area_m2() * area
            / (2.0 + (4.0 + (beta * aspect / cos_sweep).powi(2)).sqrt());
        let radius = set.body_radius_m;
        let whole = slope * (1.0 + radius / (span + radius));
        let mean_chord = 2.0 / 3.0 * (root + tip - root * tip / (root + tip));
        let span_station = span / 3.0 * (root + 2.0 * tip) / (root + tip);
        let station = set.fore_station_m + sweep * span_station / span + 0.25 * mean_chord;

        let q_area = 0.5 * air.density_kg_m3 * speed * speed * vehicle.aero.reference_area_m2();
        let along = DVec3::Z * speed;
        let free = (Phase::Free, 0.0);
        let (still, _) = force_and_moment(&at(&vehicle, &environment, free, t, along));
        let delta = 0.005;
        for fin in 0..3_usize {
            let mut one = [0.0; 3];
            one[fin] = delta;
            let e = at(&small(&fins(&one)), &environment, free, t, along);
            let (force, moment) = force_and_moment(&e);
            let theta = drawn.base_angle_rad + 2.0 * std::f64::consts::PI * fin as f64 / 3.0;
            let push = q_area * whole * delta;
            // `−t̂`: toward `−y_B` for a fin along `x_B`.
            let expected = DVec3::new(theta.sin(), -theta.cos(), 0.0) * push;
            assert!(
                (force - still - expected).length() < 1e-9 * push,
                "fin {fin}: {:?} against {expected:?}",
                force - still
            );
            let behind = e.mass.cg_m.z + station;
            assert!(behind > 0.2, "{behind}");
            let lever = DVec3::new(0.0, 0.0, -behind).cross(expected);
            assert!(
                (moment.truncate() - lever.truncate()).length() < 1e-9 * lever.length(),
                "fin {fin}: {moment:?} against {lever:?}"
            );
            // The roll: the fin's own lift at its mean chord's radius, less the body's share.
            let roll = -q_area * slope * delta * (radius + span_station);
            let share = moment.z / roll;
            assert!(
                (share - set.roll_forcing_interference).abs() < 1e-9,
                "{share}"
            );
        }
    }

    /// A force slope given for a set stands in for HPR Sim's own: the push and the roll go as it
    /// does, straight between its rows and held past them, and HPR Sim's own, given back, changes no
    /// more than rounding.
    #[test]
    fn a_fin_s_own_force_slope_stands_in_for_the_model_s() {
        let environment = analytic_environment(UniformAir::sea_level(), 0.0);
        let free = (Phase::Free, 0.0);
        let mach = 0.3;
        let speed = mach * UniformAir::sea_level().0.speed_of_sound_m_s;
        let vehicle = small(&Asymmetries::default());
        let t = vehicle.burnout_s() + 5.0;
        let along = DVec3::Z * speed;
        let own = vehicle.aero.fin_sets()[0].incidence(mach).unwrap();
        let effect = |slope_per_rad: Vec<[f64; 2]>| {
            let mut built = fins(&[0.004, 0.0, 0.0]);
            built.fins[0].slope_per_rad = slope_per_rad;
            let (still, _) = force_and_moment(&at(&vehicle, &environment, free, t, along));
            let (force, moment) =
                force_and_moment(&at(&small(&built), &environment, free, t, along));
            ((force - still).length(), moment.z)
        };
        let (push, roll) = effect(Vec::new());
        assert!(push > 0.1 && roll < 0.0, "{push}, {roll}");
        let s = own.slope_per_rad;
        for (rows, times) in [
            (vec![[0.0, s], [1.0, s]], 1.0),
            // 0.3 of the way from the first row to the second.
            (vec![[0.0, s], [1.0, 2.0 * s]], 1.3),
            (vec![[0.5, 3.0 * s], [1.0, s]], 3.0),
            (vec![[0.0, s], [0.2, 0.5 * s]], 0.5),
        ] {
            let (p, r) = effect(rows);
            assert!(
                (p / push - times).abs() < 1e-9,
                "{p} against {push} × {times}"
            );
            assert!(
                (r / roll - times).abs() < 1e-9,
                "{r} against {roll} × {times}"
            );
        }
    }

    /// A given slope scales the whole roll of its set, a turned fin's, the cant's and the damping of a
    /// spin, so the spin settles where it does without one: only the way there is faster. A slope of
    /// its own changes nothing.
    #[test]
    fn a_given_force_slope_leaves_the_steady_spin_where_it_was() {
        let environment = analytic_environment(UniformAir::sea_level(), 0.0);
        let speed = 0.3 * UniformAir::sea_level().0.speed_of_sound_m_s;
        let mut canted = on_axis();
        for child in &mut canted.stages[0].components[1].children {
            if let Part::FinSet(set) = &mut child.part {
                set.cant_rad = 0.01;
            }
        }
        for rocket in [on_axis(), canted] {
            let vehicle = |built: &Asymmetries| {
                let mut vehicle = assembled(&rocket, first_configuration(&rocket));
                let stack = (
                    vehicle.assembly.motors.len(),
                    vehicle.aero.reference_area_m2(),
                );
                vehicle.misalign(built, stack, 0..stack.0, true).unwrap();
                vehicle
            };
            let own = vehicle(&Asymmetries::default()).aero.fin_sets()[0]
                .incidence(0.3)
                .unwrap()
                .slope_per_rad;
            // The roll with no spin, and what a spin of 5 rad/s adds.
            let roll = |times: Option<f64>| {
                let mut built = fins(&[0.004, 0.0, 0.0]);
                if let Some(times) = times {
                    built.fins[0].slope_per_rad = vec![[0.0, times * own], [1.0, times * own]];
                }
                let vehicle = vehicle(&built);
                let t = vehicle.burnout_s() + 5.0;
                let at = |spin: f64| {
                    let rate = DVec3::Z * spin;
                    let along = DVec3::Z * speed;
                    let free = (Phase::Free, 0.0);
                    force_and_moment(&turning_at(&vehicle, &environment, free, t, along, rate))
                        .1
                        .z
                };
                (at(0.0), at(5.0) - at(0.0))
            };
            let (forcing, damping) = roll(None);
            assert!(forcing < 0.0 && damping < 0.0, "{forcing}, {damping}");
            for times in [1.0, 2.0, 0.6] {
                let (f, d) = roll(Some(times));
                assert!((f / forcing - times).abs() < 1e-9, "{f}, {forcing}");
                assert!((d / damping - times).abs() < 1e-9, "{d}, {damping}");
            }
        }
    }

    /// A turned fin pushes by the air its own set meets: `½ ρ V_i v_z` in place of `½ ρ V²`, with
    /// `V_i` the speed at the set, which a pitching rocket's own turning adds to, and `v_z` its
    /// axial part, `V cos α` at an angle of attack. The roll takes `q cos α`, as the cant's does.
    #[test]
    fn a_turned_fin_pushes_by_the_air_it_meets() {
        let environment = analytic_environment(UniformAir::sea_level(), 0.0);
        let free = (Phase::Free, 0.0);
        let (drawn, turned) = (
            small(&Asymmetries::default()),
            small(&fins(&[0.005, 0.0, 0.0])),
        );
        let t = drawn.burnout_s() + 5.0;
        let speed = 110.0;
        let gained = |velocity: DVec3, rate: DVec3| {
            let of = |vehicle: &Vehicle| {
                force_and_moment(&turning_at(vehicle, &environment, free, t, velocity, rate))
            };
            let ((force, moment), (was, about)) = (of(&turned), of(&drawn));
            (force - was, moment - about)
        };
        let (straight, roll) = gained(DVec3::Z * speed, DVec3::ZERO);
        assert!(straight.length() > 0.1, "{straight:?}");
        // At an angle of attack the same speed is less along the fin's chord.
        let alpha = 0.2_f64;
        let across = DVec3::new(alpha.sin(), 0.0, alpha.cos()) * speed;
        let (force, moment) = gained(across, DVec3::ZERO);
        let ratio = force.length() / straight.length();
        assert!((ratio - alpha.cos()).abs() < 1e-9, "{ratio}");
        let ratio = moment.z / roll.z;
        assert!((ratio - alpha.cos()).abs() < 1e-6, "{ratio}");
        // Pitching at `ω`, the fins, `s` behind the nose tip, meet `√(V² + (ω s)²)`: 0.6% more here.
        // The slope is at the center of mass's Mach number, which turning moves by less than 0.1%.
        let rate = 10.0;
        let station = drawn.aero.fin_sets()[0].incidence(0.3).unwrap().station_m;
        let (force, _) = gained(DVec3::Z * speed, DVec3::X * rate);
        let expected = (rate * station).hypot(speed) / speed;
        assert!(expected > 1.004, "{expected}");
        let ratio = force.length() / straight.length();
        assert!(
            (ratio - expected).abs() < 5e-4,
            "{ratio} against {expected}"
        );
    }

    /// A normal-force table flown in place of the model's takes the drawn fins' force, not the
    /// turned one's: that is added either way.
    #[test]
    fn a_turned_fin_pushes_beside_a_normal_force_table() {
        let rocket = on_axis();
        // Invented: 9 per radian at every Mach number, its center of pressure 0.8 m from the nose.
        let export = "Mach,Alpha,CN,CN Potential,CP\n\
                      0,0,0,0,31.5\n\
                      2,0,0,0,31.5\n\
                      0,2,0.314159,0.314159,31.5\n\
                      2,2,0.314159,0.314159,31.5\n";
        let push = |asymmetries: Asymmetries| {
            let table = hpr_aero::NormalForceTable::from_rasaero_csv(export).unwrap();
            let simulation = vertical(&rocket).with_normal_force_table(table).unwrap();
            let built = simulation.with_asymmetries(asymmetries).unwrap();
            let (samples, _) = flown(&built);
            samples.last().unwrap().cg_enu_m
        };
        let apart = push(fins(&[0.005, 0.0, 0.0])) - push(Asymmetries::default());
        assert!(apart.truncate().length() > 5.0, "{apart:?}");
    }

    /// Fins all turned alike are a cant: no push to the side, and the roll the design's own cant
    /// gives (its fins' turned inertia aside, under 1e-4 of the roll's).
    #[test]
    fn fins_turned_alike_are_a_cant() {
        let delta = 0.004;
        let environment = analytic_environment(UniformAir::sea_level(), 0.0);
        let along = DVec3::Z * 120.0;
        let free = (Phase::Free, 0.0);
        let turned = small(&fins(&[delta; 3]));
        let t = turned.burnout_s() + 5.0;
        let e = at(&turned, &environment, free, t, along);
        let mut rocket = serde_json::to_value(on_axis()).unwrap();
        fn cant(value: &mut serde_json::Value, delta: f64) {
            match value {
                serde_json::Value::Object(map) => {
                    if let Some(set) = map.get_mut("fin_set") {
                        set["cant_rad"] = serde_json::json!(delta);
                    }
                    map.values_mut().for_each(|v| cant(v, delta));
                }
                serde_json::Value::Array(list) => list.iter_mut().for_each(|v| cant(v, delta)),
                _ => {}
            }
        }
        cant(&mut rocket, delta);
        let rocket: Rocket = serde_json::from_value(rocket).unwrap();
        let canted = assembled(&rocket, first_configuration(&rocket));
        assert_eq!(canted.aero.fin_sets()[0].cant_rad, delta);
        let c = at(&canted, &environment, free, t, along);
        let (force, moment) = force_and_moment(&e);
        let (wanted, turning) = force_and_moment(&c);
        assert!((force - wanted).length() < 1e-9 * wanted.length());
        assert!(turning.z < 0.0, "{turning:?}");
        assert!(
            (moment - turning).length() < 1e-4 * turning.length(),
            "{moment:?} against {turning:?}"
        );
    }

    /// A lateral center of gravity turns the rocket in boost as a thrust offset the other way
    /// does: the same moment about the center of mass, on the same inertia. The offset is a
    /// stage's override, so the whole rocket's is its mass's share of it.
    #[test]
    fn a_lateral_center_of_gravity_is_a_thrust_offset_the_other_way() {
        let environment = analytic_environment(UniformAir::vacuum(), 0.0);
        let free = (Phase::Free, 0.0);
        let t = 0.6;
        let mut rocket = on_axis();
        rocket.stages[0].overrides = Overrides {
            cg_xy_m: Some([0.001, 0.0]),
            ..rocket.stages[0].overrides
        };
        let heavy = assembled(&rocket, first_configuration(&rocket));
        let e = at(&heavy, &environment, free, t, DVec3::ZERO);
        let offset = e.mass.cg_m.x;
        assert!(offset > 0.0005 && offset < 0.001, "{offset}");
        let (_, moment) = force_and_moment(&e);
        let jet = at(
            &small(&one_motor([0.0; 2], [-offset, 0.0])),
            &environment,
            free,
            t,
            DVec3::ZERO,
        );
        let (_, expected) = force_and_moment(&jet);
        assert!((expected.y - offset * jet.thrust_n).abs() < 1e-9 * expected.y);
        // The stage's inertia is about its own center, so the motor's part of the whole's moves by
        // the square of the offset: a part in 10⁵ of the moment's.
        assert!(
            (moment - expected).length() < 1e-4 * expected.length(),
            "{moment:?} against {expected:?}"
        );
    }

    /// Coasting, the drag along the axis pulls beside an off-axis center of gravity, and the
    /// rocket trims where the normal force's moment balances it: `α = C_A ε/(C_Nα s_m)`, with `s_m`
    /// the static margin's length (`docs/research/lateral-cg-offset.md`). Found here from the
    /// equations by bisection.
    #[test]
    fn a_lateral_center_of_gravity_trims_the_coast_as_the_closed_form() {
        let environment = analytic_environment(UniformAir::sea_level(), 0.0);
        let mut rocket = on_axis();
        rocket.stages[0].overrides.cg_xy_m = Some([0.002, 0.0]);
        let vehicle = assembled(&rocket, first_configuration(&rocket));
        let air = UniformAir::sea_level().0;
        let (mach, t) = (0.4, vehicle.burnout_s() + 5.0);
        let speed = mach * air.speed_of_sound_m_s;
        let turning = |alpha: f64| {
            let velocity = DVec3::new(alpha.sin(), 0.0, alpha.cos()) * speed;
            let e = at(&vehicle, &environment, (Phase::Free, 0.0), t, velocity);
            (force_and_moment(&e).1.y, e)
        };
        let (mut low, mut high) = (-0.05, 0.05);
        assert!(turning(low).0 * turning(high).0 < 0.0);
        let sign = turning(high).0.signum();
        for _ in 0..60 {
            let middle = 0.5 * (low + high);
            if turning(middle).0 * sign > 0.0 {
                high = middle;
            } else {
                low = middle;
            }
        }
        let e = turning(low).1;
        let flow = Flow::new(mach, 1e-4, 0.0);
        let normal = vehicle.aero.normal_force(&flow).unwrap();
        let slope = normal.coefficient / 1e-4;
        let margin = normal.moment_m / normal.coefficient + e.mass.cg_m.z;
        assert!(margin > 0.05, "{margin}");
        let expected = e.axial_coefficient * e.mass.cg_m.x / (slope * margin);
        assert!(
            (low.abs() / expected - 1.0).abs() < 0.01,
            "{low} against {expected}"
        );
        // The drag pulls back along the axis beside the center of mass, which leads: the nose
        // swings away from the heavy side, so the air comes from the heavy side.
        assert!(low > 0.0, "{low}");
    }

    fn flown(simulation: &Simulation) -> (Vec<Sample>, FlightResult) {
        let mut ends = Ends::default();
        let result = simulation.run(&mut ends).unwrap();
        (ends.0, result)
    }

    fn vertical(rocket: &Rocket) -> Simulation {
        Simulation::new(
            rocket,
            first_configuration(rocket),
            Environment::standard(site()).unwrap(),
            Rail::vertical(2.0),
            FlightSettings::default(),
        )
        .unwrap()
        .with_recovery(vec![Device::new(
            "main",
            DeviceDrag::canopy(CanopyType::FlatCircular, 0.9),
            Trigger::Apogee,
        )])
        .unwrap()
    }

    /// Asymmetries that are all zero change no bit of a flight, and nor does taking them away.
    #[test]
    fn no_asymmetry_changes_no_bit() {
        let rocket = design(SMALL);
        let simulation = || vertical(&rocket);
        let (drawn, _) = flown(&simulation());
        let zero = Asymmetries {
            thrust: vec![ThrustMisalignment::default()],
            ..fins(&[0.0; 3])
        };
        assert!(zero.is_none());
        let (same, _) = flown(&simulation().with_asymmetries(zero).unwrap());
        assert_eq!(drawn, same);
        let undone = simulation()
            .with_asymmetries(one_motor([0.01, 0.0], [0.0; 2]))
            .unwrap()
            .with_asymmetries(Asymmetries::default())
            .unwrap();
        assert_eq!(drawn, flown(&undone).0);
    }

    /// Which way leaving each asymmetry out errs, off a vertical rail in still air: the rocket as
    /// drawn lands beside the pad, and built a little off it lands away from it and peaks lower. So
    /// there a flight as drawn reads its drift too near the pad, the side that flatters. (Off a
    /// tilted rail one error can move the landing either way.)
    #[test]
    fn a_rocket_as_built_lands_farther_and_peaks_lower_than_as_drawn() {
        let quarter = 0.25_f64.to_radians();
        let rocket = on_axis();
        let simulation = || vertical(&rocket);
        let end = |simulation: &Simulation| {
            let (samples, result) = flown(simulation);
            let landing = samples.last().unwrap().cg_enu_m;
            let apogee = result.event(crate::EventKind::Apogee).unwrap().sample;
            (landing.x.hypot(landing.y), apogee.height_above_ground_m)
        };
        let (beside, top) = end(&simulation());
        assert!(beside < 5.0, "{beside}");
        let mut heavy = on_axis();
        heavy.stages[0].overrides.cg_xy_m = Some([0.001, 0.0]);
        for (what, built) in [
            (
                "tilt",
                simulation()
                    .with_asymmetries(one_motor([quarter, 0.0], [0.0; 2]))
                    .unwrap(),
            ),
            (
                "offset",
                simulation()
                    .with_asymmetries(one_motor([0.0; 2], [0.001, 0.0]))
                    .unwrap(),
            ),
            (
                "one fin",
                simulation()
                    .with_asymmetries(fins(&[quarter, 0.0, 0.0]))
                    .unwrap(),
            ),
            ("center of gravity", vertical(&heavy)),
        ] {
            let (away, apogee) = end(&built);
            println!("{what}: {away} m from the pad, {beside} as drawn; apogee {apogee}, {top}");
            assert!(away > beside + 1.0, "{what}: {away} against {beside}");
            assert!(apogee < top, "{what}: {apogee} against {top}");
        }
    }

    /// A sustainer keeps its own motor's thrust line after a powered separation, whatever the
    /// booster's: with only the sustainer's motor off, the flight is the drawn one bit for bit
    /// until the sustainer lights, and leaves it after.
    #[test]
    fn a_sustainer_keeps_its_own_thrust_line() {
        let (simulation, booster, sustainer) = two_stage();
        let motors = &simulation.assembly().motors;
        let lights_s = motors[booster].mounted.motor.burnout_time_s() + 1.0;
        let mut thrust = vec![ThrustMisalignment::default(); 2];
        thrust[sustainer].offset_m = [0.001, 0.0];
        let built = two_stage()
            .0
            .with_asymmetries(Asymmetries {
                thrust,
                ..Asymmetries::default()
            })
            .unwrap();
        let (drawn, _) = flown(&simulation);
        let (off, _) = flown(&built);
        let before = |samples: &[Sample]| -> Vec<Sample> {
            let early = samples.iter().filter(|s| s.time_s <= lights_s);
            early.copied().collect()
        };
        assert!(before(&drawn).len() > 20);
        assert_eq!(before(&drawn), before(&off));
        let at_end = |samples: &[Sample]| samples.last().unwrap().cg_enu_m;
        let apart = at_end(&drawn) - at_end(&off);
        assert!(apart.length() > 1.0, "{apart:?}");
    }

    /// A force slope is given on the stack's reference area, and the sustainer flies on a smaller
    /// one: given the slope HPR Sim has for it, the sustainer's turned fin pushes as it does with
    /// none given. On the wrong area it would push half as hard after the separation, the
    /// flattering side.
    #[test]
    fn a_sustainer_s_fin_keeps_its_own_force_slope() {
        let (simulation, ..) = two_stage();
        let set = simulation
            .aero()
            .fin_sets()
            .iter()
            .min_by(|a, b| a.fore_station_m.total_cmp(&b.fore_station_m))
            .unwrap();
        let slope_per_rad: Vec<[f64; 2]> = (0..=300)
            .map(|step| f64::from(step) * 0.01)
            .map(|mach| [mach, set.incidence(mach).unwrap().slope_per_rad])
            .collect();
        let mut incidence_rad = vec![0.0; set.count as usize];
        incidence_rad[0] = 0.004;
        let end = |slope_per_rad: Vec<[f64; 2]>| {
            let built = Asymmetries {
                fins: vec![FinMisalignment {
                    fin_set: set.id.clone(),
                    incidence_rad: incidence_rad.clone(),
                    slope_per_rad,
                }],
                ..Asymmetries::default()
            };
            let (samples, _) = flown(&two_stage().0.with_asymmetries(built).unwrap());
            samples.last().unwrap().cg_enu_m
        };
        let drawn = flown(&simulation).0.last().unwrap().cg_enu_m;
        let (own, given) = (end(Vec::new()), end(slope_per_rad));
        let moved = (own - drawn).length();
        assert!(moved > 5.0, "{moved}");
        let apart = (given - own).length();
        assert!(apart < 0.01 * moved, "{apart} of {moved}");
    }

    /// The synthetic two-stage rocket, its sustainer lit 1 s after the booster burns out and the
    /// booster dropped half a second before; and the booster's and the sustainer's motors.
    fn two_stage() -> (Simulation, usize, usize) {
        let mut rocket = design("synthetic-two-stage-75mm-54mm");
        let configuration = rocket
            .configurations
            .iter_mut()
            .find(|c| c.id == "j760-i175")
            .unwrap();
        for mounted in &mut configuration.motors {
            if mounted.mount == "sustainer-motor-mount" {
                mounted.ignition = Ignition::Burnout {
                    mount: "booster-motor-mount".to_owned(),
                    delay_s: 1.0,
                };
            }
        }
        let bare = Simulation::new(
            &rocket,
            "j760-i175",
            Environment::standard(site()).unwrap(),
            Rail::vertical(6.0),
            FlightSettings::default(),
        )
        .unwrap();
        let motor = |mount: &str| {
            let motors = &bare.assembly().motors;
            motors.iter().position(|m| m.mount == mount).unwrap()
        };
        let (booster, sustainer) = (motor("booster-motor-mount"), motor("sustainer-motor-mount"));
        let tumble = DeviceDrag::tumbling_stages(bare.assembly(), (1, 1)).unwrap();
        let simulation = bare
            .with_recovery(vec![
                Device::new(
                    "main",
                    DeviceDrag::canopy(CanopyType::FlatCircular, 1.2),
                    Trigger::Apogee,
                ),
                Device::new("tumble", tumble, Trigger::Time { time_s: 0.0 }).on_body(1),
            ])
            .unwrap()
            .with_separation(Separation::new(
                Trigger::Burnout {
                    motor: booster,
                    delay_s: 0.5,
                },
                0,
            ))
            .unwrap();
        (simulation, booster, sustainer)
    }

    /// What a flight can't take is refused with what is wrong, and leaves nothing half done.
    #[test]
    fn a_misalignment_the_design_can_t_take_is_refused() {
        let rocket = design(SMALL);
        let simulation = || vertical(&rocket);
        let refused = |asymmetries: Asymmetries| {
            simulation()
                .with_asymmetries(asymmetries)
                .unwrap_err()
                .to_string()
        };
        let two = Asymmetries {
            thrust: vec![ThrustMisalignment::default(); 2],
            ..Asymmetries::default()
        };
        assert!(refused(two).contains("one per motor"));
        assert!(refused(one_motor([0.3, 0.0], [0.0; 2])).contains("at most 15°"));
        assert!(refused(one_motor([f64::NAN, 0.0], [0.0; 2])).contains("thrust tilt"));
        assert!(refused(one_motor([0.0; 2], [0.0, f64::INFINITY])).contains("thrust offset"));
        assert!(refused(fins(&[0.0; 4])).contains("one incidence for each fin"));
        assert!(refused(fins(&[0.0, 0.3, 0.0])).contains("at most 15°"));
        assert!(refused(fins(&[0.0, f64::NAN, 0.0])).contains("incidence"));
        let mut twice = fins(&[0.0; 3]);
        twice.fins.push(twice.fins[0].clone());
        assert!(refused(twice).contains("given twice"));
        let mut elsewhere = fins(&[0.0; 3]);
        elsewhere.fins[0].fin_set = "no such set".to_owned();
        assert!(refused(elsewhere).contains("no set of flat fins"));
        for (rows, why) in [
            (vec![[0.0, 1.0]], "knot"),
            (vec![[0.5, 1.0], [0.5, 1.0]], "increas"),
            (vec![[0.0, 1.0], [1.0, f64::NAN]], "finite"),
            (vec![[0.0, 1.0], [1.0, -1.0]], "force slope, per rad"),
            (vec![[-0.1, 1.0], [1.0, 1.0]], "Mach number"),
        ] {
            let mut sloped = fins(&[0.0; 3]);
            sloped.fins[0].slope_per_rad = rows;
            let error = refused(sloped);
            assert!(error.contains(why), "{error}, not {why}");
        }

        // A pod's fins stand off the rocket's axis.
        let mut podded = rocket.clone();
        let airframe = &mut podded.stages[0].components[1];
        let own = airframe
            .children
            .iter()
            .find(|c| matches!(c.part, Part::FinSet(_)))
            .cloned()
            .unwrap();
        let mut tube = airframe.clone();
        tube.id = "pod-tube".to_owned();
        tube.children = vec![Component {
            id: "pod-fins".to_owned(),
            ..own.clone()
        }];
        tube.position = None;
        let mut pods = own;
        pods.id = "pods".to_owned();
        pods.part = Part::PodSet(PodSet {
            count: 2,
            radial_offset_m: 0.1,
            angle_rad: 0.0,
        });
        pods.position = Some(Position::Top { aft_offset_m: 0.0 });
        pods.children = vec![tube];
        airframe.children.push(pods);
        let layout = podded.lay_out().unwrap();
        let aero = AeroModel::new(layout.layout()).unwrap();
        let mut pod = fins(&[0.001, 0.0, 0.0]);
        pod.fins[0].fin_set = "pod-fins".to_owned();
        let error = pod
            .fin_trims(&aero, true, aero.reference_area_m2())
            .unwrap_err()
            .to_string();
        assert!(error.contains("a pod's fins"), "{error}");

        // A thrust history is the whole stack's, in either order; fins fly beside one.
        let history = || ThrustHistory::new(vec![0.0, 1.0, 1.1], vec![200.0, 200.0, 0.0]).unwrap();
        let tilted = one_motor([0.001, 0.0], [0.0; 2]);
        let first = || simulation().with_thrust_history(history()).unwrap();
        for refused in [
            first().with_asymmetries(tilted.clone()),
            simulation()
                .with_asymmetries(tilted)
                .unwrap()
                .with_thrust_history(history()),
        ] {
            let error = refused.unwrap_err().to_string();
            assert!(error.contains("misaligned motor"), "{error}");
        }
        assert!(first().with_asymmetries(fins(&[0.001, 0.0, 0.0])).is_ok());
    }

    /// Asymmetries read back from JSON as written, with what is left out at none, and a key that
    /// isn't one is refused.
    #[test]
    fn asymmetries_read_back_from_json() {
        let built = Asymmetries {
            thrust: vec![ThrustMisalignment {
                tilt_rad: [0.001, -0.002],
                offset_m: [0.0005, 0.0],
            }],
            ..fins(&[0.001, 0.0, -0.001])
        };
        let mut sloped = built.clone();
        sloped.fins[0].slope_per_rad = vec![[0.0, 2.5], [1.0, 3.0]];
        for one in [&built, &sloped] {
            let text = serde_json::to_string(one).unwrap();
            assert_eq!(serde_json::from_str::<Asymmetries>(&text).unwrap(), *one);
            assert_eq!(text.contains("slope_per_rad"), *one == sloped);
        }
        assert_eq!(
            serde_json::to_string(&Asymmetries::default()).unwrap(),
            "{}"
        );
        let tilt: Asymmetries =
            serde_json::from_str(r#"{"thrust": [{"tilt_rad": [0.001, 0.0]}]}"#).unwrap();
        assert_eq!(tilt.thrust[0].offset_m, [0.0; 2]);
        assert!(serde_json::from_str::<Asymmetries>(r#"{"thrusts": []}"#).is_err());
    }
}
