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
//! on the margin, which a residual in height or speed doesn't measure.
//! A flight-path issue bears on the apogee and the drift.
//!
//! **How far to trust it.** The warnings name what is known; a model error no issue records
//! still goes into the residuals with nothing to say so. A warning says which way a number
//! leans, not by how much on this flight. [`hpr_forensics::residuals::compare`], which takes a
//! track from any simulation, knows no issues and carries none.
//!
//! [m10-2b1]: https://hpr.fusionspace.co/decisions-and-roadmap.html#m10-2b1
//! [adr-412]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0412-m10-2b-in-eight-the-release-one-part-of-its-checklist-each.md

use hpr_flightdata::ghost::{Ghost, Input, StatedPad};
use hpr_flightdata::log::FlightLog;
use hpr_flightdata::readings::Readings;
use hpr_forensics::ghost::{self, BesideError, SimulatedFlight};
use hpr_forensics::residuals::{self, Comparison, HeightKind, ResidualsError, Simulated, Track};
use hpr_sim::{DeviceDrag, EnvelopeFlag, EventKind, IssueWarning, Rail, Termination};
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

/// What a ghost file says of the flight laid beside the logs ([`Flown::ghost`]), in words.
#[derive(Debug, Clone, Copy)]
pub struct Said<'a> {
    /// What to call its track, such as the design's file; ` (simulated)` is added to it.
    pub name: &'a str,
    /// The design and the configuration flown.
    pub design: &'a str,
    /// The air and the wind it flew in, in words that follow "flown in". Where it was launched
    /// from and off what rail go after them.
    pub air: &'a str,
    /// Whether a person gave the launch site's height. `false` for one flown from sea level for want
    /// of it: the file then says so, and doesn't take it for the pad's.
    pub height_given: bool,
}

