//! One flight as data: a [`FlightRequest`] in, a [`FlightReport`] out, each a JSON document.
//!
//! This is the call the C interface (`hpr-ffi`) and the WebAssembly package (`hpr-wasm`) make, so
//! a program in any language that writes JSON flies the flight a Rust program would build with
//! [`Flight::builder`]. It adds no physics: [`FlightRequest::fly`] makes an [`Environment`], a
//! [`Rocket`] and a [`FlightBuilder`](crate::FlightBuilder) from the request, and flies them. A
//! test holds the two to the same numbers, bit for bit.
//!
//! Three rules keep a request from flying something its writer didn't mean:
//!
//! - A key the request doesn't know is refused, by its path (`rail.inclination`), so a misspelled
//!   option never falls back to its default unseen. So is a key given twice, and a list where an
//!   object belongs.
//! - What the call can't fly yet is refused with the reason, not flown some other way: a design
//!   whose stages separate, for one.
//! - What is flown with a caveat is in [`FlightReport::warnings`]: a flight past what HPR Sim is
//!   checked for, a known issue it meets, a design check's finding, a parachute that never opens,
//!   and what the launch as given leaves out.
//!
//! ```
//! use hpr::request::FlightRequest;
//!
//! let rocket = std::fs::read_to_string(concat!(
//!     env!("CARGO_MANIFEST_DIR"),
//!     "/../../validation/designs/rocketpy-valetudo.json"
//! ))?;
//! let request = FlightRequest::from_json(&format!(
//!     r#"{{
//!         "design": {rocket},
//!         "site": {{"latitude_deg": 32.99, "longitude_deg": -106.97, "elevation_m": 1400}},
//!         "wind": {{"speed_m_s": 4, "from_deg": 270}},
//!         "rail": {{"length_m": 5, "inclination_deg": 85}},
//!         "parachutes": [
//!             {{"name": "main", "cd_s_m2": 0.8, "trigger": {{"kind": "apogee"}}}}
//!         ]
//!     }}"#
//! ))?;
//! let report = request.fly()?.report;
//! assert!(report.summary.apogee.is_some());
//! for warning in &report.warnings {
//!     println!("{}", warning.message);
//! }
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

use std::collections::BTreeMap;
use std::ops::ControlFlow;

use hpr_aero::DragTable;
use hpr_core::earth::GravityModel;
use hpr_core::interp::{Extrapolation, Interpolation, Table1D};
use hpr_design::checks::{self, Finding, Severity};
use hpr_design::{Ignition, MountedMotor, PlacedMotor};
use hpr_format::DesignFile;
use hpr_io::ork::{Motors, Recovery};
use hpr_sim::metrics::FlightSummary;
use hpr_sim::{
    CanopyType, Channel, Device, DeviceDrag, EventKind, FlightEvent, FlightStep, Observer,
    Recorder, SimError, Termination, Trigger,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::environment::Environment;
use crate::error::Error;
use crate::flight::{Flight, FlightBuilder};
use crate::notes;
use crate::ranges::ScatteredFlights;
use crate::rocket::Rocket;

/// What every report says of its own figures ([`FlightReport::trust`]): what kind they are, how the
/// simulated apogee compares with logged ones, which way the standard atmosphere errs, and what to
/// rely on instead. The figures are the committed reports' that `hpr sim`'s own note quotes; a test
/// in `hpr-cli` holds them to that note's.
pub const TRUST: &str = "Simulated, not measured, and never a go/no-go verdict. Against 60 logged \
                         flights of fliers' own designs, each flown in its day's air, the \
                         simulated apogee averaged 8.0% above the logged one. It read low on 15, \
                         by at most 20%. On a separate set, 12 \
                         public logged flights, it read low on 7, the lowest by 29.2%. This flight \
                         is in the standard atmosphere. On a day warmer than it at the site, the \
                         rocket can climb higher than this apogee. Plan a waiver or a field's \
                         ceiling with room above this apogee. The altimeter's reading is the one \
                         to log, and the range safety officer decides. More: \
                         https://hpr.fusionspace.co/accuracy.html";

/// The largest longitude a site takes, degrees east or west, as `hpr sim`'s `--longitude`.
const MAX_LONGITUDE_DEG: f64 = 180.0;

/// The shortest recording interval, s, as `hpr sim`'s: a shorter one fills memory with rows long
/// before it adds anything.
const MIN_INTERVAL_S: f64 = 0.001;

/// The highest Mach number a drag table may start at without a warning. Up to about Mach 0.3 the
/// air's density changes along a streamline by under 5% (`M²/2`), so a drag coefficient hardly
/// feels the Mach number. Drag that has already risen toward Mach 1, held down to Mach 0, is what
/// the warning is for.
const FLAT_DRAG_MACH: f64 = 0.3;

/// One flight to simulate: a design, the place, the rail and the parachutes.
///
/// Everything is in SI units but the angles, which are in degrees, except inside `design`, where a
/// key that ends in `_rad` is in radians.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FlightRequest {
    /// The rocket and its motors: an HPR design document, as a `.hpr` file holds it, or a rocket
    /// alone.
    pub design: DesignInput,
    /// The motor configuration to fly, by its id. Left out, the design's default, or its only
    /// one; a design with several and no default is refused, with their ids.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub configuration: Option<String>,
    /// The launch site.
    pub site: SiteInput,
    /// The wind, the same at every height. Left out, there is none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wind: Option<WindInput>,
    /// The launch rail.
    pub rail: RailInput,
    /// The parachutes to fly, in place of the design's own; an empty list flies none. Left out,
    /// an HPR design document's recovery devices fly, as `hpr sim` flies them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parachutes: Option<Vec<ParachuteInput>>,
    /// A drag coefficient against Mach number flown in place of HPR Sim's own drag.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub drag_table: Option<DragTableInput>,
    /// How the flight is recorded. Left out, a flight that keeps its recording does so at every
    /// step of the integrator, and a report as JSON text carries none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub record: Option<RecordInput>,
}

/// A request's design: an HPR design document or a rocket alone, told apart by the document's
/// `format` key.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
#[serde(untagged)]
pub enum DesignInput {
    /// An HPR design document (`"format": "hpr-design"`), with its motor configurations and its
    /// recovery devices. `hpr convert` writes one from an OpenRocket `.ork` file. An older
    /// version of the format is read as the current one.
    Document(Box<DesignFile>),
    /// A rocket alone, with its motor configurations and no recovery devices.
    Rocket(Box<hpr_design::Rocket>),
}

