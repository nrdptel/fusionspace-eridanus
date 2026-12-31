//! The builder against the design tree it makes, and its refusals.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "tests state their expectations by unwrapping and panicking"
)]

mod compare;
mod fit;
mod left_out;
mod motor_mass;
mod request;

use hpr_design::{
    AutoDimension, BodyTube, Component, Configuration, DesignError, FinCrossSection, FinPlanform,
    FinSet, Ignition, InnerTube, MassComponent, MotorMount, MountedMotor, NoseCone, Overrides,
    Packing, Part, ReferenceDiameter, Shoulder, Stage, Wall,
};
use hpr_motor::{Delay, MotorError};
use hpr_sim::{EventKind, FlightSettings, Rail, Simulation};

use crate::rocket::{Fins, Mass, MotorTube, Nose, Transition, Tube, material};
use crate::{
    CanopyType, Device, DeviceDrag, Environment, Error, Flight, Motor, NoseShape, Order, Position,
    Rocket, Trigger,
};

/// The rocket of the example `own_rocket` in `hpr-sim`, built part by part with the builder.
fn built() -> Rocket {
    let mut rocket = Rocket::new("My 54 mm rocket", 0.0563).unwrap();
    rocket
        .add_nose(
            Nose::hollow(
                NoseShape::Ogive { radius_ratio: 1.0 },
                0.22,
                0.0015,
                material("abs").unwrap(),
            )
            .with_capped_shoulder(0.06, 0.0015),
        )
        .unwrap()
        .add_tube(Tube::new(0.9, 0.00115, material("kraft_phenolic").unwrap()))
        .unwrap()
        .add_motor_tube(
            MotorTube::new(0.2, 0.029, 0.001, material("kraft_phenolic").unwrap())
                .with_overhang_m(0.005),
        )
        .unwrap()
        .add_fins(
            Fins::new(
                3,
                trapezoid([0.1, 0.04, 0.045, 0.05]),
                0.003175,
                material("birch_plywood").unwrap(),
            )
            .with_cross_section(FinCrossSection::Rounded),
        )
        .unwrap()
        .add_mass(Mass::new(0.2, Position::Top { aft_offset_m: 0.07 }).packed(0.15, 0.05))
        .unwrap()
        .set_motor(
            Motor::from_catalog("168H54-10A")
                .unwrap()
                .with_delay_s(10.0)
                .unwrap(),
        )
        .unwrap()
        .add_parachute(parachute());
    rocket
}

/// A trapezoidal planform from its root chord, tip chord, span and sweep, m.
fn trapezoid([root_chord_m, tip_chord_m, span_m, sweep_m]: [f64; 4]) -> FinPlanform {
    FinPlanform::Trapezoidal {
        root_chord_m,
        tip_chord_m,
        span_m,
        sweep_m,
    }
}

/// The example's parachute, opened by the motor's ejection charge.
fn parachute() -> Device {
    Device::new(
        "parachute",
        DeviceDrag::canopy(CanopyType::FlatCircular, 0.9),
        Trigger::MotorDelay { motor: 0 },
    )
}

/// A node of the design tree, as the example makes one.
fn component(id: &str, part: Part, position: Option<Position>) -> Component {
    Component {
        id: id.to_owned(),
        name: String::new(),
        part,
        position,
        auto: Vec::new(),
        motor_mount: None,
        finish: None,
        overrides: Overrides::default(),
        overrides_include_children: false,
        drag_override: None,
        children: Vec::new(),
    }
}

/// The same rocket as the example `own_rocket` builds it, as struct literals, with its ids.
fn by_hand() -> hpr_design::Rocket {
    let mut nose = component(
        "nose",
        Part::NoseCone(NoseCone {
            shape: NoseShape::Ogive { radius_ratio: 1.0 },
            length_m: 0.22,
            base_radius_m: 0.0,
            wall: Wall::Shell {
                thickness_m: 0.0015,
            },
            shoulder: Some(Shoulder {
                length_m: 0.06,
                outer_radius_m: 0.0,
                thickness_m: 0.0015,
                capped: true,
            }),
            material: material("abs").unwrap(),
        }),
        None,
    );
    nose.auto = vec![AutoDimension::BaseRadius, AutoDimension::ShoulderRadius];
    let mut airframe = component(
        "airframe",
        Part::BodyTube(BodyTube {
            length_m: 0.9,
            outer_radius_m: 0.02815,
            thickness_m: 0.00115,
            material: material("kraft_phenolic").unwrap(),
        }),
        None,
    );
    let mut mount = component(
        "motor-mount",
        Part::InnerTube(InnerTube {
            length_m: 0.2,
            outer_radius_m: 0.0155,
            thickness_m: 0.001,
            radial_offset_m: 0.0,
            angle_rad: 0.0,
            material: material("kraft_phenolic").unwrap(),
            cluster_m: Vec::new(),
        }),
        Some(Position::Bottom { aft_offset_m: 0.0 }),
    );
    mount.motor_mount = Some(MotorMount { overhang_m: 0.005 });
    let fins = component(
        "fins",
        Part::FinSet(FinSet {
            count: 3,
            planform: FinPlanform::Trapezoidal {
                root_chord_m: 0.1,
                tip_chord_m: 0.04,
                span_m: 0.045,
                sweep_m: 0.05,
            },
            thickness_m: 0.003175,
            cross_section: FinCrossSection::Rounded,
            tab: None,
            fillet: None,
            cant_rad: 0.0,
            base_angle_rad: 0.0,
            material: material("birch_plywood").unwrap(),
        }),
        Some(Position::Bottom { aft_offset_m: 0.0 }),
    );
    let bay = component(
        "recovery-bay",
        Part::MassComponent(MassComponent {
            mass_kg: 0.2,
            packing: Packing {
                length_m: 0.15,
                radius_m: 0.025,
                radial_offset_m: 0.0,
                angle_rad: 0.0,
            },
        }),
        Some(Position::Top { aft_offset_m: 0.07 }),
    );
    airframe.children = vec![mount, fins, bay];
    let catalog = hpr_motor::Catalog::bundled().unwrap();
    let entry = catalog.find("168H54-10A").next().unwrap();
    hpr_design::Rocket {
        name: "My 54 mm rocket".to_owned(),
        stages: vec![Stage {
            id: "sustainer".to_owned(),
            name: String::new(),
            components: vec![nose, airframe],
            overrides: Overrides::default(),
            override_rule: Default::default(),
            added_mass: None,
            drag_override: None,
            parallel: None,
        }],
        reference_diameter: ReferenceDiameter::Maximum {},
        configurations: vec![Configuration {
            id: "h54".to_owned(),
            name: String::new(),
            motors: vec![MountedMotor {
                mount: "motor-mount".to_owned(),
                designation: entry.designation.clone(),
                diameter_m: entry.diameter_mm / 1000.0,
                length_m: entry.length_mm / 1000.0,
                motor: entry.bundled_motor().unwrap(),
                delay: Some(Delay::Seconds(10.0)),
                ignition: Ignition::Launch,
                failed_tubes: Vec::new(),
            }],
        }],
    }
}

/// Spaceport America's site, 1,400 m up, in calm air.
fn environment() -> Environment {
    Environment::new(32.99, -106.97, 1400.0).unwrap()
}

/// The builder's rocket is the example's, placed and flown: the same mass properties through the
/// burn, the same center of pressure, and the same flight, bit for bit. Only the ids differ, and
/// the nose's base radius, which the example leaves automatic and the builder gives.
#[test]
fn the_builder_makes_the_rocket_own_rocket_builds_by_hand() {
    let rocket = built();
    let hand = by_hand();
    let (a, b) = (rocket.assemble().unwrap(), hand.assemble("h54").unwrap());
    for t in [0.0, 0.5, 1.0, 2.0, 3.0, 10.0] {
        assert_eq!(a.mass_properties(t), b.mass_properties(t), "t = {t} s");
    }
    assert_eq!(a.dry_mass_properties(), b.dry_mass_properties());
    assert_eq!(a.layout.length_m, b.layout.length_m);
    assert_eq!(a.layout.reference_diameter_m, b.layout.reference_diameter_m);

    // The example prints this margin: 1.92 calibers at liftoff, CP 0.779 m from the nose.
    let margin = rocket.margin(0.0, 0.3).unwrap();
    assert_eq!(format!("{:.2}", margin.margin_cal.unwrap()), "1.92");
    assert_eq!(format!("{:.3}", margin.cp_station_m.unwrap()), "0.779");

    let flight = Flight::builder(&rocket, &environment(), 1.8).fly().unwrap();
    let by_hand = Simulation::new(
        &hand,
        "h54",
        environment().sim().clone(),
        Rail::vertical(1.8),
        FlightSettings::default(),
    )
    .unwrap()
    .with_recovery(vec![parachute()])
    .unwrap()
    .run(&mut ())
    .unwrap();
    assert_eq!(flight.result(), &by_hand);
    // And the example's printed apogee, 1144.5 m at 13.92 s.
    assert_eq!(format!("{:.1}", flight.apogee_m().unwrap()), "1144.5");
    assert_eq!(format!("{:.2}", flight.apogee_time_s().unwrap()), "13.92");
    let apogee = by_hand.event(EventKind::Apogee).unwrap().sample;
    assert_eq!(flight.apogee_m(), Some(apogee.height_above_ground_m));
}

/// A separation goes to the flight, and is refused, not dropped, where the flight can't fly it:
/// a one-stage rocket has no stage aft of the split. A Monte Carlo run's inputs carry it, and
/// their simulation refuses it the same way.
#[test]
fn a_separation_reaches_the_flight_or_is_refused() {
    let rocket = built();
    let environment = environment();
    let separation = hpr_sim::Separation::new(Trigger::Apogee, 0);
    let builder = Flight::builder(&rocket, &environment, 1.8).separation(separation);
    assert!(
        matches!(
            builder.simulation(),
            Err(Error::Sim(hpr_sim::SimError::Domain { what, value }))
                if what.contains("no stage aft of it") && value == 0.0
        ),
        "{:?}",
        builder.simulation().err()
    );
    let inputs = builder.inputs().unwrap();
    assert_eq!(inputs.separations, [separation]);
    assert!(
        matches!(
            inputs.simulation(),
            Err(hpr_sim::SimError::Domain { what, value })
                if what.contains("no stage aft of it") && value == 0.0
        ),
        "{:?}",
        inputs.simulation().err()
    );
    // Without one, the inputs carry none.
    let whole = Flight::builder(&rocket, &environment, 1.8)
        .inputs()
        .unwrap();
    assert!(whole.separations.is_empty());
}

/// The design the builder makes: its ids, the automatic shoulder radius, the motor in its tube.
#[test]
fn the_builder_names_its_parts_and_configuration() {
    let rocket = built();
    let design = rocket.design();
    let stage = &design.stages[0];
    let ids =
        |components: &[Component]| components.iter().map(|c| c.id.clone()).collect::<Vec<_>>();
    assert_eq!(ids(&stage.components), ["nose", "tube"]);
    assert_eq!(
        ids(&stage.components[1].children),
        ["motor-tube", "fins", "mass"]
    );
    assert_eq!(stage.components[0].auto, [AutoDimension::ShoulderRadius]);
    assert_eq!(rocket.configuration_id(), Some("168H54-10A"));
    let motors = &design.configurations[0].motors;
    assert_eq!(motors.len(), 1);
    assert_eq!(motors[0].mount, "motor-tube");
    assert_eq!(motors[0].delay, Some(Delay::Seconds(10.0)));

    // A second part of a kind gets a numbered id; a transition takes the diameter before it.
    let mut stepped = Rocket::new("Stepped", 0.1).unwrap();
    let paper = material("kraft_phenolic").unwrap();
    stepped
        .add_tube(Tube::new(0.5, 0.002, paper.clone()))
        .unwrap()
        .add_transition(Transition::conical(0.1, 0.05, 0.002, paper.clone()))
        .unwrap()
        .add_tube(Tube::new(0.5, 0.002, paper))
        .unwrap();
    let components = &stepped.design().stages[0].components;
    assert_eq!(ids(components), ["tube", "transition", "tube-2"]);
    let Part::Transition(transition) = &components[1].part else {
        panic!("not a transition: {:?}", components[1].part);
    };
    assert_eq!(
        (transition.fore_radius_m, transition.aft_radius_m),
        (0.05, 0.025)
    );
    // The tube behind it takes its aft diameter.
    let Part::BodyTube(tube) = &components[2].part else {
        panic!("not a tube: {:?}", components[2].part);
    };
    assert_eq!(tube.outer_radius_m, 0.025);
}

/// Parts in an order the tree can't take, and a rocket read from a design, are refused.
#[test]
fn parts_out_of_order_are_refused() {
    let paper = material("kraft_phenolic").unwrap();
    let fins = Fins::new(3, trapezoid([0.1, 0.05, 0.05, 0.03]), 0.003, paper.clone());
    let mut rocket = Rocket::new("Out of order", 0.05).unwrap();
    assert!(matches!(
        rocket.add_fins(fins.clone()),
        Err(Error::Order(Order::NoTube))
    ));
    assert!(matches!(
        rocket.add_transition(Transition::conical(0.1, 0.03, 0.002, paper.clone())),
        Err(Error::Order(Order::NothingBeforeTransition))
    ));
    let motor = Motor::from_catalog("F52C").unwrap();
    assert!(matches!(
        rocket.set_motor(motor.clone()),
        Err(Error::Order(Order::NoMotorTube))
    ));
    rocket
        .add_tube(Tube::new(0.5, 0.001, paper.clone()))
        .unwrap();
    let ogive = NoseShape::Ogive { radius_ratio: 1.0 };
    assert!(matches!(
        rocket.add_nose(Nose::solid(ogive, 0.1, paper.clone())),
        Err(Error::Order(Order::NoseNotFirst))
    ));
    let tube = MotorTube::new(0.1, 0.029, 0.001, paper.clone());
    rocket.add_motor_tube(tube.clone()).unwrap();
    assert!(matches!(
        rocket.add_motor_tube(tube),
        Err(Error::Order(Order::SecondMotorTube))
    ));
    // No motor yet: nothing to fly or to weigh.
    assert!(matches!(rocket.assemble(), Err(Error::NoMotor)));
    assert!(matches!(
        Flight::builder(&rocket, &environment(), 1.0).fly(),
        Err(Error::NoMotor)
    ));

    let mut read = Rocket::from_design(by_hand(), "h54").unwrap();
    assert!(matches!(
        read.add_tube(Tube::new(0.5, 0.001, paper)),
        Err(Error::Order(Order::ReadFromDesign))
    ));
    assert!(matches!(
        Rocket::from_design(by_hand(), "j350"),
        Err(Error::NoSuchConfiguration(id)) if id == "j350"
    ));
    // A read design flies as it is, with the recovery devices added to it.
    read.add_parachute(parachute());
    let flight = Flight::builder(&read, &environment(), 1.8).fly().unwrap();
    assert_eq!(format!("{:.1}", flight.apogee_m().unwrap()), "1144.5");
}

/// A catalog motor carries its default curve file's warnings, the ones `hpr sim --motor` prints
/// (#979): every one of C3.4T's files is more than 1% from ThrustCurve.org's figures, so it warns,
/// naming each failing figure; H54's default file passes, so it draws no check warning. G142's
/// default passes its check but holds more than 5% less propellant than the record, so its one
/// warning is the propellant's; F62T's default draws both, in that order. Setting
/// the delay keeps them, a motor from a file has none, and the motor's own serialized record
/// lists them only when there are some.
#[test]
fn a_catalog_motor_carries_its_default_files_warnings() {
    let catalog = hpr_motor::catalog::Catalog::bundled().unwrap();
    let entry = catalog.find("C3.4T").next().unwrap();
    let curve = entry.default_curve().unwrap();
    assert!(!curve.check.passes);
    let failing = Motor::from_catalog("C3.4T").unwrap();
    assert!(!failing.warnings().is_empty());
    assert_eq!(failing.warnings(), entry.flight_warnings(curve));
    assert!(
        failing.warnings()[0].starts_with(&format!(
            "C3.4T's curve file {} is more than 1% from ThrustCurve.org's figures for it: ",
            curve.simfile_id
        )),
        "{:?}",
        failing.warnings()
    );
    let delayed = failing.clone().with_delay_s(3.0).unwrap();
    assert_eq!(delayed.warnings(), failing.warnings());
    let json = serde_json::to_value(&failing).unwrap();
    assert_eq!(json["warnings"], serde_json::json!(failing.warnings()));

    let h54 = Motor::from_catalog("H54").unwrap();
    let h54_entry = catalog.find("H54").next().unwrap();
    let h54_curve = h54_entry.default_curve().unwrap();
    assert!(h54_curve.check.passes);
    assert_eq!(h54.warnings(), h54_entry.flight_warnings(h54_curve));
    assert!(h54.warnings().iter().all(|w| !w.contains("more than 1%")));

    // Each also flies a burnout mass more than 5% from its record's burnout mass (#1233, #1294).
    for (name, count) in [("G142", 2), ("F62T", 3)] {
        let entry = catalog.find(name).next().unwrap();
        let curve = entry.default_curve().unwrap();
        assert_eq!(curve.check.passes, name == "G142", "{name}");
        let motor = Motor::from_catalog(name).unwrap();
        assert_eq!(motor.warnings(), entry.flight_warnings(curve), "{name}");
        assert_eq!(motor.warnings().len(), count, "{name}");
        let masses = entry.mass_warnings(curve);
        assert_eq!(masses.len(), 1, "{name}: {masses:?}");
        assert!(masses[0].contains("burnout mass"), "{name}: {masses:?}");
        assert!(motor.warnings().ends_with(&masses), "{name}");
        let propellant = &motor.warnings()[count - 2];
        assert_eq!(entry.propellant_warning(curve).as_ref(), Some(propellant));
        assert!(
            propellant.contains("from ThrustCurve.org's record of"),
            "{propellant}"
        );
    }

    let from_file = Motor::from_eng(include_str!(
        "../../hpr-motor/data/thrustcurve/curves/5f4294d20002e90000000863.eng"
    ))
    .unwrap();
    assert!(from_file.warnings().is_empty());
    assert!(
        serde_json::to_value(&from_file)
            .unwrap()
            .get("warnings")
            .is_none()
    );
}

