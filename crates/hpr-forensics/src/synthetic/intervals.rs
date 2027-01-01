//! The readings' 90% intervals held to the synthetic flights' truth ([ADR-257][adr-257] §1–2,
//! [ADR-308][adr-308]).
//!
//! Each flight's own log is read by `hpr_flightdata::readings`, and each reading that states a
//! 90% interval ([`hpr_flightdata::readings::interval`]) is compared with the flight's truth:
//! below the interval, inside it, or above it. The coverage test of [ADR-257][adr-257] §1,
//! calibrated intervals, takes the three counts over a
//! set, each with its two-sided 99.9% Clopper–Pearson band: the two tails' bands must each hold
//! 5%, and the band of the count inside must hold 90%. At 1,000 readings a tail passes with 29 to
//! 74 misses. Three probes must each fail it: every interval narrowed to 0.8 of its width about
//! its middle, widened to 1.25, and shifted down by one stated standard error, the width over
//! `2 × 1.645`. For normal errors those hold the truth about 81% and 96% of the time, and the
//! shifted one misses above about 26% of the time.
//!
//! A floor's truth may lie any amount above it, so it states only a lower end, tested on its lower
//! tail alone: the band on the share of truths below it must hold 5%, raised one stated standard
//! error and lowered two it must not ([`FloorCheck`]). A top acceleration's floors come from logs
//! clipping at 8 g, its top scaled to anywhere the reader can call it clipped and the part may
//! not have clipped ([`top_over_clip`]), and its top as flown, which may miss less but not more.
//!
//! The intervals' shares are fitted on [`Set::Calibration`](super::Set::Calibration) ([`fitted`]); the test runs on
//! [`Set::A`](super::Set::A) and [`Set::B`](super::Set::B), which the shares never see.
//!
//! [adr-257]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0257-the-2026-10-13-review-calibrated-intervals-and-the-post-flight-comparison.md
//! [adr-308]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0308-m7-2e-in-four-the-intervals-by-reading-then-the-surfaces.md

use std::collections::BTreeMap;

use hpr_core::gravity::STANDARD_GRAVITY_MPS2;
use hpr_core::random::SeededRng;
use hpr_flightdata::log::FlightLog;
use hpr_flightdata::readings::interval::{self, BandShares, FloorShares, Interval, Shares, Z_90};
use hpr_flightdata::readings::known_air::{
    Corrected, GivenAir, STANDARD_LAPSE_K_PER_M, STANDARD_SEA_LEVEL_K, Uncorrected,
};
use hpr_flightdata::readings::{self, GRAVITY_TOLERANCE_G, Reading, Reason};
use serde::{Deserialize, Serialize};

use super::designs::DESIGNS;
use super::held::{Quantity, top_specific_force};
use super::logger::{
    ACCEL_BIAS_G, FileStart, LOWER_RANGE_G, Profile, accelerometer_log_clipping_at,
    accelerometer_log_top_scaled,
};
use super::noise::between;
use super::smoothed::{BAND_CONFIDENCE, MISS_SHARE, clopper_pearson_lower, clopper_pearson_upper};
use super::{Flight, GIVEN_AIR_KEY, SyntheticError};

/// The readings that state a 90% interval, in the report's order.
pub const STATED: [Quantity; 12] = [
    Quantity::Liftoff,
    Quantity::ApogeeHeight,
    Quantity::ApogeeTime,
    Quantity::TopSpeed,
    Quantity::Landing,
    Quantity::FlightTime,
    Quantity::DescentRate,
    Quantity::TopAcceleration,
    Quantity::Burnout,
    Quantity::DrogueRate,
    Quantity::MainOpening,
    Quantity::MainRate,
];

/// The readings corrected when the day's air is given (`hpr_flightdata::readings::known_air`),
/// in the report's order.
pub const KNOWN_AIR: [Quantity; 3] = [
    Quantity::ApogeeHeight,
    Quantity::TopSpeed,
    Quantity::DescentRate,
];

/// The library's shares for `quantity` corrected for the day's air given, by band; `None` for a
/// reading that isn't corrected.
pub fn known_air_shares(quantity: Quantity) -> Option<BandShares> {
    match quantity {
        Quantity::ApogeeHeight => Some(interval::KNOWN_AIR_APOGEE_HEIGHT_SHARES),
        Quantity::TopSpeed => Some(interval::KNOWN_AIR_TOP_SPEED_SHARES),
        Quantity::DescentRate => Some(interval::KNOWN_AIR_DESCENT_RATE_SHARES),
        _ => None,
    }
}

/// The share of readings whose truth the interval must hold.
pub const INSIDE_SHARE: f64 = 0.90;

/// The fewest floors whose test a probe can fail: of 148, no truth below still holds 5%.
pub const LEAST_FLOORS: u64 = 149;

/// The readings that state a lower end where they are a floor, in the report's order.
pub const FLOORED: [Quantity; 2] = [Quantity::TopAcceleration, Quantity::Burnout];

/// The library's shares for `quantity`; `None` for a reading that states no interval yet.
pub fn shares(quantity: Quantity) -> Option<Shares> {
    match quantity {
        Quantity::ApogeeHeight => Some(interval::APOGEE_HEIGHT_SHARES),
        Quantity::ApogeeTime => Some(interval::APOGEE_TIME_SHARES),
        Quantity::Liftoff => Some(interval::LIFTOFF_SHARES),
        Quantity::TopSpeed => Some(interval::TOP_SPEED_SHARES),
        Quantity::Landing => Some(interval::LANDING_SHARES),
        Quantity::FlightTime => Some(interval::FLIGHT_TIME_SHARES),
        Quantity::DescentRate => Some(interval::DESCENT_RATE_SHARES),
        Quantity::TopAcceleration => Some(interval::TOP_ACCELERATION_SHARES),
        Quantity::Burnout => Some(interval::BURNOUT_SHARES),
        Quantity::DrogueRate => Some(interval::DROGUE_RATE_SHARES),
        Quantity::MainOpening => Some(interval::MAIN_OPENING_SHARES),
        Quantity::MainRate => Some(interval::MAIN_RATE_SHARES),
    }
}

/// The library's floor shares for `quantity`; `None` for a reading that is never a floor here.
pub fn floor_shares(quantity: Quantity) -> Option<FloorShares> {
    match quantity {
        Quantity::TopAcceleration => Some(interval::TOP_ACCELERATION_FLOOR_SHARES),
        Quantity::Burnout => Some(interval::BURNOUT_FLOOR_SHARES),
        _ => None,
    }
}

/// What a synthetic file leaves out by where it starts and how often it samples: what its logger decides, and no
/// reading of it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FileLimits {
    /// The rows of pad it keeps before liftoff, at its logger's rate in the climb; negative for a file that starts after.
    pub kept_rows: f64,
    /// Whether its logger starts every file in the climb ([`super::logger::FileStart::SecondBeforeArming`]).
    pub in_the_climb: bool,
    /// The fewest samples a second its logger writes.
    pub slowest_hz: f64,
}

impl FileLimits {
    /// What a file of `profile`'s that keeps `kept_s` seconds of the pad leaves out, negative for one that starts after
    /// liftoff. A logger of no profile, or one that writes no pressure, leaves out nothing.
    pub fn of(profile: Option<Profile>, kept_s: f64) -> Self {
        let recording = profile.and_then(Profile::recording);
        Self {
            kept_rows: recording.map_or(f64::INFINITY, |rates| kept_s * rates.climbing_hz),
            in_the_climb: profile
                .is_some_and(|profile| profile.file_start() == FileStart::SecondBeforeArming),
            slowest_hz: recording.map_or(f64::INFINITY, |rates| {
                rates.climbing_hz.min(rates.descending_hz)
            }),
        }
    }

    /// Whether it keeps too little of the pad to show a liftoff ([`SHORT_PAD_ROWS`]).
    pub fn short_pad(&self) -> bool {
        self.kept_rows < SHORT_PAD_ROWS
    }

    /// Whether it keeps less than one row of the pad, so that its first may already be in the thrust. The reader then
    /// can't see the thrust begin, and reads the top acceleration as a floor: the top may lie before the file.
    pub fn starts_in_the_thrust(&self) -> bool {
        self.kept_rows < 1.0
    }
}

/// Whether `quantity` withheld for `reason` from a log with a barometer is the reading's own rule
/// and not a reading lost. The top speed is withheld at or above
/// `hpr_flightdata::readings::TRANSONIC_SPEED_M_S`, 227.7 m/s, where the barometer's port may
/// read the transonic flow over the nose. The rule looks at the reading, not the truth, so the
/// test holds the readings it lets through, as a user sees them. A burnout taken from that speed
/// goes with it, and a log with no accelerometer gives no top acceleration.
///
/// The rest are told by the file, `limits`. One that keeps fewer than [`SHORT_PAD_ROWS`] of the pad may show no
/// sample the reader can trust to be on it, and then gives no liftoff and no flight time. Nor does one of a logger that starts every file in the climb, as the
/// reader takes no row of it for the pad. One that starts in the
/// climb by its logger's rule may start past the fastest of it, and gives no top speed or burnout then. One that starts in the
/// thrust shows no pad to tell whether gravity is in its accelerometer's readings, and its other samples may say otherwise than its family. And
/// one of fewer samples a second than the [`FIT_HZ`] a one-second fit takes gives no canopy's rate or opening. It gives none
/// whatever else it holds, so where the reader first names a gap, or a stop told from the noise of its last seconds, only the reason differs.
/// The reader places the pad of a file that starts in the climb by its logger's rule, and reads a landing there only
/// where the file ends at rest within that pad's own error; elsewhere it gives none, nor a rate, which needs the landing.
/// That one is counted against a limit too, as a reader that saw no landing at all would pass by it.
pub fn withheld_by_rule(quantity: Quantity, reason: Reason, limits: FileLimits) -> bool {
    use Quantity as Q;
    match (quantity, reason) {
        (Q::TopSpeed | Q::Burnout, Reason::Transonic)
        | (Q::TopAcceleration, Reason::NoAccelerometer) => true,
        (Q::Liftoff | Q::FlightTime, Reason::ShortPad) => limits.short_pad() || limits.in_the_climb,
        (Q::TopSpeed | Q::Burnout, Reason::ShortPad) => limits.in_the_climb,
        (Q::TopAcceleration, Reason::GravityUnstated) => limits.starts_in_the_thrust(),
        (
            Q::DrogueRate | Q::MainOpening | Q::MainRate,
            Reason::SampledTooSlowly | Reason::TrackGap,
        ) => limits.slowest_hz < FIT_HZ,
        (
            Q::Landing | Q::DescentRate | Q::DrogueRate | Q::MainOpening | Q::MainRate,
            Reason::EndsBeforeLanding,
        ) => limits.in_the_climb,
        _ => false,
    }
}

/// The fewest rows of the pad a synthetic file must keep for its liftoff to count as lost when the
/// reader withholds it. The reader takes no liftoff from a log's first three samples alone, as one or two of
/// them may be bad.
pub const SHORT_PAD_ROWS: f64 = 3.0;

/// The fewest samples a second a one-second fit of a canopy's rate is made of: five in a second, four intervals.
pub const FIT_HZ: f64 = 4.0;

/// One reading's interval against its truth.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Compared {
    /// The reading.
    pub reading: f64,
    /// The bound it states.
    pub bound: f64,
    /// Its 90% interval.
    pub interval: Interval,
    /// The truth, on the reading's own scale and clock.
    pub truth: f64,
}

impl Compared {
    /// Its error as a share of its bound, `(reading − truth)/bound`: what the shares are fitted
    /// to.
    pub fn share(&self) -> f64 {
        (self.reading - self.truth) / self.bound
    }
}

/// One floor's lower end against its truth.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ComparedFloor {
    /// The reading.
    pub reading: f64,
    /// The bound it states.
    pub bound: f64,
    /// Its lower end.
    pub low: f64,
    /// The lower end's standard error.
    pub standard_error: f64,
    /// The truth.
    pub truth: f64,
}

impl ComparedFloor {
    /// Its error as a share of its bound, `(reading − truth)/bound`: what its share is fitted to.
    pub fn share(&self) -> f64 {
        (self.reading - self.truth) / self.bound
    }

    /// Whether its truth lies below `low`. A truth that isn't a number counts, as does a `low`
    /// that isn't one.
    pub fn below(&self, low: f64) -> bool {
        self.truth.is_nan() || low.is_nan() || self.truth < low
    }
}

/// What one log said of one reading.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Said {
    /// Read, with a 90% interval.
    Stated(Compared),
    /// Read as a floor, with its lower end.
    Floor(ComparedFloor),
    /// Read with neither: a bound no interval can be formed from.
    Unstated,
    /// A top acceleration read with neither from a file that starts in the thrust
    /// ([`FileLimits::starts_in_the_thrust`]): counted by that rule, and not as a reading lost.
    StartsInThrust,
    /// A top acceleration's floor on the flight's log with its top as flown, past the clip by as
    /// much as its design takes it: checked apart, not fitted or tested as [`Said::Floor`] is.
    PastClip(ComparedFloor),
    /// A top acceleration read whole, or as a floor no lower end is stated on, on the log scaled
    /// near the clip: no floor, so out of the floors' count, and counted.
    WholeAtClip,
    /// The same on the log with its top as flown.
    WholePastClip,
    /// None to read: a drogue, or a main's opening, on a flight that came down under one canopy
    /// or none.
    Absent,
    /// Withheld, for this reason.
    Withheld(Reason),
}

/// A flight's index, its design, logger and day's air, and what its own log said of each of
/// [`STATED`].
#[derive(Debug, Clone, PartialEq)]
pub struct FlightSaid {
    /// Its index in its set.
    pub index: u64,
    /// Its design, an index into [`DESIGNS`].
    pub design: usize,
    /// Its logger's name.
    pub logger: &'static str,
    /// The day's air, K from the 1976 standard atmosphere: the synthetic air's own offset, and
    /// in [`FlightSaid::with_known_air`]'s view the day's offset at the pad
    /// ([`FlightSaid::day_offset_k`]).
    pub air_offset_k: f64,
    /// Each of [`STATED`], in that order.
    pub said: Vec<(Quantity, Said)>,
    /// Each of [`KNOWN_AIR`], in that order, corrected for the day's air as [`given_air`] draws
    /// a flyer giving it.
    pub known_air: Vec<(Quantity, Said)>,
    /// The day's offset from standard at the pad itself, K ([`LapseDraw::offset_k`]): the band
    /// the flight's lapse was drawn for, the band its corrected readings' shares are fitted in,
    /// and the band [`check`] counts them in.
    pub day_offset_k: f64,
    /// Seconds of the pad its log keeps before launch, negative where it starts after
    /// ([`LoggerDraw::kept_in`](super::logger::LoggerDraw::kept_in)).
    pub kept_s: f64,
}

