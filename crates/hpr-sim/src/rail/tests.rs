use hpr_core::DVec3;
use hpr_design::Part;

use super::*;
use crate::environment::Environment;
use crate::flight::{EventKind, FlightSettings, Simulation, Termination};
use crate::testing::{design, site};

#[test]
fn guides_are_the_buttons_aft_edges_and_the_aft_end() {
    let rocket = design("synthetic-54mm-three-fin");
    let assembly = rocket.assemble("i175").unwrap();
    let guides = Guides::of(&assembly);
    let row = assembly
        .layout
        .components
        .iter()
        .find(|c| matches!(c.part, Part::RailButton(_)))
        .unwrap();
    let Part::RailButton(button) = &row.part else {
        unreachable!("matched above");
    };
    assert_eq!(button.count, 2);
    let first = row.fore_station_m + button.outer_diameter_m;
    let last = first + button.spacing_m;
    let close = |got: Option<f64>, want: f64| (got.unwrap() - want).abs() < 1e-12;
    assert!(close(guides.first_guide_station_m, first));
    assert!(close(guides.last_guide_station_m, last));
    let nozzle = assembly.motors[0].nozzle_station_m();
    assert_eq!(guides.aft_station_m, assembly.layout.length_m.max(nozzle));
    assert!((guides.exit_travel_m(2.0) - (2.0 - (guides.aft_station_m - last))).abs() < 1e-12);
    assert!(guides.first_guide_exit_travel_m(2.0) < guides.exit_travel_m(2.0));
}

#[test]
fn the_aft_end_is_the_aft_most_point_of_the_outside() {
    // #1254: a swept fin whose tip's trailing edge runs past the tube's aft end is what the
    // rocket stands on, so the aft end is there, not at the nozzle exit or the tube's end; the
    // rail's travel and the start move with it. Before, only the body's length and the nozzle
    // exits counted.
    let rocket = design("synthetic-54mm-three-fin");
    let mut assembly = rocket.assemble("i175").unwrap();
    let before = Guides::of(&assembly);
    let body_aft = assembly.layout.length_m;
    let fins = assembly
        .layout
        .components
        .iter_mut()
        .find(|c| matches!(c.part, Part::FinSet(_)))
        .unwrap();
    let Part::FinSet(set) = &mut fins.part else {
        unreachable!("matched above");
    };
    // 200 mm root flush with the tube's end, 100 mm tip, swept 150 mm: the tip's trailing edge
    // sits 50 mm past the tube.
    let (root, tip, sweep) = (0.2, 0.1, 0.15);
    set.planform = hpr_design::FinPlanform::Trapezoidal {
        root_chord_m: root,
        tip_chord_m: tip,
        span_m: 0.08,
        sweep_m: sweep,
    };
    fins.fore_station_m = body_aft - root;
    fins.length_m = root;
    let nozzle = assembly
        .motors
        .iter()
        .map(|motor| motor.nozzle_station_m())
        .fold(f64::NEG_INFINITY, f64::max);
    let tip_trailing_edge = body_aft - root + sweep + tip;
    assert!(tip_trailing_edge > nozzle.max(body_aft) + 0.04);
    let guides = Guides::of(&assembly);
    assert!((guides.aft_station_m - tip_trailing_edge).abs() < 1e-12);
    // Less travel on the same rail by what the aft end moved, from the old aft end (the nozzle
    // exit, past the tube's end in this design) to the tip's trailing edge.
    assert_eq!(before.aft_station_m, nozzle);
    assert!(nozzle > body_aft);
    let shorter = before.exit_travel_m(2.44) - guides.exit_travel_m(2.44);
    assert!(
        (shorter - (tip_trailing_edge - before.aft_station_m)).abs() < 1e-12,
        "{shorter}"
    );
    // Tube fins 30 mm past the tube's end stand the rocket on their ends instead.
    let fins = assembly
        .layout
        .components
        .iter_mut()
        .find(|c| matches!(c.part, Part::FinSet(_)))
        .unwrap();
    let Part::FinSet(set) = &fins.part else {
        unreachable!("matched above");
    };
    let tubes = hpr_design::TubeFinSet {
        count: 6,
        length_m: 0.2,
        outer_radius_m: 0.012,
        thickness_m: 0.001,
        base_angle_rad: 0.0,
        material: set.material.clone(),
    };
    fins.fore_station_m = body_aft - 0.17;
    fins.length_m = tubes.length_m;
    fins.part = Part::TubeFinSet(tubes);
    let tube_ends = body_aft + 0.03;
    assert!(tube_ends > nozzle.max(body_aft) + 0.02);
    assert!((Guides::of(&assembly).aft_station_m - tube_ends).abs() < 1e-12);
    // A part with no copies isn't there.
    let fins = assembly
        .layout
        .components
        .iter_mut()
        .find(|c| matches!(c.part, Part::TubeFinSet(_)))
        .unwrap();
    fins.copies.clear();
    assert_eq!(Guides::of(&assembly).aft_station_m, before.aft_station_m);
}

#[test]
fn lugs_buttons_and_pods_past_the_tube_s_end_are_the_aft_end_too() {
    fn button_row(airframe: &mut hpr_design::Component) -> &mut hpr_design::Component {
        airframe
            .children
            .iter_mut()
            .find(|child| matches!(child.part, Part::RailButton(_)))
            .unwrap()
    }

    // #1254: every part on the outside counts, not only fins. Each is placed through the design
    // tree with its aft end 20 mm past the airframe's, which is past the nozzle exit too.
    let base = design("synthetic-54mm-three-fin");
    let assembly = base.assemble("i175").unwrap();
    let old_aft = Guides::of(&assembly).aft_station_m;
    let past = assembly.layout.length_m + 0.02;
    assert!(past > old_aft + 0.01);
    let bottom = Some(hpr_design::Position::Bottom { aft_offset_m: 0.02 });
    let aft_end_with = |edit: &dyn Fn(&mut hpr_design::Component)| {
        let mut rocket = base.clone();
        edit(&mut rocket.stages[0].components[1]);
        Guides::of(&rocket.assemble("i175").unwrap()).aft_station_m
    };

    // The button row moved aft: its last button's aft edge is the aft end (and the last guide).
    let buttons = aft_end_with(&|airframe| button_row(airframe).position = bottom);
    assert!((buttons - past).abs() < 1e-12, "{buttons}");

    // A row of two launch lugs in the buttons' place.
    let lugs = aft_end_with(&|airframe| {
        let row = button_row(airframe);
        row.position = bottom;
        row.part = Part::LaunchLug(hpr_design::LaunchLug {
            length_m: 0.03,
            outer_radius_m: 0.004,
            thickness_m: 0.0005,
            angle_rad: 0.0,
            count: 2,
            spacing_m: 0.3,
            material: hpr_design::Material::bulk("paper", 700.0),
        });
    });
    assert!((lugs - past).abs() < 1e-12, "{lugs}");

    // Two pods, each a tube 0.2 m long, hung off the airframe's aft end.
    let pods = aft_end_with(&|airframe| {
        let mut tube = airframe.clone();
        tube.id = "pod-tube".to_owned();
        tube.children = Vec::new();
        tube.part = Part::BodyTube(hpr_design::BodyTube {
            length_m: 0.2,
            outer_radius_m: 0.01,
            thickness_m: 0.001,
            material: hpr_design::Material::bulk("paper", 700.0),
        });
        let mut set = button_row(airframe).clone();
        set.id = "pods".to_owned();
        set.part = Part::PodSet(hpr_design::PodSet {
            count: 2,
            radial_offset_m: 0.04,
            angle_rad: 0.0,
        });
        set.position = bottom;
        set.children = vec![tube];
        airframe.children.push(set);
    });
    assert!((pods - past).abs() < 1e-12, "{pods}");
}

