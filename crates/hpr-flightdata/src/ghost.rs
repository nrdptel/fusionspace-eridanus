//! Ghost files: a flight's logs as time-synced trajectories in a frame at the pad, written as
//! JSON, CZML (Cesium's scene format) and glTF (an animated 3D scene), for a viewer to replay
//! ([M7.2g, ghost files][m7-2g]; [ADR-313][adr-313]).
//!
//! **The frame.** East, north and up in meters from the pad, on WGS 84 ([`LaunchFrame`], which
//! [`docs/physics/geodesy.md`][geodesy] derives from NGA.STND.0036). Time is seconds from the
//! log's liftoff ([`timeline::place`]), so two logs of one flight share a clock. A log with no
//! liftoff stands alone, on its own clock, with [`Track::synced`] false.
//!
//! **What is in a track, and how far to trust it.** The height comes from the first of these a
//! log has ([`UpFrom`]): the log's own altitude; a column whose zero the log doesn't state, less
//! its reading on the pad; or its GNSS altitude less the receiver's on the pad. Not the
//! [smoother]'s: on a barometer alone it can run far from the log through a sudden swing (6,618 m
//! past the card on RocketPy's Lince flight, as its recovery fires, where the health card says
//! to go by the reading), and a file for a viewer has no card. East and north come only from GNSS fixes,
//! joined linearly between fixes; a barometer alone gives a straight vertical line, and the file
//! says so. These are a log's numbers laid out for a viewer, not a reconstruction of the flight:
//! a transonic spike smaller than the screen below stays in a barometer's height, a receiver's lag on the climb stays in
//! east and north, and the [readings] remain the place for an apogee.
//!
//! **A simulated flight beside them.** A track can be a simulated flight's instead
//! ([`Track::simulated`]; [ADR-480][adr-480]). Nothing here simulates: `hpr-forensics` makes the
//! track, on the logs' clock and in the pad's frame, and each format marks it: a name that ends in
//! `(simulated)`, dashes in the color of a prediction, and its own text, with what was assumed to
//! lay it there. It can hold its attitude ([`Track::attitude_wxyz`]), which turns its marker.
//!
//! **Heights screened.** A height reached from the last one kept faster than [`FASTEST_M_S`], plus
//! [`HEIGHT_SCATTER_M`], is left out and counted ([`Track::heights_too_fast`]): a logger's last
//! rows can be garbage, as Juno III's 10,700 m and −2,490 m are. The first height kept is the first
//! that agrees with the middle of the log's first [`OPENING_ROWS`], so one bad first row can't shut
//! the flight out. A height more than [`BELOW_PAD_M`] under the pad is left out and counted
//! ([`Track::heights_below_pad`]): a receiver with no lock can write a height near sea level, as
//! one of Juno III's does for 3,400 rows. A moment with no height, where the track has heights, is
//! left out and counted, so a track has a height at every moment or at none; a viewer's line
//! crosses the gap. A clock past [`CLOCK_LIMIT_S`] is left out and counted, too.
//!
//! **Fixes screened.** A fix is left out, and counted ([`FixCounts`]), when it is not a place
//! (out of range, or a receiver's zero), when its clock doesn't go forward, when it lies more
//! than [`REACH_M`] from the track's median, or when reaching it from the last fix kept would take
//! more than [`FASTEST_M_S`] plus [`FIX_SCATTER_M`], the first fix kept chosen as the first height is.
//!
//! **The formats' limits.** CZML and glTF need a number at every moment, so where a track has no
//! fix yet or no longer it is held at the nearest fix; a track with no height is drawn at 0; a pad
//! of unknown place is drawn at 0°N 0°E ([`UNKNOWN_PAD`]), and of unknown height on the ellipsoid;
//! a receiver's height stands in for a height above the ellipsoid, which is off by the local
//! geoid, within about 110 m (EGM2008); each says so in its own text. CZML needs a
//! date, and logs rarely hold one, so every file uses [`CZML_EPOCH`] as liftoff, or as the first
//! moment of a log with no liftoff: the time on its clock is seconds from then, not the day of the
//! flight. glTF stores 32-bit floats and its
//! times can't be negative, so its clock starts at the earliest moment and
//! its root's `extras` give that moment; its numbers stand about 0.06 ms apart at 1,000 s, and
//! about 2 mm apart at 30 km.
//!
//! [m7-2g]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions-and-roadmap.md#m7-2g
//! [adr-313]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0313-ghost-files.md
//! [adr-480]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0480-a-simulated-track-in-a-ghost-file.md
//! [geodesy]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/physics/geodesy.md
//! [smoother]: crate::smoother

use base64::Engine as _;
use hpr_core::frames::LaunchFrame;
use hpr_core::geodesy::Geodetic;
use hpr_core::{DQuat, DVec3};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::filter::median;
use crate::log::{Channel, FlightLog, LogFormat, Quantity};
use crate::readings::{self, Reading, Readings};
use crate::timeline;

/// The most a fix may lie from the track's median, m. A hobby or high-power flight lands well
/// inside it; a receiver's garbage, such as a longitude with its sign flipped, doesn't.
pub const REACH_M: f64 = 200_000.0;
/// The fastest a track may move between fixes, m/s: above [the envelope's Mach 3.5][envelope] at
/// sea level, about 1,190 m/s.
///
/// [envelope]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0143-the-operating-envelope-and-a-stop-rule-for.md
pub const FASTEST_M_S: f64 = 1_500.0;
/// What two fixes may differ by standing still, m: a receiver's scatter with few satellites.
pub const FIX_SCATTER_M: f64 = 200.0;
/// What two heights may differ by a moment apart, m: a barometer's step at the worst of its noise.
pub const HEIGHT_SCATTER_M: f64 = 50.0;
/// How many of the last fixes before liftoff give the pad's place, by their median.
pub const PAD_FIXES: usize = 20;
/// What a CZML file calls liftoff, or a first moment; no log's date (module docs).
pub const CZML_EPOCH: &str = "2000-01-01T12:00:00Z";
/// Where a pad of unknown place is drawn, degrees and m, in CZML (module docs).
pub const UNKNOWN_PAD: (f64, f64, f64) = (0.0, 0.0, 0.0);
/// The highest or lowest a stated pad may stand, m: past any launch site, and a height a float
/// can still add to and subtract from.
pub const PAD_HEIGHT_LIMIT_M: f64 = 20_000.0;
/// The most a height may stand under the pad, m: a landing well down a valley from the pad stays
/// inside it, and a receiver's height near sea level from a pad on a plateau doesn't. Rows past it
/// are counted, and the file's text says so, so a deeper valley shows.
pub const BELOW_PAD_M: f64 = 500.0;
/// The most a clock may read, either way, s: about 317 years. A Unix clock in seconds fits; a
/// garbage row, which would overflow a date, doesn't.
pub const CLOCK_LIMIT_S: f64 = 1e10;
/// The longest a log may run from its opening, s: about 116 days. A row past it is a garbage clock.
pub const LONGEST_LOG_S: f64 = 1e7;
/// How many of a log's first usable rows find the first one to trust, by their middle value.
pub const OPENING_ROWS: usize = 9;
/// The radius of glTF's marker on each track, m: the size of a rocket seen from a field away.
const MARKER_RADIUS_M: f64 = 5.0;
/// The length of the marker of a track with an attitude, m, from its base to its nose.
const DART_LENGTH_M: f64 = 20.0;
/// Half the width of that marker's base, m.
const DART_RADIUS_M: f64 = 3.0;
/// How long each dash of a simulated track's line is in glTF, and each gap, s of the flight, or one
/// of the track's steps if that is longer: glTF has no dashed line of its own.
const DASH_S: f64 = 0.25;
/// How long each dash is in CZML, pixels.
const DASH_PX: f64 = 16.0;
/// How far a track's attitude may be from a unit quaternion, in its length, before no file draws
/// it: a rounding's worth, not a mistake's.
const UNIT_TOLERANCE: f64 = 1e-6;

/// A log to lay out, by the name a person knows it by, such as its file's name.
#[derive(Debug, Clone, Copy)]
pub struct Input<'a> {
    /// Its name.
    pub name: &'a str,
    /// The log.
    pub log: &'a FlightLog,
    /// Its readings, which hold the liftoff.
    pub read: &'a Readings,
}

/// The pad's place as the caller states it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StatedPad {
    /// Latitude, degrees north.
    pub latitude_deg: f64,
    /// Longitude, degrees east.
    pub longitude_deg: f64,
    /// Height above the WGS 84 ellipsoid, m; `None` to take it from the fixes, if there are any.
    pub height_m: Option<f64>,
}

/// Why a ghost can't be made.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
#[non_exhaustive]
pub enum GhostError {
    /// No logs were given.
    #[error("no logs to lay out")]
    NoLogs,
    /// A log holds neither a height nor a usable GNSS track.
    #[error("{name}: the log holds no height and no usable GNSS track")]
    NoTrack {
        /// The log.
        name: String,
    },
    /// One of several logs has no liftoff, so nothing puts it on the others' clock.
    #[error("{name}: the log has no liftoff to share a timeline by ({reason})")]
    NotOnTimeline {
        /// The log.
        name: String,
        /// Why its liftoff was withheld.
        reason: String,
    },
    /// The stated pad isn't a place.
    #[error("the pad isn't a place: {what}")]
    BadPad {
        /// What is wrong with it.
        what: String,
    },
    /// A ghost read back from outside this crate holds a track no file can draw.
    #[error("the track {name} can't be drawn: {what}")]
    BadTrack {
        /// The track.
        name: String,
        /// What is wrong with it.
        what: String,
    },
}

/// Where the pad's place came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum PadFrom {
    /// The caller stated it.
    Stated,
    /// The median of the last fixes before liftoff.
    FixesBeforeLiftoff,
    /// The first fix: no log holds one before liftoff, or none has a liftoff. The rocket may
    /// already have left: [`Pad::first_fix_after_liftoff_s`] says by how long, where it can.
    FirstFix,
    /// The simulated flight's launch site: no log holds a place.
    LaunchSite,
    /// No log holds a place: east and north are of nothing, and each drawn at 0.
    Unknown,
}

/// The pad: the frame's origin.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Pad {
    /// Latitude, degrees north; `None` when no log holds a place.
    pub latitude_deg: Option<f64>,
    /// Longitude, degrees east; `None` when no log holds a place.
    pub longitude_deg: Option<f64>,
    /// The pad's height, m: the caller's above the ellipsoid, or else the receiver's, most often
    /// above sea level, from fixes before liftoff or the first fix. Files draw it as if above the
    /// ellipsoid (module docs). `None` when no one states it.
    pub height_m: Option<f64>,
    /// Whether the caller stated [`Pad::height_m`], rather than a receiver.
    pub height_stated: bool,
    /// Where the place came from.
    pub from: PadFrom,
    /// For [`PadFrom::FirstFix`], how long after liftoff that fix was, s; `None` when it wasn't
    /// after, or no liftoff is known.
    pub first_fix_after_liftoff_s: Option<f64>,
}

/// Where a track's height came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum UpFrom {
    /// The log's altitude as it wrote it, above the logger's zero, or above the pad where that zero
    /// is in the climb, as an RRC3's usually is.
    LogAltitude,
    /// A column above sea level or an unstated zero, less its own reading on the pad: the median
    /// of its last [`PAD_FIXES`] samples before liftoff, or of its first with no liftoff.
    AltitudeLessPad,
    /// The GNSS altitude less the receiver's on the pad.
    GnssAltitude,
    /// A simulated flight's, as the barometer of the log beside it would read it: the standard
    /// atmosphere's altitude of the pressure there, less the pad's.
    SimulatedBarometer,
    /// A simulated flight's: the height climbed from the pad.
    SimulatedHeight,
    /// The log holds no height above the pad: each is `null`, and drawn at 0.
    Unknown,
}

/// How a simulated track's clock was put on the logs' ([`SimulatedTrack::clock_from`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum ClockFrom {
    /// Lined up at liftoff, which the same reader finds on the log and on the simulated flight.
    Liftoff,
    /// Assumed, as the log has no liftoff to read: the two climbs pass one height together.
    Climb,
    /// Assumed, as the log has no liftoff to read and no climb from a pad like the simulated one to
    /// go by: the simulated flight is launched at the log's first moment.
    FirstMoment,
}

/// What makes a [`Track`] a simulated flight's, and what was assumed to lay it beside the logs.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct SimulatedTrack {
    /// The design and the configuration flown, as the caller names them.
    pub design: String,
    /// Where it was flown from, in what air and wind and off what rail, in words.
    pub flown_in: String,
    /// The name of the log's track its clock is lined up with.
    pub beside: String,
    /// How its clock was put on that log's.
    pub clock_from: ClockFrom,
    /// How far the two clocks can be apart, s: the sum of the bounds of the two liftoffs. `null`
    /// where the clock is assumed, since nothing bounds a guess.
    pub clock_bound_s: Option<f64>,
    /// What was assumed for want of a reading in the logs, and what of the flight the track leaves
    /// out, a sentence each. Empty where there is neither.
    pub assumed: Vec<String>,
    /// Where the simulated flight left the range its model is made for or checked in, such as a high
    /// angle of attack, a sentence each. Empty where it didn't.
    pub cautions: Vec<String>,
}

/// A track's GNSS fixes, counted.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct FixCounts {
    /// The rows of the log's latitude and longitude columns.
    pub given: usize,
    /// Those kept.
    pub kept: usize,
    /// Left out: an empty cell, not a place, or a receiver's zero.
    pub not_a_place: usize,
    /// Left out: a position its receiver marks as not measured, which the log's reader holds as
    /// a gap and marks ([`crate::nmea::NOT_MEASURED`]): an NMEA 0183 `GGA` of fix quality 0 or
    /// 6, or an `RMC` of status `V` (#1818). Not counted in [`FixCounts::not_a_place`].
    pub not_measured: usize,
    /// Left out: the clock didn't go forward.
    pub clock_back: usize,
    /// Left out: past [`REACH_M`] from the median.
    pub out_of_reach: usize,
    /// Left out: too fast from the last kept ([`FASTEST_M_S`]).
    pub too_fast: usize,
}

/// One log's trajectory, or a simulated flight's ([`Track::simulated`]).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Track {
    /// The log's name, as the caller gave it; a simulated flight's ends in `(simulated)`.
    pub name: String,
    /// The logger the log's format names, as a person reads it, or `HPR Sim` for a simulated
    /// flight.
    pub logger: String,
    /// What makes this track a simulated flight's, and not a log's. `null` for a log's.
    #[serde(default)]
    pub simulated: Option<SimulatedTrack>,
    /// Whether [`Track::time_s`] counts from the log's liftoff; if not, it is the log's own clock.
    pub synced: bool,
    /// The liftoff on the log's own clock, s, when one was read; a simulated flight's is in
    /// seconds from its launch, as the log's reader finds it.
    pub liftoff_s: Option<f64>,
    /// The bound on the liftoff's error, s, when one was read. It is every moment's bound on this
    /// timeline.
    pub liftoff_bound_s: Option<f64>,
    /// Where the height came from.
    pub up_from: UpFrom,
    /// The moments kept, each later than the last, s.
    pub time_s: Vec<f64>,
    /// East of the pad at each moment, m; `null` before the first fix and after the last.
    pub east_m: Vec<Option<f64>>,
    /// North of the pad at each moment, m; `null` as for east.
    pub north_m: Vec<Option<f64>>,
    /// Height above the pad at each moment, m; every one `null` when [`UpFrom::Unknown`], none
    /// otherwise.
    pub up_m: Vec<Option<f64>>,
    /// Which way the rocket points at each moment: a unit quaternion, its scalar first, that turns
    /// the rocket's own axes into east, north and up. Its own +z runs out of its nose
    /// (`docs/physics/frames.md`). `null` at a moment where it isn't known, and `null` for the
    /// whole of a track that holds none, as every log's is.
    #[serde(default)]
    pub attitude_wxyz: Option<Vec<Option<[f64; 4]>>>,
    /// The fixes.
    pub fixes: FixCounts,
    /// The widest time between two kept fixes, s; east and north are a straight line across it.
    pub widest_fix_gap_s: Option<f64>,
    /// The log's rows left out for a clock that didn't go forward or is past [`CLOCK_LIMIT_S`], or
    /// a height empty or not a number.
    pub moments_left_out: usize,
    /// The log's rows left out for a height no flight could reach ([`FASTEST_M_S`]).
    pub heights_too_fast: usize,
    /// The log's rows left out for a height past [`BELOW_PAD_M`] under the pad.
    pub heights_below_pad: usize,
}

