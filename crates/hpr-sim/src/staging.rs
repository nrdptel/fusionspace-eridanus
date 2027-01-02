//! Staging: what a sustainer flies on after a powered separation.
//!
//! A [`Separation`] cuts the stack after a stage boundary. When the nose's body (body 0) still
//! has a motor to burn at that moment, it is a sustainer and flies on in six degrees of freedom on
//! the models built here: the design cut after the boundary, with the nose body's motors, and its
//! own aerodynamics ([`hpr_aero::AeroModel`] on the cut layout, whose aft end is the sustainer's).
//! The flight's state is the nose tip's, which the sustainer keeps, so it carries across the split
//! unchanged; the mass steps down by the booster's, which descends as a point mass as every body
//! did before (the decision record on separation, [ADR-014][adr-014]). Each motor burns on its own
//! clock from its [`hpr_design::Ignition`], and a motor lit by the separation counts from it (the
//! decision record on staging, [ADR-074][adr-074]).
//!
//! Method: `docs/physics/staging.md`.
//!
//! [adr-014]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/DECISIONS.md#adr-014-separation-bodies-their-masses-and-their-descents-2026-09-17
//! [adr-074]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/DECISIONS.md#adr-074-ignition-times-and-powered-staging-the-sustainer-flies-on-as-a-rigid-body-2026-09-25

use std::borrow::Cow;

use hpr_aero::AeroModel;
use hpr_design::{Assembly, Configuration, Ignition, MassProperties, MountedMotor, Rocket};

use crate::error::SimError;
use crate::recovery::Separation;

/// A vehicle a flight flew in six degrees of freedom, as one rigid body: the launch stack, or a
/// sustainer a powered separation handed the flight to ([`crate::Simulation::flown_vehicles`]).
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct FlownVehicle<'a> {
    /// Its assembled design: the stack's ([`crate::Simulation::assembly`]), or a sustainer's, the
    /// design cut after its separation's boundary with the nose body's motors.
    pub assembly: Cow<'a, Assembly>,
    /// Its aerodynamic model: the stack's ([`crate::Simulation::aero`]), or a sustainer's, built
    /// again on the cut design as the flight built it. A rebuilt one keeps the cut design's
    /// geometry and its stations, not the flight's drag scale or base-drag setting, which bear on
    /// neither.
    pub aero: Cow<'a, AeroModel>,
    /// Each of its motors' ignition time on the flight's clock, s, in [`Assembly::motors`]'s
    /// order; `None` for one that never lights, which stays loaded.
    pub ignition_s: Vec<Option<f64>>,
    /// When it began to fly on its own, s after launch: `None` for the stack, which flies from
    /// the start; the separation's time for a sustainer.
    pub from_s: Option<f64>,
    /// When it stopped, s after launch: the next powered separation's time; `None` for the last
    /// vehicle, which flies to the flight's end.
    pub until_s: Option<f64>,
}

impl FlownVehicle<'_> {
    /// Its mass properties at each instant its center of gravity's distance from the axis can be
    /// largest while it flies: at its start (the stack's with every motor loaded, as at launch),
    /// at each of its motors' ignitions and burnouts between its start and its end, and at its
    /// end; for the stack also with every motor spent ([`Assembly::dry_mass_properties`]), as if
    /// it flew past every burnout. A motor's propellant sits on the motor's own axis, so while
    /// one motor burns the center of gravity moves along a straight line in the cross-section,
    /// and its distance from the axis is largest at an end of the burn: these instants hold the
    /// largest exactly while at most one motor burns at a time. Two off-axis motors burning
    /// together at different rates can put a larger distance between them.
    #[must_use]
    pub fn mass_samples(&self) -> Vec<MassProperties> {
        let start_s = self.from_s.unwrap_or(0.0);
        let inside = |t: f64| t > start_s && self.until_s.is_none_or(|until_s| t < until_s);
        let mut times_s = vec![start_s];
        for (motor, ignition_s) in self.assembly.motors.iter().zip(&self.ignition_s) {
            let Some(ignition_s) = *ignition_s else {
                continue;
            };
            let burnout_s = ignition_s + motor.mounted.motor.burnout_time_s();
            times_s.extend([ignition_s, burnout_s].into_iter().filter(|&t| inside(t)));
        }
        times_s.extend(self.until_s);
        let mut samples: Vec<MassProperties> = times_s
            .into_iter()
            .map(|t| self.assembly.mass_properties_lit(t, &self.ignition_s))
            .collect();
        if self.from_s.is_none() {
            samples.push(self.assembly.mass_properties(0.0));
            samples.push(self.assembly.dry_mass_properties());
        }
        samples
    }
}

/// What a sustainer flies on after a powered separation.
#[derive(Debug, Clone)]
pub(crate) struct Sustainer {
    /// The design cut after the separation's boundary, with the nose body's motors.
    pub(crate) assembly: Assembly,
    /// Its aerodynamics.
    pub(crate) aero: AeroModel,
    /// Each of its motors' index among the whole stack's.
    pub(crate) motors: Vec<usize>,
}

impl Sustainer {
    /// The models of `rocket`'s stages `0..=separation.after_stage` with the motors `stack` puts
    /// in them.
    ///
    /// # Errors
    ///
    /// [`SimError::Domain`] if those stages carry no motor (a separation of them isn't powered),
    /// and errors assembling the cut design or building its aerodynamics.
    pub(crate) fn of(
        rocket: &Rocket,
        configuration_id: &str,
        stack: &Assembly,
        separation: Separation,
    ) -> Result<Self, SimError> {
        let motors: Vec<usize> = stack
            .motors
            .iter()
            .enumerate()
            .filter(|(_, motor)| motor.stage <= separation.after_stage)
            .map(|(index, _)| index)
            .collect();
        if motors.is_empty() {
            return Err(SimError::Domain {
                what: "count of motors in a sustainer (a powered separation's nose body has none)",
                value: 0.0,
            });
        }
        let mut cut = rocket.clone();
        cut.stages.truncate(separation.after_stage + 1);
        // One configuration with the nose body's motors, in the stack's order: each mount once,
        // since a cluster's mount places its motor in every tube again, in the same order. Their
        // ignition times come from the stack's (a burnout can name a booster's mount, which the
        // cut has not), so each is written as lit at launch and given its time when the sustainer
        // flies; one set never to light stays so.
        let mut mounts: Vec<MountedMotor> = Vec::new();
        for &index in &motors {
            let mounted = &stack.motors[index].mounted;
            if mounts.iter().all(|m| m.mount != mounted.mount) {
                let mut mounted = mounted.clone();
                if mounted.ignition != Ignition::Never {
                    mounted.ignition = Ignition::Launch;
                }
                mounts.push(mounted);
            }
        }
        cut.configurations = vec![Configuration {
            id: configuration_id.to_owned(),
            name: String::new(),
            motors: mounts,
        }];
        let assembly = cut.assemble(configuration_id)?;
        // The cut places the same motors in the same order; a failure is kept with its tube.
        debug_assert!(
            assembly.motors.len() == motors.len()
                && assembly.motors.iter().zip(&motors).all(|(cut, &index)| {
                    let stacked = &stack.motors[index];
                    cut.nozzle_m == stacked.nozzle_m
                        && cut.tube == stacked.tube
                        && cut.fails == stacked.fails
                })
        );
        let aero = AeroModel::new(&assembly.layout)?;
        Ok(Self {
            assembly,
            aero,
            motors,
        })
    }
}

#[cfg(test)]
mod tests {
    use hpr_design::{Ignition, Rocket};

    use crate::environment::Environment;
    use crate::error::SimError;
    use crate::flight::{EventKind, FlightResult, FlightSettings, Simulation, Termination};
    use crate::integrator::{Adaptive, Method};
    use crate::rail::Rail;
    use crate::recorder::{FlightStep, Observer, Sample};
    use crate::recovery::{CanopyType, Device, DeviceDrag, Separation, Trigger};
    use hpr_core::{DQuat, DVec3};

    use crate::testing::{
        ConstantDrag, UniformAir, analytic_environment, constant_drag, design, site,
    };

    /// The synthetic two-stage design's configuration: a J760 in the booster, an I175 in the
    /// sustainer.
    const CONFIGURATION: &str = "j760-i175";
    const BOOSTER_MOUNT: &str = "booster-motor-mount";
    const SUSTAINER_MOUNT: &str = "sustainer-motor-mount";

    /// The two-stage design with the sustainer lit by `ignition`.
    fn two_stage(ignition: Ignition) -> Rocket {
        let mut rocket = design("synthetic-two-stage-75mm-54mm");
        let configuration = rocket
            .configurations
            .iter_mut()
            .find(|c| c.id == CONFIGURATION)
            .unwrap();
        let sustainer = configuration
            .motors
            .iter_mut()
            .find(|m| m.mount == SUSTAINER_MOUNT)
            .unwrap();
        sustainer.ignition = ignition;
        rocket
    }

    /// The index of the motor in `mount` among the assembly's motors.
    fn motor_index(sim: &Simulation, mount: &str) -> usize {
        sim.assembly()
            .motors
            .iter()
            .position(|m| m.mount == mount)
            .unwrap()
    }

    /// The design flown from a 6 m vertical rail in the standard atmosphere: a canopy on the
    /// sustainer at apogee, and the booster tumbling from the separation.
    fn staged(rocket: &Rocket, separation: impl Fn(&Simulation) -> Separation) -> Simulation {
        staged_with(
            rocket,
            Rail::vertical(6.0),
            BOOSTER_AT_SEPARATION,
            separation,
        )
        .unwrap()
    }

    /// A booster's devices act only once it flies, so a time of zero opens it at the separation.
    const BOOSTER_AT_SEPARATION: Trigger = Trigger::Time { time_s: 0.0 };

    /// As [`staged`], from `rail`, with the booster's tumble fired by `booster`.
    fn staged_with(
        rocket: &Rocket,
        rail: Rail,
        booster: Trigger,
        separation: impl Fn(&Simulation) -> Separation,
    ) -> Result<Simulation, SimError> {
        staged_at(rocket, rail, FlightSettings::default(), booster, separation)
    }

    /// As [`staged_with`], integrated by `settings`.
    fn staged_at(
        rocket: &Rocket,
        rail: Rail,
        settings: FlightSettings,
        booster: Trigger,
        separation: impl Fn(&Simulation) -> Separation,
    ) -> Result<Simulation, SimError> {
        let sim = Simulation::new(
            rocket,
            CONFIGURATION,
            Environment::standard(site()).unwrap(),
            rail,
            settings,
        )
        .unwrap();
        let tumble = DeviceDrag::tumbling_stages(sim.assembly(), (1, 1)).unwrap();
        let separation = separation(&sim);
        sim.with_recovery(vec![
            Device::new(
                "sustainer main",
                DeviceDrag::canopy(CanopyType::FlatCircular, 1.2),
                Trigger::Apogee,
            ),
            Device::new("booster tumble", tumble, booster).on_body(1),
        ])
        .unwrap()
        .with_separation(separation)
    }

    /// The booster's burnout in the flight's time: it lights at launch.
    fn booster_burnout_s(sim: &Simulation) -> f64 {
        sim.assembly().motors[motor_index(sim, BOOSTER_MOUNT)]
            .mounted
            .motor
            .burnout_time_s()
    }

    /// The serial plan: the separation 0.5 s after the booster's burnout, the sustainer lit 1 s
    /// after it, so it coasts half a second on its own before it lights.
    fn serial_plan() -> Simulation {
        let rocket = two_stage(Ignition::Burnout {
            mount: BOOSTER_MOUNT.to_owned(),
            delay_s: 1.0,
        });
        staged(&rocket, |sim| {
            Separation::new(
                Trigger::Burnout {
                    motor: motor_index(sim, BOOSTER_MOUNT),
                    delay_s: 0.5,
                },
                0,
            )
        })
    }

    /// The flight's sample at the start of every accepted step.
    #[derive(Default)]
    struct StepStarts(Vec<Sample>);

    impl Observer for StepStarts {
        fn step(&mut self, step: &dyn FlightStep) -> Result<(), SimError> {
            self.0.push(step.sample(step.start_s())?);
            Ok(())
        }
    }

    /// The flight's samples at the start and the end of every accepted step.
    #[derive(Default)]
    struct StepEnds(Vec<(Sample, Sample)>);

    impl Observer for StepEnds {
        fn step(&mut self, step: &dyn FlightStep) -> Result<(), SimError> {
            self.0
                .push((step.sample(step.start_s())?, step.sample(step.end_s())?));
            Ok(())
        }
    }

    fn time_of(result: &FlightResult, kind: EventKind) -> f64 {
        result
            .event(kind)
            .unwrap_or_else(|| panic!("no {kind:?} in {:?}", kinds(result)))
            .sample
            .time_s
    }

    fn kinds(result: &FlightResult) -> Vec<EventKind> {
        result.events.iter().map(|event| event.kind).collect()
    }