impl<'de> Deserialize<'de> for DesignInput {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use serde::de::Error as _;
        // An untagged enum's own error says only that nothing matched. Choosing by the key gives
        // the chosen form's error, which names what is wrong.
        let value = serde_json::Value::deserialize(deserializer)?;
        if value.get("format").is_some() {
            // The format's own reader checks the version and brings an older one forward.
            let opened = hpr_format::read_json(&value.to_string()).map_err(D::Error::custom)?;
            Ok(Self::Document(Box::new(opened.value)))
        } else {
            serde_path_to_error::deserialize(value)
                .map(|rocket| Self::Rocket(Box::new(rocket)))
                .map_err(D::Error::custom)
        }
    }
}

/// A launch site, in the 1976 US Standard Atmosphere.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SiteInput {
    /// Latitude, degrees, north positive.
    pub latitude_deg: f64,
    /// Longitude, degrees from -180 to 180, east positive, so negative in the Americas.
    pub longitude_deg: f64,
    /// Height above sea level, m.
    pub elevation_m: f64,
    /// How gravity is found along the flight.
    #[serde(default)]
    pub gravity: GravityInput,
}

/// How gravity is found along the flight.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum GravityInput {
    /// The full normal gravity vector at the rocket's position.
    #[default]
    Ellipsoidal,
    /// Normal gravity's exact size at the site's latitude and the rocket's height, along the
    /// site's vertical.
    Vertical,
    /// RocketPy's formula, a Taylor series in height along the vertical, for like-for-like
    /// comparisons with RocketPy.
    VerticalTaylor,
}

impl From<GravityInput> for GravityModel {
    fn from(gravity: GravityInput) -> Self {
        match gravity {
            GravityInput::Ellipsoidal => Self::Ellipsoidal,
            GravityInput::Vertical => Self::Vertical,
            GravityInput::VerticalTaylor => Self::VerticalTaylor,
        }
    }
}

/// A wind, the same at every height.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct WindInput {
    /// Its speed, m/s.
    pub speed_m_s: f64,
    /// Where it blows from, degrees clockwise from true north: 270 is a west wind.
    pub from_deg: f64,
}

/// A launch rail, with no friction.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RailInput {
    /// Its length, m, from the rocket's aft end at the start to the rail's top.
    pub length_m: f64,
    /// Its angle above the horizon, degrees: 90 is vertical.
    #[serde(default = "vertical")]
    pub inclination_deg: f64,
    /// The direction it leans toward, degrees clockwise from true north.
    #[serde(default)]
    pub heading_deg: f64,
    /// Whether the rocket tips off the rail about its last guide once the guide ahead of it has
    /// left. `false` frees it with no turn, as OpenRocket and RocketPy 1.13.0 do.
    #[serde(default = "yes")]
    pub tip_off: bool,
}

fn vertical() -> f64 {
    90.0
}

fn yes() -> bool {
    true
}

/// A parachute: a drag area, when it opens, and what cuts it away.
///
/// Its size is `cd_s_m2` alone, or `diameter_m` with an optional `canopy` or `drag_coefficient`;
/// any other mix is refused.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ParachuteInput {
    /// Its name, for the report's warnings.
    pub name: String,
    /// Its drag area, the drag coefficient times the area, m² (RocketPy's `cd_s`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cd_s_m2: Option<f64>,
    /// Its nominal diameter, m.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub diameter_m: Option<f64>,
    /// The kind of canopy, which gives the drag coefficient on the nominal diameter's circle.
    /// With a diameter alone it is `flat_circular`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub canopy: Option<CanopyType>,
    /// Its drag coefficient on the nominal diameter's circle, in place of the canopy kind's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub drag_coefficient: Option<f64>,
    /// When its charge fires.
    pub trigger: TriggerInput,
    /// Seconds from the trigger until it opens. It opens fully at once.
    #[serde(default)]
    pub lag_s: f64,
    /// The parachute whose opening cuts this one away, by its place in the list, from 0: a drogue
    /// cut away when the main opens.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub released_by: Option<usize>,
}

/// When a parachute's charge fires.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum TriggerInput {
    /// At apogee.
    Apogee {},
    /// On the way down, at a height above the launch site. A rocket whose apogee is below it
    /// opens at apogee, and the report warns.
    Altitude {
        /// The height above the launch site, m.
        height_above_ground_m: f64,
    },
    /// At a time after launch.
    Time {
        /// The time after launch, s.
        time_s: f64,
    },
    /// At a motor's ejection delay after its burnout.
    MotorDelay {
        /// The motor, by its place in the design's list of motors for the configuration, from 0. A
        /// cluster is one entry of that list, and its first motor that lights fires the charge.
        #[serde(default)]
        motor: usize,
    },
}

impl TriggerInput {
    /// The library's trigger for the parachute at `index` of the request's list, on a configuration
    /// whose motors are `configured` in the design and `placed` in the rocket, one a tube.
    fn trigger(
        self,
        index: usize,
        configured: &[MountedMotor],
        placed: &[PlacedMotor],
    ) -> Result<Trigger, RequestError> {
        Ok(match self {
            Self::Apogee {} => Trigger::Apogee,
            Self::Altitude {
                height_above_ground_m,
            } => Trigger::Altitude {
                height_above_ground_m,
            },
            Self::Time { time_s } => Trigger::Time { time_s },
            // The library counts each tube of a cluster; the design lists the cluster once.
            Self::MotorDelay { motor } => {
                let wanted = configured.get(motor).ok_or_else(|| {
                    refused(format!(
                        "parachutes[{index}].trigger.motor is {motor}, and the configuration \
                         lists {} motors, counted from 0",
                        configured.len()
                    ))
                })?;
                let motor = placed
                    .iter()
                    .position(|motor| motor.mount == wanted.mount && !motor.fails)
                    .ok_or_else(|| {
                        refused(format!(
                            "parachutes[{index}].trigger.motor is {motor}, {}, which never \
                             lights in this configuration, so its charge never fires",
                            wanted.designation
                        ))
                    })?;
                Trigger::MotorDelay { motor }
            }
        })
    }
}