impl FlightSaid {
    /// Whether `quantity` withheld for `reason` is so by the reader's own rule ([`withheld_by_rule`]), for this
    /// flight's file and its logger's rates.
    pub fn withheld_by_rule(&self, quantity: Quantity, reason: Reason) -> bool {
        withheld_by_rule(quantity, reason, self.limits())
    }

    /// What this flight's file leaves out. A logger by no profile's name leaves out nothing.
    fn limits(&self) -> FileLimits {
        let profile = Profile::ALL
            .into_iter()
            .find(|profile| profile.name() == self.logger);
        FileLimits::of(profile, self.kept_s)
    }

    /// The flight with what it said corrected for the day's air in place of what it said, and
    /// its day's offset at the pad as its day's air: the view [`check`] and [`fitted_in_band`]
    /// take for the corrected readings. [`check`] then counts a corrected reading in the band its lapse
    /// was drawn for and its shares are fitted in, not in the synthetic air's own.
    pub fn with_known_air(&self) -> Self {
        Self {
            air_offset_k: self.day_offset_k,
            said: self.known_air.clone(),
            known_air: Vec::new(),
            ..self.clone()
        }
    }
}

/// What a log read of one reading, with its truth.
struct Part {
    reading: f64,
    bound: f64,
    interval: Option<Interval>,
    lower_end: Option<f64>,
    truth: f64,
}

impl Part {
    /// A reading that gives no floor's lower end: a floor of its own, with no interval, is unstated.
    fn of(reading: f64, bound: f64, interval: Option<Interval>, truth: f64) -> Self {
        Self {
            reading,
            bound,
            interval,
            lower_end: None,
            truth,
        }
    }
}

/// What `flight`'s own log says of each of [`STATED`], against its truth.
///
/// # Errors
///
/// [`SyntheticError`] if the log the top acceleration's floors are read from can't be written.
pub fn said(seed: u64, index: u64, flight: &Flight) -> Result<FlightSaid, SyntheticError> {
    let read = readings::read(&flight.log);
    let truth = &flight.truth;
    let pad_s = flight.draw.logger.pad_s;
    let events = &truth.events;
    // The truths are `held::outcomes`' own: times on the log's clock, the apogee above the pad,
    // the mean descent rate the apogee's height over the time from apogee to landing, and a leg's
    // rate the true height lost over the leg the reading names.
    let descent_rate = events.apogee_m / (events.landing_s - events.apogee_s);
    let height = |t_log: f64| truth.at(t_log - pad_s).map_or(f64::NAN, |x| x.height_m);
    let chord = |from_s: f64, to_s: f64| (height(from_s) - height(to_s)) / (to_s - from_s);
    let deployments = events.deployments.len();
    let two_canopies = deployments >= 2;
    let kept_s = flight.draw.logger.kept_in(&flight.log);
    let limits = FileLimits::of(Some(flight.draw.logger.profile), kept_s);
    fn of<T>(reading: &Reading<T>, take: impl Fn(&T) -> Part) -> Result<Part, Said> {
        match reading {
            Reading::Read(value) => Ok(take(value)),
            Reading::Withheld(withheld) => Err(Said::Withheld(withheld.reason)),
        }
    }
    let mut said: Vec<(Quantity, Said)> = STATED
        .iter()
        .map(|&quantity| {
            let part = match quantity {
                // The shares are of the bound without what a pad that moves calls for.
                Quantity::Liftoff => of(&read.liftoff, |l| {
                    Part::of(
                        l.time_s,
                        l.bound_s - l.unfitted_s,
                        l.interval_s,
                        pad_s + events.liftoff_s,
                    )
                }),
                Quantity::ApogeeHeight => of(&read.apogee, |a| {
                    Part::of(
                        a.height_m,
                        a.bound_m,
                        a.height_interval_m,
                        truth.apogee_above_pad_m(),
                    )
                }),
                Quantity::ApogeeTime => of(&read.apogee, |a| {
                    Part::of(
                        a.time_s,
                        a.time_bound_s,
                        a.time_interval_s,
                        pad_s + events.apogee_s,
                    )
                }),
                Quantity::TopSpeed => of(&read.max_speed, |s| {
                    Part::of(
                        s.speed_m_s,
                        s.bound_m_s,
                        s.interval_m_s,
                        truth.top_speed().0,
                    )
                }),
                Quantity::Landing => of(&read.landing, |l| {
                    Part::of(l.time_s, l.bound_s, l.interval_s, pad_s + events.landing_s)
                }),
                Quantity::FlightTime => of(&read.flight_time, |f| {
                    Part::of(
                        f.time_s,
                        f.bound_s - f.unfitted_s,
                        f.interval_s,
                        events.landing_s - events.liftoff_s,
                    )
                }),
                Quantity::DescentRate => of(&read.landing, |l| {
                    Part::of(
                        l.mean_descent_rate_m_s,
                        l.mean_descent_rate_bound_m_s,
                        l.mean_descent_rate_interval_m_s,
                        descent_rate,
                    )
                }),
                Quantity::TopAcceleration => of(&read.max_acceleration, |a| Part {
                    reading: a.acceleration_m_s2,
                    bound: a.bound_m_s2,
                    interval: a.interval_m_s2,
                    lower_end: a.lower_end_m_s2,
                    truth: top_specific_force(flight),
                }),
                Quantity::Burnout => of(&read.burnout, |b| Part {
                    reading: b.time_s,
                    bound: b.bound_s,
                    interval: b.interval_s,
                    lower_end: b.lower_end_s,
                    truth: pad_s + events.burnout_s,
                }),
                Quantity::DrogueRate => match &read.drogue_descent {
                    Reading::Withheld(withheld)
                        if withheld.reason == Reason::OneCanopy && !two_canopies =>
                    {
                        Err(Said::Absent)
                    }
                    drogue => of(drogue, |d| {
                        Part::of(
                            d.rate_m_s,
                            d.bound_m_s,
                            d.interval_m_s,
                            chord(d.from_s, d.to_s),
                        )
                    }),
                },
                Quantity::MainOpening => match &read.main_descent {
                    Reading::Withheld(withheld) => Err(Said::Withheld(withheld.reason)),
                    Reading::Read(main) => match main.opening {
                        // A main named where the flight opened one canopy, or none, misses both
                        // ways.
                        Some(opening) => Ok(Part::of(
                            opening.time_s,
                            opening.bound_s,
                            opening.interval_s,
                            if two_canopies {
                                pad_s + events.deployments[deployments - 1].1
                            } else {
                                f64::NAN
                            },
                        )),
                        // One canopy read where the flight opened two.
                        None if two_canopies => Err(Said::Withheld(Reason::OneCanopy)),
                        None => Err(Said::Absent),
                    },
                },
                Quantity::MainRate => of(&read.main_descent, |d| {
                    Part::of(
                        d.rate_m_s,
                        d.bound_m_s,
                        d.interval_m_s,
                        chord(d.from_s, d.to_s),
                    )
                }),
            };
            let said = match part {
                Err(said) => said,
                Ok(Part {
                    reading,
                    bound,
                    interval: Some(interval),
                    truth,
                    ..
                }) => Said::Stated(Compared {
                    reading,
                    bound,
                    interval,
                    truth,
                }),
                Ok(Part {
                    reading,
                    bound,
                    lower_end: Some(low),
                    truth,
                    ..
                }) => Said::Floor(compared_floor(quantity, reading, bound, low, truth)),
                Ok(_) if quantity == Quantity::TopAcceleration && limits.starts_in_the_thrust() => {
                    Said::StartsInThrust
                }
                Ok(_) => Said::Unstated,
            };
            (quantity, said)
        })
        .collect();
    // No flight's own accelerometer clips, so a top acceleration's floors come from logs that do.
    let top = top_specific_force(flight);
    if let (Some(scale), true) = (
        flight.draw.logger.profile.accelerometer_scale(),
        top > STANDARD_GRAVITY_MPS2,
    ) {
        let range = LOWER_RANGE_G * STANDARD_GRAVITY_MPS2;
        let near = range * top_over_clip(seed, index, scale);
        let log = accelerometer_log_top_scaled(
            &flight.draw.logger,
            truth,
            (top, near),
            LOWER_RANGE_G,
            seed,
            index,
        )?;
        if let Some(log) = log {
            said.push((
                Quantity::TopAcceleration,
                clipped_top(&log, near, Said::Floor, Said::WholeAtClip),
            ));
        }
        let log =
            accelerometer_log_clipping_at(&flight.draw.logger, truth, LOWER_RANGE_G, seed, index)?;
        if let Some(log) = log {
            said.push((
                Quantity::TopAcceleration,
                clipped_top(&log, top, Said::PastClip, Said::WholePastClip),
            ));
        }
    }
    let (given, lapse) = given_air(seed, index, flight)?;
    let known_air = known_air_said(&read, &said, given, lapse);
    Ok(FlightSaid {
        index,
        design: flight.draw.design,
        logger: flight.draw.logger.profile.name(),
        air_offset_k: flight.draw.temperature_offset_k,
        said,
        known_air,
        day_offset_k: lapse.offset_k,
        kept_s,
    })
}

/// What `read` says of each of [`KNOWN_AIR`] corrected for the day's air `given`, against the
/// truths in `said`, each value and its interval then moved by the share `lapse` the real air's
/// lapse leaves on it ([`given_air`]): the heights' share for the apogee height and the mean
/// descent rate, which is that height over a time, and the speed's own for the top speed. A
/// reading the log withheld stays withheld for its reason; a top speed whose correction reaches
/// the transonic mark is withheld as the reading itself would be. Any other reading not corrected
/// is [`Said::Unstated`], which the census counts as lost.
fn known_air_said(
    read: &readings::Readings,
    said: &[(Quantity, Said)],
    given: GivenAir,
    lapse: LapseDraw,
) -> Vec<(Quantity, Said)> {
    let corrected = readings::known_air(read, given);
    KNOWN_AIR
        .iter()
        .map(|&quantity| {
            let base = said
                .iter()
                .find(|(q, _)| *q == quantity)
                .map_or(Said::Unstated, |(_, s)| *s);
            let said = match (base, &corrected) {
                (Said::Withheld(reason), _) => Said::Withheld(reason),
                (Said::Stated(c), Ok(air)) => {
                    let (value, share) = match quantity {
                        Quantity::ApogeeHeight => (air.apogee_height_m, lapse.height_share),
                        Quantity::TopSpeed => (air.top_speed_m_s, lapse.speed_share),
                        Quantity::DescentRate => (air.descent_rate_m_s, lapse.height_share),
                        // No other reading is corrected: one added to `KNOWN_AIR` is counted as
                        // lost until it is given its value and its share here.
                        _ => return (quantity, Said::Unstated),
                    };
                    let off = 1.0 + share;
                    match value {
                        Corrected::Read { value, interval } => Said::Stated(Compared {
                            reading: value * off,
                            bound: c.bound * (value * off / c.reading).abs(),
                            interval: Interval {
                                low: interval.low * off,
                                high: interval.high * off,
                            },
                            truth: c.truth,
                        }),
                        Corrected::Uncorrected(Uncorrected::Transonic) => {
                            Said::Withheld(Reason::Transonic)
                        }
                        Corrected::Uncorrected(_) => Said::Unstated,
                    }
                }
                _ => Said::Unstated,
            };
            (quantity, said)
        })
        .collect()
}

/// The thermometer's error a flyer's pad temperature is drawn with, K: evenly within ± this, an
/// RMS of 1.15 K. An ASOS station at the field reads the air to 0.5 K RMS (1.0 K at most), and a
/// station 16 km away differs from the field by 1.05 K RMS on flat ground: the draw holds both. A
/// station 100 km away differs by 2.0 K RMS, more than the draw holds
/// (`docs/research/known-air-height-error-pad-temperature.md`). A thermometer in the sun reads
/// high, the side that raises the corrected readings.
pub const THERMOMETER_ERROR_K: f64 = 2.0;

/// The error of the pad's pressure a flyer gives where the log has none, Pa: evenly within ± this,
/// a figure chosen, not measured. A hectopascal moves the pad's pressure altitude by
/// about 8 m, and the heights' factor by 0.02%.
pub const GIVEN_PRESSURE_ERROR_PA: f64 = 100.0;

/// The heights above the pad [`LAPSE_ERROR_PERCENT`] is given at, m.
pub const LAPSE_HEIGHTS_M: [f64; 6] = [500.0, 1_000.0, 2_000.0, 3_000.0, 4_500.0, 6_000.0];

/// The probabilities of [`LAPSE_ERROR_PERCENT`]'s quantiles.
pub const LAPSE_PROBABILITIES: [f64; 5] = [0.01, 0.05, 0.50, 0.95, 0.99];