/// Motors from the catalog and from a `.eng` file, and the names that find none or several.
#[test]
fn motors_come_from_the_catalog_or_a_file() {
    let catalog = Motor::from_catalog("h54").unwrap();
    assert_eq!(catalog.designation(), "168H54-10A");
    assert_eq!((catalog.diameter_m(), catalog.length_m()), (0.029, 0.187));
    assert_eq!(catalog.delay(), None);
    assert!(matches!(
        Motor::from_catalog("Z9000"),
        Err(Error::NoSuchMotor(name)) if name == "Z9000"
    ));
    assert!(matches!(
        catalog.clone().with_delay_s(-1.0),
        Err(Error::Domain { what: "motor delay, s", value, allowed: "finite and not negative" })
            if value == -1.0
    ));
    // The message says what the number must be, not only that it's refused.
    assert_eq!(
        catalog.clone().with_delay_s(-1.0).unwrap_err().to_string(),
        "motor delay, s is -1, but it must be finite and not negative"
    );
    assert_eq!(
        catalog.clone().with_delay(Delay::Plugged).unwrap().delay(),
        Some(Delay::Plugged)
    );
    assert!(matches!(
        catalog.clone().with_delay(Delay::Seconds(f64::NAN)),
        Err(Error::Domain {
            what: "motor delay, s",
            ..
        })
    ));
    // A name with its delay is refused with the motors it means, not flown as the G125T, whose name
    // is the same digits (ADR-464). Each is listed by a name that finds it alone.
    match Motor::from_catalog("AeroTech G12-5") {
        Err(
            ref error @ Error::DelayInName {
                ref name,
                ref delay,
                ref candidates,
            },
        ) => {
            assert_eq!((name.as_str(), delay.as_str()), ("AeroTech G12-5", "5"));
            assert_eq!(candidates, &["G12-RCT", "G12ST"]);
            for candidate in candidates {
                assert_eq!(
                    Motor::from_catalog(candidate).unwrap().designation(),
                    candidate
                );
            }
            assert_eq!(
                error.to_string(),
                "no motor in the bundled catalog matches `AeroTech G12-5`; without its delay, `5`, \
                 it matches G12-RCT, G12ST"
            );
        }
        other => panic!("{other:?}"),
    }
    assert!(matches!(
        Motor::from_catalog("Z9000-5"),
        Err(Error::NoSuchMotor(name)) if name == "Z9000-5"
    ));
    // A common name two motors share is refused, both listed, not guessed.
    match Motor::from_catalog("I175") {
        Err(Error::AmbiguousMotor { name, candidates }) => {
            assert_eq!(name, "I175");
            assert_eq!(candidates.len(), 2, "{candidates:?}");
            assert_eq!(candidates, ["I175WS", "411I175-14A"]);
            // Each is listed by a name that finds it alone.
            for candidate in &candidates {
                assert_eq!(
                    Motor::from_catalog(candidate).unwrap().designation(),
                    candidate
                );
            }
        }
        other => panic!("{other:?}"),
    }
    // A designation two makers share lists each by its maker's short name, and another maker's
    // motor whose common name it is by its own designation (ADR-302).
    match Motor::from_catalog("C6") {
        Err(Error::AmbiguousMotor { candidates, .. }) => {
            assert!(candidates.iter().any(|c| c == "Estes C6"), "{candidates:?}");
            assert!(candidates.iter().any(|c| c == "SCR-C6"), "{candidates:?}");
            for candidate in &candidates {
                let designation = Motor::from_catalog(candidate)
                    .unwrap()
                    .designation()
                    .to_owned();
                assert!(
                    candidate.ends_with(&designation),
                    "{candidate}: {designation}"
                );
            }
        }
        other => panic!("expected an ambiguous name, got {other:?}"),
    }
    // The F15's curve is a RockSim `.rse` file.
    let f15 = Motor::from_catalog("F15").unwrap();
    assert_eq!((f15.diameter_m(), f15.length_m()), (0.029, 0.114));

    let text = include_str!("../../hpr-motor/data/thrustcurve/curves/5f4294d20002e90000000863.eng");
    // Its header: `I377CT 38 292 8-18 0.25 0.56 Loki`, millimeters read as meters.
    let file = Motor::from_eng(text).unwrap();
    assert_eq!(file.designation(), "I377CT");
    assert_eq!((file.diameter_m(), file.length_m()), (0.038, 0.292));
    assert_eq!(file.delay(), None);
    let two = format!("{text}\n{text}");
    assert!(matches!(Motor::from_eng(&two), Err(Error::MotorCount(2))));
    // With one of the two damaged, the other is read, and the damage is said.
    let damaged = "X175 29 200 6 0.14 0.28 A\n 0.1 oops\n 1.6 0\n;\n";
    let beside = Motor::from_eng(&format!("{damaged}{text}")).unwrap();
    assert_eq!(beside.designation(), "I377CT");
    let [left_out] = beside.warnings() else {
        panic!("one warning: {:?}", beside.warnings())
    };
    assert!(
        left_out.starts_with("line 2: an entry was left out"),
        "{left_out}"
    );
    assert_eq!(file.warnings(), Vec::<String>::new());
    // What the reader warned of stays with the motor.
    let cut = "X175 29 200 6 0.14 0.28 A\n 0.1 180\n 1.5 20\n";
    assert_eq!(
        Motor::from_eng(cut).unwrap().warnings(),
        [
            "line 1: X175: the curve ends at 20 N, not zero",
            "line 1: X175: the curve starts at 0.1 s and 180 N, and the straight ramp from zero at \
             ignition to there holds 6% of its impulse. If the recording began before ignition, \
             take that time off",
        ]
    );

    let text = include_str!("../../hpr-motor/data/thrustcurve/curves/5f4294d20002e90000000719.rse");
    // Its engine: `code="H170M" dia="38." len="191." initWt="330." propWt="182.5"`, sizes in
    // millimeters and masses in grams, converted to meters and kilograms.
    let file = Motor::from_rse(text).unwrap();
    assert_eq!(file.designation(), "H170M");
    assert_eq!((file.diameter_m(), file.length_m()), (0.038, 0.191));
    assert_eq!(file.delay(), None);
    let solid = file.solid_motor();
    let propellant = solid.propellant_initial_mass_kg();
    assert!((propellant - 0.1825).abs() < 1e-12, "{propellant}");
    let loaded = propellant + solid.dry().mass_kg;
    assert!((loaded - 0.330).abs() < 1e-12, "{loaded}");
    let hybrid = text.replacen("Type=\"reloadable\"", "Type=\" Hybrid\"", 1);
    assert_ne!(hybrid, text);
    assert!(matches!(
        Motor::from_rse(&hybrid),
        Err(Error::Motor(MotorError::Inconsistent(message))) if message.contains("hybrid")
    ));
    let engine = text.find("<engine ").unwrap();
    let end = text.find("</engine>").unwrap() + "</engine>".len();
    let two = format!("{}{}{}", &text[..end], &text[engine..end], &text[end..]);
    assert!(matches!(Motor::from_rse(&two), Err(Error::MotorCount(2))));
    let damaged = two.replacen("dia=\"38.\"", "dia=\"oops\"", 1);
    assert_ne!(damaged, two);
    let beside = Motor::from_rse(&damaged).unwrap();
    assert_eq!(beside.designation(), "H170M");
    assert!(
        beside.warnings()[0].contains("an engine was left out"),
        "{:?}",
        beside.warnings()
    );
    assert!(matches!(
        Motor::new(" ", catalog.solid_motor().clone(), 0.029, 0.1),
        Err(Error::EmptyDesignation)
    ));
    assert!(matches!(
        Motor::new("x", catalog.solid_motor().clone(), 0.0, 0.1),
        Err(Error::Domain { what: "motor diameter, m", value, allowed: "finite and above 0" })
            if value == 0.0
    ));
}

/// The environment's site and wind, and what it refuses.
#[test]
fn the_environment_takes_a_site_and_a_wind() {
    let calm = environment();
    let site = calm.sim().site();
    assert_eq!(site.height_m, 1400.0);
    assert_eq!(site.latitude_rad, 32.99_f64.to_radians());
    let windy = calm.clone().with_constant_wind(5.0, 270.0).unwrap();
    // A west wind blows toward the east: +x in the launch frame.
    let wind = windy.sim().wind.wind(1500.0).unwrap().velocity_enu_m_s;
    assert!(
        (wind.x - 5.0).abs() < 1e-12 && wind.y.abs() < 1e-12,
        "{wind:?}"
    );
    assert!(matches!(
        Environment::new(91.0, 0.0, 0.0),
        Err(Error::Core(_))
    ));
    assert!(matches!(
        calm.clone().with_constant_wind(5.0, f64::NAN),
        Err(Error::Domain {
            what: "wind direction, degrees",
            ..
        })
    ));
    assert!(matches!(
        calm.with_constant_wind(-1.0, 0.0),
        Err(Error::Atmos(_))
    ));
}

/// A leaning rail: the rocket drifts the way it leans, and a flat rail is refused.
#[test]
fn the_rail_leans_where_it_is_headed() {
    let rocket = built();
    let environment = environment();
    let east = Flight::builder(&rocket, &environment, 1.8)
        .inclination_deg(80.0)
        .heading_deg(90.0)
        .fly()
        .unwrap();
    // East, and a little south: the Earth's rotation turns a flight to its right in the northern
    // hemisphere (0.16 m in 337 m here; the plumb line's curve alone gives 0.001 m).
    let apogee = east.result().event(EventKind::Apogee).unwrap().sample;
    let (east_m, north_m) = (apogee.cg_enu_m.x, apogee.cg_enu_m.y);
    assert!(
        east_m > 100.0 && north_m < -0.1 && north_m > -1e-3 * east_m,
        "{:?}",
        apogee.cg_enu_m
    );
    // Refused in the degrees they were given: flat, and past the vertical.
    for inclination_deg in [0.0, 95.0, f64::NAN] {
        let refused = Flight::builder(&rocket, &environment, 1.8)
            .inclination_deg(inclination_deg)
            .fly();
        assert!(
            matches!(
                refused,
                Err(Error::Domain {
                    what: "rail inclination, degrees above the horizon",
                    value,
                    allowed: "above 0 and at most 90",
                })
                    if value.to_bits() == inclination_deg.to_bits()
            ),
            "{inclination_deg}: {refused:?}"
        );
    }
    // A whole rail keeps its own angles, exactly, unless the degrees are set too.
    let rail = Rail {
        azimuth_rad: 0.3,
        elevation_rad: 1.4,
        ..Rail::vertical(1.8)
    };
    let launch = Flight::builder(&rocket, &environment, 1.0).rail(rail);
    assert_eq!(launch.simulation().unwrap().rail(), rail);
    let steeper = launch.inclination_deg(89.0).simulation().unwrap();
    assert_eq!(steeper.rail().elevation_rad, 89.0_f64.to_radians());
    assert_eq!(steeper.rail().azimuth_rad, 0.3);
}

/// A packed mass's position places its packing's end, so packing it moves its center by half its
/// length (the guide says so); placed by its middle, it doesn't move.
#[test]
fn packing_a_mass_moves_its_center_unless_placed_by_its_middle() {
    // A tube, its motor, and the bay: the rocket's mass and the `z` of its center of gravity.
    let with_bay = |bay: Mass| {
        let paper = material("kraft_phenolic").unwrap();
        let mut rocket = Rocket::new("Bay", 0.0563).unwrap();
        rocket
            .add_tube(Tube::new(0.9, 0.00115, paper.clone()))
            .unwrap()
            .add_motor_tube(MotorTube::new(0.2, 0.029, 0.001, paper))
            .unwrap()
            .add_mass(bay)
            .unwrap()
            .set_motor(Motor::from_catalog("H54").unwrap())
            .unwrap();
        let properties = rocket.mass_properties(0.0).unwrap();
        (properties.mass_kg, properties.cg_m.z)
    };
    let top = Position::Top { aft_offset_m: 0.07 };
    let (mass_kg, point_z) = with_bay(Mass::new(0.2, top));
    let (_, packed_z) = with_bay(Mass::new(0.2, top).packed(0.15, 0.05));
    // The bay's center moves 0.075 m aft, and the rocket's by 0.2 × 0.075 / its mass.
    let shift_m = 0.2 * 0.075 / mass_kg;
    assert!(
        ((point_z - packed_z) - shift_m).abs() < 1e-12,
        "{} against {shift_m}",
        point_z - packed_z
    );
    let middle = Position::Middle { aft_offset_m: 0.0 };
    let (_, point_z) = with_bay(Mass::new(0.2, middle));
    let (_, packed_z) = with_bay(Mass::new(0.2, middle).packed(0.15, 0.05));
    assert!((point_z - packed_z).abs() < 1e-15, "{point_z} {packed_z}");
}

/// The builder refuses a fin set of more than [`FinSet::MAX_COUNT`] fins by its count (issue
/// #255: four billion fins were taken, and the margin never came back), and takes the bound. On
/// the example's 54 mm rocket with the issue's 50/20/30/20 mm fins, the margin of 8 fins is a
/// number and of 64 is the aerodynamics' own refusal, both returned at once.
#[test]
fn a_fin_count_over_the_bound_is_refused_and_the_margin_returns() {
    let planform = trapezoid([0.05, 0.02, 0.03, 0.02]);
    let fins = |count| Fins::new(count, planform.clone(), 0.003, material("abs").unwrap());
    let mut rocket = Rocket::new("R", 0.0563).unwrap();
    rocket
        .add_nose(Nose::solid(
            NoseShape::Ogive { radius_ratio: 1.0 },
            0.22,
            material("abs").unwrap(),
        ))
        .unwrap()
        .add_tube(Tube::new(0.9, 0.001, material("abs").unwrap()))
        .unwrap();
    for count in [FinSet::MAX_COUNT + 1, 4_000_000_000] {
        match rocket.add_fins(fins(count)) {
            Err(Error::Design(DesignError::Domain { what, value })) => {
                assert_eq!(what, "fin count (1 to 64)");
                assert_eq!(value, f64::from(count));
            }
            other => panic!("{count} fins: {other:?}"),
        }
    }
    rocket.add_fins(fins(FinSet::MAX_COUNT)).unwrap();

    let with_fins = |count| {
        let mut design = built().design().clone();
        if let Part::FinSet(set) = &mut design.stages[0].components[1].children[1].part {
            set.count = count;
            set.planform = planform.clone();
        } else {
            panic!("the example's fins moved");
        }
        Rocket::from_design(design, "168H54-10A").unwrap()
    };
    let eight = with_fins(8).static_margin_cal(0.0, 0.3).unwrap();
    assert!(eight.is_some_and(f64::is_finite), "{eight:?}");
    match with_fins(FinSet::MAX_COUNT).static_margin_cal(0.0, 0.3) {
        Err(Error::Aero(hpr_aero::AeroError::InComponent { id, source })) => {
            assert_eq!(id, "fins");
            match *source {
                hpr_aero::AeroError::Domain { what, value } => {
                    assert_eq!(what, "fin count (1 to 8 have a normal-force model)");
                    assert_eq!(value, 64.0);
                }
                other => panic!("64 fins: {other:?}"),
            }
        }
        other => panic!("64 fins: {other:?}"),
    }
}

/// Weighing a rocket runs the checks a flight runs: a motor wider than its tube is refused by
/// both, not weighed by one and refused by the other.
#[test]
fn weighing_refuses_what_flying_refuses() {
    let mut rocket = built();
    rocket
        .set_motor(Motor::from_catalog("K400C").unwrap())
        .unwrap();
    let wider = |findings: &[hpr_design::Finding]| {
        findings
            .iter()
            .any(|finding| matches!(finding, hpr_design::Finding::MotorWiderThanMount { .. }))
    };
    match rocket.mass_properties(0.0) {
        Err(Error::DesignChecks(findings)) => assert!(wider(&findings), "{findings:?}"),
        other => panic!("expected the design checks, got {other:?}"),
    }
    assert!(matches!(
        rocket.margin(0.0, 0.3),
        Err(Error::DesignChecks(_))
    ));
    match Flight::builder(&rocket, &environment(), 1.8).fly() {
        Err(Error::Sim(hpr_sim::SimError::DesignChecks(findings))) => {
            assert!(wider(&findings), "{findings:?}");
        }
        other => panic!("expected the design checks, got {other:?}"),
    }
    assert!(matches!(
        built().mass_properties(-1.0),
        Err(Error::Domain {
            what: "time, s",
            ..
        })
    ));
}

/// `Rocket::margin` and `Rocket::mass_properties` weigh a two-stage rocket as its own flight does,
/// each motor burning from its own ignition. They used to burn every motor from launch, so while
/// the booster burned the sustainer read lighter than it was, and the margin wrong: too low where
/// the sustainer's motor sits ahead of the stack's center of gravity, as here, and too high where
/// it sits behind. The expected values are the flight's own at every step's end,
/// the stages kept together and the sustainer lit 0.5 s after the booster burns out.
#[test]
fn a_two_stage_rocket_is_weighed_as_it_flies() {
    /// The time, the mass and the static margin at each step's end, off the rail and climbing.
    struct Watch(Vec<(f64, f64, f64)>);
    impl hpr_sim::Observer for Watch {
        fn step(&mut self, step: &dyn hpr_sim::FlightStep) -> Result<(), hpr_sim::SimError> {
            if step.phase() == hpr_sim::Phase::Free {
                let end_s = step.end_s();
                if let Some(margin) = step.stability(end_s)?.static_margin.margin_cal {
                    let mass_kg = step.sample(end_s)?.mass_kg;
                    self.0.push((end_s, mass_kg, margin));
                }
            }
            Ok(())
        }
    }
    let (design, id) = two_stage_design(
        Ignition::Burnout {
            mount: "booster-motor-mount".to_owned(),
            delay_s: 0.5,
        },
        true,
    );
    let assembly = design.assemble(&id).unwrap();
    let burnout_s = |mount: &str| {
        let placed = assembly.motors.iter().find(|placed| placed.mount == mount);
        placed.unwrap().mounted.motor.burnout_time_s()
    };
    let lit_s = burnout_s("booster-motor-mount") + 0.5;
    let out_s = lit_s + burnout_s("sustainer-motor-mount");
    let rocket = Rocket::from_design(design.clone(), &id).unwrap();
    let mut watch = Watch(Vec::new());
    Flight::builder(&rocket, &environment(), 1.8)
        .fly_with(&mut watch)
        .unwrap();
    let within = |from_s: f64, to_s: f64| {
        let seen = watch.0.iter();
        seen.filter(|(time_s, ..)| (from_s..to_s).contains(time_s))
            .count()
    };
    assert!(within(0.0, lit_s) > 5, "{lit_s} s: {:?}", watch.0);
    assert!(within(lit_s, out_s) > 5, "{out_s} s: {:?}", watch.0);
    for &(time_s, mass_kg, margin_cal) in &watch.0 {
        let weighed = rocket.mass_properties(time_s).unwrap();
        assert!((weighed.mass_kg - mass_kg).abs() < 1e-9, "{time_s} s");
        let margin = rocket.static_margin_cal(time_s, 0.0).unwrap().unwrap();
        assert!((margin - margin_cal).abs() < 1e-9, "{time_s} s: {margin}");
    }

    // As the booster burns out, the sustainer is still full, so the rocket weighs more than one whose
    // motors both burned from launch. This design's sustainer motor sits ahead of the stack's center
    // of gravity, so a full one holds that center 3 cm farther forward.
    let at_s = lit_s - 0.5;
    let (own, together) = (
        rocket.mass_properties(at_s).unwrap(),
        assembly.mass_properties(at_s),
    );
    assert!(own.mass_kg > together.mass_kg + 0.05, "{own:?}");
    assert!(own.cg_m.z > together.cg_m.z + 0.03, "{own:?} {together:?}");

    // One motor lit at launch reads as it did.
    let single = built();
    let assembly = single.assemble().unwrap();
    for time_s in [0.0, 0.5, 1.0, 10.0] {
        let weighed = single.mass_properties(time_s).unwrap();
        assert_eq!(weighed, assembly.mass_properties(time_s), "{time_s} s");
    }
}