    /// #231: a separation known to come while the rocket is still on the rail is refused when
    /// it comes, not fired late at the rail exit. A rail long enough to hold the rocket past the
    /// booster's burnout stands in for a booster that never lights.
    #[test]
    fn a_separation_on_the_rail_is_refused() {
        let rocket = two_stage(Ignition::Burnout {
            mount: BOOSTER_MOUNT.to_owned(),
            delay_s: 1.0,
        });
        let separation = |sim: &Simulation| {
            Separation::new(
                Trigger::Burnout {
                    motor: motor_index(sim, BOOSTER_MOUNT),
                    delay_s: 0.5,
                },
                0,
            )
        };
        let sim = staged_with(
            &rocket,
            Rail::vertical(2000.0),
            BOOSTER_AT_SEPARATION,
            separation,
        )
        .unwrap();
        let separation_s = booster_burnout_s(&sim) + 0.5;
        let error = sim.run(&mut ()).expect_err("a separation on the rail");
        assert!(
            matches!(error, SimError::Domain { what, value }
                if what.starts_with("time of a separation, s (it must come once the rocket has \
                                     left the rail)")
                    && value == separation_s),
            "{error:?}"
        );
        // The same plan from the 6 m rail separates in free flight.
        let flown = serial_plan().run(&mut ()).unwrap();
        assert_eq!(time_of(&flown, EventKind::Separation), separation_s);
    }

    #[test]
    fn serial_plan_timing_and_mass_step() {
        // Loft lesson L93: the sustainer lights at the booster's burnout plus its delay, the mass
        // steps down by the booster's at the separation, and a trigger the flight never reaches
        // never lights anything.
        let sim = serial_plan();
        let sustainer = motor_index(&sim, SUSTAINER_MOUNT);
        let mut starts = StepStarts::default();
        let result = sim.run(&mut starts).unwrap();
        let burnout_s = booster_burnout_s(&sim);
        let separation_s = time_of(&result, EventKind::Separation);
        let ignition_s = time_of(&result, EventKind::Ignition(sustainer));
        assert!(
            (separation_s - (burnout_s + 0.5)).abs() < 1e-12,
            "{separation_s}"
        );
        assert!(
            (ignition_s - (burnout_s + 1.0)).abs() < 1e-12,
            "{ignition_s}"
        );

        // The mass steps down by exactly the booster's, and holds until the sustainer lights.
        let stack_kg = result.event(EventKind::Separation).unwrap().sample.mass_kg;
        assert_eq!(result.bodies.len(), 1, "the booster alone descends");
        let booster = &result.bodies[0];
        assert_eq!((booster.body, booster.stages), (1, (1, 1)));
        let sustainer_kg = stack_kg - booster.mass_kg;
        let coasting: Vec<&Sample> = starts
            .0
            .iter()
            .filter(|s| s.time_s >= separation_s && s.time_s < ignition_s)
            .collect();
        assert!(coasting.len() >= 2, "{}", coasting.len());
        for sample in coasting {
            assert!(
                (sample.mass_kg - sustainer_kg).abs() < 1e-12 * stack_kg,
                "{} kg at {} s against {sustainer_kg}",
                sample.mass_kg,
                sample.time_s
            );
        }
        // The booster is a real share: its structure and a spent J760.
        assert!(booster.mass_kg > 0.2 * stack_kg && booster.mass_kg < 0.8 * stack_kg);
        // The sustainer lands with only its own structure and its spent motor.
        let spent = super::super::recovery::body_mass_properties(
            sim.assembly(),
            (0, 0),
            f64::MAX,
            &[Some(0.0), Some(0.0)],
        );
        assert_eq!(result.termination, Termination::GroundHit);
        assert!(
            (result.final_sample.mass_kg - spent.mass_kg).abs() < 1e-12 * spent.mass_kg,
            "{} against {}",
            result.final_sample.mass_kg,
            spent.mass_kg
        );

        // Unreachable: a sustainer lit by a separation that the flight never reaches (timed after
        // it lands) never lights, and is carried to the ground loaded.
        let rocket = two_stage(Ignition::Separation { delay_s: 0.0 });
        let sim = staged(&rocket, |_| {
            Separation::new(Trigger::Time { time_s: 3_000.0 }, 0)
        });
        let result = sim.run(&mut ()).unwrap();
        assert_eq!(result.termination, Termination::GroundHit);
        assert!(result.event(EventKind::Separation).is_none());
        assert!(result.event(EventKind::Ignition(sustainer)).is_none());
        assert!(result.bodies.is_empty());
        let loaded = sim
            .assembly()
            .mass_properties_lit(f64::MAX, &[Some(0.0), None]);
        assert!(
            (result.final_sample.mass_kg - loaded.mass_kg).abs() < 1e-12 * loaded.mass_kg,
            "{} against {}",
            result.final_sample.mass_kg,
            loaded.mass_kg
        );
    }

    /// A sustainer whose mount is a cluster of two flies on after a powered separation with both
    /// its motors: each lights at the booster's burnout plus its delay and burns out on its own
    /// clock, and the sustainer lands with both spent. (Two I175s aft leave this sustainer
    /// unstable: it is 0.165 rad off the flow when they light and tumbles, so its apogee is no
    /// test of the thrust; `a_cluster_sums_its_motors_thrust_and_mass` is.)
    #[test]
    fn a_clustered_sustainer_flies_on_with_every_motor() {
        clustered_sustainer(&[]);
    }

    /// A sustainer tube that fails to light stays out through the separation: its motor never
    /// lights and lands loaded, while the other tube's flies as before.
    #[test]
    fn a_failed_sustainer_tube_stays_out_after_the_separation() {
        clustered_sustainer(&[1]);
    }

    /// The two-stage rocket with its sustainer mount a pair of tubes (8 mm apart, so they cross:
    /// a timing test, not a buildable rocket), each tube in `failed` never lighting.
    fn clustered_sustainer(failed: &[usize]) {
        let mut rocket = two_stage(Ignition::Burnout {
            mount: BOOSTER_MOUNT.to_owned(),
            delay_s: 1.0,
        });
        rocket.configurations[0]
            .motors
            .iter_mut()
            .find(|m| m.mount == SUSTAINER_MOUNT)
            .unwrap()
            .failed_tubes = failed.to_vec();
        let mount = rocket.stages[0].components[1]
            .children
            .iter_mut()
            .find(|c| c.id == SUSTAINER_MOUNT)
            .unwrap();
        let hpr_design::Part::InnerTube(tube) = &mut mount.part else {
            panic!("an inner tube");
        };
        tube.cluster_m = vec![[-0.004, 0.0], [0.004, 0.0]];
        let separation = |sim: &Simulation| {
            Separation::new(
                Trigger::Burnout {
                    motor: motor_index(sim, BOOSTER_MOUNT),
                    delay_s: 0.5,
                },
                0,
            )
        };
        let sim = staged(&rocket, separation);
        assert_eq!(sim.assembly().motors.len(), 3);
        let result = sim.run(&mut ()).unwrap();
        let burnout_s = booster_burnout_s(&sim);
        let mut ignitions = [Some(0.0); 3];
        for tube in 0..2 {
            let motor = 1 + tube;
            assert_eq!(sim.assembly().motors[motor].tube, tube);
            if failed.contains(&tube) {
                assert!(result.event(EventKind::Ignition(motor)).is_none());
                ignitions[motor] = None;
                continue;
            }
            let lit = time_of(&result, EventKind::Ignition(motor));
            assert!((lit - (burnout_s + 1.0)).abs() < 1e-12, "{motor}: {lit}");
        }
        let i175 = &sim.assembly().motors[1].mounted.motor;
        assert!(
            (time_of(&result, EventKind::Burnout) - (burnout_s + 1.0 + i175.burnout_time_s()))
                .abs()
                < 1e-12
        );
        let spent = super::super::recovery::body_mass_properties(
            sim.assembly(),
            (0, 0),
            f64::MAX,
            &ignitions,
        );
        assert_eq!(result.termination, Termination::GroundHit);
        assert!(
            (result.final_sample.mass_kg - spent.mass_kg).abs() < 1e-12 * spent.mass_kg,
            "{} against {}",
            result.final_sample.mass_kg,
            spent.mass_kg
        );
    }

    /// A sustainer cut at a powered separation keeps a motor set never to light unlit: beside the
    /// lit motor, a second mount's motor set `Never` gives no ignition and lands loaded.
    #[test]
    fn a_sustainer_keeps_a_motor_set_never_to_light_through_the_separation() {
        const SECOND: &str = "sustainer-second-mount";
        let mut rocket = two_stage(Ignition::Burnout {
            mount: BOOSTER_MOUNT.to_owned(),
            delay_s: 1.0,
        });
        let airframe = &mut rocket.stages[0].components[1].children;
        let mut mount = airframe
            .iter()
            .find(|c| c.id == SUSTAINER_MOUNT)
            .unwrap()
            .clone();
        mount.id = SECOND.to_owned();
        airframe.push(mount);
        let motors = &mut rocket.configurations[0].motors;
        let mut unlit = motors
            .iter()
            .find(|m| m.mount == SUSTAINER_MOUNT)
            .unwrap()
            .clone();
        unlit.mount = SECOND.to_owned();
        unlit.ignition = Ignition::Never;
        motors.push(unlit);
        let sim = staged(&rocket, |sim| {
            Separation::new(
                Trigger::Burnout {
                    motor: motor_index(sim, BOOSTER_MOUNT),
                    delay_s: 0.5,
                },
                0,
            )
        });
        let second = motor_index(&sim, SECOND);
        let result = sim.run(&mut ()).unwrap();
        assert!(result.event(EventKind::Separation).is_some());
        assert!(result.event(EventKind::Ignition(second)).is_none());
        let lit = time_of(
            &result,
            EventKind::Ignition(motor_index(&sim, SUSTAINER_MOUNT)),
        );
        assert!(
            (lit - (booster_burnout_s(&sim) + 1.0)).abs() < 1e-12,
            "{lit}"
        );
        let mut ignitions = sim.assembly().ignition_times_s(|_| Some(0.0));
        assert_eq!(ignitions[second], None);
        ignitions[motor_index(&sim, BOOSTER_MOUNT)] = Some(0.0);
        let spent = super::super::recovery::body_mass_properties(
            sim.assembly(),
            (0, 0),
            f64::MAX,
            &ignitions,
        );
        assert_eq!(result.termination, Termination::GroundHit);
        assert!(
            (result.final_sample.mass_kg - spent.mass_kg).abs() < 1e-12 * spent.mass_kg,
            "{} against {}",
            result.final_sample.mass_kg,
            spent.mass_kg
        );
    }

    /// A sustainer set never to light flies as one whose only tube fails: carried loaded, with
    /// no thrust, to the apogee separation, and both bodies land.
    #[test]
    fn a_sustainer_set_never_to_light_flies_as_a_motor_out() {
        let never = staged(&two_stage(Ignition::Never), |_| {
            Separation::new(Trigger::Apogee, 0)
        })
        .run(&mut ())
        .unwrap();
        let mut out = two_stage(Ignition::Launch);
        out.configurations[0]
            .motors
            .iter_mut()
            .find(|m| m.mount == SUSTAINER_MOUNT)
            .unwrap()
            .failed_tubes = vec![0];
        let out = staged(&out, |_| Separation::new(Trigger::Apogee, 0))
            .run(&mut ())
            .unwrap();
        assert_eq!(kinds(&never), kinds(&out));
        assert_eq!(
            never.event(EventKind::Apogee).unwrap().sample,
            out.event(EventKind::Apogee).unwrap().sample
        );
        assert!(never.bodies_landed(), "{:?}", never.bodies);
        // No motor lit after launch: the sustainer's ignition never comes.
        let ignitions = never
            .events
            .iter()
            .filter_map(|e| match e.kind {
                EventKind::Ignition(motor) => Some(motor),
                _ => None,
            })
            .collect::<Vec<usize>>();
        assert!(ignitions.is_empty(), "{ignitions:?}");
    }

    #[test]
    fn apogee_separation_fires_in_flight_and_booster_flies_to_landing() {
        // Loft lesson L30: Loft fixed the separation before the flight, so an apogee or height
        // trigger fell back to the burnout, and it never flew the booster. Here an apogee
        // separation fires at the flight's own apogee, a height one where the flight passes the
        // height, and every booster flies to the ground.
        let rocket = two_stage(Ignition::Launch);
        let sim = staged(&rocket, |_| Separation::new(Trigger::Apogee, 0));
        let result = sim.run(&mut ()).unwrap();
        let apogee_s = time_of(&result, EventKind::Apogee);
        let separation_s = time_of(&result, EventKind::Separation);
        assert_eq!(separation_s, apogee_s);
        assert!(separation_s > time_of(&result, EventKind::Burnout) + 5.0);
        assert_eq!(result.termination, Termination::Separated);
        assert!(result.bodies_landed(), "{:?}", result.bodies);
        assert_eq!(result.landings().len(), 2);

        // A height, on the way down: 300 m, located where the flight crosses it.
        let sim = staged(&rocket, |_| {
            Separation::new(
                Trigger::Altitude {
                    height_above_ground_m: 300.0,
                },
                0,
            )
        });
        let result = sim.run(&mut ()).unwrap();
        let at = result.event(EventKind::Separation).unwrap().sample;
        assert!(
            (at.height_above_ground_m - 300.0).abs() < 1e-6,
            "{}",
            at.height_above_ground_m
        );
        assert!(at.vertical_speed_m_s < 0.0);
        assert!(result.bodies_landed(), "{:?}", result.bodies);

        // Powered: the booster flies to the ground while the sustainer flies on to its own.
        let result = serial_plan().run(&mut ()).unwrap();
        assert_eq!(result.termination, Termination::GroundHit);
        assert!(result.bodies_landed(), "{:?}", result.bodies);
        let landings = result.landings();
        assert_eq!(landings.len(), 2);
        assert!(
            landings
                .iter()
                .all(|l| l.height_above_ground_m.abs() < 1e-6)
        );
        // Two separate landings, not one body counted twice.
        assert!(landings[0].time_s != landings[1].time_s);
    }