/// The error the real air's lapse leaves on a height corrected through the standard's lapse from
/// the pad's temperature and pressure, % of the height: its 1st, 5th, 50th, 95th and 99th
/// percentiles on the soundings of IGRA 2.2 at nine US stations, 1995–2026: NOAA NCEI's Integrated
/// Global Radiosonde Archive, version 2 (I. Durre et al., 2016,
/// [doi:10.7289/V5X63K0Q](https://doi.org/10.7289/V5X63K0Q))
/// (`docs/research/known-air-height-error.md`, `refs/research/known-air-height-error/out/summary.txt`).
/// By the hour, afternoon (00 UTC, 77,451 soundings) then late morning (17–18 UTC, 2,302); by the
/// band of the day's air ([`AirBand`]: colder than −10 K, −10 to +10 K, warmer than +10 K); by
/// the height, [`LAPSE_HEIGHTS_M`]. Late morning's cold band holds 14 soundings, too few for its
/// tails: it is the afternoon's cold band moved, at each height, by the late-morning cold
/// soundings' mean less the afternoon cold soundings'. A cold day's air is warmer aloft than the standard's lapse makes it, so its heights
/// read low; a warm afternoon's lapse is steeper, so they read high.
#[rustfmt::skip]
pub const LAPSE_ERROR_PERCENT: [[[[f64; 5]; 6]; 3]; 2] = [
    [
        [
            [-2.28, -1.03, 0.15, 0.62, 0.81],
            [-3.60, -2.55, -0.27, 0.65, 0.87],
            [-5.25, -4.37, -1.56, 0.51, 0.98],
            [-6.14, -5.29, -2.39, 0.41, 0.95],
            [-6.95, -6.01, -3.07, 0.16, 1.02],
            [-7.34, -6.34, -3.38, -0.13, 1.02],
        ],
        [
            [-1.44, -0.68, 0.29, 0.91, 1.28],
            [-2.14, -1.15, 0.35, 1.07, 1.34],
            [-3.01, -1.84, 0.34, 1.50, 1.82],
            [-3.45, -2.23, 0.24, 1.80, 2.21],
            [-3.80, -2.55, 0.10, 2.07, 2.64],
            [-3.95, -2.69, 0.09, 2.29, 2.96],
        ],
        [
            [-0.99, -0.31, 0.46, 1.13, 1.55],
            [-1.05, -0.22, 0.71, 1.39, 1.67],
            [-1.01, -0.13, 1.14, 1.86, 2.14],
            [-0.96, -0.08, 1.52, 2.31, 2.58],
            [-0.90, -0.00, 1.90, 2.94, 3.24],
            [-0.90, 0.03, 2.14, 3.46, 3.81],
        ],
    ],
    [
        [
            [-2.34, -1.09, 0.09, 0.56, 0.75],
            [-3.96, -2.91, -0.63, 0.29, 0.51],
            [-6.22, -5.34, -2.53, -0.46, 0.01],
            [-7.27, -6.42, -3.52, -0.72, -0.18],
            [-8.15, -7.21, -4.27, -1.04, -0.18],
            [-8.64, -7.64, -4.68, -1.43, -0.28],
        ],
        [
            [-1.97, -1.33, 0.06, 0.84, 1.20],
            [-2.50, -1.86, -0.12, 1.03, 1.26],
            [-3.40, -2.57, -0.52, 1.21, 1.61],
            [-4.08, -2.92, -0.78, 1.25, 1.88],
            [-4.31, -3.23, -1.07, 1.32, 2.16],
            [-4.54, -3.35, -1.20, 1.53, 2.27],
        ],
        [
            [-0.74, -0.40, 0.19, 0.72, 1.01],
            [-0.88, -0.47, 0.33, 1.01, 1.31],
            [-1.15, -0.62, 0.51, 1.41, 1.75],
            [-1.22, -0.66, 0.68, 1.72, 2.14],
            [-1.20, -0.63, 0.94, 2.13, 2.62],
            [-1.21, -0.59, 1.12, 2.46, 3.05],
        ],
    ],
];

/// The share of a corrected height the real air's lapse leaves on a flight `height_m` above the
/// pad, on days of `band`, drawn at `hour` and `u` (each 0 to 1): the afternoon's soundings for
/// `hour` below a half, late morning's above, as launches run through both; then
/// [`LAPSE_ERROR_PERCENT`]'s quantile at `u`, taken linearly between its probabilities and, past
/// the 1st and 99th, along the line through the last two. Between heights it is taken linearly;
/// below the first, in proportion to the height, as no layer is no error; past the last, the
/// last's, as the soundings stop at 6 km.
pub fn lapse_error_share(band: AirBand, hour: f64, u: f64, height_m: f64) -> f64 {
    let table = &LAPSE_ERROR_PERCENT[usize::from(hour >= 0.5)][band as usize];
    let h = &LAPSE_HEIGHTS_M;
    let percent = if height_m <= h[0] {
        quantile(&table[0], u) * height_m.max(0.0) / h[0]
    } else {
        quantile_above_first(table, h, u, height_m)
    };
    percent / 100.0
}

/// `table`'s quantile at the probability `u` for a height above `heights`' first: linear between
/// the heights, and past the last, the last's. What holds at or below the first height is its
/// caller's rule. A height that isn't a number gives no number.
fn quantile_above_first<const N: usize>(
    table: &[[f64; 5]; N],
    heights: &[f64; N],
    u: f64,
    height_m: f64,
) -> f64 {
    if height_m >= heights[N - 1] {
        return quantile(&table[N - 1], u);
    }
    let k = heights
        .windows(2)
        .position(|w| height_m <= w[1])
        .unwrap_or(0);
    let f = (height_m - heights[k]) / (heights[k + 1] - heights[k]);
    let (low, high) = (quantile(&table[k], u), quantile(&table[k + 1], u));
    low + f * (high - low)
}

/// `row`'s quantile at the probability `u`: linear between [`LAPSE_PROBABILITIES`] and, past the
/// 1st and 99th percentiles, along the line through the outer two on that side.
fn quantile(row: &[f64; 5], u: f64) -> f64 {
    let p = &LAPSE_PROBABILITIES;
    let k = p.windows(2).position(|w| u <= w[1]).unwrap_or(p.len() - 2);
    row[k] + (u - p[k]) * (row[k + 1] - row[k]) / (p[k + 1] - p[k])
}

/// The heights above the pad [`LAPSE_SPEED_ERROR_PERCENT`] is given at, m.
pub const LAPSE_SPEED_HEIGHTS_M: [f64; 9] = [
    0.0, 100.0, 250.0, 500.0, 1_000.0, 2_000.0, 3_000.0, 4_500.0, 6_000.0,
];

/// The error the real air leaves on a vertical speed taken from heights corrected through the
/// standard's lapse, % of the speed, at the height above the pad the rocket is passing: its 1st,
/// 5th, 50th, 95th and 99th percentiles on the soundings [`LAPSE_ERROR_PERCENT`] is taken from,
/// by the same hours and bands, at [`LAPSE_SPEED_HEIGHTS_M`]
/// (`docs/research/known-air-speed-error.md`, `refs/research/known-air-speed-error/out/summary.txt`).
///
/// A speed is the slope of height against time, so its error is the slope of the corrected
/// height `h_A` against the true height `z` where the rocket is, less one. The logger's height
/// falls with pressure as `dh_A/dp = −R T_A / (g p)` and the true height as
/// `dz/dp = −R T_v / (g p)` (the hydrostatic equation and the gas law), so
///
/// ```text
/// dh_A/dz − 1 = T_A(p) / T_v(z) − 1,   T_A(p) = T_pad (p / p_pad)^(L R / g)
/// ```
///
/// with `T_v` the sounding's virtual temperature at `z`, `T_A` the temperature the correction
/// takes the air to have at that pressure and `L` the standard's 6.5 K/km. It is the air's error
/// at one height, where a height's error ([`LAPSE_ERROR_PERCENT`]) is its mean over the layer
/// below. At the pad it is the air's moisture alone, `T_pad / T_v − 1`, below zero on every
/// sounding that gives a dew point there: a thermometer reads the air's temperature, not its
/// virtual temperature, so a corrected speed at the pad reads a little low. Late morning's cold
/// band is made as [`LAPSE_ERROR_PERCENT`]'s is.
#[rustfmt::skip]
pub const LAPSE_SPEED_ERROR_PERCENT: [[[[f64; 5]; 9]; 3]; 2] = [
    [
        [
            [-0.23, -0.21, -0.12, -0.06, -0.04],
            [-1.15, -0.50, 0.02, 0.31, 0.47],
            [-2.35, -0.92, 0.16, 0.53, 0.73],
            [-4.83, -2.69, 0.12, 0.79, 0.97],
            [-7.31, -5.69, -1.50, 0.92, 1.33],
            [-8.69, -7.44, -3.62, 0.52, 1.30],
            [-9.17, -7.73, -4.25, 0.09, 1.34],
            [-9.31, -7.92, -4.34, -0.18, 1.55],
            [-9.47, -7.89, -4.27, -0.44, 0.75],
        ],
        [
            [-0.63, -0.45, -0.20, -0.09, -0.06],
            [-1.09, -0.56, 0.00, 0.45, 0.69],
            [-1.64, -0.73, 0.19, 0.74, 1.01],
            [-2.54, -1.21, 0.40, 1.04, 1.31],
            [-3.90, -2.26, 0.52, 1.58, 1.86],
            [-4.63, -3.12, 0.16, 2.44, 2.87],
            [-4.82, -3.40, -0.12, 2.72, 3.54],
            [-4.90, -3.46, -0.14, 3.01, 4.07],
            [-4.68, -3.17, 0.26, 3.49, 4.75],
        ],
        [
            [-0.94, -0.79, -0.31, -0.12, -0.09],
            [-0.97, -0.59, 0.03, 0.56, 0.89],
            [-1.14, -0.45, 0.31, 0.92, 1.20],
            [-1.22, -0.30, 0.61, 1.23, 1.51],
            [-1.22, -0.19, 1.12, 1.78, 2.07],
            [-1.15, -0.15, 2.04, 2.87, 3.17],
            [-1.12, -0.13, 2.54, 3.93, 4.22],
            [-1.17, -0.09, 2.73, 4.98, 5.60],
            [-1.30, 0.02, 2.97, 5.42, 6.17],
        ],
    ],
    [
        [
            [-0.26, -0.24, -0.15, -0.09, -0.07],
            [-1.03, -0.38, 0.14, 0.43, 0.59],
            [-2.39, -0.96, 0.12, 0.49, 0.69],
            [-4.99, -2.85, -0.04, 0.63, 0.81],
            [-8.41, -6.79, -2.60, -0.18, 0.23],
            [-10.28, -9.03, -5.21, -1.07, -0.29],
            [-10.51, -9.07, -5.59, -1.25, 0.00],
            [-10.68, -9.29, -5.71, -1.55, 0.18],
            [-11.12, -9.54, -5.92, -2.09, -0.90],
        ],
        [
            [-0.79, -0.68, -0.26, -0.12, -0.09],
            [-1.25, -0.73, 0.06, 0.53, 0.82],
            [-2.18, -1.45, 0.12, 0.82, 1.07],
            [-2.98, -2.10, -0.07, 1.12, 1.34],
            [-4.03, -3.00, -0.50, 1.46, 1.81],
            [-5.23, -3.88, -1.18, 1.52, 2.59],
            [-5.31, -4.19, -1.49, 1.56, 2.95],
            [-5.42, -4.10, -1.54, 1.89, 2.69],
            [-5.26, -3.80, -1.18, 2.21, 3.64],
        ],
        [
            [-1.00, -0.90, -0.57, -0.21, -0.15],
            [-0.83, -0.60, -0.09, 0.43, 0.65],
            [-0.78, -0.40, 0.18, 0.75, 1.03],
            [-1.07, -0.50, 0.42, 1.06, 1.32],
            [-1.53, -0.85, 0.59, 1.57, 1.88],
            [-1.75, -0.99, 0.84, 2.19, 2.75],
            [-1.66, -0.94, 1.23, 2.74, 3.45],
            [-1.69, -0.79, 1.57, 3.55, 4.27],
            [-1.73, -0.84, 1.61, 3.87, 4.76],
        ],
    ],
];

/// The share of a corrected vertical speed the real air leaves on it where the rocket passes
/// `height_m` above the pad, on days of `band`, drawn at `hour` and `u` as [`lapse_error_share`]
/// draws a height's: [`LAPSE_SPEED_ERROR_PERCENT`]'s quantile at `u`, linear between its heights;
/// at or below the pad, the pad's; past the last height, the last's, as the soundings stop at
/// 6 km.
pub fn lapse_speed_error_share(band: AirBand, hour: f64, u: f64, height_m: f64) -> f64 {
    let table = &LAPSE_SPEED_ERROR_PERCENT[usize::from(hour >= 0.5)][band as usize];
    let h = &LAPSE_SPEED_HEIGHTS_M;
    let percent = if height_m <= h[0] {
        quantile(&table[0], u)
    } else {
        quantile_above_first(table, h, u, height_m)
    };
    percent / 100.0
}

/// The shares the real air's lapse leaves on one flight's corrected readings ([`given_air`]),
/// each a fraction of the reading, not a percentage: a reading is moved to one plus its share
/// times itself.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct LapseDraw {
    /// The day's offset from standard at the pad as the soundings' bands take it, K: the pad's
    /// true temperature less the standard's at the pad's pressure altitude
    /// (`docs/research/known-air-height-error.md`). The flyer's thermometer reads it to within
    /// [`THERMOMETER_ERROR_K`].
    pub offset_k: f64,
    /// On a corrected height at the flight's apogee ([`lapse_error_share`]): the apogee height's
    /// and, as that height over a time, the mean descent rate's.
    pub height_share: f64,
    /// On a corrected vertical speed at the height the flight's top speed is flown at
    /// ([`lapse_speed_error_share`]).
    pub speed_share: f64,
}

/// The day's air a flyer gives for flight `index`, drawn on its own stream, with the share the
/// real air's lapse leaves on its corrected readings. The air given is the pad's true temperature
/// off by the thermometer's error ([`THERMOMETER_ERROR_K`]), and, where the log has no pressure,
/// the pad's true pressure off by its own ([`GIVEN_PRESSURE_ERROR_PA`]). The synthetic air keeps
/// the standard's lapse, which the correction takes, so a corrected height comes out true but for
/// those; the real air's lapse is drawn apart, for the band of the day's offset at the pad
/// ([`LapseDraw::offset_k`]): a height's share at
/// the flight's apogee height ([`lapse_error_share`]) and a speed's at the height its top speed
/// is flown at ([`lapse_speed_error_share`]), both at one probability, as one day's air is given
/// for the whole flight. Each reading's test counts its own misses, so it holds whatever ties the
/// two shares on a real day.
///
/// # Errors
///
/// [`SyntheticError`] if the flight's air can't be sampled at the pad, or the pad's pressure has
/// no standard pressure altitude.
pub fn given_air(
    seed: u64,
    index: u64,
    flight: &Flight,
) -> Result<(GivenAir, LapseDraw), SyntheticError> {
    let mut rng = SeededRng::for_stream(seed, &[index, GIVEN_AIR_KEY]);
    let truth = &flight.truth;
    let pad_temperature_k = truth
        .air()?
        .sample(truth.site_elevation_m + truth.pad_height_m)?
        .air
        .temperature_k;
    let pad_pressure_pa = truth.pressure_pa(0.0)?;
    let pad_pressure_altitude_m =
        hpr_atmos::Ussa76::standard().pressure_altitude_m(pad_pressure_pa)?;
    let offset_k = pad_temperature_k
        - (STANDARD_SEA_LEVEL_K - STANDARD_LAPSE_K_PER_M * pad_pressure_altitude_m);
    let band = AirBand::of(offset_k);
    let (hour, u) = (rng.uniform(), rng.uniform());
    let top_speed_height_m = truth
        .at(truth.top_speed().1)
        .map_or(f64::NAN, |at| at.height_m - truth.pad_height_m);
    let lapse = LapseDraw {
        offset_k,
        height_share: lapse_error_share(band, hour, u, truth.apogee_above_pad_m()),
        speed_share: lapse_speed_error_share(band, hour, u, top_speed_height_m),
    };
    let thermometer = between(&mut rng, -THERMOMETER_ERROR_K, THERMOMETER_ERROR_K);
    let pressure_error = between(&mut rng, -GIVEN_PRESSURE_ERROR_PA, GIVEN_PRESSURE_ERROR_PA);
    let logs_pressure = flight
        .log
        .channels_of(hpr_flightdata::log::Quantity::Pressure)
        .next()
        .is_some();
    let given = GivenAir {
        pad_temperature_k: pad_temperature_k + thermometer,
        pad_pressure_pa: if logs_pressure {
            None
        } else {
            Some(pad_pressure_pa + pressure_error)
        },
    };
    Ok((given, lapse))
}

