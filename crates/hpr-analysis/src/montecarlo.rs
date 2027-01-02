//! Monte Carlo dispersion: one rocket flown many times, each time with its uncertain inputs drawn
//! afresh, to see how far its apogee and landing spread.
//!
//! **Guide:** [Monte Carlo dispersion][guide] explains what each dispersion does, with a worked
//! run, and how far to trust the spread it gives.
//!
//! [guide]: https://hpr.fusionspace.co/monte-carlo.html
//!
//! A [`MonteCarlo`] holds the nominal flight ([`FlightInputs`]) and a [`Dispersion`]: a standard
//! deviation for each uncertain input. Each sample draws every dispersed input from a normal
//! distribution about its nominal value, as RocketPy's stochastic classes do by default
//! (RocketPy 1.13.0's `rocketpy/stochastic/stochastic_model.py:190-199`, a `(nominal, standard deviation)` pair is a normal
//! distribution), flies the flight, and keeps what it drew and what the flight came to
//! ([`Sample`]). A [`Run`] is the samples in order; [`Run::apogee`] is the spread of their
//! apogees, with the samples that failed counted, not dropped, and [`Run::landing`] where they
//! landed, whose ellipses are in [`crate::ellipse`].
//!
//! # Reproducibility
//!
//! Every number a sample draws comes from its own stream, keyed by the run's seed, the sample's
//! index, the input and, for an input with several copies, which copy
//! ([`SeededRng::for_stream`]). So sample `k` is the same flight whatever the number of samples,
//! however they are spread over threads (`MonteCarlo::run_parallel`, with the `parallel`
//! feature), and whichever other inputs are dispersed: turning on a drag dispersion doesn't
//! change the wind a sample flies. On one platform a run is bit for bit the same every time.
//!
//! # What each dispersion does
//!
//! Each is a standard deviation, zero (the default) for an input left at its nominal value. A
//! dispersion of zero draws nothing and changes nothing, so a run with no dispersion flies the
//! nominal flight in every sample, bit for bit.
//!
//! | Field | Each sample flies |
//! |---|---|
//! | `dry_mass_sd_fraction` | each stage's mass without motors times `1 + σ z`, its inertia scaled with it ([`hpr_design::Overrides`]) |
//! | `cg_sd_m` | each stage's center of mass moved `σ z` aft (forward when negative), its inertia about the center kept |
//! | `drag_sd_fraction` | the rocket's zero-lift drag coefficient times `1 + σ z` ([`Simulation::with_drag_scale`]) |
//! | `impulse_sd_fraction` | each motor's thrust and propellant mass both times `1 + σ z`, so its specific impulse is kept ([`dispersed_motor`]) |
//! | `burn_time_sd_fraction` | each motor's thrust curve stretched in time by `1 + σ z`, its thrust divided by the same, so its impulse is kept |
//! | `ejection_delay_sd_s` | each motor's ejection delay plus `σ z` seconds, not below zero |
//! | `wind_speed_sd_fraction` | the wind at every height times `1 + σ z`, calm below zero ([`DispersedWind`]) |
//! | `wind_heading_sd_rad` | the wind at every height turned `σ z` clockwise, about the nominal (forecast) direction |
//! | `rail_elevation_sd_rad` | the rail's angle above the horizon plus `σ z`; past vertical it leans the other way |
//! | `rail_azimuth_sd_rad` | the rail's heading plus `σ z`, about the nominal heading |
//! | `deployment_lag_sd_s` | each recovery device's lag after its trigger plus `σ z` seconds, not below zero; a tumble ([`DeviceDrag::Tumble`]), which starts at the split, keeps its own |
//! | `cg_lateral_sd_m` | each stage's center of mass moved `σ z` along each of the body's two cross axes, its inertia about the center kept ([`hpr_design::Overrides::cg_xy_m`]) |
//! | `thrust_tilt_sd_rad` | each motor's thrust tilted `σ z` toward each of the two cross axes ([`Asymmetries`]) |
//! | `thrust_offset_sd_m` | each motor's thrust moved `σ z` along each of the two |
//! | `fin_incidence_sd_rad` | each fin of the airframe's sets turned `σ z` beyond its set's cant |
//!
//! The last four are how a rocket is built, not how it is drawn. The first three each draw two
//! numbers, one an axis, so `σ` is one axis's spread: the size of the offset or tilt averages
//! `σ √(π/2)`, 1.25 times it, and its root mean square is `σ √2`. A cluster's motors are each
//! drawn on their own here, since each sits in its own mount.
//!
//! `z` is a standard normal deviate drawn for that sample, input and copy: a stage, a motor in the
//! flown configuration (a cluster's motors share one, but for their thrust lines), a fin, or a
//! recovery device. A draw that leaves
//! an input impossible (a negative mass, a rail below the horizon) fails that sample, which is
//! counted in the run ([`Outcome::Failed`]). The two delays and the wind's speed are cut at zero
//! instead, since a charge can't fire before its event and a wind can't blow at less than calm: a
//! normal tail past zero becomes zero.
//!
//! Some can be given and still change nothing. A run knows four such cases and lists the scatters
//! given in them ([`MonteCarlo::idle_scatters`]), so that what reports the run can say so: the
//! wind's speed and direction when the nominal wind is calm at every height, as a calm wind scaled
//! or turned is still calm; the ejection delay when no device or separation fires on a motor's
//! timed delay; and the deployment lag when no recovery device deploys. Other cases, such as a
//! lag on a device whose trigger never fires, aren't listed.
//!
//! # Speed
//!
//! Every sample flies a simulation of its own, built from its draw. None of the dispersed inputs
//! changes the rocket's shape, so the samples share two things with the nominal design, and a run
//! flies the same either way, bit for bit:
//!
//! - its parts as laid out ([`hpr_design::LaidOut::relay`]): a sample lays out only its stages
//!   again, with their dispersed masses;
//! - its supersonic table ([`hpr_aero::AeroModel::share_supersonic_table`]): a design that flies
//!   past Mach 1.2 builds it once for the run, not once a flight.
//!
//! [`MonteCarlo::fly`] shares them too, for draws made by hand; [`FlightInputs::fly`] builds its
//! own every time. A sustainer lit at a powered separation builds its own table in every flight.
//!
//! # Left out
//!
//! Dispersions are independent normals: no correlations between inputs, no other
//! distributions. The rail's elevation is dispersed in the plane of its heading, so a vertical
//! rail with only its elevation dispersed leans along one line, as RocketPy's does (an inclination
//! and a heading, `rocketpy/stochastic/stochastic_flight.py:21-24`); a draw past vertical leans
//! it the other way, so its [`Draw`] entry is not then the elevation flown. A cluster's motors are
//! dispersed as one, but for their thrust lines. Moving a stage's center of mass keeps its inertia
//! about the center. The drag scale multiplies the zero-lift drag only, not the
//! normal force or the moments. A thrust curve stretched in time keeps its shape. Nothing is
//! dispersed in the atmosphere's temperature or pressure, a motor's ignition time, a recovery
//! device's drag, a separation's trigger or delay, or anything of a flight's events that
//! [`FlightInputs`] doesn't hold. A staged flight's separations fly in every sample as the nominal
//! has them ([`FlightInputs::separations`]): a split timed in seconds stays at its time while the
//! burn time moves, so a sample whose booster still burns then stops with the flight's error and
//! counts as failed, unless the split may drop a burning motor ([`Separation::drops_burning`]).
//! A part dropped on the way up with nothing left to burn, its device fired by the split but
//! waiting out a drawn lag, would climb through the lag with no drag: the flight refuses it, and
//! the sample counts as failed.

use std::f64::consts::{FRAC_PI_2, PI};
use std::sync::Arc;

use hpr_aero::table::DragTable;
use hpr_aero::{AeroModel, DragModel, NormalForceTable};
use hpr_atmos::{AtmosError, DirectionTurn, Wind, WindLevel, WindSample};
use hpr_core::random::SeededRng;
use hpr_core::{DMat3, DVec3};
use hpr_design::{InertiaOverride, LaidOut, Rocket};
use hpr_motor::motor::{Propellant, PropellantColumn};
use hpr_motor::{BatesGrains, Delay, SolidMotor, ThrustCurve};
use hpr_sim::recorder::BodyStep;
use hpr_sim::{
    Asymmetries, Device, DeviceDrag, EnvelopeFlag, Environment, EventKind, FinMisalignment,
    FlightEvent, FlightMetrics, FlightResult, FlightSettings, FlightStep, FlightSummary, Observer,
    Rail, Separation, SimError, Simulation, Termination, ThrustMisalignment, Trigger,
};
use serde::{Deserialize, Serialize};

use crate::ellipse::Scatter;
use crate::error::AnalysisError;
use crate::statistics::Distribution;

/// A drag override for the whole flight, in place of HPR Sim's drag buildup: another tool's table or
/// a model of your own ([`Simulation::with_drag_table`], [`Simulation::with_shared_drag_model`]).
#[derive(Debug, Clone)]
#[non_exhaustive]
pub enum DragOverride {
    /// A `C_D0(M)` table.
    Table(DragTable),
    /// A drag model.
    Model(Arc<dyn DragModel>),
}

/// Everything one flight is flown from: the inputs of [`Simulation::new`] and the options a
/// Monte Carlo run disperses. `hpr::FlightBuilder::inputs` makes one from the facade's builder.
/// Outside this crate, make one with [`FlightInputs::new`] and set the fields after: it gains a
/// field with each option a flight takes, so it is `#[non_exhaustive]`.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct FlightInputs {
    /// The design.
    pub rocket: Rocket,
    /// The id of the configuration flown: which motors are in it.
    pub configuration_id: String,
    /// The atmosphere and the wind.
    pub environment: Environment,
    /// The launch rail.
    pub rail: Rail,
    /// The integrator's settings.
    pub settings: FlightSettings,
    /// The recovery devices, none for a ballistic flight ([`Simulation::with_recovery`]).
    pub recovery: Vec<Device>,
    /// A drag table or model in place of HPR Sim's drag buildup, if any.
    pub drag: Option<DragOverride>,
    /// The factor on the rocket's zero-lift drag ([`Simulation::with_drag_scale`]); 1 leaves it.
    pub drag_scale: f64,
    /// A normal-force table in place of HPR Sim's normal force, if any
    /// ([`Simulation::with_normal_force_table`]).
    pub normal_force_table: Option<NormalForceTable>,
    /// The stack's separations, in the order they fire, none for a flight that stays whole
    /// ([`Simulation::with_separations`]).
    pub separations: Vec<Separation>,
    /// Whether the flight tips off the rail on its last guide, which is the default
    /// ([`Simulation::with_tip_off`]); `false` guides the rocket to its last guide and frees it
    /// with no turn ([`Simulation::without_tip_off`]).
    pub tip_off: bool,
    /// The rocket's asymmetries as built, none for one flown as drawn
    /// ([`Simulation::with_asymmetries`]). A run's scatter is about these.
    pub asymmetries: Asymmetries,
}

impl FlightInputs {
    /// The inputs of a flight of `rocket`'s configuration `configuration_id`, with the default
    /// integrator, no recovery, HPR Sim's own drag and normal force, and no drag scale.
    pub fn new(
        rocket: Rocket,
        configuration_id: impl Into<String>,
        environment: Environment,
        rail: Rail,
    ) -> Self {
        Self {
            rocket,
            configuration_id: configuration_id.into(),
            environment,
            rail,
            settings: FlightSettings::default(),
            recovery: Vec::new(),
            drag: None,
            drag_scale: 1.0,
            normal_force_table: None,
            separations: Vec::new(),
            tip_off: true,
            asymmetries: Asymmetries::default(),
        }
    }

    /// The simulation these inputs fly.
    ///
    /// # Errors
    ///
    /// As [`Simulation::new`], [`Simulation::with_drag_scale`] (a scale that is negative or not
    /// finite), [`Simulation::with_normal_force_table`], [`Simulation::with_asymmetries`],
    /// [`Simulation::with_recovery`] and [`Simulation::with_separations`].
    pub fn simulation(&self) -> Result<Simulation, SimError> {
        self.simulation_on(self.rocket.lay_out()?)
    }

    /// As [`FlightInputs::simulation`], with the design laid out from `laid_out` by
    /// [`LaidOut::relay`]. `laid_out` is a layout of this design, or of one that differs from it
    /// only in its stages' overrides and its configurations' motors. The parts are then kept and
    /// only the stages are done again, so many flights of one design with their motors scaled
    /// place its parts once. The simulation is [`FlightInputs::simulation`]'s, bit for bit, when
    /// the rest of the two designs is bitwise equal, as a copy's or the same file read again is
    /// (two values equal under `==` can still differ in a zero's sign; [`LaidOut::relay`]). A
    /// design that differs in anything else is laid out from the start.
    ///
    /// # Errors
    ///
    /// As [`FlightInputs::simulation`].
    pub fn simulation_relaying(&self, laid_out: &LaidOut) -> Result<Simulation, SimError> {
        self.simulation_on(laid_out.relay(self.rocket.clone())?)
    }

    /// As [`FlightInputs::simulation`], on `laid_out`, which is this design laid out.
    fn simulation_on(&self, laid_out: LaidOut) -> Result<Simulation, SimError> {
        let mut simulation = Simulation::from_laid_out(
            laid_out,
            &self.configuration_id,
            self.environment.clone(),
            self.rail,
            self.settings,
        )?;
        if !self.tip_off {
            simulation = simulation.without_tip_off();
        }
        match &self.drag {
            Some(DragOverride::Table(table)) => {
                simulation = simulation.with_drag_table(table.clone());
            }
            Some(DragOverride::Model(model)) => {
                simulation = simulation.with_shared_drag_model(Arc::clone(model));
            }
            None => {}
        }
        if self.drag_scale != 1.0 {
            simulation = simulation.with_drag_scale(self.drag_scale)?;
        }
        if let Some(table) = &self.normal_force_table {
            simulation = simulation.with_normal_force_table(table.clone())?;
        }
        if self.asymmetries != Asymmetries::default() {
            simulation = simulation.with_asymmetries(self.asymmetries.clone())?;
        }
        if !self.recovery.is_empty() {
            simulation = simulation.with_recovery(self.recovery.clone())?;
        }
        if self.separations.is_empty() {
            Ok(simulation)
        } else {
            simulation.with_separations(self.separations.clone())
        }
    }

    /// Flies the flight to the ground and gives its metrics.
    ///
    /// # Errors
    ///
    /// As [`FlightInputs::simulation`], [`Simulation::run`] and
    /// [`FlightMetrics::summary`].
    pub fn fly(&self) -> Result<FlightSummary, SimError> {
        self.fly_on(self.simulation()?, |_| ())
    }

    /// As [`FlightInputs::fly`], on what a run's flights share with its nominal one, when it has
    /// it: the design laid out from the nominal's ([`LaidOut::relay`]) and the nominal's
    /// supersonic table ([`Simulation::share_supersonic_table`]). The flight is the same, bit for
    /// bit. `watch` sees it once it has flown.
    fn fly_sharing(
        &self,
        shared: Option<&Shared>,
        watch: impl FnOnce(&FlownFlight<'_>),
    ) -> Result<FlightSummary, SimError> {
        let Some(shared) = shared else {
            return self.fly_on(self.simulation()?, watch);
        };
        let mut simulation = self.simulation_relaying(&shared.laid_out)?;
        simulation.share_supersonic_table(&shared.tables);
        self.fly_on(simulation, watch)
    }

    /// Flies `simulation`, built from these inputs, to the ground, shows `watch` the flight, and
    /// gives its metrics.
    fn fly_on(
        &self,
        simulation: Simulation,
        watch: impl FnOnce(&FlownFlight<'_>),
    ) -> Result<FlightSummary, SimError> {
        let mut metrics = FlightMetrics::new();
        let result = simulation.run(&mut metrics)?;
        let summary = metrics.summary(&result, &self.environment)?;
        watch(&FlownFlight {
            inputs: self,
            simulation: &simulation,
            metrics: &metrics,
            result: &result,
            summary: &summary,
        });
        Ok(summary)
    }

    /// The height of the flight's apogee above the ground, m, or `None` if it has none. It is
    /// the `apogee` of [`FlightInputs::fly`]'s summary, bit for bit, but the flight stops once
    /// that apogee is decided instead of going on to the ground.
    ///
    /// A summary's apogee is the stack's own whenever the stack reaches one
    /// ([`FlightSummary::apogee`]), and nothing later in the flight changes it. So the flight is
    /// stopped at the first integration step after the stack's apogee event, and that event's
    /// height is the answer. The stack is the rocket while it flies as one vehicle. A flight
    /// whose stack has no step after an apogee of its own (it comes apart on its way up or at
    /// its apogee, or never climbs) is flown to its end as [`FlightInputs::fly`] flies it, and
    /// its summary's apogee given.
    ///
    /// One difference from flying to the ground (the decision record [ADR-391][adr-391]). The
    /// descent past that step isn't flown, so an error [`FlightInputs::fly`] would meet there,
    /// or in summing the landed flight up, isn't met: this gives the apogee the flight reached,
    /// where [`FlightInputs::fly`] gives the error.
    ///
    /// [adr-391]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0391-the-ranges-scattered-flights-stop-at-their-apogee.md
    ///
    /// # Errors
    ///
    /// As [`FlightInputs::fly`], but for an error it meets once the first step after the
    /// stack's apogee is taken, or, where a motor hasn't lit by then, once one has.
    pub fn apogee_height_m(&self) -> Result<Option<f64>, SimError> {
        Ok(self.climb()?.apogee_m)
    }

    /// The flight as far as its apogee ([`Climb`]): the apogee of
    /// [`FlightInputs::apogee_height_m`], and whether it can be taken as a prediction of how high
    /// the flight goes. Both answers are those of [`FlightInputs::fly`]'s summary.
    ///
    /// The flight stops at the first step after its apogee, as
    /// [`FlightInputs::apogee_height_m`] says, unless a motor hasn't lit by then. Such a flight
    /// goes on until one lights, or to its end.
    ///
    /// # Errors
    ///
    /// As [`FlightInputs::apogee_height_m`].
    pub fn climb(&self) -> Result<Climb, SimError> {
        self.climb_on(self.simulation()?)
    }

    /// As [`FlightInputs::climb`], on what a run's flights share with its nominal one
    /// ([`FlightInputs::fly_sharing`]).
    fn climb_sharing(&self, shared: Option<&Shared>) -> Result<Climb, SimError> {
        let Some(shared) = shared else {
            return self.climb();
        };
        let mut simulation = self.simulation_relaying(&shared.laid_out)?;
        simulation.share_supersonic_table(&shared.tables);
        self.climb_on(simulation)
    }

    /// Flies `simulation`, built from these inputs, until its stack's apogee is decided and no
    /// motor is left that could light after it.
    fn climb_on(&self, simulation: Simulation) -> Result<Climb, SimError> {
        let mut metrics = FlightMetrics::new();
        // The motors that light after launch, whose ignitions are the events the watcher counts.
        let unlit = simulation
            .assembly()
            .motors
            .iter()
            .filter(|motor| {
                let ignition = &motor.mounted.ignition;
                !motor.fails
                    && !ignition.is_launch()
                    && !matches!(ignition, hpr_design::Ignition::Never)
            })
            .count();
        let mut watcher = ToApogee::new(&mut metrics, unlit);
        match simulation.run(&mut watcher) {
            // The watcher's own stop, or an error after it could have stopped: the stack's apogee is
            // in hand, and so is whether a motor lit after it. An error before that leaves a motor
            // that could still have lit, so the flight failed.
            Err(_) if watcher.decided() => Ok(Climb {
                apogee_m: watcher.apogee_m,
                unstable: watcher.metrics.unstable_under_power(),
                motor_lit_after_apogee: watcher.lit_after_apogee,
            }),
            Err(error) => Err(error),
            // The flight ended before a step followed the stack's apogee, its stack reached none,
            // or a motor never lit: the whole flight was watched, and its summary says.
            Ok(result) => Ok(Climb::of(&metrics.summary(&result, &self.environment)?)),
        }
    }
}

/// A flight as far as its apogee ([`FlightInputs::climb`]): how high it is, and the two things
/// known by then that say it isn't how high the flight would go.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Climb {
    /// The apogee's height above the ground, m; `None` for a flight that reaches none.
    pub apogee_m: Option<f64>,
    /// Whether the rocket was unstable under power on the way up
    /// ([`FlightMetrics::unstable_under_power`]). Its path is then set by a divergence the
    /// flight's assumptions don't hold in, and its apogee is not a prediction.
    pub unstable: bool,
    /// Whether a motor lit after the apogee. The apogee is then the first peak, where recovery
    /// set for apogee fires, and the rocket can climb past it
    /// ([#1236](https://github.com/nrdptel/fusionspace-eridanus/issues/1236)).
    pub motor_lit_after_apogee: bool,
}

impl Climb {
    /// The climb of a flight flown to its end, from its summary.
    #[must_use]
    pub fn of(summary: &FlightSummary) -> Self {
        Self {
            apogee_m: summary
                .apogee
                .as_ref()
                .map(|apogee| apogee.height_above_ground_m),
            unstable: summary.envelope_flags().iter().any(|flag| {
                matches!(
                    flag,
                    EnvelopeFlag::UnstableUnderPower { .. }
                        | EnvelopeFlag::UnstableWithoutMargin { .. }
                )
            }),
            motor_lit_after_apogee: !summary.late_ignitions.is_empty(),
        }
    }