    #[test]
    fn staged_events_come_in_order() {
        let sim = serial_plan();
        let sustainer = motor_index(&sim, SUSTAINER_MOUNT);
        let result = sim.run(&mut ()).unwrap();
        let order = [
            EventKind::Liftoff,
            EventKind::RailExit,
            EventKind::Separation,
            EventKind::Ignition(sustainer),
            EventKind::Burnout,
            EventKind::Apogee,
            EventKind::GroundHit,
        ];
        let times: Vec<f64> = order.iter().map(|&kind| time_of(&result, kind)).collect();
        for pair in times.windows(2) {
            assert!(pair[0] < pair[1], "{order:?}: {times:?}");
        }
        // The canopy's charge fires at the apogee and, with no lag, it deploys there too.
        for kind in [EventKind::Trigger(0), EventKind::Deployment(0)] {
            assert_eq!(time_of(&result, kind), time_of(&result, EventKind::Apogee));
        }
        // Every event is in time order, and the burnout is recorded once, at the sustainer's.
        for pair in result.events.windows(2) {
            assert!(pair[0].sample.time_s <= pair[1].sample.time_s);
        }
        let burnouts = result
            .events
            .iter()
            .filter(|e| e.kind == EventKind::Burnout)
            .count();
        assert_eq!(burnouts, 1);
        let i175 = &sim.assembly().motors[sustainer].mounted.motor;
        let expected = time_of(&result, EventKind::Ignition(sustainer)) + i175.burnout_time_s();
        assert!((time_of(&result, EventKind::Burnout) - expected).abs() < 1e-12);
        // No motor lit at launch has an ignition event.
        let booster = motor_index(&sim, BOOSTER_MOUNT);
        assert!(result.event(EventKind::Ignition(booster)).is_none());
        // The booster's own flight starts at the separation and runs in order to the ground.
        let body = &result.bodies[0];
        assert_eq!(
            body.start_sample.time_s,
            time_of(&result, EventKind::Separation)
        );
        for pair in body.events.windows(2) {
            assert!(pair[0].sample.time_s <= pair[1].sample.time_s);
        }
        assert_eq!(body.termination, Termination::GroundHit);

        // A sustainer lit by its separation: the burnout is recorded at the booster's, when
        // nothing else is due, and again at the sustainer's.
        let rocket = two_stage(Ignition::Separation { delay_s: 0.25 });
        let sim = staged(&rocket, |sim| {
            Separation::new(
                Trigger::Burnout {
                    motor: motor_index(sim, BOOSTER_MOUNT),
                    delay_s: 0.5,
                },
                0,
            )
        });
        let result = sim.run(&mut ()).unwrap();
        let burnouts: Vec<f64> = result
            .events
            .iter()
            .filter(|e| e.kind == EventKind::Burnout)
            .map(|e| e.sample.time_s)
            .collect();
        let separation_s = time_of(&result, EventKind::Separation);
        let ignition_s = time_of(&result, EventKind::Ignition(sustainer));
        assert!((ignition_s - (separation_s + 0.25)).abs() < 1e-12);
        assert_eq!(burnouts.len(), 2, "{burnouts:?}");
        assert!((burnouts[0] - booster_burnout_s(&sim)).abs() < 1e-12);
        assert!((burnouts[1] - (ignition_s + i175.burnout_time_s())).abs() < 1e-12);
    }

    #[test]
    fn a_powered_separation_conserves_linear_momentum() {
        // The separation adds no impulse (the decision record on separation, ADR-014): the
        // sustainer keeps the nose tip's motion and the booster leaves with its own center of
        // mass's velocity, so their momenta add to the stack's. The sustainer is unlit and the
        // booster spent, so no center of mass moves inside its body. A rail 10° off vertical
        // makes the rocket turn, so the rotation's share, `ω × r`, is not zero.
        let rocket = two_stage(Ignition::Burnout {
            mount: BOOSTER_MOUNT.to_owned(),
            delay_s: 1.0,
        });
        let rail = Rail {
            elevation_rad: 80.0_f64.to_radians(),
            ..Rail::vertical(6.0)
        };
        let sim = staged_with(&rocket, rail, BOOSTER_AT_SEPARATION, |sim| {
            Separation::new(
                Trigger::Burnout {
                    motor: motor_index(sim, BOOSTER_MOUNT),
                    delay_s: 0.5,
                },
                0,
            )
        })
        .unwrap();
        let mut starts = StepStarts::default();
        let result = sim.run(&mut starts).unwrap();
        let stack = result.event(EventKind::Separation).unwrap().sample;
        let booster = &result.bodies[0];
        let sustainer = starts
            .0
            .iter()
            .find(|s| s.time_s == stack.time_s && s.mass_kg < stack.mass_kg)
            .expect("the sustainer's first step");
        let rate = stack.state.body_rate_rad_s.length();
        assert!(rate > 1e-3, "{rate}");
        let before = stack.cg_velocity_enu_m_s * stack.mass_kg;
        let after = sustainer.cg_velocity_enu_m_s * sustainer.mass_kg
            + booster.start_sample.cg_velocity_enu_m_s * booster.mass_kg;
        assert!(
            (after - before).length() < 1e-9 * before.length(),
            "{after:?} against {before:?}"
        );
        // And the masses add up.
        assert!(
            (sustainer.mass_kg + booster.mass_kg - stack.mass_kg).abs() < 1e-12 * stack.mass_kg
        );
    }

    const MIDDLE_MOUNT: &str = "middle-motor-mount";

    /// The two-stage design with a copy of its sustainer's airframe, motor mount and I175 as a
    /// middle stage between it and the booster: stages 0 (the nose's), 1 (the middle) and 2 (the
    /// booster). The middle lights by `middle` and the sustainer by `sustainer`.
    fn three_stage(middle: Ignition, sustainer: Ignition) -> Rocket {
        fn rename(component: &mut hpr_design::Component) {
            component.id = component.id.replace("sustainer", "middle");
            for child in &mut component.children {
                rename(child);
            }
        }
        let mut rocket = two_stage(sustainer);
        let mut stage = rocket.stages[0].clone();
        stage.id = "middle".to_owned();
        stage.components.retain(|c| c.id != "nose");
        stage.components.iter_mut().for_each(rename);
        rocket.stages.insert(1, stage);
        let configuration = rocket
            .configurations
            .iter_mut()
            .find(|c| c.id == CONFIGURATION)
            .unwrap();
        let mut motor = configuration
            .motors
            .iter()
            .find(|m| m.mount == SUSTAINER_MOUNT)
            .unwrap()
            .clone();
        motor.mount = MIDDLE_MOUNT.to_owned();
        motor.ignition = middle;
        configuration.motors.push(motor);
        rocket
    }

    /// The three-stage design flown from a 6 m vertical rail, a canopy on the sustainer at
    /// apogee and the booster and middle each tumbling from the separation that drops it.
    fn three_staged(
        rocket: &Rocket,
        separations: impl Fn(&Simulation) -> Vec<Separation>,
    ) -> Result<Simulation, SimError> {
        let sim = Simulation::new(
            rocket,
            CONFIGURATION,
            Environment::standard(site()).unwrap(),
            Rail::vertical(6.0),
            FlightSettings::default(),
        )
        .unwrap();
        let booster = DeviceDrag::tumbling_stages(sim.assembly(), (2, 2)).unwrap();
        let middle = DeviceDrag::tumbling_stages(sim.assembly(), (1, 1)).unwrap();
        let separations = separations(&sim);
        sim.with_recovery(vec![
            Device::new(
                "sustainer main",
                DeviceDrag::canopy(CanopyType::FlatCircular, 1.2),
                Trigger::Apogee,
            ),
            Device::new("booster tumble", booster, BOOSTER_AT_SEPARATION).on_body(1),
            Device::new("middle tumble", middle, BOOSTER_AT_SEPARATION).on_body(2),
        ])
        .unwrap()
        .with_separations(separations)
    }

    /// The booster drops at its burnout as the middle lights, and the middle at its own as the
    /// sustainer lights, as OpenRocket's three-stage example flies.
    fn burnout_chain() -> (Rocket, impl Fn(&Simulation) -> Vec<Separation>) {
        let rocket = three_stage(
            Ignition::Burnout {
                mount: BOOSTER_MOUNT.to_owned(),
                delay_s: 0.0,
            },
            Ignition::Burnout {
                mount: MIDDLE_MOUNT.to_owned(),
                delay_s: 0.0,
            },
        );
        let separations = |sim: &Simulation| {
            vec![
                Separation::new(
                    Trigger::Burnout {
                        motor: motor_index(sim, BOOSTER_MOUNT),
                        delay_s: 0.0,
                    },
                    1,
                ),
                Separation::new(
                    Trigger::Burnout {
                        motor: motor_index(sim, MIDDLE_MOUNT),
                        delay_s: 0.0,
                    },
                    0,
                ),
            ]
        };
        (rocket, separations)
    }

    /// Each separated body's steps, as an observer sees them: their ends, each with the body's
    /// sample and acceleration at the middle of the step.
    #[derive(Default)]
    struct BodySteps(Vec<(usize, f64, f64, crate::recovery::BodySample, DVec3)>);

    impl Observer for BodySteps {
        fn body_step(
            &mut self,
            body: usize,
            step: &dyn crate::recorder::BodyStep,
        ) -> Result<(), SimError> {
            let middle = 0.5 * (step.start_s() + step.end_s());
            self.0.push((
                body,
                step.start_s(),
                step.end_s(),
                step.sample(middle)?,
                step.acceleration_enu_m_s2(middle)?,
            ));
            Ok(())
        }
    }

    #[test]
    fn an_observer_sees_each_accepted_step_of_a_separated_body_and_changes_no_flight() {
        let sim = serial_plan();
        let mut steps = BodySteps::default();
        let watched = sim.run(&mut steps).unwrap();
        assert_eq!(watched, sim.run(&mut ()).unwrap());
        let [booster] = watched.bodies.as_slice() else {
            panic!("one dropped body: {:?}", watched.bodies);
        };
        let seen = &steps.0;
        assert!(seen.iter().all(|step| step.0 == booster.body));
        // The integrator's own work on the body: every step accepted, none skipped between its
        // stops, from where its flight starts to where it ends.
        assert_eq!(
            seen.len() as u64,
            booster.stats.accepted_steps,
            "{:?}",
            booster.stats
        );
        assert_eq!(seen[0].1, booster.start_sample.time_s);
        assert!(seen.windows(2).all(|pair| pair[0].2 == pair[1].1));
        assert_eq!(seen.last().unwrap().2, booster.final_sample.time_s);
        // The acceleration is the sample's velocity's own rate: across a step, the velocities at
        // the middles of two neighbors differ by the mean of their accelerations over the time
        // between them, to the second order of a step well inside the fall.
        let tall = seen.len() / 2;
        let (a, b) = (&seen[tall], &seen[tall + 1]);
        let dt = b.3.time_s - a.3.time_s;
        let by_difference = (b.3.cg_velocity_enu_m_s - a.3.cg_velocity_enu_m_s) / dt;
        let by_equation = (a.4 + b.4) * 0.5;
        assert!(
            (by_difference - by_equation).length() < 0.01 * by_equation.length().max(1.0),
            "{by_difference} against {by_equation} over {dt} s"
        );
    }