/// A fall with nothing open for more than a second after apogee is said, and one braked in time
/// isn't. The seconds expected are the device's own lag after its trigger at apogee, so no
/// flown number checks another. Python gave such a landing as a plain number, where `hpr sim`
/// marked it.
#[test]
fn a_fall_with_no_device_open_is_noted() {
    let note = |recovery: &[(&str, Trigger, f64)]| {
        let mut rocket = built();
        let mut devices = Vec::new();
        for &(name, trigger, lag_s) in recovery {
            let mut device = parachute();
            (device.name, device.trigger, device.lag_s) = (name.to_owned(), trigger, lag_s);
            devices.push(device);
        }
        // `built`'s own parachute opens at its motor's charge, so the rocket flies from its design.
        let configuration = rocket.design().configurations[0].id.clone();
        rocket = Rocket::from_design(rocket.design().clone(), &configuration).unwrap();
        for device in devices {
            rocket.add_parachute(device);
        }
        let flight = Flight::builder(&rocket, &environment(), 1.8).fly().unwrap();
        assert!(flight.landing().is_some());
        flight.fall_note(rocket.recovery())
    };
    // Late by its lag: 1.5 s after apogee it falls at some 15 m/s on its airframe alone.
    let late = note(&[("Main", Trigger::Apogee, 1.5)]).unwrap();
    assert!(
        late.starts_with("the rocket fell 1.5 s from apogee before `Main` opened. "),
        "{late}"
    );
    // The first to open is named, whatever its place in the list.
    let low = Trigger::Altitude {
        height_above_ground_m: 100.0,
    };
    let first = note(&[("Main", low, 0.0), ("Drogue", Trigger::Apogee, 2.5)]).unwrap();
    assert!(
        first.starts_with("the rocket fell 2.5 s from apogee before `Drogue` opened. "),
        "{first}"
    );
    // Within a second it is braked, and so is a rocket whose main opens low under a drogue.
    assert_eq!(note(&[("Main", Trigger::Apogee, 0.9)]), None);
    assert_eq!(
        note(&[("Drogue", Trigger::Apogee, 0.0), ("Main", low, 0.0)]),
        None
    );
    // Nothing aboard to open.
    let bare = note(&[]).unwrap();
    assert!(
        bare.starts_with("no recovery device opened, so the rocket falls from apogee on its")
            && bare.ends_with("are not a prediction"),
        "{bare}"
    );
}

/// `fly_with` shows the observer every step: a recorder's last row is the flight's end.
#[test]
fn an_observer_sees_the_flight() {
    use hpr_sim::{Channel, Recorder};
    let rocket = built();
    let mut recorder = Recorder::new(vec![Channel::Time, Channel::Mass], None).unwrap();
    let flight = Flight::builder(&rocket, &environment(), 1.8)
        .fly_with(&mut recorder)
        .unwrap();
    let last = recorder.rows().last().unwrap();
    let end = flight.result().final_sample;
    assert_eq!((last[0], last[1]), (end.time_s, end.mass_kg));
    assert_eq!(
        flight,
        Flight::builder(&rocket, &environment(), 1.8).fly().unwrap()
    );
    // A flight's record reads back as the same flight.
    let text = serde_json::to_string(&flight).unwrap();
    assert_eq!(serde_json::from_str::<Flight>(&text).unwrap(), flight);
    // A record saved before the drag issue warnings were kept reads back, with none.
    let mut old: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert!(
        old.as_object_mut()
            .unwrap()
            .remove("issue_warnings")
            .is_some()
    );
    let read = serde_json::from_value::<Flight>(old).unwrap();
    assert!(read.issue_warnings().is_empty());
    assert_eq!(read.summary(), flight.summary());
}

/// hpr's own drag buildup, handed back through the drag-model trait unchanged.
#[derive(Debug)]
struct HprsOwn;

impl hpr_aero::DragModel for HprsOwn {
    fn zero_lift_drag(&self, query: &hpr_aero::DragQuery<'_>) -> Result<f64, hpr_aero::AeroError> {
        Ok(query.buildup()?.zero_lift_coefficient)
    }
}

/// The same drag coefficient at every flow.
#[derive(Debug)]
struct ConstantDrag(f64);

impl hpr_aero::DragModel for ConstantDrag {
    fn zero_lift_drag(&self, _query: &hpr_aero::DragQuery<'_>) -> Result<f64, hpr_aero::AeroError> {
        Ok(self.0)
    }
}

/// Whether `flight`, flown on a drag of its own, is `own`, flown on hpr's, bit for bit: the same
/// result, summary and warnings, less the warnings of hpr's drag buildup, which a drag of the
/// flight's own never meets: #18 (fully turbulent friction), #913 (the base rule) and its fins'
/// #858 and #69.
fn same_flight_less_the_buildups(flight: &Flight, own: &Flight) {
    assert_eq!(flight.result(), own.result());
    assert_eq!(flight.summary(), own.summary());
    let buildups = [18, 913, 858, 69];
    let mut warnings = own.issue_warnings().to_vec();
    for number in buildups {
        let at = warnings
            .iter()
            .position(|warning| warning.number() == number);
        assert!(at.is_some(), "hpr's drag meets #{number}");
    }
    warnings.retain(|warning| !buildups.contains(&warning.number()));
    assert_eq!(flight.issue_warnings(), warnings.as_slice());
}

/// A drag model is flown in hpr's place: one handing back hpr's own drag flies the same flight,
/// bit for bit, and a constant one flies as the same constant table.
#[test]
fn a_drag_model_is_flown_in_place_of_hprs_drag() {
    let rocket = built();
    let environment = environment();
    let launch = Flight::builder(&rocket, &environment, 1.8);
    let own = launch.fly().unwrap();
    same_flight_less_the_buildups(&launch.clone().drag_model(HprsOwn).fly().unwrap(), &own);

    let table = hpr_aero::DragTable::from_csv("0,0.5\n1,0.5\n", None).unwrap();
    let by_table = launch
        .simulation()
        .unwrap()
        .with_drag_table(table)
        .run(&mut ())
        .unwrap();
    let by_model = launch.clone().drag_model(ConstantDrag(0.5)).fly().unwrap();
    assert_eq!(by_model.result(), &by_table);
    assert_ne!(by_model.apogee_m(), own.apogee_m());

    // More drag, a lower apogee; the last model set is the one flown.
    let draggier = launch.clone().drag_model(ConstantDrag(0.9)).fly().unwrap();
    assert!(draggier.apogee_m().unwrap() < by_model.apogee_m().unwrap());
    let last = launch
        .clone()
        .drag_model(ConstantDrag(0.9))
        .drag_model(HprsOwn)
        .fly()
        .unwrap();
    same_flight_less_the_buildups(&last, &own);

    // One shared model flies two builders' flights the same.
    let shared: std::sync::Arc<dyn hpr_aero::DragModel> = std::sync::Arc::new(ConstantDrag(0.5));
    let other = Flight::builder(&rocket, &environment, 1.8);
    assert_eq!(
        launch
            .clone()
            .shared_drag_model(shared.clone())
            .fly()
            .unwrap(),
        other.shared_drag_model(shared).fly().unwrap()
    );
    assert_eq!(
        launch
            .clone()
            .shared_drag_model(std::sync::Arc::new(ConstantDrag(0.5)))
            .fly()
            .unwrap(),
        by_model
    );

    // A model that answers nonsense stops the flight, named.
    let error = launch.drag_model(ConstantDrag(-1.0)).fly().unwrap_err();
    assert!(
        matches!(
            &error,
            Error::Sim(hpr_sim::SimError::Aero(hpr_aero::AeroError::Domain { what, value }))
                if *what == "zero-lift drag coefficient from a drag model" && *value == -1.0
        ),
        "{error:?}"
    );
}

/// A drag table is flown in hpr's place, as the simulation's own table is: a constant table
/// flies as the same constant model, its power-on curve only while the motor burns, and one on
/// another reference diameter rescaled by the areas. The last model or table set is flown.
#[test]
fn a_drag_table_is_flown_in_place_of_hprs_drag() {
    let rocket = built();
    let environment = environment();
    let launch = Flight::builder(&rocket, &environment, 1.8);
    let own = launch.fly().unwrap();
    let half = hpr_aero::DragTable::from_csv("0,0.5\n1,0.5\n", None).unwrap();
    let by_table = launch.clone().drag_table(half.clone()).fly().unwrap();
    assert_eq!(
        by_table,
        launch.clone().drag_model(ConstantDrag(0.5)).fly().unwrap()
    );
    assert_eq!(
        by_table.result(),
        &launch
            .simulation()
            .unwrap()
            .with_drag_table(half.clone())
            .run(&mut ())
            .unwrap()
    );

    // Whichever of a model and a table is set last is flown.
    assert_eq!(
        launch
            .clone()
            .drag_model(HprsOwn)
            .drag_table(half.clone())
            .fly()
            .unwrap(),
        by_table
    );
    same_flight_less_the_buildups(
        &launch
            .clone()
            .drag_table(half.clone())
            .drag_model(HprsOwn)
            .fly()
            .unwrap(),
        &own,
    );

    // Less drag while the motor burns, a higher apogee than power off's alone, and a lower one
    // than with the power-on curve all the way.
    let apogee = |table: hpr_aero::DragTable| {
        launch
            .clone()
            .drag_table(table)
            .fly()
            .unwrap()
            .apogee_m()
            .unwrap()
    };
    let both =
        apogee(hpr_aero::DragTable::from_csv("0,0.5\n1,0.5\n", Some("0,0.2\n1,0.2\n")).unwrap());
    let low = apogee(hpr_aero::DragTable::from_csv("0,0.2\n1,0.2\n", None).unwrap());
    let high = by_table.apogee_m().unwrap();
    assert!(high < both && both < low, "{high} {both} {low}");

    // A quarter of the coefficient on twice the diameter is the same drag.
    // `built`'s body diameter, its largest and so its reference diameter.
    let reference_diameter_m = 0.0563;
    let wide = hpr_aero::DragTable::from_csv("0,0.125\n1,0.125\n", None)
        .unwrap()
        .with_reference_diameter_m(2.0 * reference_diameter_m)
        .unwrap();
    let rescaled = apogee(wide);
    assert!((rescaled - high).abs() <= 1e-9 * high, "{rescaled} {high}");

    // Drag that pushes is refused where the flight meets it, in either curve, and past a table's
    // rows where it extrapolates below zero.
    use hpr_core::interp::{Extrapolation, Interpolation, Table1D};
    let falling = Table1D::new(
        vec![0.1, 0.2],
        vec![0.1, 0.5],
        Interpolation::Linear,
        Extrapolation::Linear,
    )
    .unwrap();
    let tables = [
        hpr_aero::DragTable::from_csv("0,-0.01\n1,0.5\n", None).unwrap(),
        hpr_aero::DragTable::from_csv("0,0.5\n1,0.5\n", Some("0,-0.2\n1,0.5\n")).unwrap(),
        hpr_aero::DragTable::new(falling, None),
    ];
    for table in tables {
        let error = launch.clone().drag_table(table).fly().unwrap_err();
        assert!(
            matches!(
                &error,
                Error::Sim(hpr_sim::SimError::Aero(hpr_aero::AeroError::Domain { what, value }))
                    if *what == "zero-lift drag coefficient from a drag table" && *value < 0.0
            ),
            "{error:?}"
        );
    }
}

/// A gravity model other than the default is flown, and the Earth's rotation kept with it.
#[test]
fn a_gravity_model_is_flown_in_place_of_the_default() {
    use hpr_core::earth::GravityModel;
    let rocket = built();
    let taylor = environment()
        .with_gravity(GravityModel::VerticalTaylor)
        .unwrap();
    assert_eq!(
        taylor.sim().earth.gravity_model(),
        GravityModel::VerticalTaylor
    );
    assert_eq!(
        taylor.sim().earth.rotation(),
        environment().sim().earth.rotation()
    );
    assert_eq!(taylor.sim().site(), environment().sim().site());
    let own = Flight::builder(&rocket, &environment(), 1.8).fly().unwrap();
    let by_taylor = Flight::builder(&rocket, &taylor, 1.8).fly().unwrap();
    // The two formulas differ by about 1e-8 near the ground (docs/physics/gravity.md), not by
    // nothing.
    let (a, b) = (own.apogee_m().unwrap(), by_taylor.apogee_m().unwrap());
    assert!(a != b && (a - b).abs() < 1e-6 * a, "{a} {b}");
    // A weaker uniform field, a higher flight.
    let light = environment()
        .with_gravity(GravityModel::Constant { g_mps2: 9.0 })
        .unwrap();
    let lighter = Flight::builder(&rocket, &light, 1.8).fly().unwrap();
    assert!(lighter.apogee_m().unwrap() > a);
    let error = environment()
        .with_gravity(GravityModel::Constant { g_mps2: -1.0 })
        .unwrap_err();
    assert!(
        matches!(
            error,
            Error::Core(hpr_core::CoreError::Domain { what, value })
                if what.starts_with("constant gravity magnitude") && value == -1.0
        ),
        "{error:?}"
    );
}

/// Loft lesson L95: a degenerate design must be refused or fly to finite numbers, never to a NaN
/// or a hang. The builder refuses each one as it is given, naming it. Put straight into a design
/// the builder can't check, each is refused before the flight or flies finite.
#[test]
fn degenerate_designs_error_or_stay_finite() {
    let abs = || material("abs").unwrap();
    let ogive = NoseShape::Ogive { radius_ratio: 1.0 };
    let domain = |result: Result<&mut Rocket, Error>| match result {
        Err(Error::Domain { what, value, .. }) => (what, value),
        other => panic!("expected a domain error, got {other:?}"),
    };

    // Zero radius.
    assert!(matches!(
        Rocket::new("Zero", 0.0),
        Err(Error::Domain { what: "rocket diameter, m", value, .. }) if value == 0.0
    ));
    let mut rocket = Rocket::new("Degenerate", 0.05).unwrap();
    let zero_tube = Tube::new(0.5, 0.001, abs()).with_diameter_m(0.0);
    assert_eq!(domain(rocket.add_tube(zero_tube)).0, "tube diameter, m");

    // NaN tokens, wherever a number goes.
    let (what, value) = domain(rocket.add_nose(Nose::solid(ogive, f64::NAN, abs())));
    assert!(what == "nose length, m" && value.is_nan());
    // A shape parameter out of its range: an ogive's radius ratio, its arc's radius over a tangent
    // ogive's, is at least the nose's radius over its length, 0.025 / 0.2 here.
    let short_arc = NoseShape::Ogive { radius_ratio: 0.1 };
    let design_domain = |result: Result<&mut Rocket, Error>| match result {
        Err(Error::Design(DesignError::Domain { what, value })) => (what, value),
        other => panic!("expected the design's domain error, got {other:?}"),
    };
    let (what, value) = design_domain(rocket.add_nose(Nose::solid(short_arc, 0.2, abs())));
    assert!(what.contains("ogive") && value == 0.1, "{what} {value}");
    let nan_wall = Nose::hollow(ogive, 0.2, f64::NAN, abs());
    assert_eq!(domain(rocket.add_nose(nan_wall)).0, "nose wall, m");
    let nan_tube = Tube::new(f64::INFINITY, 0.001, abs());
    assert_eq!(domain(rocket.add_tube(nan_tube)).0, "tube length, m");
    rocket.add_tube(Tube::new(0.5, 0.001, abs())).unwrap();
    let nan_mass = Mass::new(f64::NAN, Position::Top { aft_offset_m: 0.0 });
    assert_eq!(domain(rocket.add_mass(nan_mass)).0, "mass, kg");
    let nan_place = Mass::new(
        0.1,
        Position::Top {
            aft_offset_m: f64::NAN,
        },
    );
    assert_eq!(domain(rocket.add_mass(nan_place)).0, "position, m");
    assert!(matches!(
        rocket.add_fins(Fins::new(
            3,
            trapezoid([0.1, f64::NAN, 0.05, 0.0]),
            0.003,
            abs()
        )),
        Err(Error::Design(_))
    ));
    assert!(matches!(
        Rocket::new("NaN", f64::NAN),
        Err(Error::Domain { .. })
    ));
    assert!(matches!(
        Environment::new(f64::NAN, 0.0, 0.0),
        Err(Error::Core(_))
    ));

    // Zero fins.
    assert!(matches!(
        rocket.add_fins(Fins::new(
            0,
            trapezoid([0.1, 0.05, 0.05, 0.0]),
            0.003,
            abs()
        )),
        Err(Error::Design(_))
    ));

    // Negative mass.
    let negative = Mass::new(-0.1, Position::Top { aft_offset_m: 0.0 });
    let (what, value) = domain(rocket.add_mass(negative));
    assert!(what == "mass, kg" && value == -0.1);

    // The same, put straight into the tree of a rocket that flies, where only the design's own
    // checks see them: each is refused before the flight, by the part it is in, or flies to
    // finite numbers. Without any fin set the rocket is unstable, and tumbles.
    let refused = |id: &'static str, what: &'static str| -> Refusal { Some((id, what)) };
    let cases: [(&str, Spoil, Refusal); 9] = [
        (
            "zero tube radius",
            |design| {
                if let Part::BodyTube(tube) = &mut design.stages[0].components[1].part {
                    tube.outer_radius_m = 0.0;
                }
            },
            // The nose's shoulder takes the tube's inner radius, and finds it negative first.
            refused("nose", "outer radius"),
        ),
        (
            "zero tube radius, no shoulder before it",
            |design| {
                if let Part::NoseCone(nose) = &mut design.stages[0].components[0].part {
                    nose.shoulder = None;
                }
                design.stages[0].components[0].auto.clear();
                if let Part::BodyTube(tube) = &mut design.stages[0].components[1].part {
                    tube.outer_radius_m = 0.0;
                }
            },
            refused("tube", "outer radius"),
        ),
        (
            "NaN nose length",
            |design| {
                if let Part::NoseCone(nose) = &mut design.stages[0].components[0].part {
                    nose.length_m = f64::NAN;
                }
            },
            refused("nose", "body component length"),
        ),
        (
            "NaN fin span",
            |design| {
                if let Part::FinSet(FinSet {
                    planform: FinPlanform::Trapezoidal { span_m, .. },
                    ..
                }) = &mut design.stages[0].components[1].children[1].part
                {
                    *span_m = f64::NAN;
                }
            },
            refused("fins", "fin span"),
        ),
        (
            "zero fins",
            |design| {
                if let Part::FinSet(fins) = &mut design.stages[0].components[1].children[1].part {
                    fins.count = 0;
                }
            },
            refused("fins", "fin count (1 to 64)"),
        ),
        (
            "four billion fins",
            |design| {
                if let Part::FinSet(fins) = &mut design.stages[0].components[1].children[1].part {
                    fins.count = 4_000_000_000;
                }
            },
            refused("fins", "fin count (1 to 64)"),
        ),
        (
            "no fin set",
            |design| {
                design.stages[0].components[1].children.remove(1);
            },
            None,
        ),
        (
            "negative mass",
            |design| {
                if let Part::MassComponent(mass) =
                    &mut design.stages[0].components[1].children[2].part
                {
                    mass.mass_kg = -0.1;
                }
            },
            refused("mass", "mass"),
        ),
        (
            "negative mass override",
            |design| {
                design.stages[0].overrides.mass_kg = Some(-1.0);
            },
            refused("sustainer", "mass override (kg)"),
        ),
    ];
    for (name, spoil, expected) in cases {
        let mut design = built().design().clone();
        let before = design.clone();
        spoil(&mut design);
        assert_ne!(design, before, "{name}: the case changed nothing");
        let outcome = Rocket::from_design(design, "168H54-10A").and_then(|mut rocket| {
            rocket.add_parachute(parachute());
            Flight::builder(&rocket, &environment(), 1.8).fly()
        });
        match (outcome, expected) {
            (Ok(flight), None) => assert_flies_finite(name, &flight),
            (
                Err(Error::Sim(hpr_sim::SimError::Design(DesignError::InComponent { id, source }))),
                Some((part, quantity)),
            ) if id == part
                && matches!(*source, DesignError::Domain { what, .. } if what == quantity) => {}
            (other, expected) => panic!("{name}: expected {expected:?}, got {other:?}"),
        }
    }
}