/// A flight's ghost: its logs' trajectories on one clock in one frame, and a simulated flight's
/// where one was laid beside them, as the JSON writes it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Ghost {
    /// `hpr-ghost`.
    pub format: String,
    /// The format's version.
    pub version: u32,
    /// The frame in words: east, north and up from the pad, in meters.
    pub frame: String,
    /// The pad.
    pub pad: Pad,
    /// Each log's trajectory, then a simulated flight's if there is one.
    pub tracks: Vec<Track>,
}

/// The fixes kept from a log, and each's height where it has one.
#[derive(Debug, Default)]
struct Fixes {
    time_s: Vec<f64>,
    latitude_deg: Vec<f64>,
    longitude_deg: Vec<f64>,
    height_m: Vec<Option<f64>>,
    counts: FixCounts,
}

/// The log's first channel of a quantity.
fn channel(log: &FlightLog, quantity: Quantity) -> Option<&Channel> {
    log.channels_of(quantity).next()
}

/// A known issue a ghost file's track meets, by its number on GitHub ([`issues`]; [ADR-414][adr-414],
/// the decision that a number warns where it prints).
///
/// [adr-414]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0414-m10-2b3-in-ten-the-warnings-by-where-their-numbers-print.md
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum GhostIssue {
    /// [#1817](https://github.com/nrdptel/fusionspace-eridanus/issues/1817): the track takes the
    /// log's first latitude, longitude and GNSS height channels, and two layouts the readers
    /// produce put another position first. A Featherweight ground station's log writes the
    /// station's own `GS Lat`, `GS Lon` and `GS Alt asl` before the tracker's, so the ghost's
    /// east and north, and its up with no barometer, are a fixed point; a GPX file's track
    /// segments are channel sets of their own, and the ghost keeps the first, which in the
    /// issue's sample stops at 92.6 m of its climb. Which way east, north and up err turns with
    /// the layout. It warns on a log that holds more than one channel of latitude or of
    /// longitude, where the first may not be the rocket's, except an NMEA 0183 log's, whose
    /// channels are one receiver's `GGA` and `RMC` positions.
    FirstPositionChannel,
}

impl GhostIssue {
    /// Every issue, in the order of their numbers.
    pub const ALL: [Self; 1] = [Self::FirstPositionChannel];

    /// The issue's number on GitHub.
    #[must_use]
    pub const fn number(self) -> u32 {
        match self {
            Self::FirstPositionChannel => 1817,
        }
    }

    /// The issue's page.
    #[must_use]
    pub fn url(self) -> String {
        format!(
            "https://github.com/nrdptel/fusionspace-eridanus/issues/{}",
            self.number()
        )
    }

    /// What the issue means for the ghost's track, in words that start with its number.
    #[must_use]
    pub const fn message(self) -> &'static str {
        match self {
            Self::FirstPositionChannel => {
                "issue #1817: the log holds more than one channel of latitude or longitude, and \
                 the ghost takes the first; on a Featherweight ground station's log that is the \
                 station's own position, a fixed point, and on a GPX file of several track \
                 segments it is the first segment's, which can stop short in the boost, so the \
                 track's east, north and, with no barometer, up may not be the rocket's"
            }
        }
    }
}

/// The known issues a log's ghost track meets, in the order of their numbers ([`GhostIssue`]).
#[must_use]
pub fn issues(log: &FlightLog) -> Vec<GhostIssue> {
    let several = |quantity| log.channels_of(quantity).nth(1).is_some();
    GhostIssue::ALL
        .into_iter()
        .filter(|issue| match issue {
            GhostIssue::FirstPositionChannel => {
                log.format != LogFormat::Nmea0183
                    && (several(Quantity::Latitude) || several(Quantity::Longitude))
            }
        })
        .collect()
}

/// The pad frame at a place; `None` if it isn't one.
fn frame_at(latitude_deg: f64, longitude_deg: f64, height_m: f64) -> Option<LaunchFrame> {
    let origin = Geodetic::from_degrees(latitude_deg, longitude_deg, height_m).ok()?;
    LaunchFrame::wgs84(origin).ok()
}

/// East and north of `frame`'s origin, m.
fn east_north(frame: &LaunchFrame, latitude_deg: f64, longitude_deg: f64) -> Option<(f64, f64)> {
    let point =
        Geodetic::from_degrees(latitude_deg, longitude_deg, frame.origin().height_m).ok()?;
    let enu = frame.enu_from_geodetic(point);
    Some((enu.x, enu.y))
}

/// East and north of a pad, m, as a track lays a fix out: `place` and `pad`, each a latitude and a
/// longitude in degrees, both on the ellipsoid, in the flat plane at the pad. A height doesn't come
/// into it, so a place read high above the ground lands where a receiver's fix of it does. `None`
/// if either isn't a place on Earth.
#[must_use]
pub fn east_north_m(pad: (f64, f64), place: (f64, f64)) -> Option<(f64, f64)> {
    east_north(&frame_at(pad.0, pad.1, 0.0)?, place.0, place.1)
}

/// A longitude moved by whole turns into [-180°, 180°); one already there is returned as it is,
/// with no rounding.
fn wrapped_deg(longitude_deg: f64) -> f64 {
    if (-180.0..180.0).contains(&longitude_deg) {
        longitude_deg
    } else {
        (longitude_deg + 180.0).rem_euclid(360.0) - 180.0
    }
}

/// The median of `longitudes_deg`, for fixes that may lie either side of the ±180° meridian
/// (#1093). It is the plain median unless the longitudes' median absolute deviation from it is
/// over 90°. A track within [`REACH_M`] of its middle spans at most 400 km, 3.6° of longitude at
/// the equator and 7.2° at 60°, so one with most of its fixes together is spread that far only
/// when the meridian cuts it in two (or near a pole). Then the median is taken
/// with the cut moved to 0° (each western longitude a turn on) and brought back into
/// [−180°, 180°). The rule looks at the whole set and not at any one fix, so a bad fix, such as
/// one with its sign flipped, moves it no more than it moves a plain median; and a track with more
/// than half its fixes within 90° of their median takes the plain median, bit for bit.
fn median_longitude(longitudes_deg: &[f64]) -> Option<f64> {
    let middle_and_spread = |mut values: Vec<f64>| -> Option<(f64, f64)> {
        let middle = median(&mut values)?;
        let mut off: Vec<f64> = values.iter().map(|v| (v - middle).abs()).collect();
        Some((middle, median(&mut off)?))
    };
    let (plain, spread) = middle_and_spread(longitudes_deg.to_vec())?;
    if spread <= 90.0 {
        return Some(plain);
    }
    let turned: Vec<f64> = longitudes_deg
        .iter()
        .map(|&lon| if lon < 0.0 { lon + 360.0 } else { lon })
        .collect();
    middle_and_spread(turned).map(|(middle, _)| wrapped_deg(middle))
}

/// Whether a latitude and longitude, degrees, are a place: in range, and not a receiver's zero,
/// within 0.01° of 0°N 0°E.
#[must_use]
pub fn a_place(latitude_deg: f64, longitude_deg: f64) -> bool {
    latitude_deg.abs() <= 90.0
        && longitude_deg.abs() <= 180.0
        && !(latitude_deg.abs() < 0.01 && longitude_deg.abs() < 0.01)
}

/// How many of the first `samples`, a time and a value each, don't agree with the middle of the
/// first [`OPENING_ROWS`]: reached from it no faster than [`FASTEST_M_S`], plus `scatter_m`.
fn opening_outliers(samples: &[(f64, f64)], scatter_m: f64) -> usize {
    let mut opening = samples[..samples.len().min(OPENING_ROWS)].to_vec();
    opening.sort_by(|a, b| a.1.total_cmp(&b.1));
    let Some(&(middle_s, middle)) = opening.get(opening.len() / 2) else {
        return 0;
    };
    samples
        .iter()
        .position(|(time, value)| {
            (value - middle).abs() <= FASTEST_M_S * (time - middle_s).abs() + scatter_m
        })
        .unwrap_or(0)
}

/// A test of a clock's readings: within [`CLOCK_LIMIT_S`], and [`LONGEST_LOG_S`] of the middle of
/// the first [`OPENING_ROWS`] within it.
fn clock_test(times: &[f64]) -> impl Fn(f64) -> bool + use<> {
    let mut opening: Vec<f64> = times
        .iter()
        .copied()
        .filter(|time| time.abs() <= CLOCK_LIMIT_S)
        .take(OPENING_ROWS)
        .collect();
    let middle = median(&mut opening).unwrap_or(0.0);
    move |time: f64| time.abs() <= CLOCK_LIMIT_S && (time - middle).abs() <= LONGEST_LOG_S
}

/// The fixes of `log`, screened (module docs).
fn screened_fixes(log: &FlightLog) -> Fixes {
    screened_with_height(log, Quantity::GnssAltitude)
}

/// The fixes of `log`, screened, each with its height from the log's column of `quantity`.
fn screened_with_height(log: &FlightLog, quantity: Quantity) -> Fixes {
    let mut out = Fixes::default();
    let (Some(latitude), Some(longitude)) = (
        channel(log, Quantity::Latitude),
        channel(log, Quantity::Longitude),
    ) else {
        return out;
    };
    let rows = latitude.values.len().min(longitude.values.len());
    let height = channel(log, quantity).filter(|c| c.values.len() == rows);
    out.counts.given = rows;
    // The reader's marks of positions held as not measured, beside the latitude's sentence.
    let held = latitude
        .column
        .strip_suffix(" latitude")
        .and_then(|address| {
            let name = format!("{address} {}", crate::nmea::NOT_MEASURED);
            log.channels_of(Quantity::Number)
                .find(|c| c.column == name && c.values.len() == latitude.values.len())
        })
        .filter(|_| log.format == LogFormat::Nmea0183);
    let in_clock = clock_test(&latitude.time_s);
    let mut places = Vec::new();
    for row in 0..rows {
        let (lat, lon, time) = (
            latitude.values[row],
            longitude.values[row],
            latitude.time_s.get(row).copied().unwrap_or(f64::NAN),
        );
        if in_clock(time) && a_place(lat, lon) {
            places.push((row, time, lat, lon));
        } else if held.is_some_and(|c| c.values[row] == 1.0) {
            out.counts.not_measured += 1;
        } else {
            out.counts.not_a_place += 1;
        }
    }
    let latitudes: Vec<f64> = places.iter().map(|p| p.2).collect();
    let longitudes: Vec<f64> = places.iter().map(|p| p.3).collect();
    // The longitudes' middle holds for a track across the ±180° meridian too.
    let (Some(mid_lat), Some(mid_lon)) = (
        median(&mut latitudes.clone()),
        median_longitude(&longitudes),
    ) else {
        return out;
    };
    let Some(frame) = frame_at(mid_lat, mid_lon, 0.0) else {
        out.counts.not_a_place += places.len();
        return out;
    };
    let mut within = Vec::with_capacity(places.len());
    for (row, time, lat, lon) in places {
        let Some((east, north)) = east_north(&frame, lat, lon) else {
            out.counts.not_a_place += 1;
            continue;
        };
        if east.hypot(north) > REACH_M {
            out.counts.out_of_reach += 1;
            continue;
        }
        within.push((row, time, lat, lon, east, north));
    }
    let easts: Vec<(f64, f64)> = within.iter().map(|fix| (fix.1, fix.4)).collect();
    let norths: Vec<(f64, f64)> = within.iter().map(|fix| (fix.1, fix.5)).collect();
    let opening =
        opening_outliers(&easts, FIX_SCATTER_M).max(opening_outliers(&norths, FIX_SCATTER_M));
    out.counts.too_fast += opening;
    let mut last: Option<(f64, f64, f64)> = None;
    for &(row, time, lat, lon, east, north) in within.iter().skip(opening) {
        if let Some((t, e, n)) = last {
            if time <= t {
                out.counts.clock_back += 1;
                continue;
            }
            if (east - e).hypot(north - n) > FASTEST_M_S * (time - t) + FIX_SCATTER_M {
                out.counts.too_fast += 1;
                continue;
            }
        }
        last = Some((time, east, north));
        out.time_s.push(time);
        out.latitude_deg.push(lat);
        out.longitude_deg.push(lon);
        out.height_m.push(
            height
                .map(|c| c.values[row])
                .filter(|h| h.is_finite() && *h != 0.0),
        );
        out.counts.kept += 1;
    }
    out
}

/// The receiver's own height at each fix of `log` that a ghost keeps: the time on the log's clock, s,
/// and the height, m, most often above sea level. A fix with no height is left out. A GPX track's
/// elevation is its receiver's, though the log holds it as an altitude of no stated sensor.
#[must_use]
pub fn fix_heights(log: &FlightLog) -> Vec<(f64, f64)> {
    let fixes = screened_with_height(
        log,
        if log.format == LogFormat::Gpx {
            Quantity::Altitude
        } else {
            Quantity::GnssAltitude
        },
    );
    fixes
        .time_s
        .into_iter()
        .zip(fixes.height_m)
        .filter_map(|(time_s, height_m)| Some((time_s, height_m?)))
        .collect()
}

/// The liftoff of a log's readings, and its bound.
fn liftoff_of(read: &Readings) -> Option<(f64, f64)> {
    match timeline::place(read) {
        Reading::Read(placed) => Some((placed.zero_s, placed.bound_s)),
        Reading::Withheld(_) => None,
    }
}

/// The pad from what the caller stated and each log's fixes.
fn pad_of(
    stated: Option<StatedPad>,
    logs: &[(Option<(f64, f64)>, Fixes)],
) -> Result<(Pad, Option<f64>), GhostError> {
    // The first log with fixes before liftoff, or else the first with any.
    let before = logs.iter().find_map(|(liftoff, fixes)| {
        let (zero_s, _) = (*liftoff)?;
        let end = fixes.time_s.iter().take_while(|t| **t < zero_s).count();
        (end > 0).then_some((fixes, end.saturating_sub(PAD_FIXES)..end))
    });
    let from_fixes = before.as_ref().map(|(fixes, range)| {
        let mut lat = fixes.latitude_deg[range.clone()].to_vec();
        let lon = &fixes.longitude_deg[range.clone()];
        let mut height: Vec<f64> = fixes.height_m[range.clone()]
            .iter()
            .flatten()
            .copied()
            .collect();
        (median(&mut lat), median_longitude(lon), median(&mut height))
    });
    let first = logs
        .iter()
        .find(|(_, fixes)| !fixes.time_s.is_empty())
        .map(|(liftoff, fixes)| {
            let late = liftoff
                .map(|(zero_s, _)| fixes.time_s[0] - zero_s)
                .filter(|late| *late >= 0.0);
            (fixes, late)
        });
    // The height the fixes give the pad: from before liftoff, or the first fix's own unless it was
    // after liftoff. Never a later fix's, which may be in flight.
    let height_of_fixes = from_fixes
        .and_then(|(_, _, height)| height)
        .or_else(|| match first {
            Some((fixes, None)) if before.is_none() => fixes.height_m[0],
            _ => None,
        });
    if let Some(pad) = stated {
        if !(pad.latitude_deg.abs() <= 90.0 && pad.longitude_deg.abs() <= 180.0) {
            return Err(GhostError::BadPad {
                what: format!(
                    "latitude {} and longitude {} are out of range",
                    pad.latitude_deg, pad.longitude_deg
                ),
            });
        }
        if pad
            .height_m
            .is_some_and(|h| h.is_nan() || h.abs() > PAD_HEIGHT_LIMIT_M)
        {
            return Err(GhostError::BadPad {
                what: format!("its height is past {PAD_HEIGHT_LIMIT_M} m, or not a number"),
            });
        }
        let height_m = pad.height_m.or(height_of_fixes);
        return Ok((
            Pad {
                latitude_deg: Some(pad.latitude_deg),
                longitude_deg: Some(pad.longitude_deg),
                height_m,
                height_stated: pad.height_m.is_some(),
                from: PadFrom::Stated,
                first_fix_after_liftoff_s: None,
            },
            // The receiver's own reading on the pad is the zero for its heights, whose datum may
            // not be the stated height's.
            height_of_fixes.or(height_m),
        ));
    }
    if let Some((Some(lat), Some(lon), _)) = from_fixes {
        return Ok((
            Pad {
                latitude_deg: Some(lat),
                longitude_deg: Some(lon),
                height_m: height_of_fixes,
                height_stated: false,
                from: PadFrom::FixesBeforeLiftoff,
                first_fix_after_liftoff_s: None,
            },
            height_of_fixes,
        ));
    }
    if let Some((fixes, late)) = first {
        return Ok((
            Pad {
                latitude_deg: Some(fixes.latitude_deg[0]),
                longitude_deg: Some(fixes.longitude_deg[0]),
                height_m: height_of_fixes,
                height_stated: false,
                from: PadFrom::FirstFix,
                first_fix_after_liftoff_s: late,
            },
            height_of_fixes,
        ));
    }
    Ok((
        Pad {
            latitude_deg: None,
            longitude_deg: None,
            height_m: None,
            height_stated: false,
            from: PadFrom::Unknown,
            first_fix_after_liftoff_s: None,
        },
        None,
    ))
}