/// Why a flight can't be laid beside its logs in a ghost file ([`Flown::ghost`]).
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum GhostRefused {
    /// The rocket is unstable under power, so its simulated path is no prediction, and a path on a
    /// screen would be read as one.
    #[error("the simulated rocket is unstable under power, so its path is no prediction to draw")]
    Unstable,
    /// The logs can't be laid out, or the flight can't be laid beside them.
    #[error(transparent)]
    Beside(#[from] BesideError),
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
    /// The rail it left.
    rail: Rail,
    /// The site's height above sea level, m.
    elevation_m: f64,
    /// What each recovery device is, by its number in the flight's events.
    devices: Vec<DeviceDrag>,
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

    /// `logs` as a ghost file lays them out, with this flight as one more track, marked as
    /// simulated ([`hpr_forensics::ghost::build`]). `said` is what the file says of it, and `pad`
    /// and `height_read_as` are the pad's place and what the first log's height stands for, where
    /// the caller states them.
    ///
    /// The file says where the track isn't the whole flight: a stack that comes apart is followed
    /// with its uppermost part, or ends there if no motor is left to burn. It says so of a design
    /// that opens no parachute or streamer, and gives each of the flight's envelope flags
    /// ([`Flight::envelope_flags`]) as a caution, such as a high angle of attack.
    ///
    /// The file doesn't hold the flight's known issues: [`Flight::issue_warnings`] gives them, for
    /// the caller to say beside it.
    ///
    /// # Errors
    ///
    /// [`GhostRefused::Unstable`] for a rocket unstable under power; [`GhostRefused::Beside`] if
    /// the logs can't be laid out or the flight never lifts off.
    pub fn ghost(
        &self,
        logs: &[Input<'_>],
        pad: Option<StatedPad>,
        said: &Said<'_>,
        height_read_as: Option<HeightKind>,
    ) -> Result<Ghost, GhostRefused> {
        let unstable = self.flight.envelope_flags().iter().any(|flag| {
            matches!(
                flag,
                EnvelopeFlag::UnstableUnderPower { .. }
                    | EnvelopeFlag::UnstableWithoutMargin { .. }
            )
        });
        if unstable {
            return Err(GhostRefused::Unstable);
        }
        let flown_in = format!("{}, {}", said.air, self.launched_from());
        let flight = SimulatedFlight {
            name: said.name,
            design: said.design,
            flown_in: &flown_in,
            simulated: &self.simulated,
            height_read_as,
            height_given: said.height_given,
        };
        let mut ghost = ghost::build(logs, pad, &flight)?;
        let result = self.flight.result();
        if let Some(simulated) = ghost
            .tracks
            .last_mut()
            .and_then(|track| track.simulated.as_mut())
        {
            let apart = result.termination == Termination::Separated;
            if apart {
                simulated.assumed.push(
                    "The simulated stack comes apart with no motor left to burn, and the track \
                     ends there: how its parts come down isn't drawn."
                        .to_owned(),
                );
            } else if !result.bodies.is_empty() {
                simulated.assumed.push(
                    "The simulated stack comes apart, and the track follows its uppermost part: \
                     what it drops isn't drawn."
                        .to_owned(),
                );
            }
            let opened: Vec<Option<&DeviceDrag>> = result
                .events
                .iter()
                .filter_map(|event| match event.kind {
                    EventKind::Deployment(device) => Some(self.devices.get(device)),
                    _ => None,
                })
                .collect();
            let tumbles =
                |drag: &Option<&DeviceDrag>| matches!(drag, Some(DeviceDrag::Tumble { .. }));
            if result.termination != Termination::GroundHit && !apart {
                simulated.assumed.push(
                    "The simulation was stopped before the rocket landed, so its track ends in the \
                     air."
                        .to_owned(),
                );
            } else if !apart && opened.iter().all(tumbles) {
                simulated.assumed.push(format!(
                    "The design as flown opens no parachute or streamer, so the simulated flight \
                     {} to the ground.",
                    if opened.is_empty() {
                        "falls"
                    } else {
                        "tumbles"
                    }
                ));
            }
            simulated.cautions = self
                .flight
                .envelope_flags()
                .iter()
                .map(|flag| format!("The simulated flight {}.", flag.message()))
                .collect();
        }
        Ok(ghost)
    }

    /// Where the flight was launched from, and off what rail, in words.
    fn launched_from(&self) -> String {
        // Rounded first, and a zero added, so that nothing shows as -0.
        let whole = |value: f64| value.round() + 0.0;
        let degrees = |value: f64, positive: &str, negative: &str| {
            // A value that shows as zero is on the line, not south or west of it.
            let side = if value < -5e-6 { negative } else { positive };
            format!("{:.5}° {side}", value.abs())
        };
        let site = self.simulated.site();
        let inclination = format!("{:.1}", self.rail.elevation_rad.to_degrees());
        let toward = if inclination == "90.0" {
            String::new()
        } else {
            let heading_deg = whole(self.rail.azimuth_rad.to_degrees()).rem_euclid(360.0);
            format!(" toward {heading_deg:.0}°")
        };
        format!(
            "from {}, {}, {:.0} m above sea level, off a {:.2} m rail at {inclination}° above the \
             horizon{toward}",
            degrees(site.latitude_rad.to_degrees(), "N", "S"),
            degrees(site.longitude_rad.to_degrees(), "E", "W"),
            whole(self.elevation_m),
            self.rail.length_m,
        )
    }
}

/// Flies `launch` to the ground, keeping its track as a log's reader needs it.
///
/// # Errors
///
/// [`Refused::Flight`] as [`FlightBuilder::fly`]; [`Refused::Residuals`] if the simulation kept
/// no samples or refused, or the launch's air doesn't reach the flight.
pub fn fly(launch: &FlightBuilder<'_>) -> Result<Flown, Refused> {
    let mut track = Track::new();
    let flight = launch.fly_with(&mut track)?;
    let environment = launch.environment().sim();
    let simulated = track.simulated(environment)?;
    let elevation_m = simulated.site().height_m - environment.geoid_undulation_m;
    Ok(Flown {
        flight,
        simulated,
        rail: launch.aimed_rail()?,
        elevation_m,
        devices: launch.devices().iter().map(|device| device.drag).collect(),
    })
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