#[test]
fn rail_exit_is_when_the_last_button_leaves() {
    // Loft lesson L26: the rail had no friction or button geometry, and "the last button clears"
    // was blamed for a gap the oracle couldn't show. Here the rocket is guided until the aft edge
    // of its aft button passes the top of the rail, not its forward button (RocketPy's exit) nor
    // its aft end. Friction slows the exit.
    let fly = |friction_coefficient: f64| {
        let rail = Rail {
            length_m: 3.0,
            azimuth_rad: 0.5,
            elevation_rad: 1.3,
            roll_rad: 0.2,
            friction_coefficient,
        };
        let sim = Simulation::new(
            &design("rocketpy-valetudo"),
            "example",
            Environment::standard(site()).unwrap(),
            rail,
            FlightSettings {
                max_time_s: 1.0,
                ..FlightSettings::default()
            },
        )
        .unwrap()
        .without_tip_off();
        let start = sim.initial_state();
        let result = sim.run(&mut ()).unwrap();
        assert_eq!(result.termination, Termination::TimeCap);
        let exit = result.event(EventKind::RailExit).unwrap().sample;
        let travel = (exit.state.position_enu_m - start.position_enu_m).dot(rail.direction_enu());
        // Guided: no rotation and no motion across the rail before the exit.
        assert_eq!(exit.state.body_rate_rad_s, DVec3::ZERO);
        let across =
            (exit.state.position_enu_m - start.position_enu_m) - rail.direction_enu() * travel;
        assert!(across.length() < 1e-9, "{across}");
        (sim.guides(), rail, travel, exit)
    };
    let (guides, rail, travel, frictionless) = fly(0.0);
    let expected = guides.exit_travel_m(rail.length_m);
    assert!((travel - expected).abs() < 1e-6, "{travel} vs {expected}");
    assert!(expected > guides.first_guide_exit_travel_m(rail.length_m) + 0.1);
    assert!(expected < rail.length_m);
    let (_, _, travel_rubbing, rubbing) = fly(0.3);
    assert!((travel_rubbing - expected).abs() < 1e-6);
    assert!(rubbing.time_s > frictionless.time_s);
    assert!(rubbing.airspeed_m_s < frictionless.airspeed_m_s);
}

/// The rail-exit speed as `hpr sim` prints it: the center of gravity's speed at the rail exit.
fn rail_exit_speed_m_s(sim: &Simulation) -> f64 {
    let result = sim.run(&mut ()).unwrap();
    result
        .event(EventKind::RailExit)
        .unwrap()
        .sample
        .cg_velocity_enu_m_s
        .length()
}

/// The rail's issues the flight of `sim` meets at Mach 0.3, by number.
fn rail_issues(sim: &Simulation) -> Vec<u32> {
    let mach = crate::metrics::Peak {
        value: 0.3,
        time_s: 1.0,
        height_above_ground_m: 10.0,
    };
    crate::issues::rail_issue_warnings(&sim.guides(), true, Some(mach))
        .iter()
        .map(crate::issues::IssueWarning::number)
        .collect()
}

#[test]
fn without_guides_the_rail_exit_speed_reads_high() {
    // #1201 (ADR-440): with no guides the rocket leaves when its aft end passes the top, the
    // longest travel the rail allows, so its rail-exit speed is an upper bound. The Valetudo
    // without its buttons takes exactly those guides. Flown on them, its own mass and drag
    // unchanged, it leaves faster than on its buttons, with or without tip-off, and only that
    // flight warns of #1201.
    let rocket = design("rocketpy-valetudo");
    let mut bare = serde_json::to_value(&rocket).unwrap();
    fn strip(value: &mut serde_json::Value) {
        match value {
            serde_json::Value::Object(map) => {
                if let Some(serde_json::Value::Array(children)) = map.get_mut("children") {
                    children.retain(|child| {
                        child["part"].get("rail_button").is_none()
                            && child["part"].get("launch_lug").is_none()
                    });
                }
                map.values_mut().for_each(strip);
            }
            serde_json::Value::Array(items) => items.iter_mut().for_each(strip),
            _ => {}
        }
    }
    strip(&mut bare);
    let bare: hpr_design::Rocket = serde_json::from_value(bare).unwrap();
    let guided = first_second(&rocket, valetudo_rail(0.0));
    let on_buttons = guided.guides();
    assert!(on_buttons.last_guide_station_m.is_some());
    let none = Guides {
        first_guide_station_m: None,
        last_guide_station_m: None,
        next_guide_station_m: None,
        pivot_station_m: None,
        ..on_buttons
    };
    assert_eq!(first_second(&bare, valetudo_rail(0.0)).guides(), none);
    let unguided = first_second(&rocket, valetudo_rail(0.0)).with_guides(none);
    let (high, real) = (rail_exit_speed_m_s(&unguided), rail_exit_speed_m_s(&guided));
    assert!(high > real, "{high} vs {real}");
    let (high, real) = (
        rail_exit_speed_m_s(&first_second(&rocket, valetudo_rail(0.0)).with_guides(none)),
        rail_exit_speed_m_s(&first_second(&rocket, valetudo_rail(0.0)).without_tip_off()),
    );
    assert!(high > real, "{high} vs {real}");
    assert_eq!(rail_issues(&unguided), [1201]);
    assert_eq!(
        rail_issues(&first_second(&bare, valetudo_rail(0.0))),
        [1201]
    );
    assert!(rail_issues(&guided).is_empty());
}

/// The 54 mm test design with `edit` made to its tree. Its airframe ends 1.15 m aft of the nose
/// tip. Its motor mount is flush with that end and holds the I175 5 mm out, so its aft end is the
/// nozzle's, 1.155 m. Its fins, 150 mm at the root, end 5 mm forward of the airframe's end.
fn edited(edit: impl FnOnce(&mut hpr_design::Rocket)) -> hpr_design::Rocket {
    let mut rocket = design("synthetic-54mm-three-fin");
    edit(&mut rocket);
    rocket
}

/// The aft end of the 54 mm test design with `edit` made to it, m past its airframe's end.
fn aft_end_past_m(edit: impl FnOnce(&mut hpr_design::Rocket)) -> f64 {
    let assembly = edited(edit).assemble("i175").unwrap();
    Guides::of(&assembly).aft_station_m - 1.15
}

/// A part of the 54 mm test design by its id, among the airframe's children.
fn airframe_child<'a>(
    rocket: &'a mut hpr_design::Rocket,
    id: &str,
) -> &'a mut hpr_design::Component {
    rocket.stages[0].components[1]
        .children
        .iter_mut()
        .find(|child| child.id == id)
        .unwrap()
}