/// The height's moments and values, on the log's clock.
struct Heights {
    from: UpFrom,
    time_s: Vec<f64>,
    up_m: Vec<Option<f64>>,
}

/// A column's own reading on the pad: the median of its last [`PAD_FIXES`] samples before liftoff,
/// or, with no liftoff or none before it, of its first.
fn column_pad(column: &Channel, liftoff: Option<(f64, f64)>) -> Option<f64> {
    let usable = || {
        column
            .time_s
            .iter()
            .zip(&column.values)
            .filter(|(time, value)| time.is_finite() && value.is_finite())
    };
    let before: Vec<f64> = liftoff.map_or_else(Vec::new, |(zero_s, _)| {
        usable()
            .filter(|(time, _)| **time < zero_s)
            .map(|(_, value)| *value)
            .collect()
    });
    let mut values = if before.is_empty() {
        usable().take(PAD_FIXES).map(|(_, value)| *value).collect()
    } else {
        before[before.len().saturating_sub(PAD_FIXES)..].to_vec()
    };
    median(&mut values)
}

/// The first usable height of `log`, by the order of [`UpFrom`]. `gnss_zero_m` is the receiver's
/// reading on the pad, and `zero_m` how far above the pad the log's own zero stands, `None` where
/// nothing says ([`readings::zero_above_pad_m`]).
fn heights_of(
    log: &FlightLog,
    fixes: &Fixes,
    liftoff: Option<(f64, f64)>,
    gnss_zero_m: Option<f64>,
    zero_m: Option<f64>,
) -> Option<Heights> {
    // A height above ground needs nothing taken off. Without one, a column of another zero does,
    // whichever of the log's fields holds it, so it comes first.
    let above_ground = channel(log, Quantity::AltitudeAboveGround);
    let other_zero = channel(log, Quantity::Altitude).or(channel(log, Quantity::AltitudeMsl));
    if let (None, Some(column)) = (above_ground, other_zero)
        && let Some(pad) = column_pad(column, liftoff)
    {
        return Some(Heights {
            from: UpFrom::AltitudeLessPad,
            time_s: column.time_s.clone(),
            up_m: column.values.iter().map(|h| Some(*h - pad)).collect(),
        });
    }
    if !log.altitude_m.is_empty() && log.altitude_m.len() == log.time_s.len() {
        return Some(Heights {
            from: if zero_m.is_some() {
                UpFrom::LogAltitude
            } else {
                UpFrom::Unknown
            },
            time_s: log.time_s.clone(),
            up_m: log
                .altitude_m
                .iter()
                .map(|h| zero_m.map(|zero_m| *h + zero_m))
                .collect(),
        });
    }
    if let Some(column) = above_ground {
        return Some(Heights {
            from: UpFrom::LogAltitude,
            time_s: column.time_s.clone(),
            up_m: column.values.iter().map(|h| Some(*h)).collect(),
        });
    }
    if fixes.time_s.is_empty() {
        return None;
    }
    let zero = gnss_zero_m.filter(|_| fixes.height_m.iter().any(Option::is_some));
    Some(Heights {
        from: if zero.is_some() {
            UpFrom::GnssAltitude
        } else {
            UpFrom::Unknown
        },
        time_s: fixes.time_s.clone(),
        up_m: fixes
            .height_m
            .iter()
            .map(|h| zero.and_then(|zero| h.map(|h| h - zero)))
            .collect(),
    })
}

/// `values` at `at`, a straight line between the two `times` either side; `None` outside them.
/// `times` go forward, so the search is a walk that `cursor` keeps.
fn join(times: &[f64], values: &[f64], at: f64, cursor: &mut usize) -> Option<f64> {
    let (&first, &last) = (times.first()?, times.last()?);
    if at < first || at > last {
        return None;
    }
    while *cursor + 1 < times.len() && times[*cursor + 1] < at {
        *cursor += 1;
    }
    let (a, b) = (*cursor, (*cursor + 1).min(times.len() - 1));
    if times[b] <= times[a] {
        return Some(values[a]);
    }
    let weight = ((at - times[a]) / (times[b] - times[a])).clamp(0.0, 1.0);
    Some(values[a] + weight * (values[b] - values[a]))
}

/// Lays one log out in the pad's frame.
fn track_of(
    input: Input<'_>,
    liftoff: Option<(f64, f64)>,
    fixes: &Fixes,
    pad: &Pad,
    gnss_zero_m: Option<f64>,
) -> Result<Track, GhostError> {
    let heights = heights_of(
        input.log,
        fixes,
        liftoff,
        gnss_zero_m,
        readings::zero_above_pad_m(input.log, input.read),
    )
    .ok_or_else(|| GhostError::NoTrack {
        name: input.name.to_owned(),
    })?;
    let frame = match (pad.latitude_deg, pad.longitude_deg) {
        (Some(lat), Some(lon)) => frame_at(lat, lon, 0.0),
        _ => None,
    };
    let (fix_east, fix_north): (Vec<f64>, Vec<f64>) = match &frame {
        Some(frame) => fixes
            .latitude_deg
            .iter()
            .zip(&fixes.longitude_deg)
            .map(|(lat, lon)| east_north(frame, *lat, *lon).unwrap_or((f64::NAN, f64::NAN)))
            .unzip(),
        None => Default::default(),
    };
    let zero_s = liftoff.map_or(0.0, |(zero_s, _)| zero_s);
    let mut track = Track {
        name: input.name.to_owned(),
        logger: input.log.logger.clone(),
        simulated: None,
        synced: liftoff.is_some(),
        liftoff_s: liftoff.map(|(zero_s, _)| zero_s),
        liftoff_bound_s: liftoff.map(|(_, bound_s)| bound_s),
        up_from: heights.from,
        time_s: Vec::with_capacity(heights.time_s.len()),
        east_m: Vec::with_capacity(heights.time_s.len()),
        north_m: Vec::with_capacity(heights.time_s.len()),
        up_m: Vec::with_capacity(heights.time_s.len()),
        attitude_wxyz: None,
        fixes: fixes.counts,
        widest_fix_gap_s: fixes
            .time_s
            .windows(2)
            .map(|pair| pair[1] - pair[0])
            .reduce(f64::max),
        moments_left_out: 0,
        heights_too_fast: 0,
        heights_below_pad: 0,
    };
    let in_clock = clock_test(&heights.time_s);
    let above_floor = |height: f64| height >= -BELOW_PAD_M;
    // The rows that could be the first height kept, and which of them is.
    let candidates: Vec<(usize, (f64, f64))> = heights
        .time_s
        .iter()
        .zip(&heights.up_m)
        .enumerate()
        .filter_map(|(row, (&time, &up))| {
            let height = up.filter(|h| h.is_finite() && above_floor(*h))?;
            in_clock(time).then_some((row, (time, height)))
        })
        .collect();
    let samples: Vec<(f64, f64)> = candidates.iter().map(|(_, sample)| *sample).collect();
    let first_row = candidates
        .get(opening_outliers(&samples, HEIGHT_SCATTER_M))
        .map_or(0, |(row, _)| *row);
    let has_heights = heights.from != UpFrom::Unknown;
    let (mut east_cursor, mut north_cursor) = (0, 0);
    let mut last = f64::NEG_INFINITY;
    let mut last_up: Option<(f64, f64)> = None;
    for (row, (&time, &up)) in heights.time_s.iter().zip(&heights.up_m).enumerate() {
        if !in_clock(time)
            || time <= last
            || up.is_some_and(|h| !h.is_finite())
            || (has_heights && up.is_none())
        {
            track.moments_left_out += 1;
            continue;
        }
        if up.is_some_and(|height| !above_floor(height)) {
            track.heights_below_pad += 1;
            continue;
        }
        if row < first_row {
            track.heights_too_fast += 1;
            continue;
        }
        if let (Some(height), Some((t, held))) = (up, last_up)
            && (height - held).abs() > FASTEST_M_S * (time - t) + HEIGHT_SCATTER_M
        {
            track.heights_too_fast += 1;
            continue;
        }
        last = time;
        if let Some(height) = up {
            last_up = Some((time, height));
        }
        track.time_s.push(time - zero_s);
        track
            .east_m
            .push(join(&fixes.time_s, &fix_east, time, &mut east_cursor));
        track
            .north_m
            .push(join(&fixes.time_s, &fix_north, time, &mut north_cursor));
        track.up_m.push(up);
    }
    if track.time_s.is_empty() {
        return Err(GhostError::NoTrack {
            name: input.name.to_owned(),
        });
    }
    Ok(track)
}

