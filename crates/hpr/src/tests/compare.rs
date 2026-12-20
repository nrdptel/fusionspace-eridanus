//! A log against its launch's flight ([`crate::compare`]): M10.2b1.

use hpr_flightdata::readings;
use hpr_forensics::residuals::{self, HeightKind};

use super::fit::{Tail, logged, shaped};
use super::{built, environment};
use crate::compare::{self, LogComparison, Refused};
use crate::{FinCrossSection, Flight, NoseShape, Rocket};

fn numbers(compared: &LogComparison) -> Vec<u32> {
    compared
        .issue_warnings
        .iter()
        .map(hpr_sim::issues::IssueWarning::number)
        .collect()
}

/// ADR-163 §4's list, each issue on a comparison whose flight meets its condition (M10.2b1): #67,
/// #68, #70, #72 and #222 on an ogive nose, airfoil fins and a steep boattail past Mach 1; #121
/// on a conical tip past the cone tables' 30°; #120 on a lip longer than its boattail's drop; #87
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
    // flight that leaves the rail meets #2134, and one past Mach 0.4 #2137; one whose motor's
    // delay fires a device #1813; the supersonic one #2139 and #2140 for its marched nose. Those
    // off the list (#73, #18, #1290, #1198, #106, #681 for the boattail the method marches past
    // its join, and #1020 for the steep tip's center of pressure, which passes a tenth of its
    // fins' root chord behind their leading edge near Mach 1.2) are the same flight's.
    assert_eq!(
        numbers(&sharp),
        [
            67, 68, 70, 72, 222, 73, 858, 69, 706, 1513, 18, 913, 1572, 741, 756, 1038, 1264, 172,
            1290, 1198, 681, 2139, 2140, 1201, 2134, 106, 2137, 1521, 1019
        ]
    );
    assert_eq!(
        numbers(&steep_tip),
        [
            67, 68, 70, 858, 69, 1513, 18, 913, 741, 756, 1038, 1264, 1020, 121, 172, 1290, 1198,
            1201, 2134, 2137, 1521, 1019
        ]
    );
    assert_eq!(
        numbers(&lip),
        [
            67, 68, 70, 222, 858, 69, 706, 1513, 18, 913, 741, 756, 1038, 1264, 120, 172, 1290,
            1198, 1201, 2134, 2137, 1521, 1019
        ]
    );
    assert_eq!(
        numbers(&step),
        [
            67, 68, 70, 72, 222, 73, 858, 69, 706, 1513, 864, 18, 913, 1572, 741, 756, 1038, 1264,
            87, 172, 1290, 1198, 1201, 2134, 2137, 1521, 1019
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
            858, 69, 18, 913, 1813, 741, 756, 1038, 1264, 172, 1201, 2134, 2137, 1521, 1019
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