/// A drag coefficient `C_D0` against Mach number.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DragTableInput {
    /// `[Mach number, C_D0]` rows, the Mach numbers increasing, flown while no motor thrusts.
    /// Between rows the coefficient is interpolated linearly; past the ends it is held, so start at
    /// Mach 0.
    pub power_off: Vec<[f64; 2]>,
    /// The rows flown while a motor thrusts. Left out, `power_off`'s fly the whole way. Drag is
    /// usually lower under thrust, so leaving them out can read the apogee low.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub power_on: Option<Vec<[f64; 2]>>,
    /// The diameter of the circle the coefficients are on, m. Left out, the rocket's own
    /// reference area.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reference_diameter_m: Option<f64>,
}

/// How a flight is recorded.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RecordInput {
    /// Seconds between rows, at least 0.001, with a row at every event besides. Left out, a row
    /// at every step of the integrator.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub interval_s: Option<f64>,
}

/// A flown request: its report, and its recording.
#[derive(Debug, Clone, PartialEq)]
pub struct Flown {
    /// What the flight did, and where its figures deserve less trust.
    pub report: FlightReport,
    /// The flight's rows.
    pub recording: Recording,
    /// Why the apogee gets no ranges, in words, where it gets none ([`crate::ranges::not_for`]).
    pub no_ranges: Option<&'static str>,
}

/// A flight's recording, by column.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Recording {
    /// The columns' names, each with its unit: `time_s`, `height_above_ground_m` and the rest.
    pub columns: Vec<String>,
    /// Each column's values, one a row, in the columns' order.
    pub values: Vec<Vec<f64>>,
}

impl Recording {
    /// The names of a recording's columns, in order: the same for every flight.
    #[must_use]
    pub fn column_names() -> Vec<String> {
        Channel::ALL.iter().flat_map(|c| c.columns()).collect()
    }

    /// The column called `name`.
    #[must_use]
    pub fn column(&self, name: &str) -> Option<&[f64]> {
        let index = self.columns.iter().position(|column| column == name)?;
        self.values.get(index).map(Vec::as_slice)
    }

    /// How many rows it holds.
    #[must_use]
    pub fn rows(&self) -> usize {
        self.values.first().map_or(0, Vec::len)
    }

    fn of(recorder: &Recorder) -> Self {
        let columns = recorder.columns();
        let mut values = vec![Vec::with_capacity(recorder.rows().len()); columns.len()];
        for row in recorder.rows() {
            for (column, value) in values.iter_mut().zip(row) {
                column.push(*value);
            }
        }
        Self { columns, values }
    }
}

/// What a flight did, and where its figures deserve less trust.
///
/// Heights are the center of gravity's, above the launch site: the rocket stands on the rail at
/// the start, so the first height isn't zero. Speeds are relative to the ground.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct FlightReport {
    /// How far to trust the figures, in words to show beside them.
    pub trust: String,
    /// The version of FusionSpace HPR that flew it.
    pub version: String,
    /// The motor configuration flown, by its id.
    pub configuration: String,
    /// Where the figures deserve less trust, in words, one for each reason. Show them with the
    /// figures.
    pub warnings: Vec<ReportWarning>,
    /// Every metric of the flight.
    pub summary: FlightSummary,
    /// What happened, in order.
    pub events: Vec<ReportEvent>,
    /// The recording, each column's values by its name, where the request asked for one and the
    /// report is the whole answer. A flight kept in memory gives its columns itself instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recording: Option<BTreeMap<String, Vec<f64>>>,
}

/// One reason a flight's figures deserve less trust.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct ReportWarning {
    /// Where it comes from.
    pub kind: WarningKind,
    /// What it says, a sentence or more.
    pub message: String,
    /// The number of the known issue on GitHub, for an `issue`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub issue: Option<u32>,
    /// The ids of the design's parts it is about, where it is about some.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub parts: Vec<String>,
}

/// Where a warning comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum WarningKind {
    /// The flight is unstable under power, or goes past what HPR Sim's numbers have been checked
    /// for.
    Envelope,
    /// The flight meets a known issue in a model it flies.
    Issue,
    /// The design's own checks found something, or the design isn't flown as its file wrote it.
    Design,
    /// A recovery device doesn't do what it was set to, or the rocket falls with none open.
    Recovery,
    /// What the launch as given leaves out moves a figure.
    Launch,
}

/// One event of a flight.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, JsonSchema)]
pub struct ReportEvent {
    /// What happened: `liftoff`, `rail_exit`, `burnout`, `apogee`, `trigger`, `deployment`,
    /// `release`, `ignition`, `ground_hit` and others.
    pub kind: &'static str,
    /// The parachute it is about, by its place in the list, from 0, or the motor. Motors are
    /// counted as they fly, each tube of a cluster one, as `summary.late_ignitions` counts them.
    pub index: Option<usize>,
    /// When, s after launch.
    pub time_s: f64,
    /// The center of gravity's height above the launch site, m.
    pub height_above_ground_m: f64,
    /// The center of gravity's position east, north and up of the site, m.
    pub cg_enu_m: [f64; 3],
    /// The center of gravity's velocity east, north and up, m/s.
    pub cg_velocity_enu_m_s: [f64; 3],
}

impl ReportEvent {
    fn of(event: &FlightEvent) -> Self {
        let (kind, index) = event_name(event.kind);
        let sample = &event.sample;
        Self {
            kind,
            index,
            time_s: sample.time_s,
            height_above_ground_m: sample.height_above_ground_m,
            cg_enu_m: sample.cg_enu_m.to_array(),
            cg_velocity_enu_m_s: sample.cg_velocity_enu_m_s.to_array(),
        }
    }
}

/// An event's name, as `hpr_sim` writes it in JSON, and the device or motor it is about.
fn event_name(kind: EventKind) -> (&'static str, Option<usize>) {
    match kind {
        EventKind::Liftoff => ("liftoff", None),
        EventKind::RailExit => ("rail_exit", None),
        EventKind::Burnout => ("burnout", None),
        EventKind::Apogee => ("apogee", None),
        EventKind::GroundHit => ("ground_hit", None),
        EventKind::Trigger(index) => ("trigger", Some(index)),
        EventKind::Deployment(index) => ("deployment", Some(index)),
        EventKind::Release(index) => ("release", Some(index)),
        EventKind::Separation => ("separation", None),
        EventKind::Ejection(index) => ("ejection", Some(index)),
        EventKind::Shift(index) => ("shift", Some(index)),
        EventKind::MassRelease(index) => ("mass_release", Some(index)),
        EventKind::User(index) => ("user", Some(index)),
        EventKind::Ignition(index) => ("ignition", Some(index)),
        // `EventKind` can gain members; a request flies none this doesn't name.
        _ => ("other", None),
    }
}