/// `id` moved so that its aft end is `past_m` aft of the airframe's.
fn moved_past(rocket: &mut hpr_design::Rocket, id: &str, past_m: f64) {
    airframe_child(rocket, id).position = Some(hpr_design::Position::Bottom {
        aft_offset_m: past_m,
    });
}

/// #1494: a part inside the body that sticks out of its end is what the rocket stands on. Each
/// case is held on both sides of the nozzle, 5 mm past the airframe as drawn.
#[test]
fn a_part_inside_the_body_that_sticks_out_is_the_aft_end() {
    let is = |got: f64, want: f64| assert!((got - want).abs() < 1e-12, "{got} vs {want}");
    is(aft_end_past_m(|_| {}), 0.005);
    // The motor mount 20 mm past the airframe, its motor recessed 10 mm: the rocket stands on the
    // mount, 10 mm past the nozzle. With the motor 3 mm out of it, on the nozzle again.
    let mount = |past_m: f64, overhang_m: f64| {
        aft_end_past_m(|rocket| {
            moved_past(rocket, "sustainer-motor-mount", past_m);
            airframe_child(rocket, "sustainer-motor-mount").motor_mount =
                Some(hpr_design::MotorMount { overhang_m });
        })
    };
    is(mount(0.02, -0.01), 0.02);
    is(mount(0.02, 0.003), 0.023);
    // A ring, as a retainer may be drawn, inside the nozzle's reach and past it.
    let ring =
        |past_m: f64| aft_end_past_m(|rocket| moved_past(rocket, "sustainer-ring-aft", past_m));
    is(ring(0.003), 0.005);
    is(ring(0.008), 0.008);
    // A mass, as a retainer may be drawn too.
    let packed = {
        let mut rocket = design("synthetic-54mm-three-fin");
        let Part::MassComponent(mass) = &airframe_child(&mut rocket, "altimeter").part else {
            unreachable!("the altimeter is a mass component");
        };
        mass.packing.length_m
    };
    assert!(packed > 0.0);
    is(
        aft_end_past_m(|rocket| moved_past(rocket, "altimeter", 0.012)),
        0.012,
    );
}

/// #1494: a nose cone's or a transition's aft shoulder past everything is the aft end too, though
/// no body length counts a shoulder.
#[test]
fn an_aft_shoulder_with_nothing_behind_it_is_the_aft_end() {
    let is = |got: f64, want: f64| assert!((got - want).abs() < 1e-12, "{got} vs {want}");
    // The nose's shoulder run through the 0.9 m airframe and 50 mm past it.
    let shouldered = |length_m: f64| {
        aft_end_past_m(|rocket| {
            let Part::NoseCone(nose) = &mut rocket.stages[0].components[0].part else {
                unreachable!("the test design starts with a nose cone");
            };
            let shoulder = nose.shoulder.as_mut().unwrap();
            shoulder.length_m = length_m;
            shoulder.capped = false;
            rocket.stages[0].components[1]
                .children
                .retain(|child| child.part.is_external() || child.id.contains("motor-mount"));
        })
    };
    is(shouldered(0.9), 0.005);
    is(shouldered(0.95), 0.05);
    // A 40 mm tail cone after the airframe, with and without a 30 mm aft shoulder.
    let tailed = |shoulder_m: Option<f64>| {
        aft_end_past_m(|rocket| {
            let mut tail = rocket.stages[0].components[1].clone();
            tail.id = "tail".to_owned();
            tail.children.clear();
            tail.auto.clear();
            tail.part = Part::Transition(hpr_design::Transition {
                shape: hpr_design::NoseShape::Conical {},
                clipped: false,
                length_m: 0.04,
                fore_radius_m: 0.02815,
                aft_radius_m: 0.02,
                wall: hpr_design::Wall::Shell {
                    thickness_m: 0.0015,
                },
                fore_shoulder: None,
                aft_shoulder: shoulder_m.map(|length_m| hpr_design::Shoulder {
                    length_m,
                    outer_radius_m: 0.018,
                    thickness_m: 0.0015,
                    capped: false,
                }),
                material: hpr_design::Material::bulk("ABS", 1050.0),
            });
            rocket.stages[0].components.push(tail);
        })
    };
    is(tailed(None), 0.04);
    is(tailed(Some(0.03)), 0.07);
}

/// #1494: a fin's tab may run past its root's trailing edge ([ADR-309][adr-309]), and past the
/// tube's end with it; it counts beside the fin's outline, whichever reaches farther.
///
/// [adr-309]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0309-a-fin-tab-weighed-as-stated.md
#[test]
fn a_fin_tab_past_the_root_is_the_aft_end() {
    // The fins flush with the airframe's end, the tab `past_root_m` past the 150 mm root.
    let tabbed = |past_root_m: f64| {
        aft_end_past_m(|rocket| {
            moved_past(rocket, "sustainer-fins", 0.0);
            let Part::FinSet(set) = &mut airframe_child(rocket, "sustainer-fins").part else {
                unreachable!("the fins are a fin set");
            };
            set.tab = Some(hpr_design::FinTab {
                height_m: 0.005,
                length_m: 0.05,
                offset_m: 0.1 + past_root_m,
            });
        })
    };
    let is = |got: f64, want: f64| assert!((got - want).abs() < 1e-12, "{got} vs {want}");
    is(tabbed(0.0), 0.005);
    is(tabbed(0.02), 0.02);
}

/// Cloth and cord hold no rocket up, so a parachute or a shock cord drawn past the tube is no aft
/// end, where a mass in the same place is one.
#[test]
fn a_parachute_or_a_shock_cord_past_the_tube_is_no_aft_end() {
    let past = |id: &str| aft_end_past_m(|rocket| moved_past(rocket, id, 0.012));
    assert!((past("altimeter") - 0.012).abs() < 1e-12);
    for id in ["sustainer-parachute", "sustainer-shock-cord"] {
        assert!((past(id) - 0.005).abs() < 1e-12, "{id}: {}", past(id));
    }
}

/// A rail that ends below the last guide is refused, and the message names what the rocket stands
/// on: a part drawn far past the tube is the likeliest cause, and its name says where to look.
#[test]
fn a_rail_below_the_last_guide_is_refused_naming_what_the_rocket_stands_on() {
    let refusal = |rocket: &hpr_design::Rocket, rail_m: f64| {
        let guides = Guides::of(&rocket.assemble("i175").unwrap());
        let lead_m = guides.aft_station_m - guides.last_guide_station_m.unwrap();
        let flown = Simulation::new(
            rocket,
            "i175",
            Environment::standard(site()).unwrap(),
            Rail::vertical(rail_m),
            FlightSettings {
                // A part wholly past the tube is refused by the design's own checks first.
                accept_design_errors: true,
                ..FlightSettings::default()
            },
        );
        let Err(crate::SimError::RailTooShort {
            rail_m: said_rail_m,
            lead_m: said_lead_m,
            stands_on,
        }) = flown
        else {
            panic!("a {rail_m} m rail under a {lead_m} m lead is flown: {flown:?}");
        };
        assert_eq!(said_rail_m, rail_m);
        assert!((said_lead_m - lead_m).abs() < 1e-12);
        stands_on
    };
    let drawn = edited(|_| {});
    assert_eq!(refusal(&drawn, 0.01), "a motor's nozzle");
    // The altimeter drawn 3 m past the tube: a 2 m rail held the rocket, and no longer does.
    let mut astray = edited(|rocket| moved_past(rocket, "altimeter", 3.0));
    airframe_child(&mut astray, "altimeter").name = "Altimeter".to_owned();
    assert_eq!(refusal(&astray, 2.0), "`Altimeter`");
    airframe_child(&mut astray, "altimeter").name.clear();
    assert_eq!(refusal(&astray, 2.0), "`altimeter`");
    // The motor drawn inside the tube: the rocket stands on its body.
    let recessed = edited(|rocket| {
        airframe_child(rocket, "sustainer-motor-mount").motor_mount =
            Some(hpr_design::MotorMount { overhang_m: -0.02 });
    });
    assert_eq!(refusal(&recessed, 0.01), "its body");
}