    #[test]
    fn two_powered_separations_drop_the_booster_then_the_middle() {
        // Each separation drops the stages behind it as a body of its own, numbered in the order
        // they drop, and hands the flight on to a sustainer cut at its boundary: the mass steps
        // down by the dropped body's at each, and the momentum is unchanged (ADR-014).
        let (rocket, separations) = burnout_chain();
        let sim = three_staged(&rocket, separations).unwrap();
        let booster_out_s = booster_burnout_s(&sim);
        let middle_out_s = booster_out_s
            + sim.assembly().motors[motor_index(&sim, MIDDLE_MOUNT)]
                .mounted
                .motor
                .burnout_time_s();
        let mut starts = StepStarts::default();
        let result = sim.run(&mut starts).unwrap();
        assert_eq!(result.termination, Termination::GroundHit);
        let splits: Vec<_> = result
            .events
            .iter()
            .filter(|event| event.kind == EventKind::Separation)
            .map(|event| event.sample)
            .collect();
        assert_eq!(splits.len(), 2, "{:?}", kinds(&result));
        assert!((splits[0].time_s - booster_out_s).abs() < 1e-9);
        assert!((splits[1].time_s - middle_out_s).abs() < 1e-9);
        // The middle and the sustainer each light after launch, the booster at it.
        let ignitions = result
            .events
            .iter()
            .filter(|event| matches!(event.kind, EventKind::Ignition(_)))
            .count();
        assert_eq!(ignitions, 2, "{:?}", kinds(&result));
        let bodies: Vec<_> = result
            .bodies
            .iter()
            .map(|body| (body.body, body.stages))
            .collect();
        assert_eq!(bodies, [(1, (2, 2)), (2, (1, 1))]);
        for (split, body) in splits.iter().zip(&result.bodies) {
            assert_eq!(body.termination, Termination::GroundHit);
            let flown = starts
                .0
                .iter()
                .find(|s| s.time_s == split.time_s && s.mass_kg < split.mass_kg)
                .expect("the sustainer's first step after the split");
            assert!(
                (flown.mass_kg + body.mass_kg - split.mass_kg).abs() < 1e-12 * split.mass_kg,
                "{} + {} against {}",
                flown.mass_kg,
                body.mass_kg,
                split.mass_kg
            );
            let before = split.cg_velocity_enu_m_s * split.mass_kg;
            let after = flown.cg_velocity_enu_m_s * flown.mass_kg
                + body.start_sample.cg_velocity_enu_m_s * body.mass_kg;
            assert!(
                (after - before).length() < 1e-9 * before.length(),
                "{after:?} against {before:?}"
            );
        }
        // The sustainer climbs on after the second split, past where it parted.
        let apogee = result.event(EventKind::Apogee).unwrap().sample;
        assert!(apogee.time_s > middle_out_s);
        assert!(apogee.height_above_ground_m > splits[1].height_above_ground_m + 100.0);
        // The same flight to the bit, run again.
        let again = three_staged(&rocket, burnout_chain().1)
            .unwrap()
            .run(&mut ())
            .unwrap();
        assert_eq!(again.final_sample, result.final_sample);
        assert_eq!(again.bodies, result.bodies);
    }

    #[test]
    fn a_motor_lit_by_the_first_separation_counts_from_it_at_the_second() {
        // The middle lights at the first separation, so its burnout has no time before the
        // flight; the second separation is timed after it. At the second split the middle must be
        // counted lit from the first (as `Ignition::Separation` says), so its body leaves with
        // the motor's dry mass, not its loaded one, and the spent check sees it burn.
        let rocket = three_stage(
            Ignition::Separation { delay_s: 0.0 },
            Ignition::Separation { delay_s: 0.0 },
        );
        let flight = |second_s: f64| {
            three_staged(&rocket, |sim| {
                vec![
                    Separation::new(
                        Trigger::Burnout {
                            motor: motor_index(sim, BOOSTER_MOUNT),
                            delay_s: 0.0,
                        },
                        1,
                    ),
                    Separation::new(Trigger::Time { time_s: second_s }, 0),
                ]
            })
            .unwrap()
        };
        let probe = flight(30.0);
        let booster_out_s = booster_burnout_s(&probe);
        let middle = &probe.assembly().motors[motor_index(&probe, MIDDLE_MOUNT)];
        let middle_out_s = booster_out_s + middle.mounted.motor.burnout_time_s();
        let dry_kg = middle.dry_mass_properties().mass_kg;
        let loaded_kg = middle.mass_properties_lit(0.0, None).mass_kg;
        assert!(loaded_kg > dry_kg + 0.05);
        let result = flight(middle_out_s + 0.5).run(&mut ()).unwrap();
        let middle_body = result.bodies.iter().find(|body| body.body == 2).unwrap();
        let structure_kg = probe.assembly().layout.stages[1].mass.mass_kg;
        assert!(
            (middle_body.mass_kg - (structure_kg + dry_kg)).abs() < 1e-9,
            "{} against {} + {}",
            middle_body.mass_kg,
            structure_kg,
            dry_kg
        );
        // Timed while the middle still burns, the second separation is refused by its burnout.
        let error = flight(middle_out_s - 0.2).run(&mut ()).unwrap_err();
        assert!(
            matches!(error, SimError::Domain { what, value }
                if what.contains("aft body's motors must have burned out")
                    && (value - middle_out_s).abs() < 1e-9),
            "{error}"
        );
    }

    #[test]
    fn several_separations_refuse_what_they_cannot_fly() {
        let (rocket, separations) = burnout_chain();
        let sim = || {
            Simulation::new(
                &rocket,
                CONFIGURATION,
                Environment::standard(site()).unwrap(),
                Rail::vertical(6.0),
                FlightSettings::default(),
            )
            .unwrap()
        };
        let (booster, middle) = (
            motor_index(&sim(), BOOSTER_MOUNT),
            motor_index(&sim(), MIDDLE_MOUNT),
        );
        let at = |motor, after_stage| {
            Separation::new(
                Trigger::Burnout {
                    motor,
                    delay_s: 0.0,
                },
                after_stage,
            )
        };
        // Boundaries that don't move forward.
        let error = sim()
            .with_separations(vec![at(middle, 0), at(booster, 1)])
            .unwrap_err();
        assert!(
            matches!(error, SimError::Domain { what, value }
                if what.contains("forward of the one before") && value == 1.0),
            "{error}"
        );
        // Times known before the flight in the other order.
        let error = sim()
            .with_separations(vec![
                Separation::new(Trigger::Time { time_s: 9.0 }, 1),
                Separation::new(Trigger::Time { time_s: 8.0 }, 0),
            ])
            .unwrap_err();
        assert!(
            matches!(error, SimError::Domain { what, value }
                if what.contains("before the separation ahead of it") && value == 8.0),
            "{error}"
        );
        // Ejections with more than one separation, in either builder order.
        let ejection = crate::Ejection::aft_of(Trigger::Apogee, "nose");
        let error = sim()
            .with_separations(separations(&sim()))
            .unwrap()
            .with_ejections(vec![ejection.clone()])
            .unwrap_err();
        assert!(
            matches!(error, SimError::Unsupported { what } if what.contains("more than one separation")),
            "{error}"
        );
        let error = sim()
            .with_ejections(vec![ejection])
            .unwrap()
            .with_separations(separations(&sim()))
            .unwrap_err();
        assert!(
            matches!(error, SimError::Unsupported { what } if what.contains("more than one separation")),
            "{error}"
        );
        // A body with no device of its own.
        let error = sim()
            .with_recovery(vec![
                Device::new(
                    "sustainer main",
                    DeviceDrag::canopy(CanopyType::FlatCircular, 1.2),
                    Trigger::Apogee,
                ),
                Device::new(
                    "booster tumble",
                    DeviceDrag::tumbling_stages(sim().assembly(), (2, 2)).unwrap(),
                    BOOSTER_AT_SEPARATION,
                )
                .on_body(1),
            ])
            .unwrap()
            .with_separations(separations(&sim()))
            .unwrap_err();
        assert!(
            matches!(error, SimError::Domain { what, value }
                if what.contains("every body needs one") && value == 2.0),
            "{error}"
        );
        // A first separation that leaves nothing ahead of it to burn, with a second to come: the
        // middle and the sustainer never light.
        let unlit = three_stage(Ignition::Never, Ignition::Never);
        let error = three_staged(&unlit, |sim| {
            vec![
                at(motor_index(sim, BOOSTER_MOUNT), 1),
                Separation::new(Trigger::Time { time_s: 40.0 }, 0),
            ]
        })
        .unwrap()
        .run(&mut ())
        .unwrap_err();
        assert!(
            matches!(error, SimError::Domain { what, .. }
                if what.contains("leaving nothing ahead to burn")),
            "{error}"
        );
        // The second separation's trigger comes before the first's: the middle can't drop while
        // the booster still holds it.
        let error = three_staged(&rocket, |sim| {
            vec![
                Separation::new(Trigger::Apogee, 1),
                at(motor_index(sim, MIDDLE_MOUNT), 0),
            ]
        })
        .unwrap()
        .run(&mut ())
        .unwrap_err();
        assert!(
            matches!(error, SimError::Domain { what, .. }
                if what.contains("fires before the separation ahead of it")),
            "{error}"
        );
    }

    #[test]
    fn the_base_keeps_its_drag_through_every_burn_of_a_powered_separation() {
        // The whole base keeps its coasting drag while a motor burns (ADR-491), so the axial
        // coefficient doesn't step at a burnout, the booster's or the sustainer's lit after the
        // separation. With the motor's area taken off the base, it stepped up 13% and 15%.
        let rocket = two_stage(Ignition::Burnout {
            mount: BOOSTER_MOUNT.to_owned(),
            delay_s: 1.0,
        });
        let sim = staged(&rocket, |sim| {
            Separation::new(
                Trigger::Burnout {
                    motor: motor_index(sim, BOOSTER_MOUNT),
                    delay_s: 0.5,
                },
                0,
            )
        });
        let mut starts = StepStarts::default();
        let result = sim.run(&mut starts).unwrap();
        for burnout_s in [
            booster_burnout_s(&sim),
            time_of(&result, EventKind::Burnout),
        ] {
            // The coefficient's relative step across the burnout, from the last step start before
            // it to the first at or after it. The airspeed changes between the two, and near
            // Mach 1 the coefficient with it, so the second is carried to the first's Mach number
            // along the coasting curve's slope to the step start after it.
            let at = starts.0.iter().position(|s| s.time_s >= burnout_s).unwrap();
            let (before, after, next) = (&starts.0[at - 1], &starts.0[at], &starts.0[at + 1]);
            assert!(before.thrust_n > 0.0);
            assert!(after.thrust_n == 0.0 && next.thrust_n == 0.0);
            let slope =
                (next.axial_coefficient - after.axial_coefficient) / (next.mach - after.mach);
            let carried = after.axial_coefficient + slope * (before.mach - after.mach);
            let step = carried / before.axial_coefficient - 1.0;
            assert!(step.abs() < 0.002, "{step} at {burnout_s} s");
        }
    }

    #[test]
    fn a_drag_scale_holds_through_a_powered_separation() {
        // A drag scale isn't the whole stack's, as a table is: the sustainer lit after the
        // separation keeps it. Across the separation the axial coefficient steps from the stack's
        // to the sustainer's, both read at the instant itself. Scaled on both sides, the step is
        // the unscaled flight's; dropped at the separation, it would be smaller by the scale:
        // −4.8% here, with the scale left off the sustainer. The step moves with the Mach number,
        // and the draggier flight is slower, so it is read at the unscaled flight's Mach number
        // between two separations, one sooner after the burnout.
        let rocket = two_stage(Ignition::Burnout {
            mount: BOOSTER_MOUNT.to_owned(),
            delay_s: 1.0,
        });
        let step = |scale: f64, delay_s: f64| {
            let sim = staged(&rocket, |sim| {
                Separation::new(
                    Trigger::Burnout {
                        motor: motor_index(sim, BOOSTER_MOUNT),
                        delay_s,
                    },
                    0,
                )
            })
            .with_drag_scale(scale)
            .unwrap();
            let mut ends = StepEnds::default();
            let result = sim.run(&mut ends).unwrap();
            // The step that ends at the separation, and the one that starts there.
            let separated_s = time_of(&result, EventKind::Separation);
            let at = ends
                .0
                .iter()
                .position(|(start, _)| start.time_s >= separated_s)
                .unwrap();
            let (before, after) = (&ends.0[at - 1].1, &ends.0[at].0);
            // One instant, with the booster aboard and then without it. The samples are at each
            // body's own center of mass, and the sustainer's is higher, where the air is colder:
            // 6.5 K/km (the standard atmosphere's) is 1.1e-5 of the Mach number a meter.
            assert_eq!(before.time_s, after.time_s);
            assert!(
                after.mass_kg < 0.9 * before.mass_kg,
                "{} kg, then {} kg",
                before.mass_kg,
                after.mass_kg
            );
            let climbed_m = after.height_above_ground_m - before.height_above_ground_m;
            assert!((0.0..5.0).contains(&climbed_m), "{climbed_m} m");
            let warmer = after.mach / before.mach - 1.0;
            assert!(
                (warmer - 1.1e-5 * climbed_m).abs() < 2e-6,
                "{warmer} over {climbed_m} m"
            );
            (
                after.axial_coefficient / before.axial_coefficient,
                before.mach,
            )
        };
        let (plain, plain_mach) = step(1.0, 0.5);
        let (early, early_mach) = step(1.05, 0.44);
        let (late, late_mach) = step(1.05, 0.5);
        assert!(
            late_mach < plain_mach && plain_mach < early_mach,
            "{late_mach} {plain_mach} {early_mach}"
        );
        let share = (plain_mach - late_mach) / (early_mach - late_mach);
        let scaled = late + share * (early - late);
        let change = scaled / plain - 1.0;
        assert!(
            change.abs() < 0.001,
            "{change}: {plain} at Mach {plain_mach}, {early} at {early_mach} and {late} at {late_mach}"
        );
    }