/// Flight `index`'s top over the clip on the log its lower end is fitted on, for a part whose
/// scale error runs to ±`scale`. It spreads evenly over every top the reader can call clipped and
/// the part may not have clipped. At the bottom, the reader calls a top clipped from
/// [`GRAVITY_TOLERANCE_G`] under the range, and the part's gain and [`ACCEL_BIAS_G`] can carry a
/// truth up to that: `(1 − (tolerance + bias)/range)/(1 + scale)`. At the top, past
/// `1/(1 − scale)` every such part clips and the truth lies above the reading. A lower top simply
/// reads whole, and doesn't count. Each flight's place is its own, the golden ratio's multiples
/// from a start each set's seed sets, so no design's thrust sets it and no two sets share it.
pub fn top_over_clip(seed: u64, index: u64, scale: f64) -> f64 {
    let least = (1.0 - (GRAVITY_TOLERANCE_G + ACCEL_BIAS_G) / LOWER_RANGE_G) / (1.0 + scale);
    let most = 1.0 / (1.0 - scale);
    let start = (seed % 1_000_000) as f64 * 0.754_877_666_246_692_7;
    let place = (start + index as f64 * 0.618_033_988_749_894_9).fract();
    least + (most - least) * place
}

/// What `log` reads of its top acceleration against the `truth`: as `floor` where it's clipped
/// with a lower end; as `whole` where it isn't; withheld, which `xtask synthetic` fails on.
fn clipped_top(log: &FlightLog, truth: f64, floor: fn(ComparedFloor) -> Said, whole: Said) -> Said {
    let top = match readings::read(log).max_acceleration {
        Reading::Read(top) => top,
        Reading::Withheld(withheld) => return Said::Withheld(withheld.reason),
    };
    let Some(low) = top.lower_end_m_s2 else {
        return whole;
    };
    floor(compared_floor(
        Quantity::TopAcceleration,
        top.acceleration_m_s2,
        top.bound_m_s2,
        low,
        truth,
    ))
}

/// A floor with its lower end's standard error. A quantity with no floor shares states none, so
/// its probes don't move it.
fn compared_floor(
    quantity: Quantity,
    reading: f64,
    bound: f64,
    low: f64,
    truth: f64,
) -> ComparedFloor {
    ComparedFloor {
        reading,
        bound,
        low,
        standard_error: floor_shares(quantity).map_or(0.0, |shares| shares.standard_error(bound)),
        truth,
    }
}

/// A change to every floor's lower end that its test must catch.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum FloorProbe {
    /// Raised by one stated standard error.
    Raised,
    /// Lowered by two stated standard errors. One is too little to fail on a few hundred floors:
    /// of 210 the band holds 5% down to 2 truths below, and a floor's lower side has a long tail.
    Lowered,
}

impl FloorProbe {
    /// Every probe.
    pub const ALL: [Self; 2] = [Self::Raised, Self::Lowered];

    /// Its name in the report.
    pub fn name(self) -> &'static str {
        match self {
            Self::Raised => "raised one standard error",
            Self::Lowered => "lowered two standard errors",
        }
    }

    /// `floor`'s lower end, changed.
    pub fn apply(self, floor: &ComparedFloor) -> f64 {
        match self {
            Self::Raised => floor.low + floor.standard_error,
            Self::Lowered => floor.low - 2.0 * floor.standard_error,
        }
    }
}

/// The test of a floor's lower end, the coverage test's lower tail: the band on the share of
/// truths below it must hold 5%.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct FloorTest {
    /// Floors compared.
    pub given: u64,
    /// The truth below the lower end. A truth that isn't a number counts.
    pub below: u64,
    /// The band on the share below.
    pub band: Band,
}

impl FloorTest {
    /// The test on `below` of `given`.
    pub fn of(given: u64, below: u64) -> Self {
        Self {
            given,
            below,
            band: Band::of(below, given),
        }
    }

    /// Whether it passes: the band holds 5%.
    pub fn passes(&self) -> bool {
        self.band.holds(MISS_SHARE)
    }

    /// Whether its band reaches down to 5% or lower: the truths below it aren't more than 5%.
    pub fn no_more_than_its_share(&self) -> bool {
        self.band.low <= MISS_SHARE
    }
}

/// One reading's floors on one set.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FloorCheck {
    /// The test on the lower ends as stated.
    pub test: FloorTest,
    /// The test on each probe's lower ends; each must fail.
    pub probes: BTreeMap<FloorProbe, FloorTest>,
    /// Compared and below, by logger.
    pub by_logger: BTreeMap<String, (u64, u64)>,
    /// Compared and below, by design.
    pub by_design: BTreeMap<String, (u64, u64)>,
}

impl FloorCheck {
    /// Whether it comes out as it must: the test passes and every probe fails it.
    pub fn holds(&self) -> bool {
        self.test.passes() && self.probes.values().all(|t| !t.passes())
    }

    /// The check over `floors`, each with its logger and design; `None` when there are none.
    fn of<'a>(floors: impl Iterator<Item = (&'a str, usize, &'a ComparedFloor)>) -> Option<Self> {
        let (mut given, mut misses) = (0, 0);
        let mut probed: BTreeMap<FloorProbe, u64> =
            FloorProbe::ALL.iter().map(|&p| (p, 0)).collect();
        let mut by_logger: BTreeMap<String, (u64, u64)> = BTreeMap::new();
        let mut by_design: BTreeMap<String, (u64, u64)> = BTreeMap::new();
        for (logger, design, floor) in floors {
            let missed = u64::from(floor.below(floor.low));
            given += 1;
            misses += missed;
            let entry = by_logger.entry(logger.to_owned()).or_default();
            entry.0 += 1;
            entry.1 += missed;
            let entry = by_design
                .entry(DESIGNS[design].name.to_owned())
                .or_default();
            entry.0 += 1;
            entry.1 += missed;
            for (probe, count) in &mut probed {
                *count += u64::from(floor.below(probe.apply(floor)));
            }
        }
        (given > 0).then(|| Self {
            test: FloorTest::of(given, misses),
            probes: probed
                .into_iter()
                .map(|(p, x)| (p, FloorTest::of(given, x)))
                .collect(),
            by_logger,
            by_design,
        })
    }
}

/// A change to every interval that the coverage test must catch.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Probe {
    /// Narrowed to 0.8 of its width about its middle.
    Narrowed,
    /// Widened to 1.25 of its width about its middle.
    Widened,
    /// Shifted down by one stated standard error, its width over `2 Z_90`.
    ShiftedDown,
}

impl Probe {
    /// Every probe.
    pub const ALL: [Self; 3] = [Self::Narrowed, Self::Widened, Self::ShiftedDown];

    /// Its name in the report.
    pub fn name(self) -> &'static str {
        match self {
            Self::Narrowed => "narrowed to 0.8",
            Self::Widened => "widened to 1.25",
            Self::ShiftedDown => "shifted down one standard error",
        }
    }

    /// `interval`, changed.
    pub fn apply(self, interval: Interval) -> Interval {
        let middle = 0.5 * (interval.low + interval.high);
        let half = 0.5 * (interval.high - interval.low);
        let about = |factor: f64| Interval {
            low: middle - factor * half,
            high: middle + factor * half,
        };
        match self {
            Self::Narrowed => about(0.8),
            Self::Widened => about(1.25),
            Self::ShiftedDown => {
                let sd = half / Z_90;
                Interval {
                    low: interval.low - sd,
                    high: interval.high - sd,
                }
            }
        }
    }
}

/// Readings whose truth lay below their interval, inside it and above it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Counts {
    /// Readings compared.
    pub given: u64,
    /// The truth below the interval.
    pub below: u64,
    /// The truth inside it, ends included.
    pub inside: u64,
    /// The truth above it.
    pub above: u64,
}

impl Counts {
    /// Counts `truth` against `interval`. A truth that isn't a number misses on both sides, and
    /// an end that isn't one misses on its side: a comparison with it is false either way, which
    /// would otherwise read as inside.
    pub(crate) fn add(&mut self, interval: Interval, truth: f64) {
        self.given += 1;
        let below = truth.is_nan() || interval.low.is_nan() || truth < interval.low;
        let above = truth.is_nan() || interval.high.is_nan() || truth > interval.high;
        self.below += u64::from(below);
        self.above += u64::from(above);
        self.inside += u64::from(!below && !above);
    }

    /// Whether they miss no more than a 90% interval states: at least 9 truths in 10 inside, and no more than 1 in 20 on
    /// either side. It is asked of intervals made wider than their readings need, so chance is given no room.
    pub fn no_more_than_stated(&self) -> bool {
        10 * self.inside >= 9 * self.given
            && 20 * self.below <= self.given
            && 20 * self.above <= self.given
    }
}

/// A share's two-sided 99.9% Clopper–Pearson band.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Band {
    /// Its lower edge.
    pub low: f64,
    /// Its upper edge.
    pub high: f64,
}

impl Band {
    /// The band on `x` of `n`; NaN, which holds nothing, when `n` is 0.
    fn of(x: u64, n: u64) -> Self {
        if n == 0 {
            return Self {
                low: f64::NAN,
                high: f64::NAN,
            };
        }
        Self {
            low: clopper_pearson_lower(x, n, BAND_CONFIDENCE),
            high: clopper_pearson_upper(x, n, BAND_CONFIDENCE),
        }
    }

    /// Whether it holds `share`. A band that isn't a number holds nothing.
    pub fn holds(&self, share: f64) -> bool {
        self.low <= share && share <= self.high
    }
}

/// The coverage test on one set of counts: each tail's band must hold 5%, the inside's 90%.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Test {
    /// The counts.
    pub counts: Counts,
    /// The band on the share below.
    pub below: Band,
    /// The band on the share inside.
    pub inside: Band,
    /// The band on the share above.
    pub above: Band,
}

impl Test {
    /// The test on `counts`.
    pub fn of(counts: Counts) -> Self {
        Self {
            counts,
            below: Band::of(counts.below, counts.given),
            inside: Band::of(counts.inside, counts.given),
            above: Band::of(counts.above, counts.given),
        }
    }

    /// Whether it passes: each tail's band holds 5% and the inside's 90%.
    pub fn passes(&self) -> bool {
        self.below.holds(MISS_SHARE)
            && self.above.holds(MISS_SHARE)
            && self.inside.holds(INSIDE_SHARE)
    }

    /// Whether the counts allow that the interval holds at least 90%, each tail missing no more than
    /// 5%: the test read one way. An interval made wider than 90% on purpose passes it and can fail
    /// [`Self::passes`]. One too narrow, or shifted, fails it where the counts are many enough to
    /// fail the test for that. Counts of nothing fail it.
    pub fn holds_at_least(&self) -> bool {
        self.below.low <= MISS_SHARE
            && self.above.low <= MISS_SHARE
            && self.inside.high >= INSIDE_SHARE
    }
}

/// One reading's check on one set.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Check {
    /// The reading.
    pub quantity: Quantity,
    /// Flights flown.
    pub flights: u64,
    /// Read with neither an interval nor a lower end.
    pub unstated: u64,
    /// Read so from a file that starts in the thrust ([`Said::StartsInThrust`]).
    pub starts_in_thrust: u64,
    /// Read as floors.
    pub floors: u64,
    /// The floors' test, where any were read.
    pub floor: Option<FloorCheck>,
    /// The top acceleration's floors with their tops as flown, past the clip by as much as a
    /// design takes them: a lower end fitted near the clip must miss no more than 5% of them.
    pub past_clip: Option<FloorTest>,
    /// None to read.
    pub absent: u64,
    /// Read with no lower end on the log scaled near the clip: out of the floors' count.
    pub whole_at_clip: u64,
    /// Read with no lower end on the log with its top as flown: out of the tops past the clip.
    pub whole_past_clip: u64,
    /// Withheld, by reason.
    pub withheld: BTreeMap<Reason, u64>,
    /// The test on the intervals as stated.
    pub test: Test,
    /// The test on each probe's intervals; each must fail, on this set or, under [`PROBE_LEAST`] readings, on the two test
    /// sets together.
    pub probes: BTreeMap<Probe, Test>,
    /// The counts by design.
    pub by_design: BTreeMap<String, Counts>,
    /// The counts by logger, those its interval isn't fitted on with them.
    pub by_logger: BTreeMap<String, Counts>,
    /// The counts on the logs its interval isn't fitted on ([`fitted_on`]), which no other count here but
    /// [`Check::by_logger`] holds.
    pub others: Counts,
    /// The counts by the day's air, in [`AirBand`]'s order.
    pub by_air: BTreeMap<AirBand, Counts>,
    /// The mean error, reading less truth, over the readings with an interval, with its sign
    /// (the apogee's error side, which a reading too low flatters).
    pub mean_error: f64,
    /// The largest error's size, `|reading − truth|`, over the same readings: the scale the mean
    /// is a small difference on. Not a number if any truth isn't one.
    pub largest_error: f64,
}

impl Check {
    /// Whether its set compares enough readings to judge the probes on it alone ([`PROBE_LEAST`]).
    pub fn probed_alone(&self) -> bool {
        self.test.counts.given >= PROBE_LEAST
    }

    /// Whether the logs its interval isn't fitted on see no more misses than it states ([`Counts::no_more_than_stated`]).
    pub fn others_hold(&self) -> bool {
        self.others.no_more_than_stated()
    }

    /// Whether it comes out as it must: the test passes and every probe fails it, where the set can tell, and the logs
    /// it isn't fitted on miss no more than it states.
    pub fn holds(&self) -> bool {
        self.test.passes()
            && self.others_hold()
            && (!self.probed_alone() || self.probes.values().all(|t| !t.passes()))
            && self.floor.as_ref().is_none_or(FloorCheck::holds)
            && self
                .past_clip
                .as_ref()
                .is_none_or(FloorTest::no_more_than_its_share)
    }
}

/// The fewest readings a set's probes are judged on alone. An interval narrowed to 0.8 of its width holds 81.2% of normal
/// errors, and on 400 readings the band on the share inside leaves out 90% then 96 times in 100, on 300 only 88. Where a set
/// compares fewer, the two test sets are judged together, as
/// [ADR-409, the corrected readings' intervals](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0409-the-intervals-on-a-given-days-air.md) judges the readings corrected for the day's air.
pub const PROBE_LEAST: u64 = 400;