/// A part with no copies isn't there: neither an aft end nor a guide.
#[test]
fn a_part_with_no_copies_is_no_aft_end_and_no_guide() {
    let mut assembly = edited(|rocket| moved_past(rocket, "sustainer-ring-aft", 0.02))
        .assemble("i175")
        .unwrap();
    assert!((Guides::of(&assembly).aft_station_m - 1.17).abs() < 1e-12);
    for component in &mut assembly.layout.components {
        if component.id == "sustainer-ring-aft" || matches!(component.part, Part::RailButton(_)) {
            component.copies.clear();
        }
    }
    let guides = Guides::of(&assembly);
    assert!((guides.aft_station_m - 1.155).abs() < 1e-12);
    assert_eq!(guides.last_guide_station_m, None);
    assert_eq!(guides.first_guide_station_m, None);
}

/// #1494, on the printed speed: a design that stands on a part past its tube's end leaves the rail
/// slower than the same design without it, never faster. A speed that reads high is the worst
/// direction for a number held against a minimum.
///
/// The part is a mass of a nanogram, 60 mm past the airframe and so 55 mm past the nozzle, so the
/// two rockets weigh the same and fly the same thrust and air: only the travel differs. A rail
/// 55 mm shorter gives the design without it the same travel, so the two speeds there must agree.
#[test]
fn a_part_past_the_aft_end_lowers_the_printed_rail_exit_speed() {
    const OVERHANG_M: f64 = 0.055;
    let printed = |rocket: &hpr_design::Rocket, length_m: f64| {
        let sim = Simulation::new(
            rocket,
            "i175",
            Environment::standard(site()).unwrap(),
            Rail::vertical(length_m),
            FlightSettings {
                max_time_s: 1.0,
                ..FlightSettings::default()
            },
        )
        .unwrap();
        let mut metrics = crate::metrics::FlightMetrics::new();
        let result = sim.run(&mut metrics).unwrap();
        let summary = metrics.summary(&result, sim.environment()).unwrap();
        let printed = summary.rail_exit_speed_m_s.unwrap().value;
        assert!((printed - rail_exit_speed_m_s(&sim)).abs() < 1e-12);
        printed
    };
    let drawn = design("synthetic-54mm-three-fin");
    let overhung = edited(|rocket| {
        let mut spacer = airframe_child(rocket, "altimeter").clone();
        spacer.id = "spacer".to_owned();
        spacer.position = Some(hpr_design::Position::Bottom {
            aft_offset_m: OVERHANG_M + 0.005,
        });
        let Part::MassComponent(mass) = &mut spacer.part else {
            unreachable!("the altimeter is a mass component");
        };
        mass.mass_kg = 1e-12;
        rocket.stages[0].components[1].children.push(spacer);
    });
    let (without, with) = (printed(&drawn, 1.5), printed(&overhung, 1.5));
    assert!(with < without - 0.1, "{with} vs {without}");
    let shorter = printed(&drawn, 1.5 - OVERHANG_M);
    assert!((with - shorter).abs() < 1e-6, "{with} vs {shorter}");
}

/// The Valetudo with `count` rail buttons `spacing_m` apart, the first where the design's is.
fn with_buttons(count: u32, spacing_m: f64) -> hpr_design::Rocket {
    fn set(value: &mut serde_json::Value, count: u32, spacing_m: f64) -> bool {
        match value {
            serde_json::Value::Object(map) => {
                if let Some(button) = map.get_mut("rail_button") {
                    button["count"] = count.into();
                    button["spacing_m"] = spacing_m.into();
                    return true;
                }
                map.values_mut().any(|inner| set(inner, count, spacing_m))
            }
            serde_json::Value::Array(items) => {
                items.iter_mut().any(|inner| set(inner, count, spacing_m))
            }
            _ => false,
        }
    }
    let mut rocket = serde_json::to_value(design("rocketpy-valetudo")).unwrap();
    assert!(
        set(&mut rocket, count, spacing_m),
        "the design has rail buttons"
    );
    serde_json::from_value(rocket).unwrap()
}

/// Every step's phase and the state it ends in.
#[derive(Default)]
struct Steps(Vec<(crate::Phase, f64, crate::State)>);

impl crate::Observer for Steps {
    fn step(&mut self, step: &dyn crate::FlightStep) -> Result<(), crate::SimError> {
        self.0
            .push((step.phase(), step.end_s(), step.state_at(step.end_s())));
        Ok(())
    }
}

/// The Valetudo's own rail (`validation/reports/tip-off.json`): 5.7 m at 84.7°.
fn valetudo_rail(friction_coefficient: f64) -> Rail {
    Rail {
        length_m: 5.7,
        azimuth_rad: 0.3,
        elevation_rad: 84.7_f64.to_radians(),
        roll_rad: 0.0,
        friction_coefficient,
    }
}

fn first_second(rocket: &hpr_design::Rocket, rail: Rail) -> Simulation {
    Simulation::new(
        rocket,
        "example",
        Environment::standard(site()).unwrap(),
        rail,
        FlightSettings {
            max_time_s: 1.0,
            ..FlightSettings::default()
        },
    )
    .unwrap()
}

#[test]
fn guides_name_the_guide_ahead_of_the_last_and_the_pivot() {
    let guides = |rocket: &hpr_design::Rocket| Guides::of(&rocket.assemble("example").unwrap());
    // Two buttons: the one ahead of the last is the first, and the pivot is the last one's
    // center, half a button ahead of its aft edge.
    let two = guides(&design("rocketpy-valetudo"));
    let diameter = 0.0113;
    assert_eq!(two.next_guide_station_m, two.first_guide_station_m);
    let last = two.last_guide_station_m.unwrap();
    assert!((two.pivot_station_m.unwrap() - (last - 0.5 * diameter)).abs() < 1e-12);
    assert_eq!(
        two.tip_off_travel_m(5.7),
        Some(two.first_guide_exit_travel_m(5.7))
    );
    assert!(two.tip_off_travel_m(5.7).unwrap() < two.exit_travel_m(5.7));
    // Three buttons 0.4 m apart: the one ahead of the last is the middle one, 0.4 m ahead.
    let three = guides(&with_buttons(3, 0.4));
    let first = three.first_guide_station_m.unwrap();
    assert!((three.last_guide_station_m.unwrap() - (first + 0.8)).abs() < 1e-12);
    assert!((three.next_guide_station_m.unwrap() - (first + 0.4)).abs() < 1e-12);
    assert!((three.exit_travel_m(5.7) - three.tip_off_travel_m(5.7).unwrap() - 0.4).abs() < 1e-12);
    // One button, or two at one station, hold the rocket until they leave: no such stretch.
    for one in [guides(&with_buttons(1, 0.0)), guides(&with_buttons(2, 0.0))] {
        assert_eq!(one.next_guide_station_m, None);
        assert_eq!(one.tip_off_travel_m(5.7), None);
        assert!(one.pivot_station_m.is_some());
    }
    // An older record without the two stations still reads, as a rocket with no such stretch.
    let old: Guides = serde_json::from_str(
        r#"{"aft_station_m":2.0,"first_guide_station_m":0.9,"last_guide_station_m":1.9}"#,
    )
    .unwrap();
    assert_eq!(
        (old.next_guide_station_m, old.pivot_station_m),
        (None, None)
    );
}