/// A change that spoils a design.
type Spoil = fn(&mut hpr_design::Rocket);

/// The part and the quantity that refuse a spoiled design, or `None` if it flies.
type Refusal = Option<(&'static str, &'static str)>;

/// Every number a flight reports is finite.
fn assert_flies_finite(name: &str, flight: &Flight) {
    let summary = flight.summary();
    let peaks = [
        summary.rail_exit_speed_m_s,
        summary.max_speed_m_s,
        summary.max_mach,
        summary.max_dynamic_pressure_pa,
        summary.max_acceleration_m_s2,
    ];
    for peak in peaks.into_iter().flatten() {
        assert!(
            peak.value.is_finite() && peak.time_s.is_finite(),
            "{name}: {peak:?}"
        );
    }
    for event in &flight.result().events {
        let sample = &event.sample;
        let numbers = [
            sample.time_s,
            sample.height_above_ground_m,
            sample.cg_velocity_enu_m_s.length(),
            sample.mass_kg,
            sample.mach,
        ];
        assert!(
            numbers.iter().all(|x| x.is_finite()),
            "{name}: {:?} at {:?}",
            numbers,
            event.kind
        );
    }
}

/// The height above sea level, m, at which the flight refused a wind whose velocity isn't finite,
/// from its error; any other error fails the test.
fn refused_wind_height_msl_m(error: &Error) -> f64 {
    match error {
        Error::Sim(hpr_sim::SimError::Domain { what, value })
            if what.contains("the wind's velocity is not finite") =>
        {
            assert!(error.to_string().contains("wind"), "{error}");
            *value
        }
        other => panic!("not the wind's refusal: {other:?}"),
    }
}

/// A wind of your own that isn't a finite velocity stops the climb where it is read, with an
/// error naming the wind and the height (issue #237). Before, the drag's Reynolds number was the
/// first to see it, and the error named that instead.
#[test]
fn a_wind_that_is_not_finite_stops_the_flight() {
    /// A west wind of `speed_m_s` above 300 m over the site, and calm below.
    #[derive(Debug)]
    struct Aloft(f64);
    impl hpr_atmos::Wind for Aloft {
        fn wind(&self, height_msl_m: f64) -> Result<hpr_atmos::WindSample, hpr_atmos::AtmosError> {
            let east_m_s = if height_msl_m > 1700.0 { self.0 } else { 0.0 };
            Ok(hpr_atmos::WindSample {
                velocity_enu_m_s: hpr_core::DVec3::new(east_m_s, 0.0, 0.0),
                extrapolated: None,
            })
        }
    }
    let rocket = built();
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let environment = environment().with_wind(Aloft(bad));
        let error = Flight::builder(&rocket, &environment, 1.8)
            .fly()
            .unwrap_err();
        // Refused on the way up through 1,700 m, within a step of it.
        let height_msl_m = refused_wind_height_msl_m(&error);
        assert!(
            height_msl_m > 1700.0 && height_msl_m < 1750.0,
            "{bad}: {height_msl_m}"
        );
    }
    // The same wind, finite, flies.
    let environment = environment().with_wind(Aloft(5.0));
    assert!(Flight::builder(&rocket, &environment, 1.8).fly().is_ok());
}

/// Under a canopy there is no drag model to see a wind that isn't finite; the flight refuses it
/// where it reads it, naming the wind and the height (issue #237). Before, the integrator's own
/// check that the state stays finite fired, and the error said only that the integration failed.
#[test]
fn a_wind_that_is_not_finite_under_a_canopy_stops_the_descent() {
    use std::sync::atomic::{AtomicBool, Ordering};

    /// A west wind of `.0` below 1,900 m above sea level (500 m above the site) once the flight
    /// has been above 2,400 m, and calm otherwise: the rocket meets it only coming down.
    #[derive(Debug)]
    struct OnTheWayDown(f64, AtomicBool);
    impl hpr_atmos::Wind for OnTheWayDown {
        fn wind(&self, height_msl_m: f64) -> Result<hpr_atmos::WindSample, hpr_atmos::AtmosError> {
            if height_msl_m > 2400.0 {
                self.1.store(true, Ordering::Relaxed);
            }
            let down = self.1.load(Ordering::Relaxed) && height_msl_m < 1900.0;
            Ok(hpr_atmos::WindSample {
                velocity_enu_m_s: hpr_core::DVec3::new(if down { self.0 } else { 0.0 }, 0.0, 0.0),
                extrapolated: None,
            })
        }
    }
    let rocket = built();
    // In calm air the parachute opens above 2,400 m (1,000 m over the site), so the rocket is
    // under it when it comes down through 1,900 m.
    let calm = Flight::builder(&rocket, &environment(), 1.8).fly().unwrap();
    let opened = calm
        .result()
        .event(EventKind::Deployment(0))
        .unwrap()
        .sample;
    assert!(opened.height_above_ground_m > 1000.0, "{opened:?}");
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let environment = environment().with_wind(OnTheWayDown(bad, AtomicBool::new(false)));
        let error = Flight::builder(&rocket, &environment, 1.8)
            .fly()
            .unwrap_err();
        // Refused on the way down through 1,900 m, within a step of it.
        let height_msl_m = refused_wind_height_msl_m(&error);
        assert!(
            height_msl_m < 1900.0 && height_msl_m > 1850.0,
            "{bad}: {height_msl_m}"
        );
    }
    // The same wind, finite, flies to the ground.
    let environment = environment().with_wind(OnTheWayDown(5.0, AtomicBool::new(false)));
    assert!(Flight::builder(&rocket, &environment, 1.8).fly().is_ok());
}

/// The fields of the air a test atmosphere spoils, with the words the flight's refusal uses for
/// each, and whether the flight takes a zero (a vacuum's density and pressure).
const AIR_FIELDS: [(&str, bool); 5] = [
    ("density", true),
    ("pressure", true),
    ("temperature", false),
    ("speed of sound", false),
    ("viscosity", false),
];

/// The standard atmosphere's air at `height_msl_m`, with field `field` of [`AIR_FIELDS`] set to
/// `value` where `spoiled` is true.
fn spoiled_air(
    height_msl_m: f64,
    field: usize,
    value: f64,
    spoiled: bool,
) -> Result<hpr_atmos::AirSample, hpr_atmos::AtmosError> {
    let mut sample = hpr_atmos::Ussa76::standard().sample(height_msl_m)?;
    if spoiled {
        let air = &mut sample.air;
        *[
            &mut air.density_kg_m3,
            &mut air.pressure_pa,
            &mut air.temperature_k,
            &mut air.speed_of_sound_m_s,
            &mut air.dynamic_viscosity_pa_s,
        ]
        .into_iter()
        .nth(field)
        .unwrap() = value;
    }
    Ok(sample)
}

/// The height above sea level, m, at which the flight refused the air's `field`, from its error;
/// any other error fails the test.
fn refused_air_height_msl_m(error: &Error, field: &str) -> f64 {
    match error {
        Error::Sim(hpr_sim::SimError::Domain { what, value })
            if what.starts_with("height above sea level, m, at which the air's ")
                && what.contains(&format!("the air's {field} is ")) =>
        {
            assert!(error.to_string().contains(field), "{error}");
            *value
        }
        other => panic!("not the refusal of the air's {field}: {other:?}"),
    }
}

/// Each field of the air the flight can't use stops the climb where it is read, with an error
/// naming the field and the height (issue #301). Before, a density that was negative or minus
/// infinity turned the drag off and the rocket climbed about twice as high, with no error; a
/// temperature or pressure that wasn't finite flew on unseen, and an infinite speed of sound or
/// viscosity flew with a Mach or Reynolds number of zero. A zero density or pressure, a vacuum's,
/// is taken.
#[test]
fn air_the_flight_cannot_use_stops_the_climb() {
    /// The standard atmosphere, with field `.0` set to `.1` above 1,700 m above sea level (300 m
    /// over the site).
    #[derive(Debug)]
    struct Aloft(usize, f64);
    impl hpr_atmos::Atmosphere for Aloft {
        fn air(&self, height_msl_m: f64) -> Result<hpr_atmos::AirSample, hpr_atmos::AtmosError> {
            spoiled_air(height_msl_m, self.0, self.1, height_msl_m > 1700.0)
        }
    }
    let rocket = built();
    for (field, &(name, takes_zero)) in AIR_FIELDS.iter().enumerate() {
        let zero = if takes_zero { vec![] } else { vec![0.0] };
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -1.0]
            .into_iter()
            .chain(zero)
        {
            let environment = environment().with_atmosphere(Aloft(field, bad));
            let error = Flight::builder(&rocket, &environment, 1.8)
                .fly()
                .unwrap_err();
            // Refused on the way up through 1,700 m, within a step of it.
            let height_msl_m = refused_air_height_msl_m(&error, name);
            assert!(
                height_msl_m > 1700.0 && height_msl_m < 1750.0,
                "{name} {bad}: {height_msl_m}"
            );
        }
        if takes_zero {
            let environment = environment().with_atmosphere(Aloft(field, 0.0));
            assert!(
                Flight::builder(&rocket, &environment, 1.8).fly().is_ok(),
                "{name} 0"
            );
        }
    }
}

/// Under a canopy the flight reads the air too, and refuses each field it can't use there, naming
/// the field and the height (issue #301). Before, a density that was negative or minus infinity
/// turned the canopy's drag off and the rocket landed at about 99 m/s with no error; one that was
/// NaN or infinite stopped the flight with only "the integration failed"; the other fields went
/// unread.
#[test]
fn air_the_flight_cannot_use_under_a_canopy_stops_the_descent() {
    use std::sync::atomic::{AtomicBool, Ordering};

    /// The standard atmosphere, with field `.0` set to `.1` below 1,900 m above sea level (500 m
    /// over the site) once the flight has been above 2,400 m: the rocket meets it only coming
    /// down.
    #[derive(Debug)]
    struct OnTheWayDown(usize, f64, AtomicBool);
    impl hpr_atmos::Atmosphere for OnTheWayDown {
        fn air(&self, height_msl_m: f64) -> Result<hpr_atmos::AirSample, hpr_atmos::AtmosError> {
            if height_msl_m > 2400.0 {
                self.2.store(true, Ordering::Relaxed);
            }
            let down = self.2.load(Ordering::Relaxed) && height_msl_m < 1900.0;
            spoiled_air(height_msl_m, self.0, self.1, down)
        }
    }
    let rocket = built();
    // In the standard atmosphere the parachute opens above 2,400 m (1,000 m over the site), so the
    // rocket is under it when it comes down through 1,900 m.
    let calm = Flight::builder(&rocket, &environment(), 1.8).fly().unwrap();
    let opened = calm
        .result()
        .event(EventKind::Deployment(0))
        .unwrap()
        .sample;
    assert!(opened.height_above_ground_m > 1000.0, "{opened:?}");
    for (field, &(name, takes_zero)) in AIR_FIELDS.iter().enumerate() {
        let zero = if takes_zero { vec![] } else { vec![0.0] };
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -1.0]
            .into_iter()
            .chain(zero)
        {
            let environment =
                environment().with_atmosphere(OnTheWayDown(field, bad, AtomicBool::new(false)));
            let error = Flight::builder(&rocket, &environment, 1.8)
                .fly()
                .unwrap_err();
            // Refused on the way down through 1,900 m, within a step of it.
            let height_msl_m = refused_air_height_msl_m(&error, name);
            assert!(
                height_msl_m < 1900.0 && height_msl_m > 1850.0,
                "{name} {bad}: {height_msl_m}"
            );
        }
    }
}

/// The library's two-stage example's `.ork` text: an F15 in each stage, the booster dropping at
/// its burnout.
fn two_stage_ork() -> &'static str {
    let example = include_str!("../examples/ork_two_stage.rs");
    let start = example.find("r#\"").unwrap() + 3;
    let end = example[start..].find("\"#").unwrap() + start;
    &example[start..end]
}

/// A `.ork` stage whose center override covers its parts is read with its parts left in place,
/// as OpenRocket weighs it (ADR-340), and its flight warns of #1424 (M10.2b27), naming the
/// stage, on a drag of its own too. One that covers none of them and states no mass is kept as
/// written and changes nothing, so the flight doesn't.
#[test]
fn a_stage_center_override_covering_its_parts_warns_of_its_inertia() {
    let stage = "<stage><name>Sustainer</name><id>sustainer-stage</id>";
    assert_eq!(two_stage_ork().matches(stage).count(), 1);
    let numbers = |flight: &Flight| -> Vec<u32> {
        flight
            .issue_warnings()
            .iter()
            .map(hpr_sim::issues::IssueWarning::number)
            .collect()
    };
    let environment = environment();
    let fly = |covers: Option<bool>| {
        let ork = match covers {
            Some(covers) => two_stage_ork().replacen(
                stage,
                &format!(
                    "{stage}<overridecg>0.25</overridecg>\
                     <overridesubcomponentscg>{covers}</overridesubcomponentscg>"
                ),
                1,
            ),
            None => two_stage_ork().to_owned(),
        };
        let file = hpr_io::ork::read(ork.as_bytes()).unwrap().value;
        let design = hpr_io::ork::design(&file).value;
        let configuration = &design.motors.configurations[0];
        let rocket = Rocket::from_design(design.rocket.clone(), &configuration.id).unwrap();
        (
            design.rocket,
            Flight::builder(&rocket, &environment, 1.5).fly().unwrap(),
        )
    };
    let (design, covered) = fly(Some(true));
    assert_eq!(
        design.stages[0].override_rule,
        hpr_design::StageOverrideRule::PartsInPlace
    );
    assert_eq!(design.stages[0].overrides.cg_aft_m, Some(0.25));
    assert!(numbers(&covered).contains(&1424), "{:?}", numbers(&covered));
    let warning = covered
        .issue_warnings()
        .iter()
        .find(|warning| warning.number() == 1424)
        .unwrap();
    assert_eq!(warning.parts, ["sustainer-stage"]);
    assert_eq!(warning.issue.kind(), hpr_sim::issues::IssueKind::Flight);
    for covers in [Some(false), None] {
        let (design, flight) = fly(covers);
        assert_eq!(design.stages[0].overrides.cg_aft_m, None, "{covers:?}");
        assert!(!numbers(&flight).contains(&1424), "{covers:?}");
    }
    // A drag table of the flight's own keeps it: the inertia is the rocket's mass, not its drag.
    let ork = two_stage_ork().replacen(
        stage,
        &format!(
            "{stage}<overridecg>0.25</overridecg>\
             <overridesubcomponentscg>true</overridesubcomponentscg>"
        ),
        1,
    );
    let file = hpr_io::ork::read(ork.as_bytes()).unwrap().value;
    let design = hpr_io::ork::design(&file).value;
    let rocket =
        Rocket::from_design(design.rocket.clone(), &design.motors.configurations[0].id).unwrap();
    let table = hpr_aero::DragTable::from_csv("0,0.5\n1,0.5\n", None).unwrap();
    let tabled = Flight::builder(&rocket, &environment, 1.5)
        .drag_table(table)
        .fly()
        .unwrap();
    assert!(numbers(&tabled).contains(&1424), "{:?}", numbers(&tabled));
}

/// A `.ork` motor that states a nozzle exit flies its thrust corrected from the stand-in sea-level
/// test stand, and its flight warns of #2073, sized on the widest exit, in place of #1264's
/// curve flown as measured; a design file that gives its own stand's pressure meets neither. The
/// motor's thrust is no part of the drag, so a drag of the flight's own keeps the warning.
#[test]
fn a_ork_nozzle_exit_warns_that_its_test_stand_is_assumed() {
    let delays = ["<delay>4.0</delay>", "<delay>0.0</delay>"];
    for delay in delays {
        assert_eq!(two_stage_ork().matches(delay).count(), 1, "{delay}");
    }
    // A 12.3 mm (0.48 in) exit on the sustainer's F15, 10 mm on the booster's.
    let ork = two_stage_ork()
        .replacen(
            delays[0],
            &format!(
                "{}<nozzleexitdiameter>0.0123</nozzleexitdiameter>",
                delays[0]
            ),
            1,
        )
        .replacen(
            delays[1],
            &format!("{}<nozzleexitdiameter>0.01</nozzleexitdiameter>", delays[1]),
            1,
        );
    let environment = environment();
    let fly = |ork: &str, own_drag: bool| {
        let file = hpr_io::ork::read(ork.as_bytes()).unwrap().value;
        let design = hpr_io::ork::design(&file).value;
        let configuration = &design.motors.configurations[0];
        let rocket = Rocket::from_design(design.rocket, &configuration.id).unwrap();
        let builder = Flight::builder(&rocket, &environment, 1.5);
        if own_drag {
            let table = hpr_aero::DragTable::from_csv("0,0.5\n1,0.5\n", None).unwrap();
            builder.drag_table(table).fly().unwrap()
        } else {
            builder.fly().unwrap()
        }
    };
    let numbers = |flight: &Flight| -> Vec<u32> {
        flight
            .issue_warnings()
            .iter()
            .map(hpr_sim::issues::IssueWarning::number)
            .collect()
    };
    for own_drag in [false, true] {
        let flight = fly(&ork, own_drag);
        let found = numbers(&flight);
        assert!(found.contains(&2073), "{own_drag}: {found:?}");
        assert!(!found.contains(&1264), "{own_drag}: {found:?}");
        let warning = flight
            .issue_warnings()
            .iter()
            .find(|warning| warning.number() == 2073)
            .unwrap();
        assert_eq!(warning.issue.kind(), hpr_sim::issues::IssueKind::Flight);
        let widest_m2 = std::f64::consts::PI * 0.006_15 * 0.006_15;
        assert_eq!(
            warning.detail,
            Some(hpr_sim::issues::IssueDetail::StandPressure {
                exit_area_m2: widest_m2
            })
        );
        assert!(
            warning
                .message()
                .contains("So the rail-exit speed reads high, the side that flatters."),
            "{}",
            warning.message()
        );
    }
    // With no exit the curve flies as measured: #1264, not #2073.
    let bare = numbers(&fly(two_stage_ork(), false));
    assert!(bare.contains(&1264) && !bare.contains(&2073), "{bare:?}");
}