    /// The apogee's height, m, where it is a prediction of how high the flight goes: `None` for a
    /// flight with none, one unstable under power, and one a motor lit after.
    #[must_use]
    pub fn predicted_apogee_m(&self) -> Option<f64> {
        self.apogee_m
            .filter(|_| !self.unstable && !self.motor_lit_after_apogee)
    }
}

/// A flight just flown, whole, as a run's watcher sees it ([`MonteCarlo::sample_watched`]): a
/// [`Sample`] keeps only its [`FlightSummary`].
#[derive(Debug, Clone, Copy)]
#[non_exhaustive]
pub struct FlownFlight<'a> {
    /// What it was flown from: the nominal inputs with the sample's draw.
    pub inputs: &'a FlightInputs,
    /// The simulation those inputs built.
    pub simulation: &'a Simulation,
    /// The metrics that watched it fly.
    pub metrics: &'a FlightMetrics,
    /// What happened.
    pub result: &'a FlightResult,
    /// Its metrics' summary, which the sample keeps.
    pub summary: &'a FlightSummary,
}

/// Watches a flight for a [`FlightMetrics`] until the first step after the stack's apogee event,
/// and stops the flight there ([`FlightInputs::climb`]). While a motor hasn't lit, the flight
/// goes on past its apogee until the first step after one lights.
///
/// Only the stack's events reach [`Observer::event`]: a separated body's are kept in its own
/// flight ([`hpr_sim::BodyFlight`]). So the first apogee event seen is the one
/// [`hpr_sim::FlightResult::event`] finds, which a summary's apogee is read from.
struct ToApogee<'a> {
    /// Sees all this sees, so that a flight that isn't stopped can be summed up.
    metrics: &'a mut FlightMetrics,
    /// The motors set to light after launch that haven't lit yet.
    unlit: usize,
    /// The stack's apogee, m above the ground, once its event is seen.
    apogee_m: Option<f64>,
    /// Whether a step after the apogee's event was offered: from there an error doesn't take the
    /// apogee back.
    past_apogee: bool,
    /// Whether a motor lit after the apogee.
    lit_after_apogee: bool,
}

impl<'a> ToApogee<'a> {
    /// A watcher for `metrics` of a flight with `unlit` motors set to light after launch.
    fn new(metrics: &'a mut FlightMetrics, unlit: usize) -> Self {
        Self {
            metrics,
            unlit,
            apogee_m: None,
            past_apogee: false,
            lit_after_apogee: false,
        }
    }

    /// Whether the flight is past its apogee with no motor left whose lighting could still change
    /// what is said of it.
    fn decided(&self) -> bool {
        self.past_apogee && (self.unlit == 0 || self.lit_after_apogee)
    }
}

impl Observer for ToApogee<'_> {
    fn step(&mut self, step: &dyn FlightStep) -> Result<(), SimError> {
        if self.apogee_m.is_some() {
            self.past_apogee = true;
            if self.decided() {
                // An observer stops a flight with an error ([`Observer::step`]). This one is never
                // passed on: [`FlightInputs::climb_on`] takes `decided` for it.
                return Err(SimError::Unsupported {
                    what: "a flight past its apogee, to a watcher that stops there",
                });
            }
        }
        self.metrics.step(step)
    }

    fn event(&mut self, event: &FlightEvent) {
        match event.kind {
            EventKind::Apogee if self.apogee_m.is_none() => {
                self.apogee_m = Some(event.sample.height_above_ground_m);
            }
            EventKind::Ignition(_) => {
                self.unlit = self.unlit.saturating_sub(1);
                self.lit_after_apogee |= self.apogee_m.is_some();
            }
            _ => {}
        }
        self.metrics.event(event);
    }

    fn body_step(&mut self, body: usize, step: &dyn BodyStep) -> Result<(), SimError> {
        self.metrics.body_step(body, step)
    }
}

/// What a run's flights share with its nominal flight: the nominal design laid out, which each
/// flight's layout starts from, and its aerodynamic model, whose supersonic table they fly on.
#[derive(Debug, Clone)]
struct Shared {
    laid_out: LaidOut,
    tables: AeroModel,
}

/// The standard deviation of each dispersed input; zero, the default, leaves an input at its
/// nominal value. The module's docs say what each does to a flight.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Dispersion {
    /// Each stage's mass without motors, as a fraction of it (0.02 is 2%).
    pub dry_mass_sd_fraction: f64,
    /// Each stage's center of mass along the axis, m.
    pub cg_sd_m: f64,
    /// The rocket's zero-lift drag coefficient, as a fraction of it.
    pub drag_sd_fraction: f64,
    /// Each motor's total impulse, as a fraction of it, its propellant mass with it.
    pub impulse_sd_fraction: f64,
    /// Each motor's burn time, as a fraction of it, at the same impulse.
    pub burn_time_sd_fraction: f64,
    /// Each motor's ejection delay, s.
    pub ejection_delay_sd_s: f64,
    /// The wind's speed at every height, as a fraction of it.
    pub wind_speed_sd_fraction: f64,
    /// The wind's direction, rad, about the nominal one.
    pub wind_heading_sd_rad: f64,
    /// The rail's angle above the horizon, rad.
    pub rail_elevation_sd_rad: f64,
    /// The rail's heading, rad.
    pub rail_azimuth_sd_rad: f64,
    /// Each recovery device's lag after its trigger, s.
    pub deployment_lag_sd_s: f64,
    /// Each stage's center of mass off the axis, m, along each of the body's two cross axes.
    pub cg_lateral_sd_m: f64,
    /// Each motor's thrust tilt, rad, toward each of the body's two cross axes.
    pub thrust_tilt_sd_rad: f64,
    /// Each motor's thrust offset at its nozzle, m, along each of the body's two cross axes.
    pub thrust_offset_sd_m: f64,
    /// Each fin's incidence beyond its set's cant, rad, for the airframe's sets of flat fins.
    pub fin_incidence_sd_rad: f64,
}

/// A scatter of a [`Dispersion`] that a run knows changes none of its flights, in the one case
/// each names ([`MonteCarlo::idle_scatters`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IdleScatter {
    /// [`Dispersion::ejection_delay_sd_s`] when no recovery device or separation fires on a
    /// motor's timed delay ([`Trigger::MotorDelay`]), or no motor of the flown configuration has
    /// one ([`Delay::Seconds`]): a flight reads a delay only there.
    EjectionDelay,
    /// [`Dispersion::wind_speed_sd_fraction`] in a wind calm at every height: a calm wind times
    /// any factor is calm.
    WindSpeed,
    /// [`Dispersion::wind_heading_sd_rad`] in a wind calm at every height: a calm wind turned is
    /// calm.
    WindHeading,
    /// [`Dispersion::deployment_lag_sd_s`] when no recovery device deploys: none is flown, or
    /// each is a tumble ([`DeviceDrag::Tumble`]), which has no lag to scatter.
    DeploymentLag,
    /// [`Dispersion::fin_incidence_sd_rad`] when the airframe has no set of flat fins: a pod's
    /// fins and tube fins take no incidence of their own.
    FinIncidence,
}

/// The flights of a run on [`Dispersion::design_file`], as it was counted against logged flights
/// and as `hpr sim` flies it for the apogee's ranges.
pub const DESIGN_FILE_SAMPLES: u64 = 1_000;

impl Dispersion {
    /// The spreads of a rocket known only by its design file and its motor's published curve,
    /// with nothing weighed, fired or flown: the one set of spreads whose apogee ranges have
    /// been counted against logged flights. `hpr sim` flies [`DESIGN_FILE_SAMPLES`] flights on
    /// it for the ranges it prints under the apogee.
    ///
    /// | input | standard deviation | from |
    /// |---|---:|---|
    /// | mass without motors | 10.75% | the quartiles of 24 rockets' weighed mass over their design file's (`docs/research/as-built-mass-growth.md`) |
    /// | zero-lift drag coefficient | 16.3% | the quartiles, 0.89 to 1.11, of 14 published coast fits over the design code's drag, over 1.349 (`docs/research/flight-derived-cd.md`, §2) |
    /// | total impulse | 3.56% | 21 AeroTech H to L motors certified twice (`docs/research/hpr-lot-impulse.md`, §2) |
    /// | burn time, at the same impulse | 9.2% | 14 AeroTech H to L motors tested again years apart (`docs/research/hpr-burn-time-scatter.md`, §3) |
    /// | rail's angle above the horizon | 1° | five of seven hobby sources, each assumed (`docs/research/dispersion-sigmas.md`, §5) |
    /// | rail's heading | 5° | the wider end of 1° to 5° in the same sources |
    ///
    /// Where a source gives a range, its wider end is taken: a range that is too narrow is the
    /// error that flatters. The wind, the air, the center of mass, the ejection delay, the
    /// deployment lag and the rocket's asymmetries stay at their nominal values.
    ///
    /// **Validated against:** 60 logged flights of fliers' own designs, each flown as a run of
    /// 1,000 flights on these spreads with nothing deployed, in its day's air. The run's 90%
    /// apogee range held the logged apogee on 51 and its 50% range on 23, under the 30 that are
    /// half (`validation/reports/apogee-ranges.md`; [the decision record][adr-386] has the
    /// sources and the wider figures not taken). No count covers another set of spreads.
    ///
    /// [adr-386]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0386-m2-8-in-two-the-ranges-coverage-measured-first.md
    #[must_use]
    pub fn design_file() -> Self {
        Self {
            dry_mass_sd_fraction: 0.1075,
            drag_sd_fraction: 0.163,
            impulse_sd_fraction: 0.0356,
            burn_time_sd_fraction: 0.092,
            rail_elevation_sd_rad: 1.0_f64.to_radians(),
            rail_azimuth_sd_rad: 5.0_f64.to_radians(),
            ..Self::default()
        }
    }

    /// The fields with their names, for checks.
    fn named(&self) -> [(&'static str, f64); 15] {
        [
            ("dry-mass standard deviation", self.dry_mass_sd_fraction),
            ("center-of-mass standard deviation (m)", self.cg_sd_m),
            ("drag standard deviation", self.drag_sd_fraction),
            ("impulse standard deviation", self.impulse_sd_fraction),
            ("burn-time standard deviation", self.burn_time_sd_fraction),
            (
                "ejection-delay standard deviation (s)",
                self.ejection_delay_sd_s,
            ),
            ("wind-speed standard deviation", self.wind_speed_sd_fraction),
            (
                "wind-heading standard deviation (rad)",
                self.wind_heading_sd_rad,
            ),
            (
                "rail-elevation standard deviation (rad)",
                self.rail_elevation_sd_rad,
            ),
            (
                "rail-azimuth standard deviation (rad)",
                self.rail_azimuth_sd_rad,
            ),
            (
                "deployment-lag standard deviation (s)",
                self.deployment_lag_sd_s,
            ),
            (
                "off-axis center-of-mass standard deviation (m)",
                self.cg_lateral_sd_m,
            ),
            (
                "thrust-tilt standard deviation (rad)",
                self.thrust_tilt_sd_rad,
            ),
            (
                "thrust-offset standard deviation (m)",
                self.thrust_offset_sd_m,
            ),
            (
                "fin-incidence standard deviation (rad)",
                self.fin_incidence_sd_rad,
            ),
        ]
    }

    /// Checks that every standard deviation is finite and not negative.
    ///
    /// # Errors
    ///
    /// [`AnalysisError::Domain`] naming the first that isn't.
    pub fn validate(&self) -> Result<(), AnalysisError> {
        for (what, value) in self.named() {
            if !(value.is_finite() && value >= 0.0) {
                return Err(AnalysisError::Domain { what, value });
            }
        }
        Ok(())
    }
}

/// The dispersed inputs, each with its own stream ([`SeededRng::for_stream`]). The numbers are
/// part of every seeded result: changing one changes the samples drawn.
#[derive(Debug, Clone, Copy)]
enum Input {
    DryMass = 1,
    CenterOfMass = 2,
    Drag = 3,
    Impulse = 4,
    BurnTime = 5,
    EjectionDelay = 6,
    WindSpeed = 7,
    WindHeading = 8,
    RailElevation = 9,
    RailAzimuth = 10,
    DeploymentLag = 11,
    CenterOfMassOffAxis = 12,
    ThrustTilt = 13,
    ThrustOffset = 14,
    FinIncidence = 15,
}

/// What one sample drew: the factor or offset for each dispersed input, and its nominal value
/// (1 or 0) for one left alone. The lists run over the design's stages, the flown
/// configuration's motors and the recovery devices, in order. [`MonteCarlo::inputs`] turns a
/// draw into the flight it flies.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Draw {
    /// Each stage's mass factor.
    pub dry_mass_scale: Vec<f64>,
    /// Each stage's center-of-mass shift, m aft.
    pub cg_shift_m: Vec<f64>,
    /// The drag factor.
    pub drag_scale: f64,
    /// Each motor's impulse factor.
    pub impulse_scale: Vec<f64>,
    /// Each motor's burn-time factor.
    pub burn_time_scale: Vec<f64>,
    /// Each motor's ejection-delay offset, s, before the cut at zero.
    pub ejection_delay_offset_s: Vec<f64>,
    /// The wind-speed factor, before the cut at zero.
    pub wind_speed_scale: f64,
    /// The wind's turn, rad clockwise.
    pub wind_turn_rad: f64,
    /// The rail's elevation offset, rad.
    pub rail_elevation_offset_rad: f64,
    /// The rail's heading offset, rad clockwise.
    pub rail_azimuth_offset_rad: f64,
    /// Each recovery device's lag offset, s, before the cut at zero.
    pub deployment_lag_offset_s: Vec<f64>,
    /// Each stage's center-of-mass shift off the axis, m, along `x_B` and `y_B`. This list and the
    /// three below are empty where nothing scatters them, which leaves each at its nominal value.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cg_lateral_shift_m: Vec<[f64; 2]>,
    /// Each motor's thrust tilt, rad, toward `x_B` and `y_B`, added to its nominal one: one for
    /// each motor placed, a cluster's counted one by one ([`hpr_design::Assembly::motors`]).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub thrust_tilt_offset_rad: Vec<[f64; 2]>,
    /// Each motor's thrust offset, m, along `x_B` and `y_B`, added to its nominal one, in the same
    /// order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub thrust_offset_shift_m: Vec<[f64; 2]>,
    /// Each fin's incidence, rad, added to its nominal one: a list for each of the airframe's sets
    /// of flat fins, in the design's order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fin_incidence_offset_rad: Vec<Vec<f64>>,
}

/// What a sample's flight came to.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "outcome", rename_all = "snake_case")]
pub enum Outcome {
    /// It flew: to the ground, or to a split with nothing left to burn, each part then to the
    /// ground.
    Flown {
        /// Its metrics.
        summary: Box<FlightSummary>,
    },
    /// Its inputs were refused or the flight stopped with an error.
    Failed {
        /// Where: making its inputs from the draw, or flying them.
        at: FailedAt,
        /// The error.
        reason: String,
    },
}

/// Where a sample failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FailedAt {
    /// Making its inputs: the draw left one impossible, such as a motor with no impulse
    /// ([`MonteCarlo::inputs`]).
    Inputs,
    /// Flying them: the flight refused them, such as a negative mass or a rail below the
    /// horizon, or stopped with an error ([`FlightInputs::fly`]).
    Flight,
}

/// One sample of a run: its index, what it drew, and its outcome.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Sample {
    /// Its index in the run, from 0.
    pub index: u64,
    /// What it drew.
    pub draw: Draw,
    /// What its flight came to.
    pub outcome: Outcome,
}

impl Sample {
    /// The flight's metrics, `None` for a sample that failed.
    pub fn summary(&self) -> Option<&FlightSummary> {
        match &self.outcome {
            Outcome::Flown { summary } => Some(summary),
            Outcome::Failed { .. } => None,
        }
    }
}

/// The samples of a run, in order.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Run {
    /// The seed.
    pub seed: u64,
    /// The samples, by index.
    pub samples: Vec<Sample>,
}

/// The failed samples of a run that one cause explains ([`Run::failure_causes`]).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FailureCause {
    /// Where they failed.
    pub at: FailedAt,
    /// The first one's error, whole. The others' differ from it at most in the values they state.
    pub reason: String,
    /// How many failed so.
    pub count: usize,
    /// The first one's index.
    pub first_index: u64,
}

/// Whether the flight of `summary` ended on the rail: its motors never lifted it off the pad, or
/// not off the rail.
#[must_use]
pub fn never_left_the_rail(summary: &FlightSummary) -> bool {
    matches!(
        summary.termination,
        Termination::NoLiftoff | Termination::StalledOnRail
    )
}

/// `reason` with each value in it, a number with a decimal point or an exponent, turned into `#`,
/// its minus sign with it.
fn without_values(reason: &str) -> String {
    let mut out = String::with_capacity(reason.len());
    let mut rest = reason;
    while let Some(start) = rest.find(|c: char| c.is_ascii_digit()) {
        let (before, number) = rest.split_at(start);
        let digits = number
            .find(|c: char| !(c.is_ascii_digit() || c == '.'))
            .map_or(number, |end| &number[..end])
            // A point at the end closes a sentence.
            .trim_end_matches('.');
        let after = &number[digits.len()..];
        let exponent = after
            .strip_prefix(['e', 'E'])
            .map(|power| power.strip_prefix(['-', '+']).unwrap_or(power))
            .and_then(|power| {
                let end = power
                    .find(|c: char| !c.is_ascii_digit())
                    .unwrap_or(power.len());
                (end > 0).then_some(&power[end..])
            });
        let unsigned = before.strip_suffix('-').unwrap_or(before);
        // The value a domain error states ends it, and prints with no point where it is whole.
        let stated = after.is_empty() && unsigned.ends_with("domain: ");
        if digits.contains('.') || exponent.is_some() || stated {
            out.push_str(unsigned);
            out.push('#');
        } else {
            out.push_str(before);
            out.push_str(digits);
        }
        rest = exponent.unwrap_or(after);
    }
    out.push_str(rest);
    out
}