    #[test]
    fn staging_refuses_what_it_cannot_fly() {
        // A drag table or drag model is the whole stack's; the sustainer would fly it on the
        // wrong shape.
        let rocket = two_stage(Ignition::Burnout {
            mount: BOOSTER_MOUNT.to_owned(),
            delay_s: 1.0,
        });
        let booster = motor_index(
            &Simulation::new(
                &rocket,
                CONFIGURATION,
                Environment::standard(site()).unwrap(),
                Rail::vertical(6.0),
                FlightSettings::default(),
            )
            .unwrap(),
            BOOSTER_MOUNT,
        );
        type Override = fn(Simulation) -> Simulation;
        let overrides: [(Override, &str); 2] = [
            (|sim| sim.with_drag_table(constant_drag(0.5)), "a table"),
            (|sim| sim.with_drag_model(ConstantDrag(0.5)), "a drag model"),
        ];
        for (with_override, flown) in overrides {
            let sim = with_override(
                Simulation::new(
                    &rocket,
                    CONFIGURATION,
                    Environment::standard(site()).unwrap(),
                    Rail::vertical(6.0),
                    FlightSettings::default(),
                )
                .unwrap(),
            );
            let tumble = DeviceDrag::tumbling_stages(sim.assembly(), (1, 1)).unwrap();
            let sim = sim
                .with_recovery(vec![
                    Device::new(
                        "sustainer main",
                        DeviceDrag::canopy(CanopyType::FlatCircular, 1.2),
                        Trigger::Apogee,
                    ),
                    Device::new("booster tumble", tumble, BOOSTER_AT_SEPARATION).on_body(1),
                ])
                .unwrap();
            let error = sim
                .with_separation(Separation::new(
                    Trigger::Burnout {
                        motor: booster,
                        delay_s: 0.5,
                    },
                    0,
                ))
                .unwrap()
                .run(&mut ())
                .unwrap_err();
            assert!(
                matches!(error, SimError::Domain { what, .. }
                if what.starts_with("time of a powered separation (a drag table or drag model")),
                "{flown} flown past a powered separation: {error:?}"
            );
        }

        // A separation timed before the booster burns out, and a delay out of its domain.
        for (motor_delay_s, what) in [(-0.5, "negative delay"), (f64::NAN, "delay NaN")] {
            let error = Simulation::new(
                &rocket,
                CONFIGURATION,
                Environment::standard(site()).unwrap(),
                Rail::vertical(6.0),
                FlightSettings::default(),
            )
            .unwrap()
            .with_separation(Separation::new(
                Trigger::Burnout {
                    motor: booster,
                    delay_s: motor_delay_s,
                },
                0,
            ))
            .expect_err(what);
            assert!(
                matches!(error, SimError::Domain { what, .. } if what.contains("after a motor's burnout")),
                "{what}: {error:?}"
            );
        }
        let error = Simulation::new(
            &rocket,
            CONFIGURATION,
            Environment::standard(site()).unwrap(),
            Rail::vertical(6.0),
            FlightSettings::default(),
        )
        .unwrap()
        .with_separation(Separation::new(Trigger::Time { time_s: 0.5 }, 0))
        .expect_err("the booster still burning");
        let burnout_s = rocket.assemble(CONFIGURATION).unwrap().motors[booster]
            .mounted
            .motor
            .burnout_time_s();
        assert!(
            matches!(error, SimError::Domain { value, .. } if value == burnout_s),
            "{error:?}"
        );

        // A booster whose device waits for its own apogee would coast there with no drag.
        let sim = staged_with(&rocket, Rail::vertical(6.0), Trigger::Apogee, |_| {
            Separation::new(
                Trigger::Burnout {
                    motor: booster,
                    delay_s: 0.5,
                },
                0,
            )
        })
        .unwrap();
        let error = sim.run(&mut ()).expect_err("a booster with nothing open");
        let nothing_open = |error: &SimError| {
            matches!(error, SimError::Domain { what, value }
                if what.contains("booster has no airframe drag") && (value - (burnout_s + 0.5)).abs() < 1e-12)
        };
        assert!(nothing_open(&error), "{error:?}");
        // Nor one that opens after the split: any lag leaves a coast with nothing open.
        let rocket_sim = Simulation::new(
            &rocket,
            CONFIGURATION,
            Environment::standard(site()).unwrap(),
            Rail::vertical(6.0),
            FlightSettings::default(),
        )
        .unwrap();
        let tumble = DeviceDrag::tumbling_stages(rocket_sim.assembly(), (1, 1)).unwrap();
        let error = rocket_sim
            .with_recovery(vec![
                Device::new(
                    "sustainer main",
                    DeviceDrag::canopy(CanopyType::FlatCircular, 1.2),
                    Trigger::Apogee,
                ),
                Device::new("booster tumble", tumble, BOOSTER_AT_SEPARATION)
                    .with_lag_s(0.1)
                    .on_body(1),
            ])
            .unwrap()
            .with_separation(Separation::new(
                Trigger::Burnout {
                    motor: booster,
                    delay_s: 0.5,
                },
                0,
            ))
            .unwrap()
            .run(&mut ())
            .expect_err("a booster whose device opens after the split");
        assert!(nothing_open(&error), "{error:?}");

        // A rule of its own for the fins at an angle is the whole stack's: the sustainer flown on
        // the default one instead would be neither.
        let error = staged_with(&rocket, Rail::vertical(6.0), BOOSTER_AT_SEPARATION, |_| {
            Separation::new(
                Trigger::Burnout {
                    motor: booster,
                    delay_s: 0.5,
                },
                0,
            )
        })
        .unwrap()
        .with_fins_at_angle(hpr_aero::FinsAtAngle::SinAlpha)
        .run(&mut ())
        .expect_err("a sustainer on another rule than its stack's");
        assert!(
            matches!(error, SimError::Domain { what, .. }
                if what.contains("a rule of your own for the fins")),
            "{error:?}"
        );

        // A separation timed from the sustainer it lights could never fire.
        let lit_by_it = two_stage(Ignition::Separation { delay_s: 0.0 });
        let error = staged_with(
            &lit_by_it,
            Rail::vertical(6.0),
            BOOSTER_AT_SEPARATION,
            |sim| {
                Separation::new(
                    Trigger::Burnout {
                        motor: motor_index(sim, SUSTAINER_MOUNT),
                        delay_s: 0.5,
                    },
                    0,
                )
            },
        )
        .expect_err("a separation that could never fire");
        let sustainer = rocket
            .assemble(CONFIGURATION)
            .unwrap()
            .motors
            .iter()
            .position(|m| m.mount == SUSTAINER_MOUNT)
            .unwrap();
        assert!(
            matches!(error, SimError::Domain { what, value }
                if what.contains("could never fire") && value == sustainer as f64),
            "{error:?}"
        );

        // A sustainer with a canopy already open is in the point-mass descent, which can't fly
        // it under thrust.
        let sim = Simulation::new(
            &rocket,
            CONFIGURATION,
            Environment::standard(site()).unwrap(),
            Rail::vertical(6.0),
            FlightSettings::default(),
        )
        .unwrap();
        let tumble = DeviceDrag::tumbling_stages(sim.assembly(), (1, 1)).unwrap();
        let error = sim
            .with_recovery(vec![
                Device::new(
                    "sustainer main",
                    DeviceDrag::canopy(CanopyType::FlatCircular, 1.2),
                    Trigger::Time { time_s: 1.0 },
                ),
                Device::new("booster tumble", tumble, BOOSTER_AT_SEPARATION).on_body(1),
            ])
            .unwrap()
            .with_separation(Separation::new(
                Trigger::Burnout {
                    motor: booster,
                    delay_s: 0.5,
                },
                0,
            ))
            .unwrap()
            .run(&mut ())
            .expect_err("a powered separation in the descent");
        assert!(
            matches!(error, SimError::Domain { what, .. } if what.contains("still has a motor to burn")),
            "{error:?}"
        );
    }

    #[test]
    fn an_air_start_lights_at_its_time_and_burns_on_its_own_clock() {
        // No separation: the sustainer lights 3 s after launch with the spent booster still on.
        let rocket = two_stage(Ignition::Time { time_s: 3.0 });
        let sim = Simulation::new(
            &rocket,
            CONFIGURATION,
            Environment::standard(site()).unwrap(),
            Rail::vertical(6.0),
            FlightSettings::default(),
        )
        .unwrap()
        .with_recovery(vec![Device::new(
            "main",
            DeviceDrag::canopy(CanopyType::FlatCircular, 1.5),
            Trigger::Apogee,
        )])
        .unwrap();
        let sustainer = motor_index(&sim, SUSTAINER_MOUNT);
        let result = sim.run(&mut ()).unwrap();
        let lit = result.event(EventKind::Ignition(sustainer)).unwrap().sample;
        assert_eq!(lit.time_s, 3.0);
        // Lit, it is still loaded: the booster spent, the sustainer full.
        let mut ignition_s = vec![Some(0.0); sim.assembly().motors.len()];
        ignition_s[sustainer] = Some(3.0);
        let expected = sim.assembly().mass_properties_lit(3.0, &ignition_s);
        assert!((lit.mass_kg - expected.mass_kg).abs() < 1e-12 * expected.mass_kg);
        let full = sim.assembly().motors[sustainer]
            .mass_properties(0.0)
            .mass_kg;
        let dry = sim.assembly().motors[sustainer]
            .dry_mass_properties()
            .mass_kg;
        let booster_dry = sim.assembly().dry_mass_properties().mass_kg - dry;
        assert!(
            (lit.mass_kg - (booster_dry + full)).abs() < 1e-9,
            "{}",
            lit.mass_kg
        );
        // It burns out on its own clock, and the rocket lands with both motors spent.
        let i175 = &sim.assembly().motors[sustainer].mounted.motor;
        assert!(
            (time_of(&result, EventKind::Burnout) - (3.0 + i175.burnout_time_s())).abs() < 1e-12
        );
        let spent = sim.assembly().dry_mass_properties().mass_kg;
        assert!((result.final_sample.mass_kg - spent).abs() < 1e-12 * spent);
        assert_eq!(result.termination, Termination::GroundHit);
    }

    /// The two-stage design flown whole from a 6 m vertical rail in calm standard air, with no
    /// recovery and the sustainer lit by `ignition`: its summary, its result and its assembly.
    fn flown_whole(
        ignition: Ignition,
    ) -> (
        crate::metrics::FlightSummary,
        FlightResult,
        hpr_design::Assembly,
    ) {
        let sim = Simulation::new(
            &two_stage(ignition),
            CONFIGURATION,
            Environment::standard(site()).unwrap(),
            Rail::vertical(6.0),
            FlightSettings::default(),
        )
        .unwrap();
        let mut metrics = crate::metrics::FlightMetrics::new();
        let result = sim.run(&mut metrics).unwrap();
        let summary = metrics.summary(&result, sim.environment()).unwrap();
        (summary, result, sim.assembly().clone())
    }

    #[test]
    fn a_motor_lit_after_the_apogee_warns_and_its_second_climb_is_the_top() {
        // #1236: the stack climbs straight up in calm air on its booster, the sustainer carried
        // unlit; lit half a second past that apogee, still nose up, it climbs again, higher.
        let (never, never_result, _) = flown_whole(Ignition::Never);
        assert!(never.late_ignitions.is_empty());
        assert!(never.max_height_after_late_ignition_m.is_none());
        let apogee = never.apogee.unwrap();
        let lit_s = apogee.time_s + 0.5;
        let (late, result, assembly) = flown_whole(Ignition::Time { time_s: lit_s });
        // The same flight up to the ignition: the same apogee.
        assert_eq!(late.apogee, never.apogee);
        let sustainer = assembly
            .motors
            .iter()
            .position(|m| m.mount == SUSTAINER_MOUNT)
            .unwrap();
        let [lit] = late.late_ignitions[..] else {
            panic!("{:?}", late.late_ignitions);
        };
        assert_eq!(lit.motor, sustainer);
        assert_eq!(lit.time_s, lit_s);
        assert!((lit.after_apogee_s - 0.5).abs() < 1e-12, "{lit:?}");
        let top = late.max_height_after_late_ignition_m.unwrap();
        assert!(
            top.value > apogee.height_above_ground_m + 100.0 && top.time_s > lit_s,
            "{top:?} against {apogee:?}"
        );
        // The staging page's figures: 2,150 m (7,054 ft) at 17.0 s, then 3,200 m (10,500 ft) at
        // 32.0 s, the flight's to three and two significant digits, the feet converted from the
        // meters printed.
        let to_digits = |value: f64, digits: i32| {
            let unit = 10_f64.powf(value.abs().log10().floor() + 1.0 - f64::from(digits));
            (value / unit).round() * unit
        };
        assert_eq!(
            to_digits(apogee.height_above_ground_m, 3),
            2150.0,
            "{apogee:?}, {top:?}"
        );
        assert_eq!((2150.0_f64 / 0.3048).round(), 7054.0);
        assert_eq!(to_digits(top.value, 2), 3200.0, "{top:?}");
        assert_eq!(to_digits(3200.0 / 0.3048, 3), 10_500.0);
        // Their times, 17.0 s and 32.0 s.
        for (value, page, within) in [(apogee.time_s, 17.0, 0.05), (top.time_s, 32.0, 0.05)] {
            assert!(
                (value - page).abs() < within,
                "{value} against the page's {page}: {top:?}"
            );
        }
        // The flight's highest height takes the second peak; without the ignition it is the
        // apogee's.
        let highest = crate::issues::highest_height_m(&result, &late);
        assert!(highest >= top.value, "{highest} against {top:?}");
        let never_top = crate::issues::highest_height_m(&never_result, &never);
        assert!(
            never_top >= apogee.height_above_ground_m && never_top < top.value,
            "{never_top} against {apogee:?} and {top:?}"
        );
        // The warning names the motor, its time and the time since the apogee, and the climb.
        let warned = crate::issues::late_ignition_issue_warnings(&assembly, &result, &late);
        assert_eq!(warned.len(), 1);
        assert_eq!(warned[0].number(), 1236);
        assert_eq!(warned[0].parts, [SUSTAINER_MOUNT]);
        let message = warned[0].message();
        let designation = &assembly.motors[sustainer].mounted.designation;
        for needle in [
            designation.as_str(),
            &format!("at {lit_s:.1} s, 0.5 s after it"),
            "above the apogee, so the apogee reads low",
        ] {
            assert!(message.contains(needle), "{needle:?} not in {message}");
        }
        // A body split from the flight after the ignition that coasts higher still sets the top
        // the warning gives; one split before the ignition doesn't. The serial plan's booster
        // stands in for it.
        let staged = serial_plan()
            .run(&mut crate::metrics::FlightMetrics::new())
            .unwrap();
        let mut body = staged.bodies[0].clone();
        body.final_sample.height_above_ground_m = top.value + 50.0;
        let highest_with = |start_s: f64| {
            let mut split = result.clone();
            let mut body = body.clone();
            body.start_sample.time_s = start_s;
            split.bodies.push(body);
            let warned = crate::issues::late_ignition_issue_warnings(&assembly, &split, &late);
            match warned[0].detail {
                Some(crate::issues::IssueDetail::LateIgnitions { highest_m, .. }) => highest_m,
                _ => panic!("{warned:?}"),
            }
        };
        assert_eq!(highest_with(lit_s + 1.0), top.value + 50.0);
        assert_eq!(highest_with(lit_s - 1.0), top.value);
        // Lit before the apogee, as the air start does, it meets none.
        let (early, result, assembly) = flown_whole(Ignition::Time { time_s: 3.0 });
        assert!(early.late_ignitions.is_empty());
        assert!(crate::issues::late_ignition_issue_warnings(&assembly, &result, &early).is_empty());
    }