/// A tube fin set flown through [`Flight`] warns of #228 and #679 (M10.2b21, ADR-426). A drag
/// table or drag model of the flight's own drops #228, a drag issue, but keeps #679, a stability
/// one (ADR-181).
/// A normal-force table of its own, the buildup's slope and center at Mach 0.3 held flat, drops
/// #679 for #672, the table's own issue (M10.2b22), but keeps #228; with both tables it meets
/// #672 alone of the three.
#[test]
fn a_tube_fin_flight_warns_of_its_drag_and_its_margin() {
    let fins = "<subcomponents><trapezoidfinset><name>Sustainer fins</name>";
    let tubes = "<subcomponents><tubefinset><name>Tubes</name><id>tubes</id>\
                 <axialoffset method=\"bottom\">0.0</axialoffset><instancecount>6</instancecount>\
                 <length>0.1</length><radius>auto</radius><thickness>0.001</thickness>\
                 <material type=\"bulk\" density=\"680.0\">Cardboard</material></tubefinset>\
                 <trapezoidfinset><name>Sustainer fins</name>";
    assert_eq!(two_stage_ork().matches(fins).count(), 1);
    let ork = two_stage_ork().replacen(fins, tubes, 1);
    let file = hpr_io::ork::read(ork.as_bytes()).unwrap().value;
    let design = hpr_io::ork::design(&file).value;
    let configuration = &design.motors.configurations[0];
    let rocket = Rocket::from_design(design.rocket.clone(), &configuration.id).unwrap();
    let environment = environment();
    let numbers = |flight: &Flight| -> Vec<u32> {
        flight
            .issue_warnings()
            .iter()
            .map(hpr_sim::issues::IssueWarning::number)
            .collect()
    };
    let own = Flight::builder(&rocket, &environment, 1.5).fly().unwrap();
    let warned = numbers(&own);
    assert!(warned.contains(&228) && warned.contains(&679), "{warned:?}");
    let table = hpr_aero::DragTable::from_csv("0,0.5\n1,0.5\n", None).unwrap();
    let tabled = Flight::builder(&rocket, &environment, 1.5)
        .drag_table(table.clone())
        .fly()
        .unwrap();
    let warned = numbers(&tabled);
    assert!(
        !warned.contains(&228) && warned.contains(&679),
        "{warned:?}"
    );
    // A drag model of its own drops #228 the same way: the builder sets the flight's own drag
    // from either.
    let modeled = Flight::builder(&rocket, &environment, 1.5)
        .drag_model(ConstantDrag(0.5))
        .fly()
        .unwrap();
    let warned = numbers(&modeled);
    assert!(
        !warned.contains(&228) && warned.contains(&679),
        "{warned:?}"
    );
    let builder = Flight::builder(&rocket, &environment, 1.5);
    let normal = builder
        .simulation()
        .unwrap()
        .aero()
        .normal_force(&hpr_aero::Flow::axial(0.3))
        .unwrap();
    let flat = |value: f64| {
        hpr_core::interp::Table1D::new(
            vec![0.0, 1.0],
            vec![value, value],
            hpr_core::interp::Interpolation::Linear,
            hpr_core::interp::Extrapolation::Clamp,
        )
        .unwrap()
    };
    let column = hpr_aero::NormalForceColumn::new(
        0.0,
        flat(normal.slope_per_rad),
        flat(normal.cp_station_m.unwrap()),
    );
    let normal_table = hpr_aero::NormalForceTable::new(vec![column]).unwrap();
    assert!(!numbers(&own).contains(&672) && !numbers(&tabled).contains(&672));
    let warned = numbers(
        &builder
            .normal_force_table(normal_table.clone())
            .fly()
            .unwrap(),
    );
    assert!(
        warned.contains(&228) && !warned.contains(&679) && warned.contains(&672),
        "{warned:?}"
    );
    let both = Flight::builder(&rocket, &environment, 1.5)
        .drag_table(table)
        .normal_force_table(normal_table.clone());
    let warned = numbers(&both.fly().unwrap());
    assert!(
        !warned.contains(&228) && !warned.contains(&679) && warned.contains(&672),
        "{warned:?}"
    );
    // The builder's table is the one [`Simulation::with_normal_force_table`] flies.
    let by_hand = builder_simulation_with(&rocket, &environment, &normal_table);
    let built = Flight::builder(&rocket, &environment, 1.5)
        .normal_force_table(normal_table)
        .simulation()
        .unwrap();
    assert_eq!(
        built.aero().normal_force_table(),
        by_hand.aero().normal_force_table()
    );
}

/// The simulation a plain builder of `rocket` makes, from a 1.5 m rail, with `table` set on it.
fn builder_simulation_with(
    rocket: &Rocket,
    environment: &Environment,
    table: &hpr_aero::NormalForceTable,
) -> Simulation {
    Flight::builder(rocket, environment, 1.5)
        .simulation()
        .unwrap()
        .with_normal_force_table(table.clone())
        .unwrap()
}

/// A flight past its body's join warns of the conical flare the shock-expansion method marches
/// (#680) and of its blunt nose tip and boattail (#681), naming each part (M10.2b22). The same
/// rocket below its join, or on a normal-force table of its own, meets neither; the table's
/// flight meets #672 instead.
#[test]
fn a_supersonic_flight_warns_of_its_flare_its_boattail_and_its_blunt_tip() {
    let environment = environment();
    let parts = |flight: &Flight, number: u32| -> Option<Vec<String>> {
        flight
            .issue_warnings()
            .iter()
            .find(|warning| warning.number() == number)
            .map(|warning| warning.parts.clone())
    };
    // The I377 the test rockets carry, or a J570, which takes them past Mach 1.9.
    let on = |rocket: &Rocket, fast: bool| {
        let mut rocket = rocket.clone();
        if fast {
            let motor = Motor::from_catalog("J570W").unwrap();
            rocket.set_motor(motor.with_delay_s(12.0).unwrap()).unwrap();
        }
        rocket
    };
    let ids = |rocket: &Rocket| -> Vec<String> {
        let components = &rocket.design().stages[0].components;
        components
            .iter()
            .map(|component| component.id.clone())
            .collect()
    };
    let haack = NoseShape::Haack { parameter: 0.0 };
    let rounded = FinCrossSection::Rounded;
    let mut flared = fit::shaped(haack, 0.25, rounded, fit::Tail::Plain);
    flared
        .add_transition(Transition::conical(
            0.05,
            0.065,
            0.0015,
            material("abs").unwrap(),
        ))
        .unwrap();
    let [nose, _, flare] = &ids(&flared)[..] else {
        panic!("{:?}", ids(&flared))
    };
    let join_start = |rocket: &Rocket| {
        let launch = Flight::builder(rocket, &environment, 1.8);
        let simulation = launch.simulation().unwrap();
        simulation.aero().supersonic_body().unwrap().join_start_mach
    };
    let start = join_start(&flared);
    let fast = Flight::builder(&on(&flared, true), &environment, 1.8)
        .fly()
        .unwrap();
    assert!(fast.max_mach().unwrap() > start, "{:?}", fast.max_mach());
    assert_eq!(parts(&fast, 680), Some(vec![flare.clone()]));
    assert_eq!(parts(&fast, 681), Some(vec![nose.clone()]));
    assert_eq!(parts(&fast, 672), None);
    let slow = Flight::builder(&flared, &environment, 1.8).fly().unwrap();
    let top = slow.max_mach().unwrap();
    assert!(top > 1.2 && top < start, "{top} against {start}");
    assert_eq!(parts(&slow, 680), None);
    assert_eq!(parts(&slow, 681), None);
    let boattailed = fit::shaped(haack, 0.25, rounded, fit::Tail::SteepBoattail);
    let [nose, _, boattail] = &ids(&boattailed)[..] else {
        panic!("{:?}", ids(&boattailed))
    };
    let fast = Flight::builder(&on(&boattailed, true), &environment, 1.8)
        .fly()
        .unwrap();
    assert!(fast.max_mach().unwrap() > join_start(&boattailed));
    assert_eq!(parts(&fast, 680), None);
    assert_eq!(
        parts(&fast, 681),
        Some(vec![nose.clone(), boattail.clone()])
    );
    // On a table of its own, the flared rocket's buildup at Mach 0.3 held flat, it meets #672.
    let normal = Flight::builder(&flared, &environment, 1.8)
        .simulation()
        .unwrap()
        .aero()
        .normal_force(&hpr_aero::Flow::axial(0.3))
        .unwrap();
    let flat = |value: f64| {
        hpr_core::interp::Table1D::new(
            vec![0.0, 3.0],
            vec![value, value],
            hpr_core::interp::Interpolation::Linear,
            hpr_core::interp::Extrapolation::Clamp,
        )
        .unwrap()
    };
    let table = hpr_aero::NormalForceTable::new(vec![hpr_aero::NormalForceColumn::new(
        0.0,
        flat(normal.slope_per_rad),
        flat(normal.cp_station_m.unwrap()),
    )])
    .unwrap();
    let tabled = Flight::builder(&on(&flared, true), &environment, 1.8)
        .normal_force_table(table)
        .fly()
        .unwrap();
    assert!(
        tabled.max_mach().unwrap() > start,
        "{:?}",
        tabled.max_mach()
    );
    assert_eq!(parts(&tabled, 680), None);
    assert_eq!(parts(&tabled, 681), None);
    assert_eq!(parts(&tabled, 672), Some(Vec::new()));
}

/// #2127 through a flight: a conical flare with a boattail or a second flare behind it takes the
/// whole body off the shock-expansion method, and past Mach 1.2 the warning names that flare, not
/// the part behind it, in place of #2169's, which names no part. Below Mach 1.2 it meets neither;
/// with a tube behind the flare the method flies the body, and it meets neither either.
#[test]
fn a_flare_ahead_of_a_boattail_or_a_second_flare_is_named_on_a_fast_flight() {
    let environment = environment();
    let parts = |flight: &Flight, number: u32| -> Option<Vec<String>> {
        flight
            .issue_warnings()
            .iter()
            .find(|warning| warning.number() == number)
            .map(|warning| warning.parts.clone())
    };
    let cone = |aft_diameter_m: f64| {
        Transition::conical(0.05, aft_diameter_m, 0.0015, material("abs").unwrap())
    };
    let build = |behind_m: Option<f64>| {
        let haack = NoseShape::Haack { parameter: 0.0 };
        let mut rocket = fit::shaped(haack, 0.25, FinCrossSection::Rounded, fit::Tail::Plain);
        rocket.add_transition(cone(0.065)).unwrap();
        if let Some(aft_diameter_m) = behind_m {
            rocket.add_transition(cone(aft_diameter_m)).unwrap();
        }
        rocket
    };
    let fly = |rocket: &Rocket| Flight::builder(rocket, &environment, 1.8).fly().unwrap();
    for behind_m in [0.060, 0.070] {
        let mut rocket = build(Some(behind_m));
        let flare = rocket.design().stages[0].components[2].id.clone();
        let fast = fly(&rocket);
        let top = fast.max_mach().unwrap();
        assert!(top > hpr_sim::issues::SUPERSONIC_SWITCH_MACH, "{top}");
        assert_eq!(parts(&fast, 2127), Some(vec![flare]), "{behind_m} m");
        assert_eq!(parts(&fast, 2169), None, "{behind_m} m");
        let message = warning(&fast, 2127).message();
        assert!(
            message.contains("the flight margin may read high"),
            "{message}"
        );
        rocket
            .set_motor(Motor::from_catalog("H54").unwrap())
            .unwrap();
        let slow = fly(&rocket);
        let top = slow.max_mach().unwrap();
        assert!(top < hpr_sim::issues::SUPERSONIC_SWITCH_MACH, "{top}");
        assert_eq!(parts(&slow, 2127), None, "{behind_m} m");
        assert_eq!(parts(&slow, 2169), None, "{behind_m} m");
    }
    let alone = fly(&build(None));
    assert!(alone.max_mach().unwrap() > hpr_sim::issues::SUPERSONIC_SWITCH_MACH);
    assert_eq!(parts(&alone, 2127), None);
    assert_eq!(parts(&alone, 2169), None);
}

/// #1020 through a flight (M10.2b22): a rocket's fins standing a centimeter past its tube's end,
/// or canards ahead of its center of pressure, meet it, named; the same rocket with its fins
/// flush with the end, on a motor that takes it to Mach 1.12, its center of pressure ahead of their
/// root chord at every speed it reaches, doesn't. On one that takes it past Mach 1.2 it does: the
/// center of pressure passes the fins' leading edge. On a normal-force table of its own it meets #672 in its place.
#[test]
fn a_flight_warns_of_its_fins_carryover() {
    let environment = environment();
    let parts = |flight: &Flight, number: u32| -> Option<Vec<String>> {
        flight
            .issue_warnings()
            .iter()
            .find(|warning| warning.number() == number)
            .map(|warning| warning.parts.clone())
    };
    let wood = || material("birch_plywood").unwrap();
    let build = |fins_at: Option<Position>, canards: bool| -> Rocket {
        let mut rocket = Rocket::new("A 54 mm test rocket", 0.0563).unwrap();
        rocket
            .add_nose(
                Nose::hollow(
                    NoseShape::Ogive { radius_ratio: 1.0 },
                    0.25,
                    0.0015,
                    material("abs").unwrap(),
                )
                .with_capped_shoulder(0.06, 0.0015),
            )
            .unwrap()
            .add_tube(Tube::new(0.8, 0.00115, material("kraft_phenolic").unwrap()))
            .unwrap()
            .add_motor_tube(MotorTube::new(
                0.3,
                0.038,
                0.001,
                material("kraft_phenolic").unwrap(),
            ))
            .unwrap();
        let mut fins = Fins::new(3, trapezoid([0.12, 0.05, 0.09, 0.07]), 0.003175, wood());
        if let Some(position) = fins_at {
            fins = fins.at(position);
        }
        rocket.add_fins(fins).unwrap();
        if canards {
            let small = Fins::new(3, trapezoid([0.05, 0.03, 0.04, 0.02]), 0.003175, wood());
            rocket
                .add_fins(small.at(Position::Top { aft_offset_m: 0.05 }))
                .unwrap();
        }
        let motor = Motor::from_catalog("I377CT").unwrap();
        rocket.set_motor(motor.with_delay_s(12.0).unwrap()).unwrap();
        rocket
    };
    let fin_ids = |rocket: &Rocket| -> Vec<String> {
        fn walk(components: &[Component], ids: &mut Vec<String>) {
            for component in components {
                if matches!(component.part, Part::FinSet(_)) {
                    ids.push(component.id.clone());
                }
                walk(&component.children, ids);
            }
        }
        let mut ids = Vec::new();
        walk(&rocket.design().stages[0].components, &mut ids);
        ids
    };
    let fly = |rocket: &Rocket| Flight::builder(rocket, &environment, 1.8).fly().unwrap();
    let flush = build(None, false);
    let mut slower = flush.clone();
    let smaller = Motor::from_catalog("I211").unwrap();
    slower
        .set_motor(smaller.with_delay_s(12.0).unwrap())
        .unwrap();
    let slower = fly(&slower);
    let top = slower.max_mach().unwrap();
    assert!((1.1..1.14).contains(&top), "{top}");
    assert_eq!(parts(&slower, 1020), None);
    let faster = fly(&flush);
    assert!(faster.max_mach().unwrap() > 1.2, "{:?}", faster.max_mach());
    assert_eq!(parts(&faster, 1020), Some(fin_ids(&flush)));
    let overhung = build(Some(Position::Bottom { aft_offset_m: 0.01 }), false);
    assert_eq!(parts(&fly(&overhung), 1020), Some(fin_ids(&overhung)));
    let canarded = build(None, true);
    let [_, canards] = &fin_ids(&canarded)[..] else {
        panic!("{:?}", fin_ids(&canarded))
    };
    assert_eq!(parts(&fly(&canarded), 1020), Some(vec![canards.clone()]));
    // On a table of its own, the overhung rocket's buildup at Mach 0.3 held flat.
    let normal = Flight::builder(&overhung, &environment, 1.8)
        .simulation()
        .unwrap()
        .aero()
        .normal_force(&hpr_aero::Flow::axial(0.3))
        .unwrap();
    let flat = |value: f64| {
        hpr_core::interp::Table1D::new(
            vec![0.0, 3.0],
            vec![value, value],
            hpr_core::interp::Interpolation::Linear,
            hpr_core::interp::Extrapolation::Clamp,
        )
        .unwrap()
    };
    let table = hpr_aero::NormalForceTable::new(vec![hpr_aero::NormalForceColumn::new(
        0.0,
        flat(normal.slope_per_rad),
        flat(normal.cp_station_m.unwrap()),
    )])
    .unwrap();
    let tabled = Flight::builder(&overhung, &environment, 1.8)
        .normal_force_table(table)
        .fly()
        .unwrap();
    assert_eq!(parts(&tabled, 1020), None);
    assert_eq!(parts(&tabled, 672), Some(Vec::new()));
}

/// #1020 reads each vehicle's center of pressure from Mach 0 to its own top speed: the short
/// conical tip's center of pressure reaches its fins' leading edge between Mach 1.0 and 1.15. The
/// test finds where. A vehicle top just short of that meets none; one just past it, off the 0.05
/// grid, meets it, and so do 1.25 and 1.5. A flight's top doesn't stand in for the vehicle's.
#[test]
fn the_carryover_warning_reads_each_vehicles_own_speed() {
    let environment = environment();
    let rocket = fit::shaped(
        NoseShape::Conical {},
        0.045,
        FinCrossSection::Rounded,
        fit::Tail::Plain,
    );
    let launch = Flight::builder(&rocket, &environment, 1.8);
    let simulation = launch.simulation().unwrap();
    let layout = &simulation.assembly().layout;
    let aero = simulation.aero();
    let [fins] = aero.fin_sets() else {
        panic!("one fin set")
    };
    // Read where the rule reads it: the center of pressure against the fins' leading edge, which
    // lies ahead of their own center of pressure.
    let lead_m = fins.fore_station_m;
    let cp_m = |mach: f64| {
        aero.normal_force(&hpr_aero::Flow::new(mach, 0.0, 0.0))
            .unwrap()
            .cp_station_m
            .unwrap()
    };
    // The crossing, by halving. Every speed of the rule's grid below it is short of the edge too.
    let (mut below, mut past) = (1.0_f64, 1.15_f64);
    for mach in [0.0, 0.25, 0.5, 0.75, 0.9, below] {
        assert!(cp_m(mach) < lead_m, "{mach}: {} m", cp_m(mach));
        assert!(fins.cp_station_m(mach).unwrap() > lead_m, "{mach}");
    }
    assert!(cp_m(past) > lead_m, "{past}: {} m", cp_m(past));
    while past - below > 1e-9 {
        let middle = 0.5 * (below + past);
        if cp_m(middle) > lead_m {
            past = middle;
        } else {
            below = middle;
        }
    }
    let (short, over) = (below - 1e-4, past + 1e-4);
    // No speed of the 0.05 grid lies between the two, so only the top itself can tell them apart.
    assert_eq!((short / 0.05).floor(), (over / 0.05).floor());
    let peak = |mach: f64| {
        Some(hpr_sim::metrics::Peak {
            value: mach,
            time_s: 2.5,
            height_above_ground_m: 300.0,
        })
    };
    let warned = |vehicle: f64, flight: f64| -> Vec<(u32, Vec<String>)> {
        hpr_sim::issues::fin_carryover_issue_warnings(
            &[(layout, aero, peak(vehicle))],
            peak(flight),
        )
        .iter()
        .map(|warning| (warning.number(), warning.parts.clone()))
        .collect()
    };
    let named = vec![(1020, vec![fins.id.clone()])];
    assert!(warned(short, short).is_empty(), "{short}");
    assert_eq!(warned(over, over), named, "{over}");
    assert_eq!(warned(1.25, 1.25), named);
    assert_eq!(warned(1.5, 1.5), named);
    assert!(warned(short, 2.0).is_empty());
}