/// Why a request didn't fly.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum RequestError {
    /// The text isn't a request: not JSON, a key missing, unknown or of the wrong type. The
    /// message starts with the key's path.
    #[error("{0}")]
    Json(String),
    /// The request asks for something that can't be flown, and why.
    #[error("{0}")]
    Refused(String),
    /// The library refused a value, or the flight failed on the way.
    #[error(transparent)]
    Flight(#[from] Error),
    /// The function watching the rows stopped the flight.
    #[error("the flight was stopped by the function watching it")]
    Stopped,
}

impl FlightRequest {
    /// Reads a request from its JSON text.
    ///
    /// # Errors
    ///
    /// [`RequestError::Json`], naming the key by its path.
    pub fn from_json(text: &str) -> Result<Self, RequestError> {
        // Read first as plain JSON that holds each key once: the typed reader below would take a
        // key given twice inside a design at its last value.
        let OneOfEach(value) = serde_json::from_str(text)
            .map_err(|why| RequestError::Json(format!("the request: {why}")))?;
        let request: Self = serde_path_to_error::deserialize(&value).map_err(|error| {
            let path = error.path().to_string();
            let why = error.into_inner();
            RequestError::Json(if path == "." {
                format!("the request: {why}")
            } else {
                format!("{path}: {why}")
            })
        })?;
        // serde reads an object's fields from a list too, in their order: `"wind": [270, 4]` would
        // be a wind of 270 m/s from 4 degrees.
        let mut written =
            serde_json::to_value(&request).map_err(|why| RequestError::Json(why.to_string()))?;
        if let (DesignInput::Document(_), Some(keys)) = (&request.design, written.as_object_mut()) {
            // The format's own reader has checked it, in the version it was written in.
            keys.remove("design");
        }
        if let Some(path) = list_for_an_object(&value, &written) {
            let path = if path.is_empty() {
                "the request"
            } else {
                &path
            };
            return Err(RequestError::Json(format!(
                "{path}: a list, where an object belongs"
            )));
        }
        Ok(request)
    }

    /// Flies the request, from the rail to the ground.
    ///
    /// # Errors
    ///
    /// [`RequestError::Refused`] for a request that can't be flown as it is written, and
    /// [`RequestError::Flight`] for a value the library refuses or a flight that fails.
    pub fn fly(&self) -> Result<Flown, RequestError> {
        self.fly_watching(&mut |_| ControlFlow::Continue(()))
    }

    /// Flies the request, handing `on_row` each row of the recording as it is made, its values in
    /// the order of [`Recording::column_names`]. [`ControlFlow::Break`] stops the flight.
    ///
    /// # Errors
    ///
    /// As [`FlightRequest::fly`], and [`RequestError::Stopped`] when `on_row` stopped it.
    pub fn fly_watching(
        &self,
        on_row: &mut dyn FnMut(&[f64]) -> ControlFlow<()>,
    ) -> Result<Flown, RequestError> {
        let interval_s = self.record.unwrap_or_default().interval_s;
        if let Some(interval_s) = interval_s
            && (interval_s.is_nan() || interval_s < MIN_INTERVAL_S)
        {
            return Err(refused(format!(
                "record.interval_s is {interval_s} s, and must be at least {MIN_INTERVAL_S} s"
            )));
        }
        let mut warnings = Vec::new();
        let (rocket, configuration, file_devices) = self.rocket(&mut warnings)?;
        let environment = self.environment()?;
        let builder = self.builder(&rocket, &environment)?;
        let mut watcher = Watcher {
            recorder: Recorder::new(Channel::ALL.to_vec(), interval_s).map_err(Error::from)?,
            seen: 0,
            stopped: false,
            on_row,
        };
        let flown = builder.fly_with(&mut watcher);
        // The stop comes first: the library's error is only how the flight was ended.
        if watcher.stopped {
            return Err(RequestError::Stopped);
        }
        let flight = flown?;
        warnings.extend(flight_warnings(&flight));
        if let Some(table) = &self.drag_table {
            warnings.extend(table.before_the_start());
            warnings.extend(table.past_the_end(&flight));
        }
        warnings.extend(ended_early(flight.summary().termination));
        if self.wind.is_some_and(|wind| wind.speed_m_s > 0.0) {
            warnings.push(warning(
                WarningKind::Launch,
                format!(
                    "{}. A request can't give winds by height yet; `hpr sim --weather` flies them",
                    notes::ONE_HEIGHT_WIND
                ),
            ));
        }
        warnings.extend(above_apogee(&rocket, file_devices, &flight));
        warnings.extend(unopened(&rocket, &flight));
        let placed = rocket.assemble()?.motors;
        warnings.extend(
            notes::unheard_charges(&placed, rocket.recovery(), &[], &flight)
                .into_iter()
                .map(|note| warning(WarningKind::Recovery, note)),
        );
        Ok(Flown {
            report: FlightReport {
                trust: TRUST.to_owned(),
                version: env!("CARGO_PKG_VERSION").to_owned(),
                configuration,
                warnings,
                summary: flight.summary().clone(),
                events: flight.result().events.iter().map(ReportEvent::of).collect(),
                recording: None,
            },
            recording: Recording::of(&watcher.recorder),
            no_ranges: crate::ranges::not_for(&flight),
        })
    }

    /// The request's flight with its inputs scattered, for the apogee's ranges
    /// ([`crate::ranges`]). Fly the request first: a flight that reaches no apogee, or whose rocket
    /// is unstable under power, gets none ([`Flown::no_ranges`]).
    ///
    /// # Errors
    ///
    /// As [`FlightRequest::fly`], and [`RequestError::Refused`] where the inputs can't be
    /// scattered, with why.
    pub fn scattered(&self) -> Result<ScatteredFlights, RequestError> {
        let (rocket, _, _) = self.rocket(&mut Vec::new())?;
        let environment = self.environment()?;
        ScatteredFlights::of(&self.builder(&rocket, &environment)?).map_err(RequestError::Refused)
    }