/// Whether `quantity`'s shares are fitted, and its interval tested, on `logger`'s logs.
///
/// The top acceleration's are on the AltOS-like logs alone. Its two parts are far apart: the high-range one's scale is off
/// by up to 10%, the inertial one's by up to 3%, and the bound is the same share of the reading for both. Fitted on the two
/// together, the interval held every truth on the second and as few as 7 in 10 on the first, and how many depended on the mix.
/// Fitted on the first, it holds what it states there and more than that on the second, the safe side (#1070), as
/// [`Check::others_hold`] asks. A real part worse than the first isn't covered: its truths would miss more often.
pub fn fitted_on(quantity: Quantity, logger: &str) -> bool {
    quantity != Quantity::TopAcceleration || logger == Profile::Altos.name()
}

/// `quantity`'s check over `flights`. The test, its probes and the errors are those of the logs its interval is fitted on
/// ([`fitted_on`]); the counts by logger are every logger's.
pub fn check(quantity: Quantity, flights: &[FlightSaid]) -> Check {
    let mut counts = Counts::default();
    let mut probes: BTreeMap<Probe, Counts> =
        Probe::ALL.iter().map(|&p| (p, Counts::default())).collect();
    let mut by_design: BTreeMap<String, Counts> = BTreeMap::new();
    let mut by_logger: BTreeMap<String, Counts> = BTreeMap::new();
    let mut by_air: BTreeMap<AirBand, Counts> = BTreeMap::new();
    let mut withheld: BTreeMap<Reason, u64> = BTreeMap::new();
    let mut others = Counts::default();
    let (mut unstated, mut starts_in_thrust) = (0, 0);
    let mut floors = 0;
    let mut absent = 0;
    let (mut whole_at_clip, mut whole_past_clip) = (0, 0);
    let mut error_sum = 0.0;
    let mut largest_error = 0.0_f64;
    for flight in flights {
        for (q, said) in &flight.said {
            if *q != quantity {
                continue;
            }
            match said {
                Said::Stated(c) => {
                    by_logger
                        .entry(flight.logger.to_owned())
                        .or_default()
                        .add(c.interval, c.truth);
                    if !fitted_on(quantity, flight.logger) {
                        others.add(c.interval, c.truth);
                        continue;
                    }
                    counts.add(c.interval, c.truth);
                    for (probe, counted) in &mut probes {
                        counted.add(probe.apply(c.interval), c.truth);
                    }
                    by_design
                        .entry(DESIGNS[flight.design].name.to_owned())
                        .or_default()
                        .add(c.interval, c.truth);
                    by_air
                        .entry(AirBand::of(flight.air_offset_k))
                        .or_default()
                        .add(c.interval, c.truth);
                    let error = c.reading - c.truth;
                    error_sum += error;
                    // `f64::max` would drop a NaN; a NaN, once in, stays.
                    if error.is_nan() || error.abs() > largest_error {
                        largest_error = error.abs();
                    }
                }
                Said::Floor(_) => floors += 1,
                Said::PastClip(_) => {}
                Said::WholeAtClip => whole_at_clip += 1,
                Said::WholePastClip => whole_past_clip += 1,
                Said::Unstated => unstated += 1,
                Said::StartsInThrust => starts_in_thrust += 1,
                Said::Absent => absent += 1,
                Said::Withheld(reason) => *withheld.entry(*reason).or_default() += 1,
            }
        }
    }
    Check {
        quantity,
        flights: flights.len() as u64,
        unstated,
        starts_in_thrust,
        floors,
        past_clip: {
            let (mut given, mut below) = (0, 0);
            for (q, said) in flights.iter().flat_map(|f| &f.said) {
                if let (true, Said::PastClip(floor)) = (*q == quantity, said) {
                    given += 1;
                    below += u64::from(floor.below(floor.low));
                }
            }
            (given > 0).then(|| FloorTest::of(given, below))
        },
        floor: FloorCheck::of(flights.iter().flat_map(|flight| {
            flight.said.iter().filter_map(move |(q, said)| match said {
                Said::Floor(floor) if *q == quantity => Some((flight.logger, flight.design, floor)),
                _ => None,
            })
        })),
        absent,
        whole_at_clip,
        whole_past_clip,
        withheld,
        test: Test::of(counts),
        probes: probes.into_iter().map(|(p, c)| (p, Test::of(c))).collect(),
        by_design,
        by_logger,
        others,
        by_air,
        mean_error: if counts.given == 0 {
            f64::NAN
        } else {
            error_sum / counts.given as f64
        },
        largest_error: if counts.given == 0 {
            f64::NAN
        } else {
            largest_error
        },
    }
}

/// `quantity`'s shares fitted again on `flights`, which should be [`Set::Calibration`](super::Set::Calibration)'s; `None`
/// when fewer than 20 state an interval or a share isn't a number.
pub fn fitted(quantity: Quantity, flights: &[FlightSaid]) -> Option<Shares> {
    let shares: Vec<f64> = flights
        .iter()
        .filter(|f| fitted_on(quantity, f.logger))
        .flat_map(|f| &f.said)
        .filter_map(|(q, said)| match said {
            Said::Stated(c) if *q == quantity => Some(c.share()),
            _ => None,
        })
        .collect();
    interval::fit(&shares)
}

/// Whether `quantity`'s low share on days in `band` is taken at Wilks's 95/95 rank
/// (`interval::fit_low_95_95`) and not the split-conformal one: the cold band's corrected apogee
/// height and descent rate, and the cold and middle bands' corrected top speed. The low share is the
/// flattering end, past which the truth lies above the interval. These are the four ends where, at
/// the split-conformal rank, more than 1 in 20 truths lay above the interval on test sets A and B
/// together: 17 of 292 for the first two (#1786), 19 of 365 for the middle band's top speed, once base drag and the
/// fins' force had moved the flights, and 5 of 85 for the cold band's, once the log reader had changed too
/// ([ADR-416, the cold band's flattering end](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0416-the-cold-bands-flattering-end-at-wilkss-95-95-rank.md), and its
/// amendments). The choice follows that
/// count and no property of a band's air: a flight's lapse error is drawn for its band,
/// not for the day's offset inside it ([`lapse_error_share`]), and every other end carries a
/// sampling spread of its own at its conformal rank. `cargo xtask synthetic` fails when more
/// than 1 in 20 truths lie above any of them on the two sets.
pub fn low_share_at_95_95(quantity: Quantity, band: AirBand) -> bool {
    match quantity {
        Quantity::ApogeeHeight | Quantity::DescentRate => band == AirBand::Cold,
        Quantity::TopSpeed => band != AirBand::Warm,
        _ => false,
    }
}

/// `quantity`'s shares fitted again on those of `flights` whose day lies in `band`
/// (`FlightSaid::day_offset_k`, the band their lapse was drawn for); `None` as [`fitted`], or
/// with fewer than 59 where [`low_share_at_95_95`] holds the low share. The
/// library picks by the offset the flyer's air gives, and within its reach of a band's edge
/// takes the wider of the two bands' ends (`BandShares::for_offset`). A flight's interval then
/// holds its own band's where the offset given lies within that reach of the day's.
pub fn fitted_in_band(quantity: Quantity, band: AirBand, flights: &[FlightSaid]) -> Option<Shares> {
    let shares: Vec<f64> = flights
        .iter()
        .filter(|f| AirBand::of(f.day_offset_k) == band)
        .flat_map(|f| &f.said)
        .filter_map(|(q, said)| match said {
            Said::Stated(c) if *q == quantity => Some(c.share()),
            _ => None,
        })
        .collect();
    if low_share_at_95_95(quantity, band) {
        interval::fit_low_95_95(&shares)
    } else {
        interval::fit(&shares)
    }
}

/// `quantity`'s floor shares fitted again on `flights`; `None` when fewer than 20 floors are read
/// or a share isn't a number.
pub fn fitted_floor(quantity: Quantity, flights: &[FlightSaid]) -> Option<FloorShares> {
    let shares: Vec<f64> = flights
        .iter()
        .flat_map(|f| &f.said)
        .filter_map(|(q, said)| match said {
            Said::Floor(floor) if *q == quantity => Some(floor.share()),
            _ => None,
        })
        .collect();
    interval::fit_floor(&shares)
}

/// `x` to three significant figures, as the library's shares are written.
pub fn three_figures(x: f64) -> f64 {
    if x == 0.0 || !x.is_finite() {
        return x;
    }
    let scale = 10f64.powi(2 - x.abs().log10().floor() as i32);
    (x * scale).round() / scale
}

/// A band of the day's air, K from the 1976 standard atmosphere. A barometric height is off by
/// about `ΔT/T` of itself, so the height's errors, and its misses, gather at the ends of the
/// synthetic flights' ±15 K: a warm day reads low, a cold one high.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AirBand {
    /// Colder than −10 K.
    Cold,
    /// From −10 K to +10 K.
    Middle,
    /// Warmer than +10 K.
    Warm,
}

impl AirBand {
    /// Every band, coldest first.
    pub const ALL: [Self; 3] = [Self::Cold, Self::Middle, Self::Warm];

    /// The band `offset_k` lies in.
    pub fn of(offset_k: f64) -> Self {
        if offset_k < -10.0 {
            Self::Cold
        } else if offset_k > 10.0 {
            Self::Warm
        } else {
            Self::Middle
        }
    }

