//! A simulated flight as one more track of a [ghost file][ghost], beside a real flight's logs
//! ([#1091][i1091], [ADR-480][adr-480]).
//!
//! **What it is for.** A ghost file lays a flight's logs out as paths on one clock in a frame at
//! the pad, for a viewer to replay ([`hpr_flightdata::ghost`]). [`build`] adds the path HPR Sim
//! flies for the same launch, so that a viewer shows the two side by side. The track is marked as
//! simulated in every format, and holds which way the rocket points.
//!
//! **The clock.** The same reader finds liftoff on the log and on the simulated flight written out
//! as a log, and the two are put together there ([`residuals::line_up`]). So a reader's lag is on
//! both sides. A log whose liftoff can't be read, such as a GPS tracker's, still gives a file, on
//! an assumption that the file states ([`ClockFrom`]): the two climbs pass one height together, the
//! log's first over [`CLIMB_M`] above the pad. The log's pad is where its height last stood still
//! before the climb, so a receiver that wandered while it settled isn't taken for a climb. A receiver
//! that loses its satellites in the boost can stand still in flight too. So each standstill gives a
//! climb of its own, and the one whose time to the top is nearest the simulated one's is taken. It
//! must come within a third of it.
//! Otherwise, and where the log holds no climb from a pad, the simulated flight launches at the
//! log's first moment.
//!
//! **The place.** The simulated flight starts at the pad. Its place at each moment is the spot on
//! the ground under it, laid out as a receiver's fix is ([`Simulated::path`]). Its height is what
//! the log's own height is set beside: what a barometer would read in the air it flew in for a
//! barometer's log, and the height climbed for a receiver's. Where no log holds a position, the pad
//! is the simulated flight's launch site if it has one, and the file says so.
//!
//! **How far to trust it.** Each simulated number is HPR Sim's model of the flight, and none is a
//! measurement. The two tracks differ by what the simulation got wrong, what the logger got wrong
//! and how well the clocks are lined up, and nothing here says which. The tests lay invented flights
//! beside logs made from them.
//!
//! [ghost]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/format/ghost-files.md
//! [i1091]: https://github.com/nrdptel/fusionspace-eridanus/issues/1091
//! [adr-480]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0480-a-simulated-track-in-a-ghost-file.md

use hpr_flightdata::ghost::{
    self, ClockFrom, FixCounts, Ghost, GhostError, Input, Pad, PadFrom, SimulatedTrack, StatedPad,
    Track, UpFrom,
};
use hpr_flightdata::log::{FlightLog, LogFormat, Quantity};
use hpr_flightdata::readings::{self, Reading, Source};
use thiserror::Error;

use crate::residuals::{self, HeightKind, PathPoint, ResidualsError, Simulated};

/// The height above the pad past which the two climbs are assumed to go up together where the log's
/// liftoff can't be read, m: clear of a receiver's scatter and of a barometer's noise on the pad, and
/// passed within a second or two of liftoff. A judgment, not a source's.
pub const CLIMB_M: f64 = 30.0;
/// The least rows of a log that say whether the rocket stands still, and the least time they span,
/// s.
const PAD_ROWS: usize = 4;
const PAD_LOOK_S: f64 = 3.0;
/// The fastest a height may change over them for the rocket to be standing still, m/s: past the
/// wander of a receiver's height, and far under any climb's. A judgment.
const PAD_SPEED_M_S: f64 = 3.0;
/// How far apart the log's climb from past [`CLIMB_M`] to its top and the simulated one may be, as a
/// share of the simulated one, for the two to be lined up by it. It bounds how wrong a crossing
/// read off the wrong rows can be. A judgment: a wrong drag or thrust moves that time by less.
const CLIMB_SHARE: f64 = 1.0 / 3.0;
/// How far a log's heights may stand off their zero just before the climb before the file says so,
/// m: past a barometer's wander and a receiver's scatter. A judgment.
const OFF_ZERO_M: f64 = 10.0;
/// How far from the pad a flight's launch site may lie before the file says so, m.
const FAR_M: f64 = 5_000.0;
/// How far above or below the pad it may lie before the file says so, m: past the geoid, within
/// about 110 m, that parts a receiver's height above sea level from one above the ellipsoid.
const FAR_UP_M: f64 = 150.0;
/// The least time between two of the track's moments, s. A simulated flight keeps a sample at each
/// event as well as on its even steps, and the two can be a rounding apart: on another clock they
/// would be one moment, which no file can hold twice. A straight line between the moments either
/// side of one left out misses it by nothing a viewer can show.
const LEAST_STEP_S: f64 = 1e-3;

/// A simulated flight to lay beside the logs, and what a file says of it.
#[derive(Debug, Clone, Copy)]
pub struct SimulatedFlight<'a> {
    /// What to call its track, such as the design's file; ` (simulated)` is added to it.
    pub name: &'a str,
    /// The design and the configuration flown, as a person knows them.
    pub design: &'a str,
    /// Where it was flown from, in what air and wind and off what rail, in words that follow "flown
    /// in".
    pub flown_in: &'a str,
    /// The flight.
    pub simulated: &'a Simulated,
    /// What the log's height stands for, for a log whose sensor is known from elsewhere; `None`
    /// goes by the log: the height climbed beside a receiver's, else a barometer's.
    pub height_read_as: Option<HeightKind>,
    /// Whether a person gave the launch site's height. `false` for one flown from sea level for want
    /// of it, which the file then says, and doesn't take for the pad's.
    pub height_given: bool,
}

