//! A log against its launch's flight ([`crate::compare`]): M10.2b1.

use hpr_design::{Ignition, Part};
use hpr_flightdata::ghost::{Ghost, Input, UpFrom};
use hpr_flightdata::readings;
use hpr_forensics::residuals::{self, HeightKind};

use super::fit::{Tail, logged, shaped};
use super::{built, by_hand, environment, parachute, two_stage_design};
use crate::compare::{self, GhostRefused, LogComparison, Refused, Said};
use crate::{
    Device, DeviceDrag, FinCrossSection, Flight, FlightBuilder, NoseShape, Rocket, Trigger,
};

fn numbers(compared: &LogComparison) -> Vec<u32> {
    compared
        .issue_warnings
        .iter()
        .map(hpr_sim::issues::IssueWarning::number)
        .collect()
}

/// ADR-163 §4's list, each issue on a comparison whose flight meets its condition (M10.2b1): #67,
/// #68, #70, #72 and #222 on an ogive nose, airfoil fins and a steep boattail past Mach 1; #121
/// on a conical tip steeper than 30°; #120 on a lip longer than its boattail's drop; #87
/// on a step in radius; #172 on every one. A subsonic flight's comparison carries none of the
/// other eight, whose conditions are speeds it never reached and shapes it doesn't have.
#[test]
fn a_comparison_carries_each_warning_its_flight_meets() {
    let environment = environment();
    let ogive = NoseShape::Ogive { radius_ratio: 1.0 };
    let rounded = FinCrossSection::Rounded;
    let compared = |rocket: &Rocket| {
        let launch = Flight::builder(rocket, &environment, 1.8);
        let log = logged(&launch, 1.0, false);
        let read = readings::read(&log);
        compare::compare(&launch, &log, &read, Some(HeightKind::Geometric)).unwrap()
    };
    let sharp_rocket = shaped(ogive, 0.25, FinCrossSection::Airfoil, Tail::SteepBoattail);
    let sharp = compared(&sharp_rocket);
    assert!(sharp.max_mach.unwrap() > 1.2);
    let steep_tip = compared(&shaped(NoseShape::Conical {}, 0.045, rounded, Tail::Plain));
    let lip = compared(&shaped(ogive, 0.25, rounded, Tail::LongLip));
    let step = compared(&shaped(ogive, 0.25, rounded, Tail::Step));
    // In `hpr_sim::issues`' order: the drag's, then the stability's and the flight path's. Every
    // flight that leaves the rail meets #2134, and one past Mach 0.4 #2137; one past Mach 1.2 #2140 for
    // its marched nose, and past Mach 1.4 #2139. Those off the list (#73, #18, #1290, #1198, #106, #681 for
    // the boattail the method marches past its join, and #1020 for each center of pressure, which passes its
    // fins' leading edge between Mach 1 and 1.25) are the same flight's.
    assert_eq!(
        numbers(&sharp),
        [
            67, 68, 70, 72, 222, 73, 858, 69, 706, 1513, 18, 913, 1572, 741, 756, 1038, 1264, 1020,
            172, 1290, 1198, 681, 2139, 2140, 1201, 2134, 106, 2137, 1521, 1019
        ]
    );
    assert_eq!(
        numbers(&steep_tip),
        [
            67, 68, 70, 858, 69, 1513, 18, 913, 741, 756, 1038, 1264, 1020, 121, 172, 1290, 1198,
            2140, 1201, 2134, 106, 2137, 1521, 1019
        ]
    );
    assert_eq!(
        numbers(&lip),
        [
            67, 68, 70, 222, 858, 69, 706, 1513, 18, 913, 741, 756, 1038, 1264, 1020, 120, 172,
            1290, 1198, 681, 2139, 2140, 1201, 2134, 106, 2137, 1521, 1019
        ]
    );
    // The step's drag and the steep tip's keep those two under the Mach number #2139 starts past.
    let starts_past = hpr_sim::issues::MARCHED_CP_MACH;
    for (run, past) in [
        (&sharp, true),
        (&lip, true),
        (&step, false),
        (&steep_tip, false),
    ] {
        assert_eq!(
            run.max_mach.unwrap() > starts_past,
            past,
            "{:?}",
            run.max_mach
        );
    }
    assert_eq!(
        numbers(&step),
        [
            67, 68, 70, 72, 222, 73, 858, 69, 706, 1513, 864, 18, 913, 1572, 741, 756, 1038, 1264,
            1020, 87, 172, 1290, 1198, 681, 2140, 1201, 2134, 106, 2137, 1521, 1019
        ]
    );
    // Each of the list's nine is carried by one of them, with its own message. So are the four of
    // M10.2b13's drag issues these shapes meet: the fins' edges and junction, the step and the
    // base behind a boattail; and M10.2b14's four: the ogive's, the base rule's, the whole drag
    // faster than sound and the top Mach number's; and M10.2b18's #1201, as none of these rockets
    // has a rail button or a launch lug.
    let all = [&sharp, &steep_tip, &lip, &step];
    for number in [
        87, 120, 121, 222, 172, 67, 70, 72, 68, 858, 69, 864, 1572, 706, 913, 1513, 1019, 1201,
    ] {
        let carrier = all
            .iter()
            .find(|compared| numbers(compared).contains(&number))
            .unwrap_or_else(|| panic!("no comparison carries #{number}"));
        let warning = carrier
            .issue_warnings
            .iter()
            .find(|warning| warning.number() == number)
            .unwrap();
        assert!(
            warning.message().starts_with(&format!("issue #{number}: ")),
            "{}",
            warning.message()
        );
    }
    // The warnings, the top Mach number and the apogee's time are those of the same launch
    // flown plainly.
    let flown = Flight::builder(&sharp_rocket, &environment, 1.8)
        .fly()
        .unwrap();
    assert_eq!(sharp.issue_warnings, flown.issue_warnings());
    assert_eq!(sharp.max_mach, flown.max_mach());
    assert_eq!(sharp.apogee_time_s, flown.apogee_time_s());

    // The other side: a flight that stays under Mach 0.58, with a plain tail and a shallow nose,
    // carries its fins' #858 and #69, friction's #18, the base rule's #913, the parachute's #741
    // and #756, the motor's #1264, the margin's #172, the rail's #1201 and the top Mach number's
    // #1019, and none of the list's other eight nor the supersonic #706 and #1513.
    let slow = compared(&built());
    assert!(slow.max_mach.unwrap() < 0.58);
    assert_eq!(
        numbers(&slow),
        [
            858, 69, 18, 913, 741, 756, 1038, 1264, 172, 1201, 2134, 2137, 1521, 1019
        ]
    );
    for number in [87, 120, 121, 222, 67, 70, 72, 68, 706, 1513] {
        assert!(!numbers(&slow).contains(&number), "#{number}");
    }
}

