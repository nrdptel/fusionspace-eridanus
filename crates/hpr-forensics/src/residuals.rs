//! A flight log against its simulation: how far the logged height and speed lie from the
//! simulated ones, sample by sample, and each of the log's readings beside the simulation's.
//!
//! **What it is for.** [M7.3][m7-3] starts from what [NASA Student Launch's handbook][adr-257] asks
//! a team after a flight: "compare the predicted flight model to the actual flight data". The
//! fits that come later work on these same residuals.
//!
//! **One rule: the simulation is read as the log is.** A logged height and a simulated one aren't
//! the same quantity. A barometric logger reads the standard atmosphere's altitude of the pressure
//! around it, so on a warm day it reads low ([`Barometer`]). And a reading such as apogee or top
//! speed depends on how it was taken from the track. So the simulated flight is written out as a
//! noise-free log at the real log's median sample interval through its climb, its height as the real
//! log's sensor would read it, and handed to the same reader ([`hpr_flightdata::readings::read`]). The two
//! clocks are lined up by what that reader calls liftoff on each, the [shared liftoff][adr-312]
//! that two logs of one flight use.
//!
//! **The sign.** A residual is the logged value less the simulated one, so a positive height
//! residual means the rocket read higher than the simulation did.
//!
//! **How far to trust it.** A residual describes one flight against one simulation. It is the sum
//! of what the simulation got wrong and what the logger got wrong, and it can't tell them apart;
//! it isn't a verdict on either. The heights are the log's own samples, unsmoothed, so an ejection
//! charge's pressure spike shows as a residual. The speeds are the smoother's, each with its
//! standard error ([`hpr_flightdata::smoother`]), its GNSS set aside on a barometric log so that
//! the speed stays on the height's scale. The clock is good to the bound it states, and on a log
//! with coarse steps the log's liftoff reads late, so an ascent's height residual leans positive.
//! The simulated values carry no error of their own here. The method is tested on constructed
//! flights below and run on the 7 public flights in `cargo xtask real-flights`.
//!
//! [m7-3]: https://hpr.fusionspace.co/decisions-and-roadmap.html#m7-3
//! [adr-257]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0257-the-2026-10-13-review-calibrated-intervals-and-the-post-flight-comparison.md
//! [adr-312]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0312-two-logs-on-one-timeline.md

use hpr_atmos::{AtmosError, Barometer};
use hpr_core::DVec3;
use hpr_core::frames::LaunchFrame;
use hpr_core::geodesy::Geodetic;
use hpr_core::gravity::STANDARD_GRAVITY_MPS2;
use hpr_flightdata::ghost;
use hpr_flightdata::log::{Channel, FlightLog, LogFormat, Quantity, Stated};
use hpr_flightdata::readings::{self, Reading, Readings, Source};
use hpr_flightdata::smoother;
use hpr_flightdata::timeline::{self, Cell, Flew, Offset, What};
use hpr_sim::recorder::Sample;
use hpr_sim::{Environment, FlightEvent, FlightStep, Observer, SimError};
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::synthetic::truth::{Grid, TRUTH_STEP_S, TruthSample, truth_sample};

/// How long the simulated log sits on the pad before the flight, s: long enough for any reader's
/// look at the pad.
const PAD_S: f64 = 10.0;
/// How long it sits on the ground after the flight, s: past the reader's wait for a landing
/// ([`readings::LANDED_FOR_S`]).
const LANDED_S: f64 = 3.0 * readings::LANDED_FOR_S;
/// The simulated log's coarsest sample interval, s: as coarse as the reader takes a log.
const COARSEST_INTERVAL_S: f64 = readings::MAX_INTERVAL_S;
/// The height step that gives a barometer's rate of reading, m.
const RATE_STEP_M: f64 = 1.0;

/// Why a log can't be compared with a simulation.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum ResidualsError {
    /// The log has no liftoff to line the clocks up by.
    #[error("the log's liftoff can't be read: {0}")]
    LogLiftoff(String),
    /// The simulated flight, read as a log, has no liftoff.
    #[error("the simulated flight's liftoff can't be read: {0}")]
    SimulationLiftoff(String),
    /// The simulation kept no samples.
    #[error("the simulation kept no samples")]
    NoSamples,
    /// The day's air doesn't reach the flight.
    #[error(transparent)]
    Atmosphere(#[from] AtmosError),
    /// The simulation refused.
    #[error(transparent)]
    Sim(#[from] SimError),
}

/// What a log's height stands for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HeightKind {
    /// A barometer's: the standard atmosphere's altitude of the pressure, less the pad's.
    Barometric,
    /// A height climbed: a GNSS receiver's, or the accelerometer's integral.
    Geometric,
}

impl HeightKind {
    /// What a log's track from `source` stands for.
    #[must_use]
    pub fn of(source: Source) -> Self {
        match source {
            Source::Gnss | Source::Accelerometer => Self::Geometric,
            // Every other track is a barometer's, as a logger's main track is.
            _ => Self::Barometric,
        }
    }
}

/// Keeps a flight's samples as it flies: an observer for [`hpr_sim::Simulation::run`] and the
/// flight builder's `fly_with`.
#[derive(Debug, Default)]
pub struct Track {
    grid: Grid,
}

impl Track {
    /// A track with nothing kept yet.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The flight kept, in `environment`, the air it flew in.
    ///
    /// # Errors
    ///
    /// [`ResidualsError`] if the flight kept no samples, or the day's air doesn't reach it.
    pub fn simulated(self, environment: &Environment) -> Result<Simulated, ResidualsError> {
        let mut samples = self.grid.samples;
        samples.sort_by(|a, b| a.time_s.total_cmp(&b.time_s));
        samples.dedup_by(|b, a| a.time_s == b.time_s);
        let truths = samples
            .iter()
            .map(|sample| truth_sample(environment, sample))
            .collect::<Result<Vec<_>, _>>()?;
        let mut simulated = Simulated::new(truths, environment)?;
        simulated.attitudes_wxyz = samples.iter().map(attitude_of).collect();
        Ok(simulated)
    }
}

/// Which way the rocket points at `sample`: its attitude, its scalar first; `None` under a recovery
/// device, where the rocket is a point mass and its attitude stays as it was when that opened
/// (`docs/physics/recovery.md`).
fn attitude_of(sample: &Sample) -> Option<[f64; 4]> {
    if sample.phase == hpr_sim::Phase::Descent {
        return None;
    }
    let q = sample.state.unit_attitude();
    Some([q.w, q.x, q.y, q.z])
}

impl Observer for Track {
    fn step(&mut self, step: &dyn FlightStep) -> Result<(), SimError> {
        self.grid.step(step)
    }

    fn event(&mut self, event: &FlightEvent) {
        self.grid.event(event);
    }
}

/// One moment of a simulated flight.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Moment {
    time_s: f64,
    /// The height climbed from the pad, m.
    height_m: f64,
    /// What a barometer on the pad reads, m.
    reading_m: f64,
    /// The vertical speed, m/s, up.
    speed_m_s: f64,
    /// The rate at which that barometer's reading changes, m/s.
    reading_speed_m_s: f64,
    /// The specific force along the rocket's axis, m/s².
    axial_specific_force_m_s2: f64,
    /// Meters east of where the flight starts.
    east_m: f64,
    /// Meters north of where the flight starts.
    north_m: f64,
    /// Its place up the launch frame's flat vertical, m, from the launch site.
    flat_up_m: f64,
    /// The Mach number.
    mach: f64,
    /// The dynamic pressure as the height a barometer reads for it, m, at a pressure coefficient of
    /// −1: `q / (ρ g)`, `ρ` the standard air's at its reading.
    port_m: f64,
}

/// A point of a simulated flight's path ([`Simulated::path`]).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PathPoint {
    /// When, s after ignition.
    pub time_s: f64,
    /// Meters east of where the flight starts, on the ground under it, as a receiver's fix is laid
    /// out ([`ghost::east_north_m`]).
    pub east_m: f64,
    /// Meters north of where the flight starts, as for east.
    pub north_m: f64,
    /// The height above the pad, m, as the sensor asked for reads it.
    pub up_m: f64,
    /// Which way the rocket points: a unit quaternion, its scalar first, from its own axes, +z out
    /// of its nose, to east, north and up. `None` in a descent under a parachute or a streamer, or
    /// tumbling, where it isn't modeled, and in a flight whose samples hold none ([`Simulated::new`]).
    pub attitude_wxyz: Option<[f64; 4]>,
}

/// A simulated flight, its heights both as climbed and as a barometer on the pad reads them.
#[derive(Debug, Clone, PartialEq)]
pub struct Simulated {
    moments: Vec<Moment>,
    /// The launch frame its places are in, and where in it the flight starts.
    frame: LaunchFrame,
    start_enu_m: DVec3,
    /// Its attitude at each moment, its scalar first; empty where the samples hold none.
    attitudes_wxyz: Vec<Option<[f64; 4]>>,
}

impl Simulated {
    /// A flight of `samples`, in time order, flown in `environment`.
    ///
    /// # Errors
    ///
    /// [`ResidualsError`] if there are no samples, or the day's air doesn't reach them.
    pub fn new(
        samples: Vec<TruthSample>,
        environment: &Environment,
    ) -> Result<Self, ResidualsError> {
        let first = samples.first().ok_or(ResidualsError::NoSamples)?;
        let pad_m = first.height_m;
        let (start_east_m, start_north_m) = (first.position_enu_m[0], first.position_enu_m[1]);
        let site_msl_m = environment.site().height_m - environment.geoid_undulation_m;
        let day = environment.atmosphere.as_ref();
        let barometer = Barometer::on_pad(day, site_msl_m, pad_m)?;
        let moments = samples
            .iter()
            .map(|sample| {
                let reading_m = barometer.reading_m(sample.height_m)?;
                // The barometer's reading doesn't rise at the rate the height does: its rate is
                // the vertical speed times the slope of reading against height there.
                let above = barometer.reading_m(sample.height_m + RATE_STEP_M)?;
                let below = barometer.reading_m(sample.height_m - RATE_STEP_M)?;
                let slope = (above - below) / (2.0 * RATE_STEP_M);
                let density = day.air(site_msl_m + sample.height_m)?.air.density_kg_m3;
                let port_m = sample.dynamic_pressure_pa / (density / slope * STANDARD_GRAVITY_MPS2);
                Ok(Moment {
                    time_s: sample.time_s,
                    height_m: sample.height_m - pad_m,
                    reading_m,
                    speed_m_s: sample.vertical_speed_m_s,
                    reading_speed_m_s: sample.vertical_speed_m_s * slope,
                    axial_specific_force_m_s2: sample.axial_specific_force_m_s2,
                    east_m: sample.position_enu_m[0] - start_east_m,
                    north_m: sample.position_enu_m[1] - start_north_m,
                    flat_up_m: sample.position_enu_m[2],
                    mach: sample.mach,
                    port_m,
                })
            })
            .collect::<Result<Vec<_>, AtmosError>>()?;
        Ok(Self {
            moments,
            frame: *environment.earth.frame(),
            start_enu_m: DVec3::from_array(first.position_enu_m),
            attitudes_wxyz: Vec::new(),
        })
    }

    /// The site it was launched from: its latitude and longitude, and its height above the
    /// ellipsoid.
    #[must_use]
    pub fn site(&self) -> Geodetic {
        self.frame.origin()
    }

    /// The moment at `t`, by straight lines between the samples; the first moment before the flight,
    /// where the rocket sits on the pad; `None` after it, and at a time that isn't a number.
    fn at(&self, t: f64) -> Option<Moment> {
        let (first, last) = (self.moments.first()?, self.moments.last()?);
        // NaN passes both tests below, and the search would then find no moment before it.
        if t.is_nan() {
            return None;
        }
        if t > last.time_s {
            return None;
        }
        if t <= first.time_s {
            return Some(*first);
        }
        let after = self.moments.partition_point(|moment| moment.time_s < t);
        let b = self.moments[after];
        if b.time_s == t {
            return Some(b);
        }
        let a = self.moments[after - 1];
        let w = (t - a.time_s) / (b.time_s - a.time_s);
        let mix = |x: f64, y: f64| x + w * (y - x);
        Some(Moment {
            time_s: t,
            height_m: mix(a.height_m, b.height_m),
            reading_m: mix(a.reading_m, b.reading_m),
            speed_m_s: mix(a.speed_m_s, b.speed_m_s),
            reading_speed_m_s: mix(a.reading_speed_m_s, b.reading_speed_m_s),
            axial_specific_force_m_s2: mix(
                a.axial_specific_force_m_s2,
                b.axial_specific_force_m_s2,
            ),
            east_m: mix(a.east_m, b.east_m),
            north_m: mix(a.north_m, b.north_m),
            flat_up_m: mix(a.flat_up_m, b.flat_up_m),
            mach: mix(a.mach, b.mach),
            port_m: mix(a.port_m, b.port_m),
        })
    }