#[test]
fn tip_off_turns_the_rocket_about_its_last_guide_and_keeps_that_guide_on_the_rail() {
    let rocket = design("rocketpy-valetudo");
    for friction in [0.0, 0.3] {
        let rail = valetudo_rail(friction);
        let guided = first_second(&rocket, rail).without_tip_off();
        // The phase is the default; `with_tip_off` only undoes the opt-out.
        let tipping = first_second(&rocket, rail);
        assert!(tipping.tip_off() && !guided.tip_off());
        assert!(
            first_second(&rocket, rail)
                .without_tip_off()
                .with_tip_off()
                .tip_off()
        );
        let start = tipping.initial_state();
        let guides = tipping.guides();
        let pivot = DVec3::new(0.0, 0.0, -guides.pivot_station_m.unwrap());
        let along = rail.direction_enu();
        let pivot_start = start.point_enu_m(pivot);

        // Guided, as before: no phase of its own, and no turning at the exit.
        let mut steps = Steps::default();
        let straight = guided.run(&mut steps).unwrap();
        assert!(
            steps
                .0
                .iter()
                .all(|(phase, ..)| *phase != crate::Phase::TipOff)
        );
        let straight = straight.event(EventKind::RailExit).unwrap().sample;
        assert_eq!(straight.state.body_rate_rad_s, DVec3::ZERO);

        let mut steps = Steps::default();
        let result = tipping.run(&mut steps).unwrap();
        let exit = result.event(EventKind::RailExit).unwrap().sample;
        // The phase runs from where the forward button leaves to where the last one does.
        let travel = |state: &crate::State| (state.point_enu_m(pivot) - pivot_start).dot(along);
        let phases: Vec<crate::Phase> = steps.0.iter().map(|(phase, ..)| *phase).collect();
        let first = phases
            .iter()
            .position(|p| *p == crate::Phase::TipOff)
            .unwrap();
        let last = phases
            .iter()
            .rposition(|p| *p == crate::Phase::TipOff)
            .unwrap();
        assert!(
            phases[..first]
                .iter()
                .all(|p| matches!(p, crate::Phase::Pad | crate::Phase::Rail))
        );
        assert!(
            phases[first..=last]
                .iter()
                .all(|p| *p == crate::Phase::TipOff)
        );
        assert!(phases[last + 1..].iter().all(|p| *p == crate::Phase::Free));
        let before = &steps.0[first - 1].2;
        assert!(
            (travel(before) - guides.tip_off_travel_m(rail.length_m).unwrap()).abs() < 1e-6,
            "tip-off began {} m up the rail",
            travel(before)
        );
        assert_eq!(before.body_rate_rad_s, DVec3::ZERO);
        assert!((travel(&exit.state) - guides.exit_travel_m(rail.length_m)).abs() < 1e-6);
        // Through the phase the last guide keeps to the rail's line and the roll is held.
        for (_, _, state) in &steps.0[first..=last] {
            let moved = state.point_enu_m(pivot) - pivot_start;
            let across = moved - along * moved.dot(along);
            assert!(
                across.length() < 1e-9,
                "μ = {friction}: the guide is {across} off the rail"
            );
            assert_eq!(state.body_rate_rad_s.z, 0.0);
        }
        // It leaves turning nose-down, at the degree or two a second gravity gives it over the
        // 1.154 m between its buttons, its axis a few hundredths of a degree below the rail's.
        let axis = exit.state.unit_attitude().mul_vec3(DVec3::Z);
        let turning = exit
            .state
            .unit_attitude()
            .mul_vec3(exit.state.body_rate_rad_s.cross(DVec3::Z));
        assert!(turning.z < 0.0 && axis.z < along.z);
        let rate_deg_s = exit.state.body_rate_rad_s.length().to_degrees();
        assert!(
            (1.5..3.0).contains(&rate_deg_s),
            "μ = {friction}: {rate_deg_s} deg/s"
        );
        let off_deg = axis.dot(along).clamp(-1.0, 1.0).acos().to_degrees();
        assert!(
            (0.03..0.1).contains(&off_deg),
            "μ = {friction}: {off_deg} deg"
        );
        // The same flight twice is the same flight.
        let again = tipping.run(&mut ()).unwrap();
        assert_eq!(again.final_sample, result.final_sample);
    }
}

#[test]
fn tip_off_changes_nothing_for_a_rocket_with_one_guide_or_none_to_turn_it() {
    // One button: no stretch on a last guide alone, so the flight is the guided flight, bit for
    // bit.
    let one = with_buttons(1, 0.0);
    let rail = valetudo_rail(0.0);
    let guided = first_second(&one, rail)
        .without_tip_off()
        .run(&mut ())
        .unwrap();
    let mut steps = Steps::default();
    let asked = first_second(&one, rail).run(&mut steps).unwrap();
    assert!(
        steps
            .0
            .iter()
            .all(|(phase, ..)| *phase != crate::Phase::TipOff)
    );
    assert_eq!(asked.final_sample, guided.final_sample);
    assert_eq!(asked.events, guided.events);

    // Two buttons on a vertical rail in still air with no Earth rotation: nothing acts across
    // the rail, so the rocket pivots about nothing and leaves as straight as it was.
    let simulation = Simulation::new(
        &design("rocketpy-valetudo"),
        "example",
        crate::testing::analytic_environment(crate::testing::UniformAir::sea_level(), 9.806_65),
        Rail::vertical(5.7),
        FlightSettings {
            max_time_s: 1.0,
            ..FlightSettings::default()
        },
    )
    .unwrap()
    .with_tip_off();
    let mut steps = Steps::default();
    let result = simulation.run(&mut steps).unwrap();
    assert!(
        steps
            .0
            .iter()
            .any(|(phase, ..)| *phase == crate::Phase::TipOff)
    );
    let exit = result.event(EventKind::RailExit).unwrap().sample;
    assert!(exit.state.body_rate_rad_s.length() < 1e-12);
    let axis = exit.state.unit_attitude().mul_vec3(DVec3::Z);
    assert!((axis - DVec3::Z).length() < 1e-12);
}