    /// Its name in the report.
    pub fn name(self) -> &'static str {
        match self {
            Self::Cold => "colder than −10 K",
            Self::Middle => "−10 to +10 K",
            Self::Warm => "warmer than +10 K",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The cold band's rank is the order `hpr mc`'s 95/95 bound takes, at every count of flights
    /// to 2,500: two codes for one rule, Wilks's, summed two ways (the library's in logs, term by
    /// term; the Monte Carlo's by its binomial tail).
    #[test]
    fn the_wilks_rank_is_the_monte_carlos_95_95_order() {
        use hpr_analysis::statistics::{CountedQuantile, Distribution};
        use hpr_flightdata::readings::interval::wilks_rank;
        for n in 1..=2500_usize {
            let values = (1..=n).map(|i| i as f64).collect::<Vec<_>>();
            let bound = Distribution::new(values, n)
                .expect("a sample")
                .upper_95_95();
            let expected = wilks_rank(n).map(|rank| CountedQuantile::Value((n - rank + 1) as f64));
            assert_eq!(bound, expected, "{n} flights");
        }
    }

    /// The library's bands are the report's, at the band's edges too. A day further than the
    /// library's reach from an edge takes the shares of the band the fit and the check put it in
    /// ([`AirBand::of`]). Nearer, the offset given can't say which band the day is, and the
    /// library's shares hold the day's own band's whatever it reads: a flight at ±10 K lands in
    /// one band in the fit, and its interval holds that band's. The reach is the thermometer's
    /// error and 0.1 K for the pad's pressure altitude, 15 m of the standard's lapse.
    #[test]
    fn the_librarys_bands_are_the_reports() {
        use hpr_flightdata::readings::interval::KNOWN_AIR_EDGE_REACH_K;
        assert!((KNOWN_AIR_EDGE_REACH_K - (THERMOMETER_ERROR_K + 0.1)).abs() < 1e-12);
        assert!((15.0 * STANDARD_LAPSE_K_PER_M - 0.1).abs() < 0.003);
        let shares = hpr_flightdata::readings::interval::KNOWN_AIR_APOGEE_HEIGHT_SHARES;
        let of = |offset| match AirBand::of(offset) {
            AirBand::Cold => shares.cold,
            AirBand::Middle => shares.middle,
            AirBand::Warm => shares.warm,
        };
        for offset in [-14.0, -12.2, -7.8, 0.0, 7.8, 12.2, 14.0] {
            assert_eq!(shares.for_offset(offset), of(offset), "{offset}");
        }
        for day in [
            -10.000_001,
            -10.0,
            -9.999_999,
            0.0,
            9.999_999,
            10.0,
            10.000_001,
        ] {
            for error in [
                -2.09,
                -THERMOMETER_ERROR_K,
                -1.0,
                0.0,
                1.0,
                THERMOMETER_ERROR_K,
                2.09,
            ] {
                let given = shares.for_offset(day + error);
                let own = of(day);
                assert!(
                    given.low <= own.low && given.high >= own.high,
                    "{day} {error}"
                );
            }
        }
        // A day just colder than −10 K read as warmer than it: the middle band's own low share
        // is short of the cold band's, and the library gives the cold band's.
        assert!(shares.middle.low > shares.cold.low);
        assert_eq!(shares.for_offset(-9.5).low, shares.cold.low);
        assert_eq!(shares.for_offset(-9.5).high, shares.middle.high);
    }

    /// The lapse's draw is the soundings' quantile at its probability and height: their 1st,
    /// 5th, 50th, 95th and 99th percentiles exactly at those probabilities and the table's
    /// heights, afternoon below a half and late morning above.
    #[test]
    fn the_lapses_draw_is_the_soundings_quantile() {
        for (hour, h) in [(0.25, 0), (0.75, 1)] {
            for band in AirBand::ALL {
                for (k, height) in LAPSE_HEIGHTS_M.iter().enumerate() {
                    for (q, u) in LAPSE_PROBABILITIES.iter().enumerate() {
                        let drawn = lapse_error_share(band, hour, *u, *height);
                        let table = LAPSE_ERROR_PERCENT[h][band as usize][k][q] / 100.0;
                        assert!((drawn - table).abs() < 1e-12, "{band:?} {height} {u}");
                    }
                }
            }
        }
        // Between heights and probabilities, linearly; below the first height in proportion;
        // past the last, the last's.
        let at = |u, height| lapse_error_share(AirBand::Middle, 0.0, u, height);
        let mid = 0.5 * (at(0.5, 2_000.0) + at(0.5, 3_000.0));
        assert!((at(0.5, 2_500.0) - mid).abs() < 1e-12);
        assert!((at(0.5, 250.0) - 0.5 * at(0.5, 500.0)).abs() < 1e-12);
        assert_eq!(at(0.5, 0.0), 0.0);
        assert_eq!(at(0.5, 9_000.0), at(0.5, 6_000.0));
        assert!((at(0.275, 1_000.0) - 0.5 * (at(0.05, 1_000.0) + at(0.5, 1_000.0))).abs() < 1e-12);
        // Past the 1st and 99th percentiles, along the line through the last two.
        let slope = (at(0.05, 3_000.0) - at(0.01, 3_000.0)) / 0.04;
        assert!((at(0.0, 3_000.0) - (at(0.01, 3_000.0) - 0.01 * slope)).abs() < 1e-12);
    }

    /// A cold day's corrected heights read low, the flattering side for a waiver, and a warm
    /// afternoon's high: the draw keeps the soundings' sides, at its median and on most days.
    #[test]
    fn a_cold_days_corrected_heights_read_low_and_a_warm_afternoons_high() {
        let median = |band, hour| lapse_error_share(band, hour, 0.5, 3_000.0);
        assert!(median(AirBand::Cold, 0.0) < -0.02 && median(AirBand::Cold, 0.9) < -0.03);
        assert!(median(AirBand::Warm, 0.0) > 0.01);
        assert!(lapse_error_share(AirBand::Cold, 0.0, 0.95, 3_000.0) < 0.005);
        assert!(lapse_error_share(AirBand::Warm, 0.0, 0.05, 3_000.0) < 0.0);
    }

    /// The speed's draw is the soundings' quantile of a speed's error at its probability and
    /// height: exactly the table's at its probabilities and heights, the pad's among them, linear
    /// between, and the 6 km row's past it.
    #[test]
    fn the_speeds_draw_is_the_soundings_quantile_at_its_own_height() {
        for (hour, h) in [(0.25, 0), (0.75, 1)] {
            for band in AirBand::ALL {
                for (k, height) in LAPSE_SPEED_HEIGHTS_M.iter().enumerate() {
                    for (q, u) in LAPSE_PROBABILITIES.iter().enumerate() {
                        let drawn = lapse_speed_error_share(band, hour, *u, *height);
                        let table = LAPSE_SPEED_ERROR_PERCENT[h][band as usize][k][q] / 100.0;
                        assert!((drawn - table).abs() < 1e-12, "{band:?} {height} {u}");
                    }
                }
            }
        }
        // One figure of each band and hour, as the note prints it: the table's blocks in order.
        for (band, hour, height, percent) in [
            (AirBand::Cold, 0.25, 3_000.0, -4.25),
            (AirBand::Middle, 0.25, 500.0, 0.40),
            (AirBand::Warm, 0.25, 250.0, 0.31),
            (AirBand::Cold, 0.75, 1_000.0, -2.60),
            (AirBand::Middle, 0.75, 2_000.0, -1.18),
            (AirBand::Warm, 0.75, 6_000.0, 1.61),
        ] {
            let median = lapse_speed_error_share(band, hour, 0.5, height);
            assert!(
                (median - percent / 100.0).abs() < 1e-12,
                "{band:?} {hour} {height}"
            );
        }
        let at = |u, height| lapse_speed_error_share(AirBand::Warm, 0.0, u, height);
        let mid = 0.5 * (at(0.5, 100.0) + at(0.5, 250.0));
        assert!((at(0.5, 175.0) - mid).abs() < 1e-12);
        assert_eq!(at(0.5, -3.0), at(0.5, 0.0));
        assert_eq!(at(0.5, 9_000.0), at(0.5, 6_000.0));
        assert!((at(0.275, 500.0) - 0.5 * (at(0.05, 500.0) + at(0.5, 500.0))).abs() < 1e-12);
        let slope = (at(0.99, 250.0) - at(0.95, 250.0)) / 0.04;
        assert!((at(1.0, 250.0) - (at(0.99, 250.0) + 0.01 * slope)).abs() < 1e-12);
        // A height that isn't a number draws no number, and its reading then misses on both sides
        // (`an_interval_that_is_not_a_number_misses_both_ways`).
        assert!(at(0.5, f64::NAN).is_nan());
    }

    /// Which way the speed's draw errs. At the pad it is the air's moisture alone, which makes a
    /// corrected speed read low, the flattering side for a fin's margin, at every percentile in
    /// every band. At 250 m on a warm day its median and its 95th percentile are under the
    /// height's at apogees of 1, 2 and 3 km, so a top speed moved by the apogee's draw there
    /// would read too high against its truth.
    #[test]
    fn a_speeds_draw_reads_low_at_the_pad_and_under_the_apogees_on_a_warm_day() {
        for hour in [0.25, 0.75] {
            for band in AirBand::ALL {
                for u in LAPSE_PROBABILITIES {
                    let at_pad = lapse_speed_error_share(band, hour, u, 0.0);
                    assert!(at_pad < 0.0, "{band:?} {hour} {u}: {at_pad}");
                }
            }
            for u in [0.5, 0.95] {
                let speed = lapse_speed_error_share(AirBand::Warm, hour, u, 250.0);
                for apogee in [1_000.0, 2_000.0, 3_000.0] {
                    let height = lapse_error_share(AirBand::Warm, hour, u, apogee);
                    assert!(speed < height, "{hour} {u} {apogee}: {speed} {height}");
                }
            }
        }
        // The warm afternoon's median at 250 m, where a small rocket's motor burns out: +0.31%.
        let median = lapse_speed_error_share(AirBand::Warm, 0.0, 0.5, 250.0);
        assert!((median - 0.0031).abs() < 1e-12, "{median}");
    }

    /// A flight's corrected top speed is moved by the speed's draw at the height its top speed
    /// is flown at, and its corrected apogee height and descent rate by the height's draw at its
    /// apogee: each reading over the library's corrected value is one plus its own share. The
    /// top speeds a correction is stated for are flown low in the climb, under 700 m and under
    /// half their apogees.
    #[test]
    fn a_corrected_top_speed_takes_the_draw_at_its_own_height() {
        use super::super::designs::DesignFiles;
        use super::super::{Flyer, Set};
        let mut flyer = Flyer::new(DesignFiles::committed());
        let seed = Set::Tuning.seed();
        let stated = |said: &FlightSaid, quantity| {
            said.known_air.iter().find_map(|(q, s)| match s {
                Said::Stated(c) if *q == quantity => Some(*c),
                _ => None,
            })
        };
        let mut checked = 0;
        for index in 0..60 {
            let Ok(flight) = flyer.flight(Set::Tuning, index) else {
                continue;
            };
            let said = said(seed, index, &flight).unwrap();
            let (Some(speed), Some(height), Some(rate)) = (
                stated(&said, Quantity::TopSpeed),
                stated(&said, Quantity::ApogeeHeight),
                stated(&said, Quantity::DescentRate),
            ) else {
                continue;
            };
            let (given, lapse) = given_air(seed, index, &flight).unwrap();
            let truth = &flight.truth;
            let top_at = truth.at(truth.top_speed().1).unwrap().height_m - truth.pad_height_m;
            let apogee = truth.apogee_above_pad_m();
            assert!(
                0.0 < top_at && top_at < 700.0 && top_at < 0.5 * apogee,
                "{top_at} {apogee}"
            );
            let band = AirBand::of(lapse.offset_k);
            // One probability draws both shares, each the table's at its own height.
            let mut rng = SeededRng::for_stream(seed, &[index, GIVEN_AIR_KEY]);
            let (hour, u) = (rng.uniform(), rng.uniform());
            assert_eq!(
                lapse.speed_share,
                lapse_speed_error_share(band, hour, u, top_at),
                "{index}"
            );
            assert_eq!(
                lapse.height_share,
                lapse_error_share(band, hour, u, truth.apogee_above_pad_m()),
                "{index}"
            );
            assert_ne!(lapse.speed_share, lapse.height_share);
            let corrected = readings::known_air(&readings::read(&flight.log), given).unwrap();
            let read = |value| match value {
                Corrected::Read { value, .. } => value,
                Corrected::Uncorrected(why) => panic!("{index}: {why:?}"),
            };
            let over = |compared: Compared, value| compared.reading / read(value) - 1.0;
            assert!((over(speed, corrected.top_speed_m_s) - lapse.speed_share).abs() < 1e-12);
            assert!((over(height, corrected.apogee_height_m) - lapse.height_share).abs() < 1e-12);
            assert!((over(rate, corrected.descent_rate_m_s) - lapse.height_share).abs() < 1e-12);
            checked += 1;
        }
        assert!(checked >= 5, "{checked}");
    }

    /// The lapse is drawn for the band of the day's offset as the soundings' bands take it: the
    /// pad's true temperature less the standard's at the pad's pressure altitude, which is what
    /// the library reads from a true thermometer. The synthetic air's own offset is taken at a
    /// height, not at a pressure, and differs from it. The offset the library reads from the
    /// flyer's air lies within the library's reach of the day's on these flights, so its shares
    /// about a band's edge hold the day's band's. One flight at least has its own offset in one
    /// band and its day's at the pad in the next (flight 30: colder than −10 K, and not): its
    /// lapse is the day's band's.
    #[test]
    fn the_lapse_is_drawn_for_the_band_of_the_days_offset_at_the_pad() {
        use super::super::designs::DesignFiles;
        use super::super::{Flyer, Set};
        use hpr_flightdata::readings::interval::KNOWN_AIR_EDGE_REACH_K;
        let mut flyer = Flyer::new(DesignFiles::committed());
        let seed = Set::Tuning.seed();
        let (mut checked, mut apart, mut split) = (0, 0, 0);
        for index in 0..60 {
            let Ok(flight) = flyer.flight(Set::Tuning, index) else {
                continue;
            };
            let truth = &flight.truth;
            let (given, lapse) = given_air(seed, index, &flight).unwrap();
            let mut rng = SeededRng::for_stream(seed, &[index, GIVEN_AIR_KEY]);
            let (hour, u) = (rng.uniform(), rng.uniform());
            let drawn = |band| lapse_error_share(band, hour, u, truth.apogee_above_pad_m());
            assert_eq!(
                lapse.height_share,
                drawn(AirBand::of(lapse.offset_k)),
                "{index}"
            );
            let own = AirBand::of(truth.temperature_offset_k);
            if own != AirBand::of(lapse.offset_k) {
                assert_ne!(lapse.height_share, drawn(own), "{index}");
                // The two offsets lie either side of one edge, within a kelvin of each other.
                assert!(
                    (lapse.offset_k - truth.temperature_offset_k).abs() < 1.0,
                    "{index}"
                );
                split += 1;
            }
            let read = readings::read(&flight.log);
            let pad_temperature_k = truth
                .air()
                .unwrap()
                .sample(truth.site_elevation_m + truth.pad_height_m)
                .unwrap()
                .air
                .temperature_k;
            let exact = GivenAir {
                pad_temperature_k,
                pad_pressure_pa: Some(truth.pressure_pa(0.0).unwrap()),
            };
            let Ok(true_thermometer) = readings::known_air(&read, exact) else {
                continue;
            };
            // A log's own pad pressure is a sensor's: its pressure altitude lies within 15 m
            // of the pad's, 0.1 K of the standard's lapse.
            assert!(
                (true_thermometer.offset_k - lapse.offset_k).abs() < 0.1,
                "{index}: {} {}",
                true_thermometer.offset_k,
                lapse.offset_k
            );
            let flyers = readings::known_air(&read, given).unwrap();
            assert!(
                (flyers.offset_k - lapse.offset_k).abs() < KNOWN_AIR_EDGE_REACH_K,
                "{index}: {} {}",
                flyers.offset_k,
                lapse.offset_k
            );
            assert_eq!(
                said(seed, index, &flight).unwrap().day_offset_k,
                lapse.offset_k
            );
            if (lapse.offset_k - truth.temperature_offset_k).abs() > 0.2 {
                apart += 1;
            }
            checked += 1;
        }
        assert!(checked >= 30, "{checked}");
        assert!(apart >= 5, "{apart}");
        assert!(split >= 1, "{split}");
    }

    /// The four ends ADR-416 and its amendments name take their low share at Wilks's rank, on their
    /// band's flights, and no other end does: with 100 shares the 2nd lowest, not the 5th.
    #[test]
    fn four_low_shares_are_at_the_95_95_rank() {
        for quantity in KNOWN_AIR {
            for (band, day_offset_k) in [
                (AirBand::Cold, -12.0),
                (AirBand::Middle, 0.0),
                (AirBand::Warm, 12.0),
            ] {
                let flights: Vec<FlightSaid> = (0..100_u32)
                    .map(|index| FlightSaid {
                        index: u64::from(index),
                        design: 0,
                        logger: "pnut",
                        kept_s: 2.0,
                        air_offset_k: day_offset_k,
                        said: vec![(
                            quantity,
                            Said::Stated(Compared {
                                reading: 1.0 + f64::from(index),
                                bound: 1.0,
                                interval: Interval {
                                    low: 0.0,
                                    high: 1.0,
                                },
                                truth: 0.0,
                            }),
                        )],
                        known_air: Vec::new(),
                        day_offset_k,
                    })
                    .collect();
                let farther = matches!(
                    (quantity, band),
                    (
                        Quantity::ApogeeHeight | Quantity::DescentRate,
                        AirBand::Cold
                    ) | (Quantity::TopSpeed, AirBand::Cold | AirBand::Middle)
                );
                let fitted = fitted_in_band(quantity, band, &flights).unwrap();
                assert_eq!(
                    (fitted.low, fitted.high),
                    (if farther { 2.0 } else { 5.0 }, 96.0),
                    "{quantity:?} {band:?}"
                );
            }
        }
    }

    /// A corrected reading is fitted and counted in the band of its day's offset at the pad,
    /// not in the synthetic air's own: 60 flights whose day is colder than −10 K and whose
    /// synthetic air is not fit the cold band's shares and no other's, and the check counts
    /// them in the cold band. The cold band's apogee height takes its low share at Wilks's
    /// 95/95 rank, which 58 flights can't give and 59 can (ADR-416): 58 of them fit none.
    #[test]
    fn a_corrected_reading_is_fitted_and_counted_in_its_days_band() {
        let flights: Vec<FlightSaid> = (0..60_u32)
            .map(|index| FlightSaid {
                index: u64::from(index),
                design: 0,
                logger: "pnut",
                air_offset_k: -9.9,
                said: Vec::new(),
                known_air: vec![(
                    Quantity::ApogeeHeight,
                    Said::Stated(Compared {
                        reading: 100.0 + f64::from(index),
                        bound: 10.0,
                        interval: Interval {
                            low: 90.0,
                            high: 130.0,
                        },
                        truth: 100.0,
                    }),
                )],
                day_offset_k: -10.1,
                kept_s: 2.0,
            })
            .collect();
        let known: Vec<FlightSaid> = flights.iter().map(FlightSaid::with_known_air).collect();
        assert!(fitted_in_band(Quantity::ApogeeHeight, AirBand::Cold, &known).is_some());
        assert!(fitted_in_band(Quantity::ApogeeHeight, AirBand::Middle, &known).is_none());
        assert!(fitted_in_band(Quantity::ApogeeHeight, AirBand::Cold, &known[..59]).is_some());
        assert!(fitted_in_band(Quantity::ApogeeHeight, AirBand::Cold, &known[..58]).is_none());
        let by_air = check(Quantity::ApogeeHeight, &known).by_air;
        assert_eq!(by_air.keys().copied().collect::<Vec<_>>(), [AirBand::Cold]);
        assert_eq!(by_air[&AirBand::Cold].given, 60);
        // The readings as the log said them keep the synthetic air's band.
        assert!(
            flights
                .iter()
                .all(|f| AirBand::of(f.air_offset_k) == AirBand::Middle)
        );
    }

    fn compared(truth: f64) -> Said {
        Said::Stated(Compared {
            reading: 0.0,
            bound: 1.0,
            interval: Interval {
                low: -Z_90,
                high: Z_90,
            },
            truth,
        })
    }

    /// 1,000 flights whose truths sit at the standard normal's quantiles about a reading of 0
    /// with the interval ±`Z_90`: exactly what a correct 90% interval sees.
    fn normal_flights() -> Vec<FlightSaid> {
        (0..1000)
            .map(|k| {
                let p = (k as f64 + 0.5) / 1000.0;
                FlightSaid {
                    known_air: Vec::new(),
                    day_offset_k: f64::NAN,
                    kept_s: 2.0,
                    index: k,
                    design: (k % 10) as usize,
                    logger: "altos",
                    air_offset_k: 0.0,
                    said: vec![(Quantity::ApogeeHeight, compared(normal_quantile(p)))],
                }
            })
            .collect()
    }

    /// The standard normal's quantile by bisection on its distribution, `½ erfc(−x/√2)`.
    fn normal_quantile(p: f64) -> f64 {
        let cdf = |x: f64| 0.5 * erfc(-x / std::f64::consts::SQRT_2);
        let (mut lo, mut hi) = (-10.0, 10.0);
        for _ in 0..200 {
            let mid = 0.5 * (lo + hi);
            if cdf(mid) < p {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        0.5 * (lo + hi)
    }

    /// `erfc` by its Chebyshev fit, fractional error below 1.2e-7 everywhere (W. H. Press et al.,
    /// *Numerical Recipes in C*, 2nd ed., 1992, §6.2, `erfcc`).
    fn erfc(x: f64) -> f64 {
        let z = x.abs();
        let t = 2.0 / (2.0 + z);
        let ans = t
            * (-z * z - 1.265_512_23
                + t * (1.000_023_68
                    + t * (0.374_091_96
                        + t * (0.096_784_18
                            + t * (-0.186_288_06
                                + t * (0.278_868_07
                                    + t * (-1.135_203_98
                                        + t * (1.488_515_87
                                            + t * (-0.822_152_23 + t * 0.170_872_77)))))))))
                .exp();
        if x >= 0.0 { ans } else { 2.0 - ans }
    }

    #[test]
    fn a_correct_interval_passes_and_every_probe_fails() {
        let flights = normal_flights();
        let check = check(Quantity::ApogeeHeight, &flights);
        assert_eq!(check.test.counts.given, 1000);
        assert_eq!(check.test.counts.below, 50);
        assert_eq!(check.test.counts.above, 50);
        assert!(check.test.passes());
        for (probe, test) in &check.probes {
            assert!(!test.passes(), "{probe:?}: {:?}", test.counts);
        }
        assert!(check.holds());
        assert_eq!(check.by_design.len(), 10);
        assert!(check.mean_error.abs() < 1e-3, "{}", check.mean_error);
        // The farthest of the 1,000 points is the 0.05% one.
        let farthest = normal_quantile(0.0005)
            .abs()
            .max(normal_quantile(0.9995).abs());
        assert_eq!(check.largest_error, farthest);
        // The narrowed probe holds about 81%, the widened about 96%, and the shifted one misses
        // above about 26% of the time.
        let narrowed = check.probes[&Probe::Narrowed].counts;
        assert!(
            (185..=195).contains(&(narrowed.below + narrowed.above)),
            "{narrowed:?}"
        );
        let widened = check.probes[&Probe::Widened].counts;
        assert!(
            (35..=45).contains(&(widened.below + widened.above)),
            "{widened:?}"
        );
        let shifted = check.probes[&Probe::ShiftedDown].counts;
        assert!((255..=265).contains(&shifted.above), "{shifted:?}");
    }

    /// The top acceleration's interval is fitted and tested on the part that can miss it: the other's logs, which none
    /// miss, neither narrow it nor make up its count. Every logger is still counted by name.
    #[test]
    fn a_top_acceleration_is_judged_on_the_part_that_can_miss_it() {
        let mut flights = normal_flights();
        for (k, flight) in flights.iter_mut().enumerate() {
            let said = flight.said[0].1;
            flight.said = vec![(Quantity::TopAcceleration, said)];
            flight.logger = Profile::Altos.name();
            // Four in ten are the other part's, each read exactly, so inside its interval.
            if k % 5 < 2 {
                flight.logger = Profile::Imu500.name();
                if let Said::Stated(c) = &mut flight.said[0].1 {
                    c.truth = c.reading;
                }
            }
        }
        let of = |logger: &str| -> Vec<FlightSaid> {
            let own = flights.iter().filter(|f| f.logger == logger);
            own.cloned().collect()
        };
        let (altos, imu) = (of(Profile::Altos.name()), of(Profile::Imu500.name()));
        assert_eq!((altos.len(), imu.len()), (600, 400));
        let quantity = Quantity::TopAcceleration;
        assert_eq!(fitted(quantity, &flights), fitted(quantity, &altos));
        assert!(fitted(quantity, &imu).is_none());
        let (both, alone) = (check(quantity, &flights), check(quantity, &altos));
        assert_eq!(both.test, alone.test);
        assert_eq!(both.probes, alone.probes);
        assert_eq!(both.largest_error, alone.largest_error);
        assert_eq!(both.by_logger[Profile::Altos.name()].given, 600);
        assert_eq!(both.by_logger[Profile::Imu500.name()].given, 400);
        // The other part's readings are still asked to miss no more than the interval states.
        assert_eq!((both.others.given, both.others.inside), (400, 400));
        assert_eq!(alone.others, Counts::default());
        assert!(both.others_hold() && alone.others_hold());
        let others = |below: u64, above: u64| {
            let mut made = both.clone();
            made.others = Counts {
                given: 400,
                below,
                inside: 400 - below - above,
                above,
            };
            made.others_hold()
        };
        assert!(others(20, 20) && !others(21, 0) && !others(0, 21));
        // No other reading leaves a logger out.
        for quantity in STATED {
            for profile in Profile::ALL {
                let left_out = quantity == Quantity::TopAcceleration && profile != Profile::Altos;
                assert_eq!(fitted_on(quantity, profile.name()), !left_out);
            }
        }
    }

    /// A set with too few readings to fail a narrowed interval isn't asked to, but its own test still must pass.
    #[test]
    fn a_small_sets_probes_are_not_judged_alone() {
        let few = |given: u64| {
            let mut made = check(Quantity::ApogeeHeight, &normal_flights());
            made.test.counts.given = given;
            for test in made.probes.values_mut() {
                *test = made.test;
            }
            made
        };
        assert!(few(PROBE_LEAST - 1).holds());
        assert!(!few(PROBE_LEAST).holds());
        let mut fails = few(PROBE_LEAST - 1);
        fails.test = check(Quantity::ApogeeHeight, &normal_flights()).probes[&Probe::Narrowed];
        fails.test.counts.given = PROBE_LEAST - 1;
        assert!(!fails.holds());
    }

    #[test]
    fn a_one_sided_miss_fails_on_its_own_tail() {
        // Shift every truth up by 0.3: the inside count stays near 90%, the tails don't.
        let mut flights = normal_flights();
        for f in &mut flights {
            if let (_, Said::Stated(c)) = &mut f.said[0] {
                c.truth += 0.3;
            }
        }
        let check = check(Quantity::ApogeeHeight, &flights);
        assert!(!check.test.passes(), "{:?}", check.test.counts);
        assert!(!check.test.above.holds(MISS_SHARE));
        assert!(!check.test.below.holds(MISS_SHARE));
    }

    /// The test read one way: an interval that holds 90% passes it as it passes the test, one made
    /// wider passes it and fails the test, and one narrowed, or missing on one side only, fails
    /// both, as no reading compared does.
    #[test]
    fn an_interval_wider_on_purpose_holds_at_least_90_percent() {
        let normal = check(Quantity::ApogeeHeight, &normal_flights());
        assert!(normal.test.passes() && normal.test.holds_at_least());
        let wide = normal.probes[&Probe::Widened];
        assert!(!wide.passes() && wide.holds_at_least(), "{wide:?}");
        for probe in [Probe::Narrowed, Probe::ShiftedDown] {
            let test = normal.probes[&probe];
            assert!(!test.passes() && !test.holds_at_least(), "{test:?}");
        }
        // One tail too many, with nine in ten or more inside: 8 of 100 below and none above pass, as
        // the band on 8 reaches down to 5%; 16 don't, and neither do 16 above.
        let counts = |below, above| {
            Test::of(Counts {
                given: 100,
                below,
                inside: 100 - below - above,
                above,
            })
        };
        assert!(counts(8, 0).holds_at_least());
        // Nine in ten or more must be inside too, whatever the tails: 75 of 1,086 on each side is within
        // what a true 5% gives, and both together aren't.
        let both = Test::of(Counts {
            given: 1_086,
            below: 75,
            inside: 936,
            above: 75,
        });
        assert!(both.below.low <= 0.05 && both.above.low <= 0.05 && !both.holds_at_least());
        assert!(!counts(16, 0).holds_at_least() && !counts(0, 16).holds_at_least());
        assert!(!Test::of(Counts::default()).holds_at_least());
    }

    #[test]
    fn a_truth_that_is_not_a_number_leaves_no_error_scale() {
        let mut flights = normal_flights();
        flights[3].said = vec![(Quantity::ApogeeHeight, compared(f64::NAN))];
        let check = check(Quantity::ApogeeHeight, &flights);
        assert!(check.mean_error.is_nan());
        assert!(check.largest_error.is_nan(), "{}", check.largest_error);
    }

    #[test]
    fn a_truth_that_is_not_a_number_misses_both_ways() {
        let mut counts = Counts::default();
        counts.add(
            Interval {
                low: 0.0,
                high: 1.0,
            },
            f64::NAN,
        );
        assert_eq!(
            (counts.given, counts.below, counts.inside, counts.above),
            (1, 1, 0, 1)
        );
        counts.add(
            Interval {
                low: 0.0,
                high: 1.0,
            },
            1.0,
        );
        assert_eq!(counts.inside, 1);
    }

    /// An interval with an end that isn't a number holds no truth: it misses on that end's side,
    /// and on both where neither end is one, as a reading moved by a draw that isn't a number is.
    #[test]
    fn an_interval_that_is_not_a_number_misses_both_ways() {
        let nan = f64::NAN;
        let mut counts = Counts::default();
        counts.add(
            Interval {
                low: nan,
                high: nan,
            },
            0.5,
        );
        assert_eq!(
            (counts.given, counts.below, counts.inside, counts.above),
            (1, 1, 0, 1)
        );
        counts.add(
            Interval {
                low: nan,
                high: 1.0,
            },
            0.5,
        );
        counts.add(
            Interval {
                low: 0.0,
                high: nan,
            },
            0.5,
        );
        assert_eq!(
            (counts.given, counts.below, counts.inside, counts.above),
            (3, 2, 0, 2)
        );
        // Through the check, as a corrected top speed whose height isn't a number comes: its
        // share isn't one, so neither is its reading or its interval.
        let off = 1.0 + lapse_speed_error_share(AirBand::Middle, 0.25, 0.5, nan);
        let flights = vec![FlightSaid {
            known_air: Vec::new(),
            day_offset_k: nan,
            kept_s: 2.0,
            index: 0,
            design: 0,
            logger: "altos",
            air_offset_k: 0.0,
            said: vec![(
                Quantity::TopSpeed,
                Said::Stated(Compared {
                    reading: 80.0 * off,
                    bound: 20.0,
                    interval: Interval {
                        low: 76.0 * off,
                        high: 81.0 * off,
                    },
                    truth: 79.0,
                }),
            )],
        }];
        let check = check(Quantity::TopSpeed, &flights);
        let c = check.test.counts;
        assert_eq!((c.given, c.below, c.inside, c.above), (1, 1, 0, 1));
        for test in check.probes.values() {
            assert_eq!(
                (test.counts.below, test.counts.inside, test.counts.above),
                (1, 0, 1)
            );
        }
    }

    /// Withheld by its own rule: the top speed past its transonic mark, a burnout taken from it,
    /// a top acceleration where the log has no accelerometer, what a file that keeps too little of the pad can't show,
    /// and what a logger's slow descent can't; no reading for another reason. [`FIT_HZ`] is the reader's own fit,
    /// five samples in a second.
    #[test]
    fn a_reading_withheld_by_rule_is_named() {
        #[expect(clippy::cast_precision_loss, reason = "five")]
        let needs_hz = (readings::SPEED_MIN_SAMPLES - 1) as f64 / readings::DESCENT_WINDOW_S;
        assert_eq!(FIT_HZ, needs_hz);
        let whole = FileLimits {
            kept_rows: 40.0,
            in_the_climb: false,
            slowest_hz: 20.0,
        };
        // A file short of everything a file can be.
        let poor = FileLimits {
            kept_rows: -6.0,
            in_the_climb: true,
            slowest_hz: 2.0,
        };
        for (quantity, reason) in [
            (Quantity::TopSpeed, Reason::Transonic),
            (Quantity::Burnout, Reason::Transonic),
            (Quantity::TopAcceleration, Reason::NoAccelerometer),
        ] {
            assert!(withheld_by_rule(quantity, reason, whole), "{quantity:?}");
        }
        let pad_of = |kept_rows: f64| FileLimits { kept_rows, ..whole };
        // The landing, and what is read from the fall to it.
        let down = [
            Quantity::Landing,
            Quantity::DescentRate,
            Quantity::DrogueRate,
            Quantity::MainOpening,
            Quantity::MainRate,
        ];
        // What each limit excuses, and that no reading is excused for another reason, however poor the file.
        let excused = |quantity: Quantity, reason: Reason| match reason {
            Reason::Transonic => matches!(quantity, Quantity::TopSpeed | Quantity::Burnout),
            Reason::NoAccelerometer | Reason::GravityUnstated => {
                quantity == Quantity::TopAcceleration
            }
            Reason::ShortPad => matches!(
                quantity,
                Quantity::Liftoff | Quantity::FlightTime | Quantity::TopSpeed | Quantity::Burnout
            ),
            Reason::SampledTooSlowly | Reason::TrackGap => matches!(
                quantity,
                Quantity::DrogueRate | Quantity::MainOpening | Quantity::MainRate
            ),
            Reason::EndsBeforeLanding => down.contains(&quantity),
            _ => false,
        };
        for quantity in STATED {
            for reason in Reason::ALL.iter().copied() {
                assert_eq!(
                    withheld_by_rule(quantity, reason, poor),
                    excused(quantity, reason),
                    "{quantity:?} {reason:?}"
                );
            }
            // Under one row of the pad, a file may start in the thrust.
            let thrust = |kept_rows: f64| pad_of(kept_rows).starts_in_the_thrust();
            assert!(thrust(-6.0) && thrust(0.9) && !thrust(1.0));
            assert!(!withheld_by_rule(
                quantity,
                Reason::GravityUnstated,
                pad_of(1.0)
            ));
            // Each limit excuses its own readings alone: a file that keeps three rows of its pad has a liftoff to
            // lose, one that starts by launch a top speed, and one of 4 samples a second a canopy's rate.
            let by =
                |limits: FileLimits, reason: Reason| withheld_by_rule(quantity, reason, limits);
            let pad = pad_of;
            let timed = matches!(quantity, Quantity::Liftoff | Quantity::FlightTime);
            assert_eq!(by(pad(2.9), Reason::ShortPad), timed, "{quantity:?}");
            assert!(!by(pad(3.0), Reason::ShortPad), "{quantity:?}");
            let climb = FileLimits {
                in_the_climb: true,
                ..whole
            };
            let sped = matches!(quantity, Quantity::TopSpeed | Quantity::Burnout);
            assert_eq!(by(climb, Reason::ShortPad), sped || timed, "{quantity:?}");
            // A file that starts by launch shows where its pad is, so its landing is there to lose.
            let ends = Reason::EndsBeforeLanding;
            assert_eq!(by(climb, ends), down.contains(&quantity), "{quantity:?}");
            assert!(!by(pad(-6.0), ends), "{quantity:?}");
            let slow = FileLimits {
                slowest_hz: FIT_HZ,
                ..poor
            };
            for reason in [Reason::SampledTooSlowly, Reason::TrackGap] {
                assert!(!by(slow, reason), "{quantity:?}");
            }
        }
        // The limits are the logger's own.
        let of = |logger: &'static str| {
            let limits = FlightSaid {
                logger,
                ..normal_floors()[0].clone()
            }
            .limits();
            (limits.in_the_climb, limits.slowest_hz)
        };
        assert_eq!(of("rrc3"), (true, 20.0));
        assert_eq!(of("eggtimer"), (false, 2.0));
        assert_eq!(of("altos"), (false, 10.0));
        assert_eq!(of("no such logger"), (false, f64::INFINITY));
    }

    /// 1,000 floors whose errors sit at the standard normal's quantiles: `reading − truth` from
    /// −3 to +3 about −1.645, the lower end at the 5% tail, its standard error 1.
    fn normal_floors() -> Vec<FlightSaid> {
        (0..1000)
            .map(|k| {
                let p = (k as f64 + 0.5) / 1000.0;
                FlightSaid {
                    known_air: Vec::new(),
                    day_offset_k: f64::NAN,
                    kept_s: 2.0,
                    index: k,
                    design: 0,
                    logger: if k % 2 == 0 { "altos" } else { "rrc3" },
                    air_offset_k: 0.0,
                    said: vec![(
                        Quantity::Burnout,
                        Said::Floor(ComparedFloor {
                            reading: 0.0,
                            bound: 1.0,
                            low: -Z_90,
                            standard_error: 1.0,
                            truth: normal_quantile(p),
                        }),
                    )],
                }
            })
            .collect()
    }

    #[test]
    fn a_correct_floor_passes_on_its_lower_tail_and_its_probes_fail() {
        let check = check(Quantity::Burnout, &normal_floors());
        assert_eq!(check.floors, 1000);
        // A floor isn't compared as an interval is.
        assert_eq!(check.test.counts.given, 0);
        let floor = check.floor.as_ref().unwrap();
        assert_eq!((floor.test.given, floor.test.below), (1000, 50));
        assert!(floor.test.passes());
        assert!(floor.holds());
        // Raised one standard error: about 26% below. Lowered two: about 0.1%.
        let raised = floor.probes[&FloorProbe::Raised];
        assert!((250..=270).contains(&raised.below), "{raised:?}");
        assert!(!raised.passes());
        let lowered = floor.probes[&FloorProbe::Lowered];
        assert!(lowered.below <= 3, "{lowered:?}");
        assert!(!lowered.passes());
        assert_eq!(floor.by_logger["altos"].0, 500);
        assert_eq!(floor.by_design[DESIGNS[0].name].0, 1000);
    }

    #[test]
    fn a_floor_missing_too_often_or_too_rarely_fails() {
        for (shift, tail) in [(-1.0, "too often"), (2.0, "too rarely")] {
            let mut flights = normal_floors();
            for f in &mut flights {
                if let (_, Said::Floor(c)) = &mut f.said[0] {
                    // Higher truths leave fewer below the lower end.
                    c.truth += shift;
                }
            }
            let floor = check(Quantity::Burnout, &flights).floor.unwrap();
            assert!(!floor.test.passes(), "{tail}: {:?}", floor.test);
            assert!(!floor.holds(), "{tail}");
        }
    }

    #[test]
    fn a_floors_truth_that_is_not_a_number_counts_below() {
        let mut flights = normal_floors();
        if let (_, Said::Floor(c)) = &mut flights[500].said[0] {
            c.truth = f64::NAN;
        }
        let floor = check(Quantity::Burnout, &flights).floor.unwrap();
        assert_eq!(floor.test.below, 51);
        // No normal quantile of the 1,000 lies as low as the lowered end: only the NaN does.
        assert_eq!(floor.probes[&FloorProbe::Lowered].below, 1);
    }

    /// Tops past the clip are checked apart: never fitted, and failing only by missing more than
    /// their share. All 200 missing fails; none missing doesn't.
    #[test]
    fn tops_past_the_clip_may_miss_less_than_their_share_but_not_more() {
        let past = |truth: f64| -> Vec<FlightSaid> {
            (0..200)
                .map(|k| FlightSaid {
                    known_air: Vec::new(),
                    day_offset_k: f64::NAN,
                    kept_s: 2.0,
                    index: k,
                    design: 0,
                    logger: "altos",
                    air_offset_k: 0.0,
                    said: vec![(
                        Quantity::TopAcceleration,
                        Said::PastClip(ComparedFloor {
                            reading: 0.0,
                            bound: 1.0,
                            low: 0.0,
                            standard_error: 1.0,
                            truth,
                        }),
                    )],
                })
                .collect()
        };
        let none = check(Quantity::TopAcceleration, &past(1.0));
        let test = none.past_clip.unwrap();
        assert_eq!((test.given, test.below), (200, 0));
        assert!(test.no_more_than_its_share());
        assert!(fitted_floor(Quantity::TopAcceleration, &past(1.0)).is_none());
        let all = check(Quantity::TopAcceleration, &past(-1.0));
        let test = all.past_clip.unwrap();
        assert!(!test.no_more_than_its_share(), "{test:?}");
        // Exactly its share: the band reaches 5% from both sides, and that doesn't fail.
        let mut some = past(1.0);
        for flight in &mut some[..10] {
            flight.said = past(-1.0)[0].said.clone();
        }
        let test = check(Quantity::TopAcceleration, &some).past_clip.unwrap();
        assert_eq!(test.below, 10);
        assert!(test.band.low < MISS_SHARE && test.band.high > MISS_SHARE);
        assert!(test.no_more_than_its_share(), "{test:?}");
    }

    #[test]
    fn a_flight_with_no_canopy_to_read_is_counted_apart() {
        let flights = vec![FlightSaid {
            known_air: Vec::new(),
            day_offset_k: f64::NAN,
            kept_s: 2.0,
            index: 0,
            design: 0,
            logger: "altos",
            air_offset_k: 0.0,
            said: vec![(Quantity::DrogueRate, Said::Absent)],
        }];
        let check = check(Quantity::DrogueRate, &flights);
        assert_eq!((check.absent, check.test.counts.given), (1, 0));
        assert!(check.withheld.is_empty());
    }

    /// A top lands wherever the reader can call it clipped and the part may not have clipped: for
    /// the IMU's ±3% from 0.9345 to 1.031 of the clip, for the AltOS part's ±10% from 0.875 to
    /// 1.111, evenly, and at another place on each set's flight.
    #[test]
    fn a_top_lands_wherever_the_reader_can_call_it_clipped() {
        let reach = 1.0 - 0.3 / 8.0;
        for (scale, least, most) in [
            (0.03, reach / 1.03, 1.0 / 0.97),
            (0.10, reach / 1.1, 1.0 / 0.9),
        ] {
            let ratios: Vec<f64> = (0..1000)
                .map(|k| top_over_clip(2_026_102_900, k, scale))
                .collect();
            assert!(ratios.iter().all(|r| (least..most).contains(r)));
            let tenth = least + 0.1 * (most - least);
            let lowest = ratios.iter().filter(|r| **r < tenth).count();
            assert!((98..=102).contains(&lowest), "{lowest}");
        }
        // No two sets' flights share a place, nor one set's its neighbor's a flight on.
        let (a, b) = (2_026_101_701, 2_026_101_702);
        assert_ne!(top_over_clip(a, 7, 0.03), top_over_clip(b, 7, 0.03));
        assert_ne!(top_over_clip(a, 8, 0.03), top_over_clip(b, 7, 0.03));
        // The reader's threshold reaches the window's bottom with the gain and bias at their
        // limits. Only sample noise and the reader's two steps of slack reach under that, by
        // about 1% of the clip at most.
        let read = reach / 1.03 * 1.03 * 8.0 + ACCEL_BIAS_G;
        assert!((read - (8.0 - GRAVITY_TOLERANCE_G)).abs() < 1e-9, "{read}");
    }

    /// Scaled near the clip, a flight's log reads a floor whose truth the fitted lower end is
    /// measured against; with its top as flown, past the clip, the same.
    #[test]
    fn a_flight_says_its_top_accelerations_floors_from_clipping_logs() {
        use super::super::designs::DesignFiles;
        use super::super::{Flyer, Set};
        let mut flyer = Flyer::new(DesignFiles::committed());
        let range = LOWER_RANGE_G * STANDARD_GRAVITY_MPS2;
        // Past 1.2 times the clip, and with its scaled top read as a floor, as most are.
        let (index, flight, said) = (0..120)
            .filter_map(|k| flyer.flight(Set::Tuning, k).ok().map(|f| (k, f)))
            .filter(|(_, f)| {
                f.draw.logger.profile.accelerometer_range_m_s2().is_some()
                    && top_specific_force(f) > 1.2 * range
            })
            .map(|(k, f)| {
                let said = said(Set::Tuning.seed(), k, &f).unwrap();
                (k, f, said)
            })
            .find(|(_, _, s)| s.said.iter().any(|(_, x)| matches!(x, Said::Floor(_))))
            .unwrap();
        let tops: Vec<&Said> = said
            .said
            .iter()
            .filter(|(q, _)| *q == Quantity::TopAcceleration)
            .map(|(_, s)| s)
            .collect();
        // Its own log's reading, whole, then the floor near the clip and the floor as flown.
        assert!(matches!(tops[0], Said::Stated(_)), "{tops:?}");
        let Said::Floor(at_clip) = tops[1] else {
            panic!("{tops:?}");
        };
        let scale = flight.draw.logger.profile.accelerometer_scale().unwrap();
        assert_eq!(
            at_clip.truth,
            range * top_over_clip(Set::Tuning.seed(), index, scale)
        );
        assert!((at_clip.reading - range).abs() < 0.2 * range, "{at_clip:?}");
        let Said::PastClip(past) = tops[2] else {
            panic!("{tops:?}");
        };
        let top = top_specific_force(&flight);
        assert_eq!(past.truth, top);
        assert!(past.reading < top, "{past:?}");
        assert!(past.low < past.reading, "{past:?}");
    }

    #[test]
    fn floors_and_withheld_readings_are_counted_apart() {
        let flights = vec![
            FlightSaid {
                known_air: Vec::new(),
                day_offset_k: f64::NAN,
                kept_s: 2.0,
                index: 0,
                design: 0,
                logger: "altos",
                air_offset_k: 0.0,
                said: vec![(Quantity::ApogeeHeight, Said::Unstated)],
            },
            FlightSaid {
                known_air: Vec::new(),
                day_offset_k: f64::NAN,
                kept_s: 2.0,
                index: 1,
                design: 0,
                logger: "altos",
                air_offset_k: 0.0,
                said: vec![(Quantity::ApogeeHeight, Said::Withheld(Reason::NoClimb))],
            },
        ];
        let check = check(Quantity::ApogeeHeight, &flights);
        assert_eq!(
            (check.flights, check.unstated, check.test.counts.given),
            (2, 1, 0)
        );
        assert_eq!(check.withheld[&Reason::NoClimb], 1);
        // No reading compared: nothing to pass on.
        assert!(!check.test.passes());
    }

    #[test]
    fn the_fit_reads_the_errors_as_shares_of_the_bound() {
        let flights: Vec<FlightSaid> = (0..199)
            .map(|k| FlightSaid {
                known_air: Vec::new(),
                day_offset_k: f64::NAN,
                kept_s: 2.0,
                index: k,
                design: 0,
                logger: "altos",
                air_offset_k: 0.0,
                said: vec![(
                    Quantity::ApogeeHeight,
                    Said::Stated(Compared {
                        reading: k as f64,
                        bound: 2.0,
                        interval: Interval {
                            low: 0.0,
                            high: 1.0,
                        },
                        truth: 0.0,
                    }),
                )],
            })
            .collect();
        // Shares 0, 0.5, …, 99: n = 199, the 10th from each end.
        let fitted = fitted(Quantity::ApogeeHeight, &flights).unwrap();
        assert_eq!((fitted.low, fitted.high), (4.5, 94.5));
        assert!(fitted_none_below_twenty());
    }

    fn fitted_none_below_twenty() -> bool {
        fitted(Quantity::ApogeeTime, &[]).is_none()
    }

    #[test]
    fn three_figures_rounds_as_the_library_writes() {
        assert_eq!(three_figures(0.612_49), 0.612);
        assert_eq!(three_figures(-0.000_123_56), -0.000_124);
        assert_eq!(three_figures(12_345.0), 12_300.0);
        assert_eq!(three_figures(0.0), 0.0);
    }
}