    /// The moment at `t`, holding the flight's first before it and its last after it.
    fn held_at(&self, t: f64) -> Option<Moment> {
        self.at(t).or_else(|| self.moments.last().copied())
    }

    /// The flight's highest moment: its time, s, and its height climbed from the pad, m. `None`
    /// where it holds no moment, its highest is its first (it never climbed), or its highest is its
    /// last, so that it may have climbed on.
    pub(crate) fn top(&self) -> Option<(f64, f64)> {
        let (at, top) = self
            .moments
            .iter()
            .enumerate()
            .filter(|(_, moment)| moment.height_m.is_finite())
            .max_by(|(_, a), (_, b)| a.height_m.total_cmp(&b.height_m))?;
        (at > 0 && at + 1 < self.moments.len()).then_some((top.time_s, top.height_m))
    }

    /// The flight's apogee as a sensor of `kind` reads it, m above the pad: its reading at its
    /// highest moment, a barometer's of the day's pressure there or the height climbed. `None`
    /// where it holds no moment, never climbed, is highest at its last, so may climb on, or reads
    /// no number there.
    #[must_use]
    pub fn top_reading_m(&self, kind: HeightKind) -> Option<f64> {
        let (at, _) = self.top()?;
        Some(self.read_height_m(at, kind)).filter(|reading| reading.is_finite())
    }

    /// The flight's path, one point for each sample kept, in time order: where it is over the ground
    /// from where it starts, how high a sensor of `kind` reads it, which is what a log's own height
    /// is set beside ([`HeightKind`]), and which way it points.
    ///
    /// A point's place is the spot on the ellipsoid straight under it, in the flat plane there, as a
    /// receiver's fix is laid out ([`ghost::east_north_m`]). The launch frame's own east is measured
    /// up where the rocket is, and so is wider: by the height over the Earth's radius, 0.05% at
    /// 3 km.
    #[must_use]
    pub fn path(&self, kind: HeightKind) -> Vec<PathPoint> {
        let site = self.site();
        let site = (
            site.latitude_rad.to_degrees(),
            site.longitude_rad.to_degrees(),
        );
        let over_ground = |place_enu_m: DVec3| -> (f64, f64) {
            self.frame
                .geodetic_from_enu(place_enu_m)
                .ok()
                .and_then(|place| {
                    ghost::east_north_m(
                        site,
                        (place.latitude_rad.to_degrees(), place.longitude_rad.to_degrees()),
                    )
                })
                // Only a place deep inside the Earth has none: the launch frame's own, then.
                .unwrap_or((place_enu_m.x, place_enu_m.y))
        };
        let (start_east_m, start_north_m) = over_ground(self.start_enu_m);
        self.moments
            .iter()
            .enumerate()
            .map(|(i, moment)| {
                let (east_m, north_m) = over_ground(DVec3::new(
                    self.start_enu_m.x + moment.east_m,
                    self.start_enu_m.y + moment.north_m,
                    moment.flat_up_m,
                ));
                PathPoint {
                    time_s: moment.time_s,
                    east_m: east_m - start_east_m,
                    north_m: north_m - start_north_m,
                    up_m: match kind {
                        HeightKind::Barometric => moment.reading_m,
                        HeightKind::Geometric => moment.height_m,
                    },
                    attitude_wxyz: self.attitudes_wxyz.get(i).copied().flatten(),
                }
            })
            .collect()
    }

    /// The flight's lines as a sensor of `kind` reads them, for a figure ([M7.3e][m7-3e]): its
    /// height above the pad, m, and that height's rate, m/s, up, at each moment from `liftoff_s`,
    /// s on the flight's clock, to the flight's end, each at its time after that liftoff. A
    /// barometer's reading and its rate, or the height climbed and its rate, as [`compare`] reads
    /// them; `liftoff_s` is [`Comparison::simulated_liftoff_s`], so the lines start on the
    /// comparison's clock. Both are empty where the flight ends before `liftoff_s`, or where
    /// `liftoff_s` isn't a number.
    ///
    /// [m7-3e]: https://hpr.fusionspace.co/decisions-and-roadmap.html#m7-3e
    #[must_use]
    pub fn read_lines(&self, kind: HeightKind, liftoff_s: f64) -> (Vec<LinePoint>, Vec<LinePoint>) {
        // At the liftoff itself, unless that is before the flight's first moment, which the
        // moments after then start from.
        let first = self
            .at(liftoff_s)
            .filter(|moment| moment.time_s == liftoff_s);
        let after = self
            .moments
            .iter()
            .filter(|moment| moment.time_s > liftoff_s)
            .copied();
        first
            .into_iter()
            .chain(after)
            .map(|moment| {
                let time_after_liftoff_s = moment.time_s - liftoff_s;
                let (height, speed) = match kind {
                    HeightKind::Barometric => (moment.reading_m, moment.reading_speed_m_s),
                    HeightKind::Geometric => (moment.height_m, moment.speed_m_s),
                };
                (
                    LinePoint {
                        time_after_liftoff_s,
                        value: height,
                    },
                    LinePoint {
                        time_after_liftoff_s,
                        value: speed,
                    },
                )
            })
            .unzip()
    }

    /// The height as a sensor of `kind` reads it at `t`, above the pad, m.
    pub(crate) fn read_height_m(&self, t: f64, kind: HeightKind) -> f64 {
        self.held_at(t).map_or(f64::NAN, |moment| match kind {
            HeightKind::Barometric => moment.reading_m,
            HeightKind::Geometric => moment.height_m,
        })
    }

    /// The height a barometer reads for the flow at `t` at a pressure coefficient of −1, m.
    pub(crate) fn port_m(&self, t: f64) -> f64 {
        self.held_at(t).map_or(f64::NAN, |moment| moment.port_m)
    }

    /// The Mach number at `t`.
    pub(crate) fn mach(&self, t: f64) -> f64 {
        self.held_at(t).map_or(f64::NAN, |moment| moment.mach)
    }

    /// The drift east and north, m, as a receiver's navigation filter reports it at each of
    /// `times_s`, ascending: a second-order loop of natural frequency `omega_rad_s` and damping
    /// `zeta` on each axis, `ẍ = ωn² (p − x) + 2ζωn (ṗ − ẋ)`, settled on the pad at launch. It is
    /// a type-2 loop, so it follows a constant speed exactly and settles `a/ωn²` behind a constant
    /// acceleration `a` (docs/research/gnss-in-boost.md §4, an inference from the type-2 loop's
    /// form; no source on a receiver's own filter was read). It
    /// integrates the error `e = p − x`, `ë = p̈ − ωn² e − 2ζωn ė`, by semi-implicit Euler over the
    /// flight's own moments, the speed and acceleration by their differences, and reads each
    /// time between moments linearly. Before the first moment it reads the pad, after the last
    /// the last.
    pub(crate) fn lagged_drift_m(
        &self,
        omega_rad_s: f64,
        zeta: f64,
        times_s: &[f64],
    ) -> Vec<(f64, f64)> {
        let mut out = Vec::with_capacity(times_s.len());
        let Some(first) = self.moments.first() else {
            return vec![(f64::NAN, f64::NAN); times_s.len()];
        };
        let (w, damping) = (omega_rad_s, 2.0 * zeta * omega_rad_s);
        let mut error = [0.0_f64; 2];
        let mut error_rate = [0.0_f64; 2];
        let mut speed: [Option<f64>; 2] = [Some(0.0), Some(0.0)];
        let mut previous = (
            first.time_s,
            [first.east_m, first.north_m],
            [first.east_m, first.north_m],
        );
        let mut wanted = times_s.iter().copied().peekable();
        while let Some(&t) = wanted.peek() {
            if t > first.time_s {
                break;
            }
            out.push((first.east_m, first.north_m));
            wanted.next();
        }
        for moment in self.moments.iter().skip(1) {
            if wanted.peek().is_none() {
                break;
            }
            let dt = moment.time_s - previous.0;
            if dt.is_nan() || dt <= 0.0 {
                continue;
            }
            let p = [moment.east_m, moment.north_m];
            let mut output = [0.0; 2];
            for axis in 0..2 {
                let rate = (p[axis] - previous.1[axis]) / dt;
                let accel = speed[axis].map_or(0.0, |before| (rate - before) / dt);
                speed[axis] = Some(rate);
                error_rate[axis] += dt * (accel - w * w * error[axis] - damping * error_rate[axis]);
                error[axis] += dt * error_rate[axis];
                output[axis] = p[axis] - error[axis];
            }
            while let Some(&t) = wanted.peek() {
                if t > moment.time_s {
                    break;
                }
                let share = (t - previous.0) / dt;
                out.push((
                    previous.2[0] + share * (output[0] - previous.2[0]),
                    previous.2[1] + share * (output[1] - previous.2[1]),
                ));
                wanted.next();
            }
            previous = (moment.time_s, p, output);
        }
        for _ in wanted {
            out.push((previous.2[0], previous.2[1]));
        }
        out
    }

    /// Meters east and north of where the flight starts at `t`.
    pub(crate) fn drift_m(&self, t: f64) -> (f64, f64) {
        self.held_at(t).map_or((f64::NAN, f64::NAN), |moment| {
            (moment.east_m, moment.north_m)
        })
    }

    /// The flight as a noise-free log of `kind` every `interval_s` (the reader's coarsest for
    /// `None`), sitting on the pad for [`PAD_S`] first and on the ground for [`LANDED_S`] after. Its
    /// clock runs from the start of that wait: a flight's time plus [`PAD_S`]. It has an
    /// accelerometer if `log` has, on a clock of its own at the simulation's own step: sampled as
    /// seldom as `log`'s heights, the simulated top acceleration would miss a motor's short peak, and
    /// a load would read low.
    fn as_log(
        &self,
        log: &FlightLog,
        kind: HeightKind,
        interval_s: Option<f64>,
    ) -> Result<FlightLog, ResidualsError> {
        let first = self.moments.first().ok_or(ResidualsError::NoSamples)?;
        let last = self.moments.last().ok_or(ResidualsError::NoSamples)?;
        let interval = interval_s
            .unwrap_or(COARSEST_INTERVAL_S)
            .clamp(TRUTH_STEP_S, COARSEST_INTERVAL_S);
        let end_s = PAD_S + last.time_s + LANDED_S;
        let height = |moment: &Moment| match kind {
            HeightKind::Barometric => moment.reading_m,
            HeightKind::Geometric => moment.height_m,
        };
        // The log's clock at `interval_s`, and what `take` reads of the flight at each of its times.
        let sampled = |interval_s: f64, take: &dyn Fn(&Moment) -> f64| -> (Vec<f64>, Vec<f64>) {
            let rows = (end_s / interval_s).ceil() as usize;
            (0..rows)
                .map(|row| {
                    let clock_s = row as f64 * interval_s;
                    let t = clock_s - PAD_S;
                    let moment = if t < first.time_s {
                        first
                    } else if t > last.time_s {
                        last
                    } else {
                        &self.at(t).unwrap_or(*last)
                    };
                    (clock_s, take(moment))
                })
                .unzip()
        };
        let (time_s, altitude_m) = sampled(interval, &height);
        let channels = if log.channels_of(Quantity::Acceleration).next().is_some() {
            let (force_s, force) =
                sampled(TRUTH_STEP_S, &|moment| moment.axial_specific_force_m_s2);
            vec![Channel::new(
                "simulated axial specific force",
                Quantity::Acceleration,
                force_s,
                force,
            )]
        } else {
            Vec::new()
        };
        Ok(FlightLog {
            format: LogFormat::GenericTable,
            logger: "HPR Sim's simulated flight".to_owned(),
            serial_number: None,
            firmware: None,
            flight_number: None,
            stated: Stated::default(),
            time_s,
            altitude_m,
            vertical_speed_m_s: None,
            temperature_k: None,
            battery_v: None,
            channels,
            events: Vec::new(),
            notes: Vec::new(),
        })
    }
}

/// The median of `times`' steps; `None` for fewer than two samples or no forward step.
fn median_interval_s(times: &[f64]) -> Option<f64> {
    let mut steps: Vec<f64> = times
        .windows(2)
        .map(|pair| pair[1] - pair[0])
        .filter(|step| step.is_finite() && *step > 0.0)
        .collect();
    steps.sort_by(f64::total_cmp);
    steps.get(steps.len() / 2).copied()
}

