//! A flight's log against a simulation of it, with the known issues the simulated flight meets
//! ([M10.2b1][m10-2b1], [ADR-412][adr-412]).
//!
//! **What it is for.** A flyer with a design and the log of its flight asks how far the flight
//! lay from the simulation. [`compare`] flies the launch a [`FlightBuilder`] describes, reads the
//! simulated flight as the log's sensor reads it, and gives each residual, the logged value less
//! the simulated one ([`hpr_forensics::residuals`]).
//!
//! **What comes with the numbers.** The simulated side of every residual is HPR Sim's model. Where
//! its drag or stability is known to read wrong on this flight ([`hpr_sim::issues`]), the
//! residual takes that error in: a drag that reads high makes the simulated apogee low, so the
//! log looks higher against it than it flew against a true model. [`LogComparison::issue_warnings`]
//! gives each known issue the simulated flight meets, the same ones [`Flight::issue_warnings`]
//! gives for the launch flown plainly, so a residual never arrives without them.
//!
//! **How far to trust it.** The warnings name what is known; a model error no issue records
//! still goes into the residuals with nothing to say so. A warning says which way a number
//! leans, not by how much on this flight.
//!
//! [m10-2b1]: https://hpr.fusionspace.co/decisions-and-roadmap.html#m10-2b1
//! [adr-412]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0412-m10-2b-in-eight-the-release-one-part-of-its-checklist-each.md

use hpr_flightdata::log::FlightLog;
use hpr_flightdata::readings::Readings;
use hpr_forensics::residuals::{self, Comparison, HeightKind, ResidualsError, Simulated, Track};
use hpr_sim::IssueWarning;
use serde::{Deserialize, Serialize};

use crate::error::Error;
use crate::flight::{Flight, FlightBuilder};

/// Why a log can't be compared with a launch's simulation.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Refused {
    /// The launch can't be flown.
    #[error(transparent)]
    Flight(#[from] Error),
    /// The log or the simulated flight has no liftoff to line the clocks up by, the simulation
    /// kept no samples, or the day's air doesn't reach the flight.
    #[error(transparent)]
    Residuals(#[from] ResidualsError),
}

/// A log against the simulation of its launch, with what is known to be wrong in that simulation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LogComparison {
    /// The residuals and each reading beside the simulation's.
    pub comparison: Comparison,
    /// The simulated flight's top Mach number: the Mach number its warnings speak of.
    pub max_mach: Option<f64>,
    /// When the simulated flight reached its apogee, s after ignition.
    pub apogee_time_s: Option<f64>,
    /// The known issues the simulated flight meets ([`hpr_sim::issues`]): where HPR Sim's drag or
    /// stability is known to read wrong on this flight, the residuals take that error in.
    pub issue_warnings: Vec<IssueWarning>,
}

/// Flies `launch` to the ground, keeping its track as a log's reader needs it.
///
/// The [`Flight`] holds the warnings; the [`Simulated`] is what [`against`] sets a log beside,
/// and what a figure of the two draws.
///
/// # Errors
///
/// [`Refused::Flight`] as [`FlightBuilder::fly`]; [`Refused::Residuals`] if the simulation kept
/// no samples or the launch's air doesn't reach the flight.
pub fn fly(launch: &FlightBuilder<'_>) -> Result<(Flight, Simulated), Refused> {
    let mut track = Track::new();
    let flight = launch.fly_with(&mut track)?;
    let simulated = track.simulated(launch.environment().sim())?;
    Ok((flight, simulated))
}

/// `log`, read as `read`, against `flight`, whose track is `simulated` (both from [`fly`]).
///
/// `height_read_as` overrides what the log's height is taken to stand for, for a log whose sensor
/// is known from elsewhere; `None` goes by the source of the log's liftoff.
///
/// # Errors
///
/// [`ResidualsError`] if the log or the simulated flight has no liftoff to line the clocks up by.
pub fn against(
    flight: &Flight,
    simulated: &Simulated,
    log: &FlightLog,
    read: &Readings,
    height_read_as: Option<HeightKind>,
) -> Result<LogComparison, ResidualsError> {
    let comparison = residuals::compare(log, read, simulated, height_read_as)?;
    Ok(LogComparison {
        comparison,
        max_mach: flight.max_mach(),
        apogee_time_s: flight.apogee_time_s(),
        issue_warnings: flight.issue_warnings().to_vec(),
    })
}

/// `log`, read as `read`, against the flight of `launch`: [`fly`], then [`against`].
///
/// # Errors
///
/// As [`fly`] and [`against`].
pub fn compare(
    launch: &FlightBuilder<'_>,
    log: &FlightLog,
    read: &Readings,
    height_read_as: Option<HeightKind>,
) -> Result<LogComparison, Refused> {
    let (flight, simulated) = fly(launch)?;
    Ok(against(&flight, &simulated, log, read, height_read_as)?)
}