    #[test]
    fn a_motor_lit_falling_with_no_apogee_before_it_warns_of_2124() {
        // #2124 on both sides. The flight lit past its apogee meets #1236 alone: its apogee came
        // first. The same flight as if begun in the air on its way down, its apogee event gone
        // and no late ignition listed, as `FlightMetrics` leaves one, meets #2124 alone, naming
        // the sustainer's mount. Lit on the way up with no apogee yet, it meets neither.
        use crate::issues::{KnownIssue, late_ignition_issue_warnings};
        let (never, _, _) = flown_whole(Ignition::Never);
        let lit_s = never.apogee.unwrap().time_s + 0.5;
        let (late, result, assembly) = flown_whole(Ignition::Time { time_s: lit_s });
        let issues = |result: &FlightResult, summary: &crate::metrics::FlightSummary| {
            late_ignition_issue_warnings(&assembly, result, summary)
                .into_iter()
                .map(|warning| (warning.issue, warning.parts))
                .collect::<Vec<_>>()
        };
        assert_eq!(
            issues(&result, &late),
            [(
                KnownIssue::MotorLitAfterApogee,
                vec![SUSTAINER_MOUNT.to_owned()]
            )]
        );
        let ignition = result
            .events
            .iter()
            .find(|event| matches!(event.kind, EventKind::Ignition(_)))
            .unwrap();
        assert!(ignition.sample.vertical_speed_m_s < 0.0, "{ignition:?}");
        let mut from_the_air = result.clone();
        from_the_air
            .events
            .retain(|event| event.kind != EventKind::Apogee);
        let mut unlisted = late.clone();
        unlisted.late_ignitions.clear();
        unlisted.max_height_after_late_ignition_m = None;
        assert_eq!(
            issues(&from_the_air, &unlisted),
            [(
                KnownIssue::LitWithoutApogee,
                vec![SUSTAINER_MOUNT.to_owned()]
            )]
        );
        // An apogee after the ignition, the late climb's own top, leaves it unseen still.
        let mut climbed = from_the_air.clone();
        let mut top = *ignition;
        top.kind = EventKind::Apogee;
        top.sample.time_s = lit_s + 10.0;
        climbed.events.push(top);
        assert_eq!(
            issues(&climbed, &unlisted),
            [(
                KnownIssue::LitWithoutApogee,
                vec![SUSTAINER_MOUNT.to_owned()]
            )]
        );
        // Climbing when lit: on the way up, not a late ignition.
        let mut rising = from_the_air.clone();
        for event in &mut rising.events {
            if matches!(event.kind, EventKind::Ignition(_)) {
                event.sample.vertical_speed_m_s = 5.0;
            }
        }
        assert_eq!(issues(&rising, &unlisted), []);
        let mut no_mach = unlisted.clone();
        no_mach.max_mach = None;
        assert_eq!(issues(&from_the_air, &no_mach), []);
        let [warning] = &late_ignition_issue_warnings(&assembly, &from_the_air, &unlisted)[..]
        else {
            panic!("one warning");
        };
        assert!(!warning.issue.has_mach_condition());
        let message = warning.message();
        for words in [
            "issue #2124: a motor lit as the flight, begun in the air on its way down, fell",
            "#1236's warning doesn't fire",
            "both read low, the side that flatters a ceiling",
        ] {
            assert!(message.contains(words), "{words:?} not in {message}");
        }
    }

    #[test]
    fn a_sustainer_unstable_after_the_split_warns() {
        // #670: the serial plan's sustainer keeps its margin, least at the split, so it meets
        // none; its fins taken off, the stack still flies on the booster's fins, but the
        // sustainer alone is unstable from the split.
        let sim = serial_plan();
        let mut metrics = crate::metrics::FlightMetrics::new();
        let result = sim.run(&mut metrics).unwrap();
        let summary = metrics.summary(&result, sim.environment()).unwrap();
        let least = summary.min_sustainer_static_margin_cal.unwrap();
        assert_eq!(least.time_s, time_of(&result, EventKind::Separation));
        assert!(least.value > 0.0, "{least:?}");
        assert!(crate::issues::sustainer_issue_warnings(&summary).is_empty());
        let mut finless = two_stage(Ignition::Burnout {
            mount: BOOSTER_MOUNT.to_owned(),
            delay_s: 1.0,
        });
        finless.stages[0].components[1]
            .children
            .retain(|child| child.id != "sustainer-fins");
        let sim = staged(&finless, |sim| {
            Separation::new(
                Trigger::Burnout {
                    motor: motor_index(sim, BOOSTER_MOUNT),
                    delay_s: 0.5,
                },
                0,
            )
        });
        let mut metrics = crate::metrics::FlightMetrics::new();
        let result = sim.run(&mut metrics).unwrap();
        let summary = metrics.summary(&result, sim.environment()).unwrap();
        let split_s = time_of(&result, EventKind::Separation);
        let least = summary.min_sustainer_static_margin_cal.unwrap();
        assert!(least.value < 0.0 && least.time_s >= split_s, "{least:?}");
        // Before the split the stack is stable: the flight's least margin is the sustainer's.
        assert_eq!(summary.min_static_margin_cal, Some(least));
        let warned = crate::issues::sustainer_issue_warnings(&summary);
        assert_eq!(warned.len(), 1);
        assert_eq!(warned[0].number(), 670);
        assert!(warned[0].message().contains("after the stages part"));
        // A rocket of one stage has no sustainer.
        let (whole, _, _) = flown_whole(Ignition::Launch);
        assert!(whole.min_sustainer_static_margin_cal.is_none());
    }

    /// The single-stage design with its motor mount a cluster of three tubes on a ring of radius
    /// `A` (at 0°, 120° and 240°) holding its I175 in each, and `failed` the tubes whose motor
    /// fails. The tubes would not fit its airframe; the equations don't ask.
    fn cluster_of_three(failed: Vec<usize>) -> hpr_design::Assembly {
        let mut rocket = design("synthetic-54mm-three-fin");
        let mount = rocket.stages[0].components[1]
            .children
            .iter_mut()
            .find(|c| c.id == SUSTAINER_MOUNT)
            .unwrap();
        let hpr_design::Part::InnerTube(tube) = &mut mount.part else {
            panic!("an inner tube");
        };
        tube.cluster_m = [0.0_f64, 120.0, 240.0]
            .iter()
            .map(|a| [A * a.to_radians().cos(), A * a.to_radians().sin()])
            .collect();
        rocket.configurations[0].motors[0].failed_tubes = failed;
        let id = rocket.configurations[0].id.clone();
        rocket.assemble(&id).unwrap()
    }

    /// The cluster's ring radius, m.
    const A: f64 = 0.02;

    /// The angular acceleration of `assembly` at rest in a vacuum, `t` seconds into the burn, its
    /// motors lit as it says, and the evaluation.
    fn at_rest(assembly: &hpr_design::Assembly, t: f64) -> (DVec3, crate::dynamics::Evaluation) {
        use crate::dynamics::{Conditions, Phase, Vehicle};
        let ignition_s = assembly.ignition_times_s(|_| None);
        let aero = hpr_aero::AeroModel::new(&assembly.layout).unwrap();
        let vehicle = Vehicle::lit(assembly.clone(), aero, ignition_s).unwrap();
        let environment = analytic_environment(UniformAir::vacuum(), 9.806_65);
        let state = crate::state::State {
            position_enu_m: DVec3::new(0.0, 0.0, 1000.0),
            velocity_enu_m_s: DVec3::ZERO,
            attitude: DQuat::IDENTITY,
            body_rate_rad_s: DVec3::ZERO,
        };
        let evaluation = vehicle
            .evaluate(
                &environment,
                0.0,
                Conditions {
                    phase: Phase::Free,
                    window: (t - 0.1, t + 0.1),
                    drag_area_m2: 0.0,
                    pivot: None,
                },
                t,
                &state.to_array(),
            )
            .unwrap();
        (
            DVec3::from_slice(&evaluation.derivative[10..13]),
            evaluation,
        )
    }

    /// The angular acceleration the lit motors' thrust gives `assembly` at rest, by hand: each
    /// lit motor pushes `T ẑ` at its nozzle `pᵢ`, so about the center of mass `c` the moment is
    /// `M = Σ (pᵢ − c) × T ẑ = T (Σ (yᵢ − c_y), −Σ (xᵢ − c_x), 0)`, and `ω̇ = I_c⁻¹ M`.
    fn by_hand(assembly: &hpr_design::Assembly, t: f64) -> DVec3 {
        let lit = assembly.ignition_times_s(|_| None);
        let mass = assembly.mass_properties_lit(t, &lit);
        let c = mass.cg_m;
        let mut moment = DVec3::ZERO;
        for (placed, ignition) in assembly.motors.iter().zip(&lit) {
            if ignition.is_some() {
                let thrust = placed.mounted.motor.thrust_at_pressure_n(t, 0.0);
                let (x, y) = (placed.nozzle_m.x - c.x, placed.nozzle_m.y - c.y);
                moment += DVec3::new(thrust * y, -thrust * x, 0.0);
            }
        }
        mass.inertia_kg_m2.inverse() * moment
    }

    /// Three motors in one mount sum their thrust and their mass: at rest, 1 s into the burn, the
    /// cluster pushes three times the one motor's thrust and weighs the structure and three
    /// motors. On the ring the thrusts balance, so it turns only as far as its center of mass sits
    /// off the axis (its rail buttons put it 0.033 mm aside at 1 s): as the hand calculation
    /// says, to the mass-flow terms (below), 3.2e-6 of it here; the check allows 1e-5.
    #[test]
    fn a_cluster_sums_its_motors_thrust_and_mass() {
        let assembly = cluster_of_three(Vec::new());
        assert_eq!(assembly.motors.len(), 3);
        let motor = &assembly.motors[0].mounted.motor;
        let t = 1.0;
        let (omega_dot, evaluation) = at_rest(&assembly, t);
        // In a vacuum the thrust is the curve's plus the exit's full pressure term.
        let one = motor.thrust_at_pressure_n(t, 0.0);
        assert!((evaluation.thrust_n - 3.0 * one).abs() <= 1e-12 * one);
        let want = assembly.layout.structure.mass_kg + 3.0 * motor.state(t).total.mass_kg;
        assert!((evaluation.mass.mass_kg - want).abs() <= 1e-12 * want);
        let want = by_hand(&assembly, t);
        let error = (omega_dot - want).length() / want.length();
        assert!(error <= 1e-5, "{omega_dot:?} vs {want:?}: {error:e}");
    }