/// The times of `log`'s samples that hold a height, s: the reader drops the other rows before it
/// takes an interval.
fn measured_s(log: &FlightLog) -> Vec<f64> {
    let (track_s, track_m) = readings::height_track(log).unwrap_or_default();
    track_s
        .into_iter()
        .zip(track_m)
        .filter(|(_, height)| height.is_finite())
        .map(|(t, _)| t)
        .collect()
}

/// `log`'s median sample interval from its liftoff to its apogee, s, or to its highest sample where
/// no apogee is read. A logger that slows after apogee can write most of its samples there, and a
/// climb read at that rate has its liftoff read up to a slow sample early. The whole track's where
/// the climb holds no step.
fn climb_interval_s(log: &FlightLog, read: &Readings, liftoff_s: f64) -> Option<f64> {
    let (track_s, track_m) = readings::height_track(log)?;
    let highest_s = || {
        track_s
            .iter()
            .zip(&track_m)
            .filter(|(t, height)| **t >= liftoff_s && height.is_finite())
            .max_by(|a, b| a.1.total_cmp(b.1))
            .map_or(f64::INFINITY, |(&t, _)| t)
    };
    let top_s = read
        .apogee
        .value()
        .map_or_else(highest_s, |apogee| apogee.time_s);
    let measured = measured_s(log);
    let climb: Vec<f64> = measured
        .iter()
        .copied()
        .filter(|t| (liftoff_s..=top_s).contains(t))
        .collect();
    median_interval_s(&climb).or_else(|| median_interval_s(&measured))
}

/// What makes `liftoff`'s bound, s: the pad's part, and the interval after it. The bound holds the
/// wider of the intervals either side twice ([`hpr_flightdata::readings::Liftoff::bound_s`]), so
/// that is what comes off for the pad's part. Liftoff is the last sample on the pad, so only the
/// interval after it, to the next sample that holds a height, reads the flight's own start early.
/// What the bound adds for a gap near liftoff, or for a pad that falls before it, stays in the pad's
/// part: a noise-free log has neither, so the log's liftoff is the looser by it.
fn liftoff_parts_s(log: &FlightLog, liftoff: &readings::Liftoff) -> (f64, f64) {
    let measured = measured_s(log);
    let at = measured.partition_point(|&t| t < liftoff.time_s);
    let gap = |from: usize, to: usize| match (measured.get(from), measured.get(to)) {
        (Some(from), Some(to)) => to - from,
        _ => 0.0,
    };
    let before = at.checked_sub(1).map_or(0.0, |previous| gap(previous, at));
    let after = gap(at, at + 1);
    (liftoff.bound_s - 2.0 * before.max(after), after)
}

/// A part of the flight, on the log's readings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    /// Liftoff to the log's burnout.
    Boost,
    /// The log's burnout to its apogee.
    Coast,
    /// Liftoff to the log's apogee, where its burnout isn't read.
    Ascent,
    /// The log's apogee to its landing, or its end.
    Descent,
    /// The whole log after liftoff, where its apogee isn't read whole.
    Flight,
}

/// How a phase's residuals fall.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Summary {
    /// Which part of the flight.
    pub phase: Phase,
    /// When it starts, s after the log's liftoff.
    pub start_s: f64,
    /// When it ends, s after the log's liftoff.
    pub end_s: f64,
    /// How many samples it compares.
    pub samples: usize,
    /// The mean residual, with its sign.
    pub mean: f64,
    /// The root mean square residual.
    pub rms: f64,
    /// The residual of largest size, with its sign.
    pub largest: f64,
    /// When that residual falls, s after the log's liftoff.
    pub largest_at_s: f64,
}

/// One sample's residual.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Point {
    /// When it falls, s after the log's liftoff.
    pub time_after_liftoff_s: f64,
    /// The log's value.
    pub logged: f64,
    /// The log's standard error on it; `None` for a raw sample, which states none.
    pub logged_sd: Option<f64>,
    /// The simulation's value, read as the log's sensor would read it.
    pub simulated: f64,
    /// `logged − simulated`.
    pub residual: f64,
}

/// One quantity's residuals, from liftoff to the log's landing or its end.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Residuals {
    /// Each sample's.
    pub points: Vec<Point>,
    /// How they fall, by phase.
    pub phases: Vec<Summary>,
    /// The log's samples after the simulated flight had ended: compared with nothing.
    pub past_simulation: usize,
}

/// The speed's residuals, which need the smoother.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum Speed {
    /// The smoother's speed less the simulated.
    Read(Residuals),
    /// Why the smoother gives no speed.
    Withheld {
        /// The reason in words, with the log's own numbers.
        detail: String,
    },
}

/// One reading beside the simulation's.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Row {
    /// Which reading.
    pub what: What,
    /// The log's: its value, bound, 90% interval, source and provenance, as `hpr analyze` gives.
    pub logged: Cell,
    /// The same reader's reading of the simulated flight. It states no source or provenance, as
    /// it wasn't measured; its bound is only the reader's on noise-free samples.
    pub simulated: Cell,
    /// `logged − simulated`; `None` if either is withheld or is a floor, not the value.
    pub logged_minus_simulated: Option<f64>,
}

/// How much more of a liftoff's bound the log's pad may make than the simulation's, s, and the two
/// still count as read alike ([`Comparison::log_liftoff_reads_looser`]): the shortest sample
/// interval the reader takes, about 1 cm of a step. The reader's step is the smallest gap between
/// two heights, which a noise-free track has too, by where its samples fall. A logger's 1 ft step
/// makes 47 ms.
const LIFTOFFS_ALIKE_S: f64 = readings::MIN_INTERVAL_S;

/// How many of the simulation's sample intervals the log's samples around its liftoff may stand
/// apart, and the two liftoffs still count as read alike
/// ([`Comparison::log_liftoff_reads_looser`]): one lost sample makes 2. A log that samples its pad
/// slowly, or drops out at ignition, has its liftoff read up to that gap early.
const LIFTOFF_GAP_INTERVALS: f64 = 2.5;

/// A known issue a comparison meets, by its number on GitHub: where a residual or a reading
/// beside the simulation's is known to look closer than the data support
/// ([`Comparison::issues`]; [ADR-414][adr-414]). Both are parts of
/// [#1262](https://github.com/nrdptel/fusionspace-eridanus/issues/1262), each with its own
/// condition.
///
/// | part | what it says | where it warns |
/// |---|---|---|
/// | the liftoffs | the log's liftoff is read more loosely than a noise-free track's: late by its pad's noise and step, against [`readings::LIFTOFF_ALLOWANCE_M`], so an over-predicted climb's residuals read smaller than they are; or early by a gap in its samples there, which does the same for an under-predicted one | a comparison whose log's pad makes more of its liftoff's bound than the simulation's does, or whose samples stand over two and a half times as far apart there ([`Comparison::log_liftoff_reads_looser`]) |
/// | the day's air | a barometric reading's interval is mostly the day's air: a simulation in standard air leaves the day's air in the residuals, and one in the day's air has already taken it | a comparison of a height read as a barometer's |
///
/// The sign, from the issue's own evidence, is in `docs/research/flattering-side-sort.toml`:
/// flattering, the comparison looks closer than the data support.
///
/// [adr-414]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0414-m10-2b3-in-ten-the-warnings-by-where-their-numbers-print.md
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum ComparisonIssue {
    /// The log's liftoff is read more loosely than the simulation's.
    Liftoffs,
    /// A barometric reading's interval is mostly the day's air.
    DaysAir,
}

impl ComparisonIssue {
    /// Both parts, the liftoffs' first.
    pub const ALL: [Self; 2] = [Self::Liftoffs, Self::DaysAir];

    /// The issue's number on GitHub: both parts are #1262's.
    #[must_use]
    pub const fn number(self) -> u32 {
        1262
    }

    /// The issue's page.
    #[must_use]
    pub fn url(self) -> String {
        format!(
            "https://github.com/nrdptel/fusionspace-eridanus/issues/{}",
            self.number()
        )
    }

    /// What the part means for the comparison, in a sentence that starts with the issue's number.
    #[must_use]
    pub const fn message(self) -> &'static str {
        match self {
            Self::Liftoffs => {
                "issue #1262: the log's liftoff is read less closely than the simulation's, whose \
                 track has no noise and no gaps. Noise or height steps on the pad can time the \
                 log's liftoff late, and a climb the simulation over-predicts then shows smaller \
                 height residuals than it has. A gap in the log's samples at liftoff can time it \
                 early, and a climb the simulation under-predicts then shows smaller ones too"
            }
            Self::DaysAir => {
                "issue #1262: a barometric reading's interval is mostly the day's air; a \
                 simulation flown in the standard atmosphere leaves the day's air in the \
                 residuals, and one flown in the day's air has already taken it, so a simulated \
                 reading inside the log's interval agrees less closely than it looks"
            }
        }
    }
}

/// A log against its simulation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Comparison {
    /// How the clocks were lined up: [`timeline::METHOD`].
    pub method: String,
    /// What the log's height was taken to stand for, and so how the simulation's was read.
    pub height_read_as: HeightKind,
    /// The log's liftoff, s on its own clock.
    pub log_liftoff_s: f64,
    /// The simulated liftoff, as the same reader finds it, s after ignition.
    pub simulated_liftoff_s: f64,
    /// The simulation's clock against the log's: the offset's size is arbitrary, its bound says
    /// how well the two are lined up.
    pub clock: Offset,
    /// Whether the log's liftoff is read more loosely than the simulation's, by either part of its
    /// bound ([`hpr_flightdata::readings::Liftoff::bound_s`]), or a bound isn't a number
    /// ([`ComparisonIssue::Liftoffs`]). The part its pad and any gap near it make is the larger by more than
    /// [`readings::MIN_INTERVAL_S`]: the simulated track has no noise and no gaps. Or its next height
    /// after liftoff comes more than two and a half of the simulation's intervals later. `false` in a record saved before it was kept.
    #[serde(default)]
    pub log_liftoff_reads_looser: bool,
    /// The sample interval the simulated heights were read at, s: the log's median from its liftoff to
    /// its apogee, or its highest sample where no apogee is read, or over its whole track where that
    /// holds no step; held between 0.01 s and the coarsest the reader takes. A simulated accelerometer
    /// is read at the simulation's own step, 0.01 s, so that it holds a motor's short peak.
    pub simulated_interval_s: f64,
    /// Whether the residuals run to a landing read from the log, not just to the log's end.
    pub reaches_landing: bool,
    /// The logged height less the simulated.
    pub height_m: Residuals,
    /// The smoother's vertical speed less the simulated, or why the smoother is withheld.
    pub speed_m_s: Speed,
    /// The known issues the smoothed speeds meet (a [`smoother::SmootherIssue`]'s
    /// `bears_on_speed`), in the order of their numbers; empty where the smoother is withheld,
    /// and in a record saved before they were kept.
    #[serde(default, deserialize_with = "smoother::SmootherIssue::load_saved_list")]
    pub speed_issues: Vec<smoother::SmootherIssue>,
    /// The known issues the log's readings in [`rows`](Self::rows) meet, and its liftoff, which
    /// sets the clock the residuals are on ([`Readings::issues_on`] over
    /// [`timeline::READING_PARTS`]), in the order of their numbers; empty in a record saved
    /// before they were kept.
    #[serde(default, deserialize_with = "readings::saved_issues")]
    pub reading_issues: Vec<readings::ReadingsIssue>,
    /// Each reading beside the simulation's.
    pub rows: Vec<Row>,
}

impl Comparison {
    /// The known issues this comparison meets ([`ComparisonIssue`]), the liftoffs' first. The
    /// smoothed speeds' are [`Comparison::speed_issues`].
    #[must_use]
    pub fn issues(&self) -> Vec<ComparisonIssue> {
        ComparisonIssue::ALL
            .into_iter()
            .filter(|issue| match issue {
                ComparisonIssue::Liftoffs => self.log_liftoff_reads_looser,
                ComparisonIssue::DaysAir => self.height_read_as == HeightKind::Barometric,
            })
            .collect()
    }
}

/// The known issues of a smoothed track that bear on its speeds, which are what a comparison
/// takes from it: all it meets but the apogee's place past its reading's bound.
fn issues_of_the_speeds(smoothed: &smoother::Smoothed) -> Vec<smoother::SmootherIssue> {
    smoothed
        .issues()
        .into_iter()
        .filter(|issue| issue.bears_on_speed())
        .collect()
}