    /// The flight of `rocket` in `environment` that the request asks for.
    fn builder<'a>(
        &self,
        rocket: &'a Rocket,
        environment: &'a Environment,
    ) -> Result<FlightBuilder<'a>, RequestError> {
        let builder = Flight::builder(rocket, environment, self.rail.length_m)
            .inclination_deg(self.rail.inclination_deg)
            .heading_deg(self.rail.heading_deg)
            .tip_off(self.rail.tip_off);
        Ok(match &self.drag_table {
            Some(table) => builder.drag_table(table.table()?),
            None => builder,
        })
    }

    /// The rocket the request flies, its configuration's id, and how many of its recovery
    /// devices, the first, are its design's own.
    fn rocket(
        &self,
        warnings: &mut Vec<ReportWarning>,
    ) -> Result<(Rocket, String, usize), RequestError> {
        let (mut design, motors, stored) = match &self.design {
            DesignInput::Rocket(rocket) => ((**rocket).clone(), None, None),
            DesignInput::Document(document) => {
                if let Some(why) = document
                    .provenance
                    .source
                    .as_ref()
                    .and_then(|source| source.airframe_not_as_written.as_ref())
                {
                    return Err(refused(format!(
                        "the design isn't flown, as its file's airframe wasn't read as written: {why}"
                    )));
                }
                let design = document.design();
                if design.is_reduced() {
                    warnings.push(warning(WarningKind::Design, notes::KEPT_ASIDE.to_owned()));
                }
                if let Some(why) = hpr_io::ork::aerodynamic_tables(&design.simulations) {
                    return Err(refused(format!("the design isn't flown: {why}")));
                }
                (design.rocket, Some(design.motors), Some(design.recovery))
            }
        };
        let configuration = match &motors {
            Some(motors) => document_configuration(motors, self.configuration.as_deref())?,
            None => rocket_configuration(&design, self.configuration.as_deref())?,
        };
        // Only the configuration flown: another's fault is no reason to refuse this one.
        design.configurations.retain(|c| c.id == configuration);
        refuse_separation_lit(&design, &configuration)?;
        if design.stages.len() > 1 {
            warnings.push(warning(
                WarningKind::Design,
                "the stages fly as one stack: no stage drops away, and a motor lit by another's \
                 burnout lights on the whole stack. A rocket that drops its spent stage usually \
                 climbs higher than this apogee"
                    .to_owned(),
            ));
        }
        let (devices, file_devices) = match (&self.parachutes, &stored) {
            (Some(parachutes), _) => (requested_devices(parachutes, &design, &configuration)?, 0),
            (None, Some(stored)) => {
                let devices = stored_devices(stored, &design, &configuration, warnings)?;
                let count = devices.len();
                (devices, count)
            }
            (None, None) => (Vec::new(), 0),
        };
        if design
            .configurations
            .iter()
            .flat_map(|flown| &flown.motors)
            .any(|motor| notes::at_mid_length(&motor.motor))
        {
            warnings.push(warning(
                WarningKind::Design,
                notes::MID_LENGTH_NOTE.to_owned(),
            ));
        }
        warnings.extend(design_warnings(&design)?);
        let mut rocket = Rocket::from_design(design, &configuration)?;
        for device in devices {
            rocket.add_parachute(device);
        }
        Ok((rocket, configuration, file_devices))
    }

    /// The place and the weather.
    fn environment(&self) -> Result<Environment, RequestError> {
        let site = &self.site;
        // The library wraps any finite longitude, but past ±180° none is meant (#1239).
        if site.longitude_deg.is_nan() || site.longitude_deg.abs() > MAX_LONGITUDE_DEG {
            return Err(refused(format!(
                "site.longitude_deg is {}, and must be from -180 to 180, east positive and west \
                 negative",
                site.longitude_deg
            )));
        }
        let mut environment =
            Environment::new(site.latitude_deg, site.longitude_deg, site.elevation_m)?;
        if site.gravity != GravityInput::default() {
            environment = environment.with_gravity(site.gravity.into())?;
        }
        if let Some(wind) = &self.wind {
            environment = environment.with_constant_wind(wind.speed_m_s, wind.from_deg)?;
        }
        Ok(environment)
    }
}

impl Flown {
    /// The report as JSON text, with the recording in it when `recording` says so.
    ///
    /// # Errors
    ///
    /// [`RequestError::Json`] if the report can't be written, which no flight's has been.
    pub fn report_json(&self, recording: bool) -> Result<String, RequestError> {
        let written = |error: serde_json::Error| RequestError::Json(error.to_string());
        if !recording {
            return serde_json::to_string(&self.report).map_err(written);
        }
        let mut report = self.report.clone();
        report.recording = Some(
            self.recording
                .columns
                .iter()
                .cloned()
                .zip(self.recording.values.iter().cloned())
                .collect(),
        );
        serde_json::to_string(&report).map_err(written)
    }
}

/// Flies the request in `request`, JSON text, and gives its report as JSON text: with the
/// recording in it when the request has a `record`.
///
/// # Errors
///
/// As [`FlightRequest::from_json`] and [`FlightRequest::fly`].
pub fn fly_json(request: &str) -> Result<String, RequestError> {
    let request = FlightRequest::from_json(request)?;
    request.fly()?.report_json(request.record.is_some())
}

/// The JSON Schema (draft 2020-12) of a request.
#[must_use]
pub fn request_schema() -> serde_json::Value {
    schemars::schema_for!(FlightRequest).to_value()
}

/// The JSON Schema (draft 2020-12) of a report, as it is written: a key that is always there is
/// required, `null` or not. A later version may add keys.
#[must_use]
pub fn report_schema() -> serde_json::Value {
    schemars::generate::SchemaSettings::draft2020_12()
        .for_serialize()
        .into_generator()
        .into_root_schema_for::<FlightReport>()
        .to_value()
}

/// Hands each new row of its recorder to a function, and stops the flight when that says so.
struct Watcher<'a> {
    recorder: Recorder,
    /// The rows handed on.
    seen: usize,
    stopped: bool,
    on_row: &'a mut dyn FnMut(&[f64]) -> ControlFlow<()>,
}

impl Watcher<'_> {
    fn hand_on(&mut self) {
        for row in &self.recorder.rows()[self.seen..] {
            if self.stopped {
                break;
            }
            self.stopped = (self.on_row)(row).is_break();
            self.seen += 1;
        }
    }
}

impl Observer for Watcher<'_> {
    fn step(&mut self, step: &dyn FlightStep) -> Result<(), SimError> {
        if !self.stopped {
            self.recorder.step(step)?;
            self.hand_on();
        }
        if self.stopped {
            // Any error ends the flight; `fly_watching` reads the flag, never this.
            return Err(SimError::Unsupported {
                what: "a flight stopped by the function watching it",
            });
        }
        Ok(())
    }

    fn event(&mut self, event: &FlightEvent) {
        if !self.stopped {
            self.recorder.event(event);
            self.hand_on();
        }
    }
}