/// Lays `logs` out as one flight's ghost. With more than one log, each needs a liftoff.
pub fn build(logs: &[Input<'_>], pad: Option<StatedPad>) -> Result<Ghost, GhostError> {
    if logs.is_empty() {
        return Err(GhostError::NoLogs);
    }
    let mut placed = Vec::with_capacity(logs.len());
    for input in logs {
        let liftoff = liftoff_of(input.read);
        if liftoff.is_none()
            && logs.len() > 1
            && let Reading::Withheld(withheld) = &input.read.liftoff
        {
            return Err(GhostError::NotOnTimeline {
                name: input.name.to_owned(),
                reason: withheld.detail.clone(),
            });
        }
        placed.push((liftoff, screened_fixes(input.log)));
    }
    let (pad, gnss_zero_m) = pad_of(pad, &placed)?;
    let tracks = logs
        .iter()
        .zip(&placed)
        .map(|(input, (liftoff, fixes))| track_of(*input, *liftoff, fixes, &pad, gnss_zero_m))
        .collect::<Result<Vec<Track>, GhostError>>()?;
    Ok(Ghost {
        format: "hpr-ghost".to_owned(),
        version: 1,
        frame: "east, north and up from the pad, m, on WGS 84; time from liftoff, s".to_owned(),
        pad,
        tracks,
    })
}

/// A track's moments as CZML and glTF draw them: every number known (module docs).
fn drawn(track: &Track) -> Vec<[f64; 4]> {
    let nearest = |values: &[Option<f64>]| -> Vec<f64> {
        let mut filled: Vec<f64> = Vec::with_capacity(values.len());
        let mut held = values.iter().flatten().next().copied().unwrap_or(0.0);
        for value in values {
            held = value.unwrap_or(held);
            filled.push(held);
        }
        filled
    };
    let (east, north) = (nearest(&track.east_m), nearest(&track.north_m));
    track
        .time_s
        .iter()
        .enumerate()
        .map(|(i, time)| [*time, east[i], north[i], track.up_m[i].unwrap_or(0.0)])
        .collect()
}

/// A track's attitude at the moments it is known, each on the last one's side of the sphere of
/// quaternions, so that a viewer turning from one to the next goes the short way.
fn attitudes(track: &Track) -> Vec<(f64, DQuat)> {
    let mut known: Vec<(f64, DQuat)> = Vec::new();
    for (time, attitude) in track
        .time_s
        .iter()
        .zip(track.attitude_wxyz.iter().flatten())
    {
        let Some([w, x, y, z]) = *attitude else {
            continue;
        };
        let q = DQuat::from_xyzw(x, y, z, w).normalize();
        let q = match known.last() {
            Some((_, last)) if last.dot(q) < 0.0 => -q,
            _ => q,
        };
        known.push((*time, q));
    }
    known
}

/// What a drawing says of a simulated track before what it says of any: that it is one, what
/// flew, and how it was laid beside the logs.
fn of_the_simulated(track: &Track, simulated: &SimulatedTrack) -> Vec<String> {
    let mut words = vec![format!(
        "{}: a flight simulated by HPR Sim, not a measured one. It is {}, flown in {}.",
        track.name, simulated.design, simulated.flown_in
    )];
    if simulated.clock_from == ClockFrom::Liftoff {
        words.push(format!(
            "Seconds from liftoff, lined up with {}'s{}; east, north and up from the pad.",
            simulated.beside,
            simulated
                .clock_bound_s
                // Up, so that the bound holds as written.
                .map_or_else(String::new, |bound_s| {
                    format!(" within {:.2} s", (bound_s * 100.0).ceil() / 100.0)
                })
        ));
    } else {
        words.push(format!(
            "Seconds on the clock of {}; east, north and up from the pad.",
            simulated.beside
        ));
    }
    words.push(
        match track.up_from {
            UpFrom::SimulatedBarometer => {
                "Its height is what a barometer reads of it in the air it flew in."
            }
            _ => "Its height is the height climbed.",
        }
        .to_owned(),
    );
    words.extend(simulated.assumed.iter().chain(&simulated.cautions).cloned());
    let known = attitudes(track).len();
    if known == 0 {
        words.push("Which way it points isn't known.".to_owned());
    } else if known < track.time_s.len() {
        words.push(
            "It points as the rocket does until it comes down under a parachute or streamer, or \
             tumbling. How it hangs or turns after that isn't modeled: it is drawn as it last \
             pointed."
                .to_owned(),
        );
    }
    words
}

/// What each drawing must say it has assumed, in words.
fn assumed(ghost: &Ghost, track: &Track) -> String {
    let mut words = match &track.simulated {
        Some(simulated) => of_the_simulated(track, simulated),
        None => vec![format!(
            "{}: seconds from {}; east, north and up from the pad.",
            track.name,
            if track.synced {
                "liftoff, by the log's reading"
            } else {
                "the log's own zero: it has no liftoff"
            }
        )],
    };
    if ghost.pad.from == PadFrom::LaunchSite {
        words.push(
            "No log holds a place: the pad is the simulated flight's launch site.".to_owned(),
        );
    }
    if ghost.pad.from == PadFrom::Unknown {
        words.push("The pad's place isn't known: it is drawn at 0N 0E.".to_owned());
    } else if ghost.pad.height_m.is_none() {
        words.push(
            "The pad's height isn't known: the path starts on the WGS 84 ellipsoid, which can be \
             far under or over the ground."
                .to_owned(),
        );
    } else if ghost.pad.from == PadFrom::LaunchSite {
        words.push(
            "Its height is drawn as if above the ellipsoid: off by the local geoid, within about \
             110 m, if it is above sea level."
                .to_owned(),
        );
    } else if !ghost.pad.height_stated {
        words.push(
            "The pad's height is the receiver's, drawn as if above the ellipsoid: off by the \
             local geoid, within about 110 m, if it states sea level."
                .to_owned(),
        );
    }
    if ghost.pad.from == PadFrom::FirstFix {
        words.push(
            if track.simulated.is_some() {
                "The pad is the log's first fix."
            } else {
                "The pad is the track's first fix."
            }
            .to_owned(),
        );
    }
    if track.simulated.is_some() {
        return words.join(" ");
    }
    if track.fixes.kept == 0 {
        words.push("The log has no GNSS track: a straight vertical line.".to_owned());
    } else if track.east_m.iter().any(Option::is_none) {
        words.push("Outside the fixes it is held at the nearest.".to_owned());
    }
    if track.up_from == UpFrom::Unknown {
        words.push("The log holds no height above the pad: drawn at 0.".to_owned());
    }
    if track.up_from == UpFrom::AltitudeLessPad {
        words.push(
            "The log's altitude states no zero at the pad: taken less its own reading there, or \
             its first rows' with no liftoff."
                .to_owned(),
        );
    }
    if track.fixes.not_measured > 0 {
        words.push(format!(
            "{} of the log's positions are left out of the fixes: its receiver marks them as not \
             measured.",
            track.fixes.not_measured
        ));
    }
    let left_out = track.moments_left_out + track.heights_too_fast + track.heights_below_pad;
    if left_out > 0 {
        words.push(format!(
            "{left_out} of the log's rows are left out: a line crosses each gap."
        ));
    }
    words.join(" ")
}

impl Ghost {
    /// Why no file can draw this ghost, if so: it holds what [`build`] never writes. A ghost is
    /// public data, and JSON read back can hold anything.
    fn check(&self) -> Result<(), GhostError> {
        let bad = |name: &str, what: &str| GhostError::BadTrack {
            name: name.to_owned(),
            what: what.to_owned(),
        };
        if self.tracks.is_empty() {
            return Err(GhostError::NoLogs);
        }
        if let (Some(lat), Some(lon)) = (self.pad.latitude_deg, self.pad.longitude_deg)
            && frame_at(lat, lon, self.pad.height_m.unwrap_or(0.0)).is_none()
        {
            return Err(GhostError::BadPad {
                what: format!("latitude {lat} and longitude {lon}"),
            });
        }
        for track in &self.tracks {
            let moments = track.time_s.len();
            if moments == 0 {
                return Err(bad(&track.name, "it has no moments"));
            }
            if track.east_m.len() != moments
                || track.north_m.len() != moments
                || track.up_m.len() != moments
            {
                return Err(bad(&track.name, "its columns differ in length"));
            }
            if track
                .time_s
                .iter()
                .any(|t| t.is_nan() || t.abs() > CLOCK_LIMIT_S)
                || track.time_s.windows(2).any(|pair| pair[1] <= pair[0])
            {
                return Err(bad(
                    &track.name,
                    "its clock doesn't go forward inside its limit",
                ));
            }
            let finite = |values: &[Option<f64>]| values.iter().flatten().all(|v| v.is_finite());
            if !finite(&track.east_m) || !finite(&track.north_m) || !finite(&track.up_m) {
                return Err(bad(&track.name, "a place isn't a number"));
            }
            if let Some(attitude) = &track.attitude_wxyz {
                if attitude.len() != moments {
                    return Err(bad(&track.name, "its columns differ in length"));
                }
                let unit = |q: &[f64; 4]| {
                    let length = q.iter().map(|part| part * part).sum::<f64>().sqrt();
                    (length - 1.0).abs() <= UNIT_TOLERANCE
                };
                if !attitude.iter().flatten().all(unit) {
                    return Err(bad(&track.name, "an attitude isn't a unit quaternion"));
                }
            }
        }
        Ok(())
    }

    /// The moment of [`CZML_EPOCH`] plus `seconds`, written with whole milliseconds; `up` rounds
    /// forward and otherwise back, so that a span holds every moment. [`Ghost::check`] holds
    /// `seconds` to [`CLOCK_LIMIT_S`], so the milliseconds fit.
    #[allow(
        clippy::cast_possible_truncation,
        reason = "under 1e14 milliseconds, by the clock's limit: far inside i64"
    )]
    fn czml_time(seconds: f64, up: bool) -> String {
        let scaled = seconds * 1000.0;
        // A millisecond past the rounding: a reader's sums over a date mustn't land outside.
        let ms = (if up {
            scaled.ceil() + 1.0
        } else {
            scaled.floor() - 1.0
        }) as i64
            + 12 * 3_600_000;
        let (days, ms) = (ms.div_euclid(86_400_000), ms.rem_euclid(86_400_000));
        let (year, month, day) = date_from_days(days);
        format!(
            "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}.{:03}Z",
            ms / 3_600_000,
            ms / 60_000 % 60,
            ms / 1000 % 60,
            ms % 1000
        )
    }

    /// What a CZML file's epoch stands for on the tracks' clock.
    fn czml_zero_s(&self) -> f64 {
        if self.tracks.iter().any(|track| track.synced) {
            return 0.0;
        }
        self.tracks
            .iter()
            .filter_map(|track| track.time_s.first())
            .copied()
            .fold(f64::INFINITY, f64::min)
    }

    /// The ghost as a CZML document: a position for each track on [`CZML_EPOCH`], Earth-fixed.
    ///
    /// # Errors
    ///
    /// When the ghost holds what no file can draw, as JSON from elsewhere can.
    pub fn to_czml(&self) -> Result<String, GhostError> {
        self.check()?;
        let (lat, lon, height) = (
            self.pad.latitude_deg.unwrap_or(UNKNOWN_PAD.0),
            self.pad.longitude_deg.unwrap_or(UNKNOWN_PAD.1),
            self.pad.height_m.unwrap_or(UNKNOWN_PAD.2),
        );
        let frame = frame_at(lat, lon, height);
        // The turn from the pad's east, north and up into the Earth's axes, for an attitude.
        let to_earth = frame.as_ref().map_or(DQuat::IDENTITY, |frame| {
            DQuat::from_mat3(&frame.ecef_from_enu_rotation())
        });
        // Liftoff at the epoch, or with none the first moment: a date far from it would cross leap
        // seconds, which a date in the file counts and seconds from the epoch don't.
        let zero_s = self.czml_zero_s();
        let span =
            self.tracks
                .iter()
                .fold((f64::INFINITY, f64::NEG_INFINITY), |(start, end), track| {
                    (
                        start.min(track.time_s.first().copied().unwrap_or(0.0) - zero_s),
                        end.max(track.time_s.last().copied().unwrap_or(0.0) - zero_s),
                    )
                });
        let (start, end) = (
            Self::czml_time(span.0, false),
            Self::czml_time(span.1, true),
        );
        let mut packets = vec![json!({
            "id": "document",
            "name": "FusionSpace HPR ghost",
            "version": "1.0",
            "clock": {
                "interval": format!("{start}/{end}"),
                "currentTime": start,
                "multiplier": 1,
            },
        })];
        for (index, track) in self.tracks.iter().enumerate() {
            let mut cartesian = Vec::with_capacity(track.time_s.len() * 4);
            for [time, east, north, up] in drawn(track) {
                let at = frame.as_ref().map_or(DVec3::ZERO, |frame: &LaunchFrame| {
                    frame.ecef_from_enu(DVec3::new(east, north, up))
                });
                cartesian.extend([time - zero_s, at.x, at.y, at.z]);
            }
            let color = color_of(index, track);
            let line = if track.simulated.is_some() {
                json!({"polylineDash": {"color": {"rgba": color}, "dashLength": DASH_PX}})
            } else {
                json!({"solidColor": {"color": {"rgba": color}}})
            };
            let mut packet = json!({
                "id": format!("track-{}", index + 1),
                "name": track.name,
                "description": escaped(&assumed(self, track)),
                "properties": {"simulated": track.simulated.is_some()},
                "availability": format!(
                    "{}/{}",
                    Self::czml_time(track.time_s[0] - zero_s, false),
                    Self::czml_time(track.time_s[track.time_s.len() - 1] - zero_s, true),
                ),
                "point": {"pixelSize": 8, "color": {"rgba": color}},
                "path": {"width": 2, "material": line},
                "position": {
                    "epoch": CZML_EPOCH,
                    "referenceFrame": "FIXED",
                    "interpolationAlgorithm": "LINEAR",
                    "interpolationDegree": 1,
                    // The dates are rounded out past the first moment and the last. With no place
                    // there, a viewer that opens on the first date can't fly to the track.
                    "backwardExtrapolationType": "HOLD",
                    "forwardExtrapolationType": "HOLD",
                    "cartesian": cartesian,
                },
            });
            let attitudes = attitudes(track);
            if !attitudes.is_empty() {
                // CZML's orientation turns the entity's own axes into the Earth's, its scalar last.
                let turns: Vec<f64> = attitudes
                    .iter()
                    .flat_map(|(time, q)| {
                        let q = to_earth * *q;
                        [time - zero_s, q.x, q.y, q.z, q.w]
                    })
                    .collect();
                packet["orientation"] = json!({
                    "epoch": CZML_EPOCH,
                    "interpolationAlgorithm": "LINEAR",
                    "interpolationDegree": 1,
                    "backwardExtrapolationType": "HOLD",
                    "forwardExtrapolationType": "HOLD",
                    "unitQuaternion": turns,
                });
                // A cylinder's top is at its own +z, the nose's side: no width there makes it a dart.
                packet["cylinder"] = json!({
                    "length": DART_LENGTH_M,
                    "topRadius": 0.0,
                    "bottomRadius": DART_RADIUS_M,
                    "material": {"solidColor": {"color": {"rgba": color}}},
                });
            }
            packets.push(packet);
        }
        Ok(Value::Array(packets).to_string())
    }

    /// The ghost as one glTF 2.0 file, its buffer inside as base64: for each track, a line of its
    /// whole path and a small marker that moves along it. +x is east, +y up, −z north, in meters,
    /// as glTF's axes run. A track with an attitude has a dart for its marker, which the attitude
    /// turns; a simulated track's line is dashed.
    #[allow(
        clippy::cast_possible_truncation,
        reason = "glTF holds 32-bit floats: the module docs size the loss"
    )]
    ///
    /// # Errors
    ///
    /// As [`Ghost::to_czml`].
    pub fn to_gltf(&self) -> Result<String, GhostError> {
        self.check()?;
        let mut buffer = Bytes::default();
        let mut accessors = Vec::new();
        let mut meshes = Vec::new();
        let mut nodes = Vec::new();
        let mut samplers = Vec::new();
        let mut channels = Vec::new();
        let mut materials = Vec::new();
        let t0 = self
            .tracks
            .iter()
            .filter_map(|track| track.time_s.first())
            .copied()
            .fold(f64::INFINITY, f64::min);
        // The marker: an octahedron, the fewest faces that read as a point from any side.
        let marker_points = {
            let r = MARKER_RADIUS_M as f32;
            [
                [r, 0.0, 0.0],
                [-r, 0.0, 0.0],
                [0.0, r, 0.0],
                [0.0, -r, 0.0],
                [0.0, 0.0, r],
                [0.0, 0.0, -r],
            ]
        };
        let marker_position = buffer.vec3(&marker_points, &mut accessors);
        let marker_position = buffer.same_bytes_for_a_mesh(marker_position, &mut accessors);
        let marker_indices = buffer.indices(
            &[
                0, 2, 4, 2, 1, 4, 1, 3, 4, 3, 0, 4, 2, 0, 5, 1, 2, 5, 3, 1, 5, 0, 3, 5,
            ],
            &mut accessors,
        );
        // The dart, where a track has an attitude to turn it.
        let dart = self
            .tracks
            .iter()
            .any(|track| !attitudes(track).is_empty())
            .then(|| {
                let points = buffer.vec3(&dart_points(), &mut accessors);
                let points = buffer.same_bytes_for_a_mesh(points, &mut accessors);
                (points, buffer.indices(&DART_CORNERS, &mut accessors))
            });
        for (index, track) in self.tracks.iter().enumerate() {
            let mut times: Vec<f32> = Vec::with_capacity(track.time_s.len());
            let mut places: Vec<[f32; 3]> = Vec::with_capacity(track.time_s.len());
            for [time, east, north, up] in drawn(track) {
                // Rounding can make two moments one, which glTF refuses: the first stays.
                let time = (time - t0) as f32;
                if times.last().is_none_or(|last| time > *last) {
                    times.push(time);
                    places.push([east as f32, up as f32, -north as f32]);
                }
            }
            let input = buffer.scalars(&times, &mut accessors);
            let output = buffer.vec3(&places, &mut accessors);
            // An accessor and a view can't be both an animation's and a mesh's: two of each over
            // the same bytes.
            let line = buffer.same_bytes_for_a_mesh(output, &mut accessors);
            let mut primitive = json!({"attributes": {"POSITION": line}, "mode": GLTF_LINE_STRIP});
            if track.simulated.is_some() && times.len() > 1 {
                primitive["mode"] = json!(GLTF_LINES);
                primitive["indices"] = json!(buffer.long_indices(&dashes(&times), &mut accessors));
            }
            let turns = attitudes(track);
            let (marker_position, marker_indices) = match dart {
                Some(dart) if !turns.is_empty() => dart,
                _ => (marker_position, marker_indices),
            };
            let material = materials.len();
            primitive["material"] = json!(material);
            let color = color_of(index, track);
            materials.push(json!({
                "name": track.name,
                "pbrMetallicRoughness": {
                    "baseColorFactor": [linear(color[0]), linear(color[1]), linear(color[2]), 1.0],
                    // Left out, it is 1: a metal, which is near black with nothing to mirror.
                    "metallicFactor": 0.0,
                },
            }));
            meshes.push(json!({
                "name": format!("{} path", track.name),
                "primitives": [primitive],
            }));
            meshes.push(json!({
                "name": format!("{} marker", track.name),
                "primitives": [{
                    "attributes": {"POSITION": marker_position},
                    "indices": marker_indices,
                    "material": material,
                }],
            }));
            nodes.push(json!({
                "name": format!("{} path", track.name),
                "mesh": meshes.len() - 2,
                "extras": {
                    "description": assumed(self, track),
                    "simulated": track.simulated.is_some(),
                },
            }));
            let moving = nodes.len();
            nodes.push(json!({
                "name": format!("{} marker", track.name),
                "mesh": meshes.len() - 1,
                "translation": places[0],
                "extras": {"simulated": track.simulated.is_some()},
            }));
            channels.push(json!({
                "sampler": samplers.len(),
                "target": {"node": moving, "path": "translation"},
            }));
            samplers.push(json!({"input": input, "output": output, "interpolation": "LINEAR"}));
            if !turns.is_empty() {
                let mut times: Vec<f32> = Vec::with_capacity(turns.len());
                let mut quaternions: Vec<[f32; 4]> = Vec::with_capacity(turns.len());
                for (time, q) in turns {
                    // As the places: the first of two moments a float can't part stays.
                    let time = (time - t0) as f32;
                    if times.last().is_none_or(|last| time > *last) {
                        times.push(time);
                        // glTF's axes are the pad's turned about east: (x, y, z) is (x, z, −y)
                        // there, and so is a turn's axis, its scalar unchanged and last.
                        quaternions.push([q.x as f32, q.z as f32, -q.y as f32, q.w as f32]);
                    }
                }
                nodes[moving]["rotation"] = json!(quaternions[0]);
                let input = buffer.scalars(&times, &mut accessors);
                let output = buffer.vec4(&quaternions, &mut accessors);
                channels.push(json!({
                    "sampler": samplers.len(),
                    "target": {"node": moving, "path": "rotation"},
                }));
                samplers.push(json!({"input": input, "output": output, "interpolation": "LINEAR"}));
            }
        }
        let scene: Vec<usize> = (0..nodes.len()).collect();
        let base64 = base64::engine::general_purpose::STANDARD.encode(&buffer.bytes);
        Ok(json!({
            "asset": {"version": "2.0", "generator": "FusionSpace HPR"},
            "extras": {
                "first_moment_s": t0,
                "frame": "+x east, +y up, -z north, m, from the pad",
                "pad": self.pad,
            },
            "scene": 0,
            "scenes": [{"nodes": scene}],
            "nodes": nodes,
            "meshes": meshes,
            "materials": materials,
            "animations": [{"name": "flight", "channels": channels, "samplers": samplers}],
            "accessors": accessors,
            "bufferViews": buffer.views,
            "buffers": [{
                "byteLength": buffer.bytes.len(),
                "uri": format!("data:application/octet-stream;base64,{base64}"),
            }],
        })
        .to_string())
    }
}

/// The civil date `days` after 1 January 2000: year, month, day. The proleptic Gregorian calendar,
/// by Hinnant's `civil_from_days` (*chrono-Compatible Low-Level Date Algorithms*).
fn date_from_days(days: i64) -> (i64, i64, i64) {
    // Counted in eras of 400 years from 1 March 2000, the start of one.
    let z = days - 60;
    let era = z.div_euclid(146_097);
    let day_of_era = z.rem_euclid(146_097);
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted_month = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * shifted_month + 2) / 5 + 1;
    let month = if shifted_month < 10 {
        shifted_month + 3
    } else {
        shifted_month - 9
    };
    let year = 2000 + year_of_era + era * 400 + i64::from(month <= 2);
    (year, month, day)
}