/// A log's clock and a simulated flight's, lined up by the liftoff the same reader finds on each:
/// what [`compare`] stands on, for a caller that needs the clocks and not the residuals, such as a
/// replay of the two flights ([`line_up`]).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LinedUp {
    /// What the log's height was taken to stand for, and so how the simulation's was read.
    pub height_read_as: HeightKind,
    /// The log's liftoff, s on its own clock.
    pub log_liftoff_s: f64,
    /// The simulated liftoff, as the same reader finds it, s after ignition. The simulated flight's
    /// moment `t` is the log's `t − simulated_liftoff_s + log_liftoff_s`.
    pub simulated_liftoff_s: f64,
    /// How well the two are lined up: its bound is the sum of the two liftoffs'. Its offset is from
    /// the simulation's log to the real one's, so its size is arbitrary.
    pub clock: Offset,
    /// Whether the log's liftoff is read more loosely than the simulation's
    /// ([`Comparison::log_liftoff_reads_looser`]).
    pub log_liftoff_reads_looser: bool,
}

/// The two clocks, and the simulated flight's log with its readings, which gave the second.
struct Paired {
    lined_up: LinedUp,
    simulated_log: FlightLog,
    simulated_read: Readings,
}

/// Lines `log`'s clock up with `simulated`'s, the simulated flight read as `log`'s sensor would, at
/// the sample interval of `log`'s climb.
fn pair(
    log: &FlightLog,
    read: &Readings,
    simulated: &Simulated,
    height_read_as: Option<HeightKind>,
) -> Result<Paired, ResidualsError> {
    let liftoff = match &read.liftoff {
        Reading::Read(liftoff) => liftoff,
        Reading::Withheld(withheld) => {
            return Err(ResidualsError::LogLiftoff(withheld.detail.clone()));
        }
    };
    let kind = height_read_as.unwrap_or_else(|| HeightKind::of(liftoff.source));
    let simulated_log = simulated.as_log(log, kind, climb_interval_s(log, read, liftoff.time_s))?;
    let simulated_read = readings::read(&simulated_log);
    let simulated_liftoff = match &simulated_read.liftoff {
        Reading::Read(liftoff) => liftoff,
        Reading::Withheld(withheld) => {
            return Err(ResidualsError::SimulationLiftoff(withheld.detail.clone()));
        }
    };
    // The bounds' two parts are compared apart: one lost sample widens the whole bound, and says
    // little of the pad. A bound that isn't a number can't be shown alike, so it counts as looser.
    let (pad_s, spacing_s) = liftoff_parts_s(log, liftoff);
    let (simulated_pad_s, simulated_spacing_s) = liftoff_parts_s(&simulated_log, simulated_liftoff);
    let alike = pad_s <= simulated_pad_s + LIFTOFFS_ALIKE_S
        && spacing_s <= LIFTOFF_GAP_INTERVALS * simulated_spacing_s;
    let clock = match (timeline::place(read), timeline::place(&simulated_read)) {
        (Reading::Read(first), Reading::Read(other)) => timeline::offset(&first, &other),
        // Both liftoffs are read above, so both have a place.
        (Reading::Withheld(withheld), _) | (_, Reading::Withheld(withheld)) => {
            return Err(ResidualsError::LogLiftoff(withheld.detail));
        }
    };
    let lined_up = LinedUp {
        height_read_as: kind,
        log_liftoff_s: liftoff.time_s,
        simulated_liftoff_s: simulated_liftoff.time_s - PAD_S,
        clock,
        log_liftoff_reads_looser: !alike,
    };
    Ok(Paired {
        lined_up,
        simulated_log,
        simulated_read,
    })
}

/// `log`'s clock against `simulated`'s, by the liftoff the same reader finds on each: what
/// [`compare`] lines them up by, without its residuals.
///
/// `height_read_as` is as for [`compare`].
///
/// # Errors
///
/// [`ResidualsError`] if the log or the simulated flight has no liftoff to line the clocks up by.
pub fn line_up(
    log: &FlightLog,
    read: &Readings,
    simulated: &Simulated,
    height_read_as: Option<HeightKind>,
) -> Result<LinedUp, ResidualsError> {
    pair(log, read, simulated, height_read_as).map(|paired| paired.lined_up)
}

/// `log`, read as `read`, against `simulated`.
///
/// `height_read_as` overrides what the log's height is taken to stand for, for a log whose sensor
/// is known from elsewhere; `None` goes by the source of the log's liftoff.
///
/// # Errors
///
/// [`ResidualsError`] if the log or the simulated flight has no liftoff to line the clocks up by.
pub fn compare(
    log: &FlightLog,
    read: &Readings,
    simulated: &Simulated,
    height_read_as: Option<HeightKind>,
) -> Result<Comparison, ResidualsError> {
    let Paired {
        lined_up,
        simulated_log,
        simulated_read,
    } = pair(log, read, simulated, height_read_as)?;
    let LinedUp {
        height_read_as: kind,
        log_liftoff_s,
        simulated_liftoff_s,
        clock,
        log_liftoff_reads_looser,
    } = lined_up;
    let side = timeline::side_by_side_read(
        &[(log, read), (&simulated_log, &simulated_read)],
        Flew::OneAirframe,
    );
    let rows = side
        .rows
        .into_iter()
        // The smoother's apogee fuses a log's sensors; a noise-free track has nothing to fuse.
        .filter(|row| row.what != What::SmoothedApogee)
        .filter_map(|row| {
            let mut cells = row.cells.into_iter();
            let (logged, simulated) = (cells.next()?, cells.next()?);
            let simulated = unmeasured(row.what, simulated);
            let logged_minus_simulated = difference(&logged, &simulated);
            Some(Row {
                what: row.what,
                logged,
                simulated,
                logged_minus_simulated,
            })
        })
        .collect();

    let window = Window::of(read, log_liftoff_s, log);
    let height_samples = logged_heights(log, read)
        .into_iter()
        .map(|(t, height)| (t, height, None));
    let height_m =
        window.residuals(
            height_samples,
            simulated,
            simulated_liftoff_s,
            |moment| match kind {
                HeightKind::Barometric => moment.reading_m,
                HeightKind::Geometric => moment.height_m,
            },
        );
    // Fused with a GNSS receiver, the smoother's speed leaves the barometer's scale for the height
    // climbed, which is neither side's here: set aside, it stands on the log's height.
    let mut speed_issues = Vec::new();
    let speed_m_s = match smoothed(log, kind) {
        Ok(smoothed) => {
            speed_issues = issues_of_the_speeds(&smoothed);
            let samples = smoothed
                .time_s
                .iter()
                .zip(&smoothed.speed_m_s)
                .zip(&smoothed.speed_sd_m_s)
                .map(|((&t, &speed), &sd)| (t, speed, Some(sd)));
            Speed::Read(
                window.residuals(
                    samples,
                    simulated,
                    simulated_liftoff_s,
                    |moment| match kind {
                        HeightKind::Barometric => moment.reading_speed_m_s,
                        HeightKind::Geometric => moment.speed_m_s,
                    },
                ),
            )
        }
        Err(withheld) => Speed::Withheld {
            detail: withheld.detail,
        },
    };
    Ok(Comparison {
        method: side.method,
        height_read_as: kind,
        log_liftoff_s,
        simulated_liftoff_s,
        clock,
        log_liftoff_reads_looser,
        simulated_interval_s: median_interval_s(&simulated_log.time_s).unwrap_or(0.0),
        reaches_landing: read.landing.value().is_some(),
        height_m,
        speed_m_s,
        speed_issues,
        reading_issues: read.issues_on(&timeline::READING_PARTS),
        rows,
    })
}

/// The log's height samples, each `(time on its clock, s; height above its pad, m)`: the samples
/// [`compare`] and [`logged_lines`] both take.
fn logged_heights(log: &FlightLog, read: &Readings) -> Vec<(f64, f64)> {
    let pad_m = read.pad_altitude_m.unwrap_or(0.0);
    let (track_s, track_m) = readings::height_track(log).unwrap_or_default();
    track_s
        .iter()
        .zip(&track_m)
        .map(|(&t, &altitude)| (t, altitude - pad_m))
        .collect()
}

/// The smoother's track of `log` for a height read as `kind`. Fused with a GNSS receiver, the
/// smoother's speed leaves the barometer's scale for the height climbed, which is neither side's
/// on a barometric log: set aside there, it stands on the log's height.
fn smoothed(log: &FlightLog, kind: HeightKind) -> Result<smoother::Smoothed, smoother::Withheld> {
    match kind {
        HeightKind::Barometric => smoother::smooth(&without_gnss(log)),
        HeightKind::Geometric => smoother::smooth(log),
    }
}

/// One point of a line a figure draws.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct LinePoint {
    /// Seconds after the line's own liftoff.
    pub time_after_liftoff_s: f64,
    /// The value: a height above the pad, m, or a vertical speed, m/s, up.
    pub value: f64,
}

/// The log's lines, as a figure of the comparison draws them ([M7.3e][m7-3e]).
///
/// They are the samples [`compare`] sets against the simulation, from the log's liftoff to its
/// landing, or to its end where it reads none, but every one of them: [`Residuals::points`] drops
/// a sample past the simulated flight's end, and a figure shouldn't.
///
/// [m7-3e]: https://hpr.fusionspace.co/decisions-and-roadmap.html#m7-3e
#[derive(Debug, Clone, PartialEq)]
pub struct LoggedLines {
    /// The log's own height samples, unsmoothed, m above its pad.
    pub height_m: Vec<LinePoint>,
    /// The smoother's vertical speed, m/s, up, on the height's scale; `None` where the smoother
    /// gives none, as [`Comparison::speed_m_s`] says why.
    pub speed_m_s: Option<Vec<LinePoint>>,
}

/// `log`'s lines, read as `read`, on the clock `comparison` lined up: see [`LoggedLines`].
#[must_use]
pub fn logged_lines(log: &FlightLog, read: &Readings, comparison: &Comparison) -> LoggedLines {
    let window = Window::of(read, comparison.log_liftoff_s, log);
    let inside = |t: f64, value: f64| {
        let after = t - window.liftoff_s;
        // Written so that a time that isn't a number falls outside too, as in the residuals.
        ((0.0..=window.end_s).contains(&after) && value.is_finite()).then_some(LinePoint {
            time_after_liftoff_s: after,
            value,
        })
    };
    let height_m = logged_heights(log, read)
        .into_iter()
        .filter_map(|(t, height)| inside(t, height))
        .collect();
    let speed_m_s = smoothed(log, comparison.height_read_as)
        .ok()
        .map(|smoothed| {
            smoothed
                .time_s
                .iter()
                .zip(&smoothed.speed_m_s)
                .filter_map(|(&t, &speed)| inside(t, speed))
                .collect()
        });
    LoggedLines {
        height_m,
        speed_m_s,
    }
}

/// `log` with its GNSS altitude set aside.
fn without_gnss(log: &FlightLog) -> FlightLog {
    let mut log = log.clone();
    log.channels
        .retain(|channel| channel.quantity != Quantity::GnssAltitude);
    log
}

/// `cell` without a source or provenance: a simulated number wasn't measured. Its top acceleration
/// is the value, never a floor: the simulated accelerometer has no range to clip at, so a plateau
/// sampled twice alike isn't a sensor held at its limit.
fn unmeasured(what: What, cell: Cell) -> Cell {
    match cell {
        Cell::Read(given) => Cell::Read(timeline::Given {
            source: None,
            provenance: None,
            interval: None,
            is_floor: given.is_floor && what != What::TopAcceleration,
            ..given
        }),
        withheld @ Cell::Withheld { .. } => withheld,
    }
}

/// `logged − simulated` if both are whole values.
fn difference(logged: &Cell, simulated: &Cell) -> Option<f64> {
    match (logged, simulated) {
        (Cell::Read(logged), Cell::Read(simulated)) if !logged.is_floor && !simulated.is_floor => {
            Some(logged.value - simulated.value)
        }
        _ => None,
    }
}

/// The part of the log's clock compared, and its phases, on the log's own readings.
#[derive(Debug, Clone)]
struct Window {
    liftoff_s: f64,
    /// When the log's flight ends, s after liftoff.
    end_s: f64,
    /// Each phase and when it ends, s after liftoff, in order.
    phases: Vec<(Phase, f64)>,
}