#[test]
fn a_rocket_that_stops_on_its_last_guide_is_held_there() {
    // A rail far longer than the burn, 10° off the vertical: the rocket coasts to a stop on it.
    // Cut the rail so that the stop falls where only the last guide is still on it: the rocket
    // starts to pivot, stops, and is held where it stopped, its turning stopped with it.
    let rocket = design("rocketpy-valetudo");
    let leaning = |length_m: f64| Rail {
        length_m,
        azimuth_rad: 0.0,
        elevation_rad: 80.0_f64.to_radians(),
        roll_rad: 0.0,
        friction_coefficient: 0.0,
    };
    let fly = |rail: Rail, tip_off: bool| {
        let simulation = Simulation::new(
            &rocket,
            "example",
            Environment::standard(site()).unwrap(),
            rail,
            FlightSettings::default(),
        )
        .unwrap();
        let simulation = if tip_off {
            simulation
        } else {
            simulation.without_tip_off()
        };
        let start = simulation.initial_state();
        let mut steps = Steps::default();
        let result = simulation.run(&mut steps).unwrap();
        (simulation.guides(), start, steps, result)
    };
    let (guides, start, _, long) = fly(leaning(2000.0), false);
    assert_eq!(long.termination, Termination::StalledOnRail);
    let along = leaning(1.0).direction_enu();
    let stop_m = (long.final_sample.state.position_enu_m - start.position_enu_m).dot(along);
    // The stop midway between where the forward button and the last one would leave.
    let lead = guides.aft_station_m - guides.last_guide_station_m.unwrap();
    let between = guides.last_guide_station_m.unwrap() - guides.next_guide_station_m.unwrap();
    let rail = leaning(stop_m + lead + 0.5 * between);
    let (guides, start, steps, held) = fly(rail, true);
    assert!(guides.tip_off_travel_m(rail.length_m).unwrap() < stop_m);
    assert!(stop_m < guides.exit_travel_m(rail.length_m));
    assert_eq!(held.termination, Termination::StalledOnRail);
    assert!(held.event(EventKind::RailExit).is_none());
    assert!(
        steps
            .0
            .iter()
            .any(|(phase, ..)| *phase == crate::Phase::TipOff)
    );
    let state = held.final_sample.state;
    assert_eq!(state.velocity_enu_m_s, DVec3::ZERO);
    assert_eq!(state.body_rate_rad_s, DVec3::ZERO);
    // It turned nose-down before it stopped, and its last guide is still on the rail's line.
    let axis = state.unit_attitude().mul_vec3(DVec3::Z);
    assert!(axis.z < along.z);
    let pivot = DVec3::new(0.0, 0.0, -guides.pivot_station_m.unwrap());
    let moved = state.point_enu_m(pivot) - start.point_enu_m(pivot);
    assert!((moved - along * moved.dot(along)).length() < 1e-6);
    assert!(
        (moved.dot(along) - stop_m).abs() < 0.05,
        "{} vs {stop_m}",
        moved.dot(along)
    );
}

#[test]
fn a_rail_that_holds_only_the_last_guide_pivots_from_liftoff() {
    // A rail so short that the forward button starts above its top: the last guide holds the
    // rocket alone from the start, so it pivots from liftoff.
    let rocket = design("rocketpy-valetudo");
    let guides = Guides::of(&rocket.assemble("example").unwrap());
    let lead = guides.aft_station_m - guides.last_guide_station_m.unwrap();
    let rail = Rail {
        length_m: lead + 0.3,
        ..valetudo_rail(0.0)
    };
    assert!(guides.tip_off_travel_m(rail.length_m).unwrap() < 0.0);
    let mut steps = Steps::default();
    let result = first_second(&rocket, rail)
        .with_tip_off()
        .run(&mut steps)
        .unwrap();
    assert_eq!(
        result.event(EventKind::Liftoff).unwrap().sample.phase,
        crate::Phase::TipOff
    );
    assert!(
        steps
            .0
            .iter()
            .all(|(phase, ..)| *phase != crate::Phase::Rail)
    );
    let exit = result.event(EventKind::RailExit).unwrap().sample;
    assert!(exit.state.body_rate_rad_s.length() > 0.0);
}

#[test]
fn guides_within_a_micron_of_each_other_are_one_guide() {
    // Two rows of buttons at one nominal station can reach the layout through different sums
    // and land a few ulps apart. They leave the rail together, so they are one guide: no stretch
    // on a last guide alone, and the flight is the guided flight, bit for bit.
    let rail = valetudo_rail(0.0);
    let one = first_second(&with_buttons(2, 0.0), rail)
        .run(&mut ())
        .unwrap();
    for spacing_m in [1e-15, 1e-12, 1e-9, 0.9e-6] {
        let rocket = with_buttons(2, spacing_m);
        let guides = Guides::of(&rocket.assemble("example").unwrap());
        assert_eq!(guides.next_guide_station_m, None, "{spacing_m} m apart");
        assert_eq!(guides.tip_off_travel_m(rail.length_m), None);
        let mut steps = Steps::default();
        let asked = first_second(&rocket, rail)
            .with_tip_off()
            .run(&mut steps)
            .unwrap();
        assert!(
            steps
                .0
                .iter()
                .all(|(phase, ..)| *phase != crate::Phase::TipOff)
        );
        // The aft-most of the two is the guide that leaves last, at most a micron after two
        // buttons at one station would.
        let (exit, single) = (
            asked.event(EventKind::RailExit).unwrap().sample,
            one.event(EventKind::RailExit).unwrap().sample,
        );
        assert!((exit.time_s - single.time_s).abs() < 1e-6);
    }
    // Past the micron they are two, and the stretch between them is flown.
    let apart = Guides::of(&with_buttons(2, 2e-6).assemble("example").unwrap());
    let stretch =
        apart.exit_travel_m(rail.length_m) - apart.tip_off_travel_m(rail.length_m).unwrap();
    assert!((stretch - 2e-6).abs() < 1e-12, "{stretch}");
}

/// Valetudo with its two buttons, and a lug `length_m` long whose aft end is `aft_edge_m` aft of
/// the nose tip.
fn with_a_lug(aft_edge_m: f64, length_m: f64) -> hpr_design::Assembly {
    let mut assembly = design("rocketpy-valetudo").assemble("example").unwrap();
    let mut lug = assembly
        .layout
        .components
        .iter()
        .find(|c| matches!(c.part, Part::RailButton(_)))
        .unwrap()
        .clone();
    lug.part = serde_json::from_value(serde_json::json!({"launch_lug": {
        "length_m": length_m,
        "outer_radius_m": 0.004,
        "thickness_m": 0.0005,
        "material": {"name": "Paper", "density": {"kind": "bulk", "kg_m3": 600.0}}
    }}))
    .unwrap();
    lug.length_m = length_m;
    lug.fore_station_m = aft_edge_m - length_m;
    assembly.layout.components.push(lug);
    assembly
}