    /// A motor out gives the pitch moment the hand calculation predicts (Loft lesson L31, whose
    /// clusters were on the axis only). With the motor at 0° out, the two lit at 120° and 240°
    /// push on the side away from it: `Σ xᵢ = −A`, `Σ yᵢ = 0`, so about the center of mass `c`
    /// (pulled toward the loaded motor) the moment is `T (−2 c_y, A + 2 c_x, 0)`, a pitch about
    /// `+y` that leans the nose toward the motor out, 225 times the full cluster's; the rocket's
    /// products of inertia (its fins and rail buttons) turn a little of it into roll and yaw
    /// through `I_c⁻¹`. The rest of the equations add the mass-flow terms (the center's own motion
    /// as two motors burn and one doesn't, and the jets'), which here are 3.7e-7 of it; the check
    /// allows 1e-6.
    #[test]
    fn cluster_motor_out_produces_pitch_moment() {
        let assembly = cluster_of_three(vec![0]);
        let fails: Vec<bool> = assembly.motors.iter().map(|m| m.fails).collect();
        assert_eq!(fails, [true, false, false]);
        let t = 1.0;
        let (omega_dot, evaluation) = at_rest(&assembly, t);
        let motor = &assembly.motors[1].mounted.motor;
        let thrust = motor.thrust_at_pressure_n(t, 0.0);
        assert!((evaluation.thrust_n - 2.0 * thrust).abs() <= 1e-12 * thrust);
        let lit = assembly.ignition_times_s(|_| None);
        let mass = assembly.mass_properties_lit(t, &lit);
        let c = mass.cg_m;
        assert!(c.x > 1e-3, "{c:?}");
        let moment = DVec3::new(-2.0 * thrust * c.y, thrust * (A + 2.0 * c.x), 0.0);
        let want = mass.inertia_kg_m2.inverse() * moment;
        // The numbers the design page works through: 193.98 N, 1.33 mm, 4.396 N m, 41.80 rad/s².
        assert!((thrust - 193.98).abs() < 5e-3 && (c.x - 1.33e-3).abs() < 5e-6);
        assert!((moment.y - 4.396).abs() < 5e-4 && (want.y - 41.80).abs() < 5e-3);
        assert!(((by_hand(&assembly, t) - want).length()) <= 1e-12 * want.length());
        assert!(want.y > 0.0);
        let error = (omega_dot - want).length() / want.length();
        assert!(error <= 1e-6, "{omega_dot:?} vs {want:?}: {error:e}");
        // Mostly a pitch; the full cluster's turn is under a fortieth of it (1/225 measured).
        assert!(omega_dot.y > 50.0 * omega_dot.x.abs().max(omega_dot.z.abs()));
        let (full, _) = at_rest(&cluster_of_three(Vec::new()), t);
        assert!(full.length() < omega_dot.length() / 40.0, "{full:?}");
    }

    /// A flight-metrics watcher that also reads both margins at 201 points across each step it
    /// keeps stability for.
    struct Scanned {
        metrics: crate::metrics::FlightMetrics,
        least_static: f64,
        least_flight: f64,
    }

    impl Observer for Scanned {
        fn step(&mut self, step: &dyn FlightStep) -> Result<(), SimError> {
            let kept = self.metrics.stability().len();
            self.metrics.step(step)?;
            if self.metrics.stability().len() > kept {
                let (a, b) = (step.start_s(), step.end_s());
                for i in 0..=200 {
                    let s = step.stability(a + (b - a) * f64::from(i) / 200.0)?;
                    let least = |m: Option<f64>, least: f64| m.map_or(least, |m| m.min(least));
                    self.least_static = least(s.static_margin.margin_cal, self.least_static);
                    self.least_flight = least(s.flight_margin.margin_cal, self.least_flight);
                }
            }
            Ok(())
        }

        fn event(&mut self, event: &crate::flight::FlightEvent) {
            self.metrics.event(event);
        }

        // The watcher needs the dropped booster's steps too: its summary counts them.
        fn body_step(
            &mut self,
            body: usize,
            step: &dyn crate::recorder::BodyStep,
        ) -> Result<(), SimError> {
            self.metrics.body_step(body, step)
        }
    }

    #[test]
    fn metrics_follow_a_powered_separation() {
        // The serial plan: the booster drops under power and lands on its own. The summary gives
        // the sustainer's landing and the booster's, and the margins switch to the sustainer's
        // diameter at the split. Only the sustainer's motor has an optimum delay: the booster's
        // charge would fire in the booster, which never reaches the sustainer's apogee.
        let sim = serial_plan();
        let mut metrics = crate::metrics::FlightMetrics::new();
        let result = sim.run(&mut metrics).unwrap();
        let summary = metrics.summary(&result, sim.environment()).unwrap();
        assert!(summary.landing.is_some());
        assert_eq!(summary.body_landings.len(), 1);
        assert_eq!(summary.body_landings[0].body, Some(1));
        let split_s = time_of(&result, EventKind::Separation);
        let series = metrics.stability();
        let before = series.iter().find(|s| s.time_s < split_s).unwrap();
        let after = series.iter().rev().find(|s| s.time_s > split_s).unwrap();
        assert!(after.reference_diameter_m < before.reference_diameter_m);
        // The split has two entries, the stack's and then the sustainer's own.
        let at_split: Vec<_> = series.iter().filter(|s| s.time_s == split_s).collect();
        assert_eq!(at_split.len(), 2);
        assert_eq!(at_split[1].reference_diameter_m, after.reference_diameter_m);

        // The least margins, against a scan of every step at 201 points: at or below the scan,
        // and above it by less than the scan's own spacing can hide. The sustainer's static
        // margin holds from the split until it lights, and is least at the split; its flight
        // margin is least inside a step, between two entries.
        let mut scanned = Scanned {
            metrics: crate::metrics::FlightMetrics::new(),
            least_static: f64::INFINITY,
            least_flight: f64::INFINITY,
        };
        let result = sim.run(&mut scanned).unwrap();
        let summary = scanned.metrics.summary(&result, sim.environment()).unwrap();
        let (least_static, least_flight) = (
            summary.min_static_margin_cal.unwrap(),
            summary.min_flight_margin_cal.unwrap(),
        );
        for (least, scan) in [
            (least_static.value, scanned.least_static),
            (least_flight.value, scanned.least_flight),
        ] {
            // A least only gives way to one lower by more than rounding (1e-12).
            assert!(
                least <= scan + 1e-12 && scan - least < 1e-7,
                "{least} against {scan}"
            );
        }
        assert_eq!(least_static.time_s, split_s);
        assert_eq!(
            at_split[1].static_margin.margin_cal,
            Some(least_static.value)
        );
        let series = scanned.metrics.stability();
        assert!(series.iter().all(|s| s.time_s != least_flight.time_s));
        // Both leasts come after the split, so they are the sustainer's own. It has no fin set behind
        // another, so no low end; the stack had, and its low ends stay the least of the climb.
        for (sustainer, least) in [
            (summary.min_sustainer_static_margin_cal, least_static),
            (summary.min_sustainer_flight_margin_cal, least_flight),
        ] {
            let sustainer = sustainer.unwrap();
            assert_eq!((sustainer.peak(), sustainer.low_end), (least.peak(), None));
            let low_end = least.low_end.unwrap();
            assert!(
                low_end.value.unwrap() < least.value && low_end.time_s < split_s,
                "{least:?}"
            );
        }

        let best = crate::metrics::optimum_delays(&sim).unwrap().unwrap();
        let sustainer = motor_index(&sim, SUSTAINER_MOUNT);
        assert_eq!(best.len(), 1);
        assert_eq!(best[0].motor, sustainer);
        let lit_s = booster_burnout_s(&sim) + 1.0;
        let burnout_s = lit_s
            + sim.assembly().motors[sustainer]
                .mounted
                .motor
                .burnout_time_s();
        assert!((best[0].burnout_s - burnout_s).abs() < 1e-9);
        let burn_end_s = lit_s + sim.assembly().motors[sustainer].mounted.motor.burn_end_s();
        assert_eq!(best[0].burn_end_s, burn_end_s);
        assert!((best[0].delay_s - (best[0].apogee_s - burn_end_s)).abs() < 1e-9);
    }

    /// `Separation::powered_at` is the flight's own test, to its edge: the serial plan's split
    /// comes before the sustainer lights, so it is powered and a sustainer flies on, and so it is
    /// until the instant the sustainer burns out, but not at it. With the sustainer set never to
    /// light the same split is not powered: the flight ends there, every body a point mass, and
    /// the summary's apogee, the stack having none before the split, is the nose body's own
    /// (ADR-165). `Trigger::known_time_s` gives the split's time the flight fires it at.
    #[test]
    fn powered_at_is_the_flights_test_and_the_nose_body_has_the_apogee() {
        let sim = serial_plan();
        let assembly = sim.assembly();
        let separation = sim.separation().unwrap();
        let split_s = separation.trigger.known_time_s(assembly).unwrap().unwrap();
        assert_eq!(split_s, booster_burnout_s(&sim) + 0.5);
        assert!(separation.powered_at(assembly, split_s));
        let sustainer = motor_index(&sim, SUSTAINER_MOUNT);
        let burnout_s = booster_burnout_s(&sim)
            + 1.0
            + assembly.motors[sustainer].mounted.motor.burnout_time_s();
        assert!(separation.powered_at(assembly, burnout_s - 1e-9));
        assert!(!separation.powered_at(assembly, burnout_s));
        let result = sim.run(&mut ()).unwrap();
        assert_eq!(time_of(&result, EventKind::Separation), split_s);
        assert_eq!(result.termination, Termination::GroundHit);
        assert_eq!(result.bodies.len(), 1);
        // Apogee and altitude triggers are watched for, not known.
        assert_eq!(Trigger::Apogee.known_time_s(assembly).unwrap(), None);

        let unlit = staged(&two_stage(Ignition::Never), |sim| {
            Separation::new(
                Trigger::Burnout {
                    motor: motor_index(sim, BOOSTER_MOUNT),
                    delay_s: 0.5,
                },
                0,
            )
        });
        let separation = unlit.separation().unwrap();
        assert!(!separation.powered_at(unlit.assembly(), split_s));
        let mut metrics = crate::metrics::FlightMetrics::new();
        let result = unlit.run(&mut metrics).unwrap();
        assert_eq!(result.termination, Termination::Separated);
        assert!(result.event(EventKind::Apogee).is_none());
        let nose = result.bodies.iter().find(|body| body.body == 0).unwrap();
        let apogee = nose.event(EventKind::Apogee).unwrap().sample;
        assert!(apogee.time_s > split_s);
        let summary = metrics.summary(&result, unlit.environment()).unwrap();
        let flown = summary.apogee.unwrap();
        assert_eq!(flown.time_s, apogee.time_s);
        assert_eq!(flown.height_above_ground_m, apogee.height_above_ground_m);
        assert_eq!(
            flown.gain_m,
            summary
                .launch_height_m
                .map(|start| apogee.height_above_ground_m - start)
        );
    }

    #[test]
    fn a_held_flight_holds_a_separation_after_the_last_burnout() {
        // The sustainer lights 1 s after the booster burns out, still attached, and the stack
        // separates a delay after the sustainer burns out: part of the recovery. However long
        // the delay, the held flight coasts through to the same apogee.
        let rocket = two_stage(Ignition::Burnout {
            mount: BOOSTER_MOUNT.to_owned(),
            delay_s: 1.0,
        });
        // Integrated at a hundredth of the default tolerance, so the two can be held closely.
        let settings = FlightSettings {
            method: Method::DormandPrince54(Adaptive {
                relative_tolerance: 1e-10,
                absolute_tolerance: 1e-10,
                ..Adaptive::default()
            }),
            ..FlightSettings::default()
        };
        let with_delay = |delay_s: f64| {
            staged_at(
                &rocket,
                Rail::vertical(6.0),
                settings,
                BOOSTER_AT_SEPARATION,
                |sim| {
                    Separation::new(
                        Trigger::Burnout {
                            motor: motor_index(sim, SUSTAINER_MOUNT),
                            delay_s,
                        },
                        0,
                    )
                },
            )
            .unwrap()
        };
        let (short, long) = (with_delay(3.0), with_delay(30.0));
        let flown = short.run(&mut ()).unwrap();
        assert_eq!(flown.termination, Termination::Separated);
        let a = crate::metrics::optimum_delays(&short).unwrap().unwrap();
        let b = crate::metrics::optimum_delays(&long).unwrap().unwrap();
        assert_eq!(a.len(), 2);
        assert_eq!(b.len(), 2);
        // Each flight still stops its steps at its own separation time, so the two agree to the
        // integration's tolerance rather than bit for bit. The apogee is the vertical speed
        // crossing zero at g, so 1e-6 s is 1e-5 m/s of it. At a tenth of the default tolerance
        // they part by 3.7e-6 s, as the fins' curve (ADR-494) bends within a step.
        for (a, b) in a.iter().zip(&b) {
            assert_eq!((a.motor, a.burnout_s), (b.motor, b.burnout_s));
            assert!((a.delay_s - b.delay_s).abs() < 1e-6, "{a:?} vs {b:?}");
        }
        // The short delay's separation came before that apogee.
        assert!(time_of(&flown, EventKind::Separation) < a[0].apogee_s);
    }

