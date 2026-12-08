//! A flight's log against a simulation of it, with the known issues the simulated flight meets
//! ([M10.2b1][m10-2b1], [ADR-412][adr-412]).
//!
//! **What it is for.** A flyer with a design and the log of its flight asks how far the flight
//! lay from the simulation. [`compare`] flies the launch a [`FlightBuilder`] describes, reads the
//! simulated flight as the log's sensor reads it, and gives each residual, the logged value less
//! the simulated one ([`hpr_forensics::residuals`]).
//!
//! **What comes with the numbers.** The simulated side of every residual is HPR Sim's model.
//! [`LogComparison::issue_warnings`] gives each known issue the simulated flight meets
//! ([`hpr_sim::issues`]), the same ones [`Flight::issue_warnings`] gives for the launch flown
//! plainly, so the residuals [`compare`] and [`Flown::against`] give arrive with them. A drag
//! issue bears on the residuals directly: a drag that reads high makes the simulated apogee low,
//! so the log looks higher against it than it flew against a true model. A stability issue bears
//! on the margin, and reaches a height or a speed only through how the rocket turns into a wind.
//! A flight-path issue bears on the apogee and the drift.
//!
//! **How far to trust it.** The warnings name what is known; a model error no issue records
//! still goes into the residuals with nothing to say so. A warning says which way a number
//! leans, not by how much on this flight. [`hpr_forensics::residuals::compare`], which takes a
//! track from any simulation, knows no issues and carries none.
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
    /// kept no samples or refused, or the day's air doesn't reach the flight.
    #[error(transparent)]
    Residuals(#[from] ResidualsError),
}

/// A log against the simulation of its launch, with what is known to be wrong in that simulation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LogComparison {
    /// The residuals and each reading beside the simulation's.
    pub comparison: Comparison,
    /// The simulated flight's top Mach number: the Mach number its warnings speak of.
    pub max_mach: Option<f64>,
    /// When the simulated flight reached its apogee, s after ignition.
    pub apogee_time_s: Option<f64>,
    /// The known issues the simulated flight meets ([`hpr_sim::issues`]): where HPR Sim's drag,
    /// stability or flight path is known to read wrong, or may, on a flight like this one. The
    /// drag's go into the residuals directly.
    pub issue_warnings: Vec<IssueWarning>,
}

/// A launch flown for a comparison: the flight, which holds the warnings, and its track as a
/// log's reader needs it. Only [`fly`] makes one, so the two are always one flight's.
#[derive(Debug, Clone, PartialEq)]
pub struct Flown {
    flight: Flight,
    simulated: Simulated,
}

impl Flown {
    /// The flight, with its summary and its warnings.
    #[must_use]
    pub fn flight(&self) -> &Flight {
        &self.flight
    }

    /// The flight's track, what a log is set beside and what a figure of the two draws.
    #[must_use]
    pub fn simulated(&self) -> &Simulated {
        &self.simulated
    }

    /// `log`, read as `read`, against this flight, with the flight's warnings.
    ///
    /// `height_read_as` overrides what the log's height is taken to stand for, for a log whose
    /// sensor is known from elsewhere; `None` goes by the source of the log's liftoff.
    ///
    /// # Errors
    ///
    /// [`ResidualsError`] if the log or the simulated flight has no liftoff to line the clocks
    /// up by.
    pub fn against(
        &self,
        log: &FlightLog,
        read: &Readings,
        height_read_as: Option<HeightKind>,
    ) -> Result<LogComparison, ResidualsError> {
        let comparison = residuals::compare(log, read, &self.simulated, height_read_as)?;
        Ok(LogComparison {
            comparison,
            max_mach: self.flight.max_mach(),
            apogee_time_s: self.flight.apogee_time_s(),
            issue_warnings: self.flight.issue_warnings().to_vec(),
        })
    }
}

/// Flies `launch` to the ground, keeping its track as a log's reader needs it.
///
/// # Errors
///
/// [`Refused::Flight`] as [`FlightBuilder::fly`]; [`Refused::Residuals`] if the simulation kept
/// no samples or the launch's air doesn't reach the flight.
pub fn fly(launch: &FlightBuilder<'_>) -> Result<Flown, Refused> {
    let mut track = Track::new();
    let flight = launch.fly_with(&mut track)?;
    let simulated = track.simulated(launch.environment().sim())?;
    Ok(Flown { flight, simulated })
}

/// `log`, read as `read`, against the flight of `launch`: [`fly`], then [`Flown::against`].
///
/// # Errors
///
/// As [`fly`] and [`Flown::against`].
pub fn compare(
    launch: &FlightBuilder<'_>,
    log: &FlightLog,
    read: &Readings,
    height_read_as: Option<HeightKind>,
) -> Result<LogComparison, Refused> {
    Ok(fly(launch)?.against(log, read, height_read_as)?)
}