impl Run {
    /// The samples that failed.
    pub fn failed(&self) -> impl Iterator<Item = &Sample> {
        self.samples
            .iter()
            .filter(|sample| matches!(sample.outcome, Outcome::Failed { .. }))
    }

    /// The failed samples grouped by cause: where they failed and the error, less the values in it,
    /// in the order each cause first came. An error states the value its sample drew
    /// (`… is outside its domain: -0.03909`), and no two samples draw the same one, so grouping on
    /// the whole text would make a cause of each sample, each with a share far under the cause's.
    /// A number counts as a value when it holds a decimal point or an exponent, or where it is what
    /// was outside its domain. Any other whole number stays: it can name a part.
    #[must_use]
    pub fn failure_causes(&self) -> Vec<FailureCause> {
        let mut causes: Vec<(String, FailureCause)> = Vec::new();
        for sample in &self.samples {
            let Outcome::Failed { at, reason } = &sample.outcome else {
                continue;
            };
            let key = without_values(reason);
            match causes
                .iter_mut()
                .find(|(known, cause)| cause.at == *at && *known == key)
            {
                Some((_, cause)) => cause.count += 1,
                None => causes.push((
                    key,
                    FailureCause {
                        at: *at,
                        reason: reason.clone(),
                        count: 1,
                        first_index: sample.index,
                    },
                )),
            }
        }
        causes.into_iter().map(|(_, cause)| cause).collect()
    }

    /// How many samples ran without an error and never left the rail: every motor burned out
    /// before the rocket lifted off ([`Termination::NoLiftoff`]) or got off the rail
    /// ([`Termination::StalledOnRail`]). They aren't among [`Run::failed`], and have no apogee and
    /// no landing.
    #[must_use]
    pub fn never_left_the_rail(&self) -> usize {
        self.samples
            .iter()
            .filter_map(Sample::summary)
            .filter(|summary| never_left_the_rail(summary))
            .count()
    }

    /// The distribution of `value` over every sample: a failed sample, or one for which `value`
    /// gives `None`, counts as tried with no value.
    ///
    /// # Errors
    ///
    /// [`AnalysisError::Domain`] for a value that isn't finite.
    pub fn distribution(
        &self,
        value: impl Fn(&FlightSummary) -> Option<f64>,
    ) -> Result<Distribution, AnalysisError> {
        let values = self
            .samples
            .iter()
            .filter_map(|sample| sample.summary().and_then(&value))
            .collect();
        Distribution::new(values, self.samples.len())
    }

    /// The distribution of the apogee's height above the ground, m.
    ///
    /// # Errors
    ///
    /// As [`Run::distribution`].
    pub fn apogee(&self) -> Result<Distribution, AnalysisError> {
        self.distribution(|summary| {
            summary
                .apogee
                .as_ref()
                .map(|apogee| apogee.height_above_ground_m)
        })
    }

    /// Where the flights landed, east and north of the pad (m): the part that keeps the nose,
    /// the stack, after a powered separation the sustainer, or after a split with nothing left to
    /// burn part 0 ([`FlightSummary::nose_landing`]). A failed sample, or one that never landed,
    /// counts as tried with no point. Its ellipses are in [`crate::ellipse`].
    ///
    /// # Errors
    ///
    /// [`AnalysisError::Domain`] for a coordinate that isn't finite, or is more than
    /// [`Scatter::MAX_COORDINATE_M`] from the pad.
    pub fn landing(&self) -> Result<Scatter, AnalysisError> {
        let points = self
            .samples
            .iter()
            .filter_map(|sample| sample.summary()?.nose_landing())
            .map(|landing| [landing.east_m, landing.north_m])
            .collect();
        Scatter::new(points, self.samples.len())
    }
}

/// A stage's nominal mass without motors, its center and its inertia, as the layout places them.
#[derive(Debug, Clone, Copy)]
struct StageMass {
    mass_kg: f64,
    /// Aft of the stage's forward end, m: what [`hpr_design::Overrides::cg_aft_m`] sets.
    cg_aft_m: f64,
    /// Off the axis, m: what [`hpr_design::Overrides::cg_xy_m`] sets.
    cg_xy_m: [f64; 2],
    /// About the center, kg·m².
    inertia_kg_m2: DMat3,
}

/// Each stage's nominal mass without motors, as `rocket`'s layout places it.
fn stage_masses(rocket: &Rocket) -> Result<Vec<StageMass>, AnalysisError> {
    Ok(rocket
        .layout()?
        .stages
        .iter()
        .map(|stage| StageMass {
            mass_kg: stage.mass.mass_kg,
            // Stations run aft from the nose; body z runs forward ([`hpr_design::Overrides`]).
            cg_aft_m: -stage.mass.cg_m.z - stage.fore_station_m,
            cg_xy_m: [stage.mass.cg_m.x, stage.mass.cg_m.y],
            inertia_kg_m2: stage.mass.inertia_kg_m2,
        })
        .collect())
}

/// `stage` with its mass without motors times `scale`, its inertia scaled with it, and its
/// center of mass moved `shift_m` aft and `lateral_m` across, from its `nominal` mass properties.
/// A scale of 1 and shifts of 0 leave the stage as it is.
fn disperse_stage(
    stage: &mut hpr_design::Stage,
    nominal: &StageMass,
    scale: f64,
    shift_m: f64,
    lateral_m: [f64; 2],
) {
    if scale != 1.0 {
        stage.overrides.mass_kg = Some(nominal.mass_kg * scale);
        // An inertia the design sets replaces the scaled one, so it scales too.
        if let Some(inertia) = &mut stage.overrides.inertia {
            for value in [
                &mut inertia.xx_kg_m2,
                &mut inertia.yy_kg_m2,
                &mut inertia.zz_kg_m2,
                &mut inertia.xy_kg_m2,
                &mut inertia.xz_kg_m2,
                &mut inertia.yz_kg_m2,
            ] {
                *value *= scale;
            }
        }
    }
    if shift_m != 0.0 {
        stage.overrides.cg_aft_m = Some(nominal.cg_aft_m + shift_m);
    }
    let across = lateral_m != [0.0; 2];
    if across {
        let [x, y] = nominal.cg_xy_m;
        stage.overrides.cg_xy_m = Some([x + lateral_m[0], y + lateral_m[1]]);
    }
    // A stage whose overrides leave its parts in place (ADR-340) would keep its parts'
    // inertia under a new mass and add to it with a new center. The dispersion scales the
    // nominal inertia and keeps it about the center whatever the stage's rule, so it is
    // stated.
    if (scale != 1.0 || shift_m != 0.0 || across)
        && !stage.override_rule.is_rescaled()
        && stage.overrides.inertia.is_none()
    {
        let i = nominal.inertia_kg_m2 * scale;
        stage.overrides.inertia = Some(InertiaOverride {
            xx_kg_m2: i.x_axis.x,
            yy_kg_m2: i.y_axis.y,
            zz_kg_m2: i.z_axis.z,
            xy_kg_m2: i.x_axis.y,
            xz_kg_m2: i.x_axis.z,
            yz_kg_m2: i.y_axis.z,
        });
    }
}

/// `rocket` with every stage's mass without motors times `scale`, its inertia scaled with it:
/// what a [`Draw`]'s `dry_mass_scale` flies ([`MonteCarlo::inputs`]), for a scale set by hand on
/// a rocket with no run about it. A scale of 1 gives the rocket as it is.
///
/// # Errors
///
/// - [`AnalysisError::Domain`] for a scale that isn't finite and positive.
/// - [`AnalysisError::Design`] if the design can't be laid out.
pub fn dry_mass_scaled(rocket: &Rocket, scale: f64) -> Result<Rocket, AnalysisError> {
    if !(scale.is_finite() && scale > 0.0) {
        return Err(AnalysisError::Domain {
            what: "dry-mass factor",
            value: scale,
        });
    }
    let nominal = stage_masses(rocket)?;
    let mut rocket = rocket.clone();
    for (stage, nominal) in rocket.stages.iter_mut().zip(&nominal) {
        disperse_stage(stage, nominal, scale, 0.0, [0.0; 2]);
    }
    Ok(rocket)
}

/// What a run's asymmetries are drawn for: how the design is put together.
#[derive(Debug, Clone, Default)]
struct Built {
    /// The motors placed in the flown configuration, a cluster's counted one by one; 0 for a
    /// design that can't be assembled, whose every sample fails on its own.
    motors: usize,
    /// Each of the airframe's sets of flat fins: its id and how many fins it has.
    fin_sets: Vec<(String, usize)>,
}

impl Built {
    /// How `rocket`'s configuration `configuration_id` is put together, with the fin sets of
    /// `aero`, its aerodynamic model.
    fn of(rocket: &Rocket, configuration_id: &str, aero: Option<&AeroModel>) -> Self {
        Self {
            motors: rocket
                .assemble(configuration_id)
                .map_or(0, |assembly| assembly.motors.len()),
            fin_sets: aero
                .map(|aero| {
                    aero.fin_sets()
                        .iter()
                        .filter(|set| set.pods.is_none())
                        .map(|set| (set.id.clone(), set.count as usize))
                        .collect()
                })
                .unwrap_or_default(),
        }
    }
}

/// A rocket's nominal flight and the dispersion of its inputs, ready to fly samples.
#[derive(Debug, Clone)]
pub struct MonteCarlo {
    nominal: FlightInputs,
    dispersion: Dispersion,
    stages: Vec<StageMass>,
    configuration: usize,
    built: Built,
    /// What the samples share with the nominal flight; `None` when the nominal design can't be
    /// laid out or its aerodynamic model built, and then every sample fails on its own.
    shared: Option<Shared>,
}

impl MonteCarlo {
    /// A run of `nominal` dispersed by `dispersion`.
    ///
    /// # Errors
    ///
    /// - As [`Dispersion::validate`].
    /// - [`AnalysisError::NoConfiguration`] if the design has no configuration of that id.
    /// - [`AnalysisError::Design`] if the design can't be laid out.
    /// - [`AnalysisError::Unsupported`] for a dispersed impulse or burn time on a motor whose
    ///   propellant model [`dispersed_motor`] doesn't know.
    pub fn new(nominal: FlightInputs, dispersion: Dispersion) -> Result<Self, AnalysisError> {
        dispersion.validate()?;
        let configuration = nominal
            .rocket
            .configurations
            .iter()
            .position(|c| c.id == nominal.configuration_id)
            .ok_or_else(|| AnalysisError::NoConfiguration(nominal.configuration_id.clone()))?;
        let stages = stage_masses(&nominal.rocket)?;
        if dispersion.impulse_sd_fraction > 0.0 || dispersion.burn_time_sd_fraction > 0.0 {
            for mounted in &nominal.rocket.configurations[configuration].motors {
                dispersed_motor(&mounted.motor, 1.0, 1.0)?;
            }
        }
        let shared = nominal.rocket.lay_out().ok().and_then(|laid_out| {
            let tables = AeroModel::new(laid_out.layout()).ok()?;
            Some(Shared { laid_out, tables })
        });
        let built = Built::of(
            &nominal.rocket,
            &nominal.configuration_id,
            shared.as_ref().map(|shared| &shared.tables),
        );
        Ok(Self {
            nominal,
            dispersion,
            stages,
            configuration,
            built,
            shared,
        })
    }

    /// The nominal flight.
    pub fn nominal(&self) -> &FlightInputs {
        &self.nominal
    }

    /// The dispersion.
    pub fn dispersion(&self) -> &Dispersion {
        &self.dispersion
    }

    /// The scatters given above zero that this run knows change no flight, in [`Dispersion`]'s
    /// order, each in the one case [`IdleScatter`] names: the ejection delay's when no motor's
    /// timed delay fires anything, the wind's speed and direction when the nominal wind is calm at
    /// every height ([`Wind::is_calm`]), the deployment lag's when no recovery device deploys, and
    /// the fins' incidence when the airframe has no flat fins.
    /// Each flight flies them as drawn, as [`MonteCarlo::inputs`] says, and they change nothing.
    /// A scatter that changes nothing in another case is not listed, such as a lag on a device
    /// whose trigger never fires. A wind that isn't known to be calm, such as a model of your own,
    /// never makes its scatters idle.
    pub fn idle_scatters(&self) -> Vec<IdleScatter> {
        let d = &self.dispersion;
        // A flight reads a motor's delay only where a device or a separation fires on it, and
        // refuses one that names a motor whose delay isn't timed.
        let timed = self.nominal.rocket.configurations[self.configuration]
            .motors
            .iter()
            .any(|mounted| matches!(mounted.delay, Some(Delay::Seconds(_))));
        let fired_on = self
            .nominal
            .recovery
            .iter()
            .map(|device| device.trigger)
            .chain(self.nominal.separations.iter().map(|split| split.trigger))
            .any(|trigger| matches!(trigger, Trigger::MotorDelay { .. }));
        let calm = self.nominal.environment.wind.is_calm();
        // A tumble isn't deployed, so its lag is never drawn ([`MonteCarlo::draw`]).
        let deployed = self
            .nominal
            .recovery
            .iter()
            .any(|device| !matches!(device.drag, DeviceDrag::Tumble { .. }));
        [
            (
                d.ejection_delay_sd_s > 0.0 && !(timed && fired_on),
                IdleScatter::EjectionDelay,
            ),
            (
                d.wind_speed_sd_fraction > 0.0 && calm,
                IdleScatter::WindSpeed,
            ),
            (
                d.wind_heading_sd_rad > 0.0 && calm,
                IdleScatter::WindHeading,
            ),
            (
                d.deployment_lag_sd_s > 0.0 && !deployed,
                IdleScatter::DeploymentLag,
            ),
            (
                d.fin_incidence_sd_rad > 0.0 && self.built.fin_sets.is_empty(),
                IdleScatter::FinIncidence,
            ),
        ]
        .into_iter()
        .filter_map(|(idle, scatter)| idle.then_some(scatter))
        .collect()
    }

    /// What sample `index` of a run seeded with `seed` draws.
    pub fn draw(&self, seed: u64, index: u64) -> Draw {
        let d = &self.dispersion;
        let normal = |input: Input, copy: usize, sd: f64| {
            if sd > 0.0 {
                // Cast: a copy's index is far below 2⁶⁴.
                sd * SeededRng::for_stream(seed, &[index, input as u64, copy as u64])
                    .standard_normal()
            } else {
                0.0
            }
        };
        let per = |count: usize, input: Input, sd: f64, base: f64| -> Vec<f64> {
            (0..count)
                .map(|copy| base + normal(input, copy, sd))
                .collect()
        };
        let stages = self.nominal.rocket.stages.len();
        let motors = self.nominal.rocket.configurations[self.configuration]
            .motors
            .len();
        // A tumble isn't deployed, so it has no lag to disperse: its entry stays 0, and its
        // stream is never drawn.
        let lags = self
            .nominal
            .recovery
            .iter()
            .enumerate()
            .map(|(copy, device)| match device.drag {
                DeviceDrag::Tumble { .. } => 0.0,
                _ => normal(Input::DeploymentLag, copy, d.deployment_lag_sd_s),
            })
            .collect();
        // One entry an axis: copy `2k` is copy `k`'s along `x_B`, `2k + 1` along `y_B`. Nothing is
        // drawn, and the list left empty, for an asymmetry that isn't scattered.
        let across = |count: usize, input: Input, sd: f64| -> Vec<[f64; 2]> {
            if sd > 0.0 {
                (0..count)
                    .map(|copy| [normal(input, 2 * copy, sd), normal(input, 2 * copy + 1, sd)])
                    .collect()
            } else {
                Vec::new()
            }
        };
        // Every fin counts, set after set.
        let mut fin = 0..;
        let mut fins = Vec::new();
        if d.fin_incidence_sd_rad > 0.0 {
            for (_, count) in &self.built.fin_sets {
                fins.push(
                    fin.by_ref()
                        .take(*count)
                        .map(|copy| normal(Input::FinIncidence, copy, d.fin_incidence_sd_rad))
                        .collect(),
                );
            }
        }
        Draw {
            dry_mass_scale: per(stages, Input::DryMass, d.dry_mass_sd_fraction, 1.0),
            cg_shift_m: per(stages, Input::CenterOfMass, d.cg_sd_m, 0.0),
            drag_scale: 1.0 + normal(Input::Drag, 0, d.drag_sd_fraction),
            impulse_scale: per(motors, Input::Impulse, d.impulse_sd_fraction, 1.0),
            burn_time_scale: per(motors, Input::BurnTime, d.burn_time_sd_fraction, 1.0),
            ejection_delay_offset_s: per(motors, Input::EjectionDelay, d.ejection_delay_sd_s, 0.0),
            wind_speed_scale: 1.0 + normal(Input::WindSpeed, 0, d.wind_speed_sd_fraction),
            wind_turn_rad: normal(Input::WindHeading, 0, d.wind_heading_sd_rad),
            rail_elevation_offset_rad: normal(Input::RailElevation, 0, d.rail_elevation_sd_rad),
            rail_azimuth_offset_rad: normal(Input::RailAzimuth, 0, d.rail_azimuth_sd_rad),
            deployment_lag_offset_s: lags,
            cg_lateral_shift_m: across(stages, Input::CenterOfMassOffAxis, d.cg_lateral_sd_m),
            thrust_tilt_offset_rad: across(
                self.built.motors,
                Input::ThrustTilt,
                d.thrust_tilt_sd_rad,
            ),
            thrust_offset_shift_m: across(
                self.built.motors,
                Input::ThrustOffset,
                d.thrust_offset_sd_m,
            ),
            fin_incidence_offset_rad: fins,
        }
    }

    /// The flight inputs `draw` gives: the nominal ones, with each input whose entry isn't its
    /// nominal value (a factor of 1, an offset of 0) changed as the module's docs say. An entry at
    /// its nominal value leaves its input as it is, so a draw with no dispersion flies the
    /// nominal flight bit for bit; any other entry is applied, whatever the dispersion, so a
    /// draw read back or written by hand flies as it says.
    ///
    /// # Errors
    ///
    /// - [`AnalysisError::Length`] for a list whose length isn't the design's number of stages,
    ///   the configuration's number of motors, the number of motors placed, the fins of a set or
    ///   the number of recovery devices. An asymmetry's list may also be empty: none drawn.
    /// - [`AnalysisError::Domain`] for an entry that isn't finite, and from
    ///   [`dispersed_motor`] for an impulse or burn-time factor at or below zero.
    /// - [`AnalysisError::Unsupported`] and [`AnalysisError::Motor`] as [`dispersed_motor`].
    pub fn inputs(&self, draw: &Draw) -> Result<FlightInputs, AnalysisError> {
        self.check(draw)?;
        let mut inputs = self.nominal.clone();
        for (index, ((stage, nominal), (&scale, &shift))) in inputs
            .rocket
            .stages
            .iter_mut()
            .zip(&self.stages)
            .zip(draw.dry_mass_scale.iter().zip(&draw.cg_shift_m))
            .enumerate()
        {
            let lateral = draw.cg_lateral_shift_m.get(index).copied();
            disperse_stage(stage, nominal, scale, shift, lateral.unwrap_or_default());
        }
        let motors = &mut inputs.rocket.configurations[self.configuration].motors;
        for (mounted, ((&impulse, &burn), &delay)) in motors.iter_mut().zip(
            draw.impulse_scale
                .iter()
                .zip(&draw.burn_time_scale)
                .zip(&draw.ejection_delay_offset_s),
        ) {
            if impulse != 1.0 || burn != 1.0 {
                mounted.motor = dispersed_motor(&mounted.motor, impulse, burn)?;
            }
            if delay != 0.0
                && let Some(Delay::Seconds(delay_s)) = mounted.delay
            {
                mounted.delay = Some(Delay::Seconds((delay_s + delay).max(0.0)));
            }
        }
        if draw.drag_scale != 1.0 {
            inputs.drag_scale *= draw.drag_scale;
        }
        if draw.wind_speed_scale != 1.0 || draw.wind_turn_rad != 0.0 {
            inputs.environment.wind = Arc::new(DispersedWind::new(
                Arc::clone(&inputs.environment.wind),
                draw.wind_speed_scale.max(0.0),
                draw.wind_turn_rad,
            )?);
        }
        if draw.rail_elevation_offset_rad != 0.0 || draw.rail_azimuth_offset_rad != 0.0 {
            inputs.rail = tilted(
                inputs.rail,
                draw.rail_elevation_offset_rad,
                draw.rail_azimuth_offset_rad,
            );
        }
        for (device, &offset) in inputs
            .recovery
            .iter_mut()
            .zip(&draw.deployment_lag_offset_s)
        {
            if offset != 0.0 {
                device.lag_s = (device.lag_s + offset).max(0.0);
            }
        }
        self.misalign(&mut inputs.asymmetries, draw);
        Ok(inputs)
    }