impl Window {
    fn of(read: &Readings, liftoff_s: f64, log: &FlightLog) -> Self {
        let (track_s, _) = readings::height_track(log).unwrap_or_default();
        let last = track_s.last().copied().unwrap_or(liftoff_s);
        let end_s = read
            .landing
            .value()
            .map_or(last, |landing| landing.time_s)
            .max(liftoff_s)
            - liftoff_s;
        let apogee = read
            .apogee
            .value()
            .filter(|apogee| !apogee.is_floor)
            .map(|apogee| apogee.time_s - liftoff_s)
            .filter(|&time_s| time_s > 0.0 && time_s <= end_s);
        let burnout = read
            .burnout
            .value()
            .filter(|burnout| !burnout.is_floor)
            .map(|burnout| burnout.time_s - liftoff_s);
        let phases = match (apogee, burnout) {
            (Some(apogee), Some(burnout)) if burnout > 0.0 && burnout < apogee => vec![
                (Phase::Boost, burnout),
                (Phase::Coast, apogee),
                (Phase::Descent, end_s),
            ],
            (Some(apogee), _) => vec![(Phase::Ascent, apogee), (Phase::Descent, end_s)],
            (None, _) => vec![(Phase::Flight, end_s)],
        };
        Self {
            liftoff_s,
            end_s,
            phases,
        }
    }

    /// `samples`' residuals: each `(time on the log's clock, value, its standard error)` less
    /// `value_of` the simulated moment the same time after the simulated liftoff.
    fn residuals(
        &self,
        samples: impl Iterator<Item = (f64, f64, Option<f64>)>,
        simulated: &Simulated,
        simulated_liftoff_s: f64,
        value_of: impl Fn(&Moment) -> f64,
    ) -> Residuals {
        let mut points = Vec::new();
        let mut past_simulation = 0;
        for (t, logged, logged_sd) in samples {
            let after = t - self.liftoff_s;
            // Written so that a time that isn't a number falls outside too.
            if !(0.0..=self.end_s).contains(&after) || !logged.is_finite() {
                continue;
            }
            let Some(moment) = simulated.at(simulated_liftoff_s + after) else {
                past_simulation += 1;
                continue;
            };
            let simulated = value_of(&moment);
            points.push(Point {
                time_after_liftoff_s: after,
                logged,
                logged_sd,
                simulated,
                residual: logged - simulated,
            });
        }
        let mut phases = Vec::with_capacity(self.phases.len());
        let mut start_s = 0.0;
        for &(phase, end_s) in &self.phases {
            let last = phase == Phase::Descent || phase == Phase::Flight;
            let inside: Vec<&Point> = points
                .iter()
                .filter(|point| {
                    let t = point.time_after_liftoff_s;
                    t >= start_s && (t < end_s || (last && t <= end_s))
                })
                .collect();
            if let Some(summary) = summarize(phase, start_s, end_s, &inside) {
                phases.push(summary);
            }
            start_s = end_s;
        }
        Residuals {
            points,
            phases,
            past_simulation,
        }
    }
}

/// How `points` fall; `None` for none.
fn summarize(phase: Phase, start_s: f64, end_s: f64, points: &[&Point]) -> Option<Summary> {
    let extreme = points
        .iter()
        .max_by(|a, b| a.residual.abs().total_cmp(&b.residual.abs()))?;
    let count = points.len() as f64;
    let sum = points.iter().fold(0.0, |sum, point| sum + point.residual);
    let squares = points
        .iter()
        .fold(0.0, |sum, point| sum + point.residual * point.residual);
    Some(Summary {
        phase,
        start_s,
        end_s,
        samples: points.len(),
        mean: sum / count,
        rms: (squares / count).sqrt(),
        largest: extreme.residual,
        largest_at_s: extreme.time_after_liftoff_s,
    })
}

/// A flight drawn from a formula, for the fit's tests.
#[cfg(test)]
pub(crate) mod tests_support {
    use hpr_core::DVec3;
    use hpr_core::frames::LaunchFrame;
    use hpr_core::geodesy::Geodetic;

    use super::{Moment, Simulated};

    /// A flight of height, east and north at each 0.01 s to `until_s`, none of it in the air's
    /// reading: a barometer reads what was climbed.
    pub(crate) fn simulated_of(until_s: f64, flight: impl Fn(f64) -> (f64, f64, f64)) -> Simulated {
        simulated_at_mach(until_s, 0.0, flight)
    }

    /// As [`simulated_of`], at `mach` throughout.
    pub(crate) fn simulated_at_mach(
        until_s: f64,
        mach: f64,
        flight: impl Fn(f64) -> (f64, f64, f64),
    ) -> Simulated {
        let steps = (until_s / 0.01).ceil() as u32;
        let moments = (0..=steps)
            .map(|k| {
                let time_s = 0.01 * f64::from(k);
                let (height_m, east_m, north_m) = flight(time_s);
                Moment {
                    time_s,
                    height_m,
                    reading_m: height_m,
                    speed_m_s: 0.0,
                    reading_speed_m_s: 0.0,
                    axial_specific_force_m_s2: 0.0,
                    east_m,
                    north_m,
                    flat_up_m: height_m,
                    mach,
                    port_m: 0.0,
                }
            })
            .collect();
        // Any site will do: nothing here asks where the flight is.
        let site = Geodetic::from_degrees(0.0, 0.0, 0.0).unwrap();
        Simulated {
            moments,
            frame: LaunchFrame::wgs84(site).unwrap(),
            start_enu_m: DVec3::ZERO,
            attitudes_wxyz: Vec::new(),
        }
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "a test stops at the failure (clippy.toml)"
)]
mod tests {
    use std::sync::Arc;

    use hpr_atmos::{AtmosphereModel, Ussa76};
    use hpr_core::geodesy::Geodetic;

    use super::*;

    /// A flight in closed form: 3 s at 60 m/s², a coast under gravity, 8 m/s down on a canopy.
    /// The height and speed at `t` s after ignition.
    fn flown(t: f64) -> (f64, f64, f64) {
        const G: f64 = 9.8;
        const BOOST: f64 = 60.0;
        const BURN_S: f64 = 3.0;
        const DESCENT: f64 = 8.0;
        if t <= BURN_S {
            return (0.5 * BOOST * t * t, BOOST * t, BOOST + G);
        }
        let burnout_m = 0.5 * BOOST * BURN_S * BURN_S;
        let burnout_speed = BOOST * BURN_S;
        let coast_s = burnout_speed / G;
        let top_m = burnout_m + burnout_speed * burnout_speed / (2.0 * G);
        if t <= BURN_S + coast_s {
            let after = t - BURN_S;
            let height = burnout_m + burnout_speed * after - 0.5 * G * after * after;
            return (height, burnout_speed - G * after, 0.0);
        }
        let after = t - BURN_S - coast_s;
        ((top_m - DESCENT * after).max(0.0), -DESCENT, G)
    }

    /// When the closed-form flight lands, s.
    fn landed_s() -> f64 {
        let mut t = 0.0;
        while flown(t + 0.01).0 > 0.0 {
            t += 0.01;
        }
        t
    }

    fn environment(atmosphere: Option<AtmosphereModel>) -> Environment {
        let site = Geodetic::from_degrees(35.0, -106.0, 1000.0).unwrap();
        let mut environment = Environment::standard(site).unwrap();
        if let Some(atmosphere) = atmosphere {
            environment.atmosphere = Arc::new(atmosphere);
        }
        environment
    }

    fn simulated(environment: &Environment, height: impl Fn(f64) -> (f64, f64, f64)) -> Simulated {
        let end = landed_s() + 0.01;
        let samples = (0..=(end / 0.01) as usize)
            .map(|i| {
                let time_s = i as f64 * 0.01;
                let (height_m, speed, force) = height(time_s);
                TruthSample {
                    time_s,
                    height_m,
                    vertical_speed_m_s: speed,
                    axial_specific_force_m_s2: force,
                    mach: 0.0,
                    dynamic_pressure_pa: 0.0,
                    position_enu_m: [0.0, 0.0, height_m],
                    velocity_enu_m_s: [0.0, 0.0, speed],
                }
            })
            .collect();
        Simulated::new(samples, environment).unwrap()
    }

    /// A log of the closed-form flight at 20 Hz, its clock running `pad_s` before ignition.
    fn logged(pad_s: f64, height: impl Fn(f64) -> f64) -> FlightLog {
        logged_every(0.05, pad_s, height)
    }

    /// The same every `interval_s`.
    fn logged_every(interval_s: f64, pad_s: f64, height: impl Fn(f64) -> f64) -> FlightLog {
        let rows = ((landed_s() + pad_s + 20.0) / interval_s) as usize;
        let time_s: Vec<f64> = (0..rows).map(|i| i as f64 * interval_s).collect();
        let altitude_m = time_s
            .iter()
            .map(|&clock| height((clock - pad_s).max(0.0).min(landed_s())))
            .collect();
        FlightLog {
            format: LogFormat::GenericTable,
            logger: "a test's".to_owned(),
            serial_number: None,
            firmware: None,
            flight_number: None,
            stated: Stated::default(),
            time_s,
            altitude_m,
            vertical_speed_m_s: None,
            temperature_k: None,
            battery_v: None,
            channels: Vec::new(),
            events: Vec::new(),
            notes: Vec::new(),
        }
    }

    /// `log` with every tenth of its samples past `from_s` on its clock, as a logger that slows
    /// after apogee writes.
    fn slowed(mut log: FlightLog, from_s: f64) -> FlightLog {
        let first = log.time_s.partition_point(|&t| t <= from_s);
        let kept = |values: &[f64]| -> Vec<f64> {
            values
                .iter()
                .enumerate()
                .filter(|&(i, _)| i < first || (i - first + 1).is_multiple_of(10))
                .map(|(_, &value)| value)
                .collect()
        };
        (log.time_s, log.altitude_m) = (kept(&log.time_s), kept(&log.altitude_m));
        log
    }

    /// A log 20 times a second to apogee and twice after is compared at its climb's rate. It warns
    /// in 3 m steps and not in 1 cm ones, and both liftoffs fall within a sample of where the
    /// flight has climbed 2 m: 30 t² = 2, 0.258 s after ignition. Read at the descent's half
    /// second, the simulated liftoff came at ignition itself, so an over-predicted climb looked
    /// closer than it was, and the warning that says so stayed silent.
    #[test]
    fn a_log_that_slows_after_apogee_is_read_at_its_climbs_rate() {
        let environment = environment(None);
        let simulation = simulated(&environment, flown);
        let against = |step_m: f64| {
            let log = slowed(
                logged(3.0, |t| (flown(t).0 / step_m).round() * step_m),
                24.5,
            );
            assert!(median_interval_s(&log.time_s).unwrap() > 0.4);
            compare(
                &log,
                &readings::read(&log),
                &simulation,
                Some(HeightKind::Geometric),
            )
            .unwrap()
        };
        // 1 ft is a common altimeter's step, and 47 ms of the bound.
        for step_m in [3.0, 0.3048] {
            assert_eq!(against(step_m).issues(), [ComparisonIssue::Liftoffs]);
        }
        let fine = against(0.01);
        assert_eq!(fine.issues(), []);
        assert!((fine.simulated_interval_s - 0.05).abs() < 1e-9);
        for after_ignition_s in [fine.log_liftoff_s - 3.0, fine.simulated_liftoff_s] {
            assert!(
                (0.208 - 1e-9..=0.2582).contains(&after_ignition_s),
                "{after_ignition_s}"
            );
        }
    }