/// A rocket rides on its buttons or on its lugs, never both, so a design with both can't have a
/// lug stand in for the button that left the rail. Each instant is the earlier of the two kinds',
/// so neither speed off the rail reads above what the kind it flies on gives.
#[test]
fn a_design_with_lugs_and_buttons_counts_one_kind_at_a_time() {
    let buttons = Guides::of(&design("rocketpy-valetudo").assemble("example").unwrap());
    let (forward, aft) = (
        buttons.next_guide_station_m.unwrap(),
        buttons.last_guide_station_m.unwrap(),
    );
    // One lug between the buttons: it lets go before the aft button does, and the forward button
    // is still the one whose leaving frees the rocket. As one row, the lug would hold the rocket
    // with the aft button until the lug left, and the speed there would read high.
    let middle = 0.5 * (forward + aft);
    let between = Guides::of(&with_a_lug(middle, 0.05));
    assert_eq!(between.next_guide_station_m, Some(forward));
    assert!((between.last_guide_station_m.unwrap() - middle).abs() < 1e-12);
    assert!((between.pivot_station_m.unwrap() - (middle - 0.025)).abs() < 1e-12);
    // One lug behind both buttons, or on the aft one: the buttons let go first, as if alone.
    for behind in [aft + 0.1, aft] {
        let with = Guides::of(&with_a_lug(behind, 0.05));
        assert_eq!(with.next_guide_station_m, Some(forward));
        assert_eq!(with.last_guide_station_m, Some(aft));
        assert_eq!(with.pivot_station_m, buttons.pivot_station_m);
    }
    // One lug ahead of both buttons: a rocket on that lug alone is free as soon as it leaves.
    let ahead = Guides::of(&with_a_lug(forward - 0.1, 0.05));
    assert_eq!(ahead.next_guide_station_m, None);
    assert!((ahead.last_guide_station_m.unwrap() - (forward - 0.1)).abs() < 1e-12);
    // Two lugs between the buttons: the guide whose leaving frees the rocket is still the forward
    // button, further forward than the forward lug.
    let mut two = with_a_lug(middle, 0.05);
    let mut second = two.layout.components.last().unwrap().clone();
    second.fore_station_m += 0.1;
    two.layout.components.push(second);
    let two = Guides::of(&two);
    assert_eq!(two.next_guide_station_m, Some(forward));
    assert!((two.last_guide_station_m.unwrap() - (middle + 0.1)).abs() < 1e-12);
    // On any rail, neither instant comes later than the buttons' own.
    for with in [between, ahead, two] {
        assert!(with.exit_travel_m(3.0) <= buttons.exit_travel_m(3.0));
    }
}

#[test]
fn a_rail_exit_in_the_step_tip_off_begins_frees_the_rocket() {
    // No design gives guides a few ulps apart (they are one guide, above). If the last guide
    // leaving and tip-off beginning ever fall in one event step all the same, the exit wins: the
    // rocket is free, not held to the rail's line for the rest of the flight.
    let rocket = design("rocketpy-valetudo");
    let rail = valetudo_rail(0.0);
    let fly = |simulation: Simulation| {
        let mut steps = Steps::default();
        let result = simulation.run(&mut steps).unwrap();
        (steps, result)
    };
    let (_, guided) = fly(first_second(&rocket, rail).without_tip_off());
    for gap_m in [1e-15, 4e-16] {
        let simulation = first_second(&rocket, rail).with_tip_off();
        let mut guides = simulation.guides();
        let last = guides.last_guide_station_m.unwrap();
        guides.next_guide_station_m = Some(last - gap_m);
        let (steps, result) = fly(simulation.with_guides(guides));
        let phases: Vec<crate::Phase> = steps.0.iter().map(|(phase, ..)| *phase).collect();
        let exit = phases
            .iter()
            .position(|p| *p == crate::Phase::Free)
            .unwrap_or_else(|| panic!("{gap_m} m: the rocket never left the rail"));
        assert!(phases[exit..].iter().all(|p| *p == crate::Phase::Free));
        let tipping = phases
            .iter()
            .filter(|p| **p == crate::Phase::TipOff)
            .count();
        assert!(tipping <= 1, "{gap_m} m: {tipping} steps on the last guide");
        // It flies on as the guided rocket does: the same height after a second, to a micron.
        let (height, straight) = (
            result.final_sample.height_above_ground_m,
            guided.final_sample.height_above_ground_m,
        );
        assert!(
            (height - straight).abs() < 1e-6,
            "{gap_m} m: {height} m against {straight} m guided"
        );
        assert_eq!(result.events.len(), guided.events.len());
    }
}

#[test]
fn friction_too_large_for_the_last_guide_is_refused_by_name() {
    // With the rocket's axis turned off the rail's, friction on the guide turns the rocket,
    // which presses the guide harder. Past a coefficient there is no force that satisfies both,
    // and the phase refuses instead of dividing by nothing. A coefficient a rail can have is far
    // below it and is solved.
    let inertia = hpr_core::DMat3::from_diagonal(DVec3::new(5.0, 5.0, 0.05));
    let solve = |friction: f64| {
        pivot_motion(
            (10.0, DVec3::new(0.0, 0.0, -1.0), inertia),
            DVec3::ZERO,
            (DVec3::new(1.0, 0.0, 5.0), DVec3::new(0.0, 0.2, 0.0)),
            (
                DVec3::new(0.0, 0.0, -1.8),
                DVec3::new(0.3, 0.0, 1.0).normalize(),
            ),
            (friction, 1.0),
        )
    };
    assert!(solve(0.0).is_ok());
    assert!(solve(0.3).is_ok());
    match solve(1.0e3) {
        Err(crate::SimError::Domain { what, value }) => {
            assert!(what.contains("jams on its last guide"), "{what}");
            assert!(value <= 0.0, "{value}");
        }
        other => panic!("a jammed guide was solved: {other:?}"),
    }
}

/// Where a whole flight of `rocket` lands on `rail` in standard air with `wind_m_s` blowing from
/// the north (still air at zero), guided or with the tip-off phase: the final sample's position,
/// m east, north and up of the launch frame's origin.
fn landing(rocket: &hpr_design::Rocket, rail: Rail, wind_m_s: f64, tip_off: bool) -> DVec3 {
    let environment = Environment::standard(site())
        .unwrap()
        .with_wind(hpr_atmos::ConstantWind::new(wind_m_s, 0.0).unwrap());
    let simulation = Simulation::new(
        rocket,
        "example",
        environment,
        rail,
        FlightSettings {
            max_time_s: 6000.0,
            ..FlightSettings::default()
        },
    )
    .unwrap();
    let simulation = if tip_off {
        simulation
    } else {
        simulation.without_tip_off()
    };
    let result = simulation.run(&mut ()).unwrap();
    assert_eq!(result.termination, Termination::GroundHit);
    result.final_sample.state.position_enu_m
}