/// Why a simulated flight can't be laid beside the logs.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum BesideError {
    /// The logs can't be laid out.
    #[error(transparent)]
    Ghost(#[from] GhostError),
    /// The simulated flight has no liftoff to line the clocks up by, or kept no samples.
    #[error(transparent)]
    Residuals(#[from] ResidualsError),
}

/// Lays `logs` out as [`ghost::build`] does, and `flight` as one more track, last: on their clock,
/// lined up with the first log, and from their pad.
///
/// # Errors
///
/// [`BesideError`] if the logs can't be laid out, or the simulated flight never lifts off.
pub fn build(
    logs: &[Input<'_>],
    pad: Option<StatedPad>,
    flight: &SimulatedFlight<'_>,
) -> Result<Ghost, BesideError> {
    let mut ghost = ghost::build(logs, pad)?;
    let (Some(log), Some(beside)) = (logs.first(), ghost.tracks.first()) else {
        return Err(GhostError::NoLogs.into());
    };
    let mut assumed = Vec::new();
    // What the file says of a height whose sensor nothing checks.
    let mut unstated_sensor = None;
    let kind = match (flight.height_read_as, beside.up_from) {
        (Some(kind), _) => kind,
        (None, UpFrom::LogAltitude | UpFrom::AltitudeLessPad) => {
            if let Some(source) = sensor_of(log.log, beside.up_from) {
                HeightKind::of(source)
            } else {
                unstated_sensor = Some(format!(
                    "Nothing checks what measured {}'s height: it is taken as a barometer's.",
                    beside.name
                ));
                HeightKind::Barometric
            }
        }
        (None, _) => HeightKind::Geometric,
    };
    let path = flight.simulated.path(kind);
    let launch_s = path.first().ok_or(ResidualsError::NoSamples)?.time_s;
    let clock = match &log.read.liftoff {
        Reading::Read(_) => Clock::by_liftoff(log, beside, flight.simulated, kind)?,
        Reading::Withheld(withheld) => {
            // `line_up` refuses a flight that never leaves the pad; here nothing else would.
            let top_m = path
                .iter()
                .map(|at| at.up_m)
                .fold(f64::NEG_INFINITY, f64::max);
            if top_m < CLIMB_M {
                return Err(ResidualsError::SimulationLiftoff(format!(
                    "it gets {top_m:.0} m above the pad at most"
                ))
                .into());
            }
            Clock::assumed(beside, &path, launch_s, &withheld.detail, &mut assumed)
        }
    };
    let points = on_the_clock(path, clock.zero_s);
    let site = flight.simulated.site();
    let site = StatedPad {
        latitude_deg: site.latitude_rad.to_degrees(),
        longitude_deg: site.longitude_rad.to_degrees(),
        height_m: Some(site.height_m),
    };
    let placed = ghost.tracks.iter().any(|track| track.fixes.kept > 0);
    if ghost.pad.from == PadFrom::Unknown && ghost::a_place(site.latitude_deg, site.longitude_deg) {
        // No log holds a place, so none moves with the pad.
        ghost.pad = Pad {
            latitude_deg: Some(site.latitude_deg),
            longitude_deg: Some(site.longitude_deg),
            height_m: site.height_m.filter(|_| flight.height_given),
            height_stated: false,
            from: PadFrom::LaunchSite,
            first_fix_after_liftoff_s: None,
        };
    }
    assumed.extend(of_the_place(logs, &ghost, placed, &site));
    if !flight.height_given {
        assumed.push(
            "No height was given for the field, so the simulated flight is launched from sea level. \
             From a high field its apogee then reads low, unless the pad's own pressure was given."
                .to_owned(),
        );
    }
    assumed.extend(unstated_sensor);
    ghost.tracks.push(Track {
        name: format!("{} (simulated)", flight.name),
        logger: "HPR Sim".to_owned(),
        simulated: Some(SimulatedTrack {
            design: flight.design.to_owned(),
            flown_in: flight.flown_in.to_owned(),
            beside: log.name.to_owned(),
            clock_from: clock.from,
            clock_bound_s: clock.bound_s,
            assumed,
            cautions: Vec::new(),
        }),
        synced: clock.from == ClockFrom::Liftoff,
        liftoff_s: clock.liftoff.map(|(at_s, _)| at_s),
        liftoff_bound_s: clock.liftoff.map(|(_, bound_s)| bound_s),
        up_from: match kind {
            HeightKind::Barometric => UpFrom::SimulatedBarometer,
            HeightKind::Geometric => UpFrom::SimulatedHeight,
        },
        time_s: points.iter().map(|(time_s, _)| *time_s).collect(),
        east_m: points.iter().map(|(_, at)| Some(at.east_m)).collect(),
        north_m: points.iter().map(|(_, at)| Some(at.north_m)).collect(),
        up_m: points.iter().map(|(_, at)| Some(at.up_m)).collect(),
        attitude_wxyz: points
            .iter()
            .any(|(_, at)| at.attitude_wxyz.is_some())
            .then(|| points.iter().map(|(_, at)| at.attitude_wxyz).collect()),
        fixes: FixCounts::default(),
        widest_fix_gap_s: None,
        moments_left_out: 0,
        heights_too_fast: 0,
        heights_below_pad: 0,
    });
    Ok(ghost)
}

/// `path` on the clock that is 0 at its moment `zero_s`, less each moment under [`LEAST_STEP_S`]
/// after the one before it.
fn on_the_clock(path: Vec<PathPoint>, zero_s: f64) -> Vec<(f64, PathPoint)> {
    let mut points: Vec<(f64, PathPoint)> = Vec::with_capacity(path.len());
    for point in path {
        let time_s = point.time_s - zero_s;
        if points
            .last()
            .is_none_or(|(last_s, _)| time_s - last_s >= LEAST_STEP_S)
        {
            points.push((time_s, point));
        }
    }
    points
}

/// What measured the height a log's track draws, taken `up_from`; `None` where the log doesn't say.
/// The readings may take another column than the one drawn: a table's `Altitude` is drawn before its
/// receiver's. In a file read by a mapping or a layout, a main height is whatever column a person
/// pointed at, and so is a channel, as a table's own header makes one a barometer's only by saying
/// `baro` ([`hpr_flightdata::generic`]).
fn sensor_of(log: &FlightLog, up_from: UpFrom) -> Option<Source> {
    let pointed_at = matches!(
        log.format,
        LogFormat::GenericTable | LogFormat::BinaryRecords | LogFormat::ConsoleCapture
    );
    let unstated = if !log.time_s.is_empty() {
        pointed_at
    } else if up_from == UpFrom::AltitudeLessPad
        && log.channels_of(Quantity::Altitude).next().is_some()
    {
        // A GPX track's height is its receiver's.
        log.format != LogFormat::Gpx
    } else {
        let drawn = if up_from == UpFrom::AltitudeLessPad {
            Quantity::AltitudeMsl
        } else {
            Quantity::AltitudeAboveGround
        };
        pointed_at
            && log
                .channels_of(drawn)
                .next()
                .is_none_or(|height| !height.column.to_lowercase().contains("baro"))
    };
    if unstated {
        None
    } else {
        readings::height_track_source(log)
    }
}

/// The first height a receiver gives, m, from the first of `logs`, laid out as `ghost`, that has one
/// from before any liftoff it shows; `None` where none does. It may be the pad's, or one in
/// flight: a receiver can be switched on in flight, and a logger can restart there and set its zero,
/// which reads as a liftoff.
///
/// It is for a person who was there to tell the pad's by. No flight is launched from it, nor from any
/// other height a log gives, unless a person says so. A launch from a height in flight would be in
/// air too thin and make the simulated apogee read high, and nothing would say so.
#[must_use]
pub fn receivers_first_height_m(logs: &[Input<'_>], ghost: &Ghost) -> Option<f64> {
    logs.iter().zip(&ghost.tracks).find_map(|(log, track)| {
        let (time_s, height_m) = *ghost::fix_heights(log.log).first()?;
        let in_flight = track.liftoff_s.is_some_and(|liftoff_s| time_s >= liftoff_s);
        (!in_flight).then_some(height_m)
    })
}

/// How the simulated flight's clock sits on the logs'.
struct Clock {
    from: ClockFrom,
    /// The moment of the simulated flight, s from its launch, that is 0 on the file's clock.
    zero_s: f64,
    /// How far the two clocks can be apart, s, where the log's liftoff was read.
    bound_s: Option<f64>,
    /// The simulated flight's own liftoff, s from its launch, as the log's reader finds it, and its
    /// bound.
    liftoff: Option<(f64, f64)>,
}

impl Clock {
    /// Lined up at the liftoff read on both, the simulated flight read as a sensor of `kind`.
    fn by_liftoff(
        log: &Input<'_>,
        beside: &Track,
        simulated: &Simulated,
        kind: HeightKind,
    ) -> Result<Self, ResidualsError> {
        let lined_up = residuals::line_up(log.log, log.read, simulated, Some(kind))?;
        // The two clocks' bound is the sum of the two liftoffs'.
        let own_bound_s = lined_up.clock.bound_s - beside.liftoff_bound_s.unwrap_or(0.0);
        Ok(Self {
            from: ClockFrom::Liftoff,
            zero_s: lined_up.simulated_liftoff_s,
            bound_s: Some(lined_up.clock.bound_s),
            liftoff: Some((lined_up.simulated_liftoff_s, own_bound_s)),
        })
    }

    /// Lined up by an assumption, which joins `assumed`: the log, laid out as `beside` on its own
    /// clock, has no liftoff to read, for `reason`. `path` is the simulated flight's, launched at
    /// `launch_s` on its own clock.
    fn assumed(
        beside: &Track,
        path: &[PathPoint],
        launch_s: f64,
        reason: &str,
        assumed: &mut Vec<String>,
    ) -> Self {
        let name = &beside.name;
        let reason = reason.trim_end_matches('.');
        let simulated: Vec<(f64, f64)> = path.iter().map(|p| (p.time_s, p.up_m)).collect();
        let top_s = top_of(&simulated).map_or(launch_s, |top| simulated[top].0);
        let within_s = (1.0 + CLIMB_SHARE) * (top_s - launch_s) + PAD_LOOK_S;
        let climbs = climbs_of(beside, within_s);
        let simulated_s = passes(&simulated, CLIMB_M).map_or(f64::NAN, |past_s| top_s - past_s);
        let off_s = |climb: &Climb| (climb.whole_s - simulated_s).abs();
        let climb = climbs.iter().min_by(|a, b| off_s(a).total_cmp(&off_s(b)));
        // The climb, and the moment the simulated one passes the height it is timed at.
        let together = climb.map(|climb| (climb, passes(&simulated, climb.above_pad_m)));
        let (from, zero_s) = match together {
            Some((climb, Some(crossed_s)))
                if (climb.to_top_s - (top_s - crossed_s)).abs()
                    <= CLIMB_SHARE * (top_s - crossed_s) =>
            {
                assumed.push(format!(
                    "{name} has no liftoff to read: {reason}. So the two climbs are assumed to \
                     pass {:.0} m above the pad together: the two clocks can be seconds apart.",
                    climb.above_pad_m
                ));
                if climb.pad_m.abs() > OFF_ZERO_M {
                    let over = climb.pad_m > 0.0;
                    assumed.push(format!(
                        "{name}'s climb is counted from where its heights stood still, {:.0} m {} \
                         their own zero. If that was on the pad, its whole track is {} by as much \
                         beside the simulated one. A receiver can hold a height in flight as well.",
                        climb.pad_m.abs(),
                        if over { "over" } else { "under" },
                        if over { "high" } else { "low" },
                    ));
                }
                (ClockFrom::Climb, crossed_s - climb.crossed_s)
            }
            unlike => {
                let why = match unlike {
                    Some((climb, Some(crossed_s))) => format!(
                        "Its climb isn't like the simulated one: from {:.0} m above the pad to its \
                         top it takes {:.1} s, and the simulated one {:.1} s",
                        climb.above_pad_m,
                        climb.to_top_s,
                        top_s - crossed_s
                    ),
                    Some((climb, None)) => format!(
                        "Its climb starts {:.0} m above the pad, which the simulated flight never \
                         reaches",
                        climb.above_pad_m
                    ),
                    None => "It holds no climb from a pad to go by".to_owned(),
                };
                assumed.push(format!(
                    "{name} has no liftoff to read: {reason}. {why}. So the simulated flight is \
                     assumed to launch at the log's first moment: the two clocks can be far apart."
                ));
                let log_s = beside.time_s.first().copied().unwrap_or(0.0);
                (ClockFrom::FirstMoment, launch_s - log_s)
            }
        };
        Self {
            from,
            zero_s,
            bound_s: None,
            liftoff: None,
        }
    }
}

/// A log's climb from a pad, as its own track shows it.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Climb {
    /// The height of the pad over the track's own zero, m.
    pad_m: f64,
    /// The height above the pad that the climb is timed at, m: the track's first over [`CLIMB_M`] on
    /// the way to its top. It is one the log measured, and not one between two rows, which a gap can
    /// hold far apart.
    above_pad_m: f64,
    /// When it is there, on the log's clock, s.
    crossed_s: f64,
    /// How long it goes on climbing from there, to the track's top, s.
    to_top_s: f64,
    /// How long it climbs from [`CLIMB_M`] itself, by a straight line between the rows either side, s.
    whole_s: f64,
}

/// The rows of `track` that hold a height, a time and the height each.
fn heights(track: &Track) -> Vec<(f64, f64)> {
    track
        .time_s
        .iter()
        .zip(&track.up_m)
        .filter_map(|(time, up)| Some((*time, (*up)?)))
        .collect()
}

/// The climbs of a log's track to its top, one from each place it stood still before it
/// ([`rests_before`]), the latest first. The first rows aren't asked: a receiver's height can settle by
/// tens of meters on the pad, minutes before the launch. A track that starts in flight has a pad only
/// where its height counts from its logger's zero. Empty where there is no pad to go by, or no climb
/// of [`CLIMB_M`].
fn climbs_of(track: &Track, within_s: f64) -> Vec<Climb> {
    let mut rows = heights(track);
    let Some(top) = top_of(&rows) else {
        return Vec::new();
    };
    rows.truncate(top + 1);
    let mut rests = rests_before(&rows, within_s);
    if rests.is_empty() && track.up_from == UpFrom::LogAltitude {
        rests.push((0.0, 0));
    }
    rests
        .into_iter()
        .filter_map(|(pad_m, from)| climb_from(&rows[from..], pad_m))
        .collect()
}

/// The climb of `rows`, a time and a height each that end at the top, from a pad at `pad_m`; `None`
/// where they climb less than [`CLIMB_M`].
fn climb_from(rows: &[(f64, f64)], pad_m: f64) -> Option<Climb> {
    let (first, top) = (rows.first()?, rows.last()?);
    if top.1 - first.1 < CLIMB_M {
        return None;
    }
    let past_m = pad_m + CLIMB_M;
    let past = rows
        .iter()
        .rposition(|row| row.1 < past_m)
        .map_or(0, |below| below + 1);
    let (crossed_s, crossed_m) = *rows.get(past)?;
    Some(Climb {
        pad_m,
        above_pad_m: crossed_m - pad_m,
        crossed_s,
        to_top_s: top.0 - crossed_s,
        whole_s: top.0 - passes(rows, past_m)?,
    })
}

/// The row of the highest of `rows`, the first of equals.
fn top_of(rows: &[(f64, f64)]) -> Option<usize> {
    (0..rows.len()).max_by(|&a, &b| rows[a].1.total_cmp(&rows[b].1).then(b.cmp(&a)))
}

/// The middle height of `rows`, a time and a height each: the upper one of an even number.
fn middle(rows: &[(f64, f64)]) -> Option<f64> {
    let mut heights: Vec<f64> = rows.iter().map(|row| row.1).collect();
    heights.sort_by(f64::total_cmp);
    heights.get(heights.len() / 2).copied()
}

/// Whether the rocket stands still over `look`, a time and a height each: [`PAD_ROWS`] of them or
/// more over [`PAD_LOOK_S`] or more, the middle heights of the two halves less than
/// [`PAD_SPEED_M_S`] apart.
fn is_still(look: &[(f64, f64)]) -> bool {
    let (before, after) = look.split_at(look.len() / 2);
    let (Some(first), Some(second), Some(last)) = (before.first(), after.first(), look.last())
    else {
        return false;
    };
    let (Some(from_m), Some(to_m)) = (middle(before), middle(after)) else {
        return false;
    };
    look.len() >= PAD_ROWS
        && last.0 - first.0 >= PAD_LOOK_S
        && (to_m - from_m).abs() < PAD_SPEED_M_S * (second.0 - first.0)
}

/// Where the rocket stood still in `rows`, a time and a height each that end at its top: the middle
/// height of [`PAD_LOOK_S`] there and the first row of it, the latest first. Of looks one after the
/// other that are all still, the last alone counts. One with less than [`CLIMB_M`] over it is the top's
/// own, where a slow receiver's noise can hide the turn. It goes back as far as the first found, and to
/// `within_s` before the top for others.
fn rests_before(rows: &[(f64, f64)], within_s: f64) -> Vec<(f64, usize)> {
    let mut rests = Vec::new();
    let Some(&(top_s, top_m)) = rows.last() else {
        return rests;
    };
    // The last row of each look, from the top back by an eighth of a look; the first moves back
    // with it.
    let mut last = rows.len() - 1;
    let mut first = last;
    let mut was_still = false;
    while rests.is_empty() || top_s - rows[last].0 <= within_s {
        first = first.min(last);
        while first > 0
            && (last - first + 1 < PAD_ROWS || rows[last].0 - rows[first].0 < PAD_LOOK_S)
        {
            first -= 1;
        }
        let look = &rows[first..=last];
        if look.len() < PAD_ROWS || rows[last].0 - rows[first].0 < PAD_LOOK_S {
            // Nothing earlier is long enough either.
            break;
        }
        let rest_m = middle(look).filter(|m| top_m - m >= CLIMB_M && is_still(look));
        if let (Some(rest_m), false) = (rest_m, was_still) {
            rests.push((rest_m, first));
        }
        was_still = rest_m.is_some();
        let Some(earlier) = last.checked_sub((look.len() / 8).max(1)) else {
            break;
        };
        last = earlier;
    }
    rests
}

/// When `rows`, a time and a height each, last climb through `level_m` before their top, by a
/// straight line between the rows either side; the first row's time where they start above it.
/// `None` where they never reach it.
fn passes(rows: &[(f64, f64)], level_m: f64) -> Option<f64> {
    let top = top_of(rows)?;
    if rows[top].1 < level_m {
        return None;
    }
    let Some(below) = rows[..top].iter().rposition(|row| row.1 < level_m) else {
        return rows.first().map(|row| row.0);
    };
    let (a, b) = (rows[below], rows[below + 1]);
    Some(a.0 + (b.0 - a.0) * (level_m - a.1) / (b.1 - a.1))
}

/// What was assumed of where the simulated flight starts, for want of a position in the logs:
/// `placed` says whether any holds one. `site` is where it was flown from, and `ghost` is `logs` as
/// laid out.
fn of_the_place(logs: &[Input<'_>], ghost: &Ghost, placed: bool, site: &StatedPad) -> Vec<String> {
    let pad = &ghost.pad;
    let mut assumed = Vec::new();
    if !placed {
        assumed.push(format!(
            "No log holds a position, so the simulated flight starts at {}, and nothing measured \
             says where over the ground the rocket went.",
            match pad.from {
                PadFrom::Stated => "the pad as stated",
                PadFrom::LaunchSite => "its own launch site, taken as the pad",
                _ => "a pad whose place isn't known, flown as if at latitude 0° and longitude 0°",
            }
        ));
    } else if pad.from == PadFrom::FirstFix {
        assumed.push(match pad.first_fix_after_liftoff_s {
            Some(late_s) => format!(
                "No log holds a fix before liftoff, so the simulated flight is assumed to start at \
                 the first fix, {late_s:.1} s after it: the pad is off by as far as the rocket had \
                 gone."
            ),
            None => "No liftoff says which fixes were on the pad, so the simulated flight is \
                     assumed to start at the first fix."
                .to_owned(),
        });
    }
    let apart_m = match (pad.latitude_deg, pad.longitude_deg) {
        (Some(latitude_deg), Some(longitude_deg)) => ghost::east_north_m(
            (latitude_deg, longitude_deg),
            (site.latitude_deg, site.longitude_deg),
        ),
        _ => None,
    }
    .map_or(0.0, |(east_m, north_m)| east_m.hypot(north_m));
    if apart_m > FAR_M {
        assumed.push(format!(
            "The simulated flight was flown from {:.3}°, {:.3}° (north and east), {:.0} km from \
             the pad, and is laid from the pad.",
            site.latitude_deg,
            site.longitude_deg,
            apart_m / 1000.0
        ));
    }
    if let Some(site_m) = site.height_m {
        let is_far = |height_m: f64| (height_m - site_m).abs() > FAR_UP_M;
        let flown_from = format!("The simulated flight was flown from a height of {site_m:.0} m");
        if pad.height_stated {
            if let Some(pad_m) = pad.height_m.filter(|pad_m| is_far(*pad_m)) {
                assumed.push(format!(
                    "{flown_from}, and the pad's is stated as {pad_m:.0} m. So the air it flew in may \
                     be another height's."
                ));
            }
        } else if let Some(read_m) =
            receivers_first_height_m(logs, ghost).filter(|read_m| is_far(*read_m))
        {
            assumed.push(format!(
                "{flown_from}. The receiver's first height is {read_m:.0} m. If the rocket stood on \
                 the pad there, the air it flew in may be another height's."
            ));
        }
    }
    assumed
}

#[cfg(test)]
mod tests {
    use hpr_atmos::Ussa76;
    use hpr_core::earth::Earth;
    use hpr_core::geodesy::Geodetic;
    use hpr_core::random::SeededRng;
    use hpr_core::{DQuat, DVec3};
    use hpr_flightdata::log::{Channel, Stated};
    use hpr_flightdata::readings::Readings;

    use super::*;
    use crate::synthetic::designs::DesignFiles;
    use crate::synthetic::truth::{self, SITE_LATITUDE_DEG, SITE_LONGITUDE_DEG, Truth};
    use crate::synthetic::{Draw, Set, draw};

    /// The invented loggers' noise, 1σ, m: a barometer's height, and a receiver's fix along each
    /// axis.
    const BARO_M: f64 = 0.4;
    const FIX_M: f64 = 1.5;
    /// How long each sat on the pad before launch, s: its clock's reading there.
    const PAD_S: f64 = 12.3;
    /// A row every so many seconds, and a fix in every so many rows.
    const ROW_S: f64 = 0.05;
    const FIX_EVERY: usize = 4;
    /// What a file says of the invented logger's height, which is a mapped table's.
    const NO_SENSOR: &str =
        "Nothing checks what measured invented.csv's height: it is taken as a barometer's.";

    /// An invented flight: what it drew, the flight as HPR Sim keeps it for a log, and its truth.
    struct Invented {
        draw: Draw,
        simulated: Simulated,
        truth: Truth,
    }

    fn invented(index: u64) -> Invented {
        let draw = draw(Set::A, index);
        let inputs = truth::inputs(&draw, &DesignFiles::committed()).unwrap();
        let simulation = inputs.simulation().unwrap();
        let mut track = residuals::Track::new();
        simulation.run(&mut track).unwrap();
        Invented {
            simulated: track.simulated(&inputs.environment).unwrap(),
            truth: truth::fly(&draw, &inputs, &simulation).unwrap(),
            draw,
        }
    }

    /// What an invented logger writes.
    #[derive(Clone, Copy, PartialEq)]
    enum Writes {
        /// A barometer's height above the pad, and a receiver's fixes.
        Both,
        /// The barometer's alone.
        Barometer,
        /// The receiver's alone, with its own altitude.
        Receiver,
        /// A barometer's height above sea level alone, so its zero is its own first rows'.
        AboveSea,
    }

    /// The log of `flight` from `from_s` after its launch, worked out from its truth and not from
    /// the simulated track under test: the standard atmosphere's altitude of the air's pressure, and
    /// each fix's latitude and longitude, both with noise.
    fn logged(flight: &Invented, writes: Writes, from_s: f64) -> FlightLog {
        let truth = &flight.truth;
        let mut rng = SeededRng::for_stream(1_091, &[flight.draw.index]);
        let standard = Ussa76::standard();
        let height = |t: f64| {
            standard
                .pressure_altitude_m(truth.pressure_pa(t).unwrap())
                .unwrap()
        };
        let pad_m = height(0.0);
        let site = Geodetic::from_degrees(
            SITE_LATITUDE_DEG,
            SITE_LONGITUDE_DEG,
            truth.site_elevation_m,
        )
        .unwrap();
        let earth = Earth::wgs84(site).unwrap();
        let (mut time_s, mut up_m, mut fixes) = (Vec::new(), Vec::new(), Vec::new());
        let end_s = truth.events.landing_s + 15.0;
        let rows = ((end_s - from_s) / ROW_S) as usize;
        for row in 0..rows {
            let t = from_s + row as f64 * ROW_S;
            time_s.push(t + PAD_S);
            up_m.push(height(t) - pad_m + BARO_M * rng.standard_normal());
            if row % FIX_EVERY == 0 {
                let at = DVec3::from_array(truth.at(t).unwrap().position_enu_m);
                let noise = DVec3::new(
                    rng.standard_normal(),
                    rng.standard_normal(),
                    rng.standard_normal(),
                );
                let fix = earth.frame().geodetic_from_enu(at + FIX_M * noise).unwrap();
                fixes.push((t + PAD_S, fix));
            }
        }
        let mut channels = Vec::new();
        if matches!(writes, Writes::Both | Writes::Receiver) {
            let mut add = |quantity, value: fn(&Geodetic) -> f64| {
                channels.push(Channel::new(
                    format!("{quantity:?}"),
                    quantity,
                    fixes.iter().map(|(t, _)| *t).collect(),
                    fixes.iter().map(|(_, fix)| value(fix)).collect(),
                ));
            };
            add(Quantity::Latitude, |fix| fix.latitude_rad.to_degrees());
            add(Quantity::Longitude, |fix| fix.longitude_rad.to_degrees());
            if writes == Writes::Receiver {
                add(Quantity::GnssAltitude, |fix| fix.height_m);
            }
        }
        if writes == Writes::AboveSea {
            let above_sea = up_m.iter().map(|up| up + 700.0).collect();
            channels.push(Channel::new(
                "above sea",
                Quantity::AltitudeMsl,
                time_s.clone(),
                above_sea,
            ));
        }
        if !matches!(writes, Writes::Both | Writes::Barometer) {
            time_s.clear();
            up_m.clear();
        }
        FlightLog {
            format: LogFormat::GenericTable,
            logger: "an invented logger".to_owned(),
            serial_number: None,
            firmware: None,
            flight_number: None,
            stated: Stated::default(),
            time_s,
            altitude_m: up_m,
            vertical_speed_m_s: None,
            temperature_k: None,
            battery_v: None,
            channels,
            events: Vec::new(),
            notes: Vec::new(),
        }
    }

    /// `flight` as a caller gives it, from a site whose height was given.
    fn flown_beside(flight: &Invented) -> SimulatedFlight<'_> {
        SimulatedFlight {
            name: "invented.ork",
            design: "Invented",
            flown_in: "invented air",
            simulated: &flight.simulated,
            height_read_as: None,
            height_given: true,
        }
    }

    /// `flight` laid beside `log`.
    fn laid(flight: &Invented, log: &FlightLog, pad: Option<StatedPad>) -> (Ghost, Readings) {
        let read = readings::read(log);
        let input = Input {
            name: "invented.csv",
            log,
            read: &read,
        };
        let ghost = build(&[input], pad, &flown_beside(flight)).unwrap();
        assert_eq!(ghost.tracks.len(), 2);
        // Each file can be drawn.
        ghost.to_czml().unwrap();
        ghost.to_gltf().unwrap();
        (ghost, read)
    }

    fn of(track: &Track) -> &SimulatedTrack {
        track.simulated.as_ref().unwrap()
    }

    /// `values` of `track` at `t` on the file's clock, by a straight line.
    fn at(track: &Track, values: &[Option<f64>], t: f64) -> Option<f64> {
        let after = track.time_s.partition_point(|&time| time < t);
        if after == 0 || after == track.time_s.len() {
            return None;
        }
        let (a, b) = (track.time_s[after - 1], track.time_s[after]);
        let (x, y) = (values[after - 1]?, values[after]?);
        Some(x + (y - x) * (t - a) / (b - a))
    }

    /// The mean and the standard deviation of `values`.
    fn mean_sd(values: &[f64]) -> (f64, f64) {
        let n = values.len() as f64;
        let mean = values.iter().sum::<f64>() / n;
        let square = values.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / n;
        (mean, square.sqrt())
    }

    /// #1091's test: on invented flights, each a log made from the flight's truth with a barometer's
    /// and a receiver's noise, the simulated track lies on its own log. The clocks agree within the
    /// bound the file states. With that known error taken out, what is left on each axis is the
    /// noise put in and no more; with it left in, no row is further off than the noise and the
    /// clock's bound at the rocket's speed allow.
    #[test]
    fn a_simulated_track_matches_its_own_log_within_the_loggers_noise() {
        for index in 0..4 {
            let flight = invented(index);
            let log = logged(&flight, Writes::Both, -PAD_S);
            let (ghost, read) = laid(&flight, &log, None);
            let (own, simulated) = (&ghost.tracks[0], &ghost.tracks[1]);
            assert_eq!(own.simulated, None);
            assert_eq!(own.attitude_wxyz, None);
            let marked = of(simulated);
            assert_eq!(marked.clock_from, ClockFrom::Liftoff);
            assert_eq!(marked.assumed, [NO_SENSOR]);
            assert!(own.synced && simulated.synced);
            assert_eq!(simulated.up_from, UpFrom::SimulatedBarometer);

            let bound_s = marked.clock_bound_s.unwrap();
            let sum_s = own.liftoff_bound_s.unwrap() + simulated.liftoff_bound_s.unwrap();
            assert!((bound_s - sum_s).abs() < 1e-9);
            // The ghost page gives it, rounded.
            assert_eq!(format!("{bound_s:.1}"), "1.8", "docs/format/ghost-files.md");
            // The launch is at PAD_S on the log's clock, and at 0 on the flight's.
            let launch_s = PAD_S - read.liftoff.value().unwrap().time_s;
            let clock_off_s = simulated.time_s[0] - launch_s;
            assert!(clock_off_s.abs() <= bound_s, "{clock_off_s} {bound_s}");
            // The bound is loose. The two liftoffs, read alike, are within a row of each other.
            assert!(clock_off_s.abs() < 1.01 * ROW_S, "{clock_off_s}");

            let (mut up, mut east, mut north) = (Vec::new(), Vec::new(), Vec::new());
            let end_s = simulated.time_s.last().unwrap() - 0.5;
            for (row, &t) in own.time_s.iter().enumerate() {
                if !(0.0..end_s).contains(&t) {
                    continue;
                }
                let flown = |values: &[Option<f64>], t: f64| at(simulated, values, t).unwrap();
                let true_s = t + clock_off_s;
                up.push(own.up_m[row].unwrap() - flown(&simulated.up_m, true_s));
                if row % FIX_EVERY == 0 {
                    east.push(own.east_m[row].unwrap() - flown(&simulated.east_m, true_s));
                    north.push(own.north_m[row].unwrap() - flown(&simulated.north_m, true_s));
                }
                // As the file has it: off by the noise, and by the clock at the speed there.
                let speed = (flown(&simulated.up_m, t + 0.05)
                    - flown(&simulated.up_m, (t - 0.05).max(simulated.time_s[1])))
                .abs()
                    / 0.1;
                let off = own.up_m[row].unwrap() - flown(&simulated.up_m, t);
                let allowed = 5.0 * BARO_M + 1.2 * speed * bound_s;
                assert!(off.abs() <= allowed, "{index}, {t} s: {off} of {allowed} m");
            }
            for (axis, values, noise_m, zero_m) in [
                // The height's zero is the truth's, so its mean is the noise's own: a twentieth of
                // it. The pad's place is the middle of 20 noisy fixes: 1.25/√20 of the noise.
                ("up", &up, BARO_M, BARO_M / 20.0),
                ("east", &east, FIX_M, 4.0 * 0.28 * FIX_M),
                ("north", &north, FIX_M, 4.0 * 0.28 * FIX_M),
            ] {
                let (mean, sd) = mean_sd(values);
                println!(
                    "{index} {axis}: {} rows, mean {mean:.3} m, sd {sd:.3} m of {noise_m} m; \
                     clock off {clock_off_s:.3} s of {bound_s:.3} s",
                    values.len()
                );
                assert!(values.len() > 200, "{index} {axis}");
                assert!((sd / noise_m - 1.0).abs() < 0.1, "{index} {axis}: {sd}");
                assert!(mean.abs() < zero_m, "{index} {axis}: {mean}");
            }
        }
    }

    /// The attitude is the rail's at launch and near the way the rocket goes in its climb, and
    /// isn't known once a parachute is out.
    #[test]
    fn the_attitude_is_the_rails_then_the_flights_and_none_under_a_parachute() {
        let flight = invented(1);
        let log = logged(&flight, Writes::Barometer, -PAD_S);
        let (ghost, _) = laid(&flight, &log, None);
        let track = &ghost.tracks[1];
        let attitudes = track.attitude_wxyz.as_ref().unwrap();
        let nose = |[w, x, y, z]: [f64; 4]| DQuat::from_xyzw(x, y, z, w) * DVec3::Z;
        let (tilt, heading) = (flight.draw.tilt_rad, flight.draw.azimuth_rad);
        let rail = DVec3::new(
            tilt.sin() * heading.sin(),
            tilt.sin() * heading.cos(),
            tilt.cos(),
        );
        assert!(nose(attitudes[0].unwrap()).distance(rail) < 1e-9);
        let row_at = |since_launch_s: f64| {
            let t = since_launch_s + track.time_s[0];
            track.time_s.partition_point(|&time| time < t)
        };
        let events = &flight.truth.events;
        let row = row_at(events.burnout_s + 1.0);
        let step = |values: &[Option<f64>]| values[row + 1].unwrap() - values[row].unwrap();
        let way =
            DVec3::new(step(&track.east_m), step(&track.north_m), step(&track.up_m)).normalize();
        let angle = nose(attitudes[row].unwrap()).angle_between(way);
        assert!(angle < 0.1, "{angle} rad");
        assert!(way.angle_between(rail) > 1e-3, "it turned off the rail");
        // The simulator's drogue opens a moment after its charge.
        let opened = events
            .deployments
            .iter()
            .map(|(_, at)| *at)
            .fold(f64::INFINITY, f64::min);
        assert!(attitudes[row_at(opened - 0.1)].is_some());
        assert!(
            attitudes[row_at(opened + 0.1)..]
                .iter()
                .all(Option::is_none)
        );
    }

    /// A receiver's log has no liftoff to read. The file says so, puts the two climbs together at
    /// one height, and states no bound; here that is a fraction of a second off.
    #[test]
    fn a_log_with_no_liftoff_says_what_was_assumed_of_the_clock() {
        let flight = invented(2);
        let log = logged(&flight, Writes::Receiver, -PAD_S);
        let (ghost, read) = laid(&flight, &log, None);
        assert!(read.liftoff.value().is_none());
        let (own, simulated) = (&ghost.tracks[0], &ghost.tracks[1]);
        assert!(!own.synced && !simulated.synced);
        assert_eq!(simulated.up_from, UpFrom::SimulatedHeight);
        assert_eq!(
            (simulated.liftoff_s, simulated.liftoff_bound_s),
            (None, None)
        );
        let marked = of(simulated);
        assert_eq!(marked.clock_from, ClockFrom::Climb);
        assert_eq!(marked.clock_bound_s, None);
        let [clock, place] = &marked.assumed[..] else {
            panic!("{:?}", marked.assumed);
        };
        assert!(
            clock.starts_with("invented.csv has no liftoff to read: "),
            "{clock}"
        );
        // The first of its fixes past 30 m, a fifth of a second or less after it.
        let passed_m: f64 = clock
            .split("assumed to pass ")
            .nth(1)
            .and_then(|rest| {
                rest.strip_suffix(" m above the pad together: the two clocks can be seconds apart.")
            })
            .unwrap()
            .parse()
            .unwrap();
        assert!((CLIMB_M..CLIMB_M + 25.0).contains(&passed_m), "{clock}");
        assert!(
            place.contains("assumed to start at the first fix"),
            "{place}"
        );
        let off_s = simulated.time_s[0] - PAD_S;
        assert!(off_s.abs() < 0.5, "{off_s}");
        // Both formats say it too.
        for text in [ghost.to_czml().unwrap(), ghost.to_gltf().unwrap()] {
            assert!(text.contains(&clock[..]));
        }
    }

    /// A log that starts in flight: one whose height counts from its logger's zero still has a climb
    /// to go by, from its first height, and one whose zero is its own first rows' has none.
    #[test]
    fn a_log_that_starts_in_flight_goes_by_its_climb_or_its_first_moment() {
        let flight = invented(0);
        let late_s = 2.5;
        let (ghost, read) = laid(&flight, &logged(&flight, Writes::Barometer, late_s), None);
        assert!(read.liftoff.value().is_none());
        let simulated = &ghost.tracks[1];
        assert_eq!(of(simulated).clock_from, ClockFrom::Climb);
        let first_m = ghost.tracks[0].up_m[0].unwrap();
        assert!(first_m > CLIMB_M, "{first_m}");
        assert!(
            of(simulated).assumed[0]
                .contains(&format!("pass {first_m:.0} m above the pad together"))
        );
        assert!(
            (simulated.time_s[0] - PAD_S).abs() < 0.2,
            "{}",
            simulated.time_s[0]
        );

        let (ghost, read) = laid(&flight, &logged(&flight, Writes::AboveSea, late_s), None);
        assert!(read.liftoff.value().is_none());
        let simulated = &ghost.tracks[1];
        assert_eq!(of(simulated).clock_from, ClockFrom::FirstMoment);
        assert_eq!(simulated.time_s[0], ghost.tracks[0].time_s[0]);
        let said = &of(simulated).assumed[0];
        assert!(
            said.contains(". It holds no climb from a pad to go by. So the simulated flight is ")
                && said.contains("assumed to launch at the log's first moment"),
            "{said}"
        );
    }

    /// A barometer alone holds no position. The pad is the flight's launch site where it has one,
    /// the stated pad where there is one, and otherwise not known; each is said.
    #[test]
    fn a_log_with_no_position_says_where_the_flight_was_laid_from() {
        let flight = invented(3);
        let log = logged(&flight, Writes::Barometer, -PAD_S);
        let (ghost, _) = laid(&flight, &log, None);
        assert_eq!(ghost.pad.from, PadFrom::LaunchSite);
        assert!((ghost.pad.latitude_deg.unwrap() - SITE_LATITUDE_DEG).abs() < 1e-9);
        assert!((ghost.pad.longitude_deg.unwrap() - SITE_LONGITUDE_DEG).abs() < 1e-9);
        assert_eq!(ghost.pad.height_m, Some(flight.truth.site_elevation_m));
        let said = |ghost: &Ghost| of(&ghost.tracks[1]).assumed.join(" ");
        assert!(said(&ghost).contains("its own launch site, taken as the pad"));
        // Its log's path is still a line straight up, and the simulated one drifts.
        assert!(ghost.tracks[0].east_m.iter().all(Option::is_none));
        let last = |values: &[Option<f64>]| values.last().unwrap().unwrap();
        let track = &ghost.tracks[1];
        assert!(last(&track.east_m).hypot(last(&track.north_m)) > 20.0);

        // Stated, and 111 km north of where the flight was flown: that is said too.
        let pad = StatedPad {
            latitude_deg: SITE_LATITUDE_DEG + 1.0,
            longitude_deg: SITE_LONGITUDE_DEG,
            height_m: None,
        };
        let (ghost, _) = laid(&flight, &log, Some(pad));
        assert_eq!(ghost.pad.from, PadFrom::Stated);
        assert!(said(&ghost).contains("starts at the pad as stated"));
        assert!(said(&ghost).contains("was flown from 35.000°, -106.000°"));
        assert!(
            said(&ghost).contains(", 111 km from the pad"),
            "{}",
            said(&ghost)
        );
        // The path is the same, from the other pad.
        assert_eq!(ghost.tracks[1].east_m, track.east_m);
    }

    /// The climb's crossing is a straight line between the rows either side, the last before the
    /// top, and there is none for a height never reached or a log that never climbs.
    #[test]
    fn a_climb_passes_a_height_between_its_rows() {
        let rows = [
            (0.0, 0.0),
            (1.0, 40.0),
            (2.0, 10.0),
            (3.0, 50.0),
            (4.0, 0.0),
        ];
        assert_eq!(passes(&rows, 30.0), Some(2.5));
        assert_eq!(passes(&rows, 50.0), Some(3.0));
        assert_eq!(passes(&rows, 51.0), None);
        assert_eq!(passes(&rows[1..], 5.0), Some(1.0));
        assert_eq!(passes(&[], 5.0), None);
        // Five seconds at rest 7 m up, then a climb of 20 m/s: the look of 3 s there ends within half
        // a look of the last still row, and moving rows alone hold none.
        let still = (0..25).map(|i| (f64::from(i) * 0.2, 7.0));
        let moving = (1..50).map(|i| (4.8 + f64::from(i) * 0.2, 7.0 + 4.0 * f64::from(i)));
        let rows: Vec<(f64, f64)> = still.chain(moving).collect();
        let [(pad_m, first)] = rests_before(&rows, 1e9)[..] else {
            panic!("{:?}", rests_before(&rows, 1e9));
        };
        assert_eq!(pad_m, 7.0);
        assert!((9..17).contains(&first), "{first}");
        assert!(rests_before(&rows[25..], 1e9).is_empty());
        assert!(rests_before(&rows[..3], 1e9).is_empty());
        assert!(rests_before(&[], 1e9).is_empty());
    }

    /// A receiver that writes once a second, whose noise hides the turn at the top: the four rows
    /// there stand as still as a pad's. The climb is still the one from the pad, a minute's wait in.
    #[test]
    fn a_still_look_at_the_top_is_no_pad() {
        let apogee_s = 74.0;
        let up_m = |t: f64| 990.0 - 4.9 * (t - apogee_s).powi(2);
        let pad = (0..61).map(|t| (f64::from(t), 0.0));
        let climb = (61..73).map(|t| (f64::from(t), up_m(f64::from(t))));
        let noisy = [(73.0, 988.0), (74.0, 990.0), (75.0, 991.0)];
        let rows: Vec<(f64, f64)> = pad.chain(climb).chain(noisy).collect();
        assert!(is_still(&rows[rows.len() - 4..]));
        let [(pad_m, first)] = rests_before(&rows, 20.0)[..] else {
            panic!("{:?}", rests_before(&rows, 20.0));
        };
        assert_eq!(pad_m, 0.0);
        assert!((56..=58).contains(&first), "{first}");
        // The first row past 30 m is 162 m up, and 30 m is passed in the second before it.
        let climb = climb_from(&rows[first..], pad_m).unwrap();
        assert_eq!((climb.crossed_s, climb.to_top_s), (61.0, 14.0));
        assert!((climb.above_pad_m - 161.9).abs() < 0.1, "{climb:?}");
        assert!((14.0..15.0).contains(&climb.whole_s), "{climb:?}");
    }

    /// A receiver that loses its satellites in the boost, 40 m up, writes that height for four
    /// seconds more: a standstill in flight. The climb is the pad's all the same, and nothing is said
    /// of a zero that isn't off.
    #[test]
    fn a_height_held_in_the_boost_is_no_pad() {
        let flight = invented(2);
        let site_m = flight.truth.site_elevation_m;
        let mut log = logged(&flight, Writes::Receiver, -30.0);
        let mut held: Option<(f64, f64)> = None;
        for channel in &mut log.channels {
            if channel.quantity == Quantity::GnssAltitude {
                for (value, time_s) in channel.values.iter_mut().zip(&channel.time_s) {
                    if held.is_none() && *value > site_m + 40.0 {
                        held = Some((*value, *time_s));
                    }
                    if let Some((held_m, from_s)) = held
                        && *time_s <= from_s + 4.0
                    {
                        *value = held_m;
                    }
                }
            }
        }
        assert!(held.unwrap().1 < PAD_S + 4.0, "{held:?}");
        let (ghost, read) = laid(&flight, &log, None);
        assert!(read.liftoff.value().is_none());
        let track = &ghost.tracks[1];
        assert_eq!(of(track).clock_from, ClockFrom::Climb);
        let off_s = track.time_s[0] - PAD_S;
        assert!(off_s.abs() < 0.5, "{off_s}");
        let said = of(track).assumed.join(" ");
        assert!(!said.contains("their own zero"), "{said}");
    }

    /// A receiver's height settles on the pad: 45 m in the first five of its ten minutes there. The
    /// clocks go by the climb and not by the wait, and the file says how high its heights stand.
    #[test]
    fn a_receiver_that_settles_on_the_pad_is_lined_up_by_its_climb() {
        settles(45.0, "over", "high");
        settles(-45.0, "under", "low");
    }

    fn settles(by_m: f64, words: &str, so: &str) {
        let flight = invented(2);
        let mut log = logged(&flight, Writes::Receiver, -600.0);
        let settled_m = |time_s: f64| by_m * ((time_s + 600.0 - PAD_S) / 300.0).clamp(0.0, 1.0);
        for channel in &mut log.channels {
            if channel.quantity == Quantity::GnssAltitude {
                for (value, time_s) in channel.values.iter_mut().zip(&channel.time_s) {
                    *value += settled_m(*time_s);
                }
            }
        }
        let (ghost, read) = laid(&flight, &log, None);
        assert!(read.liftoff.value().is_none());
        let track = &ghost.tracks[1];
        assert_eq!(of(track).clock_from, ClockFrom::Climb);
        let off_s = track.time_s[0] - PAD_S;
        assert!(off_s.abs() < 0.5, "{off_s}");
        let said = &of(track).assumed[1];
        let stood_m: f64 = said
            .split("heights stood still, ")
            .nth(1)
            .and_then(|rest| rest.split(' ').next())
            .and_then(|number| number.parse().ok())
            .unwrap();
        // 45 m, and the noise of the one first fix its zero is.
        assert!((stood_m - 45.0).abs() < 5.0 * FIX_M, "{said}");
        assert!(
            said.contains(&format!(
                " m {words} their own zero. If that was on the pad, "
            )),
            "{said}"
        );
        // It can be a height held in flight, and then the track isn't off by it.
        assert!(said.contains("can hold a height in flight"), "{said}");
        assert!(said.contains(&format!(" is {so} by as much ")), "{said}");
    }

    /// A climb that takes the log another time than the simulated one says the crossing was read off
    /// the wrong rows, so it isn't gone by: a log that starts in flight, its heights counted from
    /// sea level and mapped as if from the pad, 400 m up. Taken at its word it would be lined up
    /// with the simulated flight near its top.
    #[test]
    fn a_climb_unlike_the_simulated_one_isnt_gone_by() {
        let flight = invented(0);
        let mut log = logged(&flight, Writes::Barometer, 2.5);
        let top_m = log.altitude_m.iter().copied().fold(f64::NAN, f64::max);
        let first_m = log.altitude_m[0];
        // Most of the way up the simulated climb, whose last part is far shorter than the log's.
        let zero_m = 0.8 * top_m - first_m;
        for value in &mut log.altitude_m {
            *value += zero_m;
        }
        let (ghost, _) = laid(&flight, &log, None);
        assert_eq!(of(&ghost.tracks[1]).clock_from, ClockFrom::FirstMoment);
        let said = &of(&ghost.tracks[1]).assumed[0];
        assert!(
            said.contains(". Its climb isn't like the simulated one: from "),
            "{said}"
        );
        assert!(!said.contains("holds no climb"), "{said}");

        // Up where the simulated flight never gets, there is nothing to pass together.
        for value in &mut log.altitude_m {
            *value += top_m;
        }
        let (ghost, _) = laid(&flight, &log, None);
        assert_eq!(of(&ghost.tracks[1]).clock_from, ClockFrom::FirstMoment);
        let said = &of(&ghost.tracks[1]).assumed[0];
        assert!(
            said.contains("which the simulated flight never reaches"),
            "{said}"
        );
    }

    /// A tracker's first fix in flight isn't the pad, and the file says how far off it may be, in time
    /// where the log's liftoff is read, and in height.
    #[test]
    fn a_first_fix_in_flight_is_said_to_be() {
        let flight = invented(2);
        let mut log = logged(&flight, Writes::Both, -PAD_S);
        for channel in &mut log.channels {
            let late = channel.time_s.partition_point(|t| *t < PAD_S + 3.0);
            channel.time_s.drain(..late);
            channel.values.drain(..late);
        }
        let (ghost, read) = laid(&flight, &log, None);
        assert_eq!(ghost.pad.from, PadFrom::FirstFix);
        let late_s = log.channels[0].time_s[0] - read.liftoff.value().unwrap().time_s;
        let said = of(&ghost.tracks[1]).assumed.join(" ");
        assert!(
            said.contains(&format!("first fix, {late_s:.1} s after it: ")),
            "{said}"
        );

        let log = logged(&flight, Writes::Receiver, 5.0);
        let (ghost, _) = laid(&flight, &log, None);
        let up_m = ghost.pad.height_m.unwrap() - flight.truth.site_elevation_m;
        assert!(up_m > FAR_UP_M, "{up_m}");
        let said = of(&ghost.tracks[1]).assumed.join(" ");
        assert!(
            said.contains("The receiver's first height is ") && said.contains(" m. If the rocket "),
            "{said}"
        );

        // A GPX track's height is an altitude to the log, and is said to be all the same.
        let mut gpx = log;
        gpx.format = LogFormat::Gpx;
        for channel in &mut gpx.channels {
            if channel.quantity == Quantity::GnssAltitude {
                channel.quantity = Quantity::Altitude;
            }
        }
        let (ghost, _) = laid(&flight, &gpx, None);
        let said = of(&ghost.tracks[1]).assumed.join(" ");
        assert!(said.contains("The receiver's first height is "), "{said}");
    }

    /// The receiver's height that a person is offered as the pad's, of `logs`.
    fn offered(logs: &[&FlightLog]) -> Option<f64> {
        let reads: Vec<Readings> = logs.iter().map(|log| readings::read(log)).collect();
        let inputs: Vec<Input<'_>> = logs
            .iter()
            .zip(&reads)
            .map(|(log, read)| Input {
                name: "invented.csv",
                log,
                read,
            })
            .collect();
        receivers_first_height_m(&inputs, &ghost::build(&inputs, None).unwrap())
    }

    /// `log` with `by_m` added to each of its receiver's heights.
    fn raised(log: &FlightLog, by_m: f64) -> FlightLog {
        let mut log = log.clone();
        for channel in &mut log.channels {
            if channel.quantity == Quantity::GnssAltitude {
                for value in &mut channel.values {
                    *value += by_m;
                }
            }
        }
        log
    }

    /// The receiver's first height is offered as one that may be the pad's, unless it came after a
    /// liftoff that is read. The file then doesn't speak of it either.
    #[test]
    fn a_receivers_first_height_is_offered_unless_it_came_after_liftoff() {
        let flight = invented(2);
        for from_s in [-PAD_S, -2.0] {
            // A barometer's height, which has a liftoff to read, with a receiver's beside it.
            let bare = logged(&flight, Writes::Both, from_s);
            assert_eq!(offered(&[&bare]), None, "no height of a receiver's");
            let mut log = bare.clone();
            log.channels = logged(&flight, Writes::Receiver, from_s).channels;
            let first_m = ghost::fix_heights(&log)[0].1;
            assert!((first_m - flight.truth.site_elevation_m).abs() < 5.0 * FIX_M);
            assert_eq!(offered(&[&log]), Some(first_m));
            assert_eq!(offered(&[&bare, &log]), Some(first_m));

            // Its first fix 5 s into the flight.
            for channel in &mut log.channels {
                let found = channel.time_s.partition_point(|t| *t < PAD_S + 5.0);
                channel.time_s.drain(..found);
                channel.values.drain(..found);
            }
            assert_eq!(offered(&[&log]), None);
            let (ghost, read) = laid(&flight, &log, None);
            assert!(read.liftoff.value().is_some());
            let said = of(&ghost.tracks[1]).assumed.join(" ");
            assert!(said.contains(" s after it: the pad is off"), "{said}");
            assert!(!said.contains("The receiver's "), "{said}");
        }
        for from_s in [-40.0, 5.0, 8.0] {
            let log = logged(&flight, Writes::Receiver, from_s);
            assert!(readings::read(&log).liftoff.value().is_none());
            assert_eq!(offered(&[&log]), Some(ghost::fix_heights(&log)[0].1));
        }
    }

    /// A flight flown from far off the receiver's first height says so, as a condition.
    #[test]
    fn a_flight_from_far_off_the_receivers_first_height_says_so() {
        let flight = invented(2);
        let mut log = logged(&flight, Writes::Both, -PAD_S);
        log.channels = logged(&flight, Writes::Receiver, -PAD_S).channels;
        let said = |log: &FlightLog| {
            let (ghost, _) = laid(&flight, log, None);
            of(&ghost.tracks[1]).assumed.join(" ")
        };
        assert_eq!(said(&log), NO_SENSOR);
        let raised = said(&raised(&log, 400.0));
        assert!(
            raised.contains(". The receiver's first height is ")
                && raised.contains(
                    " m. If the rocket stood on the pad there, the air it flew in may be another \
                     height's."
                ),
            "{raised}"
        );
    }

    /// A GPX track's height is its receiver's, and a table's column that doesn't say what measured
    /// it is taken as a barometer's, which the file says.
    #[test]
    fn the_height_is_read_as_the_logs_own_sensor() {
        let flight = invented(1);
        let of_column = |format: LogFormat| {
            let mut log = logged(&flight, Writes::Receiver, -PAD_S);
            log.format = format;
            for channel in &mut log.channels {
                if channel.quantity == Quantity::GnssAltitude {
                    channel.quantity = Quantity::Altitude;
                }
            }
            laid(&flight, &log, None).0
        };
        let gpx = of_column(LogFormat::Gpx);
        assert_eq!(gpx.tracks[0].up_from, UpFrom::AltitudeLessPad);
        assert_eq!(gpx.tracks[1].up_from, UpFrom::SimulatedHeight);
        assert!(
            !of(&gpx.tracks[1])
                .assumed
                .join(" ")
                .contains("what measured")
        );
        let table = of_column(LogFormat::GenericTable);
        assert_eq!(table.tracks[1].up_from, UpFrom::SimulatedBarometer);
        assert_eq!(of(&table.tracks[1]).assumed.last().unwrap(), NO_SENSOR);
        // The column drawn is what counts, though the readings take the receiver's beside it.
        let mut both = logged(&flight, Writes::Receiver, -PAD_S);
        let mut unstated = both.channels.last().unwrap().clone();
        unstated.quantity = Quantity::Altitude;
        both.channels.push(unstated);
        let (ghost, _) = laid(&flight, &both, None);
        assert_eq!(ghost.tracks[0].up_from, UpFrom::AltitudeLessPad);
        assert_eq!(ghost.tracks[1].up_from, UpFrom::SimulatedBarometer);
        assert_eq!(of(&ghost.tracks[1]).assumed.last().unwrap(), NO_SENSOR);
        // So is a mapped table's height above the pad, which can be a receiver's. An altimeter's own
        // file says what it is, and so does a person.
        let mut above_pad = logged(&flight, Writes::Barometer, -PAD_S);
        let (ghost, _) = laid(&flight, &above_pad, None);
        assert_eq!(ghost.tracks[0].up_from, UpFrom::LogAltitude);
        assert_eq!(of(&ghost.tracks[1]).assumed.last().unwrap(), NO_SENSOR);
        for format in [LogFormat::BinaryRecords, LogFormat::ConsoleCapture] {
            above_pad.format = format;
            let (ghost, _) = laid(&flight, &above_pad, None);
            assert_eq!(of(&ghost.tracks[1]).assumed.last().unwrap(), NO_SENSOR);
        }
        above_pad.format = LogFormat::PerfectFliteCsv;
        let (ghost, read) = laid(&flight, &above_pad, None);
        assert_eq!(ghost.tracks[1].up_from, UpFrom::SimulatedBarometer);
        let told = |ghost: &Ghost| of(&ghost.tracks[1]).assumed.join(" ");
        assert!(!told(&ghost).contains("what measured"));
        above_pad.format = LogFormat::GenericTable;
        let input = Input {
            name: "invented.csv",
            log: &above_pad,
            read: &read,
        };
        let stated = SimulatedFlight {
            height_read_as: Some(HeightKind::Geometric),
            ..flown_beside(&flight)
        };
        let ghost = build(&[input], None, &stated).unwrap();
        assert_eq!(ghost.tracks[1].up_from, UpFrom::SimulatedHeight);
        assert!(!told(&ghost).contains("what measured"));
    }

    /// A column a person mapped as a height, and not as the primary track, is only a channel. The file
    /// says that nothing checks its sensor, unless the column's own name says it is a barometer's.
    #[test]
    fn a_mapped_height_that_isnt_the_primary_track_is_said_too() {
        let flight = invented(1);
        for format in [
            LogFormat::GenericTable,
            LogFormat::BinaryRecords,
            LogFormat::ConsoleCapture,
        ] {
            for (quantity, up_from) in [
                (Quantity::AltitudeAboveGround, UpFrom::LogAltitude),
                (Quantity::AltitudeMsl, UpFrom::AltitudeLessPad),
            ] {
                for (column, said) in [("height", true), ("Barometric altitude", false)] {
                    let mut log = logged(&flight, Writes::Barometer, -PAD_S);
                    log.format = format;
                    let (time_s, up_m) = (
                        std::mem::take(&mut log.time_s),
                        std::mem::take(&mut log.altitude_m),
                    );
                    log.channels = vec![Channel::new(column, quantity, time_s, up_m)];
                    let ghost = laid(&flight, &log, None).0;
                    assert_eq!(ghost.tracks[0].up_from, up_from);
                    assert_eq!(ghost.tracks[1].up_from, UpFrom::SimulatedBarometer);
                    let assumed = &of(&ghost.tracks[1]).assumed;
                    assert_eq!(
                        assumed.iter().any(|sentence| sentence == NO_SENSOR),
                        said,
                        "{format:?} {quantity:?} {column}"
                    );
                }
            }
        }
    }

    /// A flight launched from sea level because no one gave the field's height says so, and leaves the
    /// pad's height unknown: 0 would be a height no one gave, and a drawing would be under a high
    /// field with nothing said.
    #[test]
    fn a_height_no_one_gave_is_said_and_isnt_the_pads() {
        let flight = invented(3);
        let log = logged(&flight, Writes::Barometer, -PAD_S);
        let read = readings::read(&log);
        let beside = |height_given: bool| {
            let input = Input {
                name: "invented.csv",
                log: &log,
                read: &read,
            };
            let flown = SimulatedFlight {
                height_given,
                ..flown_beside(&flight)
            };
            build(&[input], None, &flown).unwrap()
        };
        let sentence = "No height was given for the field, so the simulated flight is launched from \
                        sea level. From a high field its apogee then reads low, unless the pad's own \
                        pressure was given.";
        let under = "The pad's height isn't known: the path starts on the WGS 84 ellipsoid";
        let within = "off by the local geoid, within about 110 m";
        for given in [false, true] {
            let ghost = beside(given);
            assert_eq!(ghost.pad.from, PadFrom::LaunchSite);
            assert_eq!(ghost.pad.height_m.is_some(), given);
            let assumed = &of(&ghost.tracks[1]).assumed;
            assert_eq!(assumed.iter().any(|said| said == sentence), !given);
            // Both tracks' text, in both drawings.
            for drawn in [ghost.to_czml().unwrap(), ghost.to_gltf().unwrap()] {
                assert_eq!(drawn.matches(under).count(), if given { 0 } else { 2 });
                assert_eq!(drawn.matches(within).count(), if given { 2 } else { 0 });
                assert_eq!(
                    drawn.matches("the simulated flight's launch site").count(),
                    2
                );
            }
        }
    }

    /// Two samples a rounding apart, an event's and the even step's, are one moment on a clock that
    /// can't tell them apart: a Unix clock's, here. Every file still writes.
    #[test]
    fn moments_a_clock_cant_part_become_one() {
        let flight = invented(3);
        let mut path = flight.simulated.path(HeightKind::Geometric);
        path.truncate(3);
        let mut again = path[1];
        again.time_s += 1e-9;
        path.insert(2, again);
        // And one half a step on, which the clock tells apart by a hair.
        again.time_s = path[1].time_s + 0.5 * LEAST_STEP_S;
        path.insert(3, again);
        let unix_zero_s = path[0].time_s - 1.7e9;
        assert_eq!(path[2].time_s - unix_zero_s, path[1].time_s - unix_zero_s);
        let kept = on_the_clock(path.clone(), unix_zero_s);
        let kept: Vec<f64> = kept.iter().map(|(_, at)| at.time_s).collect();
        assert_eq!(kept, [path[0].time_s, path[1].time_s, path[4].time_s]);

        let unix_s = 1.7e9;
        let mut log = logged(&flight, Writes::Receiver, -PAD_S);
        for channel in &mut log.channels {
            for time_s in &mut channel.time_s {
                *time_s += unix_s;
            }
        }
        // `laid` writes both drawings.
        let (ghost, _) = laid(&flight, &log, None);
        let time_s = &ghost.tracks[1].time_s;
        assert!(
            time_s
                .windows(2)
                .all(|pair| pair[1] - pair[0] > 0.9 * LEAST_STEP_S)
        );
        assert!((time_s[0] - unix_s - PAD_S).abs() < 0.5);
        // And none is lost but those: a step is never over the even one, 0.01 s.
        assert!(time_s.windows(2).all(|pair| pair[1] - pair[0] < 0.0111));
    }

    /// A site far above or below the pad is another height's air.
    #[test]
    fn a_flight_from_another_height_says_so() {
        let flight = invented(3);
        let log = logged(&flight, Writes::Barometer, -PAD_S);
        let pad = |height_m: f64| StatedPad {
            latitude_deg: SITE_LATITUDE_DEG,
            longitude_deg: SITE_LONGITUDE_DEG,
            height_m: Some(height_m),
        };
        let site_m = flight.truth.site_elevation_m;
        let said = |height_m: f64| {
            let (ghost, _) = laid(&flight, &log, Some(pad(height_m)));
            of(&ghost.tracks[1]).assumed.join(" ")
        };
        assert!(!said(site_m + 140.0).contains("another height"));
        assert!(said(site_m + 160.0).contains("and the pad's is stated as "));
        assert!(said(site_m + 160.0).contains("So the air it flew in may be another height's."));
        assert!(said(site_m - 160.0).contains("So the air it flew in may be another height's."));
    }
}