    /// A log that samples its pad once a second and its flight 20 times warns: its liftoff is read
    /// up to a second early, so a climb the simulation under-predicts looks closer than it is. So
    /// does one that drops out at ignition. One lost sample doesn't.
    #[test]
    fn a_log_with_a_gap_at_its_liftoff_warns_of_it() {
        let environment = environment(None);
        let simulation = simulated(&environment, flown);
        // The flight lifts off at `pad_s`; the samples kept are those `kept` holds for.
        let against_after = |pad_s: f64, kept: &dyn Fn(f64) -> bool| {
            let mut log = logged(pad_s, |t| (flown(t).0 / 0.01).round() * 0.01);
            let held: Vec<bool> = log.time_s.iter().map(|&t| kept(t)).collect();
            let mut at = held.iter();
            log.time_s.retain(|_| *at.next().unwrap());
            let mut at = held.iter();
            log.altitude_m.retain(|_| *at.next().unwrap());
            compare(
                &log,
                &readings::read(&log),
                &simulation,
                Some(HeightKind::Geometric),
            )
            .unwrap()
        };
        let against = |kept: &dyn Fn(f64) -> bool| against_after(3.0, kept);
        let slow_pad = |t: f64| t > 9.49 || (t - (t - 0.5).round() - 0.5).abs() < 1e-6;
        let warned = against_after(9.0, &slow_pad);
        assert_eq!(warned.issues(), [ComparisonIssue::Liftoffs]);
        assert!((warned.simulated_interval_s - 0.05).abs() < 1e-9);
        let dropout = |t: f64| !(2.81..=3.29).contains(&t);
        assert_eq!(against(&dropout).issues(), [ComparisonIssue::Liftoffs]);
        // The clock runs on through the same dropout, with no height in its rows.
        let mut blank = logged(3.0, |t| (flown(t).0 / 0.01).round() * 0.01);
        for (&t, height) in blank.time_s.iter().zip(&mut blank.altitude_m) {
            if !dropout(t) {
                *height = f64::NAN;
            }
        }
        let read_blank = |blank: &FlightLog| {
            let read = readings::read(blank);
            compare(blank, &read, &simulation, Some(HeightKind::Geometric)).unwrap()
        };
        assert_eq!(read_blank(&blank).issues(), [ComparisonIssue::Liftoffs]);
        let read_s = |log: &FlightLog| readings::read(log).liftoff.value().unwrap().time_s;
        // One blank height beside the liftoff read, before it or after, is one lost sample.
        let fine = logged(3.0, |t| (flown(t).0 / 0.01).round() * 0.01);
        let on_time = read_s(&fine);
        let at = fine.time_s.partition_point(|&t| t < on_time - 1e-9);
        for row in at - 2..=at + 2 {
            let mut one = fine.clone();
            one.altitude_m[row] = f64::NAN;
            assert_eq!(read_blank(&one).issues(), [], "row {row}, liftoff's {at}");
        }
        // Nor do rows with no height between every two that hold one, as a table of sensors read at
        // several rates has: the same samples, read as closely.
        let mut mixed = fine.clone();
        (mixed.time_s, mixed.altitude_m) = fine
            .time_s
            .iter()
            .zip(&fine.altitude_m)
            .flat_map(|(&t, &height)| [(t, height), (t + 0.01, f64::NAN), (t + 0.02, f64::NAN)])
            .unzip();
        let compared = read_blank(&mixed);
        assert_eq!(compared.issues(), []);
        assert!((compared.simulated_interval_s - 0.05).abs() < 1e-9);
        // So does one over half a second that opens a sample past the liftoff read: the reader's
        // median reaches across it, and the bound holds it.
        let later = |t: f64| !(on_time + 0.06..=on_time + 0.61).contains(&t);
        assert_eq!(against(&later).issues(), [ComparisonIssue::Liftoffs]);
        let lost = |t: f64| (t - 3.25).abs() > 1e-6;
        assert_eq!(against(&lost).issues(), []);
        // A pad sampled once a second, and the flight's rate from the last sample on it: the gap is
        // before a liftoff read as closely as the simulation's. The pad lasts 6 s longer here, as no pad is read
        // from the first three samples alone.
        let on_time = on_time + 6.0;
        let until =
            |t: f64| t > on_time - 0.01 || (t - t.round()).abs() < 1e-6 && t < on_time - 0.5;
        assert_eq!(against_after(9.0, &until).issues(), []);
    }

    /// The comparing guide links each of the smoother's issues a comparison's speeds can carry, in
    /// its list of the smoother's warnings.
    #[test]
    fn the_guide_links_every_smoother_issue_a_speed_can_carry() {
        let page = include_str!("../../../docs/comparing-a-flight.md");
        let from = page.find("**The smoother's**").unwrap();
        let until = page.find("**The simulated flight's**").unwrap();
        let listed = &page[from..until];
        for issue in smoother::SmootherIssue::ALL {
            if issue.bears_on_speed() {
                let link = format!("issues/{})", issue.number());
                assert!(listed.contains(&link), "#{} isn't linked", issue.number());
            }
        }
    }

    fn rms_of(comparison: &Comparison, phase: Phase) -> Summary {
        *comparison
            .height_m
            .phases
            .iter()
            .find(|summary| summary.phase == phase)
            .unwrap_or_else(|| panic!("no {phase:?} in {:?}", comparison.height_m.phases))
    }

    fn row(comparison: &Comparison, what: What) -> &Row {
        comparison.rows.iter().find(|row| row.what == what).unwrap()
    }

    /// A log of the same flight the simulation flew compares as nothing, on any log clock: a
    /// mutation of the clock's sign or of `pad_m` fails it.
    #[test]
    fn the_same_flight_leaves_almost_nothing() {
        let environment = environment(None);
        let simulation = simulated(&environment, flown);
        for pad_s in [20.0, 37.3] {
            let log = logged(pad_s, |t| flown(t).0 + 12.0);
            let comparison = compare(
                &log,
                &readings::read(&log),
                &simulation,
                Some(HeightKind::Geometric),
            )
            .unwrap();
            for summary in &comparison.height_m.phases {
                // Noise-free and stepless: only the clocks' sampling is left.
                assert!(summary.rms < 1.0, "{pad_s}: {summary:?}");
            }
            assert_eq!(comparison.height_m.past_simulation, 0);
            assert!(comparison.reaches_landing);
            // One saved while the readings' and the speeds' issues had others in them, since
            // fixed, still loads without those.
            let mut saved = serde_json::to_value(&comparison).unwrap();
            for (list, fixed) in [
                (
                    "reading_issues",
                    &[
                        "pad_noise",
                        "first_samples",
                        "charge_transient",
                        "shorter_pad",
                        "synthetic_rates",
                        "gain_band",
                    ][..],
                ),
                ("speed_issues", &["shorter_pad", "synthetic_rates"][..]),
            ] {
                let issues = saved[list].as_array_mut().unwrap();
                issues.extend(fixed.iter().map(|&name| serde_json::Value::from(name)));
            }
            let loaded: Comparison = serde_json::from_value(saved).unwrap();
            assert_eq!(loaded.reading_issues, comparison.reading_issues);
            assert_eq!(loaded.speed_issues, comparison.speed_issues);
            let apogee = row(&comparison, What::ApogeeHeight);
            assert!(
                apogee.logged_minus_simulated.unwrap().abs() < 1.0,
                "{apogee:?}"
            );
        }
    }

    /// Issue #1262's two parts, each from both sides of its condition. A noise-free, stepless log
    /// has its liftoff read as the simulation's is, so the liftoffs' part is silent; a log in 3 m
    /// steps has a wider allowance, reads its liftoff no earlier, and warns. The day's-air part
    /// warns on a height read as a barometer's and not on a height climbed. The smoothed speeds
    /// carry the smoother's issues that bear on a speed.
    #[test]
    fn a_comparison_warns_of_what_makes_it_look_closer() {
        let environment = environment(None);
        let simulation = simulated(&environment, flown);
        let against = |log: &FlightLog, kind: HeightKind| {
            compare(log, &readings::read(log), &simulation, Some(kind)).unwrap()
        };
        let clean = logged(20.0, |t| flown(t).0);
        let climbed = against(&clean, HeightKind::Geometric);
        assert!(!climbed.log_liftoff_reads_looser);
        assert_eq!(climbed.issues(), []);
        let barometric = against(&clean, HeightKind::Barometric);
        assert!(!barometric.log_liftoff_reads_looser);
        assert_eq!(barometric.issues(), [ComparisonIssue::DaysAir]);

        let stepped = logged(20.0, |t| (flown(t).0 / 3.0).round() * 3.0);
        let climbed_in_steps = against(&stepped, HeightKind::Geometric);
        assert!(climbed_in_steps.log_liftoff_reads_looser);
        assert_eq!(climbed_in_steps.issues(), [ComparisonIssue::Liftoffs]);
        // The wider allowance reads the stepped log's liftoff no earlier than the clean log's.
        assert!(
            climbed_in_steps.log_liftoff_s >= climbed.log_liftoff_s,
            "{} against {}",
            climbed_in_steps.log_liftoff_s,
            climbed.log_liftoff_s
        );
        assert_eq!(
            against(&stepped, HeightKind::Barometric).issues(),
            [ComparisonIssue::Liftoffs, ComparisonIssue::DaysAir]
        );
        for issue in ComparisonIssue::ALL {
            assert_eq!(issue.number(), 1262);
            assert!(issue.message().starts_with("issue #1262: "));
            assert!(issue.url().ends_with("/issues/1262"));
        }

        // The speeds are the smoother's, of a barometer alone: its intervals' issues (the
        // synthetic noise's, the barometer's and no real flight's), the day's air on its prior,
        // its speed's own, and a Blue Raven's charge outlasting its window, as the table may be
        // one and a charge de-weighted its barometer (#1950). The apogee's isn't a speed's.
        assert!(matches!(climbed.speed_m_s, Speed::Read(_)));
        let numbers: Vec<u32> = climbed.speed_issues.iter().map(|i| i.number()).collect();
        assert_eq!(numbers, [725, 958, 981, 1041, 1760, 1950]);
        // A track whose apogee is past its reading's bound: that issue is a height's, and the
        // speeds leave it out.
        let mut past = smoother::smooth(&clean).unwrap();
        past.health.apogee_past_reading_bound = true;
        let met: Vec<u32> = past.issues().iter().map(|i| i.number()).collect();
        assert_eq!(met, [725, 958, 981, 1041, 1073, 1760, 1950]);
        let of_the_speeds: Vec<u32> = issues_of_the_speeds(&past)
            .iter()
            .map(|i| i.number())
            .collect();
        assert_eq!(of_the_speeds, [725, 958, 981, 1041, 1760, 1950]);
    }

    /// With ignition between a slower log's samples, the clocks' offset is all that's left, and it
    /// isn't small: the report's page quotes this size.
    #[test]
    fn ignition_between_samples_leaves_the_clocks_offset() {
        let environment = environment(None);
        let simulation = simulated(&environment, flown);
        let log = logged_every(0.2, 37.3, |t| flown(t).0 + 12.0);
        let comparison = compare(
            &log,
            &readings::read(&log),
            &simulation,
            Some(HeightKind::Geometric),
        )
        .unwrap();
        let ascent = comparison
            .height_m
            .phases
            .iter()
            .find(|summary| matches!(summary.phase, Phase::Ascent | Phase::Boost))
            .unwrap();
        assert!((9.0..12.0).contains(&ascent.rms), "{ascent:?}");
    }

    /// The residual is logged less simulated: a log that flew 10% higher reads positive.
    #[test]
    fn a_residual_is_logged_less_simulated() {
        let environment = environment(None);
        let simulation = simulated(&environment, flown);
        let log = logged(20.0, |t| 1.1 * flown(t).0);
        let comparison = compare(
            &log,
            &readings::read(&log),
            &simulation,
            Some(HeightKind::Geometric),
        )
        .unwrap();
        let top_m = flown(3.0 + 180.0 / 9.8).0;
        let apogee = row(&comparison, What::ApogeeHeight);
        let difference = apogee.logged_minus_simulated.unwrap();
        assert!(
            (difference - 0.1 * top_m).abs() < 2.0,
            "{difference} of {top_m}"
        );
        assert!(rms_of(&comparison, Phase::Descent).mean > 0.0);
        // Climbing a tenth faster, its speed residual is positive too.
        let Speed::Read(speed) = &comparison.speed_m_s else {
            panic!("{:?}", comparison.speed_m_s);
        };
        let climb = speed
            .phases
            .iter()
            .find(|summary| summary.phase != Phase::Descent)
            .unwrap();
        assert!(climb.mean > 1.0, "{climb:?}");
        // And the document says the same of a sample as of its summary.
        let point = comparison.height_m.points.last().unwrap();
        assert_eq!(point.residual, point.logged - point.simulated);
        let largest = comparison
            .height_m
            .points
            .iter()
            .map(|point| point.residual)
            .fold(f64::MIN, f64::max);
        assert!((largest - 0.1 * top_m).abs() < 5.0, "{largest} of {top_m}");
    }

