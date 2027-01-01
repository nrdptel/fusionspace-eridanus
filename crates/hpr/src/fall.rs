//! A fall from apogee with no recovery device open: when it counts, and what is said of it.
//!
//! The simulator's aerodynamics hold only at small angles of attack. A rocket that falls on its
//! airframe alone tumbles or glides at large ones, so where and how fast it lands is not a
//! prediction. `hpr sim`, `hpr mc`, the Python package and a flight request's report
//! ([`crate::request`]) all say so by this one rule, in these words.

use hpr_sim::{Device, EventKind, FlightResult};

use crate::flight::Flight;
use crate::notes::BRAKED_WITHIN_S;

/// Whether the descent counts as braked: a device opened (`first_opened_s`, s after launch), the
/// first no later than [`BRAKED_WITHIN_S`] after apogee (`apogee_s`; with none, any opening
/// counts).
#[must_use]
pub fn braked(first_opened_s: Option<f64>, apogee_s: Option<f64>) -> bool {
    first_opened_s.is_some_and(|opened_s| {
        apogee_s.is_none_or(|apogee_s| opened_s <= apogee_s + BRAKED_WITHIN_S)
    })
}

/// The first device to open on the rocket, or after a split on the part that keeps the nose, and
/// when, s after launch. `recovery` is the flown devices, in the flight's order; leave out from its
/// end those HPR Sim adds to fly a part tumbling ([`crate::ork::Recovered::added`]).
#[must_use]
pub fn first_opened<'a>(
    recovery: &'a [Device],
    result: &FlightResult,
) -> Option<(&'a Device, f64)> {
    let alone = result.bodies.iter().filter(|body| body.body == 0);
    let stack = result.events.iter().map(|e| (e.kind, e.sample.time_s));
    stack
        .chain(alone.flat_map(|body| body.events.iter().map(|e| (e.kind, e.sample.time_s))))
        .filter_map(|(kind, time_s)| match kind {
            EventKind::Deployment(index) => Some((recovery.get(index)?, time_s)),
            _ => None,
        })
        .filter(|(device, _)| device.body == 0)
        .min_by(|a, b| a.1.total_cmp(&b.1))
}

/// The note on a rocket that falls to the ground with nothing open, after `why`, such as "the
/// file has no recovery device".
#[must_use]
pub fn unbraked_note(why: &str) -> String {
    format!(
        "{why}, so the rocket falls from apogee on its airframe alone. The aerodynamics hold \
         only at small angles of attack. Its landing time, speed and place, \
         and any peak it sets in the fall, are not a prediction. The speed can read far too slow"
    )
}

/// The note on a rocket that fell `fell_s` seconds from apogee before `first`, its first recovery
/// device, opened.
#[must_use]
pub fn late_note(first: &str, fell_s: f64) -> String {
    format!(
        "the rocket fell {fell_s:.1} s from apogee before `{first}` opened. The aerodynamics \
         hold only at small angles of attack. Where it lands, any peak in that fall, and the \
         speed and load at that opening are not a prediction. That speed can read far too slow"
    )
}

impl Flight {
    /// The note on this flight's landing where it is not a prediction: the rocket fell from its
    /// apogee with no recovery device open, to the ground or for longer than
    /// [`BRAKED_WITHIN_S`]. `None` for a braked descent, and for a flight with no apogee.
    ///
    /// `recovery` is the flown rocket's devices ([`crate::Rocket::recovery`]), which the flight
    /// itself doesn't keep. Those of the part that keeps the nose count: a dropped part's
    /// parachute brakes that part alone. Leave out a device HPR Sim adds to a part with none of its own, to
    /// fly it tumbling ([`crate::ork::Recovered::added`]): a tumble is no parachute, and with it this
    /// would read the fall as braked.
    #[must_use]
    pub fn fall_note(&self, recovery: &[Device]) -> Option<String> {
        let apogee_s = self.apogee_time_s()?;
        let opened = first_opened(recovery, self.result());
        if braked(opened.map(|(_, opened_s)| opened_s), Some(apogee_s)) {
            return None;
        }
        Some(match opened {
            Some((first, opened_s)) => late_note(&first.name, opened_s - apogee_s),
            None => unbraked_note("no recovery device opened"),
        })
    }
}