    /// Adds `draw`'s thrust lines and fin incidences to the nominal `asymmetries`.
    fn misalign(&self, asymmetries: &mut Asymmetries, draw: &Draw) {
        let motors = draw
            .thrust_tilt_offset_rad
            .len()
            .max(draw.thrust_offset_shift_m.len());
        if motors > 0 && asymmetries.thrust.is_empty() {
            asymmetries.thrust = vec![ThrustMisalignment::default(); motors];
        }
        for (line, tilt) in asymmetries
            .thrust
            .iter_mut()
            .zip(&draw.thrust_tilt_offset_rad)
        {
            line.tilt_rad = [line.tilt_rad[0] + tilt[0], line.tilt_rad[1] + tilt[1]];
        }
        for (line, shift) in asymmetries
            .thrust
            .iter_mut()
            .zip(&draw.thrust_offset_shift_m)
        {
            line.offset_m = [line.offset_m[0] + shift[0], line.offset_m[1] + shift[1]];
        }
        for ((id, _), drawn) in self
            .built
            .fin_sets
            .iter()
            .zip(&draw.fin_incidence_offset_rad)
        {
            match asymmetries.fins.iter_mut().find(|set| set.fin_set == *id) {
                Some(set) => {
                    for (nominal, delta) in set.incidence_rad.iter_mut().zip(drawn) {
                        *nominal += delta;
                    }
                }
                None => asymmetries.fins.push(FinMisalignment {
                    fin_set: id.clone(),
                    incidence_rad: drawn.clone(),
                    slope_per_rad: Vec::new(),
                }),
            }
        }
    }