impl ParachuteInput {
    /// The library's device for the parachute at `index` of the request's list, on a configuration
    /// whose motors are `configured` in the design and `placed` in the rocket.
    fn device(
        &self,
        index: usize,
        configured: &[MountedMotor],
        placed: &[PlacedMotor],
    ) -> Result<Device, RequestError> {
        let trigger = self.trigger.trigger(index, configured, placed)?;
        let drag = match (self.diameter_m, self.cd_s_m2) {
            (Some(nominal_diameter_m), None) => {
                // A coefficient given with no kind is the maker's own, of no kind here.
                let kind = match (self.canopy, self.drag_coefficient) {
                    (Some(canopy), _) => Some(canopy),
                    (None, Some(_)) => None,
                    (None, None) => Some(CanopyType::FlatCircular),
                };
                let by_kind = kind.unwrap_or(CanopyType::FlatCircular).drag_coefficient();
                DeviceDrag::Canopy {
                    nominal_diameter_m,
                    drag_coefficient: self.drag_coefficient.unwrap_or(by_kind),
                    kind,
                }
            }
            (None, Some(cd_s_m2)) if self.canopy.is_none() && self.drag_coefficient.is_none() => {
                DeviceDrag::DragArea { cd_s_m2 }
            }
            _ => {
                return Err(refused(format!(
                    "parachutes[{index}] takes cd_s_m2 alone, or diameter_m with an optional \
                     canopy or drag_coefficient"
                )));
            }
        };
        let mut device = Device::new(self.name.clone(), drag, trigger).with_lag_s(self.lag_s);
        if let Some(index) = self.released_by {
            device = device.with_release_by(index);
        }
        Ok(device)
    }
}

impl DragTableInput {
    /// A warning for a table that starts above [`FLAT_DRAG_MACH`], as every flight starts at Mach 0
    /// and flies the first row's coefficient until it is past it.
    fn before_the_start(&self) -> Option<ReportWarning> {
        let first = |rows: &[[f64; 2]]| rows.first().map(|[mach, _]| *mach);
        let starts = [
            first(&self.power_off),
            self.power_on.as_deref().and_then(first),
        ];
        let start = starts.into_iter().flatten().max_by(f64::total_cmp)?;
        (start > FLAT_DRAG_MACH).then(|| {
            warning(
                WarningKind::Envelope,
                format!(
                    "a drag table starts at Mach {start}, and the flight flew its first row's \
                     coefficient below that. Where drag is lower at low speed, the apogee reads \
                     low, and where it is higher, high. Give the table a row at Mach 0"
                ),
            )
        })
    }

    /// A warning for a flight that went faster than the table reaches, where its last row holds.
    fn past_the_end(&self, flight: &Flight) -> Option<ReportWarning> {
        let last = |rows: &[[f64; 2]]| rows.last().map(|[mach, _]| *mach);
        let ends = [
            last(&self.power_off),
            self.power_on.as_deref().and_then(last),
        ];
        let end = ends.into_iter().flatten().min_by(f64::total_cmp)?;
        let top = flight.summary().max_mach?.value;
        (top > end).then(|| {
            warning(
                WarningKind::Envelope,
                format!(
                    "the flight reached Mach {top:.2}, past a drag table's last row, at Mach \
                     {end}, and flew that row's coefficient beyond it. The rocket's own drag there \
                     can be higher or lower, so the apogee can err either way"
                ),
            )
        })
    }

    fn table(&self) -> Result<DragTable, RequestError> {
        let curve = |name: &str, rows: &[[f64; 2]]| {
            if let Some(index) = rows.iter().position(|[_, value]| *value < 0.0) {
                return Err(refused(format!(
                    "drag_table.{name}[{index}] has a drag coefficient of {}, and it can't be \
                     negative",
                    rows[index][1]
                )));
            }
            Table1D::new(
                rows.iter().map(|[mach, _]| *mach).collect(),
                rows.iter().map(|[_, value]| *value).collect(),
                Interpolation::Linear,
                Extrapolation::Clamp,
            )
            .map_err(|why| refused(format!("drag_table.{name}: {why}")))
        };
        let table = DragTable::new(
            curve("power_off", &self.power_off)?,
            self.power_on
                .as_ref()
                .map(|rows| curve("power_on", rows))
                .transpose()?,
        );
        match self.reference_diameter_m {
            Some(diameter_m) => table
                .with_reference_diameter_m(diameter_m)
                .map_err(|why| refused(format!("drag_table.reference_diameter_m: {why}"))),
            None => Ok(table),
        }
    }
}

/// A JSON value in which every object holds each key once.
struct OneOfEach(serde_json::Value);

impl<'de> Deserialize<'de> for OneOfEach {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(OneOfEachVisitor)
    }
}

struct OneOfEachVisitor;

impl<'de> serde::de::Visitor<'de> for OneOfEachVisitor {
    type Value = OneOfEach;

    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("a JSON value")
    }

    fn visit_unit<E>(self) -> Result<OneOfEach, E> {
        Ok(OneOfEach(serde_json::Value::Null))
    }

    fn visit_bool<E>(self, value: bool) -> Result<OneOfEach, E> {
        Ok(OneOfEach(value.into()))
    }

    fn visit_i64<E>(self, value: i64) -> Result<OneOfEach, E> {
        Ok(OneOfEach(value.into()))
    }

    fn visit_u64<E>(self, value: u64) -> Result<OneOfEach, E> {
        Ok(OneOfEach(value.into()))
    }

    fn visit_f64<E>(self, value: f64) -> Result<OneOfEach, E> {
        Ok(OneOfEach(value.into()))
    }

    fn visit_str<E>(self, value: &str) -> Result<OneOfEach, E> {
        Ok(OneOfEach(value.into()))
    }

    fn visit_seq<A: serde::de::SeqAccess<'de>>(self, mut items: A) -> Result<OneOfEach, A::Error> {
        let mut read = Vec::new();
        while let Some(OneOfEach(item)) = items.next_element()? {
            read.push(item);
        }
        Ok(OneOfEach(read.into()))
    }

    fn visit_map<A: serde::de::MapAccess<'de>>(self, mut keys: A) -> Result<OneOfEach, A::Error> {
        let mut read = serde_json::Map::new();
        while let Some((key, OneOfEach(value))) = keys.next_entry::<String, _>()? {
            if read.contains_key(&key) {
                return Err(serde::de::Error::custom(format!(
                    "the key `{key}` is given twice"
                )));
            }
            read.insert(key, value);
        }
        Ok(OneOfEach(read.into()))
    }
}