/// A staged flight warns of #179, its booster flying on as a point with only its tumble's drag
/// (M10.1d5, ADR-200); the booster's tumble opens at the split, so it meets no #354. Parted at
/// apogee, with nothing left to burn, it warns the same on a drag table of its own, which a
/// powered separation refuses; with the sustainer's canopy fired at apogee but open 1 s later, it
/// meets #354 too. The same rocket flown whole meets neither.
#[test]
fn a_staged_flight_warns_of_its_boosters_drag() {
    let file = hpr_io::ork::read(two_stage_ork().as_bytes()).unwrap().value;
    let design = hpr_io::ork::design(&file).value;
    let configuration = &design.motors.configurations[0];
    let assembly = design.rocket.assemble(&configuration.id).unwrap();
    let separations = crate::ork::separations(configuration.staging.as_ref(), &assembly).unwrap();
    let devices =
        crate::ork::tumbling(Vec::new(), &design.rocket, &assembly, &separations).unwrap();
    let mut rocket = Rocket::from_design(design.rocket.clone(), &configuration.id).unwrap();
    for device in devices {
        rocket.add_parachute(device);
    }
    let environment = environment();
    let separated = |number: u32, flight: &Flight| {
        flight
            .issue_warnings()
            .iter()
            .any(|warning| warning.number() == number)
    };
    let flight = Flight::builder(&rocket, &environment, 1.5)
        .separations(separations.clone())
        .fly()
        .unwrap();
    assert!(!flight.result().bodies.is_empty());
    assert!(separated(179, &flight));
    assert!(!separated(354, &flight));
    let message = flight
        .issue_warnings()
        .iter()
        .find(|warning| warning.number() == 179)
        .unwrap()
        .message();
    assert!(
        message.starts_with("issue #179: a booster dropped"),
        "{message}"
    );
    assert!(message.contains("drift likely read short"), "{message}");
    let at_apogee: Vec<_> = separations
        .iter()
        .map(|separation| hpr_sim::Separation {
            trigger: Trigger::Apogee,
            ..*separation
        })
        .collect();
    let mut parted = Rocket::from_design(design.rocket.clone(), &configuration.id).unwrap();
    for device in crate::ork::tumbling(Vec::new(), &design.rocket, &assembly, &at_apogee).unwrap() {
        parted.add_parachute(device);
    }
    let table = hpr_aero::DragTable::from_csv("0,0.5\n1,0.5\n", None).unwrap();
    let own = Flight::builder(&parted, &environment, 1.5)
        .separations(at_apogee.clone())
        .drag_table(table)
        .fly()
        .unwrap();
    assert_eq!(own.result().termination, hpr_sim::Termination::Separated);
    assert!(separated(179, &own));
    assert!(!separated(354, &own));
    // The sustainer's own canopy, fired at apogee but open 1 s later, in place of its tumble: it
    // falls with nothing open for that second, so #354 too.
    let mut lagging = Rocket::from_design(design.rocket.clone(), &configuration.id).unwrap();
    for device in crate::ork::tumbling(Vec::new(), &design.rocket, &assembly, &at_apogee).unwrap() {
        if device.body != 0 {
            lagging.add_parachute(device);
        }
    }
    lagging.add_parachute(
        Device::new(
            "sustainer canopy",
            DeviceDrag::canopy(CanopyType::FlatCircular, 0.6),
            Trigger::Apogee,
        )
        .with_lag_s(1.0),
    );
    let falling = Flight::builder(&lagging, &environment, 1.5)
        .separations(at_apogee.clone())
        .fly()
        .unwrap();
    assert!(separated(179, &falling) && separated(354, &falling));
    let message = falling
        .issue_warnings()
        .iter()
        .find(|warning| warning.number() == 354)
        .unwrap()
        .message();
    assert!(
        message.starts_with("issue #354: a separated part"),
        "{message}"
    );
    assert!(
        message.contains("its drift likely reads short"),
        "{message}"
    );
    let bare = Rocket::from_design(design.rocket.clone(), &configuration.id).unwrap();
    let whole = Flight::builder(&bare, &environment, 1.5).fly().unwrap();
    assert!(whole.result().bodies.is_empty());
    assert!(!separated(179, &whole) && !separated(354, &whole));
}

/// The whole count, on a run whose nominal flight tops out just under a speed some of its
/// flights pass: each issue's flights are the ones whose own [`Flight`], flown again from that
/// sample's inputs, warns of it, and the run is [`MonteCarlo::run`]'s.
#[test]
fn a_runs_counts_are_its_flights_own_warnings() {
    use crate::issue_counts::IssueTally;
    use hpr_analysis::montecarlo::{Dispersion, MonteCarlo};
    use hpr_sim::IssueWarning;
    const FLIGHTS: u64 = 16;
    let (rocket, environment) = (built(), environment());
    let builder = Flight::builder(&rocket, &environment, 1.5);
    let nominal = builder.fly().unwrap();
    let dispersion = Dispersion {
        impulse_sd_fraction: 0.1,
        ..Dispersion::default()
    };
    let monte_carlo = MonteCarlo::new(builder.inputs().unwrap(), dispersion).unwrap();
    let tally = IssueTally::default();
    let run = tally.run(&monte_carlo, 1, FLIGHTS);
    assert_eq!(run, monte_carlo.run(1, FLIGHTS));
    let counts = tally.counts(nominal.issue_warnings(), &run);

    let own: Vec<Vec<IssueWarning>> = run
        .samples
        .iter()
        .map(|sample| {
            let inputs = monte_carlo.inputs(&sample.draw).unwrap();
            let flight = Flight::flown(
                inputs.simulation().unwrap(),
                &inputs.environment,
                false,
                &mut (),
            )
            .unwrap();
            flight.issue_warnings().to_vec()
        })
        .collect();
    let meets = |warnings: &[IssueWarning], issue| warnings.iter().any(|w| w.issue == issue);
    for count in &counts {
        let issue = count.warning.issue;
        assert_eq!(
            count.flights,
            own.iter().filter(|warnings| meets(warnings, issue)).count(),
            "{issue:?}"
        );
        assert_eq!(
            count.nominal,
            meets(nominal.issue_warnings(), issue),
            "{issue:?}"
        );
        let first = own.iter().position(|warnings| meets(warnings, issue));
        // Cast: an index below 16.
        assert_eq!(count.first_flight, first.map(|at| at as u64), "{issue:?}");
    }
    for warning in own.iter().flatten() {
        assert!(
            counts
                .iter()
                .any(|count| count.warning.issue == warning.issue),
            "{:?} isn't counted",
            warning.issue
        );
    }
    // The case the count is for: an issue some flights meet and the nominal one doesn't.
    let some: Vec<_> = counts.iter().filter(|count| !count.nominal).collect();
    assert!(!some.is_empty(), "{:?}", nominal.summary().max_mach);
    for count in some {
        let flights = 1..FLIGHTS as usize;
        assert!(flights.contains(&count.flights), "{count:?}");
    }

    #[cfg(feature = "parallel")]
    {
        let tally = IssueTally::default();
        assert_eq!(tally.run_parallel(&monte_carlo, 1, FLIGHTS), run);
        assert_eq!(tally.counts(nominal.issue_warnings(), &run), counts);
    }
}

/// #1264's streamer is counted on the flights whose streamer opened, apart from its motor's curve,
/// which every flight flies: a small streamer timed just past the nominal landing opens on the
/// scattered flights still under their parachute then, and stays packed on the rest, the nominal
/// one among them.
#[test]
fn a_streamer_past_its_fit_is_counted_where_it_opens() {
    use crate::issue_counts::IssueTally;
    use hpr_analysis::montecarlo::{Dispersion, MonteCarlo};
    use hpr_sim::issues::KnownIssue;
    const FLIGHTS: u64 = 16;
    let environment = environment();
    let landing_s = |summary: &hpr_sim::FlightSummary| summary.landing.unwrap().time_s;
    let time_s = {
        let flight = Flight::builder(&built(), &environment, 1.5).fly().unwrap();
        1.005 * landing_s(flight.summary())
    };
    let mut rocket = built();
    // 5 cm by 1 m, inside the planforms of Carruthers and Filippone's fit, but falling under a
    // parachute at less than the 6 m/s its speeds start from.
    rocket.add_parachute(Device::new(
        "streamer",
        DeviceDrag::streamer(1.0, 0.05, 0.04),
        Trigger::Time { time_s },
    ));
    let builder = Flight::builder(&rocket, &environment, 1.5);
    let nominal = builder.fly().unwrap();
    let dispersion = Dispersion {
        impulse_sd_fraction: 0.05,
        ..Dispersion::default()
    };
    let monte_carlo = MonteCarlo::new(builder.inputs().unwrap(), dispersion).unwrap();
    let tally = IssueTally::default();
    let run = tally.run(&monte_carlo, 1, FLIGHTS);
    let aloft: Vec<u64> = (0..)
        .zip(&run.samples)
        .filter(|(_, sample)| landing_s(sample.summary().unwrap()) > time_s)
        .map(|(index, _)| index)
        .collect();
    assert!(!aloft.is_empty() && aloft.len() < 16, "{aloft:?}");
    let counts = tally.counts(nominal.issue_warnings(), &run);
    let past_a_fit: Vec<_> = counts
        .iter()
        .filter(|count| count.warning.issue == KnownIssue::PastItsFit)
        .collect();
    let [motor, streamer] = &past_a_fit[..] else {
        panic!("{past_a_fit:?}");
    };
    assert!(motor.nominal && !streamer.nominal);
    assert_eq!((motor.flights, motor.first_flight), (16, Some(0)));
    assert_eq!(streamer.flights, aloft.len());
    assert_eq!(streamer.first_flight, Some(aloft[0]));
    assert!(
        streamer
            .warning
            .message()
            .contains("the streamer `streamer` flies")
    );
}

/// A staged flight's separations reach a Monte Carlo run (M4.6a): with nothing dispersed, every
/// sample is the builder's own flight, bit for bit, the stack coming apart; dispersed, every
/// sample flies, and the tumbles hpr adds for the parts are not deployed, so no lag is drawn for
/// them.
#[test]
fn a_staged_flight_is_dispersed_with_its_separation() {
    use hpr_analysis::montecarlo::{Dispersion, FailedAt, MonteCarlo, Outcome};
    let file = hpr_io::ork::read(two_stage_ork().as_bytes()).unwrap().value;
    let design = hpr_io::ork::design(&file).value;
    let configuration = &design.motors.configurations[0];
    let assembly = design.rocket.assemble(&configuration.id).unwrap();
    let separations = crate::ork::separations(configuration.staging.as_ref(), &assembly).unwrap();
    assert_eq!(separations.len(), 1);
    let devices =
        crate::ork::tumbling(Vec::new(), &design.rocket, &assembly, &separations).unwrap();
    assert!(
        devices
            .iter()
            .all(|device| matches!(device.drag, DeviceDrag::Tumble { .. }))
    );
    let mut rocket = Rocket::from_design(design.rocket.clone(), &configuration.id).unwrap();
    for device in devices {
        rocket.add_parachute(device);
    }
    let environment = environment();
    let builder = Flight::builder(&rocket, &environment, 1.5).separations(separations.clone());
    let flight = builder.fly().unwrap();
    assert_eq!(flight.result().termination, hpr_sim::Termination::GroundHit);
    assert!(!flight.result().bodies.is_empty());

    let inputs = builder.inputs().unwrap();
    assert_eq!(inputs.separations, separations);
    let nominal = MonteCarlo::new(inputs.clone(), Dispersion::default()).unwrap();
    for index in 0..3 {
        let sample = nominal.sample(7, index);
        let summary = sample.summary().unwrap();
        assert_eq!(summary, flight.summary(), "sample {index}");
        let (flown, built) = (summary.landing.unwrap(), flight.summary().landing.unwrap());
        assert_eq!(flown.east_m.to_bits(), built.east_m.to_bits());
        assert_eq!(flown.north_m.to_bits(), built.north_m.to_bits());
        assert_eq!(summary.body_landings.len(), 1);
    }

    let dispersion = Dispersion {
        dry_mass_sd_fraction: 0.02,
        impulse_sd_fraction: 0.03,
        burn_time_sd_fraction: 0.02,
        rail_elevation_sd_rad: 1.0_f64.to_radians(),
        deployment_lag_sd_s: 0.5,
        ..Dispersion::default()
    };
    let run = MonteCarlo::new(inputs, dispersion).unwrap().run(7, 8);
    assert_eq!(run.failed().count(), 0);
    let apogees: Vec<f64> = run
        .samples
        .iter()
        .map(|sample| {
            sample
                .summary()
                .unwrap()
                .apogee
                .unwrap()
                .height_above_ground_m
        })
        .collect();
    assert!(
        apogees.iter().skip(1).all(|apogee| *apogee != apogees[0]),
        "{apogees:?}"
    );
    for sample in &run.samples {
        assert_eq!(sample.draw.deployment_lag_offset_s, [0.0, 0.0]);
        assert_eq!(sample.summary().unwrap().body_landings.len(), 1);
    }

    // A split timed in seconds isn't dispersed: at the nominal burnout plus 0.01 s, a booster
    // whose drawn burn is longer still burns there, and its flight fails by name and is counted;
    // the split at the burnout, above, follows the drawn burn and never does.
    let split_s = flight
        .result()
        .event(hpr_sim::EventKind::Separation)
        .unwrap()
        .sample
        .time_s;
    let timed = vec![hpr_sim::Separation {
        trigger: hpr_sim::Trigger::Time {
            time_s: split_s + 0.01,
        },
        ..separations[0]
    }];
    let builder = Flight::builder(&rocket, &environment, 1.5).separations(timed);
    builder.fly().unwrap();
    let dispersion = Dispersion {
        burn_time_sd_fraction: 0.05,
        ..Dispersion::default()
    };
    let run = MonteCarlo::new(builder.inputs().unwrap(), dispersion)
        .unwrap()
        .run(7, 16);
    let failed = run.failed().count();
    assert!(0 < failed && failed < 16, "{failed} of 16 failed");
    let booster = assembly
        .motors
        .iter()
        .position(|placed| placed.stage > separations[0].after_stage)
        .unwrap();
    for sample in &run.samples {
        let scale = sample.draw.burn_time_scale[booster];
        match &sample.outcome {
            Outcome::Failed { at, reason } => {
                assert_eq!(*at, FailedAt::Flight);
                assert!(
                    reason.contains("the aft body's motors must have burned out"),
                    "{reason}"
                );
                assert!(
                    scale > 1.0 + 0.01 / split_s,
                    "sample {}: {scale}",
                    sample.index
                );
            }
            Outcome::Flown { .. } => assert!(
                scale < 1.0 + 0.01 / split_s,
                "sample {}: {scale}",
                sample.index
            ),
        }
    }
}

/// A flight from the pad burns its motor, so the base rule's warning (#913) names the case taken
/// off the base under power (#633) and the powered flights that measured a base thrust (#667);
/// the top Mach number's (#1019) comes last, on hpr's drag and on a drag of the flight's own.
#[test]
fn a_flight_that_burns_its_motor_names_the_power_on_base_in_913() {
    let environment = environment();
    let rocket = built();
    let launch = Flight::builder(&rocket, &environment, 1.8);
    let flight = launch.fly().unwrap();
    assert!(
        flight
            .result()
            .events
            .iter()
            .any(|event| event.kind == EventKind::Liftoff)
    );
    let base = flight
        .issue_warnings()
        .iter()
        .find(|warning| warning.number() == 913)
        .unwrap();
    assert_eq!(base.detail, Some(hpr_sim::issues::IssueDetail::MotorBurned));
    let message = base.message();
    assert!(
        message.contains("(#633)") && message.contains("(#667)"),
        "{message}"
    );
    for flown in [flight, launch.clone().drag_model(HprsOwn).fly().unwrap()] {
        let last = flown.issue_warnings().last().unwrap();
        assert_eq!(last.number(), 1019);
    }
}

/// A run that stops before liftoff has no top Mach number, which counts from liftoff on, so it
/// meets no base rule warning (#913) at all. A flight hpr flies starts on the pad, so every #913
/// warning it gives follows a liftoff and names the power-on base (#633, #667): the detail's
/// false side shows only through `base_rule_issue_warnings`, whose test pins it.
#[test]
fn a_run_that_stops_before_liftoff_meets_no_913_so_hprs_913_always_names_the_power_on_base() {
    let environment = environment();
    let rocket = built();
    let settings = FlightSettings {
        max_time_s: 1e-4,
        ..FlightSettings::default()
    };
    let flight = Flight::builder(&rocket, &environment, 1.8)
        .settings(settings)
        .fly()
        .unwrap();
    assert!(!flight.result().events.iter().any(|event| matches!(
        event.kind,
        EventKind::Liftoff | EventKind::Ignition(_) | EventKind::Burnout
    )));
    assert_eq!(flight.summary().max_mach, None);
    assert!(
        !flight
            .issue_warnings()
            .iter()
            .any(|warning| warning.number() == 913)
    );
}

/// The shape's stability warnings are hpr's normal force's, not its drag's (ADR-189): a second
/// fin set at the first one's station meets #325 on hpr's drag and on a drag of the flight's own
/// alike, where the drag warnings go.
#[test]
fn a_drag_of_the_flights_own_keeps_the_shapes_stability_warnings() {
    let mut rocket = built();
    rocket
        .add_fins(
            Fins::new(
                3,
                trapezoid([0.1, 0.04, 0.045, 0.05]),
                0.003175,
                material("birch_plywood").unwrap(),
            )
            .with_cross_section(FinCrossSection::Rounded),
        )
        .unwrap();
    let environment = environment();
    let launch = Flight::builder(&rocket, &environment, 1.8);
    let numbers = |flight: &Flight| -> Vec<u32> {
        flight
            .issue_warnings()
            .iter()
            .map(hpr_sim::issues::IssueWarning::number)
            .collect()
    };
    // hpr's drag adds the fins' #858 and #69, #18 (fully turbulent friction) and #913 (the base
    // rule); a drag of the flight's own drops them, and keeps #1019, the top Mach number's, the
    // parachute's #741, #756 and #1038 and the motor's #1264, which are no part of the drag's
    // buildup, #1201, as the rocket has no rail button or launch lug, and #1521, as the Earth
    // turns in its flight. So are #1813, as its motor's delay fires the parachute, #2134, as it
    // leaves the rail, and #2137, the pitch damping past Mach 0.4.
    assert_eq!(
        numbers(&launch.fly().unwrap()),
        [
            858, 69, 18, 913, 1813, 741, 756, 1038, 1264, 325, 172, 1201, 2134, 2137, 1521, 1019
        ]
    );
    assert_eq!(
        numbers(&launch.clone().drag_model(HprsOwn).fly().unwrap()),
        [
            1813, 741, 756, 1038, 1264, 325, 172, 1201, 2134, 2137, 1521, 1019
        ]
    );
    let table = hpr_aero::DragTable::from_csv("0,0.5\n1,0.5\n", None).unwrap();
    assert_eq!(
        numbers(&launch.clone().drag_table(table).fly().unwrap()),
        [
            1813, 741, 756, 1038, 1264, 325, 172, 1201, 2134, 2137, 1521, 1019
        ]
    );
    // The rocket as built, one fin set: its #858 and #69, #18, #913, #741, #756, #1264, #172,
    // #1201 and #1019.
    assert_eq!(
        numbers(&Flight::builder(&built(), &environment, 1.8).fly().unwrap()),
        [
            858, 69, 18, 913, 1813, 741, 756, 1038, 1264, 172, 1201, 2134, 2137, 1521, 1019
        ]
    );
}