    /// Checks that `draw` has an entry for each stage, motor and recovery device, and that every
    /// entry is finite.
    fn check(&self, draw: &Draw) -> Result<(), AnalysisError> {
        let stages = self.nominal.rocket.stages.len();
        let motors = self.nominal.rocket.configurations[self.configuration]
            .motors
            .len();
        let devices = self.nominal.recovery.len();
        let lists: [(&'static str, &[f64], usize); 6] = [
            (
                "dry-mass factors, against the stages",
                &draw.dry_mass_scale,
                stages,
            ),
            (
                "center-of-mass shifts, against the stages",
                &draw.cg_shift_m,
                stages,
            ),
            (
                "impulse factors, against the motors",
                &draw.impulse_scale,
                motors,
            ),
            (
                "burn-time factors, against the motors",
                &draw.burn_time_scale,
                motors,
            ),
            (
                "ejection-delay offsets, against the motors",
                &draw.ejection_delay_offset_s,
                motors,
            ),
            (
                "deployment-lag offsets, against the recovery devices",
                &draw.deployment_lag_offset_s,
                devices,
            ),
        ];
        for (what, list, count) in lists {
            if list.len() != count {
                return Err(AnalysisError::Length {
                    what,
                    length: list.len(),
                    expected: count,
                });
            }
            if let Some(&bad) = list.iter().find(|v| !v.is_finite()) {
                return Err(AnalysisError::Domain {
                    what: "entry of a draw",
                    value: bad,
                });
            }
        }
        // An asymmetry's list is as long as the design says, or empty.
        let drawn = |what, length: usize, expected: usize| {
            if length == expected || length == 0 {
                Ok(())
            } else {
                Err(AnalysisError::Length {
                    what,
                    length,
                    expected,
                })
            }
        };
        drawn(
            "off-axis center-of-mass shifts, against the stages",
            draw.cg_lateral_shift_m.len(),
            stages,
        )?;
        drawn(
            "thrust-tilt offsets, against the motors placed",
            draw.thrust_tilt_offset_rad.len(),
            self.built.motors,
        )?;
        drawn(
            "thrust-offset shifts, against the motors placed",
            draw.thrust_offset_shift_m.len(),
            self.built.motors,
        )?;
        drawn(
            "fin-incidence lists, against the airframe's fin sets",
            draw.fin_incidence_offset_rad.len(),
            self.built.fin_sets.len(),
        )?;
        for (list, (_, count)) in draw
            .fin_incidence_offset_rad
            .iter()
            .zip(&self.built.fin_sets)
        {
            if list.len() != *count {
                return Err(AnalysisError::Length {
                    what: "a set's fin-incidence offsets, against its fins",
                    length: list.len(),
                    expected: *count,
                });
            }
        }
        let across = draw
            .cg_lateral_shift_m
            .iter()
            .chain(&draw.thrust_tilt_offset_rad)
            .chain(&draw.thrust_offset_shift_m)
            .flatten();
        let fins = draw.fin_incidence_offset_rad.iter().flatten();
        for value in across.chain(fins).copied().chain([
            draw.drag_scale,
            draw.wind_speed_scale,
            draw.wind_turn_rad,
            draw.rail_elevation_offset_rad,
            draw.rail_azimuth_offset_rad,
        ]) {
            if !value.is_finite() {
                return Err(AnalysisError::Domain {
                    what: "entry of a draw",
                    value,
                });
            }
        }
        Ok(())
    }

    /// Flies `draw` ([`MonteCarlo::inputs`]) to the ground and gives its metrics, on what the
    /// run's flights share (the module's *Speed*): as [`FlightInputs::fly`] on the same inputs,
    /// bit for bit, but without laying out the parts or building a supersonic table again. For
    /// flights drawn by hand, as a sensitivity analysis's ([`crate::sensitivity`]).
    ///
    /// # Errors
    ///
    /// As [`MonteCarlo::inputs`], and [`AnalysisError::Sim`] around the errors of
    /// [`FlightInputs::fly`].
    pub fn fly(&self, draw: &Draw) -> Result<FlightSummary, AnalysisError> {
        Ok(self
            .inputs(draw)?
            .fly_sharing(self.shared.as_ref(), |_| ())?)
    }

    /// Draws and flies sample `index` of a run seeded with `seed`. A draw that makes an input
    /// impossible, or a flight that stops with an error, is a failed sample, not an error.
    pub fn sample(&self, seed: u64, index: u64) -> Sample {
        self.sample_watched(seed, index, |_| ())
    }

    /// As [`MonteCarlo::sample`], bit for bit, showing `watch` the whole flight before all but its
    /// summary is dropped: to count something no summary holds, such as the known issues each
    /// flight meets. A failed sample has no flight to show, so `watch` isn't called.
    pub fn sample_watched(
        &self,
        seed: u64,
        index: u64,
        watch: impl FnOnce(&FlownFlight<'_>),
    ) -> Sample {
        let draw = self.draw(seed, index);
        let outcome = match self.inputs(&draw) {
            Err(error) => Outcome::Failed {
                at: FailedAt::Inputs,
                reason: error.to_string(),
            },
            Ok(inputs) => match inputs.fly_sharing(self.shared.as_ref(), watch) {
                Ok(summary) => Outcome::Flown {
                    summary: Box::new(summary),
                },
                Err(error) => Outcome::Failed {
                    at: FailedAt::Flight,
                    reason: error.to_string(),
                },
            },
        };
        Sample {
            index,
            draw,
            outcome,
        }
    }

    /// Draws sample `index` of a run seeded with `seed`, as [`MonteCarlo::sample`] does, and
    /// gives the height of its apogee above the ground, m, from a flight stopped once that apogee
    /// is decided ([`FlightInputs::apogee_height_m`]). `None` is a sample with no apogee to
    /// give. That is a draw that makes an input impossible, a flight that is refused or stops
    /// with an error before its apogee is decided, or one that reaches no apogee. The reason
    /// isn't kept: [`MonteCarlo::sample`] gives it.
    ///
    /// Use it for a run whose apogees alone are wanted. For every sample that
    /// [`MonteCarlo::sample`] flies, it is the apogee of that sample's summary, bit for bit.
    /// Where that sample fails on its way down, past its apogee and with no motor still to light,
    /// this gives the apogee it reached ([`FlightInputs::apogee_height_m`] says why).
    pub fn sample_apogee_m(&self, seed: u64, index: u64) -> Option<f64> {
        self.sample_climb(seed, index)?.apogee_m
    }

    /// As [`MonteCarlo::sample_apogee_m`], with whether the apogee is a prediction of how high the
    /// sample goes ([`Climb`]). `None` is a sample that failed: its draw makes an input
    /// impossible, or its flight is refused or stops with an error before its apogee is decided.
    /// A sample that flew and reached no apogee is a [`Climb`] with none.
    pub fn sample_climb(&self, seed: u64, index: u64) -> Option<Climb> {
        let draw = self.draw(seed, index);
        let inputs = self.inputs(&draw).ok()?;
        inputs.climb_sharing(self.shared.as_ref()).ok()
    }

    /// Flies samples `0..count` of a run seeded with `seed`, one after another.
    pub fn run(&self, seed: u64, count: u64) -> Run {
        Run {
            seed,
            samples: (0..count).map(|index| self.sample(seed, index)).collect(),
        }
    }

    /// As [`MonteCarlo::run`], with the samples spread over the threads of the current rayon
    /// pool: the global one, or one a caller's `rayon::ThreadPool::install` sets up to choose
    /// how many. The run is the same, bit for bit, whatever the number of threads.
    #[cfg(feature = "parallel")]
    pub fn run_parallel(&self, seed: u64, count: u64) -> Run {
        self.run_parallel_watched(seed, count, |_, _| ())
    }

    /// As [`MonteCarlo::run_parallel`], bit for bit, showing `watch` each flight that flew with
    /// its sample's index, as [`MonteCarlo::sample_watched`] does. The threads call it in no set
    /// order, and at the same time.
    #[cfg(feature = "parallel")]
    pub fn run_parallel_watched(
        &self,
        seed: u64,
        count: u64,
        watch: impl Fn(u64, &FlownFlight<'_>) + Sync,
    ) -> Run {
        use rayon::prelude::*;
        Run {
            seed,
            samples: (0..count)
                .into_par_iter()
                .map(|index| self.sample_watched(seed, index, |flown| watch(index, flown)))
                .collect(),
        }
    }
}

/// `motor` with its total impulse times `impulse_scale` and its burn time times
/// `burn_time_scale`: thrust `F′(t) = (k/s) F(t/s)` and propellant mass `k m_p`, with `k` and `s`
/// the two factors. The impulse is `k I` and the effective exhaust velocity `I/m_p` (the specific
/// impulse) is kept, as a motor of the same propellant burning more or less of it would; the dry
/// mass, the nozzle and the propellant's shape are kept. A column's mass is scaled; BATES grains'
/// density, so their geometry and regression are kept.
///
/// # Errors
///
/// - [`AnalysisError::Domain`] for a factor that isn't finite and positive.
/// - [`AnalysisError::Unsupported`] for a propellant model this doesn't know.
/// - As [`SolidMotor::new`].
pub fn dispersed_motor(
    motor: &SolidMotor,
    impulse_scale: f64,
    burn_time_scale: f64,
) -> Result<SolidMotor, AnalysisError> {
    for (what, value) in [
        ("impulse factor", impulse_scale),
        ("burn-time factor", burn_time_scale),
    ] {
        if !(value.is_finite() && value > 0.0) {
            return Err(AnalysisError::Domain { what, value });
        }
    }
    let curve = motor.curve();
    let thrust_scale = impulse_scale / burn_time_scale;
    let curve = ThrustCurve::new(
        curve
            .times_s()
            .iter()
            .map(|t| t * burn_time_scale)
            .collect(),
        curve.thrusts_n().iter().map(|f| f * thrust_scale).collect(),
    )?;
    let propellant = match motor.propellant() {
        Propellant::Column(column) => Propellant::Column(PropellantColumn {
            mass_kg: column.mass_kg * impulse_scale,
            ..*column
        }),
        Propellant::Grains(grains) => Propellant::Grains(BatesGrains {
            density_kg_m3: grains.density_kg_m3 * impulse_scale,
            ..*grains
        }),
        other => {
            return Err(AnalysisError::Unsupported(format!(
                "dispersing the impulse of a motor whose propellant is {other:?}"
            )));
        }
    };
    Ok(SolidMotor::new(
        curve,
        propellant,
        motor.dry(),
        motor.nozzle(),
    )?)
}

/// `rail` with its elevation and heading moved by the offsets. An elevation past vertical leans
/// the other way: `E′ = π − E`, the heading and roll turned half a turn, the same attitude
/// (`R_z(−A) R_x(E − π/2) R_z(φ)`, `hpr_core::frames::LaunchAngles`).
fn tilted(rail: Rail, elevation_offset_rad: f64, azimuth_offset_rad: f64) -> Rail {
    let mut tilted = rail;
    tilted.elevation_rad += elevation_offset_rad;
    tilted.azimuth_rad += azimuth_offset_rad;
    if tilted.elevation_rad > FRAC_PI_2 {
        tilted.elevation_rad = PI - tilted.elevation_rad;
        tilted.azimuth_rad += PI;
        tilted.roll_rad += PI;
    }
    tilted
}

/// A wind model's wind, scaled and turned: at every height the velocity is `speed_scale` times
/// the base model's, its horizontal part turned `turn_rad` clockwise seen from above. Turning
/// the velocity turns the direction the wind blows from by the same angle, so a dispersed heading
/// stays about the forecast's.
#[derive(Debug, Clone)]
pub struct DispersedWind {
    base: Arc<dyn Wind>,
    speed_scale: f64,
    turn_rad: f64,
    /// `turn_rad.sin_cos()`, taken once rather than at every call of `wind`.
    turn_sin_cos: (f64, f64),
}

impl DispersedWind {
    /// `base` scaled by `speed_scale` and turned `turn_rad` clockwise.
    ///
    /// # Errors
    ///
    /// [`AnalysisError::Domain`] for a scale that is negative or not finite, or a turn that isn't
    /// finite.
    pub fn new(
        base: Arc<dyn Wind>,
        speed_scale: f64,
        turn_rad: f64,
    ) -> Result<Self, AnalysisError> {
        if !(speed_scale.is_finite() && speed_scale >= 0.0) {
            return Err(AnalysisError::Domain {
                what: "wind-speed factor",
                value: speed_scale,
            });
        }
        if !turn_rad.is_finite() {
            return Err(AnalysisError::Domain {
                what: "wind turn (rad)",
                value: turn_rad,
            });
        }
        Ok(Self {
            base,
            speed_scale,
            turn_rad,
            turn_sin_cos: turn_rad.sin_cos(),
        })
    }
}

impl Wind for DispersedWind {
    fn wind(&self, height_msl_m: f64) -> Result<WindSample, AtmosError> {
        let mut sample = self.base.wind(height_msl_m)?;
        let v = sample.velocity_enu_m_s;
        let (sin, cos) = self.turn_sin_cos;
        // A bearing θ clockwise from north is (sin θ, cos θ) in east and north; turning it to
        // θ + δ gives these.
        sample.velocity_enu_m_s =
            DVec3::new(v.x * cos + v.y * sin, v.y * cos - v.x * sin, v.z) * self.speed_scale;
        Ok(sample)
    }

    /// The base model's turns, turned as its wind is: each level's direction turned clockwise by
    /// the turn, so a flight warns of the directions it flies ([`Wind::direction_turns`]). Each
    /// level's speed is the base table's, not scaled: whether a level is near calm, so that its
    /// reported direction means little, is a matter of what was measured there, and a dispersed
    /// speed doesn't make the measured direction any better. The warning quotes the speed the
    /// table reports.
    fn direction_turns(&self) -> Vec<DirectionTurn> {
        let map = |level: WindLevel| WindLevel {
            direction_from_rad: (level.direction_from_rad + self.turn_rad)
                .rem_euclid(std::f64::consts::TAU),
            ..level
        };
        self.base
            .direction_turns()
            .into_iter()
            .map(|turn| DirectionTurn {
                lower: map(turn.lower),
                upper: map(turn.upper),
            })
            .collect()
    }

    /// The base model's: scaling and turning a wind keeps the heights of its levels.
    fn table_heights_msl_m(&self) -> Option<[f64; 2]> {
        self.base.table_heights_msl_m()
    }

    /// Calm when the base model is, or when its factor is 0: a calm wind scaled or turned is
    /// still calm, and any wind times zero is calm.
    fn is_calm(&self) -> bool {
        self.speed_scale == 0.0 || self.base.is_calm()
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use hpr_atmos::ConstantWind;
    use hpr_core::frames::LaunchAngles;
    use hpr_core::geodesy::Geodetic;
    use hpr_design::Ignition;
    use hpr_sim::{DeviceDrag, Trigger};

    use super::*;

    pub(crate) const SEED: u64 = 20_261_001;
    /// `SeededRng::for_stream(42, &[7]).next_u64()`.
    const GOLDEN_STREAM: u64 = 2_627_254_379_500_910_771;
    /// Sample 0's drag and impulse factors with `every_dispersion()` and `SEED`, as macOS
    /// computes them: a normal deviate takes a logarithm, which another platform's library may
    /// round differently in the last bit, so these are held to 1e-14.
    const GOLDEN_DRAG: f64 = 1.012_497_722_244_850_1;
    const GOLDEN_IMPULSE: f64 = 1.020_485_907_939_679_7;

    /// The design file's spreads are six, in the units the fields take, and nothing else is
    /// scattered: the mass, drag, impulse and burn time as fractions, the rail's two angles in
    /// radians. The validation's counted run is held to this one
    /// (`hpr_validate::apogee_ranges`'s `the_spreads_are_their_sources_figures`).
    #[test]
    fn the_design_files_spreads_are_the_six_counted() {
        let spreads = Dispersion::design_file();
        spreads.validate().unwrap();
        assert_eq!(
            spreads,
            Dispersion {
                dry_mass_sd_fraction: 0.1075,
                cg_sd_m: 0.0,
                drag_sd_fraction: 0.163,
                impulse_sd_fraction: 0.0356,
                burn_time_sd_fraction: 0.092,
                ejection_delay_sd_s: 0.0,
                wind_speed_sd_fraction: 0.0,
                wind_heading_sd_rad: 0.0,
                rail_elevation_sd_rad: PI / 180.0,
                rail_azimuth_sd_rad: 5.0 * PI / 180.0,
                deployment_lag_sd_s: 0.0,
                cg_lateral_sd_m: 0.0,
                thrust_tilt_sd_rad: 0.0,
                thrust_offset_sd_m: 0.0,
                fin_incidence_sd_rad: 0.0,
            }
        );
        assert_eq!(DESIGN_FILE_SAMPLES, 1_000);
    }

    fn valetudo() -> Rocket {
        serde_json::from_str(include_str!(
            "../../../validation/designs/rocketpy-valetudo.json"
        ))
        .unwrap()
    }

    /// Valetudo in a 5 m/s wind from the west, off a 5.2 m rail at 85° heading north, with a
    /// drogue at apogee.
    pub(crate) fn nominal() -> FlightInputs {
        let site = Geodetic::from_degrees(32.99, -106.97, 1400.0).unwrap();
        let environment = Environment::standard(site)
            .unwrap()
            .with_wind(ConstantWind::new(5.0, 1.5 * PI).unwrap());
        let mut rail = Rail::vertical(5.2);
        rail.elevation_rad = 85_f64.to_radians();
        let mut inputs = FlightInputs::new(valetudo(), "example", environment, rail);
        inputs.recovery = vec![
            Device::new(
                "drogue",
                DeviceDrag::DragArea { cd_s_m2: 0.3 },
                Trigger::Apogee,
            )
            .with_lag_s(1.0),
        ];
        inputs
    }

    pub(crate) fn every_dispersion() -> Dispersion {
        Dispersion {
            dry_mass_sd_fraction: 0.02,
            cg_sd_m: 0.01,
            drag_sd_fraction: 0.05,
            impulse_sd_fraction: 0.03,
            burn_time_sd_fraction: 0.03,
            ejection_delay_sd_s: 0.5,
            wind_speed_sd_fraction: 0.2,
            wind_heading_sd_rad: 10_f64.to_radians(),
            rail_elevation_sd_rad: 1_f64.to_radians(),
            rail_azimuth_sd_rad: 2_f64.to_radians(),
            deployment_lag_sd_s: 0.3,
            cg_lateral_sd_m: 0.001,
            thrust_tilt_sd_rad: 0.1_f64.to_radians(),
            thrust_offset_sd_m: 0.0005,
            fin_incidence_sd_rad: 0.2_f64.to_radians(),
        }
    }

    /// Loft lesson L52: Loft scaled the thrust but not the propellant mass, so its dispersed
    /// motors burned with a different specific impulse. Here both scale, and the effective
    /// exhaust velocity `I/m_p` is the nominal motor's.
    #[test]
    fn impulse_dispersion_preserves_specific_impulse() {
        let nominal = nominal();
        let motor = &nominal.rocket.configurations[0].motors[0].motor.clone();
        let impulse = motor.curve().total_impulse_ns();
        let exhaust = impulse / motor.propellant_initial_mass_kg();
        let burn = motor.curve().burn_time_s();
        for (k, s) in [(1.1, 1.0), (0.9, 1.2), (1.05, 0.8)] {
            let dispersed = dispersed_motor(motor, k, s).unwrap();
            let new_impulse = dispersed.curve().total_impulse_ns();
            let new_exhaust = new_impulse / dispersed.propellant_initial_mass_kg();
            assert!((new_impulse / impulse - k).abs() < 1e-14, "{k} {s}");
            assert!((new_exhaust / exhaust - 1.0).abs() < 1e-14, "{k} {s}");
            assert!(
                (dispersed.curve().burn_time_s() / burn - s).abs() < 1e-12,
                "{k} {s}"
            );
            assert_eq!(dispersed.dry(), motor.dry());
        }
        // And in a run: every sample's motor keeps it.
        let run = MonteCarlo::new(nominal, every_dispersion()).unwrap();
        for index in 0..20 {
            let draw = run.draw(SEED, index);
            let inputs = run.inputs(&draw).unwrap();
            let flown = &inputs.rocket.configurations[0].motors[0].motor;
            let flown_exhaust =
                flown.curve().total_impulse_ns() / flown.propellant_initial_mass_kg();
            assert!((flown_exhaust / exhaust - 1.0).abs() < 1e-14);
            // Each factor where it belongs: swapped, `I/m_p` would still hold.
            let flown_impulse = flown.curve().total_impulse_ns() / impulse;
            let flown_burn = flown.curve().burn_time_s() / burn;
            assert!((flown_impulse - draw.impulse_scale[0]).abs() < 1e-14);
            assert!((flown_burn - draw.burn_time_scale[0]).abs() < 1e-12);
            assert_ne!(draw.impulse_scale[0], draw.burn_time_scale[0]);
        }
        // A motor known only by its envelope holds its propellant as a column; its mass scales.
        let column =
            SolidMotor::from_envelope(motor.curve().clone(), 0.075, 0.6, 2.0, 3.5).unwrap();
        assert!(matches!(column.propellant(), Propellant::Column(_)));
        let heavier = dispersed_motor(&column, 1.2, 0.9).unwrap();
        assert!((heavier.propellant_initial_mass_kg() / 2.0 - 1.2).abs() < 1e-15);
        assert_eq!(heavier.dry(), column.dry());
        let ratio = |m: &SolidMotor| m.curve().total_impulse_ns() / m.propellant_initial_mass_kg();
        assert!((ratio(&heavier) / ratio(&column) - 1.0).abs() < 1e-14);
        // A factor at or below zero is refused.
        for bad in [0.0, -0.1, f64::NAN] {
            assert!(matches!(
                dispersed_motor(motor, bad, 1.0),
                Err(AnalysisError::Domain {
                    what: "impulse factor",
                    ..
                })
            ));
            assert!(matches!(
                dispersed_motor(motor, 1.0, bad),
                Err(AnalysisError::Domain {
                    what: "burn-time factor",
                    ..
                })
            ));
        }
    }

    /// Loft lesson L53: Loft drew every sample from one stream, so adding a draw reshuffled every
    /// later sample and parallel runs weren't reproducible. Here sample `k` is the same whatever
    /// the run's length or thread count, and turning another dispersion on leaves its draws.
    #[test]
    fn sample_k_independent_of_n_and_thread_count() {
        let run = MonteCarlo::new(nominal(), every_dispersion()).unwrap();
        let short = run.run(SEED, 3);
        let long = run.run(SEED, 6);
        assert_eq!(short.samples[..], long.samples[..3]);
        assert_eq!(run.sample(SEED, 4), long.samples[4]);
        assert!(short.failed().next().is_none());
        // Another seed, other samples.
        assert_ne!(run.draw(SEED + 1, 0), run.draw(SEED, 0));
        // Each input has its own stream: with the drag dispersion off, the rest draw the same.
        let without_drag = MonteCarlo::new(
            nominal(),
            Dispersion {
                drag_sd_fraction: 0.0,
                ..every_dispersion()
            },
        )
        .unwrap();
        let (all, some) = (run.draw(SEED, 2), without_drag.draw(SEED, 2));
        assert_eq!(some.drag_scale, 1.0);
        assert_eq!(
            Draw {
                drag_scale: 1.0,
                ..all.clone()
            },
            some
        );
        // The run's first samples are a shorter run's, but one shared stream would give that
        // too: what a shared stream can't give is sample 4 flown on its own, above, or the same
        // draws with the drag dispersion off.
        #[cfg(feature = "parallel")]
        for threads in [1, 2, 5] {
            let pool = rayon::ThreadPoolBuilder::new()
                .num_threads(threads)
                .build()
                .unwrap();
            assert_eq!(
                pool.install(|| run.run_parallel(SEED, 6)),
                long,
                "{threads}"
            );
        }
    }

    /// A watcher sees each flight that flew once, whole, with its own sample's inputs and summary,
    /// and none that failed, and the run it watches is the unwatched one, bit for bit.
    #[test]
    fn a_watcher_sees_each_flight_that_flew_and_changes_none() {
        // A 60% mass spread draws a negative mass now and then: those samples fail.
        let run = MonteCarlo::new(
            nominal(),
            Dispersion {
                dry_mass_sd_fraction: 0.6,
                impulse_sd_fraction: 0.03,
                ..Dispersion::default()
            },
        )
        .unwrap();
        let plain = run.run(SEED, 16);
        let flown: Vec<u64> = (0..16)
            .filter(|&k| plain.samples[k as usize].summary().is_some())
            .collect();
        assert!(!flown.is_empty() && flown.len() < 16, "{flown:?}");
        let check = |index: u64, flight: &FlownFlight<'_>| {
            let sample = &plain.samples[index as usize];
            assert_eq!(Some(flight.summary), sample.summary(), "sample {index}");
            let inputs = run.inputs(&sample.draw).unwrap();
            assert_eq!(flight.inputs.rocket, inputs.rocket, "sample {index}");
            assert_eq!(
                flight
                    .metrics
                    .summary(flight.result, &inputs.environment)
                    .unwrap(),
                *flight.summary,
                "sample {index}"
            );
            assert_eq!(flight.simulation.rail(), inputs.rail, "sample {index}");
        };
        let mut seen = Vec::new();
        for (index, sample) in (0_u64..).zip(&plain.samples) {
            let watched = run.sample_watched(SEED, index, |flight| {
                check(index, flight);
                seen.push(index);
            });
            assert_eq!(&watched, sample, "sample {index}");
        }
        assert_eq!(seen, flown);
        #[cfg(feature = "parallel")]
        {
            let seen = std::sync::Mutex::new(Vec::new());
            let watched = run.run_parallel_watched(SEED, 16, |index, flight| {
                check(index, flight);
                seen.lock().unwrap().push(index);
            });
            assert_eq!(watched, plain);
            let mut seen = seen.into_inner().unwrap();
            seen.sort_unstable();
            assert_eq!(seen, flown);
        }
    }

    /// One cause is one group, whatever value each sample drew: a 60% mass spread's negative
    /// masses all fail the same way, each stating its own mass. A run of samples that failed two
    /// ways, or in two places, keeps them apart.
    #[test]
    fn failures_are_grouped_by_cause_not_by_the_value_drawn() {
        let run = MonteCarlo::new(
            nominal(),
            Dispersion {
                dry_mass_sd_fraction: 0.6,
                ..Dispersion::default()
            },
        )
        .unwrap()
        .run(SEED, 40);
        let reasons: Vec<&String> = run
            .failed()
            .map(|sample| match &sample.outcome {
                Outcome::Failed { reason, .. } => reason,
                Outcome::Flown { .. } => unreachable!("filtered on failure"),
            })
            .collect();
        assert!(reasons.len() > 1, "{}", reasons.len());
        assert_ne!(reasons[0], reasons[1]);
        let causes = run.failure_causes();
        assert_eq!(causes.len(), 1, "{causes:?}");
        assert_eq!(causes[0].count, reasons.len());
        assert_eq!(&causes[0].reason, reasons[0]);
        assert_eq!(causes[0].first_index, run.failed().next().unwrap().index);

        // Two causes and two places, in the order each first came.
        let failed = |index: u64, at: FailedAt, reason: &str| Sample {
            index,
            outcome: Outcome::Failed {
                at,
                reason: reason.to_owned(),
            },
            ..run.samples[0].clone()
        };
        let mixed = Run {
            seed: SEED,
            samples: vec![
                failed(0, FailedAt::Flight, "mass is outside its domain: -0.04"),
                failed(1, FailedAt::Inputs, "mass is outside its domain: -0.5"),
                failed(2, FailedAt::Flight, "stage 1's mass: -0.25"),
                failed(3, FailedAt::Flight, "mass is outside its domain: -1.25e-3"),
                failed(4, FailedAt::Flight, "stage 2's mass: -0.25"),
            ],
        };
        let causes: Vec<(FailedAt, usize, u64)> = mixed
            .failure_causes()
            .into_iter()
            .map(|cause| (cause.at, cause.count, cause.first_index))
            .collect();
        assert_eq!(
            causes,
            [
                (FailedAt::Flight, 2, 0),
                (FailedAt::Inputs, 1, 1),
                (FailedAt::Flight, 1, 2),
                (FailedAt::Flight, 1, 4),
            ]
        );
        for (reason, key) in [
            ("a mass of 0.5.", "a mass of #."),
            ("a mass of 5.", "a mass of 5."),
            ("1e-7 kg, row 12", "# kg, row 12"),
            ("-3 of 4 at 2.5 m/s", "-3 of 4 at # m/s"),
            ("5 elements", "5 elements"),
            (
                "mass is outside its domain: -1",
                "mass is outside its domain: #",
            ),
            (
                "mass is outside its domain: 0",
                "mass is outside its domain: #",
            ),
            ("no motor in mount 2: 3", "no motor in mount 2: 3"),
            ("no number", "no number"),
        ] {
            assert_eq!(without_values(reason), key);
        }
    }

    /// A rocket too heavy for its motor runs without an error and never leaves the rail: it isn't
    /// among the failed, and is counted on its own.
    #[test]
    fn samples_that_never_left_the_rail_are_counted() {
        let grounded = |termination: Termination| {
            let run = MonteCarlo::new(nominal(), Dispersion::default())
                .unwrap()
                .run(SEED, 1);
            let mut sample = run.samples[0].clone();
            let Outcome::Flown { summary } = &mut sample.outcome else {
                panic!("the nominal flight failed: {sample:?}")
            };
            summary.termination = termination;
            sample
        };
        // It never climbed, so it has no apogee either.
        let stayed = |termination: Termination| {
            let mut sample = grounded(termination);
            if let Outcome::Flown { summary } = &mut sample.outcome {
                summary.apogee = None;
            }
            sample
        };
        let mut failed = grounded(Termination::GroundHit);
        failed.outcome = Outcome::Failed {
            at: FailedAt::Flight,
            reason: "a mass".to_owned(),
        };
        let run = Run {
            seed: SEED,
            samples: vec![
                grounded(Termination::GroundHit),
                stayed(Termination::NoLiftoff),
                failed,
                stayed(Termination::StalledOnRail),
                grounded(Termination::Separated),
                grounded(Termination::TimeCap),
            ],
        };
        assert_eq!(run.never_left_the_rail(), 2);
        assert_eq!(run.failed().count(), 1);
    }

    /// Loft lesson L54: Loft dropped impossible samples silently and computed its probabilities
    /// over the survivors. Here a sample whose draw the flight refuses is kept as failed, with
    /// its reason, and the apogee's distribution counts it as tried with no value.
    #[test]
    fn failed_samples_are_counted_and_reported() {
        // A 60% mass spread draws a negative mass now and then.
        let run = MonteCarlo::new(
            nominal(),
            Dispersion {
                dry_mass_sd_fraction: 0.6,
                ..Dispersion::default()
            },
        )
        .unwrap()
        .run(SEED, 16);
        let failed: Vec<&Sample> = run.failed().collect();
        assert!(!failed.is_empty() && failed.len() < 16, "{}", failed.len());
        for sample in &failed {
            assert!(sample.draw.dry_mass_scale[0] < 0.0, "{sample:?}");
            let Outcome::Failed { at, reason } = &sample.outcome else {
                unreachable!("filtered on failure")
            };
            assert_eq!(*at, FailedAt::Flight);
            assert!(reason.contains("mass"), "{reason}");
        }
        let apogee = run.apogee().unwrap();
        assert_eq!(apogee.attempted(), 16);
        let failed_count = failed.len();
        assert_eq!(apogee.missing(), failed.len());
        // A share over every sample tried, bounded by the failures both ways.
        let share = apogee.share_at_least(0.0).unwrap().unwrap();
        assert_eq!(share.low, (16 - failed_count) as f64 / 16.0);
        assert_eq!(share.high, 1.0);
        // The landings likewise: every flown sample's point, in order, the failures missing.
        let landing = run.landing().unwrap();
        assert_eq!((landing.attempted(), landing.missing()), (16, failed_count));
        let mut points: Vec<[f64; 2]> = run
            .samples
            .iter()
            .filter_map(Sample::summary)
            .map(|summary| {
                let landing = summary.landing.as_ref().unwrap();
                [landing.east_m, landing.north_m]
            })
            .collect();
        points.sort_by(|p, q| p[0].total_cmp(&q[0]).then(p[1].total_cmp(&q[1])));
        assert_eq!(landing.points(), points.as_slice());
        // A draw that leaves a motor with no impulse fails before it flies.
        let run = MonteCarlo::new(
            nominal(),
            Dispersion {
                impulse_sd_fraction: 1.0,
                ..Dispersion::default()
            },
        )
        .unwrap()
        .run(SEED, 16);
        let failed: Vec<&Sample> = run.failed().collect();
        assert!(
            !failed.is_empty(),
            "no impulse factor at or below zero in 16"
        );
        for sample in failed {
            assert!(sample.draw.impulse_scale[0] <= 0.0, "{sample:?}");
            assert!(
                matches!(&sample.outcome, Outcome::Failed { at: FailedAt::Inputs, reason }
                    if reason.contains("impulse factor")),
                "{sample:?}"
            );
        }
    }

    /// A flight stopped at its apogee ([`MonteCarlo::sample_apogee_m`]) gives the apogee of the
    /// same flight flown to the ground ([`MonteCarlo::sample`]), bit for bit, and a sample that
    /// fails or reaches no apogee gives none either way. Over runs that hold every case: all
    /// flown; a flight the simulator refuses (a negative mass); a draw refused before it flies
    /// (no impulse); a rocket so heavy that some of its flights reach no apogee; and a stack
    /// that comes apart on its way up, whose apogee is the nose's part's and whose flight is
    /// flown to its end, as nothing can stop it sooner.
    #[test]
    fn a_flight_stopped_at_its_apogee_gives_the_apogee_of_the_flight_flown_to_the_ground() {
        let flown_m = |sample: &Sample| {
            sample
                .summary()
                .and_then(|summary| summary.apogee.as_ref())
                .map(|apogee| apogee.height_above_ground_m)
        };
        let compare = |name: &str, run: &MonteCarlo, count: u64| -> (usize, Vec<Sample>) {
            let samples: Vec<Sample> = (0..count).map(|index| run.sample(SEED, index)).collect();
            for sample in &samples {
                assert_eq!(
                    run.sample_apogee_m(SEED, sample.index).map(f64::to_bits),
                    flown_m(sample).map(f64::to_bits),
                    "{name}, sample {}",
                    sample.index
                );
                // And whether that apogee is a prediction, as the whole flight's summary says.
                assert_eq!(
                    run.sample_climb(SEED, sample.index),
                    sample.summary().map(Climb::of),
                    "{name}, sample {}",
                    sample.index
                );
            }
            let with = samples.iter().filter(|s| flown_m(s).is_some()).count();
            (with, samples)
        };
        let failed_at = |samples: &[Sample], at: FailedAt| {
            samples
                .iter()
                .filter(
                    |s| matches!(&s.outcome, Outcome::Failed { at: where_, .. } if *where_ == at),
                )
                .count()
        };

        let run = MonteCarlo::new(nominal(), every_dispersion()).unwrap();
        let (with, _) = compare("every dispersion", &run, 24);
        assert_eq!(with, 24);

        let spread = |dispersion: Dispersion| MonteCarlo::new(nominal(), dispersion).unwrap();
        let run = spread(Dispersion {
            dry_mass_sd_fraction: 0.6,
            ..Dispersion::default()
        });
        let (with, samples) = compare("a negative mass", &run, 16);
        let refused = failed_at(&samples, FailedAt::Flight);
        assert!(
            refused > 0 && with == 16 - refused,
            "{refused} of 16, {with}"
        );

        let run = spread(Dispersion {
            impulse_sd_fraction: 1.0,
            ..Dispersion::default()
        });
        let (with, samples) = compare("no impulse", &run, 16);
        let refused = failed_at(&samples, FailedAt::Inputs);
        assert!(
            refused > 0 && with == 16 - refused,
            "{refused} of 16, {with}"
        );

        // Valetudo at 40 kg without its motor: about one flight in ten never leaves the pad.
        let mut heavy = nominal();
        heavy.rocket.stages[0].overrides.mass_kg = Some(40.0);
        let run = MonteCarlo::new(heavy, Dispersion::design_file()).unwrap();
        let (with, samples) = compare("too heavy for its motor", &run, 64);
        assert_eq!(failed_at(&samples, FailedAt::Flight), 0);
        assert!(with > 32 && with < 64, "{with} of 64 reached an apogee");

        // Two stages, both motors lit at launch, parted 1 s after the booster's burnout, on the
        // way up with nothing left to burn: the stack has no apogee of its own, and the summary
        // gives the apogee of the part that keeps the nose.
        let staged = staged(
            Trigger::Burnout {
                motor: 0,
                delay_s: 1.0,
            },
            Trigger::Apogee,
        );
        let whole = staged.fly().unwrap();
        assert_eq!(whole.termination, hpr_sim::Termination::Separated);
        let apogee = whole.apogee.as_ref().unwrap();
        assert_eq!(
            staged.apogee_height_m().unwrap().map(f64::to_bits),
            Some(apogee.height_above_ground_m.to_bits())
        );
        let run = MonteCarlo::new(
            staged,
            Dispersion {
                dry_mass_sd_fraction: 0.02,
                drag_sd_fraction: 0.05,
                ..Dispersion::default()
            },
        )
        .unwrap();
        let (with, _) = compare("parted on its way up", &run, 8);
        assert_eq!(with, 8);
    }

    /// Whether each sample is unstable under power, and whether a motor lights after its apogee,
    /// come out of the flight stopped at its apogee as out of the flight flown to the ground. Two
    /// runs that hold both answers: a rocket whose fins are cut until its static margin is about
    /// a tenth of a caliber, so that the scattered mass makes some flights unstable; and a stack
    /// whose upper motor lights by the clock near its first apogee, before it in some flights and
    /// after it in others.
    #[test]
    fn a_climb_says_whether_its_apogee_is_a_prediction_as_the_whole_flight_does() {
        let both = |name: &str, run: &MonteCarlo, count: u64, of: fn(&Climb) -> bool| {
            let mut marked = 0;
            for index in 0..count {
                let whole = run.sample(SEED, index);
                let climb = run.sample_climb(SEED, index).unwrap();
                assert_eq!(Climb::of(whole.summary().unwrap()), climb, "{name} {index}");
                assert!(climb.apogee_m.is_some(), "{name} {index}");
                assert_eq!(climb.predicted_apogee_m().is_none(), of(&climb), "{name}");
                marked += usize::from(of(&climb));
            }
            assert!(
                marked > 0 && marked < count as usize,
                "{name}: {marked} of {count}"
            );
        };

        let mut rocket: serde_json::Value = serde_json::from_str(include_str!(
            "../../../validation/designs/synthetic-54mm-three-fin.json"
        ))
        .unwrap();
        // Every fin's span at 0.74 of the design's.
        fn cut(value: &mut serde_json::Value) {
            match value {
                serde_json::Value::Object(fields) => {
                    for (name, field) in fields {
                        match field.as_f64() {
                            Some(span_m) if name == "span_m" => *field = (0.74 * span_m).into(),
                            _ => cut(field),
                        }
                    }
                }
                serde_json::Value::Array(items) => items.iter_mut().for_each(cut),
                _ => {}
            }
        }
        cut(&mut rocket);
        let rocket: Rocket = serde_json::from_value(rocket).unwrap();
        let configuration = rocket.configurations[0].id.clone();
        let short = FlightInputs::new(
            rocket,
            &configuration,
            nominal().environment,
            Rail::vertical(3.0),
        );
        let run = MonteCarlo::new(short, Dispersion::design_file()).unwrap();
        both("short fins", &run, 40, |climb| climb.unstable);

        // Unparted and with no recovery: the clock lights the upper motor on the whole stack.
        let mut late = staged(Trigger::Apogee, Trigger::Apogee);
        late.recovery.clear();
        late.separations.clear();
        late.rocket.configurations[0].motors[1].ignition = Ignition::Time { time_s: 16.0 };
        let run = MonteCarlo::new(late, Dispersion::design_file()).unwrap();
        both("lit near the apogee", &run, 40, |climb| {
            climb.motor_lit_after_apogee
        });
    }

    /// The two-stage rocket of the tests below, both motors lit at launch, parted at `trigger`
    /// with a parachute at its apogee on the part that keeps the nose, and `booster` on the
    /// booster.
    fn staged(trigger: Trigger, booster: Trigger) -> FlightInputs {
        let two_stage: Rocket = serde_json::from_str(include_str!(
            "../../../validation/designs/synthetic-two-stage-75mm-54mm.json"
        ))
        .unwrap();
        let mut staged = FlightInputs::new(
            two_stage,
            "j760-i175",
            nominal().environment,
            Rail::vertical(3.0),
        );
        let chute = |name: &str, body: usize, trigger: Trigger| {
            Device::new(name, DeviceDrag::DragArea { cd_s_m2: 0.5 }, trigger).on_body(body)
        };
        staged.recovery = vec![
            chute("nose", 0, Trigger::Apogee),
            chute("booster", 1, booster),
        ];
        staged.separations = vec![Separation {
            trigger,
            after_stage: 0,
            drops_burning: false,
        }];
        staged
    }

    /// The one place the two ways differ, and which way (the decision record ADR-391): a flight
    /// that stops with an error after its stack's apogee. Here the booster's parachute never
    /// opens, so the booster reaches the ground with nothing open and the flight is refused
    /// there. Parted 30 s after the booster's burnout, past the apogee, the flight flown to the
    /// ground fails and the flight stopped at its apogee gives the apogee it reached. Parted 1 s
    /// after the burnout, on the way up, the stack has no apogee of its own to stop at: the
    /// flight is flown to its end and fails both ways.
    #[test]
    fn a_flight_that_fails_on_its_way_down_keeps_the_apogee_it_reached() {
        let never = Trigger::Time { time_s: 5000.0 };
        let parted = |delay_s: f64| Trigger::Burnout { motor: 0, delay_s };
        let down = staged(parted(30.0), never);
        let error = down.fly().unwrap_err();
        assert!(
            error.to_string().contains("no device open"),
            "the flight failed for another reason: {error}"
        );
        // The apogee the stack reaches is that of the same rocket with the booster's parachute
        // opening, which lands: the parachute opens after the split, after the apogee.
        let lands = staged(parted(30.0), Trigger::Apogee).fly().unwrap();
        let apogee_m = lands.apogee.unwrap().height_above_ground_m;
        assert_eq!(
            down.apogee_height_m().unwrap().map(f64::to_bits),
            Some(apogee_m.to_bits())
        );
        let run = MonteCarlo::new(down, Dispersion::default()).unwrap();
        assert!(matches!(
            run.sample(SEED, 0).outcome,
            Outcome::Failed {
                at: FailedAt::Flight,
                ..
            }
        ));
        assert_eq!(run.sample_apogee_m(SEED, 0), Some(apogee_m));

        let up = staged(parted(1.0), never);
        let error = up.fly().unwrap_err();
        assert!(error.to_string().contains("no device open"), "{error}");
        assert_eq!(
            up.apogee_height_m().unwrap_err().to_string(),
            error.to_string()
        );
        let run = MonteCarlo::new(up, Dispersion::default()).unwrap();
        assert_eq!(run.sample_apogee_m(SEED, 0), None);

        // The first flight again, but its upper motor waits on the clock: it hasn't lit when the
        // split comes, under the nose's parachute, and the flight is refused there. The motor could
        // still have taken the rocket higher, so the first peak is no answer, and the flight fails
        // both ways.
        let mut waits = staged(parted(30.0), never);
        waits.rocket.configurations[0].motors[1].ignition = Ignition::Time { time_s: 4000.0 };
        let error = waits.fly().unwrap_err();
        assert!(
            error.to_string().contains("after a recovery device opened"),
            "{error}"
        );
        assert_eq!(waits.climb().unwrap_err().to_string(), error.to_string());
    }

    /// A stack that parts at its apogee, with nothing left to burn, gives the same apogee
    /// stopped there as flown to the ground.
    #[test]
    fn a_stack_parted_at_its_apogee_gives_the_same_apogee_both_ways() {
        let at_apogee = staged(Trigger::Apogee, Trigger::Apogee);
        let whole = at_apogee.fly().unwrap();
        assert_eq!(whole.termination, hpr_sim::Termination::Separated);
        let apogee_m = whole.apogee.unwrap().height_above_ground_m;
        assert_eq!(
            at_apogee.apogee_height_m().unwrap().map(f64::to_bits),
            Some(apogee_m.to_bits())
        );
    }

    /// The watcher stops the flight: a flight with a descent ahead of it ends at the first step
    /// after its apogee, with the watcher's own stop and the apogee in hand, and the summary's
    /// apogee is that height. Left to run on, the test would see the flight end on the ground.
    #[test]
    fn the_apogee_watcher_stops_a_flight_at_the_first_step_after_its_apogee() {
        // The watcher, the steps it was offered, and how many it had been offered when the
        // apogee's event came.
        struct Steps<'a>(ToApogee<'a>, u64, Option<u64>);
        impl Observer for Steps<'_> {
            fn step(&mut self, step: &dyn FlightStep) -> Result<(), SimError> {
                self.1 += 1;
                self.0.step(step)
            }
            fn event(&mut self, event: &FlightEvent) {
                if event.kind == EventKind::Apogee {
                    self.2 = Some(self.1);
                }
                self.0.event(event);
            }
        }
        let inputs = nominal();
        let mut metrics = FlightMetrics::new();
        let mut watcher = Steps(ToApogee::new(&mut metrics, 0), 0, None);
        let stop = inputs.simulation().unwrap().run(&mut watcher);
        assert!(stop.is_err(), "the flight ran on to its end");
        assert!(watcher.0.past_apogee);
        assert_eq!((watcher.0.unlit, watcher.0.lit_after_apogee), (0, false));
        let (apogee_m, steps_to_apogee) = (watcher.0.apogee_m.unwrap(), watcher.1);
        // The first step offered after the apogee's event is the one refused.
        assert_eq!(watcher.2, Some(steps_to_apogee - 1));

        let mut whole = FlightMetrics::new();
        let result = inputs.simulation().unwrap().run(&mut whole).unwrap();
        let summary = whole.summary(&result, &inputs.environment).unwrap();
        let apogee = summary.apogee.unwrap();
        assert_eq!(apogee_m.to_bits(), apogee.height_above_ground_m.to_bits());
        assert_eq!(inputs.apogee_height_m().unwrap(), Some(apogee_m));
        // The descent under the drogue is most of the flight's time and a good share of its
        // steps: none of them is taken.
        assert!(result.final_sample.time_s > 3.0 * apogee.time_s);
        let steps = result.stats.accepted_steps;
        assert!(
            steps_to_apogee < steps && steps_to_apogee * 10 > steps,
            "{steps_to_apogee} of {steps} steps"
        );
    }

    /// Loft lesson L55: Loft drew wind and rail bearings uniformly at random, throwing the
    /// forecast heading away. Here the wind turns about the nominal direction, and the rail about
    /// its nominal heading, by normal deviates of the standard deviation asked for.
    #[test]
    fn wind_heading_dispersed_about_nominal() {
        let sd = 10_f64.to_radians();
        let run = MonteCarlo::new(
            nominal(),
            Dispersion {
                wind_heading_sd_rad: sd,
                rail_azimuth_sd_rad: sd,
                ..Dispersion::default()
            },
        )
        .unwrap();
        let n = 2000;
        let mut from = Vec::with_capacity(n);
        let mut headings = Vec::with_capacity(n);
        for index in 0..n as u64 {
            let inputs = run.inputs(&run.draw(SEED, index)).unwrap();
            let wind = inputs
                .environment
                .wind
                .wind(1500.0)
                .unwrap()
                .velocity_enu_m_s;
            // The direction it blows from, clockwise from north, about the nominal west (270°).
            let bearing = (-wind.x).atan2(-wind.y);
            from.push(bearing.rem_euclid(2.0 * PI) - 1.5 * PI);
            assert!((wind.truncate().length() - 5.0).abs() < 1e-12);
            headings.push(inputs.rail.azimuth_rad);
        }
        for turns in [from, headings] {
            let d = Distribution::new(turns, n).unwrap();
            let (mean, spread) = (d.mean().unwrap(), d.standard_deviation().unwrap());
            // Within four standard errors of 0 and of the deviation asked for.
            assert!(mean.abs() < 4.0 * sd / (n as f64).sqrt(), "{mean}");
            assert!(
                (spread / sd - 1.0).abs() < 4.0 / (2.0 * (n as f64 - 1.0)).sqrt(),
                "{spread}"
            );
        }
    }

    /// Loft lesson L96: the same seed gives the same samples, and no dispersion gives the
    /// nominal flight in every sample, so a spread of exactly zero.
    #[test]
    fn zero_dispersion_reproduces_nominal_flight() {
        let nominal_flight = nominal().fly().unwrap();
        let run = MonteCarlo::new(nominal(), Dispersion::default())
            .unwrap()
            .run(SEED, 3);
        for sample in &run.samples {
            assert_eq!(sample.summary(), Some(&nominal_flight));
        }
        let apogee = run.apogee().unwrap();
        let nominal_apogee = nominal_flight.apogee.unwrap().height_above_ground_m;
        assert_eq!(apogee.mean(), Some(nominal_apogee));
        assert_eq!(apogee.standard_deviation(), Some(0.0));
        // The same seed, the same run, to the bit; it serializes and reads back whole.
        let dispersed = MonteCarlo::new(nominal(), every_dispersion()).unwrap();
        let first = dispersed.run(SEED, 2);
        assert_eq!(first, dispersed.run(SEED, 2));
        let json = serde_json::to_string(&first).unwrap();
        assert_eq!(serde_json::from_str::<Run>(&json).unwrap(), first);
    }

    /// Valetudo's motor at four times its impulse in a quarter of its time takes it past Mach
    /// 1.2, where its flights need the supersonic table: the samples build the nominal's and
    /// share it, and each flies as the same inputs flown alone, on a table of their own, bit for
    /// bit.
    #[test]
    fn samples_share_the_nominal_table_and_fly_as_alone() {
        let mut inputs = nominal();
        let mounted = &mut inputs.rocket.configurations[0].motors[0];
        mounted.motor = dispersed_motor(&mounted.motor, 4.0, 0.25).unwrap();
        let monte_carlo = MonteCarlo::new(inputs, every_dispersion()).unwrap();
        let tables = &monte_carlo.shared.as_ref().unwrap().tables;
        assert!(!tables.supersonic_table_built());
        assert!(monte_carlo.sample(SEED, 0).summary().is_some());
        // The sample built the nominal's table.
        assert!(tables.supersonic_table_built());
        let table = tables.supersonic_body().unwrap();
        for index in 0..2 {
            let draw = monte_carlo.draw(SEED, index);
            let alone = monte_carlo.inputs(&draw).unwrap();
            assert!(alone.simulation().unwrap().share_supersonic_table(tables));
            let flight = alone.fly().unwrap();
            // The table carries the flow at the flight's peak, so it shapes the flight.
            let max_mach = flight.max_mach.as_ref().unwrap().value;
            assert!(table.weight(max_mach) > 0.0, "Mach {max_mach}");
            assert_eq!(monte_carlo.sample(SEED, index).summary(), Some(&flight));
            assert_eq!(monte_carlo.fly(&draw).unwrap(), flight);
        }
        // A fresh run on two and five threads, whose flights build the shared table on whichever
        // thread first needs it, is the run flown on one.
        #[cfg(feature = "parallel")]
        {
            let run = monte_carlo.run(SEED, 3);
            for threads in [2, 5] {
                let fresh =
                    MonteCarlo::new(monte_carlo.nominal().clone(), every_dispersion()).unwrap();
                let pool = rayon::ThreadPoolBuilder::new()
                    .num_threads(threads)
                    .build()
                    .unwrap();
                assert_eq!(
                    pool.install(|| fresh.run_parallel(SEED, 3)),
                    run,
                    "{threads}"
                );
            }
        }
    }

    /// [`FlightInputs::simulation_relaying`] on a layout of the nominal design flies as
    /// [`FlightInputs::simulation`] does, bit for bit, for three designs: the design itself; the
    /// design with its motor scaled, as a fit's flights are; and a design with a longer nose,
    /// which is laid out from the start (with the parts kept, it would fly the shorter nose).
    #[test]
    fn a_relayed_simulation_flies_as_one_laid_out_from_the_start() {
        // Debug prints each number to the digits that give it back, and a zero's sign.
        let flown = |inputs: &FlightInputs, simulation: Simulation| {
            format!("{:?}", inputs.fly_on(simulation, |_| ()).unwrap())
        };
        let base = nominal();
        let laid_out = base.rocket.lay_out().unwrap();
        let mut scaled = base.clone();
        let mounted = &mut scaled.rocket.configurations[0].motors[0];
        mounted.motor = dispersed_motor(&mounted.motor, 1.05, 0.9).unwrap();
        let json = include_str!("../../../validation/designs/rocketpy-valetudo.json");
        let longer_nose = json.replacen("\"length_m\": 0.274,", "\"length_m\": 0.3,", 1);
        assert_ne!(longer_nose, json);
        let mut longer = base.clone();
        longer.rocket = serde_json::from_str(&longer_nose).unwrap();
        let alone = flown(&base, base.simulation().unwrap());
        assert_ne!(flown(&scaled, scaled.simulation().unwrap()), alone);
        assert_ne!(flown(&longer, longer.simulation().unwrap()), alone);
        for inputs in [&base, &scaled, &longer] {
            assert_eq!(
                flown(inputs, inputs.simulation_relaying(&laid_out).unwrap()),
                flown(inputs, inputs.simulation().unwrap()),
            );
        }
    }

    /// A stage whose overrides leave its parts in place (ADR-340) disperses as any other: its
    /// mass and inertia scale together and a moved center keeps the inertia about it. Without the
    /// stated inertia, the parts' inertia would stay as it was under the new mass, and gain the
    /// parallel-axis term of the move.
    #[test]
    fn a_stage_with_its_parts_in_place_disperses_as_any_other() {
        let mut base = nominal();
        let stage = &mut base.rocket.stages[0];
        stage.override_rule = hpr_design::StageOverrideRule::PartsInPlace;
        // Valetudo's design states its stage's inertia, which the dispersion scales under
        // either rule: without it, the stage's parts carry the inertia.
        stage.overrides.inertia = None;
        stage.overrides.cg_aft_m = Some(0.9);
        let run = MonteCarlo::new(base, every_dispersion()).unwrap();
        let draw = run.draw(SEED, 1);
        assert!((draw.dry_mass_scale[0] - 1.0).abs() > 1e-3, "{draw:?}");
        assert!(draw.cg_shift_m[0].abs() > 1e-4, "{draw:?}");
        let before = run.nominal().rocket.layout().unwrap().stages[0].mass;
        let after = run.inputs(&draw).unwrap().rocket.layout().unwrap().stages[0].mass;
        let mass = after.mass_kg / before.mass_kg;
        assert!((mass - draw.dry_mass_scale[0]).abs() < 1e-14, "{mass}");
        let shift = before.cg_m.z - after.cg_m.z;
        assert!((shift - draw.cg_shift_m[0]).abs() < 1e-14, "{shift}");
        for (a, b) in after
            .inertia_kg_m2
            .to_cols_array()
            .iter()
            .zip(before.inertia_kg_m2.to_cols_array())
        {
            assert!(
                (a - b * draw.dry_mass_scale[0]).abs() <= 1e-14 * b.abs(),
                "{a} {b}"
            );
        }
    }

    /// A mass factor set by hand scales a stage's mass without motors and its inertia by the
    /// factor and leaves its center where it was; a factor of 1 changes nothing; a factor that
    /// isn't finite and positive is refused.
    #[test]
    fn a_mass_factor_set_by_hand_scales_the_mass_and_its_inertia() {
        let rocket = nominal().rocket;
        let before = rocket.layout().unwrap();
        let heavier = dry_mass_scaled(&rocket, 1.1).unwrap().layout().unwrap();
        let (was, is) = (&before.stages[0].mass, &heavier.stages[0].mass);
        assert!((is.mass_kg / was.mass_kg - 1.1).abs() < 1e-14);
        assert!((is.cg_m.z - was.cg_m.z).abs() < 1e-14);
        assert!((is.inertia_kg_m2.x_axis.x / was.inertia_kg_m2.x_axis.x - 1.1).abs() < 1e-14);
        assert!((is.inertia_kg_m2.z_axis.z / was.inertia_kg_m2.z_axis.z - 1.1).abs() < 1e-14);
        let same = dry_mass_scaled(&rocket, 1.0).unwrap().layout().unwrap();
        assert!((same.stages[0].mass.mass_kg - was.mass_kg).abs() < 1e-14);
        assert!((same.stages[0].mass.cg_m.z - was.cg_m.z).abs() < 1e-14);
        for scale in [0.0, -1.0, f64::NAN, f64::INFINITY] {
            assert!(
                matches!(
                    dry_mass_scaled(&rocket, scale),
                    Err(AnalysisError::Domain {
                        what: "dry-mass factor",
                        ..
                    })
                ),
                "{scale}"
            );
        }
    }

    #[test]
    fn each_dispersion_moves_its_input() {
        let run = MonteCarlo::new(nominal(), every_dispersion()).unwrap();
        let draw = run.draw(SEED, 1);
        let inputs = run.inputs(&draw).unwrap();
        let base = run.nominal();
        // Mass and center: the stage's override, from the layout's nominal values.
        let layout = base.rocket.layout().unwrap();
        let flown = inputs.rocket.layout().unwrap();
        let (before, after) = (&layout.stages[0], &flown.stages[0]);
        let mass = after.mass.mass_kg / before.mass.mass_kg;
        assert!((mass - draw.dry_mass_scale[0]).abs() < 1e-14, "{mass}");
        let shift = before.mass.cg_m.z - after.mass.cg_m.z;
        assert!((shift - draw.cg_shift_m[0]).abs() < 1e-14, "{shift}");
        let inertia = after.mass.inertia_kg_m2.x_axis.x / before.mass.inertia_kg_m2.x_axis.x;
        assert!(
            (inertia - draw.dry_mass_scale[0]).abs() < 1e-14,
            "{inertia}"
        );
        // Drag, less as well as more: a draw of less drag is what lifts the top of the apogees.
        assert_eq!(inputs.drag_scale, draw.drag_scale);
        for drag_scale in [0.9, 1.1] {
            let draw = Draw {
                drag_scale,
                ..draw.clone()
            };
            let flown = run.inputs(&draw).unwrap().drag_scale;
            assert_eq!(flown, drag_scale * base.drag_scale);
        }
        // Delays: the motor's (Valetudo's has none) and the drogue's lag.
        assert_eq!(
            inputs.rocket.configurations[0].motors[0].delay,
            base.rocket.configurations[0].motors[0].delay
        );
        assert_eq!(
            inputs.recovery[0].lag_s,
            (1.0 + draw.deployment_lag_offset_s[0]).max(0.0)
        );
        // Wind: scaled.
        let speed = |i: &FlightInputs| {
            i.environment
                .wind
                .wind(1500.0)
                .unwrap()
                .velocity_enu_m_s
                .length()
        };
        assert!((speed(&inputs) / speed(base) - draw.wind_speed_scale).abs() < 1e-14);
        // Rail.
        assert_eq!(
            inputs.rail.elevation_rad,
            base.rail.elevation_rad + draw.rail_elevation_offset_rad
        );
        // The flight flies, and its apogee isn't the nominal one.
        let flight = run.sample(SEED, 1);
        let apogee = |s: &FlightSummary| s.apogee.as_ref().unwrap().height_above_ground_m;
        let nominal_apogee = apogee(&base.fly().unwrap());
        assert_ne!(apogee(flight.summary().unwrap()), nominal_apogee);
    }

    /// The four asymmetry scatters alone, at the size `every_dispersion` gives them.
    fn asymmetries_only() -> Dispersion {
        let every = every_dispersion();
        Dispersion {
            cg_lateral_sd_m: every.cg_lateral_sd_m,
            thrust_tilt_sd_rad: every.thrust_tilt_sd_rad,
            thrust_offset_sd_m: every.thrust_offset_sd_m,
            fin_incidence_sd_rad: every.fin_incidence_sd_rad,
            ..Dispersion::default()
        }
    }

    /// Valetudo pointed straight up in still air, where nothing but an asymmetry turns it.
    fn straight_up() -> FlightInputs {
        let mut inputs = nominal();
        inputs.environment = inputs.environment.with_wind(ConstantWind::calm());
        inputs.rail = Rail::vertical(5.2);
        inputs
    }

    /// A run that scatters no asymmetry draws none: every other entry is the one it was, the
    /// asymmetries' lists are empty and unwritten, and a draw written before them reads back.
    #[test]
    fn asymmetries_are_drawn_only_where_scattered() {
        let every = MonteCarlo::new(nominal(), every_dispersion()).unwrap();
        let without = MonteCarlo::new(
            nominal(),
            Dispersion {
                cg_lateral_sd_m: 0.0,
                thrust_tilt_sd_rad: 0.0,
                thrust_offset_sd_m: 0.0,
                fin_incidence_sd_rad: 0.0,
                ..every_dispersion()
            },
        )
        .unwrap();
        let (all, some) = (every.draw(SEED, 3), without.draw(SEED, 3));
        assert_eq!(all.cg_lateral_shift_m.len(), 1);
        assert_eq!(all.thrust_tilt_offset_rad.len(), 1);
        assert_eq!(all.thrust_offset_shift_m.len(), 1);
        assert_eq!(all.fin_incidence_offset_rad.len(), 1);
        let bare = Draw {
            cg_lateral_shift_m: Vec::new(),
            thrust_tilt_offset_rad: Vec::new(),
            thrust_offset_shift_m: Vec::new(),
            fin_incidence_offset_rad: Vec::new(),
            ..all.clone()
        };
        assert_eq!(bare, some);
        let written = serde_json::to_string(&some).unwrap();
        for name in ["lateral", "thrust", "fin"] {
            assert!(!written.contains(name), "{written}");
        }
        assert_eq!(serde_json::from_str::<Draw>(&written).unwrap(), some);
        let whole = serde_json::to_string(&all).unwrap();
        assert_eq!(serde_json::from_str::<Draw>(&whole).unwrap(), all);
        assert!(without.inputs(&some).unwrap().asymmetries.is_none());
    }

    /// Each asymmetry's draw reaches the flight it is flown on: the stage's center off the axis,
    /// the motor's thrust line and each fin's incidence, added to the nominal flight's own.
    #[test]
    fn each_asymmetry_moves_its_input() {
        let plain = MonteCarlo::new(nominal(), asymmetries_only()).unwrap();
        let draw = plain.draw(SEED, 1);
        let flown = plain.inputs(&draw).unwrap();
        let center = |inputs: &FlightInputs| inputs.rocket.layout().unwrap().stages[0].mass.cg_m;
        let moved = center(&flown) - center(plain.nominal());
        let [x, y] = draw.cg_lateral_shift_m[0];
        assert!((moved - DVec3::new(x, y, 0.0)).length() < 1e-14, "{moved}");
        let line = flown.asymmetries.thrust[0];
        assert_eq!(line.tilt_rad, draw.thrust_tilt_offset_rad[0]);
        assert_eq!(line.offset_m, draw.thrust_offset_shift_m[0]);
        assert_eq!(flown.asymmetries.fins.len(), 1);
        let fins = &flown.asymmetries.fins[0];
        assert_eq!(fins.incidence_rad, draw.fin_incidence_offset_rad[0]);
        // Every number is its own, so none was read in another's place.
        let mut drawn: Vec<f64> = [x, y]
            .into_iter()
            .chain(line.tilt_rad)
            .chain(line.offset_m)
            .collect();
        drawn.extend(&fins.incidence_rad);
        for (i, a) in drawn.iter().enumerate() {
            assert!(*a != 0.0 && !drawn[..i].contains(a), "{drawn:?}");
        }

        // A nominal flight with asymmetries of its own: the draw is added.
        let mut built = nominal();
        built.asymmetries = Asymmetries {
            thrust: vec![ThrustMisalignment {
                tilt_rad: [0.001, 0.0],
                offset_m: [0.0, 0.002],
            }],
            fins: vec![FinMisalignment {
                fin_set: fins.fin_set.clone(),
                incidence_rad: vec![0.003; fins.incidence_rad.len()],
                slope_per_rad: vec![[0.0, 2.0], [1.0, 2.5]],
            }],
        };
        let built = MonteCarlo::new(built, asymmetries_only()).unwrap();
        assert_eq!(built.draw(SEED, 1), draw);
        let flown = built.inputs(&draw).unwrap().asymmetries;
        let [tilt, offset] = [
            draw.thrust_tilt_offset_rad[0],
            draw.thrust_offset_shift_m[0],
        ];
        assert_eq!(flown.thrust[0].tilt_rad, [0.001 + tilt[0], tilt[1]]);
        assert_eq!(flown.thrust[0].offset_m, [offset[0], 0.002 + offset[1]]);
        for (flown, drawn) in flown.fins[0].incidence_rad.iter().zip(&fins.incidence_rad) {
            assert_eq!(*flown, 0.003 + drawn);
        }
        assert_eq!(flown.fins[0].slope_per_rad, [[0.0, 2.0], [1.0, 2.5]]);
    }

    /// Each axis, motor and fin draws a normal deviate of its own, of the standard deviation
    /// asked for and a mean of 0. Over 4,000 draws a standard deviation is known to 1.1% (one
    /// standard error, `1/√(2n)`), a mean and a correlation to 1.6% (`1/√n`): held to four of
    /// each.
    #[test]
    fn asymmetries_draw_independent_normals_of_the_spread_asked_for() {
        const DRAWS: u64 = 4_000;
        let dispersion = asymmetries_only();
        let mut inputs = nominal();
        // A second motor beside the first: two thrust lines.
        let tube = inputs.rocket.configurations[0].motors[0].mount.clone();
        clustered(&mut inputs.rocket, &tube, 0.04);
        let run = MonteCarlo::new(inputs, dispersion).unwrap();
        let mut series: Vec<(f64, Vec<f64>)> = Vec::new();
        for index in 0..DRAWS {
            let draw = run.draw(SEED, index);
            assert_eq!(draw.impulse_scale.len(), 1, "a cluster is one entry");
            assert_eq!(draw.thrust_tilt_offset_rad.len(), 2, "and two thrust lines");
            let flat = |sd: f64, pairs: &[[f64; 2]]| {
                pairs.iter().flatten().map(|v| (sd, *v)).collect::<Vec<_>>()
            };
            let mut row = flat(dispersion.cg_lateral_sd_m, &draw.cg_lateral_shift_m);
            row.extend(flat(
                dispersion.thrust_tilt_sd_rad,
                &draw.thrust_tilt_offset_rad,
            ));
            row.extend(flat(
                dispersion.thrust_offset_sd_m,
                &draw.thrust_offset_shift_m,
            ));
            for fin in draw.fin_incidence_offset_rad.iter().flatten() {
                row.push((dispersion.fin_incidence_sd_rad, *fin));
            }
            series.resize(row.len(), (0.0, Vec::new()));
            for (column, (sd, value)) in series.iter_mut().zip(row) {
                column.0 = sd;
                column.1.push(value / sd);
            }
        }
        // One stage's two axes, two motors' tilts and offsets, and Valetudo's three fins.
        assert_eq!(series.len(), 2 + 4 + 4 + 3);
        let n = DRAWS as f64;
        let mean = |a: &[f64], b: &[f64]| a.iter().zip(b).map(|(a, b)| a * b).sum::<f64>() / n;
        let one = vec![1.0; series[0].1.len()];
        for (i, (sd, values)) in series.iter().enumerate() {
            assert!(*sd > 0.0);
            assert!(mean(values, &one).abs() < 4.0 / n.sqrt(), "{i}");
            let spread = mean(values, values).sqrt();
            assert!(
                (spread - 1.0).abs() < 4.0 / (2.0 * n).sqrt(),
                "{i}: {spread}"
            );
            for (j, (_, other)) in series[..i].iter().enumerate() {
                assert!(mean(values, other).abs() < 4.0 / n.sqrt(), "{i} with {j}");
            }
        }
    }

    /// The motor tube `id` of `rocket` as a cluster of two, `apart_m` between them.
    fn clustered(rocket: &mut Rocket, id: &str, apart_m: f64) {
        fn find<'a>(
            parts: &'a mut [hpr_design::Component],
            id: &str,
        ) -> Option<&'a mut hpr_design::Component> {
            for part in parts {
                if part.id == id {
                    return Some(part);
                }
                if let Some(found) = find(&mut part.children, id) {
                    return Some(found);
                }
            }
            None
        }
        let mut stages = rocket.stages.iter_mut();
        let tube = stages.find_map(|stage| find(&mut stage.components, id));
        let hpr_design::Part::InnerTube(tube) = &mut tube.unwrap().part else {
            unreachable!("the motor is in an inner tube")
        };
        tube.cluster_m = vec![[apart_m / 2.0, 0.0], [-apart_m / 2.0, 0.0]];
    }

    /// Which way leaving asymmetries out errs, straight up in still air: a rocket flown as drawn
    /// comes down on its pad, and one with any one of the four lands away from it and peaks lower.
    /// So leaving one out alone reads the landings too near the pad and the apogee too high. (Off a
    /// tilted rail one error can bring a landing nearer, so there it is the spread that reads
    /// small: the test below. The fins' spin can shrink what a crooked motor does, so the four
    /// together needn't add up.)
    #[test]
    fn leaving_asymmetries_out_lands_too_near_the_pad_and_peaks_too_high() {
        let landed = |s: &FlightSummary| s.nose_landing().unwrap().distance_m;
        let top = |s: &FlightSummary| s.apogee.unwrap().height_above_ground_m;
        let drawn = straight_up().fly().unwrap();
        let every = asymmetries_only();
        let none = Dispersion::default();
        for (name, dispersion) in [
            (
                "center of mass",
                Dispersion {
                    cg_lateral_sd_m: every.cg_lateral_sd_m,
                    ..none
                },
            ),
            (
                "thrust tilt",
                Dispersion {
                    thrust_tilt_sd_rad: every.thrust_tilt_sd_rad,
                    ..none
                },
            ),
            (
                "thrust offset",
                Dispersion {
                    thrust_offset_sd_m: every.thrust_offset_sd_m,
                    ..none
                },
            ),
            (
                "fins",
                Dispersion {
                    fin_incidence_sd_rad: every.fin_incidence_sd_rad,
                    ..none
                },
            ),
        ] {
            let run = MonteCarlo::new(straight_up(), dispersion)
                .unwrap()
                .run(SEED, 12);
            assert_eq!(run.failed().count(), 0, "{name}");
            let flights: Vec<_> = run.samples.iter().filter_map(Sample::summary).collect();
            for flight in &flights {
                assert!(top(flight) < top(&drawn), "{name}: {}", top(flight));
            }
            let mean = flights.iter().map(|f| landed(f)).sum::<f64>() / flights.len() as f64;
            assert!(mean > landed(&drawn) + 2.0, "{name}: {mean} m");
        }
    }

    /// Which way it errs in an ordinary launch, off a tilted rail in wind with the wind and the rail
    /// scattered too: the landing area drawn without the motor's tilt is too small, the flattering
    /// side. The same seed gives both runs the same winds and rails.
    #[test]
    fn leaving_a_motor_s_tilt_out_draws_too_small_a_landing_area() {
        let every = every_dispersion();
        let weather = Dispersion {
            wind_speed_sd_fraction: every.wind_speed_sd_fraction,
            wind_heading_sd_rad: every.wind_heading_sd_rad,
            rail_elevation_sd_rad: every.rail_elevation_sd_rad,
            rail_azimuth_sd_rad: every.rail_azimuth_sd_rad,
            ..Dispersion::default()
        };
        let built = Dispersion {
            thrust_tilt_sd_rad: 0.25_f64.to_radians(),
            ..weather
        };
        let area_m2 = |dispersion| {
            let run = MonteCarlo::new(nominal(), dispersion).unwrap();
            let landing = run.run(SEED, 16).landing().unwrap();
            assert_eq!(landing.missing(), 0);
            landing.ellipse(0.9).unwrap().unwrap().area_m2()
        };
        let (drawn, off) = (area_m2(weather), area_m2(built));
        println!("90% landing ellipse: {drawn} m² as drawn, {off} m² with the tilt");
        assert!(off > 1.2 * drawn, "{off} m² against {drawn} m²");
    }

    /// An asymmetry's lists are as long as the design has stages, motors, fin sets and fins, or
    /// empty, and hold numbers.
    #[test]
    fn an_asymmetry_of_the_wrong_length_is_refused() {
        let run = MonteCarlo::new(nominal(), asymmetries_only()).unwrap();
        let good = run.draw(SEED, 0);
        type Field = fn(&mut Draw) -> &mut Vec<[f64; 2]>;
        let fields: [Field; 3] = [
            |d| &mut d.cg_lateral_shift_m,
            |d| &mut d.thrust_tilt_offset_rad,
            |d| &mut d.thrust_offset_shift_m,
        ];
        for field in fields {
            let mut draw = good.clone();
            field(&mut draw).push([0.0; 2]);
            assert!(matches!(
                run.inputs(&draw),
                Err(AnalysisError::Length {
                    length: 2,
                    expected: 1,
                    ..
                })
            ));
            let mut draw = good.clone();
            field(&mut draw)[0][1] = f64::INFINITY;
            assert!(matches!(
                run.inputs(&draw),
                Err(AnalysisError::Domain {
                    what: "entry of a draw",
                    ..
                })
            ));
            field(&mut draw).clear();
            run.inputs(&draw).unwrap();
        }
        let mut draw = good.clone();
        draw.fin_incidence_offset_rad[0].pop();
        assert!(matches!(
            run.inputs(&draw),
            Err(AnalysisError::Length {
                length: 2,
                expected: 3,
                ..
            })
        ));
        let mut draw = good;
        draw.fin_incidence_offset_rad.push(vec![0.0; 3]);
        assert!(matches!(
            run.inputs(&draw),
            Err(AnalysisError::Length {
                length: 2,
                expected: 1,
                ..
            })
        ));
    }

    /// Issue #1220: the wind's scatters are idle in air calm at every height, the delay's when no
    /// motor's timed delay fires anything, the lag's when no device deploys, and only then; a run
    /// given nothing but idle scatters flies the nominal apogee and landing in each of 8 samples.
    #[test]
    fn idle_scatters_are_the_ones_that_change_no_flight() {
        use IdleScatter::{DeploymentLag, EjectionDelay, FinIncidence, WindHeading, WindSpeed};
        let calm = |mut inputs: FlightInputs| {
            inputs.environment = inputs.environment.with_wind(ConstantWind::calm());
            inputs
        };
        let delayed = |mut inputs: FlightInputs, delay: Option<Delay>| {
            inputs.rocket.configurations[0].motors[0].delay = delay;
            inputs
        };
        // The drogue on the first motor's delay, in place of apogee.
        let fired = |mut inputs: FlightInputs| {
            inputs.recovery[0].trigger = Trigger::MotorDelay { motor: 0 };
            inputs
        };
        let idle = |inputs: FlightInputs, dispersion: Dispersion| {
            MonteCarlo::new(inputs, dispersion).unwrap().idle_scatters()
        };
        let every = every_dispersion();
        let timed = Some(Delay::Seconds(6.0));
        assert_eq!(idle(fired(delayed(nominal(), timed)), every), []);
        for untimed in [None, Some(Delay::Plugged), Some(Delay::ZeroOrPlugged)] {
            assert_eq!(idle(delayed(nominal(), untimed), every), [EjectionDelay]);
            assert_eq!(
                idle(calm(delayed(nominal(), untimed)), every),
                [EjectionDelay, WindSpeed, WindHeading]
            );
        }
        assert_eq!(
            idle(calm(fired(delayed(nominal(), timed))), every),
            [WindSpeed, WindHeading]
        );
        // A timed delay nothing fires on: the drogue opens at apogee.
        assert_eq!(idle(delayed(nominal(), timed), every), [EjectionDelay]);
        // A separation on the delay reads it too.
        let mut split = delayed(nominal(), timed);
        split.separations = vec![Separation::new(Trigger::MotorDelay { motor: 0 }, 0)];
        assert_eq!(idle(split, every), []);

        // Two motors: one timed is enough; both untimed, the delay is idle.
        let two = |first: Option<Delay>, second: Option<Delay>| {
            let mut inputs = fired(nominal());
            let motors = &mut inputs.rocket.configurations[0].motors;
            motors.push(motors[0].clone());
            motors[0].delay = first;
            motors[1].delay = second;
            inputs
        };
        let plugged = Some(Delay::Plugged);
        assert_eq!(idle(two(plugged, timed), every), []);
        assert_eq!(idle(two(timed, plugged), every), []);
        assert_eq!(idle(two(plugged, None), every), [EjectionDelay]);
        // The flown configuration's motors count, not the first configuration's.
        let second = |flown: Option<Delay>, other: Option<Delay>| {
            let mut inputs = fired(delayed(nominal(), other));
            let mut configuration = inputs.rocket.configurations[0].clone();
            configuration.id = "second".to_owned();
            configuration.motors[0].delay = flown;
            inputs.rocket.configurations.push(configuration);
            inputs.configuration_id = "second".to_owned();
            inputs
        };
        assert_eq!(idle(second(timed, plugged), every), []);
        assert_eq!(idle(second(plugged, timed), every), [EjectionDelay]);

        // The lag: idle with no device, or tumbles only.
        let lag_only = Dispersion {
            deployment_lag_sd_s: 0.3,
            ..Dispersion::default()
        };
        let mut bare = nominal();
        bare.recovery.clear();
        assert_eq!(idle(bare, lag_only), [DeploymentLag]);
        let mut tumbling = nominal();
        tumbling.recovery[0].drag = DeviceDrag::Tumble {
            drag_area_m2: 0.01,
            body_profile_m2: 0.05,
            fin_area_m2: 0.01,
        };
        assert_eq!(idle(tumbling.clone(), lag_only), [DeploymentLag]);
        assert_eq!(idle(nominal(), lag_only), []);
        // A tumble beside a canopy: the canopy's lag is drawn.
        let mut mixed = nominal();
        mixed.recovery.push(tumbling.recovery[0].clone());
        assert_eq!(idle(mixed, lag_only), []);

        // The fins: idle on an airframe with none.
        let fins_only = Dispersion {
            fin_incidence_sd_rad: 0.004,
            ..Dispersion::default()
        };
        assert_eq!(idle(nominal(), fins_only), []);
        let mut finless = nominal();
        for part in &mut finless.rocket.stages[0].components {
            part.children
                .retain(|child| !matches!(child.part, hpr_design::Part::FinSet(_)));
        }
        assert_eq!(idle(finless, fins_only), [FinIncidence]);

        // Each wind scatter alone, and none when its standard deviation is zero.
        let speed_only = Dispersion {
            wind_speed_sd_fraction: 0.2,
            ..Dispersion::default()
        };
        let heading_only = Dispersion {
            wind_heading_sd_rad: 0.2,
            ..Dispersion::default()
        };
        assert_eq!(idle(calm(nominal()), speed_only), [WindSpeed]);
        assert_eq!(idle(calm(nominal()), heading_only), [WindHeading]);
        assert_eq!(idle(calm(nominal()), Dispersion::default()), []);
        // A wind scaled to nothing is calm, and so is a calm wind scaled and turned; a wind of
        // your own never is.
        let wrapped = |base: Arc<dyn Wind>, scale: f64| {
            let mut inputs = nominal();
            inputs.environment.wind = Arc::new(DispersedWind::new(base, scale, 0.5).unwrap());
            inputs
        };
        let windy = Arc::clone(&nominal().environment.wind);
        assert_eq!(
            idle(wrapped(Arc::clone(&windy), 0.0), speed_only),
            [WindSpeed]
        );
        assert_eq!(idle(wrapped(windy, 1.5), speed_only), []);
        let still: Arc<dyn Wind> = Arc::new(ConstantWind::calm());
        assert_eq!(idle(wrapped(still, 1.5), speed_only), [WindSpeed]);
        #[derive(Debug)]
        struct Still;
        impl Wind for Still {
            fn wind(&self, _height_msl_m: f64) -> Result<WindSample, AtmosError> {
                Ok(WindSample {
                    velocity_enu_m_s: DVec3::ZERO,
                    extrapolated: None,
                })
            }
        }
        let mut own = nominal();
        own.environment = own.environment.with_wind(Still);
        assert_eq!(idle(own, speed_only), []);

        // Idle scatters fly the nominal flight: each sample's apogee and landing are its own,
        // though every idle input was drawn away from its nominal value.
        let inputs = calm(delayed(nominal(), Some(Delay::Plugged)));
        let only_idle = Dispersion {
            ejection_delay_sd_s: 2.0,
            wind_speed_sd_fraction: 0.5,
            wind_heading_sd_rad: 1.0,
            ..Dispersion::default()
        };
        let run = MonteCarlo::new(inputs, only_idle).unwrap();
        assert_eq!(run.idle_scatters(), [EjectionDelay, WindSpeed, WindHeading]);
        let nominal_summary = run.nominal().fly().unwrap();
        let landed = |summary: &FlightSummary| {
            summary
                .nose_landing()
                .map(|landing| (landing.east_m, landing.north_m))
        };
        let apogee = |summary: &FlightSummary| {
            summary
                .apogee
                .as_ref()
                .map(|apogee| apogee.height_above_ground_m)
        };
        for index in 0..8 {
            let draw = run.draw(SEED, index);
            assert_ne!(draw.wind_speed_scale, 1.0);
            assert_ne!(draw.wind_turn_rad, 0.0);
            assert_ne!(draw.ejection_delay_offset_s[0], 0.0);
            let flown = run.fly(&draw).unwrap();
            assert_eq!(apogee(&flown), apogee(&nominal_summary));
            assert_eq!(landed(&flown), landed(&nominal_summary));
        }
        // So do a timed delay nothing fires on and a lag with no device: a ballistic flight.
        let mut inputs = delayed(nominal(), timed);
        inputs.recovery.clear();
        let only_idle = Dispersion {
            ejection_delay_sd_s: 2.0,
            deployment_lag_sd_s: 0.5,
            ..Dispersion::default()
        };
        let run = MonteCarlo::new(inputs, only_idle).unwrap();
        assert_eq!(run.idle_scatters(), [EjectionDelay, DeploymentLag]);
        let nominal_summary = run.nominal().fly().unwrap();
        for index in 0..8 {
            let draw = run.draw(SEED, index);
            assert_ne!(draw.ejection_delay_offset_s[0], 0.0);
            let flown = run.fly(&draw).unwrap();
            assert_eq!(apogee(&flown), apogee(&nominal_summary));
            assert_eq!(landed(&flown), landed(&nominal_summary));
        }
    }

    #[test]
    fn an_ejection_delay_moves_and_stops_at_zero() {
        let mut base = nominal();
        base.rocket.configurations[0].motors[0].delay = Some(Delay::Seconds(0.3));
        let run = MonteCarlo::new(
            base,
            Dispersion {
                ejection_delay_sd_s: 1.0,
                deployment_lag_sd_s: 1.0,
                ..Dispersion::default()
            },
        )
        .unwrap();
        let mut cut = [false; 2];
        let mut moved = [false; 2];
        for index in 0..40 {
            let draw = run.draw(SEED, index);
            let inputs = run.inputs(&draw).unwrap();
            let delay = draw.ejection_delay_offset_s[0] + 0.3;
            let Some(Delay::Seconds(flown)) = inputs.rocket.configurations[0].motors[0].delay
            else {
                unreachable!("a delay in seconds stays one")
            };
            assert_eq!(flown, delay.max(0.0));
            let lag = draw.deployment_lag_offset_s[0] + 1.0;
            assert_eq!(inputs.recovery[0].lag_s, lag.max(0.0));
            for (i, value) in [delay, lag].into_iter().enumerate() {
                cut[i] |= value < 0.0;
                moved[i] |= value > 0.0;
            }
        }
        assert_eq!((cut, moved), ([true; 2], [true; 2]));
    }

    #[test]
    fn a_rail_past_vertical_leans_the_other_way() {
        let rail = Rail {
            azimuth_rad: 0.4,
            roll_rad: 0.1,
            ..Rail::vertical(2.0)
        };
        let leaned = tilted(rail, 0.03, 0.0);
        assert!((leaned.elevation_rad - (FRAC_PI_2 - 0.03)).abs() < 1e-15);
        // The same attitude as the angles taken past vertical.
        let past = LaunchAngles {
            azimuth_rad: 0.4,
            elevation_rad: FRAC_PI_2 + 0.03,
            roll_rad: 0.1,
        };
        let flown = LaunchAngles {
            azimuth_rad: leaned.azimuth_rad,
            elevation_rad: leaned.elevation_rad,
            roll_rad: leaned.roll_rad,
        };
        let (a, b) = (past.to_quaternion(), flown.to_quaternion());
        assert!(a.dot(b).abs() > 1.0 - 1e-15, "{a:?} {b:?}");
        assert!(leaned.validate().is_ok());
        // Below vertical, nothing turns.
        let below = tilted(rail, -0.03, 0.2);
        assert_eq!(below.roll_rad, 0.1);
        assert_eq!(below.azimuth_rad, 0.4 + 0.2);
    }

    #[test]
    fn a_dispersed_wind_turns_clockwise() {
        // From the north at 4 m/s, turned a quarter turn clockwise: from the east, blowing west.
        let north = Arc::new(ConstantWind::new(4.0, 0.0).unwrap());
        let turned = DispersedWind::new(north, 1.5, FRAC_PI_2).unwrap();
        let v = turned.wind(100.0).unwrap().velocity_enu_m_s;
        assert!((v - DVec3::new(-6.0, 0.0, 0.0)).length() < 1e-14, "{v:?}");
        for (scale, turn) in [(-0.1, 0.0), (f64::NAN, 0.0), (1.0, f64::INFINITY)] {
            assert!(matches!(
                DispersedWind::new(Arc::new(ConstantWind::calm()), scale, turn),
                Err(AnalysisError::Domain { .. })
            ));
        }
    }

    /// A dispersed wind reports its base table's direction turns as it flies them (issue #8):
    /// each level's direction turned clockwise, its speed and height the table's; a base with
    /// none gives none. A level the table reports near calm stays near calm when the scale lifts
    /// its flown speed past the limit, so it still warns.
    #[test]
    fn a_dispersed_wind_reports_its_tables_turns_as_it_flies_them() {
        use hpr_atmos::{LayeredWind, WindInterpolation};
        let level = |height_msl_m, speed_m_s, direction_from_rad| WindLevel {
            height_msl_m,
            speed_m_s,
            direction_from_rad,
        };
        let table = LayeredWind::new(
            vec![level(1400.0, 0.1, 0.0), level(1700.0, 10.0, 1.5 * PI)],
            WindInterpolation::SpeedDirection,
        )
        .unwrap();
        let turned = DispersedWind::new(Arc::new(table), 1.5, FRAC_PI_2).unwrap();
        let [turn] = turned.direction_turns()[..] else {
            panic!("{:?}", turned.direction_turns())
        };
        assert_eq!(turn.lower.height_msl_m, 1400.0);
        assert_eq!(turn.upper.height_msl_m, 1700.0);
        assert_eq!(turn.lower.speed_m_s, 0.1);
        assert_eq!(turn.upper.speed_m_s, 10.0);
        assert_eq!(turn.lower.direction_from_rad, FRAC_PI_2);
        assert_eq!(turn.upper.direction_from_rad, 0.0);
        // It flies the direction it reports, at the scaled speed: at the lower level, 0.15 m/s
        // from the east.
        let v = turned.wind(1400.0).unwrap().velocity_enu_m_s;
        assert!((v - DVec3::new(-0.15, 0.0, 0.0)).length() < 1e-15, "{v:?}");
        let calm = DispersedWind::new(Arc::new(ConstantWind::calm()), 1.5, 0.3).unwrap();
        assert!(calm.direction_turns().is_empty());
        // A 1.2 m/s level, near calm, flown at 1.8 m/s by a scale of 1.5: still reported at
        // 1.2 m/s, so the flight's warning still counts it.
        let light = LayeredWind::new(
            vec![level(1400.0, 1.2, 0.0), level(1700.0, 10.0, 1.5 * PI)],
            WindInterpolation::SpeedDirection,
        )
        .unwrap();
        let scaled = DispersedWind::new(Arc::new(light), 1.5, 0.0).unwrap();
        let flown = scaled.wind(1400.0).unwrap().velocity_enu_m_s.length();
        assert!((flown - 1.8).abs() < 1e-12, "{flown}");
        let turns = scaled.direction_turns();
        assert_eq!(turns[0].lower.speed_m_s, 1.2);
        // Scaled and turned, it keeps its base's levels, so a flight is told where it went past
        // them (#1222); a model given at every height has none.
        assert_eq!(scaled.table_heights_msl_m(), Some([1400.0, 1700.0]));
        assert_eq!(calm.table_heights_msl_m(), None);
        let warnings = hpr_sim::issues::wind_issue_warnings(
            &turns,
            [1400.0, 2000.0],
            Some(hpr_sim::metrics::Peak {
                value: 0.5,
                time_s: 3.0,
                height_above_ground_m: 400.0,
            }),
        );
        assert_eq!(
            warnings
                .iter()
                .map(hpr_sim::IssueWarning::number)
                .collect::<Vec<_>>(),
            [8]
        );
        assert!(warnings[0].message().contains("from 1.2 m/s (3 mph) at 0°"));
    }

    /// The drag scale reaches the flight: `FlightInputs` flies it as
    /// `Simulation::with_drag_scale` does, and a sample's factor multiplies a nominal scale.
    #[test]
    fn the_drag_scale_is_flown() {
        let mut scaled = nominal();
        scaled.drag_scale = 1.1;
        let by_hand = {
            let simulation = nominal()
                .simulation()
                .unwrap()
                .with_drag_scale(1.1)
                .unwrap();
            let mut metrics = FlightMetrics::new();
            let result = simulation.run(&mut metrics).unwrap();
            metrics.summary(&result, &scaled.environment).unwrap()
        };
        assert_eq!(scaled.fly().unwrap(), by_hand);
        assert_ne!(nominal().fly().unwrap(), by_hand);
        let run = MonteCarlo::new(
            scaled,
            Dispersion {
                drag_sd_fraction: 0.05,
                ..Dispersion::default()
            },
        )
        .unwrap();
        let draw = run.draw(SEED, 0);
        assert_eq!(run.inputs(&draw).unwrap().drag_scale, 1.1 * draw.drag_scale);
    }

    /// A draw is checked against the rocket before it flies, and every entry that isn't at its
    /// nominal value is flown, whatever the dispersion: a draw written by hand flies as it says.
    #[test]
    fn a_draw_is_checked_and_flown_as_written() {
        let run = MonteCarlo::new(nominal(), Dispersion::default()).unwrap();
        let good = run.draw(SEED, 0);
        // Every list is checked against the rocket: one stage, one motor, one recovery device.
        type Field = fn(&mut Draw) -> &mut Vec<f64>;
        let fields: [Field; 6] = [
            |d| &mut d.dry_mass_scale,
            |d| &mut d.cg_shift_m,
            |d| &mut d.impulse_scale,
            |d| &mut d.burn_time_scale,
            |d| &mut d.ejection_delay_offset_s,
            |d| &mut d.deployment_lag_offset_s,
        ];
        for field in fields {
            for length in [0, 2] {
                let mut draw = good.clone();
                field(&mut draw).resize(length, 0.0);
                assert!(
                    matches!(
                        run.inputs(&draw),
                        Err(AnalysisError::Length { length: l, expected: 1, .. }) if l == length
                    ),
                    "{draw:?}"
                );
            }
        }
        // An entry that isn't a number is refused before it reaches a model that might not.
        let mut draw = good.clone();
        draw.rail_elevation_offset_rad = f64::NAN;
        assert!(matches!(
            run.inputs(&draw),
            Err(AnalysisError::Domain { what: "entry of a draw", value }) if value.is_nan()
        ));
        // No dispersion asked for, but the draw says 20% more drag and a calm wind (a factor
        // below zero is cut to calm).
        let mut draw = good;
        draw.drag_scale = 1.2;
        draw.wind_speed_scale = -0.3;
        let inputs = run.inputs(&draw).unwrap();
        assert_eq!(inputs.drag_scale, 1.2);
        let wind = inputs
            .environment
            .wind
            .wind(1500.0)
            .unwrap()
            .velocity_enu_m_s;
        assert_eq!(wind.length(), 0.0);
    }

    /// The numbers a seed gives are part of every seeded result: these pin the stream key's fold
    /// and the order of a draw's inputs, so a change to either shows here first.
    #[test]
    fn a_seed_s_draws_are_pinned() {
        assert_eq!(SeededRng::for_stream(42, &[7]).next_u64(), GOLDEN_STREAM);
        let draw = MonteCarlo::new(nominal(), every_dispersion())
            .unwrap()
            .draw(SEED, 0);
        for (drawn, golden) in [
            (draw.drag_scale, GOLDEN_DRAG),
            (draw.impulse_scale[0], GOLDEN_IMPULSE),
        ] {
            assert!((drawn - golden).abs() < 1e-14, "{drawn:?}");
        }
    }

    #[test]
    fn bad_setups_are_refused() {
        let error = MonteCarlo::new(
            nominal(),
            Dispersion {
                cg_sd_m: -0.1,
                ..Dispersion::default()
            },
        )
        .unwrap_err();
        assert!(matches!(
            error,
            AnalysisError::Domain { what: "center-of-mass standard deviation (m)", value }
                if value == -0.1
        ));
        let mut elsewhere = nominal();
        elsewhere.configuration_id = "missing".to_owned();
        assert!(matches!(
            MonteCarlo::new(elsewhere, Dispersion::default()),
            Err(AnalysisError::NoConfiguration(id)) if id == "missing"
        ));
    }
}