/// Text as CZML's description holds it: a viewer shows that as HTML, and a file's name isn't.
fn escaped(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// The tracks' colors, red, green, blue and alpha, from 0 to 255: the first bright, the rest
/// paler, so that one log reads as the flight and the others as its ghosts.
const TRACK_COLORS: [[u8; 4]; 4] = [
    [255, 122, 26, 255],
    [120, 200, 255, 255],
    [190, 240, 150, 255],
    [255, 220, 120, 255],
];

/// A simulated track's: the design system's color for what is predicted, as it is on a dark
/// ground. No log's track takes it.
const SIMULATED_COLOR: [u8; 4] = [237, 137, 210, 255];

/// The color of the track at `index`.
fn color_of(index: usize, track: &Track) -> [u8; 4] {
    if track.simulated.is_some() {
        SIMULATED_COLOR
    } else {
        TRACK_COLORS[index % TRACK_COLORS.len()]
    }
}

/// A channel of a color as a screen takes it, 0 to 255, in linear light, 0 to 1: glTF asks for its
/// colors so, and CZML for the screen's. The sRGB curve (IEC 61966-2-1).
fn linear(channel: u8) -> f64 {
    let c = f64::from(channel) / 255.0;
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

/// The dart's corners in glTF's axes, its nose first, on +y, which is the rocket's own +z there;
/// then its square base. Its middle is where the track is.
#[allow(clippy::cast_possible_truncation, reason = "meters, exact in 32 bits")]
fn dart_points() -> [[f32; 3]; 5] {
    let (r, half) = (DART_RADIUS_M as f32, (DART_LENGTH_M / 2.0) as f32);
    [
        [0.0, half, 0.0],
        [r, -half, r],
        [r, -half, -r],
        [-r, -half, -r],
        [-r, -half, r],
    ]
}

/// The dart's triangles, each counterclockwise from outside: four sides and the base's two.
const DART_CORNERS: [u16; 18] = [0, 1, 2, 0, 2, 3, 0, 3, 4, 0, 4, 1, 1, 4, 3, 1, 3, 2];

/// The pairs of moments a dashed line joins: at least [`DASH_S`] of the flight drawn and then at
/// least as much left out, in turn, the first drawn. Moments further apart than that are drawn and
/// left out one by one, so the line is dashed whatever its step.
#[allow(
    clippy::cast_possible_truncation,
    reason = "a glTF index is 32 bits, and a flight's moments are far fewer"
)]
fn dashes(times: &[f32]) -> Vec<u32> {
    let mut pairs = Vec::new();
    let (mut drawn, mut since) = (true, times.first().copied().unwrap_or(0.0));
    for (i, end) in times.iter().enumerate().skip(1) {
        if drawn {
            pairs.extend([i as u32 - 1, i as u32]);
        }
        if f64::from(end - since) >= DASH_S {
            (drawn, since) = (!drawn, *end);
        }
    }
    pairs
}

/// glTF's numbers for how a primitive's vertices are joined: in pairs, and each to the next.
const GLTF_LINES: u32 = 1;
const GLTF_LINE_STRIP: u32 = 3;
/// glTF's numbers for what a view holds: a mesh's vertices, and its corners.
const ARRAY_BUFFER: u32 = 34962;
const ELEMENT_ARRAY_BUFFER: u32 = 34963;

/// glTF's binary buffer as it is built, and its views.
#[derive(Default)]
struct Bytes {
    bytes: Vec<u8>,
    views: Vec<Value>,
}

impl Bytes {
    /// A new accessor and view over the bytes of `accessor`, marked as a mesh's vertices.
    fn same_bytes_for_a_mesh(&mut self, accessor: usize, accessors: &mut Vec<Value>) -> usize {
        let mut copy = accessors[accessor].clone();
        let view = copy["bufferView"]
            .as_u64()
            .and_then(|view| usize::try_from(view).ok())
            .unwrap_or(0);
        let mut own = self.views[view].clone();
        own["target"] = json!(ARRAY_BUFFER);
        self.views.push(own);
        copy["bufferView"] = json!(self.views.len() - 1);
        accessors.push(copy);
        accessors.len() - 1
    }

    /// Starts a view at a multiple of 4, as every accessor here needs.
    fn view(&mut self, data: &[u8]) -> usize {
        while !self.bytes.len().is_multiple_of(4) {
            self.bytes.push(0);
        }
        self.views.push(json!({
            "buffer": 0,
            "byteOffset": self.bytes.len(),
            "byteLength": data.len(),
        }));
        self.bytes.extend_from_slice(data);
        self.views.len() - 1
    }

    /// One float a moment, with the bounds glTF requires of an animation's times.
    fn scalars(&mut self, values: &[f32], accessors: &mut Vec<Value>) -> usize {
        let data: Vec<u8> = values.iter().flat_map(|v| v.to_le_bytes()).collect();
        let view = self.view(&data);
        let (least, most) = values
            .iter()
            .fold((f32::INFINITY, f32::NEG_INFINITY), |(a, b), v| {
                (a.min(*v), b.max(*v))
            });
        accessors.push(json!({
            "bufferView": view,
            "componentType": 5126,
            "count": values.len(),
            "type": "SCALAR",
            "min": [least],
            "max": [most],
        }));
        accessors.len() - 1
    }

    /// Three floats a moment, with the bounds glTF requires of a position.
    fn vec3(&mut self, values: &[[f32; 3]], accessors: &mut Vec<Value>) -> usize {
        let data: Vec<u8> = values
            .iter()
            .flatten()
            .flat_map(|v| v.to_le_bytes())
            .collect();
        let view = self.view(&data);
        let bound = |pick: fn(f32, f32) -> f32, start: f32| -> [f32; 3] {
            values.iter().fold([start; 3], |held, v| {
                [
                    pick(held[0], v[0]),
                    pick(held[1], v[1]),
                    pick(held[2], v[2]),
                ]
            })
        };
        accessors.push(json!({
            "bufferView": view,
            "componentType": 5126,
            "count": values.len(),
            "type": "VEC3",
            "min": bound(f32::min, f32::INFINITY),
            "max": bound(f32::max, f32::NEG_INFINITY),
        }));
        accessors.len() - 1
    }

    /// Four floats a moment: a turn's, which glTF asks no bounds of.
    fn vec4(&mut self, values: &[[f32; 4]], accessors: &mut Vec<Value>) -> usize {
        let data: Vec<u8> = values
            .iter()
            .flatten()
            .flat_map(|v| v.to_le_bytes())
            .collect();
        let view = self.view(&data);
        accessors.push(json!({
            "bufferView": view,
            "componentType": 5126,
            "count": values.len(),
            "type": "VEC4",
        }));
        accessors.len() - 1
    }

    /// The moments a line's pairs join, past what 16 bits count.
    fn long_indices(&mut self, values: &[u32], accessors: &mut Vec<Value>) -> usize {
        let data: Vec<u8> = values.iter().flat_map(|v| v.to_le_bytes()).collect();
        let view = self.view(&data);
        self.views[view]["target"] = json!(ELEMENT_ARRAY_BUFFER);
        accessors.push(json!({
            "bufferView": view,
            "componentType": 5125,
            "count": values.len(),
            "type": "SCALAR",
        }));
        accessors.len() - 1
    }

