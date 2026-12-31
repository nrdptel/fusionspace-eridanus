//! Cautions to show beside a flight's figures, in words, that `hpr sim` prints and a flight request's
//! report ([`crate::request`]) carries: one wording, whichever way the flight is flown.
//!
//! They change no number. Each names what a flight leaves out or takes for granted, and which way
//! that moves a figure where it is known. The figures in them are the research notes'.
//!
//! The flight's own issue warnings and envelope flags are elsewhere
//! ([`Flight::issue_warnings`], [`Flight::envelope_flags`]).

use hpr_design::{Ignition, PlacedMotor};
use hpr_motor::{Delay, Propellant, SolidMotor};
use hpr_sim::{Device, EventKind, Separation, Trigger};

use crate::flight::Flight;

/// How long after apogee the first recovery device may open for the landing to count as braked,
/// s. Within it the rocket has fallen under 5 m (`g t²/2`) and is slower than 10 m/s, so the
/// unbraked fall, on aerodynamics that hold only at small angles of attack, has little to act on.
/// Later than that, the landing and every peak before the opening keep their caveat.
pub const BRAKED_WITHIN_S: f64 = 1.0;

/// What a wind given at one speed for every height leaves out. Its figures are medians of one
/// dual-deploy descent's drift from a reading flown at every height, against the drift in the measured profile, by site group, at open-land
/// sites; hours are local daylight time, each named by its start:
///
/// - a 2 m reading: 34–51% short from 12 to 16 h and 49–59% at 9 h
///   (`docs/research/launch-hour-wind-profiles-by-hour.md` §4);
/// - a 10 m reading: 22–37% short from 12 to 16 h, 1 − 1/R for the drift ratio R = 1.28–1.58
///   (the same note's summary).
///
/// Each is for April to September with 3 m/s or more at 10 m (the note's method). Desert shrub
/// falls inside the first range (`docs/research/playa-wind-step.md` §6). A clay
/// playa's figure, 15–40%, is lower and not quoted: said of other fields, it understates the
/// shortfall.
pub const ONE_HEIGHT_WIND: &str = "the wind is flown at one speed at every height, but by \
     day it blows harder aloft than at the field. Measured over open land, a handheld reading near \
     2 m (6.6 ft) flown so puts a dual-deploy descent's drift 34% to 51% short from noon to 5 p.m. \
     From 9 to 10 a.m. it is 49% to 59% short. A 10 m (33 ft) reading, as airports report, puts it \
     22% to 37% short from noon to 5 p.m. These are the sites' medians from April to September, \
     with 3 m/s (7 mph) or more at 10 m (33 ft)";

/// What a design flies without: the parts its file holds that HPR Sim keeps aside.
pub const KEPT_ASIDE: &str = "the file has parts HPR Sim keeps aside instead of flying, such as a \
     parallel stage: the rocket flown is the rest of it";

/// What the note says. Its ranges are the two research notes' tables of the pad margin's error,
/// by motor family, rounded to a hundredth of a caliber; a test in `hpr-cli` reads them from the
/// tables.
pub const MID_LENGTH_NOTE: &str = "the static margin takes the motor's center of mass at \
     its mid-length, full or spent, as only its catalog data are known. A parts model of \
     commercial motors puts it aft on most (no measured center of mass turned up), so the margin \
     on the pad reads high. Its central values: 0.02 to 0.07 calibers high for full-length 54 to \
     98 mm motors on public kits, and 0.01 to 0.06 for AeroTech's standard 98 mm reloads. Its \
     enlarged nozzle reads 0.03 to 0.14, and a Cesaroni reload in a longer case 0.03 to 0.30. A \
     full Cesaroni 75 or 98 mm case reads 0 to 0.04 calibers low on the pad, but a spent Pro98 \
     one up to 0.09 high. Unpublished masses widen one motor's pad range to 0.06 low \
     through 0.16 high. https://hpr.fusionspace.co/physics/motor.html#which-way-the-mid-length-center-errs";

/// Whether `motor` holds its center of mass at mid-length, as the envelope default lays it out:
/// a solid propellant column centered on its own length, and the dry mass centered at the same
/// station. Any other layout, a design's grains or a dry mass placed elsewhere, is the design's
/// own statement and gets no note.
#[must_use]
pub fn at_mid_length(motor: &SolidMotor) -> bool {
    match motor.propellant() {
        Propellant::Column(column) => {
            column.inner_radius_m == 0.0
                && column.center_m == 0.5 * column.length_m
                && motor.dry().cg_m == column.center_m
        }
        _ => false,
    }
}