/// Carrying the warnings changes no residual: the comparison is the one
/// [`hpr_forensics::residuals::compare`] gives for the same track.
#[test]
fn a_comparison_is_the_residuals_of_the_same_track() {
    let environment = environment();
    let rocket = built();
    let launch = Flight::builder(&rocket, &environment, 1.8);
    let log = logged(&launch, 1.0, false);
    let read = readings::read(&log);
    let flown = compare::fly(&launch).unwrap();
    let climbed = Some(HeightKind::Geometric);
    let compared = flown.against(&log, &read, climbed).unwrap();
    let plain = residuals::compare(&log, &read, flown.simulated(), climbed).unwrap();
    assert_eq!(compared.comparison, plain);
    assert_eq!(
        compared,
        compare::compare(&launch, &log, &read, climbed).unwrap()
    );
    // The comparison compares something: both phases of the flight hold samples.
    let phases = &compared.comparison.height_m.phases;
    assert!(
        phases.len() >= 2 && phases.iter().all(|phase| phase.samples > 100),
        "{phases:?}"
    );
}

/// What can't be compared is refused with its cause: a launch that can't be flown as the
/// flight's own error, a log with no liftoff as the residuals'.
#[test]
fn a_comparison_that_cant_be_made_is_refused() {
    let environment = environment();
    let rocket = built();
    let launch = Flight::builder(&rocket, &environment, 1.8);
    let log = logged(&launch, 1.0, false);
    let read = readings::read(&log);
    let leaning = Flight::builder(&rocket, &environment, 1.8).inclination_deg(0.0);
    assert!(matches!(
        compare::compare(&leaning, &log, &read, None),
        Err(Refused::Flight(crate::Error::Domain { .. }))
    ));
    // A log that never leaves the pad: its first 5 s.
    let mut on_the_pad = log.clone();
    let kept = on_the_pad.time_s.iter().filter(|&&t| t < 5.0).count();
    on_the_pad.time_s.truncate(kept);
    on_the_pad.altitude_m.truncate(kept);
    let read = readings::read(&on_the_pad);
    assert!(matches!(
        compare::compare(&launch, &on_the_pad, &read, None),
        Err(Refused::Residuals(residuals::ResidualsError::LogLiftoff(_)))
    ));
}