    /// On a warm day a barometer reads low. Read as a barometer, the simulation matches a log
    /// that does; read as a height climbed, it is off by the closed form's ratio.
    #[test]
    fn a_barometric_log_is_compared_with_a_barometers_reading() {
        let warm = AtmosphereModel::Standard(Ussa76::with_offset(20.0, 101_325.0).unwrap());
        let environment = environment(Some(warm));
        let simulation = simulated(&environment, flown);
        let barometer = Barometer::on_pad(environment.atmosphere.as_ref(), 1000.0, 0.0).unwrap();
        let log = logged(20.0, |t| barometer.reading_m(flown(t).0).unwrap());
        let read = readings::read(&log);
        let by_barometer = compare(&log, &read, &simulation, Some(HeightKind::Barometric)).unwrap();
        let by_height = compare(&log, &read, &simulation, Some(HeightKind::Geometric)).unwrap();
        let apogee = |comparison: &Comparison| {
            row(comparison, What::ApogeeHeight)
                .logged_minus_simulated
                .unwrap()
        };
        assert!(apogee(&by_barometer).abs() < 1.0, "{by_barometer:?}");
        // 20 K warm: the barometer reads about 7% low, the flattering side for a waiver.
        let top_m = flown(3.0 + 180.0 / 9.8).0;
        let low = -apogee(&by_height) / top_m;
        assert!((0.05..0.09).contains(&low), "{low}");
        // Sample by sample too: the height's residuals and the speed's follow the same reading.
        let largest = |points: &[Point]| {
            points
                .iter()
                .fold(0.0_f64, |most, point| most.max(point.residual.abs()))
        };
        assert!(
            largest(&by_barometer.height_m.points) < 0.01 * top_m,
            "{}",
            largest(&by_barometer.height_m.points)
        );
        assert!(largest(&by_height.height_m.points) > 0.05 * top_m);
        let coast_rms = |comparison: &Comparison| {
            let Speed::Read(speed) = &comparison.speed_m_s else {
                panic!("{:?}", comparison.speed_m_s);
            };
            speed
                .phases
                .iter()
                .find(|summary| summary.phase != Phase::Descent)
                .unwrap()
                .rms
        };
        assert!(
            coast_rms(&by_barometer) < coast_rms(&by_height),
            "{} against {}",
            coast_rms(&by_barometer),
            coast_rms(&by_height)
        );
    }

    /// The speed's residual is against the rate a barometer's reading changes when the log's
    /// height is a barometer's, as a speed taken from such a log is.
    #[test]
    fn a_barometers_rate_is_the_speed_times_its_slope() {
        let warm = AtmosphereModel::Standard(Ussa76::with_offset(20.0, 101_325.0).unwrap());
        let environment = environment(Some(warm));
        let simulation = simulated(&environment, flown);
        let moment = simulation.at(10.0).unwrap();
        let barometer = Barometer::on_pad(environment.atmosphere.as_ref(), 1000.0, 0.0).unwrap();
        let (height_m, speed, _) = flown(10.0);
        let slope = (barometer.reading_m(height_m + 0.5).unwrap()
            - barometer.reading_m(height_m - 0.5).unwrap())
            / 1.0;
        assert!(slope < 0.97, "{slope}");
        assert!((moment.reading_speed_m_s - speed * slope).abs() < 1e-3 * speed);
        assert!((moment.speed_m_s - speed).abs() < 1e-9);
    }

    /// A barometric log with a GNSS receiver: fused, the smoother's speed would climb off the
    /// barometer's scale, 7% high on a day 20 K warm, for no real difference in the flight.
    #[test]
    fn a_gnss_channel_leaves_the_speed_on_the_barometers_scale() {
        let warm = AtmosphereModel::Standard(Ussa76::with_offset(20.0, 101_325.0).unwrap());
        let environment = environment(Some(warm));
        let simulation = simulated(&environment, flown);
        let barometer = Barometer::on_pad(environment.atmosphere.as_ref(), 1000.0, 0.0).unwrap();
        let plain = logged(20.0, |t| barometer.reading_m(flown(t).0).unwrap());
        let mut with_gnss = plain.clone();
        with_gnss.channels.push(Channel::new(
            "GPS Altitude",
            Quantity::GnssAltitude,
            plain.time_s.clone(),
            plain
                .time_s
                .iter()
                .map(|&clock| flown((clock - 20.0).clamp(0.0, landed_s())).0)
                .collect(),
        ));
        let speed = |log: &FlightLog| {
            let comparison = compare(log, &readings::read(log), &simulation, None).unwrap();
            let Speed::Read(speed) = comparison.speed_m_s else {
                panic!("{:?}", comparison.speed_m_s);
            };
            speed.phases[0].mean
        };
        assert_eq!(speed(&plain), speed(&with_gnss));
    }

    /// Every source stands for what the page says it stands for.
    #[test]
    fn a_tracks_source_says_what_its_height_stands_for() {
        for source in [Source::Barometer, Source::Pressure, Source::AltitudeChannel] {
            assert_eq!(HeightKind::of(source), HeightKind::Barometric);
        }
        for source in [Source::Gnss, Source::Accelerometer] {
            assert_eq!(HeightKind::of(source), HeightKind::Geometric);
        }
    }

    /// A slow log's samples are compared from its first after liftoff, none counted as past the
    /// flight, and the simulation read at the log's own interval, up to the coarsest the reader
    /// takes.
    #[test]
    fn a_slow_logs_simulation_is_read_at_its_interval() {
        let environment = environment(None);
        let simulation = simulated(&environment, flown);
        for interval_s in [0.33, 0.7, 0.9, 1.5] {
            let log = logged_every(interval_s, 20.0, |t| flown(t).0);
            let comparison = compare(
                &log,
                &readings::read(&log),
                &simulation,
                Some(HeightKind::Geometric),
            )
            .unwrap();
            let read_at = comparison.simulated_interval_s;
            assert!(
                (read_at - interval_s).abs() < 1e-9,
                "{interval_s}: {read_at}"
            );
            // The landing's reading can lie a sample past the simulated ground, but nothing at the
            // start is counted as past the flight.
            assert!(comparison.height_m.past_simulation <= 2, "{interval_s}");
            let first = comparison.height_m.points[0].time_after_liftoff_s;
            assert_eq!(first, 0.0, "{interval_s}");
            let apogee = row(&comparison, What::ApogeeHeight);
            let difference = apogee.logged_minus_simulated.unwrap_or(0.0);
            assert!(difference.abs() < 30.0, "{interval_s}: {apogee:?}");
        }
    }

    /// A simulation landing before the log does leaves samples compared with nothing, counted.
    #[test]
    fn samples_past_the_simulation_are_counted_not_compared() {
        let environment = environment(None);
        // The canopy twice the speed down: the simulation lands long before the log.
        let simulation = {
            let end = 3.0 + 180.0 / 9.8 + 20.0;
            let samples: Vec<TruthSample> = (0..=(end / 0.01) as usize)
                .map(|i| {
                    let t = i as f64 * 0.01;
                    let (height_m, speed, force) = flown(t);
                    TruthSample {
                        time_s: t,
                        height_m,
                        vertical_speed_m_s: speed,
                        axial_specific_force_m_s2: force,
                        mach: 0.0,
                        dynamic_pressure_pa: 0.0,
                        position_enu_m: [0.0; 3],
                        velocity_enu_m_s: [0.0; 3],
                    }
                })
                .collect();
            Simulated::new(samples, &environment).unwrap()
        };
        let log = logged(20.0, |t| flown(t).0);
        let comparison = compare(
            &log,
            &readings::read(&log),
            &simulation,
            Some(HeightKind::Geometric),
        )
        .unwrap();
        assert!(comparison.height_m.past_simulation > 100);
        let last = comparison.height_m.points.last().unwrap();
        assert!(
            last.time_after_liftoff_s < 3.0 + 180.0 / 9.8 + 20.0 + 0.1,
            "{last:?}"
        );
    }

    /// A figure's logged lines keep every sample from liftoff to the landing, past the simulated
    /// flight's end too, which the residuals drop; and the speed is the smoother's on the same clock.
    #[test]
    fn the_logged_lines_run_from_liftoff_to_the_landing() {
        let environment = environment(None);
        // The simulation stops 20 s after apogee, long before the log lands.
        let end = 3.0 + 180.0 / 9.8 + 20.0;
        let simulation = simulated(
            &environment,
            |t| if t <= end { flown(t) } else { flown(end) },
        );
        let simulation = Simulated {
            moments: simulation
                .moments
                .iter()
                .filter(|moment| moment.time_s <= end)
                .copied()
                .collect(),
            ..simulation
        };
        let log = logged(20.0, |t| flown(t).0);
        let read = readings::read(&log);
        let comparison = compare(&log, &read, &simulation, Some(HeightKind::Geometric)).unwrap();
        assert!(comparison.height_m.past_simulation > 100);
        let lines = logged_lines(&log, &read, &comparison);
        let first = lines.height_m.first().unwrap();
        let last = lines.height_m.last().unwrap();
        assert!(first.time_after_liftoff_s >= 0.0 && first.time_after_liftoff_s < 0.05);
        // To the landing the reader finds, within a sample of the closed form's.
        let landing_s = read.landing.value().unwrap().time_s - comparison.log_liftoff_s;
        assert!(
            (last.time_after_liftoff_s - landing_s).abs() < 1e-9,
            "{last:?}"
        );
        assert!((landing_s - landed_s()).abs() < 0.5, "{landing_s}");
        assert_eq!(
            lines.height_m.len(),
            comparison.height_m.points.len() + comparison.height_m.past_simulation
        );
        // The heights are the log's own samples less its pad, as the residuals take them.
        for point in &comparison.height_m.points {
            let drawn = lines
                .height_m
                .iter()
                .find(|line| line.time_after_liftoff_s == point.time_after_liftoff_s)
                .unwrap();
            assert_eq!(drawn.value, point.logged);
        }
        let speed = lines.speed_m_s.unwrap();
        let Speed::Read(residuals) = &comparison.speed_m_s else {
            panic!("{:?}", comparison.speed_m_s);
        };
        assert!(speed.len() >= residuals.points.len());
        // The climb's top speed, 180 m/s at burnout, within the smoother's lag.
        let top = speed
            .iter()
            .fold(0.0_f64, |most, point| most.max(point.value));
        assert!((top - 180.0).abs() < 10.0, "{top}");
    }

    /// A simulation's lines start at its liftoff on the comparison's clock and run to its end, read
    /// as the log's sensor reads them: on a warm day a barometer's reading and its rate fall short
    /// of the height climbed and its speed.
    #[test]
    fn the_simulated_lines_are_read_as_the_log_is() {
        let warm = AtmosphereModel::Standard(Ussa76::with_offset(20.0, 101_325.0).unwrap());
        let environment = environment(Some(warm));
        let simulation = simulated(&environment, flown);
        let liftoff_s = 0.3;
        let (heights, speeds) = simulation.read_lines(HeightKind::Barometric, liftoff_s);
        let (climbed, rates) = simulation.read_lines(HeightKind::Geometric, liftoff_s);
        assert_eq!(heights.len(), speeds.len());
        assert_eq!(heights.first().unwrap().time_after_liftoff_s, 0.0);
        assert!((climbed.first().unwrap().value - flown(liftoff_s).0).abs() < 1e-9);
        let last = simulation.moments.last().unwrap();
        assert_eq!(
            heights.last().unwrap().time_after_liftoff_s,
            last.time_s - liftoff_s
        );
        let top = |line: &[LinePoint]| line.iter().fold(0.0_f64, |most, p| most.max(p.value));
        let top_m = flown(3.0 + 180.0 / 9.8).0;
        assert!((top(&climbed) - top_m).abs() < 1.0, "{}", top(&climbed));
        // About 7% low at 20 K warm, as a_barometric_log_is_compared_with_a_barometers_reading.
        let low = 1.0 - top(&heights) / top(&climbed);
        assert!((0.05..0.09).contains(&low), "{low}");
        assert!(top(&speeds) < top(&rates));
        // Before the flight's first moment, the lines start from that moment.
        let (early, _) = simulation.read_lines(HeightKind::Geometric, -1.0);
        assert_eq!(early.len(), simulation.moments.len());
        assert_eq!(early[0].time_after_liftoff_s, 1.0);
        // A liftoff that isn't a number gives no lines, not a panic.
        let (none, no_rates) = simulation.read_lines(HeightKind::Barometric, f64::NAN);
        assert!(none.is_empty() && no_rates.is_empty());
        assert!(simulation.at(f64::NAN).is_none());
    }