/// A note for each motor whose ejection charge fires in `flight` with nothing set to it (#1274).
/// A charge is heard when a device or split in `devices` and `separations`, or a motor's
/// ignition, set to a charge or a burnout of a motor of its stage fires at the charge's own
/// instant: a `.ork` file's `ejection` opens at its stage's first charge, an `ejectioncharge`
/// split or ignition comes with the charge, and a cluster's motors of one delay fire together. One
/// set later than the charge, as a `burnout` split with a longer delay, leaves it unheard: the
/// charge comes first.
///
/// HPR Sim flies only the charges something is set to, so the note names the motor, its delay and
/// when its charge fires: against the apogee, or, in a stage already dropped, against that
/// stage's separation. A motor plugged, with no delay in seconds, failing or never lit (`placed`,
/// the flight's motors) has no charge to note; motors with one designation and charge time are
/// noted once.
#[must_use]
pub fn unheard_charges(
    placed: &[PlacedMotor],
    devices: &[Device],
    separations: &[Separation],
    flight: &Flight,
) -> Vec<String> {
    let events = &flight.result().events;
    let ignition_s = |index: usize| match placed.get(index)?.mounted.ignition {
        Ignition::Launch => Some(0.0),
        _ => events
            .iter()
            .find(|event| event.kind == EventKind::Ignition(index))
            .map(|event| event.sample.time_s),
    };
    let burnout_s =
        |index: usize| Some(ignition_s(index)? + placed.get(index)?.mounted.motor.burnout_time_s());
    let fires_s = |index: usize| match placed.get(index)?.mounted.delay {
        Some(Delay::Seconds(delay_s)) => {
            let motor = &placed.get(index)?.mounted.motor;
            Some(burnout_s(index)? + motor.charge_after_burnout_s(delay_s))
        }
        _ => None,
    };
    // Each instant something is set to a charge or a burnout, with the stage of the motor it is
    // set to.
    let set_to: Vec<(usize, f64)> = devices
        .iter()
        .map(|device| device.trigger)
        .chain(separations.iter().map(|separation| separation.trigger))
        .filter_map(|trigger| match trigger {
            Trigger::MotorDelay { motor } => Some((placed.get(motor)?.stage, fires_s(motor)?)),
            Trigger::Burnout { motor, delay_s } => {
                Some((placed.get(motor)?.stage, burnout_s(motor)? + delay_s))
            }
            _ => None,
        })
        .chain(placed.iter().filter_map(|lit| {
            let Ignition::Burnout { mount, delay_s } = &lit.mounted.ignition else {
                return None;
            };
            let from = placed
                .iter()
                .position(|motor| &motor.mounted.mount == mount)?;
            Some((placed[from].stage, burnout_s(from)? + delay_s))
        }))
        .collect();
    // When each stage left the stack: the k-th separation event is `separations[k]`'s, and it
    // drops every stage after its `after_stage`.
    let separated_s: Vec<f64> = events
        .iter()
        .filter(|event| event.kind == EventKind::Separation)
        .map(|event| event.sample.time_s)
        .collect();
    let dropped_s = |stage: usize| {
        separations
            .iter()
            .zip(&separated_s)
            .filter(|(separation, _)| separation.after_stage < stage)
            .map(|(_, &time_s)| time_s)
            .reduce(f64::min)
    };
    let apogee_s = flight.apogee_time_s();
    let mut notes: Vec<String> = Vec::new();
    for (index, motor) in placed.iter().enumerate() {
        let (Some(Delay::Seconds(delay_s)), Some(fires_s)) = (motor.mounted.delay, fires_s(index))
        else {
            continue;
        };
        let heard = set_to
            .iter()
            .any(|&(stage, time_s)| stage == motor.stage && (time_s - fires_s).abs() <= 1e-9);
        if motor.fails || heard {
            continue;
        }
        let (against, climbing) = match (dropped_s(motor.stage), apogee_s) {
            (Some(dropped_s), _) if dropped_s < fires_s => (
                format!(", after its stage was dropped at {dropped_s:.2} s"),
                false,
            ),
            (_, Some(apogee_s)) if (fires_s - apogee_s).abs() < 0.005 => {
                (", at apogee".to_owned(), false)
            }
            (_, Some(apogee_s)) if fires_s < apogee_s => {
                (format!(", {:.2} s before apogee", apogee_s - fires_s), true)
            }
            (_, Some(apogee_s)) => (format!(", {:.2} s after apogee", fires_s - apogee_s), false),
            (_, None) => (String::new(), false),
        };
        let after = if delay_s == 0.0 {
            "at its burnout".to_owned()
        } else if motor.mounted.motor.charge_after_burnout_s(delay_s) == 0.0 {
            // The charge waits for the propellant to burn through (`charge_after_burnout_s`).
            format!("at its burnout, as its {delay_s} s delay is up before the thrust ends")
        } else {
            format!("{delay_s} s after its burn ends")
        };
        let climb = if climbing {
            ", and can part the rocket while it climbs"
        } else {
            ""
        };
        let note = format!(
            "`{}`'s ejection charge fires {after}, at {fires_s:.2} s{against}, and nothing in \
             the design fires with it, so this flight leaves it out. A real one fires \
             then unless it is taken out{climb} (issue #1274)",
            motor.mounted.designation
        );
        if !notes.contains(&note) {
            notes.push(note);
        }
    }
    notes
}