/// The path of the first list in `read` where `written`, the same request written back, has an
/// object. Only the keys and items both hold are followed.
fn list_for_an_object(read: &serde_json::Value, written: &serde_json::Value) -> Option<String> {
    use serde_json::Value;
    let below = |step: String, read: &Value, written: &Value| {
        list_for_an_object(read, written).map(|rest| match rest.as_str() {
            "" => step,
            _ if rest.starts_with('[') => format!("{step}{rest}"),
            _ => format!("{step}.{rest}"),
        })
    };
    match (read, written) {
        (Value::Array(_), Value::Object(_)) => Some(String::new()),
        (Value::Object(read), Value::Object(written)) => read
            .iter()
            .find_map(|(key, value)| below(key.clone(), value, written.get(key)?)),
        (Value::Array(read), Value::Array(written)) => read
            .iter()
            .zip(written)
            .enumerate()
            .find_map(|(index, (value, back))| below(format!("[{index}]"), value, back)),
        _ => None,
    }
}

fn refused(why: String) -> RequestError {
    RequestError::Refused(why)
}

fn warning(kind: WarningKind, message: String) -> ReportWarning {
    ReportWarning {
        kind,
        message,
        issue: None,
        parts: Vec::new(),
    }
}

/// The configuration of a rocket given alone: the one named, or its only one.
fn rocket_configuration(
    design: &hpr_design::Rocket,
    wanted: Option<&str>,
) -> Result<String, RequestError> {
    let ids = || {
        design
            .configurations
            .iter()
            .map(|c| c.id.as_str())
            .collect::<Vec<_>>()
            .join(", ")
    };
    match (wanted, design.configurations.as_slice()) {
        (Some(id), all) if all.iter().any(|c| c.id == id) => Ok(id.to_owned()),
        (Some(id), _) => Err(refused(format!(
            "the design has no motor configuration `{id}`; its configurations are {}",
            ids()
        ))),
        (None, [only]) => Ok(only.id.clone()),
        (None, []) => Err(refused(
            "the design has no motor configuration, so nothing to fly".to_owned(),
        )),
        (None, many) => Err(refused(format!(
            "the design has {} configurations, so name one as `configuration`: {}",
            many.len(),
            ids()
        ))),
    }
}

/// The configuration of an HPR design document, chosen as `hpr sim` chooses: the one named, or
/// the document's default, or its only one. One that separates, or that HPR Sim can't fly as
/// written, is refused, with the reason.
fn document_configuration(motors: &Motors, wanted: Option<&str>) -> Result<String, RequestError> {
    let configurations = &motors.configurations;
    let ids = || {
        configurations
            .iter()
            .map(|c| c.id.as_str())
            .collect::<Vec<_>>()
            .join(", ")
    };
    let chosen = match wanted {
        Some(id) => configurations.iter().find(|c| c.id == id).ok_or_else(|| {
            refused(format!(
                "the design has no motor configuration `{id}`; its configurations are {}",
                ids()
            ))
        })?,
        None => match (motors.default_configuration(), configurations.as_slice()) {
            (Some(chosen), _) | (None, [chosen]) => chosen,
            (None, []) => {
                return Err(refused(
                    "the design has no motor configuration, so nothing to fly".to_owned(),
                ));
            }
            (None, many) => {
                return Err(refused(format!(
                    "the design has {} motor configurations, so name one as `configuration`: {}",
                    many.len(),
                    ids()
                )));
            }
        },
    };
    if let Some(staging) = chosen.stagings().next() {
        return Err(refused(format!(
            "configuration {} separates, and stage {} drops away at {:.3} s, which a request \
             doesn't fly yet; `hpr sim` does",
            chosen.id,
            staging.after_stage + 1,
            staging.time_s
        )));
    }
    if let Some(left_out) = &chosen.left_out {
        return Err(refused(format!(
            "configuration {} doesn't fly as written: {}",
            chosen.id, left_out.message
        )));
    }
    Ok(chosen.id.clone())
}

/// Refuses a configuration with a motor lit at its stage's separation, as `hpr sim` does: flown as
/// one stack, that motor would never light, and the apogee would read low (#1238).
fn refuse_separation_lit(
    design: &hpr_design::Rocket,
    configuration: &str,
) -> Result<(), RequestError> {
    let lit = design.configuration(configuration).and_then(|flown| {
        flown
            .motors
            .iter()
            .find(|motor| matches!(motor.ignition, Ignition::Separation { .. }))
    });
    match lit {
        Some(motor) => Err(refused(format!(
            "configuration {configuration} lights {} at its stage's separation, which a request \
             doesn't fly yet: flown as one stack, that motor would never light",
            motor.designation
        ))),
        None => Ok(()),
    }
}

/// The library's devices for the parachutes a request gives.
fn requested_devices(
    parachutes: &[ParachuteInput],
    design: &hpr_design::Rocket,
    configuration: &str,
) -> Result<Vec<Device>, RequestError> {
    let placed = design.assemble(configuration).map_err(Error::from)?.motors;
    let configured = design
        .configuration(configuration)
        .map_or(&[][..], |flown| flown.motors.as_slice());
    parachutes
        .iter()
        .enumerate()
        .map(|(index, parachute)| parachute.device(index, configured, &placed))
        .collect()
}

/// The recovery devices a design document stores that fly in `configuration`, mapped as `hpr sim`
/// maps them ([`crate::ork::recovery`]).
fn stored_devices(
    stored: &Recovery,
    design: &hpr_design::Rocket,
    configuration: &str,
    warnings: &mut Vec<ReportWarning>,
) -> Result<Vec<Device>, RequestError> {
    if stored.devices.is_empty() && stored.unread.is_empty() {
        return Ok(Vec::new());
    }
    let assembly = design.assemble(configuration).map_err(Error::from)?;
    let recovered = crate::ork::recovery(stored, design, &assembly).map_err(|why| {
        refused(format!(
            "the design's recovery can't be flown: {why}; give `parachutes` to fly others in \
             its place"
        ))
    })?;
    for (name, why) in &recovered.not_deployed {
        warnings.push(warning(
            WarningKind::Recovery,
            format!("`{name}` never opens: {}", why.reason()),
        ));
    }
    Ok(recovered.devices)
}