    /// A reading keeps the provenance M7.2 gave it; the simulation's states none.
    #[test]
    fn a_reading_keeps_its_provenance_beside_a_simulated_number() {
        let environment = environment(None);
        let simulation = simulated(&environment, flown);
        let log = logged(20.0, |t| flown(t).0);
        let read = readings::read(&log);
        let comparison = compare(&log, &read, &simulation, Some(HeightKind::Geometric)).unwrap();
        let apogee = read.apogee.value().unwrap();
        let top = row(&comparison, What::ApogeeHeight);
        let Cell::Read(logged) = &top.logged else {
            panic!("{top:?}");
        };
        assert_eq!(logged.provenance, Some(apogee.provenance));
        assert_eq!(logged.source, Some(apogee.source));
        assert_eq!(logged.value, apogee.height_m);
        let Cell::Read(simulated) = &top.simulated else {
            panic!("{top:?}");
        };
        assert_eq!((simulated.provenance, simulated.source), (None, None));
        assert_eq!(simulated.interval, None);
        let speed = read.max_speed.value().unwrap();
        let Cell::Read(logged) = &row(&comparison, What::TopSpeed).logged else {
            panic!("no top speed");
        };
        assert_eq!(logged.provenance, Some(speed.provenance));
    }

    /// A log that holds its height only in a channel has the same residuals as one that holds it
    /// as its own altitude, and the simulation read at its sample interval.
    #[test]
    fn a_height_in_a_channel_is_the_logs_height() {
        let environment = environment(None);
        let simulation = simulated(&environment, flown);
        let mut log = logged(20.0, |t| flown(t).0);
        let own = compare(
            &log,
            &readings::read(&log),
            &simulation,
            Some(HeightKind::Geometric),
        )
        .unwrap();
        let time_s = std::mem::take(&mut log.time_s);
        let altitude_m = std::mem::take(&mut log.altitude_m);
        log.channels.push(Channel::new(
            "Altitude",
            Quantity::AltitudeAboveGround,
            time_s,
            altitude_m,
        ));
        let channel = compare(
            &log,
            &readings::read(&log),
            &simulation,
            Some(HeightKind::Geometric),
        )
        .unwrap();
        assert_eq!(channel.height_m.points.len(), own.height_m.points.len());
        assert!(!channel.height_m.points.is_empty());
        assert_eq!(channel.simulated_interval_s, own.simulated_interval_s);
    }

    /// The clocks alone are the comparison's own, on any log clock, and a log with no liftoff has
    /// none. A replay stands on this: the simulated flight's own liftoff falls on the log's.
    #[test]
    fn the_clocks_alone_are_the_comparisons() {
        let environment = environment(None);
        let simulation = simulated(&environment, flown);
        for pad_s in [20.0, 37.3] {
            let log = logged(pad_s, |t| flown(t).0);
            let read = readings::read(&log);
            for kind in [None, Some(HeightKind::Geometric)] {
                let alone = line_up(&log, &read, &simulation, kind).unwrap();
                let whole = compare(&log, &read, &simulation, kind).unwrap();
                assert_eq!(alone.height_read_as, whole.height_read_as);
                assert_eq!(alone.log_liftoff_s, whole.log_liftoff_s);
                assert_eq!(alone.simulated_liftoff_s, whole.simulated_liftoff_s);
                assert_eq!(alone.clock, whole.clock);
                assert_eq!(
                    alone.log_liftoff_reads_looser,
                    whole.log_liftoff_reads_looser
                );
                // The flight's own start falls `pad_s` into the log, which waited that long.
                let start_s = alone.log_liftoff_s - alone.simulated_liftoff_s;
                assert!((start_s - pad_s).abs() < 0.05, "{pad_s}: {start_s}");
            }
        }
    }

    /// The path is the flight's own samples, from where it starts, its height read as asked.
    #[test]
    fn the_path_is_the_flights_samples() {
        let environment = environment(None);
        let simulation = simulated(&environment, flown);
        let climbed = simulation.path(HeightKind::Geometric);
        let read = simulation.path(HeightKind::Barometric);
        assert_eq!(climbed.len(), simulation.moments.len());
        assert_eq!(climbed.len(), read.len());
        assert!(
            climbed
                .windows(2)
                .all(|pair| pair[1].time_s > pair[0].time_s)
        );
        let first = climbed[0];
        assert_eq!((first.east_m, first.north_m, first.up_m), (0.0, 0.0, 0.0));
        for ((point, read), moment) in climbed.iter().zip(&read).zip(&simulation.moments) {
            assert_eq!(point.time_s, moment.time_s);
            // It goes straight up, so it stays over the pad. Its samples hold no attitude.
            assert!(point.east_m.hypot(point.north_m) < 1e-6, "{point:?}");
            assert_eq!(point.attitude_wxyz, None);
            assert_eq!(point.up_m, moment.height_m);
            assert_eq!(read.up_m, moment.reading_m);
        }
    }

    /// A log with no liftoff can't be lined up: refused with the reader's words, not compared at
    /// an arbitrary offset.
    #[test]
    fn a_log_with_no_liftoff_is_refused() {
        let environment = environment(None);
        let simulation = simulated(&environment, flown);
        let mut log = logged(20.0, |_| 0.0);
        log.altitude_m.iter_mut().for_each(|h| *h = 0.0);
        let error = compare(&log, &readings::read(&log), &simulation, None).unwrap_err();
        assert!(matches!(error, ResidualsError::LogLiftoff(_)), "{error}");
    }

    /// A log with an accelerometer is read beside a simulation with one, so the top acceleration
    /// has both sides. The motor spikes for 0.2 s, which the log's heights, 20 a second, are too few
    /// to hold: the simulated top is the flight's own however the log was sampled. An accelerometer
    /// as slow as the heights gives a floor, so no difference is given.
    #[test]
    fn a_logged_accelerometer_gets_a_simulated_one() {
        let environment = environment(None);
        // A force with no flat top, which the reader would take for a sensor at its range.
        let shaped = |t: f64| {
            let (height_m, speed, force) = flown(t);
            let burning = t <= 3.0;
            let swell = if burning {
                30.0 * (t / 3.0 * std::f64::consts::PI).sin()
            } else {
                0.0
            };
            let spike = 60.0 * (1.0 - (t - 0.275).abs() / 0.1).max(0.0);
            (height_m, speed, force + swell + spike)
        };
        let simulation = simulated(&environment, shaped);
        // The flight's top at the simulation's own step, and what the heights' clock sees of it.
        let top_every = |k: u32| {
            (0..300)
                .step_by(k as usize)
                .map(|i| shaped(f64::from(i) * 0.01).2)
                .fold(0.0, f64::max)
        };
        assert!(top_every(1) > top_every(5) + 10.0);
        for (interval_s, slow) in [(0.01, false), (0.05, true)] {
            let mut log = logged(20.0, |t| flown(t).0);
            let time_s: Vec<f64> = (0..)
                .map(|k| f64::from(k) * interval_s)
                .take_while(|t| *t <= landed_s() + 40.0)
                .collect();
            let forces: Vec<f64> = time_s
                .iter()
                .map(|&clock| match clock - 20.0 {
                    t if (0.0..=landed_s()).contains(&t) => shaped(t).2,
                    _ => 9.8,
                })
                .collect();
            log.channels.push(Channel::new(
                "axial force",
                Quantity::Acceleration,
                time_s,
                forces,
            ));
            let comparison = compare(
                &log,
                &readings::read(&log),
                &simulation,
                Some(HeightKind::Geometric),
            )
            .unwrap();
            let top = row(&comparison, What::TopAcceleration);
            let Cell::Read(simulated) = &top.simulated else {
                panic!("{top:?}");
            };
            assert!((simulated.value - top_every(1)).abs() < 0.5, "{top:?}");
            assert!(!simulated.is_floor, "{top:?}");
            let difference = top.logged_minus_simulated;
            if slow {
                assert_eq!(difference, None, "{top:?}");
            } else {
                assert!(difference.is_some_and(|d| d.abs() < 1.0), "{top:?}");
            }
        }
    }

    /// The phases are cut at the log's own burnout and apogee, each sample in one of them.
    #[test]
    fn phases_follow_the_logs_readings() {
        let environment = environment(None);
        let simulation = simulated(&environment, flown);
        let top_s = 3.0 + 180.0 / 9.8;
        // A log with no burnout whole reads one ascent, cut at its apogee.
        let log = logged(20.0, |t| flown(t).0);
        let read = readings::read(&log);
        let comparison = compare(&log, &read, &simulation, Some(HeightKind::Geometric)).unwrap();
        let phases = &comparison.height_m.phases;
        let names: Vec<Phase> = phases.iter().map(|s| s.phase).collect();
        assert_eq!(names, [Phase::Ascent, Phase::Descent]);
        assert!((phases[0].end_s - top_s).abs() < 1.0, "{phases:?}");
        assert_eq!(phases[1].start_s, phases[0].end_s);
        let count: usize = phases.iter().map(|s| s.samples).sum();
        assert_eq!(count, comparison.height_m.points.len(), "{names:?}");
        // A burnout read whole, as an accelerometer's is, splits the ascent; a floor doesn't.
        let mut read = readings::read(&log);
        let Reading::Read(burnout) = &mut read.burnout else {
            panic!("{:?}", read.burnout);
        };
        assert!(burnout.is_floor, "{burnout:?}");
        burnout.is_floor = false;
        let comparison = compare(&log, &read, &simulation, Some(HeightKind::Geometric)).unwrap();
        let phases = &comparison.height_m.phases;
        let names: Vec<Phase> = phases.iter().map(|s| s.phase).collect();
        assert_eq!(names, [Phase::Boost, Phase::Coast, Phase::Descent]);
        assert!((phases[0].end_s - 3.0).abs() < 0.5, "{phases:?}");
        assert!((phases[1].end_s - top_s).abs() < 1.0, "{phases:?}");
    }

    /// A navigation filter settles `a/ωn²` behind a constant acceleration and follows a constant
    /// speed with no lag: a type-2 loop. A fast one barely lags at all.
    #[test]
    fn a_receivers_filter_lags_a_constant_acceleration_by_a_over_omega_squared() {
        let (a, v, omega) = (2.0, 3.0, 0.5);
        let flight = tests_support::simulated_of(40.0, |t| (0.0, 0.5 * a * t * t, v * t));
        let times = [30.0, 35.0, 39.0];
        let lagged = flight.lagged_drift_m(omega, std::f64::consts::FRAC_1_SQRT_2, &times);
        for (&t, &(east, north)) in times.iter().zip(&lagged) {
            let lag = 0.5 * a * t * t - east;
            assert!((lag - a / (omega * omega)).abs() < 0.05, "{t} s: {lag}");
            assert!((v * t - north).abs() < 0.01, "{t} s: {}", v * t - north);
        }
        let fast = flight.lagged_drift_m(50.0, std::f64::consts::FRAC_1_SQRT_2, &times);
        for (&t, &(east, _)) in times.iter().zip(&fast) {
            assert!((0.5 * a * t * t - east).abs() < 0.01, "{t} s");
        }
        // Before the flight's first moment it reads the pad.
        let before = flight.lagged_drift_m(omega, std::f64::consts::FRAC_1_SQRT_2, &[-1.0]);
        assert_eq!(before, vec![(0.0, 0.0)]);
    }

    /// The fit's filter is the synthetic receiver's (`synthetic::noise::Lag`), integrated apart:
    /// fed the same boost, coast and turn, the two agree to a millimeter.
    #[test]
    fn a_receivers_filter_matches_the_synthetic_receivers_loop() {
        // A boost of 20 m/s² for 2 s, then a coast that slows at 3 m/s², then a turn.
        let east = |t: f64| {
            if t < 2.0 {
                10.0 * t * t
            } else if t < 8.0 {
                40.0 + 40.0 * (t - 2.0) - 1.5 * (t - 2.0).powi(2)
            } else {
                40.0 + 240.0 - 54.0 + 22.0 * (t - 8.0) + 0.2 * (t - 8.0).powi(3)
            }
        };
        let flight = tests_support::simulated_of(20.0, |t| (0.0, east(t), 0.0));
        for omega in [0.25, 0.6, 1.0] {
            let mut lag = crate::synthetic::noise::Lag::new(omega, 0.0);
            lag.step(0.0, 0.0, 0.0);
            let mut expected = Vec::new();
            let times: Vec<f64> = (1..=19).map(f64::from).collect();
            let mut now = 0.0_f64;
            for &t in &times {
                while now < t - 1e-9 {
                    let next = (now + 0.01).min(t);
                    let rate = (east(next) - east(now)) / (next - now);
                    lag.step(next - now, east(next), rate);
                    now = next;
                }
                expected.push(lag.output());
            }
            let got = flight.lagged_drift_m(omega, std::f64::consts::FRAC_1_SQRT_2, &times);
            for ((t, want), (have, _)) in times.iter().zip(&expected).zip(&got) {
                assert!(
                    (want - have).abs() < 1e-3,
                    "ωn {omega}, {t} s: {want} and {have}"
                );
            }
        }
    }
}