    /// The two-stage design with its booster strapped beside the sustainer instead of stacked
    /// behind it: the booster's tube, without its interstage, as a parallel stage of `count` pods
    /// whose aft ends meet the sustainer's, each with a J760; the sustainer's I175 lit at launch.
    fn strapped(count: u32) -> Rocket {
        let mut rocket = two_stage(Ignition::Launch);
        let booster = &mut rocket.stages[1];
        booster.components.retain(|c| c.id != "interstage");
        booster.parallel = Some(hpr_design::ParallelStage {
            on: "sustainer-airframe".to_owned(),
            position: hpr_design::Position::Bottom { aft_offset_m: 0.0 },
            pods: hpr_design::PodSet {
                count,
                radial_offset_m: 0.02815 + 0.04,
                angle_rad: 0.0,
            },
        });
        rocket
    }

    /// Strap-on boosters take their added mass with them (ADR-341): with 0.3 kg added to the
    /// parallel stage, at a station or with none, the stack's structure is that much heavier,
    /// the pods descend that much heavier, and the sustainer lands with what it lands with when
    /// the pods carry none. The same holds for the mass at a station on the sustainer, turned
    /// about: it stays with the sustainer.
    #[test]
    fn strap_on_boosters_take_their_added_mass_with_them() {
        let flown = |rocket: &Rocket| {
            let sim = staged(rocket, |sim| {
                Separation::new(
                    Trigger::Burnout {
                        motor: motor_index(sim, BOOSTER_MOUNT),
                        delay_s: 0.0,
                    },
                    0,
                )
            });
            let result = sim.run(&mut ()).unwrap();
            assert_eq!(result.bodies.len(), 1);
            [
                sim.assembly().layout.structure.mass_kg,
                result.bodies[0].mass_kg,
                result.final_sample.mass_kg,
            ]
        };
        let plain = flown(&strapped(2));
        for cg_aft_m in [None, Some(0.2)] {
            let mut rocket = strapped(2);
            rocket.stages[1].added_mass = Some(hpr_design::AddedMass {
                mass_kg: 0.3,
                cg_aft_m,
            });
            let added = flown(&rocket);
            assert!((added[0] - plain[0] - 0.3).abs() < 1e-12, "{added:?}");
            assert!((added[1] - plain[1] - 0.3).abs() < 1e-12, "{added:?}");
            assert!((added[2] - plain[2]).abs() < 1e-12, "{added:?}");
        }
        let mut rocket = strapped(2);
        rocket.stages[0].added_mass = Some(hpr_design::AddedMass {
            mass_kg: 0.3,
            cg_aft_m: Some(0.2),
        });
        let added = flown(&rocket);
        assert!((added[0] - plain[0] - 0.3).abs() < 1e-12, "{added:?}");
        assert!((added[1] - plain[1]).abs() < 1e-12, "{added:?}");
        assert!((added[2] - plain[2] - 0.3).abs() < 1e-12, "{added:?}");
    }

    /// Strap-on boosters burn beside the sustainer and drop at their separation, a boundary after
    /// the stage they hang on: the mass steps down by exactly the pods' structure and their spent
    /// motors, the sustainer burns on, and it climbs higher than with the pods carried to apogee.
    #[test]
    fn strap_on_boosters_burn_beside_the_sustainer_and_drop() {
        let rocket = strapped(2);
        let sim = staged(&rocket, |sim| {
            Separation::new(
                Trigger::Burnout {
                    motor: motor_index(sim, BOOSTER_MOUNT),
                    delay_s: 0.0,
                },
                0,
            )
        });
        assert_eq!(
            sim.assembly().motors.len(),
            3,
            "a J760 in each pod and the I175"
        );
        let result = sim.run(&mut ()).unwrap();
        let burnout_s = booster_burnout_s(&sim);
        let separation_s = time_of(&result, EventKind::Separation);
        assert!((separation_s - burnout_s).abs() < 1e-12, "{separation_s}");
        let sustainer = motor_index(&sim, SUSTAINER_MOUNT);
        let sustainer_burnout_s = sim.assembly().motors[sustainer]
            .mounted
            .motor
            .burnout_time_s();
        assert!(sustainer_burnout_s > separation_s, "a powered separation");

        // The pods descend alone, with their structure and both spent J760s.
        assert_eq!(result.bodies.len(), 1);
        let pods = &result.bodies[0];
        assert_eq!((pods.body, pods.stages), (1, (1, 1)));
        let spent = super::super::recovery::body_mass_properties(
            sim.assembly(),
            (1, 1),
            f64::MAX,
            &[Some(0.0); 3],
        );
        assert!(
            (pods.mass_kg - spent.mass_kg).abs() < 1e-12 * spent.mass_kg,
            "{} against {}",
            pods.mass_kg,
            spent.mass_kg
        );
        let structure = sim.assembly().layout.stages[1].mass.mass_kg;
        assert!(pods.mass_kg > structure, "the spent cases go with the pods");

        // The sustainer lands with its own structure and its spent motor only.
        let core = super::super::recovery::body_mass_properties(
            sim.assembly(),
            (0, 0),
            f64::MAX,
            &[Some(0.0); 3],
        );
        assert_eq!(result.termination, Termination::GroundHit);
        assert!(
            (result.final_sample.mass_kg - core.mass_kg).abs() < 1e-12 * core.mass_kg,
            "{} against {}",
            result.final_sample.mass_kg,
            core.mass_kg
        );

        // Carried to the ground, the pods' dead mass and drag cost height.
        let carried = staged(&rocket, |_| {
            Separation::new(Trigger::Time { time_s: 3_000.0 }, 0)
        })
        .run(&mut ())
        .unwrap();
        assert!(carried.bodies.is_empty());
        let apogee = |result: &FlightResult| {
            result
                .event(EventKind::Apogee)
                .unwrap()
                .sample
                .height_above_ground_m
        };
        assert!(
            apogee(&result) > apogee(&carried),
            "{} against {}",
            apogee(&result),
            apogee(&carried)
        );
    }

    /// A drag override on a parallel stage, or one covering the stage it hangs on, is refused: how
    /// OpenRocket flies either hasn't been measured. One on the stage that doesn't cover what it
    /// holds flies.
    #[test]
    fn a_drag_override_near_a_parallel_stage_is_refused() {
        let aero = |rocket: &Rocket| {
            let assembly = rocket.assemble(CONFIGURATION).unwrap();
            hpr_aero::AeroModel::new(&assembly.layout).map(|_| ())
        };
        let stated = |include_children| hpr_design::DragOverride {
            coefficient: 0.5,
            include_children,
        };
        for (stage, include_children, refused) in [
            (1, false, Some("a drag override on a parallel stage")),
            (1, true, Some("a drag override on a parallel stage")),
            (0, true, Some("covering a stage a parallel stage hangs on")),
            (0, false, None),
        ] {
            let mut rocket = strapped(2);
            rocket.stages[stage].drag_override = Some(stated(include_children));
            match (aero(&rocket), refused) {
                (Ok(()), None) => {}
                (Err(error), Some(want)) => {
                    assert!(error.to_string().contains(want), "{error}");
                }
                (got, want) => panic!("stage {stage}, {include_children}: {got:?}, {want:?}"),
            }
        }
    }

    /// A separation drops every stage after its boundary, so a parallel stage hung on the stage
    /// the nose keeps can't go with an axial booster behind it; dropping the booster first, then
    /// the pods, flies.
    #[test]
    fn a_separation_drops_only_what_hangs_together() {
        fn rename(component: &mut hpr_design::Component) {
            component.id = component.id.replace("booster", "strap");
            for child in &mut component.children {
                rename(child);
            }
        }
        // The sustainer, a pair of motorless pods on it, and the stacked booster behind.
        let mut rocket = two_stage(Ignition::Launch);
        let mut pods = strapped(2).stages[1].clone();
        pods.id = "straps".to_owned();
        pods.components.iter_mut().for_each(rename);
        rocket.stages.insert(1, pods);
        let simulation = || {
            Simulation::new(
                &rocket,
                CONFIGURATION,
                Environment::standard(site()).unwrap(),
                Rail::vertical(6.0),
                FlightSettings::default(),
            )
            .unwrap()
        };
        let booster = motor_index(&simulation(), BOOSTER_MOUNT);
        let at_burnout = |after_stage| {
            Separation::new(
                Trigger::Burnout {
                    motor: booster,
                    delay_s: 0.0,
                },
                after_stage,
            )
        };
        match simulation().with_separation(at_burnout(0)) {
            Err(SimError::Domain { what, value }) => {
                assert!(what.contains("must hang together"), "{what}");
                assert_eq!(value, 0.0);
            }
            other => panic!("expected the hang-together refusal, got {other:?}"),
        }
        // The booster alone, then the pods.
        simulation().with_separation(at_burnout(1)).unwrap();
        simulation()
            .with_separations(vec![
                at_burnout(1),
                Separation::new(Trigger::Time { time_s: 5.0 }, 0),
            ])
            .unwrap();
    }

    /// ADR-172: a powered separation told to ([`Separation::dropping_burning`]) drops a booster
    /// still burning, as OpenRocket's first burnout of a stage drops its other motors, and the
    /// booster's descent says how much of its curve's impulse it leaves out. Not told to, or
    /// unpowered, or with a motor behind still to light, it is refused.
    #[test]
    fn a_powered_separation_drops_a_burning_booster_only_when_told() {
        let rocket = two_stage(Ignition::Separation { delay_s: 0.0 });
        let flown = Simulation::new(
            &rocket,
            CONFIGURATION,
            Environment::standard(site()).unwrap(),
            Rail::vertical(6.0),
            FlightSettings::default(),
        )
        .unwrap();
        let split_s = 0.5 * booster_burnout_s(&flown);
        let at_split = |_: &Simulation| Separation::new(Trigger::Time { time_s: split_s }, 0);
        let burning = |error: &SimError| {
            matches!(error, SimError::Domain { what, .. }
                if what.contains("the aft body's motors must have burned out"))
        };
        let refused = |rocket: &Rocket, separation: &dyn Fn(&Simulation) -> Separation| {
            staged_with(
                rocket,
                Rail::vertical(6.0),
                BOOSTER_AT_SEPARATION,
                separation,
            )
            .expect_err("refused")
        };
        let error = refused(&rocket, &at_split);
        assert!(burning(&error), "{error:?}");

        let result = staged(&rocket, |sim| at_split(sim).dropping_burning())
            .run(&mut ())
            .unwrap();
        assert!((time_of(&result, EventKind::Separation) - split_s).abs() < 1e-12);
        let curve = flown.assembly().motors[motor_index(&flown, BOOSTER_MOUNT)]
            .mounted
            .motor
            .curve();
        let left_n_s = curve.total_impulse_ns() - curve.impulse_ns(split_s);
        assert!(left_n_s > 0.1 * curve.total_impulse_ns(), "{left_n_s}");
        let booster = result
            .bodies
            .iter()
            .find(|body| body.body == 1)
            .expect("the booster's descent");
        assert!(
            (booster.impulse_left_n_s - left_n_s).abs() <= 1e-12 * left_n_s,
            "{} against {left_n_s}",
            booster.impulse_left_n_s
        );
        for body in result.bodies.iter().filter(|body| body.body != 1) {
            assert_eq!(body.impulse_left_n_s, 0.0, "body {}", body.body);
        }

        // Unpowered: the sustainer never lights, so nothing ahead burns at the split.
        let error = refused(&two_stage(Ignition::Never), &|sim| {
            at_split(sim).dropping_burning()
        });
        assert!(burning(&error), "{error:?}");

        // A booster lit after the split is still to light there, powered or not.
        let mut late = two_stage(Ignition::Launch);
        late.configurations
            .iter_mut()
            .find(|c| c.id == CONFIGURATION)
            .unwrap()
            .motors
            .iter_mut()
            .find(|m| m.mount == BOOSTER_MOUNT)
            .unwrap()
            .ignition = Ignition::Time {
            time_s: split_s + 1.0,
        };
        let error = refused(&late, &|sim| at_split(sim).dropping_burning());
        assert!(burning(&error), "{error:?}");
    }

    /// The top Mach number is the whole flight's, whichever vehicle met it: a scan of every step's
    /// start never beats it. A stack that comes apart with nothing left to burn met it in the
    /// climb, before the split, and what flies on after has no peak of its own.
    #[test]
    fn the_top_mach_number_is_the_whole_flights() {
        let unlit = staged(&two_stage(Ignition::Never), |sim| {
            Separation::new(
                Trigger::Burnout {
                    motor: motor_index(sim, BOOSTER_MOUNT),
                    delay_s: 0.5,
                },
                0,
            )
        });
        for sim in [unlit, serial_plan()] {
            let mut watchers = (crate::metrics::FlightMetrics::new(), StepStarts::default());
            let result = sim.run(&mut watchers).unwrap();
            let (metrics, StepStarts(starts)) = watchers;
            let summary = metrics.summary(&result, sim.environment()).unwrap();
            let scanned = starts.iter().map(|s| s.mach).fold(0.0, f64::max);
            let top = summary.max_mach.expect("a top Mach number").value;
            assert!(
                top >= scanned && top < 1.01 * scanned,
                "{top} against {scanned}"
            );
        }
    }
}