/// The synthetic 54 mm validation design, on its own I175 or, with `motor`, a catalog motor in
/// its place; without its rail buttons, the only part off its axis, when `buttonless`.
fn synthetic(motor: Option<&str>, buttonless: bool) -> Rocket {
    let mut design: hpr_design::Rocket = serde_json::from_str(include_str!(
        "../../../validation/designs/synthetic-54mm-three-fin.json"
    ))
    .unwrap();
    if let Some(name) = motor {
        let motor = Motor::from_catalog(name).unwrap();
        let mounted = &mut design.configurations[0].motors[0];
        mounted.designation = motor.designation().to_owned();
        mounted.diameter_m = motor.diameter_m();
        mounted.length_m = motor.length_m();
        mounted.motor = motor.solid_motor().clone();
    }
    if buttonless {
        design.stages[0].components[1]
            .children
            .retain(|child| !matches!(child.part, Part::RailButton(_)));
    }
    let id = design.configurations[0].id.clone();
    Rocket::from_design(design, &id).unwrap()
}

/// M1.14b15 (ADR-363, decision 1): a flight of a design with two rail guides tips off unless
/// told not to, and one with none flies the same both ways.
#[test]
fn a_flight_tips_off_the_rail_by_default_and_the_builder_turns_it_off() {
    let environment = Environment::new(32.99, -106.97, 1400.0).unwrap();
    let rate_at_exit = |rocket: &Rocket, tip_off: Option<bool>| {
        let mut launch = Flight::builder(rocket, &environment, 1.8).inclination_deg(85.0);
        if let Some(tip_off) = tip_off {
            launch = launch.tip_off(tip_off);
        }
        assert_eq!(
            launch.simulation().unwrap().tip_off(),
            tip_off.unwrap_or(true)
        );
        let flight = launch.fly().unwrap();
        let exit = flight
            .result()
            .event(hpr_sim::EventKind::RailExit)
            .unwrap()
            .sample;
        (
            exit.state.body_rate_rad_s.length(),
            flight.apogee_m().unwrap(),
        )
    };
    let buttons = synthetic(None, false);
    let (default_rate, default_apogee) = rate_at_exit(&buttons, None);
    // Leaning 5° off the vertical, gravity turns the rocket about its last guide.
    assert!(default_rate > 1e-3, "{default_rate} rad/s");
    assert_eq!(
        rate_at_exit(&buttons, Some(true)),
        (default_rate, default_apogee)
    );
    let (guided_rate, guided_apogee) = rate_at_exit(&buttons, Some(false));
    assert_eq!(guided_rate, 0.0);
    assert_ne!(guided_apogee, default_apogee);
    // No guides: no last guide to turn about, and the switch moves nothing.
    let bare = synthetic(None, true);
    assert_eq!(rate_at_exit(&bare, None), rate_at_exit(&bare, Some(false)));
}

/// The figures a flight gives by name are its summary's own peaks: the top speed is the climb's
/// highest, past the speed at burnout, whose thrust has already fallen under the drag. The speed
/// with one guide left has no stand-in: with no guides, or held straight off the rail, it is
/// absent, not the rail exit's, which is higher and would pass a minimum the rocket never met.
#[test]
fn a_flights_figures_by_name_are_its_summarys() {
    let environment = Environment::new(32.99, -106.97, 1400.0).unwrap();
    let fly = |rocket: &Rocket, tip_off: bool| {
        Flight::builder(rocket, &environment, 3.0)
            .tip_off(tip_off)
            .fly()
            .unwrap()
    };
    let buttons = synthetic(None, false);
    let flight = fly(&buttons, true);
    let summary = flight.summary();
    let value = |peak: Option<hpr_sim::metrics::Peak>| peak.unwrap().value;
    assert_eq!(flight.max_speed_m_s(), Some(value(summary.max_speed_m_s)));
    assert_eq!(flight.max_mach(), Some(value(summary.max_mach)));
    let burnout = flight.result().event(EventKind::Burnout).unwrap().sample;
    assert!(flight.max_speed_m_s().unwrap() > burnout.cg_velocity_enu_m_s.length());
    let (one_left, exit) = (
        flight.tip_off_speed_m_s().unwrap(),
        flight.rail_exit_speed_m_s().unwrap(),
    );
    assert_eq!(one_left, value(summary.tip_off_speed_m_s));
    assert_eq!(exit, value(summary.rail_exit_speed_m_s));
    assert!(one_left < exit, "{one_left} {exit}");
    let bare = synthetic(None, true);
    for absent in [fly(&buttons, false), fly(&bare, true)] {
        assert_eq!(absent.tip_off_speed_m_s(), None);
        assert!(absent.rail_exit_speed_m_s().is_some());
    }
}

/// Two fins steer a rocket in one plane alone. Set square to the plane the axial flow is read in,
/// they work whole there, and air crossing in their own plane meets neither: the margin given is
/// that plane's, the nose cone's alone. A tangent ogive's center of pressure is 0.466 of its
/// length aft of its tip (Barrowman), 0.117 m on this one, far ahead of the center of gravity.
#[test]
fn two_fins_leave_the_nose_cones_margin() {
    let mut design: hpr_design::Rocket = serde_json::from_str(include_str!(
        "../../../validation/designs/synthetic-54mm-three-fin.json"
    ))
    .unwrap();
    let fins = design.stages[0].components[1]
        .children
        .iter_mut()
        .find_map(|child| match &mut child.part {
            Part::FinSet(fins) => Some(fins),
            _ => None,
        })
        .unwrap();
    fins.count = 2;
    fins.base_angle_rad = std::f64::consts::FRAC_PI_2;
    let id = design.configurations[0].id.clone();
    let rocket = Rocket::from_design(design, &id).unwrap();
    let cg_m = -rocket.mass_properties(0.0).unwrap().cg_m.z;
    let nose_alone = (0.466 * 0.25 - cg_m) / 0.0563;
    assert!(nose_alone < -5.0, "{nose_alone}");
    let margin = rocket.margin(0.0, 0.3).unwrap().margin_cal.unwrap();
    assert!((margin - nose_alone).abs() < 0.02, "{margin} {nose_alone}");
    assert_eq!(rocket.static_margin_cal(0.0, 0.3).unwrap(), Some(margin));
}

fn numbers(flight: &Flight) -> Vec<u32> {
    flight
        .issue_warnings()
        .iter()
        .map(hpr_sim::issues::IssueWarning::number)
        .collect()
}

fn warning(flight: &Flight, number: u32) -> &hpr_sim::issues::IssueWarning {
    flight
        .issue_warnings()
        .iter()
        .find(|warning| warning.number() == number)
        .unwrap_or_else(|| panic!("#{number} in {:?}", numbers(flight)))
}

/// The unknown signs' warnings on flights (M10.1d6, ADR-201): the synthetic design's rail
/// buttons put its center of gravity off the axis (#219), on hpr's drag or a table of its own;
/// without them it meets none. On an I377 it passes Mach 1.2, into the body's supersonic join
/// (#106), which its own I175 never reaches.
#[test]
fn a_flight_warns_of_its_off_axis_mass_and_its_supersonic_damping_stations() {
    let environment = environment();
    let fast = synthetic(Some("I377CT"), false);
    let launch = Flight::builder(&fast, &environment, 1.8);
    let flight = launch.fly().unwrap();
    let top = flight.summary().max_mach.unwrap().value;
    assert!(top > 1.3, "{top}");
    let found = numbers(&flight);
    assert!(found.contains(&219) && found.contains(&106), "{found:?}");
    let station = warning(&flight, 106);
    assert_eq!(station.parts, ["nose", "sustainer-airframe"]);
    let message = station.message();
    assert!(
        message.contains("from Mach 1.20 to 1.50. There, a body part's pitch and yaw damping"),
        "{message}"
    );
    let message = warning(&flight, 219).message();
    assert!(message.contains(" mm off the rocket's axis"), "{message}");
    // A drag table of the flight's own drops hpr's drag warnings, not these.
    let table = hpr_aero::DragTable::from_csv("0,0.5\n1,0.5\n2,0.5\n", None).unwrap();
    let tabled = numbers(&launch.clone().drag_table(table).fly().unwrap());
    assert!(tabled.contains(&219) && tabled.contains(&106), "{tabled:?}");
    assert!(!tabled.contains(&18), "{tabled:?}");
    // On its own I175 it stays below the join; without its buttons it sits on its axis.
    let slow = Flight::builder(&synthetic(None, false), &environment, 1.8)
        .fly()
        .unwrap();
    assert!(slow.summary().max_mach.unwrap().value < 1.2);
    let found = numbers(&slow);
    assert!(found.contains(&219) && !found.contains(&106), "{found:?}");
    let symmetric = Flight::builder(&synthetic(Some("I377CT"), true), &environment, 1.8)
        .fly()
        .unwrap();
    let found = numbers(&symmetric);
    assert!(!found.contains(&219) && found.contains(&106), "{found:?}");
    // Each of these is of kind flight.
    for number in [106, 219] {
        assert_eq!(
            warning(&flight, number).issue.kind(),
            hpr_sim::issues::IssueKind::Flight
        );
    }
}

/// A single pod off the axis warns of #213 on a flight, naming its pod set; two pods evenly
/// spaced don't (M10.1d6, ADR-201).
#[test]
fn a_flight_with_a_single_pod_warns_of_its_left_out_moments() {
    let podded = |count: u32| {
        let mut design = synthetic(None, true).design().clone();
        let airframe = &mut design.stages[0].components[1];
        let mut tube = airframe.clone();
        tube.id = "pod-tube".to_owned();
        tube.children = Vec::new();
        tube.part = Part::BodyTube(BodyTube {
            length_m: 0.2,
            outer_radius_m: 0.01,
            thickness_m: 0.001,
            material: material("kraft_phenolic").unwrap(),
        });
        let mut pods = tube.clone();
        pods.id = "pods".to_owned();
        pods.part = Part::PodSet(hpr_design::PodSet {
            count,
            radial_offset_m: 0.04,
            angle_rad: 0.3,
        });
        pods.position = Some(Position::Top { aft_offset_m: 0.3 });
        pods.children = vec![tube];
        airframe.children.push(pods);
        let id = design.configurations[0].id.clone();
        Rocket::from_design(design, &id).unwrap()
    };
    let environment = environment();
    let single = Flight::builder(&podded(1), &environment, 1.8)
        .fly()
        .unwrap();
    assert_eq!(warning(&single, 213).parts, ["pods"]);
    let pair = Flight::builder(&podded(2), &environment, 1.8)
        .fly()
        .unwrap();
    assert!(!numbers(&pair).contains(&213), "{:?}", numbers(&pair));
}

/// A tabulated wind whose near-calm level turns inside the flight warns of #8; the same table
/// interpolated by components, or turning only above the flight, doesn't (M10.1d6, ADR-201).
#[test]
fn a_flight_through_a_near_calm_turn_warns_of_its_swinging_wind() {
    use hpr_atmos::{LayeredWind, WindInterpolation, WindLevel};
    let rocket = built();
    let fly = |base_m: f64, interpolation| {
        // 1,400 m is the site's height above sea level, where the table starts.
        let levels = vec![
            WindLevel {
                height_msl_m: 1400.0 + base_m,
                speed_m_s: 0.4,
                direction_from_rad: 0.0,
            },
            WindLevel {
                height_msl_m: 1400.0 + base_m + 500.0,
                speed_m_s: 8.0,
                direction_from_rad: 1.5 * std::f64::consts::PI,
            },
        ];
        let wind = LayeredWind::new(levels, interpolation).unwrap();
        Flight::builder(&rocket, &environment().with_wind(wind), 1.8)
            .fly()
            .unwrap()
    };
    let swinging = fly(0.0, WindInterpolation::SpeedDirection);
    let message = warning(&swinging, 8).message();
    assert!(
        message.contains(
            "across a span with a level near calm at one end, between 1400 and 1900 m (4593 \
             and 6234 ft) above sea level. Across it, the wind goes from 0.4 m/s (1 mph) at 0° to \
             8.0 m/s (18 mph)"
        ),
        "{message}"
    );
    assert_eq!(
        warning(&swinging, 8).issue.kind(),
        hpr_sim::issues::IssueKind::Flight
    );
    let components = fly(0.0, WindInterpolation::Components);
    assert!(!numbers(&components).contains(&8));
    let apogee_m = swinging.summary().apogee.unwrap().height_above_ground_m;
    let above = fly(apogee_m + 50.0, WindInterpolation::SpeedDirection);
    assert!(!numbers(&above).contains(&8), "{:?}", numbers(&above));
}

/// The synthetic two-stage design on catalog motors (M10.1d6, ADR-201): `booster` lit at launch,
/// `sustainer` lit 0.2 s after the separation, which comes `coast_s` after the booster burns out;
/// a canopy on the sustainer at apogee, and the booster tumbling from the split.
fn two_stage_flight(booster: &str, sustainer: &str, coast_s: f64) -> Flight {
    let mut design: hpr_design::Rocket = serde_json::from_str(include_str!(
        "../../../validation/designs/synthetic-two-stage-75mm-54mm.json"
    ))
    .unwrap();
    let id = design.configurations[0].id.clone();
    for (mount, name) in [
        ("booster-motor-mount", booster),
        ("sustainer-motor-mount", sustainer),
    ] {
        let motor = Motor::from_catalog(name).unwrap();
        let mounted = design.configurations[0]
            .motors
            .iter_mut()
            .find(|mounted| mounted.mount == mount)
            .unwrap();
        mounted.designation = motor.designation().to_owned();
        mounted.diameter_m = motor.diameter_m();
        mounted.length_m = motor.length_m();
        mounted.motor = motor.solid_motor().clone();
        if mount == "sustainer-motor-mount" {
            mounted.ignition = Ignition::Separation { delay_s: 0.2 };
        }
    }
    let burnout_s = Motor::from_catalog(booster)
        .unwrap()
        .solid_motor()
        .burnout_time_s();
    let tumble = DeviceDrag::tumbling_stages(&design.assemble(&id).unwrap(), (1, 1)).unwrap();
    let mut rocket = Rocket::from_design(design, &id).unwrap();
    rocket.add_parachute(Device::new(
        "sustainer main",
        DeviceDrag::canopy(CanopyType::FlatCircular, 1.2),
        Trigger::Apogee,
    ));
    // A booster's devices act only once it flies, so a time of zero opens it at the split.
    rocket.add_parachute(
        Device::new("booster tumble", tumble, Trigger::Time { time_s: 0.0 }).on_body(1),
    );
    let separation = hpr_sim::Separation::new(
        Trigger::Time {
            time_s: burnout_s + coast_s,
        },
        0,
    );
    Flight::builder(&rocket, &environment(), 1.8)
        .separation(separation)
        .fly()
        .unwrap()
}

/// The synthetic two-stage design as drawn, its sustainer lit by `ignition`, with `fins` on the
/// sustainer or not.
fn two_stage_design(ignition: Ignition, fins: bool) -> (hpr_design::Rocket, String) {
    let mut design: hpr_design::Rocket = serde_json::from_str(include_str!(
        "../../../validation/designs/synthetic-two-stage-75mm-54mm.json"
    ))
    .unwrap();
    let id = design.configurations[0].id.clone();
    let sustainer = design.configurations[0]
        .motors
        .iter_mut()
        .find(|mounted| mounted.mount == "sustainer-motor-mount")
        .unwrap();
    sustainer.ignition = ignition;
    if !fins {
        design.stages[0].components[1]
            .children
            .retain(|child| child.id != "sustainer-fins");
    }
    (design, id)
}

/// M10.2b31 (ADR-442): the flight's path warnings reach the flight `hpr sim`, `hpr fit`,
/// `hpr compare` and Python read, on each side of their conditions. A motor lit after the apogee
/// (#1236): the stack flown whole in calm air, its sustainer lit 0.5 s past the apogee it reaches
/// unlit, warns, and its highest height is the second climb; unlit, it meets none. A sustainer
/// unstable after the split (#670): with its fins taken off it warns; with them, not. A steep
/// angle off the rail (#1538): in a 20 mph crosswind it warns; calm, not.
#[test]
fn the_flights_path_warnings_reach_the_flight() {
    let whole = |ignition: Ignition| {
        let (design, id) = two_stage_design(ignition, true);
        let rocket = Rocket::from_design(design, &id).unwrap();
        Flight::builder(&rocket, &environment(), 1.8).fly().unwrap()
    };
    let unlit = whole(Ignition::Never);
    assert!(!numbers(&unlit).contains(&1236), "{:?}", numbers(&unlit));
    let apogee = unlit.summary().apogee.unwrap();
    let late = whole(Ignition::Time {
        time_s: apogee.time_s + 0.5,
    });
    let message = warning(&late, 1236).message();
    assert!(message.contains("0.5 s after it"), "{message}");
    let top = late.summary().max_height_after_late_ignition_m.unwrap();
    assert!(top.value > apogee.height_above_ground_m, "{top:?}");
    assert!(hpr_sim::issues::highest_height_m(late.result(), late.summary()) >= top.value);

    let split = |fins: bool| {
        let (design, id) = two_stage_design(Ignition::Separation { delay_s: 0.2 }, fins);
        let assembly = design.assemble(&id).unwrap();
        let booster = assembly
            .motors
            .iter()
            .find(|placed| placed.mount == "booster-motor-mount")
            .unwrap();
        let burnout_s = booster.mounted.motor.burnout_time_s();
        let tumble = DeviceDrag::tumbling_stages(&assembly, (1, 1)).unwrap();
        let mut rocket = Rocket::from_design(design, &id).unwrap();
        rocket.add_parachute(Device::new(
            "sustainer main",
            DeviceDrag::canopy(CanopyType::FlatCircular, 1.2),
            Trigger::Apogee,
        ));
        rocket.add_parachute(
            Device::new("booster tumble", tumble, Trigger::Time { time_s: 0.0 }).on_body(1),
        );
        let separation = hpr_sim::Separation::new(
            Trigger::Time {
                time_s: burnout_s + 0.5,
            },
            0,
        );
        Flight::builder(&rocket, &environment(), 1.8)
            .separation(separation)
            .fly()
            .unwrap()
    };
    let finned = split(true);
    assert!(!numbers(&finned).contains(&670), "{:?}", numbers(&finned));
    let finless = split(false);
    assert!(
        warning(&finless, 670)
            .message()
            .contains("after the stages part")
    );

    let (design, id) = two_stage_design(Ignition::Never, true);
    let rocket = Rocket::from_design(design, &id).unwrap();
    let windy =
        environment().with_wind(hpr_atmos::ConstantWind::new(8.94, 90f64.to_radians()).unwrap());
    let blown = Flight::builder(&rocket, &windy, 1.8).fly().unwrap();
    assert!(
        warning(&blown, 1538)
            .message()
            .contains("as a crosswind turns it")
    );
    assert!(!numbers(&unlit).contains(&1538), "{:?}", numbers(&unlit));
}

/// The joins of a flight's #106 warning, by vehicle.
fn joins(flight: &Flight) -> Vec<hpr_sim::issues::SupersonicJoin> {
    match &warning(flight, 106).detail {
        Some(hpr_sim::issues::IssueDetail::SupersonicJoins { joins }) => joins.clone(),
        other => panic!("{other:?}"),
    }
}