    /// A triangle list's corners.
    fn indices(&mut self, values: &[u16], accessors: &mut Vec<Value>) -> usize {
        let data: Vec<u8> = values.iter().flat_map(|v| v.to_le_bytes()).collect();
        let view = self.view(&data);
        self.views[view]["target"] = json!(ELEMENT_ARRAY_BUFFER);
        accessors.push(json!({
            "bufferView": view,
            "componentType": 5123,
            "count": values.len(),
            "type": "SCALAR",
        }));
        accessors.len() - 1
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::import;

    /// A table as its own reader reads it, with a pad, a climb and a descent: liftoff at 10 s.
    fn climb() -> FlightLog {
        let mut text = String::from("Time (s),Barometric altitude AGL (m)\n");
        for row in 0..400 {
            let t = f64::from(row) * 0.1;
            let up = if t < 10.0 {
                0.0
            } else if t < 13.0 {
                0.5 * 60.0 * (t - 10.0).powi(2)
            } else {
                270.0 + 180.0 * (t - 13.0) - 4.9 * (t - 13.0).powi(2)
            };
            text.push_str(&format!("{t:.2},{:.2}\n", up.max(0.0)));
        }
        import::read_one(text.as_bytes(), None, None).unwrap()
    }

    /// A log holding nothing to draw.
    fn no_height() -> FlightLog {
        let mut log = climb();
        log.time_s.clear();
        log.altitude_m.clear();
        log.channels.clear();
        log
    }

    /// Adds a latitude and a longitude column, with their clock and any GNSS altitude.
    fn with_fixes(mut log: FlightLog, fixes: &[(f64, f64, f64)], height: Option<f64>) -> FlightLog {
        let time: Vec<f64> = fixes.iter().map(|f| f.0).collect();
        let mut add = |quantity, values: Vec<f64>| {
            log.channels.push(Channel {
                column: format!("{quantity:?}"),
                quantity,
                time_s: time.clone(),
                values,
            });
        };
        add(Quantity::Latitude, fixes.iter().map(|f| f.1).collect());
        add(Quantity::Longitude, fixes.iter().map(|f| f.2).collect());
        if let Some(height) = height {
            add(Quantity::GnssAltitude, vec![height; fixes.len()]);
        }
        log
    }

    fn built(log: &FlightLog, pad: Option<StatedPad>) -> Result<Ghost, GhostError> {
        let read = readings::read(log);
        build(
            &[Input {
                name: "a.csv",
                log,
                read: &read,
            }],
            pad,
        )
    }

    fn little_ghost(east: Option<f64>, up: Option<f64>) -> Ghost {
        Ghost {
            format: "hpr-ghost".to_owned(),
            version: 1,
            frame: String::new(),
            pad: Pad {
                latitude_deg: Some(0.0),
                longitude_deg: Some(0.0),
                height_m: Some(0.0),
                height_stated: true,
                from: PadFrom::Stated,
                first_fix_after_liftoff_s: None,
            },
            tracks: vec![Track {
                name: "a.csv".to_owned(),
                logger: "a".to_owned(),
                simulated: None,
                synced: true,
                liftoff_s: Some(0.0),
                liftoff_bound_s: Some(1.0),
                up_from: UpFrom::LogAltitude,
                time_s: vec![0.0, 1.0],
                east_m: vec![east, Some(1.0)],
                north_m: vec![Some(2.0), Some(2.0)],
                up_m: vec![up, Some(3.0)],
                attitude_wxyz: None,
                fixes: FixCounts::default(),
                widest_fix_gap_s: None,
                moments_left_out: 0,
                heights_too_fast: 0,
                heights_below_pad: 0,
            }],
        }
    }

    #[test]
    fn time_counts_from_liftoff_and_a_barometer_alone_is_a_vertical_line() {
        let log = climb();
        let ghost = built(&log, None).unwrap();
        let track = &ghost.tracks[0];
        let zero = track.liftoff_s.unwrap();
        assert!((9.0..11.0).contains(&zero), "{zero}");
        assert!(track.synced);
        let column = channel(&log, Quantity::AltitudeAboveGround).unwrap();
        assert_eq!(track.time_s[0], column.time_s[0] - zero);
        assert_eq!(track.up_from, UpFrom::LogAltitude);
        assert_eq!(ghost.pad.from, PadFrom::Unknown);
        assert!(track.east_m.iter().all(Option::is_none));
        assert!(track.north_m.iter().all(Option::is_none));
        // The height is the log's, not the smoother's.
        let i = column.values.iter().position(|h| *h > 1_000.0).unwrap();
        assert_eq!(track.up_m[i], Some(column.values[i]));
    }

    #[test]
    fn east_and_north_match_the_ellipsoids_radii_of_curvature() {
        // Small steps from a pad at latitude φ: north = M(φ)·Δφ and east = N(φ)·cos φ·Δλ, with M
        // the meridian radius and N the prime vertical's, a(1−e²)/(1−e²sin²φ)^{3/2} and
        // a/(1−e²sin²φ)^{1/2}; a route independent of the ECEF rotation under test. At 39.39°N:
        // M = 6,361,145.5 m and N = 6,386,751.8 m, from a = 6,378,137 and e² = 0.00669438.
        let (lat, lon, step) = (39.39_f64, -8.29, 1e-3);
        let fixes = [
            (5.0, lat, lon),
            (9.0, lat, lon),
            (20.0, lat + step, lon + step),
        ];
        let ghost = built(&with_fixes(climb(), &fixes, None), None).unwrap();
        assert_eq!(ghost.pad.from, PadFrom::FixesBeforeLiftoff);
        assert_eq!(ghost.pad.latitude_deg, Some(lat));
        let track = &ghost.tracks[0];
        let zero = track.liftoff_s.unwrap();
        let i = track
            .time_s
            .iter()
            .position(|t| (t + zero - 20.0).abs() < 1e-9)
            .unwrap();
        let (m, n) = (6_361_145.5_f64, 6_386_751.8_f64);
        let north = m * step.to_radians();
        let east = n * lat.to_radians().cos() * step.to_radians();
        assert!((track.north_m[i].unwrap() - north).abs() < 0.005, "{north}");
        assert!((track.east_m[i].unwrap() - east).abs() < 0.005, "{east}");
        // Past the last fix, nothing is claimed; halfway across a gap, the straight line.
        assert_eq!(*track.east_m.last().unwrap(), None);
        let j = track
            .time_s
            .iter()
            .position(|t| (t + zero - 14.5).abs() < 1e-9)
            .unwrap();
        assert!((track.north_m[j].unwrap() - north / 2.0).abs() < 0.005);
        assert_eq!(track.widest_fix_gap_s, Some(11.0));
    }

    #[test]
    fn the_pad_is_the_median_of_the_last_fixes_before_liftoff() {
        // A receiver settling: 10 fixes 0.01° off, then 20 at the pad, one of them 100 m off. The
        // first or a mean of all would miss; a fix after liftoff has no say.
        let (lat, lon) = (39.39, -8.29);
        let mut fixes: Vec<(f64, f64, f64)> = (0..10)
            .map(|k| (0.1 * f64::from(k), lat + 0.01, lon))
            .collect();
        fixes.extend((10..30).map(|k| (0.1 * f64::from(k), lat, lon)));
        fixes[20].1 = lat + 0.001;
        fixes.push((20.0, lat + 0.005, lon));
        let ghost = built(&with_fixes(climb(), &fixes, None), None).unwrap();
        assert_eq!(ghost.pad.from, PadFrom::FixesBeforeLiftoff);
        assert_eq!(ghost.pad.latitude_deg, Some(lat));
        assert_eq!(ghost.pad.longitude_deg, Some(lon));
    }

    /// The worked example on `docs/format/ghost-files.md`: four fixes either side of the 180°
    /// meridian, whose plain median is 0°, take 180°, written −180° (#1093). Fixes close together
    /// take the plain median, bit for bit, unless the meridian splits them or they lie near a pole.
    #[test]
    fn the_pages_meridian_example_takes_minus_180() {
        let taken = median_longitude(&[179.9, -179.9, 179.8, -179.8]);
        assert_eq!(taken.map(f64::to_bits), Some((-180.0f64).to_bits()));
        assert_eq!(median_longitude(&[10.25, 10.75, 10.5]), Some(10.5));
        assert_eq!(median_longitude(&[]), None);
    }

    /// A pad on the 180° meridian, its fixes either side of it: the track's middle and the pad's
    /// median longitude sit on the meridian, not near 0°, so no fix is counted out of reach
    /// (#1093). A first fix with its sign flipped doesn't move them. Invented places.
    #[test]
    fn a_track_across_the_180th_meridian_keeps_its_fixes_and_its_pad() {
        let lat = -16.5;
        let mut fixes: Vec<(f64, f64, f64)> = (0..30)
            .map(|k| {
                let lon = if k % 2 == 0 { 179.999_99 } else { -179.999_99 };
                (0.1 * f64::from(k), lat, lon)
            })
            .collect();
        // Two in flight, one either side: an even count, whose plain median is 0°.
        fixes.push((20.0, lat + 0.000_1, -179.999_9));
        fixes.push((21.0, lat + 0.000_2, 179.999_9));
        let ghost = built(&with_fixes(climb(), &fixes, None), None).unwrap();
        let counts = ghost.tracks[0].fixes;
        assert_eq!((counts.kept, counts.out_of_reach), (32, 0), "{counts:?}");
        assert_eq!(ghost.pad.from, PadFrom::FixesBeforeLiftoff);
        let pad = ghost.pad.longitude_deg.unwrap();
        assert!(180.0 - pad.abs() < 1e-4, "{pad}");
        assert!((-180.0..=180.0).contains(&pad), "{pad}");
        // A first fix with its sign flipped, on the far side of the world from a pad at 90°E, its
        // fixes either side of 90°E: the track's middle stays, and that fix alone is out of reach.
        // A median taken around the first fix would split the others a turn apart here.
        let mut fixes: Vec<(f64, f64, f64)> = (0..30)
            .map(|k| {
                let lon = if k % 2 == 1 { 89.999_99 } else { 90.000_01 };
                (0.1 * f64::from(k), lat, lon)
            })
            .collect();
        fixes[0].2 = -90.0;
        let ghost = built(&with_fixes(climb(), &fixes, None), None).unwrap();
        let counts = ghost.tracks[0].fixes;
        assert_eq!((counts.kept, counts.out_of_reach), (29, 1), "{counts:?}");
        let pad = ghost.pad.longitude_deg.unwrap();
        assert!((pad - 90.0).abs() < 1e-4, "{pad}");
    }

    #[test]
    fn a_first_fix_after_liftoff_says_how_late_it_was() {
        let ghost = built(&with_fixes(climb(), &[(20.0, 39.39, -8.29)], None), None).unwrap();
        assert_eq!(ghost.pad.from, PadFrom::FirstFix);
        let zero = ghost.tracks[0].liftoff_s.unwrap();
        assert_eq!(ghost.pad.first_fix_after_liftoff_s, Some(20.0 - zero));
    }

    #[test]
    fn each_bad_fix_is_left_out_and_counted_by_its_own_reason() {
        let (lat, lon) = (39.39, -8.29);
        let fixes = [
            (1.0, lat, lon),
            (2.0, 0.0, 0.0),      // a receiver's zero
            (3.0, 95.0, lon),     // no latitude
            (4.0, f64::NAN, lon), // an empty cell
            (5.0, lat, lon),
            (5.0, lat, lon),        // the clock stood still
            (4.5, lat, lon),        // and went back
            (6.0, lat, -lon),       // a flipped sign: out past the reach
            (7.0, lat + 0.09, lon), // 10 km in a second
            (8.0, lat, lon),
        ];
        let ghost = built(&with_fixes(climb(), &fixes, None), None).unwrap();
        let counts = ghost.tracks[0].fixes;
        assert_eq!(
            counts,
            FixCounts {
                given: 10,
                kept: 3,
                not_a_place: 3,
                not_measured: 0,
                clock_back: 2,
                out_of_reach: 1,
                too_fast: 1,
            }
        );
    }

    #[test]
    fn a_fast_track_inside_the_envelope_is_kept() {
        // 1,200 m/s, about Mach 3.5, north for 10 s: every fix stands (1° is about 110,950 m).
        let (lat, lon) = (39.39, -8.29);
        let fixes: Vec<(f64, f64, f64)> = (0..11)
            .map(|k| (f64::from(k), lat + f64::from(k) * 1_200.0 / 110_950.0, lon))
            .collect();
        let ghost = built(&with_fixes(climb(), &fixes, None), None).unwrap();
        assert_eq!(ghost.tracks[0].fixes.kept, 11);
    }

    #[test]
    fn a_height_no_flight_could_reach_is_left_out() {
        let mut log = climb();
        let column = log
            .channels
            .iter_mut()
            .find(|c| c.quantity == Quantity::AltitudeAboveGround)
            .unwrap();
        let n = column.values.len();
        column.values[n - 2] = 90_000.0;
        column.values[n - 1] = -90_000.0;
        let ghost = built(&log, None).unwrap();
        let track = &ghost.tracks[0];
        // The one too high by its speed; the one too low by the floor, which it meets first.
        assert_eq!(track.heights_too_fast, 1);
        assert_eq!(track.heights_below_pad, 1);
        assert_eq!(track.time_s.len(), n - 2);
        assert!(track.up_m.iter().flatten().all(|h| h.abs() < 90_000.0));
    }

    #[test]
    fn gnss_altitude_is_measured_from_the_pads() {
        let (lat, lon) = (39.39, -8.29);
        let fixes = [(0.0, lat, lon), (1.0, lat, lon)];
        let mut log = with_fixes(no_height(), &fixes, Some(1_400.0));
        log.channels.last_mut().unwrap().values = vec![1_400.0, 1_500.0];
        let ghost = built(&log, None).unwrap();
        let track = &ghost.tracks[0];
        assert_eq!(track.up_from, UpFrom::GnssAltitude);
        assert_eq!(ghost.pad.from, PadFrom::FirstFix);
        assert_eq!(ghost.pad.height_m, Some(1_400.0));
        assert_eq!(track.up_m, vec![Some(0.0), Some(100.0)]);
        assert!(!track.synced);
    }

    #[test]
    fn a_place_alone_has_no_height_and_nothing_is_refused() {
        let (lat, lon) = (39.39, -8.29);
        let ghost = built(
            &with_fixes(no_height(), &[(0.0, lat, lon), (1.0, lat, lon)], None),
            None,
        );
        assert_eq!(ghost.unwrap().tracks[0].up_from, UpFrom::Unknown);
    }

    #[test]
    fn a_log_with_nothing_to_draw_is_refused_by_name() {
        assert_eq!(
            built(&no_height(), None),
            Err(GhostError::NoTrack {
                name: "a.csv".to_owned()
            })
        );
    }

    #[test]
    fn a_log_with_no_liftoff_cant_join_others_on_a_timeline() {
        let good = climb();
        let bad = with_fixes(no_height(), &[(0.0, 39.39, -8.29)], None);
        let (read_good, read_bad) = (readings::read(&good), readings::read(&bad));
        let inputs = [
            Input {
                name: "good.csv",
                log: &good,
                read: &read_good,
            },
            Input {
                name: "bad.csv",
                log: &bad,
                read: &read_bad,
            },
        ];
        let Err(GhostError::NotOnTimeline { name, .. }) = build(&inputs, None) else {
            panic!("a log with no liftoff joined a timeline");
        };
        assert_eq!(name, "bad.csv");
        assert_eq!(build(&[], None), Err(GhostError::NoLogs));
    }

    #[test]
    fn a_stated_pad_wins_and_must_be_a_place() {
        let log = with_fixes(climb(), &[(5.0, 39.39, -8.29)], Some(1_000.0));
        let stated = StatedPad {
            latitude_deg: 39.4,
            longitude_deg: -8.3,
            height_m: None,
        };
        let ghost = built(&log, Some(stated)).unwrap();
        assert_eq!(ghost.pad.from, PadFrom::Stated);
        assert_eq!(ghost.pad.latitude_deg, Some(39.4));
        assert_eq!(ghost.pad.height_m, Some(1_000.0));
        let far = StatedPad {
            latitude_deg: 91.0,
            ..stated
        };
        assert!(matches!(
            built(&log, Some(far)),
            Err(GhostError::BadPad { what }) if what.contains("out of range")
        ));
        let huge = StatedPad {
            height_m: Some(1e300),
            ..stated
        };
        assert!(matches!(
            built(&log, Some(huge)),
            Err(GhostError::BadPad { what }) if what.contains("height")
        ));
        let nan = StatedPad {
            height_m: Some(f64::NAN),
            ..stated
        };
        assert!(matches!(
            built(&log, Some(nan)),
            Err(GhostError::BadPad { what }) if what.contains("height")
        ));
    }

    #[test]
    fn czml_is_earth_fixed_on_its_epoch_by_hand() {
        // At 0°N 0°E, up is +x, east +y and north +z, so (e, n, u) = (1, 2, 3) m is
        // (a + 3, 1, 2) in the Earth-fixed frame, with a = 6,378,137 m.
        let text = little_ghost(Some(1.0), Some(3.0)).to_czml().unwrap();
        let packets: Value = serde_json::from_str(&text).unwrap();
        assert_eq!(packets[0]["id"], "document");
        assert_eq!(packets[0]["version"], "1.0");
        assert_eq!(
            packets[0]["clock"]["interval"],
            "2000-01-01T11:59:59.999Z/2000-01-01T12:00:01.001Z"
        );
        let position = &packets[1]["position"];
        assert_eq!(position["epoch"], "2000-01-01T12:00:00Z");
        assert_eq!(position["referenceFrame"], "FIXED");
        assert_eq!(position["backwardExtrapolationType"], "HOLD");
        assert_eq!(position["forwardExtrapolationType"], "HOLD");
        let numbers = position["cartesian"].as_array().unwrap();
        assert_eq!(numbers.len(), 8);
        let at = |i: usize| numbers[i].as_f64().unwrap();
        assert_eq!(at(4), 1.0);
        assert!((at(5) - 6_378_140.0).abs() < 1e-6, "{}", at(5));
        assert!((at(6) - 1.0).abs() < 1e-6);
        assert!((at(7) - 2.0).abs() < 1e-6);
    }

    #[test]
    fn czml_dates_carry_over_midnight_and_back() {
        assert_eq!(Ghost::czml_time(0.0, false), "2000-01-01T11:59:59.999Z");
        assert_eq!(Ghost::czml_time(43_200.0, true), "2000-01-02T00:00:00.001Z");
        assert_eq!(
            Ghost::czml_time(-43_201.0, false),
            "1999-12-31T23:59:58.999Z"
        );
    }

    #[test]
    fn what_a_drawing_assumes_it_says() {
        let mut ghost = little_ghost(None, None);
        ghost.tracks[0].fixes.kept = 1;
        // Held at the nearest fix; an unknown height at 0.
        assert_eq!(drawn(&ghost.tracks[0])[0], [0.0, 1.0, 2.0, 0.0]);
        assert!(assumed(&ghost, &ghost.tracks[0]).contains("held at the nearest"));
        ghost.pad.from = PadFrom::Unknown;
        ghost.tracks[0].fixes.kept = 0;
        ghost.tracks[0].up_from = UpFrom::Unknown;
        let words = assumed(&ghost, &ghost.tracks[0]);
        assert!(words.contains("drawn at 0N 0E"), "{words}");
        assert!(words.contains("straight vertical line"), "{words}");
        assert!(words.contains("no height"), "{words}");
    }

    #[test]
    fn gltfs_bytes_are_what_the_spec_lays_out_by_hand() {
        let text = little_ghost(Some(1.0), Some(3.0)).to_gltf().unwrap();
        let gltf: Value = serde_json::from_str(&text).unwrap();
        assert_eq!(gltf["asset"]["version"], "2.0");
        let uri = gltf["buffers"][0]["uri"].as_str().unwrap();
        let body = uri
            .strip_prefix("data:application/octet-stream;base64,")
            .unwrap();
        let bytes = base64::engine::general_purpose::STANDARD
            .decode(body)
            .unwrap();
        assert_eq!(gltf["buffers"][0]["byteLength"], bytes.len());
        // The marker's first corner: x = 5 as a little-endian IEEE 754 single, 0x40A00000.
        assert_eq!(bytes[..4], [0x00, 0x00, 0xA0, 0x40]);
        // Its 6 corners take 72 bytes, 24 indices 48, so the track's times start at 120: 0 and 1
        // (0x3F800000); then its places, +x east, +y up, −z north: (1, 3, −2) twice.
        assert_eq!(bytes[120..128], [0, 0, 0, 0, 0x00, 0x00, 0x80, 0x3F]);
        let single = |value: f32| value.to_le_bytes();
        assert_eq!(bytes[128..132], single(1.0));
        assert_eq!(bytes[132..136], single(3.0));
        assert_eq!(bytes[136..140], single(-2.0));
        assert_eq!(single(-2.0), [0x00, 0x00, 0x00, 0xC0]);
        // Times start at the earliest moment, and the root says which that is.
        assert_eq!(gltf["extras"]["first_moment_s"], 0.0);
        let sampler = &gltf["animations"][0]["samplers"][0];
        assert_eq!(sampler["interpolation"], "LINEAR");
        assert_eq!(
            gltf["accessors"][sampler["input"].as_u64().unwrap() as usize]["min"][0],
            0.0
        );
        assert_eq!(
            gltf["accessors"][sampler["input"].as_u64().unwrap() as usize]["max"][0],
            1.0
        );
        // The path's line and the animation hold one set of bytes under two views.
        let line = gltf["meshes"][0]["primitives"][0]["attributes"]["POSITION"]
            .as_u64()
            .unwrap();
        let output = sampler["output"].as_u64().unwrap();
        assert_ne!(line, output);
        let view = |accessor: u64| {
            gltf["bufferViews"][gltf["accessors"][accessor as usize]["bufferView"]
                .as_u64()
                .unwrap() as usize]
                .clone()
        };
        assert_eq!(view(line)["byteOffset"], view(output)["byteOffset"]);
        assert_eq!(view(line)["target"], 34962);
        assert_eq!(view(output)["target"], Value::Null);
    }

    /// [`little_ghost`] with a second track, a simulated flight's: straight up at first, then over
    /// to the east, then under a parachute, where which way it points isn't known.
    fn little_simulated() -> Ghost {
        let mut ghost = little_ghost(Some(1.0), Some(3.0));
        let half = 0.5_f64.sqrt();
        ghost.tracks.push(Track {
            name: "a design (simulated)".to_owned(),
            logger: "HPR Sim".to_owned(),
            simulated: Some(SimulatedTrack {
                design: "a design".to_owned(),
                flown_in: "calm air".to_owned(),
                beside: "a.csv".to_owned(),
                clock_from: ClockFrom::Liftoff,
                // Written up, as 0.12, so that it holds.
                clock_bound_s: Some(0.112),
                assumed: vec!["One thing assumed.".to_owned()],
                cautions: vec!["One thing to mind.".to_owned()],
            }),
            liftoff_bound_s: Some(0.025),
            up_from: UpFrom::SimulatedHeight,
            time_s: vec![0.0, 1.0, 2.0],
            east_m: vec![Some(0.0), Some(10.0), Some(20.0)],
            north_m: vec![Some(0.0); 3],
            up_m: vec![Some(0.0), Some(50.0), Some(40.0)],
            // A quarter turn about north takes +z, the nose, to +x, east.
            attitude_wxyz: Some(vec![
                Some([1.0, 0.0, 0.0, 0.0]),
                Some([half, 0.0, half, 0.0]),
                None,
            ]),
            ..ghost.tracks[0].clone()
        });
        ghost
    }

    /// The numbers of a glTF accessor, read from the file's own bytes as the format lays them out.
    fn gltf_numbers(gltf: &Value, accessor: u64) -> Vec<f64> {
        let body = gltf["buffers"][0]["uri"]
            .as_str()
            .and_then(|uri| uri.strip_prefix("data:application/octet-stream;base64,"))
            .unwrap();
        let bytes = base64::engine::general_purpose::STANDARD
            .decode(body)
            .unwrap();
        let accessor = &gltf["accessors"][accessor as usize];
        let view = &gltf["bufferViews"][accessor["bufferView"].as_u64().unwrap() as usize];
        let start = view["byteOffset"].as_u64().unwrap() as usize;
        let parts = match accessor["type"].as_str().unwrap() {
            "SCALAR" => 1,
            "VEC3" => 3,
            "VEC4" => 4,
            other => panic!("{other}"),
        };
        let count = accessor["count"].as_u64().unwrap() as usize * parts;
        match accessor["componentType"].as_u64().unwrap() {
            5126 => bytes[start..start + 4 * count]
                .chunks(4)
                .map(|b| f64::from(f32::from_le_bytes(b.try_into().unwrap())))
                .collect(),
            5125 => bytes[start..start + 4 * count]
                .chunks(4)
                .map(|b| f64::from(u32::from_le_bytes(b.try_into().unwrap())))
                .collect(),
            5123 => bytes[start..start + 2 * count]
                .chunks(2)
                .map(|b| f64::from(u16::from_le_bytes(b.try_into().unwrap())))
                .collect(),
            other => panic!("{other}"),
        }
    }

    #[test]
    fn czml_turns_a_simulated_rocket_by_hand() {
        let czml: Value = serde_json::from_str(&little_simulated().to_czml().unwrap()).unwrap();
        let (log, simulated) = (&czml[1], &czml[2]);
        assert_eq!(log["properties"]["simulated"], false);
        assert_eq!(simulated["properties"]["simulated"], true);
        assert!(log["path"]["material"]["solidColor"].is_object());
        assert!(simulated["path"]["material"]["polylineDash"].is_object());
        // A log has no attitude, and no body to turn.
        assert!(log["orientation"].is_null() && log["cylinder"].is_null());
        assert_eq!(simulated["cylinder"]["topRadius"], 0.0);
        let orientation = &simulated["orientation"];
        assert_eq!(orientation["epoch"], CZML_EPOCH);
        assert_eq!(orientation["forwardExtrapolationType"], "HOLD");
        let turns: Vec<f64> = orientation["unitQuaternion"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_f64().unwrap())
            .collect();
        // Two known attitudes, each its time and then x, y, z, w.
        assert_eq!(turns.len(), 10);
        assert_eq!((turns[0], turns[5]), (0.0, 1.0));
        // At 0N 0E east is the Earth's +y, north its +z and up its +x. Upright, the body's x, y
        // and z are east, north and up: x to y, y to z and z to x, a third of a turn about
        // (1, 1, 1), so every part is a half.
        let near = |got: &[f64], want: [f64; 4]| {
            let dot: f64 = got.iter().zip(want).map(|(a, b)| a * b).sum();
            assert!((dot.abs() - 1.0).abs() < 1e-12, "{got:?}, not {want:?}");
        };
        near(&turns[1..5], [0.5, 0.5, 0.5, 0.5]);
        // Nose to the east, the body's x is down, y north and z east: the Earth's -x, +z and +y,
        // which is half a turn about the line halfway between +y and +z.
        let half = 0.5_f64.sqrt();
        near(&turns[6..10], [0.0, half, half, 0.0]);
    }

    #[test]
    fn gltf_turns_a_simulated_rocket_and_dashes_its_line_by_hand() {
        let gltf: Value = serde_json::from_str(&little_simulated().to_gltf().unwrap()).unwrap();
        let nodes = &gltf["nodes"];
        assert_eq!(nodes[0]["extras"]["simulated"], false);
        assert_eq!(nodes[1]["extras"]["simulated"], false);
        assert_eq!(nodes[2]["extras"]["simulated"], true);
        assert_eq!(nodes[3]["extras"]["simulated"], true);
        // The log's marker moves; the simulated one moves and turns.
        let channels = gltf["animations"][0]["channels"].as_array().unwrap();
        let paths: Vec<_> = channels
            .iter()
            .map(|c| (c["target"]["node"].as_u64(), c["target"]["path"].as_str()))
            .collect();
        assert_eq!(
            paths,
            [
                (Some(1), Some("translation")),
                (Some(3), Some("translation")),
                (Some(3), Some("rotation"))
            ]
        );
        let turning = &gltf["animations"][0]["samplers"][2];
        let input = gltf_numbers(&gltf, turning["input"].as_u64().unwrap());
        let output = gltf_numbers(&gltf, turning["output"].as_u64().unwrap());
        assert_eq!(input, [0.0, 1.0]);
        // Upright is glTF's own: the dart's nose is on +y, up. To the east, +y goes to +x: a
        // quarter turn about -z.
        let half = 0.5_f64.sqrt();
        let want = [0.0, 0.0, 0.0, 1.0, 0.0, 0.0, -half, half];
        assert!(
            output.iter().zip(want).all(|(a, b)| (a - b).abs() < 1e-7) && output.len() == 8,
            "{output:?}"
        );
        // Its mesh is the dart, its first corner the nose, 10 m along +y.
        let mesh = nodes[3]["mesh"].as_u64().unwrap() as usize;
        let corners = &gltf["meshes"][mesh]["primitives"][0]["attributes"]["POSITION"];
        let corners = gltf_numbers(&gltf, corners.as_u64().unwrap());
        assert_eq!(corners[..3], [0.0, 10.0, 0.0]);
        assert_eq!(corners.len(), 15);
        // The log's line joins each place to the next; the simulated one's, in pairs: its first
        // step is drawn and its second left out.
        let line = |i: usize| gltf["meshes"][i]["primitives"][0].clone();
        assert_eq!(line(0)["mode"], 3);
        assert_eq!(line(0)["indices"], Value::Null);
        assert_eq!(line(2)["mode"], 1);
        let pairs = gltf_numbers(&gltf, line(2)["indices"].as_u64().unwrap());
        assert_eq!(pairs, [0.0, 1.0]);
    }

    #[test]
    fn gltf_colors_are_in_linear_light_and_no_metal() {
        // By hand from the sRGB curve: its two ends, its straight foot and the middle gray.
        assert_eq!((linear(0), linear(255)), (0.0, 1.0));
        assert!((linear(10) - 0.003_035).abs() < 1e-6);
        assert!((linear(128) - 0.215_861).abs() < 1e-6);
        let gltf: Value = serde_json::from_str(&little_simulated().to_gltf().unwrap()).unwrap();
        for material in gltf["materials"].as_array().unwrap() {
            assert_eq!(material["pbrMetallicRoughness"]["metallicFactor"], 0.0);
        }
        // The prediction's (237, 137, 210).
        let color = &gltf["materials"][1]["pbrMetallicRoughness"]["baseColorFactor"];
        for (i, want) in [0.846_87, 0.250_16, 0.644_48].into_iter().enumerate() {
            let got = color[i].as_f64().unwrap();
            assert!((got - want).abs() < 1e-5, "{i}: {got}, not {want}");
        }
    }

    #[test]
    fn the_dart_is_closed_and_faces_out() {
        // Each edge once in each direction, so the faces close and turn one way; and each face's
        // normal points away from the middle.
        let points = dart_points();
        let mut edges = std::collections::BTreeSet::new();
        for face in DART_CORNERS.chunks(3) {
            for (from, to) in [(0, 1), (1, 2), (2, 0)] {
                assert!(
                    edges.insert((face[from], face[to])),
                    "an edge twice: {face:?}"
                );
            }
            let [a, b, c] = [face[0], face[1], face[2]].map(|i| {
                let [x, y, z] = points[usize::from(i)].map(f64::from);
                DVec3::new(x, y, z)
            });
            assert!(
                (b - a).cross(c - a).dot(a + b + c) > 0.0,
                "{face:?} faces in"
            );
        }
        assert!(edges.iter().all(|(from, to)| edges.contains(&(*to, *from))));
    }

    #[test]
    fn a_dashed_line_is_dashed_whatever_its_step() {
        // Every 0.125 s: two steps drawn, two left out, two drawn.
        let times: Vec<f32> = (0..7_u8).map(|i| f32::from(i) * 0.125).collect();
        assert_eq!(dashes(&times), [0, 1, 1, 2, 4, 5, 5, 6]);
        // Steps longer than a dash: every other one.
        assert_eq!(dashes(&[0.0, 1.0, 2.0, 3.0]), [0, 1, 2, 3]);
        assert_eq!(dashes(&[0.0]), [0_u32; 0]);
    }

    #[test]
    fn a_turn_goes_the_short_way() {
        // q and -q are one attitude, and a viewer goes from one to the next as they are written.
        let mut ghost = little_simulated();
        let half = 0.5_f64.sqrt();
        ghost.tracks[1].attitude_wxyz = Some(vec![
            Some([1.0, 0.0, 0.0, 0.0]),
            Some([-half, 0.0, -half, 0.0]),
            None,
        ]);
        let turns = attitudes(&ghost.tracks[1]);
        assert_eq!(turns.len(), 2);
        assert!(turns[0].1.dot(turns[1].1) > 0.0);
    }

    #[test]
    fn a_simulated_track_says_so_in_words() {
        let mut ghost = little_simulated();
        let words = assumed(&ghost, &ghost.tracks[1]);
        assert_eq!(
            words,
            "a design (simulated): a flight simulated by HPR Sim, not a measured one. It is a \
             design, flown in calm air. Seconds from liftoff, lined up with a.csv's within 0.12 s; east, \
             north and up from the pad. Its height is the height climbed. One thing assumed. One \
             thing to mind. It points as the rocket does until it comes down under a parachute or \
             streamer, or tumbling. How it hangs or turns after that isn't modeled: it is drawn \
             as it last pointed."
        );
        // A log's words are as they were: nothing of a simulation.
        assert!(!assumed(&ghost, &ghost.tracks[0]).contains("simulated"));
        ghost.pad.from = PadFrom::LaunchSite;
        let simulated = ghost.tracks[1].simulated.as_mut().unwrap();
        simulated.clock_from = ClockFrom::FirstMoment;
        simulated.clock_bound_s = None;
        ghost.tracks[1].up_from = UpFrom::SimulatedBarometer;
        ghost.tracks[1].attitude_wxyz = None;
        let words = assumed(&ghost, &ghost.tracks[1]);
        for said in [
            "Seconds on the clock of a.csv;",
            "what a barometer reads of it",
            "Which way it points isn't known.",
            "No log holds a place: the pad is the simulated flight's launch site.",
        ] {
            assert!(words.contains(said), "{said}: {words}");
        }
        assert!(!words.contains("Seconds from liftoff"), "{words}");
    }

    #[test]
    fn an_earlier_versions_json_still_reads_and_a_new_one_comes_back() {
        // The two fields a simulated track brought, taken out, as a file written before them.
        let ghost = little_simulated();
        let mut json = serde_json::to_value(&ghost).unwrap();
        assert_eq!(json["version"], 1);
        assert!(json["tracks"][0]["simulated"].is_null());
        assert_eq!(json["tracks"][1]["simulated"]["clock_from"], "liftoff");
        assert_eq!(json["tracks"][1]["up_from"], "simulated_height");
        assert_eq!(
            serde_json::from_value::<Ghost>(json.clone()).unwrap(),
            ghost
        );
        let track = json["tracks"][0].as_object_mut().unwrap();
        assert!(track.remove("simulated").is_some());
        assert!(track.remove("attitude_wxyz").is_some());
        let read: Ghost = serde_json::from_value(json).unwrap();
        assert_eq!(read, ghost);
    }

    #[test]
    fn an_attitude_from_elsewhere_that_is_none_is_refused() {
        for attitude in [
            vec![Some([1.0, 0.0, 0.0, 0.0])],
            vec![Some([1.0, 1.0, 0.0, 0.0]); 3],
            vec![Some([0.0; 4]); 3],
            vec![Some([f64::NAN, 0.0, 0.0, 0.0]); 3],
        ] {
            let mut ghost = little_simulated();
            ghost.tracks[1].attitude_wxyz = Some(attitude);
            assert!(ghost.to_czml().is_err());
            assert!(ghost.to_gltf().is_err());
        }
        // One with no known attitude at all is drawn as a point.
        let mut ghost = little_simulated();
        ghost.tracks[1].attitude_wxyz = Some(vec![None; 3]);
        let czml: Value = serde_json::from_str(&ghost.to_czml().unwrap()).unwrap();
        assert!(czml[2]["orientation"].is_null());
        let gltf: Value = serde_json::from_str(&ghost.to_gltf().unwrap()).unwrap();
        assert_eq!(
            gltf["animations"][0]["channels"].as_array().unwrap().len(),
            2
        );
    }

    #[test]
    fn two_moments_a_float_cant_part_become_one_in_gltf() {
        let mut ghost = little_ghost(Some(1.0), Some(3.0));
        ghost.tracks[0].time_s = vec![1_000.0, 1_000.000_01, 1_001.0];
        ghost.tracks[0].east_m = vec![Some(1.0), Some(2.0), Some(3.0)];
        ghost.tracks[0].north_m = vec![Some(0.0); 3];
        ghost.tracks[0].up_m = vec![Some(0.0); 3];
        let gltf: Value = serde_json::from_str(&ghost.to_gltf().unwrap()).unwrap();
        let input = gltf["animations"][0]["samplers"][0]["input"]
            .as_u64()
            .unwrap() as usize;
        // 1,000.00001 − 1,000 is kept as a time (the clock starts there) so all three stand ...
        assert_eq!(gltf["accessors"][input]["count"], 3);
        // ... but on a clock that starts 1,000 s earlier they can't be told apart.
        ghost.tracks[0].time_s = vec![0.0, 1_000.0, 1_000.000_01, 1_001.0];
        ghost.tracks[0].east_m = vec![Some(0.0), Some(1.0), Some(2.0), Some(3.0)];
        ghost.tracks[0].north_m = vec![Some(0.0); 4];
        ghost.tracks[0].up_m = vec![Some(0.0); 4];
        let gltf: Value = serde_json::from_str(&ghost.to_gltf().unwrap()).unwrap();
        assert_eq!(gltf["accessors"][input]["count"], 3);
    }

    /// A log from the rows of a table, as its own reader reads it.
    fn table(header: &str, rows: impl Iterator<Item = String>) -> FlightLog {
        let mut text = format!("{header}\n");
        for row in rows {
            text.push_str(&row);
            text.push('\n');
        }
        import::read_one(text.as_bytes(), None, None).unwrap()
    }

    /// A rising receiver: fixes each 0.5 s from `pad_m`, none moving sideways.
    fn receiver(heights: &[f64]) -> FlightLog {
        let mut log = no_height();
        let fixes: Vec<(f64, f64, f64)> = (0..heights.len())
            .map(|i| (i as f64 * 0.5, 40.0, -105.0))
            .collect();
        log = with_fixes(log, &fixes, Some(0.0));
        let height = log
            .channels
            .iter_mut()
            .find(|c| c.quantity == Quantity::GnssAltitude)
            .unwrap();
        height.values = heights.to_vec();
        log
    }

    #[test]
    fn a_moment_with_no_height_is_left_out_not_drawn_at_the_pad() {
        let mut heights: Vec<f64> = (0..40).map(|i| 1_400.0 + f64::from(i) * 20.0).collect();
        heights[20] = f64::NAN;
        heights[21] = 0.0;
        let ghost = built(&receiver(&heights), None).unwrap();
        let track = &ghost.tracks[0];
        assert_eq!(track.up_from, UpFrom::GnssAltitude);
        assert_eq!(track.moments_left_out, 2);
        assert_eq!(track.time_s.len(), 38);
        assert!(track.up_m.iter().all(Option::is_some));
        assert!(!track.time_s.contains(&10.0) && !track.time_s.contains(&10.5));
        assert!(assumed(&ghost, track).contains("2 of the log's rows are left out"));
    }

    #[test]
    fn a_height_far_under_the_pad_is_left_out_and_one_inside_the_floor_kept() {
        let mut heights = vec![1_400.0; 30];
        // Inside the floor, reached slowly; then a receiver's height near sea level, in reach of
        // the speed screen, which only the floor can catch.
        heights[10] = 1_400.0 - BELOW_PAD_M + 1.0;
        heights[20] = 1_400.0 - BELOW_PAD_M - 1.0;
        let ghost = built(&receiver(&heights), None).unwrap();
        let track = &ghost.tracks[0];
        assert_eq!(track.heights_below_pad, 1);
        assert_eq!(track.heights_too_fast, 0);
        assert_eq!(track.up_m[10], Some(1.0 - BELOW_PAD_M));
        assert_eq!(track.time_s.len(), 29);
        assert!(track.up_m.iter().flatten().all(|h| *h >= -BELOW_PAD_M));
    }

    #[test]
    fn a_column_of_another_zero_is_taken_less_its_own_pad() {
        for header in [
            "Time (s),Altitude (m)",
            "Time (s),Barometric altitude MSL (m)",
        ] {
            let log = table(
                header,
                (0..200).map(|i| {
                    let t = f64::from(i) * 0.1;
                    format!("{t:.1},{:.1}", 1_400.0 + (t - 10.0).max(0.0) * 100.0)
                }),
            );
            let ghost = built(&log, None).unwrap();
            let track = &ghost.tracks[0];
            assert_eq!(track.up_from, UpFrom::AltitudeLessPad, "{header}");
            assert_eq!(track.up_m[0], Some(0.0), "{header}");
            let top = track.up_m.iter().flatten().copied().fold(0.0, f64::max);
            assert!((top - 990.0).abs() < 1e-6, "{header}: {top}");
            assert!(
                assumed(&ghost, track).contains("its own reading"),
                "{header}"
            );
        }
    }

    /// An RRC3's heights count from its file's first row, usually in the climb, so its ghost is raised to
    /// stand on the pad the readings place below that: its top is where the apogee read is, not
    /// short of it.
    #[test]
    fn an_rrc3s_heights_are_raised_from_the_pad() {
        let mut log = climb();
        log.format = crate::log::LogFormat::Rrc3Csv;
        log.channels.clear();
        // The second before the rocket passes 91.44 m, at 20 Hz, then the rest, from that first row.
        let up = |t: f64| {
            if t < 3.0 {
                30.0 * t * t
            } else {
                270.0 + 180.0 * (t - 3.0) - 4.9 * (t - 3.0).powi(2)
            }
        };
        let first_s = 0.8;
        (log.time_s, log.altitude_m) = (0..760)
            .map(|row| f64::from(row) * 0.05)
            .map(|t| (t, up(first_s + t) - up(first_s)))
            .unzip();
        let read = readings::read(&log);
        let readings::Reading::Read(apogee) = &read.apogee else {
            panic!("{:?}", read.apogee);
        };
        let ghost = built(&log, None).unwrap();
        let top = |heights: &mut dyn Iterator<Item = f64>| heights.fold(f64::MIN, f64::max);
        let drawn_m = top(&mut ghost.tracks[0].up_m.iter().copied().flatten());
        let logged_m = top(&mut log.altitude_m.iter().copied());
        assert!(drawn_m - logged_m > 15.0, "{drawn_m} against {logged_m}");
        assert!((drawn_m - apogee.height_m).abs() < 1.0, "{drawn_m}");

        // One that opens in a surge of pressure places no pad, so nothing says how high it flew.
        for (row, height_m) in log.altitude_m.iter_mut().enumerate().skip(1) {
            *height_m += if row < 16 { -20.0 * row as f64 } else { 250.0 };
        }
        assert_eq!(readings::read(&log).pad_altitude_m, None);
        let ghost = built(&log, None).unwrap();
        let track = &ghost.tracks[0];
        assert_eq!(track.up_from, UpFrom::Unknown);
        assert!(!track.up_m.is_empty() && track.up_m.iter().all(Option::is_none));
    }

    #[test]
    fn a_height_above_ground_stays_as_the_log_wrote_it() {
        let ghost = built(&climb(), None).unwrap();
        assert_eq!(ghost.tracks[0].up_from, UpFrom::LogAltitude);
    }

    #[test]
    fn the_pads_height_never_comes_from_a_fix_in_flight() {
        // Liftoff at 10 s; fixes throughout, their heights only from 30 s.
        let fixes: Vec<(f64, f64, f64)> = (0..40).map(|i| (f64::from(i), 40.0, -105.0)).collect();
        let mut log = with_fixes(climb(), &fixes, Some(0.0));
        let height = log
            .channels
            .iter_mut()
            .find(|c| c.quantity == Quantity::GnssAltitude)
            .unwrap();
        height.values = (0..40)
            .map(|i| if i < 30 { f64::NAN } else { 3_000.0 })
            .collect();
        let ghost = built(&log, None).unwrap();
        assert_eq!(ghost.pad.from, PadFrom::FixesBeforeLiftoff);
        assert_eq!(ghost.pad.height_m, None);
        assert!(assumed(&ghost, &ghost.tracks[0]).contains("isn't known"));

        // A first fix after liftoff: its place stands for the pad, flagged; its height doesn't.
        let late: Vec<(f64, f64, f64)> = (0..10)
            .map(|i| (20.0 + f64::from(i), 40.0, -105.0))
            .collect();
        let ghost = built(&with_fixes(climb(), &late, Some(3_000.0)), None).unwrap();
        assert_eq!(ghost.pad.from, PadFrom::FirstFix);
        assert_eq!(ghost.pad.height_m, None);
    }

    #[test]
    fn a_stated_pad_height_doesnt_move_a_receivers_heights() {
        let heights: Vec<f64> = (0..40).map(|i| 1_400.0 + f64::from(i)).collect();
        let stated = StatedPad {
            latitude_deg: 40.0,
            longitude_deg: -105.0,
            height_m: Some(1_380.0),
        };
        let ghost = built(&receiver(&heights), Some(stated)).unwrap();
        assert_eq!(ghost.pad.height_m, Some(1_380.0));
        assert_eq!(ghost.tracks[0].up_m[0], Some(0.0));
        assert!(!assumed(&ghost, &ghost.tracks[0]).contains("receiver's"));

        // A stated place with no height takes the receiver's, and says so.
        let place = StatedPad {
            height_m: None,
            ..stated
        };
        let ghost = built(&receiver(&heights), Some(place)).unwrap();
        assert_eq!(ghost.pad.height_m, Some(1_400.0));
        assert!(assumed(&ghost, &ghost.tracks[0]).contains("local geoid"));
    }

    #[test]
    fn a_receivers_pad_height_says_what_it_stands_for() {
        let heights = vec![1_400.0; 30];
        let ghost = built(&receiver(&heights), None).unwrap();
        assert!(assumed(&ghost, &ghost.tracks[0]).contains("local geoid"));
    }

    #[test]
    fn one_bad_first_row_doesnt_shut_out_the_flight() {
        for bad in [30_000.0, 90_000.0, -40_000.0] {
            let log = table(
                "Time (s),Barometric altitude AGL (m)",
                std::iter::once(format!("-0.1,{bad}")).chain((0..400).map(|i| {
                    let t = f64::from(i) * 0.1;
                    format!("{t:.1},{:.1}", (t - 10.0).max(0.0) * 50.0)
                })),
            );
            let track = built(&log, None).unwrap().tracks.remove(0);
            assert_eq!(track.heights_too_fast + track.heights_below_pad, 1, "{bad}");
            assert_eq!(track.time_s.len(), 400, "{bad}");
            assert!(track.up_m.iter().flatten().all(|h| *h < 1_600.0), "{bad}");
        }
    }

    #[test]
    fn one_bad_first_fix_doesnt_shut_out_the_track() {
        let mut fixes = vec![(-0.1, 40.5, -105.0)];
        fixes.extend((0..30).map(|i| (f64::from(i) * 0.1, 40.0, -105.0)));
        let track = built(&with_fixes(no_height(), &fixes, Some(1_400.0)), None)
            .unwrap()
            .tracks
            .remove(0);
        assert_eq!(track.fixes.too_fast, 1);
        assert_eq!(track.fixes.kept, 30);
    }

    #[test]
    fn the_opening_finds_a_good_first_row_and_a_quick_start_stays() {
        // A log starting on the climb at Mach 3: every row is reachable from the middle.
        let samples: Vec<(f64, f64)> = (0..20)
            .map(|i| (f64::from(i) * 0.1, f64::from(i) * 100.0))
            .collect();
        assert_eq!(opening_outliers(&samples, HEIGHT_SCATTER_M), 0);
        assert_eq!(opening_outliers(&[], HEIGHT_SCATTER_M), 0);
        let mut two_bad = samples.clone();
        two_bad[0].1 = 50_000.0;
        two_bad[1].1 = -50_000.0;
        assert_eq!(opening_outliers(&two_bad, HEIGHT_SCATTER_M), 2);
    }

    #[test]
    fn dates_are_the_calendars() {
        // Worked by the calendar: 2000 is a leap year, and 2100 isn't.
        for (days, date) in [
            (0, (2000, 1, 1)),
            (30, (2000, 1, 31)),
            (31, (2000, 2, 1)),
            (59, (2000, 2, 29)),
            (60, (2000, 3, 1)),
            (365, (2000, 12, 31)),
            (366, (2001, 1, 1)),
            (-1, (1999, 12, 31)),
            (-31, (1999, 12, 1)),
            (-32, (1999, 11, 30)),
            (36_583, (2100, 2, 28)),
            (36_584, (2100, 3, 1)),
        ] {
            assert_eq!(date_from_days(days), date, "{days}");
        }
        assert_eq!(
            Ghost::czml_time(3e6 + 0.0015, false),
            "2000-02-05T05:20:00.000Z"
        );
    }

    #[test]
    fn a_garbage_clock_is_left_out_and_writes_nothing_wrong() {
        for last in ["1.1e7", "1e17", "1e19", "1e39", "1e300"] {
            let log = table(
                "Time (s),Barometric altitude AGL (m)",
                (0..400)
                    .map(|i| {
                        let t = f64::from(i) * 0.1;
                        format!("{t:.1},{:.1}", (t - 10.0).max(0.0) * 50.0)
                    })
                    .chain(std::iter::once(format!("{last},0"))),
            );
            let ghost = built(&log, None).unwrap();
            assert_eq!(ghost.tracks[0].time_s.len(), 400, "{last}");
            assert_eq!(ghost.tracks[0].moments_left_out, 1, "{last}");
            let czml: Value = serde_json::from_str(&ghost.to_czml().unwrap()).unwrap();
            assert!(
                czml[0]["clock"]["interval"]
                    .as_str()
                    .unwrap()
                    .contains("2000-01-01")
            );
            let gltf: Value = serde_json::from_str(&ghost.to_gltf().unwrap()).unwrap();
            assert!(
                gltf["accessors"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .all(|a| { !a.to_string().contains("null") }),
                "{last}"
            );
        }
    }

    #[test]
    fn a_unix_clock_starts_czml_at_its_first_moment() {
        let heights: Vec<f64> = (0..30).map(|i| 1_400.0 + f64::from(i)).collect();
        let mut log = receiver(&heights);
        for channel in &mut log.channels {
            for time in &mut channel.time_s {
                *time += 1.7e9;
            }
        }
        let ghost = built(&log, None).unwrap();
        assert!(ghost.tracks[0].time_s[0] > 1.6e9);
        let czml: Value = serde_json::from_str(&ghost.to_czml().unwrap()).unwrap();
        assert_eq!(
            czml[0]["clock"]["interval"],
            "2000-01-01T11:59:59.999Z/2000-01-01T12:00:14.501Z"
        );
        assert_eq!(czml[1]["position"]["cartesian"][0], 0.0);
    }

    #[test]
    fn a_name_is_text_in_czmls_description() {
        let mut ghost = little_ghost(Some(1.0), Some(1.0));
        ghost.tracks[0].name = "<img src=x>&.csv".to_owned();
        let czml: Value = serde_json::from_str(&ghost.to_czml().unwrap()).unwrap();
        assert!(
            czml[1]["description"]
                .as_str()
                .unwrap()
                .starts_with("&lt;img src=x&gt;&amp;.csv")
        );
    }

    #[test]
    fn a_ghost_from_elsewhere_is_refused_not_a_panic() {
        let refused = |edit: fn(&mut Ghost)| {
            let mut ghost = little_ghost(Some(1.0), Some(1.0));
            edit(&mut ghost);
            assert!(ghost.to_czml().is_err());
            assert!(ghost.to_gltf().is_err());
        };
        refused(|g| g.tracks.clear());
        refused(|g| g.tracks[0].time_s.clear());
        refused(|g| {
            g.tracks[0].east_m.pop();
        });
        refused(|g| {
            g.tracks[0].north_m.pop();
        });
        refused(|g| {
            g.tracks[0].up_m.pop();
        });
        refused(|g| g.tracks[0].time_s[1] = 0.0);
        refused(|g| g.tracks[0].time_s[1] = 1e300);
        refused(|g| g.tracks[0].time_s[1] = f64::NAN);
        refused(|g| g.tracks[0].east_m[0] = Some(f64::INFINITY));
        refused(|g| g.pad.latitude_deg = Some(200.0));
        let ok = little_ghost(Some(1.0), Some(1.0));
        assert!(ok.to_czml().is_ok() && ok.to_gltf().is_ok());
    }

    /// #1818: the cold-start sample's second of dead reckoning, a `GGA` of quality 6 and an
    /// `RMC` of status `V` repeating the last fix's position, gives the ghost no fix: the reader
    /// holds its position as a gap and marks it, and the counts take it as not measured, apart
    /// from the five empty rows before the first fix, which stay not a place.
    #[test]
    fn a_held_nmea_position_is_no_fix() {
        let log =
            crate::import::read(include_bytes!("../tests/samples/nmea-cold-start.txt")).unwrap();
        let latitude = channel(&log, Quantity::Latitude).unwrap();
        assert_eq!(latitude.column, "GPGGA latitude");
        let held_s = latitude.time_s[14];
        assert!(latitude.values[14].is_nan());
        let fixes = screened_fixes(&log);
        assert_eq!(fixes.counts.given, 16);
        // Its own count, apart from the five empty rows before the first fix.
        assert_eq!(fixes.counts.not_measured, 1, "{:?}", fixes.counts);
        assert_eq!(fixes.counts.not_a_place, 5, "{:?}", fixes.counts);
        assert_eq!(fixes.counts.kept, 7, "{:?}", fixes.counts);
        // Held at 9 s on the log's clock, after a kept fix at 8 s: kept had it been read.
        assert!((held_s - 9.0).abs() < 1e-9, "{held_s}");
        assert!(!fixes.time_s.contains(&held_s), "{:?}", fixes.time_s);
        assert!(fixes.time_s.contains(&8.0) && fixes.time_s.contains(&10.0));
        // The reader's mark is on that row alone.
        let marks = log
            .channels
            .iter()
            .find(|c| c.column == format!("GPGGA {}", crate::nmea::NOT_MEASURED))
            .unwrap();
        let marked: Vec<usize> = (0..marks.values.len())
            .filter(|&k| marks.values[k] == 1.0)
            .collect();
        assert_eq!(marked, [14]);
        // Through the ghost: its track's counts, its JSON and its text.
        let ghost = built(&log, None).unwrap();
        let track = &ghost.tracks[0];
        assert_eq!(track.fixes.not_measured, 1, "{:?}", track.fixes);
        assert_eq!(track.fixes.not_a_place, 5, "{:?}", track.fixes);
        let json = serde_json::to_value(track).unwrap();
        assert_eq!(json["fixes"]["not_measured"], 1);
        let words = assumed(&ghost, track);
        assert!(
            words.contains("1 of the log's positions are left out of the fixes"),
            "{words}"
        );
        // A log with no held position counts none, and says nothing of it.
        let plain = built(&climb(), None).unwrap();
        assert_eq!(plain.tracks[0].fixes.not_measured, 0);
        assert!(!assumed(&plain, &plain.tracks[0]).contains("not measured"));
    }

    /// #1817 on the samples whose first position isn't the rocket's: a Featherweight ground
    /// station's log, its station's columns first, and a GPX file of two segments; not on a
    /// tracker's own log with one position, nor on an NMEA log's `GGA` and `RMC` positions.
    #[test]
    fn a_log_with_another_position_first_warns_that_the_ghost_takes_the_first() {
        let read = |bytes: &[u8]| crate::import::read(bytes).unwrap();
        let station = read(include_bytes!(
            "../tests/samples/fwgps-ground-station-lora.csv"
        ));
        assert!(
            channel(&station, Quantity::Latitude)
                .unwrap()
                .column
                .starts_with("GS ")
        );
        assert_eq!(issues(&station), [GhostIssue::FirstPositionChannel]);
        let segments = read(include_bytes!("../tests/samples/gpx-1.0-tracker.gpx"));
        assert_eq!(issues(&segments), [GhostIssue::FirstPositionChannel]);
        let tracker = read(include_bytes!("../tests/samples/fwgps-tracker-newer.csv"));
        assert_eq!(tracker.channels_of(Quantity::Latitude).count(), 1);
        assert_eq!(issues(&tracker), []);
        let nmea = read(include_bytes!("../tests/samples/nmea-cold-start.txt"));
        assert!(nmea.channels_of(Quantity::Latitude).count() > 1);
        assert_eq!(issues(&nmea), []);
        assert_eq!(issues(&climb()), []);
        let message = GhostIssue::FirstPositionChannel.message();
        assert!(message.starts_with("issue #1817: "), "{message}");
        assert!(
            GhostIssue::FirstPositionChannel
                .url()
                .ends_with("/issues/1817")
        );
    }
}