#[test]
fn without_tip_off_a_landing_point_errs_nearer_the_pad_on_a_tilted_rail_in_still_air() {
    // M1.14b14 (ADR-363, ADR-364): which way leaving the phase out moves a landing point, on a
    // tilted rail in still air. On the Valetudo's own rail, 5.3 degrees off vertical, gravity's
    // moment about the last guide turns the rocket nose-down, toward the rail's heading, while
    // that guide alone holds it; with the phase it leaves pointing lower and lands farther
    // downrange. Guided, it leaves along the rail and lands nearer the pad: 48 to 49.5 m short
    // along the heading, and nearer the pad by distance too.
    let rocket = design("rocketpy-valetudo");
    let rail = valetudo_rail(0.0);
    let guided = landing(&rocket, rail, 0.0, false);
    let tipped = landing(&rocket, rail, 0.0, true);
    let heading = DVec3::new(rail.azimuth_rad.sin(), rail.azimuth_rad.cos(), 0.0);
    let short_m = (tipped - guided).dot(heading);
    assert!(
        (48.0..49.5).contains(&short_m),
        "guided lands {short_m:.2} m short of the flight with the phase along the heading"
    );
    let from_pad = |p: DVec3| p.x.hypot(p.y);
    assert!(from_pad(guided) < from_pad(tipped) - 40.0);
}

#[test]
fn without_tip_off_a_landing_point_errs_farther_from_the_pad_on_a_vertical_rail_in_a_crosswind() {
    // The other way (ADR-364): on a vertical rail gravity has no moment about the last guide,
    // and only the wind turns the rocket there. In a 5 m/s (11 mph) wind the guided Valetudo
    // lands 26.5 to 28 m farther from the pad than the one with the phase. Which way leaving
    // the phase out errs depends on the rail's tilt and the wind.
    let rocket = design("rocketpy-valetudo");
    let rail = Rail::vertical(5.7);
    let from_pad = |p: DVec3| p.x.hypot(p.y);
    let guided = from_pad(landing(&rocket, rail, 5.0, false));
    let tipped = from_pad(landing(&rocket, rail, 5.0, true));
    let farther_m = guided - tipped;
    assert!(
        (26.5..28.0).contains(&farther_m),
        "guided lands {farther_m:.2} m farther from the pad than the flight with the phase"
    );
}

/// IREC's own example of the travel its minimum counts (Design, Test, & Evaluation Guide 2026
/// v1.1, §5.3.2 and its footnote 5, p. 12): two buttons 1 ft and 4 ft from the bottom of the
/// rocket on a 17 ft rail leave "17 - 4 = 13 feet". The last button leaves at 16 ft, so at a steady
/// acceleration the speed there is higher by the square root of 16/13, 11%.
#[test]
fn one_guide_is_left_at_irecs_effective_rail_length() {
    const FOOT_M: f64 = 0.3048;
    let length_m = 8.0 * FOOT_M;
    let guides = Guides {
        aft_station_m: length_m,
        first_guide_station_m: Some(length_m - 4.0 * FOOT_M),
        last_guide_station_m: Some(length_m - FOOT_M),
        next_guide_station_m: Some(length_m - 4.0 * FOOT_M),
        pivot_station_m: Some(length_m - FOOT_M),
    };
    let rail_m = 17.0 * FOOT_M;
    assert!((guides.tip_off_travel_m(rail_m).unwrap() - 13.0 * FOOT_M).abs() < 1e-12);
    assert!((guides.exit_travel_m(rail_m) - 16.0 * FOOT_M).abs() < 1e-12);
}

/// The speed with one guide left, which IREC's and EuRoC's minimums count, is kept beside the rail
/// exit's and is the lower of the two. Its sizes come from outside this crate:
///
/// - RocketPy 1.13.0 flies the Valetudo off its 5.7 m rail leaning 84.7° at 20.0658 m/s, at
///   0.4557 s, as the forward button leaves (its `out_of_rail_velocity`, the reference of the
///   validation case `flight-valetudo`).
/// - Off a vertical 3 m rail, a hand integration of the K400C's thrust curve against the weight
///   (9.667 kg at liftoff, 1.409 kg of propellant spent with the impulse, no drag) gives 12.56 m/s
///   after 1.758 m of travel and 16.20 m/s after 2.912 m. It leaves out the center of mass's slide
///   forward as propellant burns, about 0.03 m/s, which the 0.5% allows for.
#[test]
fn the_speed_with_one_guide_left_is_kept_beside_the_rail_exits() {
    let rocket = design("rocketpy-valetudo");
    let speeds = |sim: &Simulation| {
        let mut metrics = crate::metrics::FlightMetrics::new();
        let result = sim.run(&mut metrics).unwrap();
        let summary = metrics.summary(&result, sim.environment()).unwrap();
        (
            summary.tip_off_speed_m_s,
            summary.rail_exit_speed_m_s.unwrap(),
        )
    };
    let (one_left, exit) = speeds(&first_second(&rocket, valetudo_rail(0.0)));
    let one_left = one_left.unwrap();
    assert!(
        (one_left.value / 20.0658 - 1.0).abs() < 0.005,
        "{one_left:?}"
    );
    assert!((one_left.time_s - 0.4557).abs() < 0.005, "{one_left:?}");
    assert!(one_left.value < exit.value && one_left.time_s < exit.time_s);

    let short = Rail {
        length_m: 3.0,
        ..Rail::vertical(3.0)
    };
    let (one_left, exit) = speeds(&first_second(&rocket, short));
    let one_left = one_left.unwrap();
    assert!((one_left.value / 12.56 - 1.0).abs() < 0.005, "{one_left:?}");
    assert!((exit.value / 16.20 - 1.0).abs() < 0.005, "{exit:?}");
    // The printed rail-exit speed alone would read 29% above what the rule counts.
    assert!((exit.value / one_left.value - 1.290).abs() < 0.01);

    // Three buttons: the rocket is held until one is left, so the middle one's exit counts, not
    // the forward one's.
    let guides = first_second(&rocket, short).guides();
    let (first, last) = (
        guides.first_guide_station_m.unwrap(),
        guides.last_guide_station_m.unwrap(),
    );
    let middle = Guides {
        next_guide_station_m: Some(0.5 * (first + last)),
        ..guides
    };
    let (three, _) = speeds(&first_second(&rocket, short).with_guides(middle));
    assert!(three.unwrap().value > one_left.value);

    // A forward guide above the top of a short rail: one guide holds the rocket from the start, so
    // the speed is liftoff's. The airframe is at rest, and only the center of mass slides forward
    // in it as propellant burns. By hand, 1.56 ms into the burn: the curve's 73.4 N of its
    // 1307.3 N·s burns 0.0790 kg/s of the 1.409 kg of propellant, which sits 0.516 m behind the
    // center of mass of a 9.667 kg rocket, so it slides at 0.0790 * 0.516 / 9.667 = 0.00422 m/s.
    let above = Rail::vertical(1.0);
    let sim = first_second(&rocket, above);
    assert!(sim.guides().tip_off_travel_m(above.length_m).unwrap() < 0.0);
    let (held, exit) = speeds(&sim);
    let held = held.unwrap();
    assert!((held.time_s - 0.00156).abs() < 1e-5, "{held:?}");
    assert!((held.value - 0.00422).abs() < 1e-5, "{held:?}");
    assert!(exit.value > 1.0, "{exit:?}");

    // One guide alone, or the rocket held straight to its last one, has no such instant.
    let single = Guides {
        first_guide_station_m: guides.last_guide_station_m,
        next_guide_station_m: None,
        ..guides
    };
    assert_eq!(
        speeds(&first_second(&rocket, short).with_guides(single)).0,
        None
    );
    assert_eq!(
        speeds(&first_second(&rocket, short).without_tip_off()).0,
        None
    );
}