/// What the design's checks find, or the refusal of a design they find an error in, in words. The
/// design holds the configuration flown and no other.
fn design_warnings(design: &hpr_design::Rocket) -> Result<Vec<ReportWarning>, RequestError> {
    // A design that can't be laid out is refused by the flight, with the reason.
    let Ok(findings) = checks::check(design) else {
        return Ok(Vec::new());
    };
    let names = part_names(design);
    let name = |id: &str| {
        names
            .get(id)
            .map_or_else(|| format!("`{id}`"), |name| format!("`{name}`"))
    };
    if let Some(error) = findings
        .iter()
        .find(|finding| finding.severity() == Severity::Error)
    {
        return Err(refused(format!(
            "the design isn't flown, as its checks found an error: {}",
            error.describe(&name)
        )));
    }
    Ok(findings
        .iter()
        .map(|finding| {
            // Both findings say where the real case sits further aft, and its mass with it.
            let margin = match finding {
                Finding::MotorPastMountTop { .. } | Finding::MotorIntoBlock { .. } => {
                    ". That alone would make the real static margin lower than this report's"
                }
                _ => "",
            };
            warning(
                WarningKind::Design,
                format!("design checks: {}{margin}", finding.describe(&name)),
            )
        })
        .collect())
}

/// Each stage's and part's name by its id, those with a name.
fn part_names(design: &hpr_design::Rocket) -> BTreeMap<&str, &str> {
    fn add<'a>(id: &'a str, name: &'a str, names: &mut BTreeMap<&'a str, &'a str>) {
        if !name.trim().is_empty() {
            names.insert(id, name.trim());
        }
    }
    fn each<'a>(parts: &'a [hpr_design::Component], names: &mut BTreeMap<&'a str, &'a str>) {
        for part in parts {
            add(&part.id, &part.name, names);
            each(&part.children, names);
        }
    }
    let mut names = BTreeMap::new();
    for stage in &design.stages {
        add(&stage.id, &stage.name, &mut names);
        each(&stage.components, &mut names);
    }
    names
}

/// The flight's own warnings: its envelope flags, the known issues it meets, and the ends of its
/// weather's tables it went past.
fn flight_warnings(flight: &Flight) -> Vec<ReportWarning> {
    let envelope = flight
        .envelope_flags()
        .into_iter()
        .map(|flag| warning(WarningKind::Envelope, flag.message()));
    let issues = flight.issue_warnings().iter().map(|issue| ReportWarning {
        kind: WarningKind::Issue,
        message: issue.message(),
        issue: Some(issue.number()),
        parts: issue.parts.clone(),
    });
    let tables = hpr_sim::beyond_table_messages(flight.beyond_tables(), "the flight")
        .into_iter()
        .map(|message| warning(WarningKind::Envelope, message));
    envelope.chain(issues).chain(tables).collect()
}

/// A warning for a flight that didn't end by coming down, which has no landing.
fn ended_early(termination: Termination) -> Option<ReportWarning> {
    let why = match termination {
        Termination::GroundHit => return None,
        Termination::NoLiftoff => "the rocket never lifted off",
        Termination::StalledOnRail => "the rocket stopped on the rail",
        Termination::TimeCap => "the flight reached the simulator's time limit before landing",
        Termination::StepLimit => "the flight reached the simulator's step limit before landing",
        _ => "the flight ended before landing",
    };
    Some(warning(
        WarningKind::Launch,
        format!("{why}, so the report has no landing"),
    ))
}

/// What a fall from apogee with nothing open is worth, after the reason for it.
const UNBRAKED: &str = "so the rocket falls from apogee on its airframe alone. The aerodynamics hold \
                        only at small angles of attack. Its landing time, speed and place, and any \
                        peak it sets in the fall, are not a prediction";

/// A warning for each device that never opened in the flight, and one where the rocket fell from
/// apogee with nothing open, all the way or for longer than [`notes::BRAKED_WITHIN_S`]. A flight
/// with no apogee has no fall from one, such as a rocket that never lifts off or tips off its rail.
fn unopened(rocket: &Rocket, flight: &Flight) -> Vec<ReportWarning> {
    let Some(apogee_s) = flight.apogee_time_s() else {
        return Vec::new();
    };
    let opened_s = |index: usize| {
        flight
            .result()
            .events
            .iter()
            .find(|event| event.kind == EventKind::Deployment(index))
            .map(|event| event.sample.time_s)
    };
    let devices = rocket.recovery();
    let mut warnings: Vec<ReportWarning> = devices
        .iter()
        .enumerate()
        .filter(|(index, _)| opened_s(*index).is_none())
        .map(|(_, device)| {
            warning(
                WarningKind::Recovery,
                format!("`{}` never opened before the flight ended", device.name),
            )
        })
        .collect();
    let first = devices
        .iter()
        .enumerate()
        .filter_map(|(index, device)| Some((device, opened_s(index)?)))
        .min_by(|a, b| a.1.total_cmp(&b.1));
    match first {
        None => {
            let why = if devices.is_empty() {
                "flies"
            } else {
                "opened"
            };
            warnings.push(warning(
                WarningKind::Recovery,
                format!("no recovery device {why}, {UNBRAKED}"),
            ));
        }
        Some((device, opened_s)) if opened_s > apogee_s + notes::BRAKED_WITHIN_S => {
            warnings.push(warning(
                WarningKind::Recovery,
                format!(
                    "the rocket fell {:.1} s from apogee before `{}` opened. The aerodynamics hold \
                     only at small angles of attack. Where it lands, and any peak in that fall, \
                     are not a prediction",
                    opened_s - apogee_s,
                    device.name
                ),
            ));
        }
        _ => {}
    }
    warnings
}

/// A warning for each device set to open above the apogee, which opened at the apogee instead
/// (#1239). The first `file_devices` are the design's, which OpenRocket's flight never opens.
fn above_apogee(rocket: &Rocket, file_devices: usize, flight: &Flight) -> Vec<ReportWarning> {
    let Some(apogee_m) = flight.apogee_m() else {
        return Vec::new();
    };
    rocket
        .recovery()
        .iter()
        .enumerate()
        .filter_map(|(index, device)| match device.trigger {
            Trigger::Altitude {
                height_above_ground_m,
            } if height_above_ground_m > apogee_m => Some(warning(
                WarningKind::Recovery,
                format!(
                    "`{}` is set to open {height_above_ground_m} m above the site, above the \
                     apogee, so it opened at apogee.{}",
                    device.name,
                    if index < file_devices {
                        " OpenRocket's flight of such a file never opens it."
                    } else {
                        ""
                    }
                ),
            )),
            _ => None,
        })
        .collect()
}