/// #106 and #219 on a two-stage flight are each vehicle's (M10.1d6, ADR-201): on a J450DM the
/// stack peaks below its own join, which starts at Mach 1.38, but the sustainer, lit by the
/// separation on an H170M, peaks at Mach 1.33 at 4.36 s, after the 2.61 s split, past its own,
/// which starts at 1.20. The warning quotes the sustainer's span, by name, and the sustainer's
/// center of gravity, farther off the axis than the stack's ever is.
#[test]
fn a_sustainer_past_its_own_join_warns_of_106_with_its_own_span() {
    let flight = two_stage_flight("J450DM", "H170M", 0.3);
    let top = flight.summary().max_mach.unwrap();
    assert!((top.value - 1.3295).abs() < 5e-4, "{top:?}");
    assert!((top.time_s - 4.36).abs() < 0.01, "{top:?}");
    let split_s = flight
        .result()
        .event(EventKind::Separation)
        .unwrap()
        .sample
        .time_s;
    assert!((split_s - 2.611).abs() < 1e-9, "{split_s}");
    let [join] = joins(&flight)[..] else {
        panic!("{:?}", joins(&flight))
    };
    assert_eq!(join.vehicle, 1);
    assert_eq!(join.join_start_mach, 1.2);
    assert_eq!(join.join_end_mach, Some(1.5));
    let message = warning(&flight, 106).message();
    assert!(
        message.contains("from Mach 1.20 to 1.50 on the sustainer after the first separation"),
        "{message}"
    );
    assert!(!message.contains("1.38"), "{message}");
    assert_eq!(warning(&flight, 106).parts, ["nose", "sustainer-airframe"]);
    // The stack's own join starts past the flight's top: read on the stack alone, the flight
    // would warn of none.
    let stack = hpr_aero::AeroModel::new(
        &serde_json::from_str::<hpr_design::Rocket>(include_str!(
            "../../../validation/designs/synthetic-two-stage-75mm-54mm.json"
        ))
        .unwrap()
        .layout()
        .unwrap(),
    )
    .unwrap();
    let stack_start = stack.supersonic_body().unwrap().join_start_mach;
    assert!((stack_start - 1.3805).abs() < 5e-5, "{stack_start}");
    assert!(top.value < stack_start);
    // #219 quotes the sustainer's offset at its burnout, 0.0996 mm, past the stack's largest at
    // its ends, 0.0632 mm.
    let offset_m = match warning(&flight, 219).detail {
        Some(hpr_sim::issues::IssueDetail::CenterOfGravityOffset { offset_m }) => offset_m,
        ref other => panic!("{other:?}"),
    };
    assert!((offset_m / 9.96e-5 - 1.0).abs() < 0.01, "{offset_m:e}");
    let mut design: hpr_design::Rocket = serde_json::from_str(include_str!(
        "../../../validation/designs/synthetic-two-stage-75mm-54mm.json"
    ))
    .unwrap();
    design.configurations.truncate(1);
    let id = design.configurations[0].id.clone();
    let ends = {
        let assembly = design.assemble(&id).unwrap();
        [
            assembly.mass_properties(0.0),
            assembly.dry_mass_properties(),
        ]
        .iter()
        .map(|mass| mass.cg_m.x.hypot(mass.cg_m.y))
        .fold(0.0, f64::max)
    };
    assert!(offset_m > 1.4 * ends, "{offset_m:e} {ends:e}");
}

/// A sustainer that stays below its own join start adds no #106 (M10.1d6, ADR-201). On a J760
/// with an H54 the stack passes its own join and warns alone, its span unnamed; with an H125CT
/// the stack peaks at Mach 1.3801, just short of its join's 1.3805, and the sustainer below 1.2,
/// so though the flight passes Mach 1.2, the sustainer's join start, neither vehicle meets it.
#[test]
fn a_sustainer_below_its_own_join_adds_no_106() {
    let stacked = two_stage_flight("J760", "H54", 2.0);
    let top = stacked.summary().max_mach.unwrap();
    assert!(top.value > 1.43 && top.time_s < 2.0, "{top:?}");
    let [join] = joins(&stacked)[..] else {
        panic!("{:?}", joins(&stacked))
    };
    assert_eq!(join.vehicle, 0);
    assert!((join.join_start_mach - 1.3805).abs() < 5e-5, "{join:?}");
    let message = warning(&stacked, 106).message();
    assert!(
        message.contains("from Mach 1.38 to 1.68. There, a body"),
        "{message}"
    );
    assert!(!message.contains("sustainer after"), "{message}");
    assert_eq!(
        warning(&stacked, 106).parts,
        ["nose", "sustainer-airframe", "interstage"]
    );
    let short = two_stage_flight("J760", "H125CT", 2.0);
    let top = short.summary().max_mach.unwrap().value;
    assert!(top > 1.2 && top < 1.3805, "{top}");
    assert!(!numbers(&short).contains(&106), "{:?}", numbers(&short));
    // Its sustainer is a flown vehicle; only its own speed keeps it out.
    assert!(numbers(&short).contains(&219));
}

/// #219 between its ends (M10.1d6, ADR-201): two 24 mm mounts 14 mm either side of the axis of
/// the buttonless synthetic design, each with an E31, one lit at launch and one 1 s after the
/// first burns out. With both loaded or both spent the center of gravity is on the axis, but
/// between the burns one motor's propellant is gone and the other's isn't: it warns, quoting
/// that offset.
#[test]
fn an_off_axis_airstart_warns_of_219_between_two_centered_ends() {
    let mut design = synthetic(None, true).design().clone();
    let airframe = &mut design.stages[0].components[1];
    let mount = airframe
        .children
        .iter()
        .find(|child| child.motor_mount.is_some())
        .unwrap()
        .clone();
    // The rings fit the one central mount; the two side by side stand in their place.
    airframe
        .children
        .retain(|child| !matches!(child.part, Part::InnerTube(_) | Part::CenteringRing(_)));
    for (id, angle_rad) in [("mount-a", 0.0), ("mount-b", std::f64::consts::PI)] {
        let mut tube = mount.clone();
        tube.id = id.to_owned();
        tube.part = Part::InnerTube(InnerTube {
            length_m: 0.1,
            outer_radius_m: 0.0125,
            thickness_m: 0.0005,
            radial_offset_m: 0.014,
            angle_rad,
            material: material("kraft_phenolic").unwrap(),
            cluster_m: Vec::new(),
        });
        airframe.children.push(tube);
    }
    let motor = Motor::from_catalog("E31").unwrap();
    let burnout_s = motor.solid_motor().burnout_time_s();
    let template = design.configurations[0].motors[0].clone();
    design.configurations[0].motors = [
        ("mount-a", Ignition::Launch),
        (
            "mount-b",
            Ignition::Time {
                time_s: burnout_s + 1.0,
            },
        ),
    ]
    .into_iter()
    .map(|(mount, ignition)| MountedMotor {
        mount: mount.to_owned(),
        designation: motor.designation().to_owned(),
        diameter_m: motor.diameter_m(),
        length_m: motor.length_m(),
        motor: motor.solid_motor().clone(),
        ignition,
        ..template.clone()
    })
    .collect();
    let id = design.configurations[0].id.clone();
    let assembly = design.assemble(&id).unwrap();
    // Both ends are on the axis, to rounding: all #219 read before it read the burns.
    for mass in [
        assembly.mass_properties(0.0),
        assembly.dry_mass_properties(),
    ] {
        let offset_m = mass.cg_m.x.hypot(mass.cg_m.y);
        assert!(offset_m < 1e-15, "{offset_m:e}");
    }
    // Between the burns the loaded motor's propellant sits 14 mm off the axis, unbalanced.
    let between =
        assembly.mass_properties_lit(burnout_s + 0.5, &[Some(0.0), Some(burnout_s + 1.0)]);
    let propellant_kg = motor.solid_motor().propellant_mass_kg(0.0);
    let expected_m = propellant_kg * 0.014 / between.mass_kg;
    let between_m = between.cg_m.x.hypot(between.cg_m.y);
    assert!(
        (between_m / expected_m - 1.0).abs() < 1e-9,
        "{between_m:e} {expected_m:e}"
    );
    let rocket = Rocket::from_design(design, &id).unwrap();
    let flight = Flight::builder(&rocket, &environment(), 1.8).fly().unwrap();
    let offset_m = match warning(&flight, 219).detail {
        Some(hpr_sim::issues::IssueDetail::CenterOfGravityOffset { offset_m }) => offset_m,
        ref other => panic!("{other:?}"),
    };
    assert!(
        (offset_m / expected_m - 1.0).abs() < 1e-9,
        "{offset_m:e} {expected_m:e}"
    );
}

/// #8 reads the wind's heights above mean sea level, the site's ellipsoidal height less the geoid's
/// undulation (M10.1d6, ADR-201). With an undulation of −25 m the site's 1,375 m above the
/// ellipsoid is 1,400 m above sea level. A near-calm turn whose lower level sits 25 m below the
/// flight's highest point, above sea level, is inside the flight and warns; read with the
/// undulation's sign the other way, the top would sit 50 m lower, below the level, and nothing
/// would.
#[test]
fn a_geoid_undulation_moves_the_flights_heights_for_its_wind() {
    use hpr_atmos::{LayeredWind, WindInterpolation, WindLevel};
    let rocket = built();
    let site = hpr_core::geodesy::Geodetic::from_degrees(32.99, -106.97, 1375.0).unwrap();
    let fly = |lower_msl_m: f64| {
        let levels = vec![
            WindLevel {
                height_msl_m: lower_msl_m,
                speed_m_s: 0.4,
                direction_from_rad: 0.0,
            },
            WindLevel {
                height_msl_m: lower_msl_m + 500.0,
                speed_m_s: 8.0,
                direction_from_rad: 1.5 * std::f64::consts::PI,
            },
        ];
        let environment = Environment::from_sim(
            hpr_sim::Environment::standard(site)
                .unwrap()
                .with_geoid_undulation_m(-25.0),
        )
        .with_wind(LayeredWind::new(levels, WindInterpolation::SpeedDirection).unwrap());
        Flight::builder(&rocket, &environment, 1.8).fly().unwrap()
    };
    // The flight's highest point above sea level: the table's lower level sits below it all the
    // way up, so the wind and the apogee hardly move with the level.
    let top_msl_m = |flight: &Flight| {
        1400.0 + hpr_sim::issues::highest_height_m(flight.result(), flight.summary())
    };
    let first = fly(1400.0);
    let lower_msl_m = top_msl_m(&first) - 25.0;
    let flight = fly(lower_msl_m);
    let top = top_msl_m(&flight);
    // Inside the flight as read, and at or past its top if the undulation were added.
    assert!(
        lower_msl_m < top && lower_msl_m >= top - 50.0,
        "{lower_msl_m} {top}"
    );
    assert!(
        (top - lower_msl_m - 25.0).abs() < 5.0,
        "{lower_msl_m} {top}"
    );
    assert!(numbers(&flight).contains(&8), "{:?}", numbers(&flight));
    // Placed past the top, it doesn't.
    let above = fly(top + 25.0);
    assert!(!numbers(&above).contains(&8), "{:?}", numbers(&above));
}

/// Issue #1222: a flight records how far it went past its wind table's ends, read above mean
/// sea level as the wind is: its highest point above the top level, its ground below the bottom.
/// A table that covers the whole flight records nothing.
#[test]
fn a_flight_records_how_far_it_went_past_its_winds_levels() {
    use hpr_atmos::{LayeredWind, WindInterpolation, WindLevel};
    use hpr_core::interp::Side;
    use hpr_sim::ProfileTable;
    let rocket = built();
    let fly = |bottom_msl_m: f64, top_msl_m: f64| {
        let level = |height_msl_m: f64| WindLevel {
            height_msl_m,
            speed_m_s: 4.0,
            direction_from_rad: 1.5 * std::f64::consts::PI,
        };
        let wind = LayeredWind::new(
            vec![level(bottom_msl_m), level(top_msl_m)],
            WindInterpolation::SpeedDirection,
        )
        .unwrap();
        let environment = Environment::new(32.99, -106.97, 1400.0)
            .unwrap()
            .with_wind(wind);
        Flight::builder(&rocket, &environment, 1.8).fly().unwrap()
    };
    let covered = fly(1400.0, 20_000.0);
    assert!(
        covered.beyond_tables().is_empty(),
        "{:?}",
        covered.beyond_tables()
    );
    let top_msl_m = 1400.0 + hpr_sim::issues::highest_height_m(covered.result(), covered.summary());
    // The same wind cut 100 m under the flight's top, and starting 50 m over its ground.
    let cut = fly(1450.0, top_msl_m - 100.0);
    let reached_msl_m = 1400.0 + hpr_sim::issues::highest_height_m(cut.result(), cut.summary());
    // Each end as (table, side, level, reached): the record's fields.
    let ends: Vec<_> = cut
        .beyond_tables()
        .iter()
        .map(|end| (end.table, end.side, end.level_msl_m, end.reached_msl_m))
        .collect();
    assert_eq!(
        ends,
        [
            (ProfileTable::Wind, Side::Below, 1450.0, 1400.0),
            (
                ProfileTable::Wind,
                Side::Above,
                top_msl_m - 100.0,
                reached_msl_m
            ),
        ]
    );
    assert!(
        (cut.beyond_tables()[1].past_m() - 100.0).abs() < 5.0,
        "{:?}",
        cut.beyond_tables()
    );
    // A record keeps them; one saved before they were kept reads back with none.
    let json = serde_json::to_value(&cut).unwrap();
    let back: Flight = serde_json::from_value(json.clone()).unwrap();
    assert_eq!(back.beyond_tables(), cut.beyond_tables());
    let mut older = json;
    older
        .as_object_mut()
        .unwrap()
        .remove("beyond_tables")
        .unwrap();
    let older: Flight = serde_json::from_value(older).unwrap();
    assert!(older.beyond_tables().is_empty());
}

/// Issue #1294: a motor's burnout mass [`hpr_motor::catalog::BURNOUT_MASS_BOUND`] from its
/// record's, the most the burnout-mass check passes, moves the static margin after burnout of
/// RocketPy's Calisto (its getting-started design: RocketPy's 1.815 kg case and five grains, 4.771 kg
/// loaded, flown on an M1378LR thrust curve, leaving the case in a 16.24 kg rocket after burnout):
/// at Mach 0.3 and 10 s it raises it by 0.037 calibers when the case is light, the
/// flattering side, and lowers it by 0.036 when heavy (its sign asserted). The test holds the light case's rise under 0.04
/// calibers, so a looser bound fails it; the earlier bound, 5% of the loaded mass, let the case be
/// 13.1% light, 0.098 calibers.
#[test]
fn a_burnout_mass_at_its_bound_moves_calistos_margin_little() {
    use hpr_motor::catalog::BURNOUT_MASS_BOUND;
    let json: serde_json::Value = serde_json::from_str(include_str!(
        "../../../validation/designs/rocketpy-calisto-getting-started-motor-at-minus-1.255.json"
    ))
    .unwrap();
    let margin = |share: f64| {
        let mut design = json.clone();
        let dry = &mut design["configurations"][0]["motors"][0]["motor"]["dry"]["mass_kg"];
        assert_eq!(dry.as_f64(), Some(1.815), "RocketPy's case");
        *dry = serde_json::json!(1.815 * share);
        let design: hpr_design::Rocket = serde_json::from_value(design).unwrap();
        Rocket::from_design(design, "example")
            .unwrap()
            .static_margin_cal(10.0, 0.3)
            .unwrap()
            .unwrap()
    };
    let nominal = margin(1.0);
    let light = margin(1.0 - BURNOUT_MASS_BOUND) - nominal;
    let heavy = margin(1.0 + BURNOUT_MASS_BOUND) - nominal;
    assert!((nominal - 3.179).abs() < 5e-4, "{nominal}");
    assert!(light > 0.0 && heavy < 0.0, "{light} {heavy}");
    assert!(
        light < 0.04,
        "a light case raises the margin {light} calibers"
    );
    assert!((light - 0.037).abs() < 5e-4, "{light}");
    let earlier = margin(1.0 - 0.05 * 4.771 / 1.815) - nominal;
    assert!((earlier - 0.098).abs() < 5e-4, "{earlier}");
}

/// The margin on a rocket for the largest case of #2067 (ADR-439): the AeroTech L1500T's file the
/// digest names gives its case as 665 mm, and the catalog entry as 443 mm. On a 115 mm (4.5 in)
/// rocket with a 0.7 m motor tube, the same curve and masses on the file's length sit 111 mm
/// further forward. On the rocket, 4.27 kg loaded, the center of gravity moves 59.7 mm, and the
/// margin at launch, at Mach 0.3, reads 1.05 calibers against 0.53: 0.52 higher, as the motor's
/// mass and the 111 mm give by hand. HPR Sim
/// flies the entry's length, so where the file's length is right, the margin it prints is that
/// much low: the safe side the warning names.
#[test]
fn the_l1500ts_two_case_lengths_move_the_margin() {
    let text =
        hpr_motor::catalog::bundled_curve_text("curves/5f4294d20002e900000003d3.rse").unwrap();
    assert!(text.contains(r#"len="665.""#));
    let margin = |text: &str| {
        let mut rocket = Rocket::new("Four and a half inch", 0.115).unwrap();
        rocket
            .add_nose(Nose::hollow(
                NoseShape::Ogive { radius_ratio: 1.0 },
                0.5,
                0.003,
                material("abs").unwrap(),
            ))
            .unwrap()
            .add_tube(Tube::new(1.6, 0.002, material("kraft_phenolic").unwrap()))
            .unwrap()
            .add_motor_tube(MotorTube::new(
                0.7,
                0.0986,
                0.0015,
                material("kraft_phenolic").unwrap(),
            ))
            .unwrap()
            .add_fins(Fins::new(
                3,
                trapezoid([0.28, 0.1, 0.14, 0.16]),
                0.004,
                material("birch_plywood").unwrap(),
            ))
            .unwrap()
            .set_motor(Motor::from_rse(text).unwrap())
            .unwrap();
        let margin = rocket.margin(0.0, 0.3).unwrap();
        let mass = rocket.mass_properties(0.0).unwrap();
        (margin.margin_cal.unwrap(), -mass.cg_m.z, mass.mass_kg)
    };
    let (file_cal, file_cg_m, launch_kg) = margin(text);
    let (entry_cal, entry_cg_m, entry_kg) = margin(&text.replace(r#"len="665.""#, r#"len="443.""#));
    // 1.05 calibers on the file's length, 0.53 on the entry's, at 4.27 kg loaded: the center of
    // gravity 59.7 mm apart.
    assert_eq!(format!("{file_cal:.2} {entry_cal:.2}"), "1.05 0.53");
    assert_eq!(format!("{:.1}", (entry_cg_m - file_cg_m) * 1e3), "59.7");
    assert_eq!(format!("{:.2}", file_cal - entry_cal), "0.52");
    assert_eq!(format!("{launch_kg:.2}"), "4.27");
    // By hand: the 2.3 kg motor's own center moves (0.665 - 0.443) / 2 = 0.111 m, so the rocket's
    // moves 2.3 × 0.111 / M; the center of pressure doesn't move, so the margin moves that over the
    // 0.115 m diameter.
    assert_eq!(launch_kg, entry_kg);
    let by_hand_m = 2.3 * 0.111 / launch_kg;
    assert!(((entry_cg_m - file_cg_m) - by_hand_m).abs() < 1e-9);
    assert!(((file_cal - entry_cal) - by_hand_m / 0.115).abs() < 1e-9);
}