/// #1091: a flight goes into its log's ghost file as one more track, marked as simulated. The file
/// says what the design as flown leaves out: a recovery, or the stage it drops. A rocket unstable
/// under power isn't drawn: its path is no prediction.
#[test]
fn a_ghost_holds_the_flight_and_says_what_it_leaves_out() {
    let environment = environment();
    let laid = |launch: &FlightBuilder<'_>| -> Result<Ghost, GhostRefused> {
        let log = logged(launch, 1.0, true);
        let read = readings::read(&log);
        let input = Input {
            name: "log.csv",
            log: &log,
            read: &read,
        };
        let said = Said {
            name: "own.hpr",
            design: "own.hpr, its one motor",
            air: "calm air",
            height_given: true,
        };
        let climbed = Some(HeightKind::Geometric);
        compare::fly(launch)
            .unwrap()
            .ghost(&[input], None, &said, climbed)
    };
    let assumed = |ghost: &Ghost| {
        let [log, flight] = &ghost.tracks[..] else {
            panic!("{} tracks", ghost.tracks.len());
        };
        assert!(log.simulated.is_none());
        assert_eq!(flight.name, "own.hpr (simulated)");
        let simulated = flight.simulated.as_ref().unwrap();
        assert_eq!(simulated.design, "own.hpr, its one motor");
        assert_eq!(
            simulated.flown_in,
            "calm air, from 32.99000° N, 106.97000° W, 1400 m above sea level, off a 1.80 m rail \
             at 90.0° above the horizon"
        );
        assert_eq!(simulated.beside, "log.csv");
        simulated.assumed.clone()
    };

    // With its parachute there is nothing to say.
    let rocket = built();
    let ghost = laid(&Flight::builder(&rocket, &environment, 1.8)).unwrap();
    assert!(assumed(&ghost).is_empty(), "{:?}", assumed(&ghost));
    let simulated = ghost.tracks[1].simulated.as_ref().unwrap();
    assert!(simulated.cautions.is_empty(), "{:?}", simulated.cautions);
    // The height is the one stated, and the site's place is the log's fixes'.
    assert_eq!(ghost.tracks[1].up_from, UpFrom::SimulatedHeight);
    assert!((ghost.pad.latitude_deg.unwrap() - 32.99).abs() < 1e-9);

    // A leaning rail says which way.
    let leaning = Flight::builder(&rocket, &environment, 1.8)
        .inclination_deg(85.0)
        .heading_deg(-90.0);
    let ghost = laid(&leaning).unwrap();
    let flown_in = &ghost.tracks[1].simulated.as_ref().unwrap().flown_in;
    assert!(
        flown_in.ends_with("at 85.0° above the horizon toward 270°"),
        "{flown_in}"
    );

    // Without one, it falls.
    let bare = Rocket::from_design(by_hand(), "h54").unwrap();
    let ghost = laid(&Flight::builder(&bare, &environment, 1.8)).unwrap();
    let said = assumed(&ghost);
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(said[0].contains("opens no parachute"), "{said:?}");
    // It points where the simulator has it all the way down.
    let attitudes = ghost.tracks[1].attitude_wxyz.as_ref().unwrap();
    assert!(attitudes.iter().all(Option::is_some));

    // A stack that comes apart is followed with its uppermost part.
    let (design, id) = two_stage_design(Ignition::Separation { delay_s: 0.2 }, true);
    let mut stack = Rocket::from_design(design, &id).unwrap();
    let mut main = parachute();
    main.trigger = Trigger::Apogee;
    stack.add_parachute(main);
    let area = DeviceDrag::DragArea { cd_s_m2: 0.05 };
    let booster = Device::new("booster", area, Trigger::Time { time_s: 0.0 }).on_body(1);
    stack.add_parachute(booster.clone());
    let split = hpr_sim::Separation::new(Trigger::Time { time_s: 5.0 }, 0);
    let ghost = laid(&Flight::builder(&stack, &environment, 1.8).separation(split)).unwrap();
    let said = assumed(&ghost);
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(said[0].contains("follows its uppermost part"), "{said:?}");

    // One with no motor left to burn ends where it comes apart, and the file says that instead.
    let (design, id) = two_stage_design(Ignition::Never, true);
    let mut spent = Rocket::from_design(design, &id).unwrap();
    let mut main = parachute();
    main.trigger = Trigger::Apogee;
    spent.add_parachute(main);
    spent.add_parachute(booster);
    let split = hpr_sim::Separation::new(Trigger::Apogee, 0);
    let ghost = laid(&Flight::builder(&spent, &environment, 1.8).separation(split)).unwrap();
    // The invented log ends there too, so its liftoff may be withheld and that said first.
    let said = assumed(&ghost);
    assert!(
        said.last().unwrap().contains("the track ends there"),
        "{said:?}"
    );
    // It gets faster than the speeds hpr's stability is checked to, which is a caution.
    let cautions = &ghost.tracks[1].simulated.as_ref().unwrap().cautions;
    assert_eq!(cautions.len(), 1, "{cautions:?}");
    assert!(
        cautions[0].starts_with("The simulated flight reaches Mach ") && cautions[0].ends_with('.'),
        "{cautions:?}"
    );

    // A tumbling descent is no parachute's: the attitude isn't known in it, and the file says how
    // it comes down.
    let mut tumbling = Rocket::from_design(by_hand(), "h54").unwrap();
    let drag = DeviceDrag::tumbling(&tumbling.assemble().unwrap()).unwrap();
    tumbling.add_parachute(Device::new("tumble", drag, Trigger::Apogee));
    let ghost = laid(&Flight::builder(&tumbling, &environment, 1.8)).unwrap();
    let said = assumed(&ghost);
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(said[0].ends_with("tumbles to the ground."), "{said:?}");
    let attitudes = ghost.tracks[1].attitude_wxyz.as_ref().unwrap();
    assert!(attitudes.last().unwrap().is_none());

    // Its fins off, it is unstable under power.
    let mut finless = by_hand();
    finless.stages[0].components[1]
        .children
        .retain(|child| !matches!(child.part, Part::FinSet(_)));
    let mut finless = Rocket::from_design(finless, "h54").unwrap();
    finless.add_parachute(parachute());
    let refused = laid(&Flight::builder(&finless, &environment, 1.8));
    assert!(
        matches!(refused, Err(GhostRefused::Unstable)),
        "{refused:?}"
    );
}
