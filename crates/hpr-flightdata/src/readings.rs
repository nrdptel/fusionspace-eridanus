//! The readings taken from a flight log on its own: liftoff, apogee, the top speed, the top
//! acceleration, burnout, landing, the flight time and the descent under each canopy, with no
//! design file and no simulation.
//!
//! Each is a [`Reading`]: a value with where it came from, how it was read and the bound its error
//! stays within, or [`Reading::Withheld`] with the reason the log can't support it. A reading is
//! never guessed at; one the log can't support is left out and says why.
//!
//! **The track.** Every reading of a height or a time but the accelerometer's comes from one
//! height track, the first of
//! these the log holds ([`Source`]): the logger's own barometric altitude (the record's primary
//! track); a pressure, turned into a height by the 1976 standard atmosphere, as every logger
//! documented does it (`docs/research/altimeter-height-formulas.md`); a barometric altitude kept
//! in a channel, above the pad or above sea level; or a GNSS receiver's altitude. A GNSS track
//! gives no reading: a receiver's filter lags a climb and overshoots its top, and its fix drops
//! out at liftoff ([`Reason::ReceiverLag`], [`Reason::ReceiverDropout`]).
//!
//! **Method.** The track is first filtered by a running median over [`MEDIAN_WINDOW_S`]
//! ([`crate::filter::running_median`]), which takes out the pressure pulse an ejection charge
//! punches into a barometric trace. Then:
//!
//! - the **climb** is the first filtered sample twice [`LIFTOFF_ALLOWANCE_M`] and the track's step
//!   above where the log starts: the allowance is the most the pad's noise lifts the filtered
//!   track, from below at the start or from above at the climb. One or two of the log's first three
//!   samples that stand more than that rise and three times the noise above the second lowest of
//!   the samples after them are bad, unless the track stays at their level again before a top well above it,
//!   and the readings leave them out. Others can look like the pad or the climb, so no reading rests
//!   on one or two of the three: the pad is placed without them too, and how far off they may leave
//!   it enters its error, or withholds the readings (#1103);
//! - the **pad** is the median of the samples to the last within half that of the start before the
//!   climb, or of the last rest before the climb where the track falls to it and it lies more than
//!   the rise from the start, the gap entering the pad's error (#1158). A rocket that leaves the pad
//!   at [`LIFTOFF_ACCELERATION_M_S2`] or more climbs no more than one and a half times that rise
//!   while the filtered track stays near its start, the pad's noise at both ends counted (#773). So
//!   how long it stays bounds the rocket's speed, and with it how far up it may already be. How
//!   high the stay's median may then stand above the pad enters the bounds. Where the climb could
//!   pass the allowance, or the stay may be a coast's, the pad is short ([`Reason::ShortPad`]) on a
//!   track with a zero, the logger's own or one only a mapping's or a column's word vouches for: it
//!   reads its heights from that zero, whose possible error enters the bounds. An RRC3's zero is usually in
//!   the climb, so its pad is placed below that by its maker's rule ([`crate::rrc3`]). Any other track reads
//!   from its samples, and is withheld where they may be a coast's or may leave the pad further off
//!   than the rest of the apogee's bound. A track that is above the pad only by a word must start
//!   within [`PAD_ZERO_M`] of its zero;
//! - **liftoff** is the last sample before apogee within the pad's allowance: how far the filtered
//!   pad strays from its median, at least [`LIFTOFF_ALLOWANCE_M`], and a step;
//! - **apogee** is the filtered track's highest value, at the middle of the run of samples that
//!   hold it (the track's step leaves a peak flat for a few samples), unless that top isn't a
//!   coast's ([`Reason::DisturbedTop`]): the track falls below a peak in the last
//!   [`COAST_CHECK_S`] and climbs back to it, or climbs into the top faster than a coast slowing
//!   at twice gravity and falls from it faster than a body at rest there ([`SPIKE_CHECK_S`]), as a
//!   charge's transient does; or, where the log slows down by its top, lies past where the coast
//!   its faster samples show could end, by more than its own bound or [`COAST_CHECK_S`]. Short of that, how far past
//!   goes in its bounds and those of each rate read from it;
//! - the **top speed** is the highest least-squares slope of the filtered track over
//!   [`SPEED_WINDOW_S`] from liftoff to apogee: a speed HPR Sim derives, withheld where the
//!   barometer's port may read the transonic flow ([`TRANSONIC_SPEED_M_S`]) and refused as
//!   Debrief refuses one ([`IMPLAUSIBLE_SPEED_M_S`], [`ASCENT_NOISE_FRACTION`]);
//! - **landing** is the first sample after apogee back within the pad's allowance, at least
//!   [`LANDING_HEIGHT_M`], that stays under it and [`LANDED_CEILING_M`]'s margin for
//!   [`LANDED_FOR_S`], and no sooner, give or take a sample, than a fall from rest in vacuum would
//!   lose that height, `√(2h/g)`: drag only slows a fall;
//! - the **flight time** is landing's time less liftoff's;
//! - the **descent under each canopy** is read back from landing, as Debrief reads it: the main's
//!   rate near the ground, the run of samples back from landing that stays near it, and its first
//!   sample the main's opening; the drogue's leg from apogee to there, if the descent before it
//!   fell fast enough to tell it apart ([`Descent`], [`Opening`], [M7.2c][m7-2c]);
//! - the **top acceleration** and **burnout** come from an accelerometer along the rocket's axis
//!   ([`MaxAcceleration`], [`Burnout`]), burnout as a floor from the top speed's time where the
//!   log has none; a log with no accelerometer gives no top acceleration, as differencing a height
//!   twice turns its step into spikes of many g.
//!
//! Before any reading, a log must be sampled no slower than [`MAX_INTERVAL_S`] and in steps no
//! coarser than [`MAX_STEP_M`] (or [`MAX_PRESSURE_STEP_PA`]), the range the bounds were checked
//! over, on a clock that increases ([`Reason::ClockOutOfOrder`]); and its climb must lose more than
//! its noise and step in the [`COAST_CHECK_S`] before its top, as a coast does and as a clock in
//! the wrong unit, such as milliseconds read as seconds, can't.
//!
//! **Gaps.** That rate is the log's median interval, which says nothing of one hole in a fast log:
//! samples lost, blank cells, or a clock that jumped. A reading a gap in the heights could have
//! moved past its bound is withheld ([`Reason::TrackGap`]); a shorter gap's share goes in the bound
//! and the interval ([the page][page], *A gap in the heights*). A sensor that stays at one height
//! through the top, at the end of its range or stuck, counts as a gap ([ADR-461]). A log that slows before its
//! top has its median's window there set by the rate there. And a main whose last seconds fall
//! faster than its rate and bound allow is withheld ([`Reason::LandsFaster`]).
//!
//! **Bounds.** Each reading states the bound its error stays within: the sum of the terms
//! [`docs/physics/log-readings.md`][page] lists, each from the noise model of HPR Sim's synthetic
//! flights ([ADR-280] §3) or measured on the log itself. Most of an apogee's bound is the day's
//! air: a logger converts pressure by the standard atmosphere, so a day [`AIR_TEMPERATURE_SPREAD_K`]
//! off standard moves its heights by up to [`TEMPERATURE_SHARE`] of themselves. On the synthetic
//! flights' tuning set, logged at every rate and step from 500 to half a sample a second and from
//! no step to 100 Pa, their accelerometers at 500, 100 and 20 Hz, and started as loggers that
//! record from launch start, from 0.3 s before liftoff to 0.5 s after it, every reading given
//! stayed within its bound (`cargo xtask synthetic`).
//!
//! The landing's thresholds and the least climb, [`LIFTOFF_HEIGHT_M`], are Debrief's
//! (`lib/analyze/index.ts`, MIT, the project owner's own), set on its corpus of flight logs rather
//! than taken from a published source; the running median in place of Debrief's Hampel filter,
//! the climb's mark, the pad and its error, the liftoff allowance, the derived speed and the
//! bounds are HPR Sim's ([ADR-281]); so are burnout's method and the canopies' and the top
//! acceleration's bounds ([ADR-283]).
//!
//! [page]: https://hpr.fusionspace.co/physics/log-readings.html
//! [ADR-280]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0280-m7-2-in-seven-the-synthetic-flights-first.md
//! [ADR-281]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0281-readings-on-every-logger.md
//! [ADR-461]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0461-a-stopped-sensor-and-a-slowing-log.md
//! [ADR-283]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0283-the-rest-of-the-readings.md
//! [m7-2c]: https://hpr.fusionspace.co/decisions-and-roadmap.html#m7-2c

use hpr_atmos::Ussa76;
use hpr_core::gravity::STANDARD_GRAVITY_MPS2;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::iter::StepBy;
use std::ops::Range;

use crate::filter::{median, running_median};
use crate::log::{Channel, FlightLog, LogFormat, Quantity};
use crate::rrc3;

mod accelerometer;
mod canopies;
mod gaps;
pub mod interval;

use gaps::{Clock, Gap};

pub use accelerometer::{SYNTHETIC_COLUMN, SYNTHETIC_LOWER_RANGE_COLUMN};
pub use interval::Interval;

/// The running median's span, s: 0.3 s, Debrief's despiking window. Debrief runs a Hampel filter
/// over it ([`crate::filter::hampel`], threshold 4); HPR Sim takes the plain median (threshold 0). On
/// the public Pnut log Debrief ships, the ejection charge's pulse peaks at 1,028 ft, against the
/// 1,009 ft apogee the logger states. The samples around the pulse, a dip before it and a lasting
/// drop after it, widen its window's spread until the Hampel filter keeps it, and an apogee read
/// after it is the pulse. After the median it reads 1,010 ft. The median removes any pulse up to
/// half its window wide, and reads a noise-free peak bent by gravity alone no more than
/// [`peak_bound_m`] low, 0.077 m at 20 Hz. The Pnut numbers are checked only where the log has been
/// fetched into `refs/` (it isn't committed); CI checks an invented log of the same shape.
pub const MEDIAN_WINDOW_S: f64 = 0.3;
/// The most samples either side of its center the running median takes: the [`MEDIAN_WINDOW_S`]
/// window at over 6 kHz, far faster than [`MIN_INTERVAL_S`] lets a log be read.
pub const MAX_MEDIAN_HALF_WINDOW: usize = 1000;
/// The fastest a log may be sampled, s: the fastest rate the bounds were checked at on the
/// synthetic flights' tuning set, 500 samples a second, above which the readings are withheld
/// ([`Reason::SampledTooFast`]). A clock a part in a thousand faster, as a logger's rounding of
/// its own clock may be, still reads.
pub const MIN_INTERVAL_S: f64 = 0.002;
/// The fastest a rocket is taken to leave the pad, m/s²: 100 g. A log that leaves it faster held the pad's height for a
/// while. HPR Sim's choice: over 0.2 s it adds 196 m/s.
const FASTEST_BOOST_M_S2: f64 = 100.0 * STANDARD_GRAVITY_MPS2;
/// The slowest a log may be sampled, s: the slowest rate the bounds were checked at on the
/// synthetic flights' tuning set, half a sample a second, below which the readings are withheld
/// ([`Reason::SampledTooSlowly`]). It is about twice a radio's telemetry interval, and a
/// millisecond clock read as seconds is slower at any rate under 500 samples a second.
pub const MAX_INTERVAL_S: f64 = 2.0;
/// The coarsest step a height track may have, m: the coarsest checked on the tuning set, above
/// the 8.8 m steps of the coarsest altitude track the readers read (MARSA's).
pub const MAX_STEP_M: f64 = 10.0;
/// The coarsest step a pressure track may have, Pa: the coarsest checked on the tuning set, above
/// the 92 Pa steps of the coarsest pressure track the readers read (an ARTS2's raw counts).
pub const MAX_PRESSURE_STEP_PA: f64 = 100.0;
/// The climb above the pad that marks a flight, m (Debrief's 3 m).
pub const LIFTOFF_HEIGHT_M: f64 = 3.0;
/// The least the filtered track may sit above the pad and still be on it, m: four times the
/// synthetic flights' fast correlated barometer noise (0.5 m, [ADR-280] §3), HPR Sim's choice.
/// Where the pad's own samples reach further, the allowance is their reach. Liftoff read at half a
/// foot above the pad, as before the readings were taken on every logger, came up to 6 s early on a
/// noisy 500 Hz barometer, the noise lifting the pad's last samples above it; with the pad's reach
/// measured but the allowance at 1 m, 6.8 s early at half a sample a second on one tuning flight,
/// against a 4.5 s bound, the noise moving the pad's last sample past the reach of the two before;
/// at 2 m, never.
///
/// [ADR-280]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0280-m7-2-in-seven-the-synthetic-flights-first.md
pub const LIFTOFF_ALLOWANCE_M: f64 = 2.0;
/// The least mean acceleration a rocket leaves the pad with over its first meters, m/s², which
/// sets how long it takes to climb out of the pad's noise and so how late liftoff can be read:
/// twice gravity, as the safety codes' 3:1 thrust to weight leaves on the motor's average thrust
/// (NAR's high-power code: liftoff weight no more than a third of the certified average thrust;
/// Tripoli's: below 3:1 only with an active stability system). The tuning set's slowest rocket
/// averages 30 m/s² over its first 5 m. A rocket slower off the pad is read later than the bound,
/// and may already be further up, when a log starts, than its pad's error allows.
pub const LIFTOFF_ACCELERATION_M_S2: f64 = 2.0 * STANDARD_GRAVITY_MPS2;
/// How close to the pad the altitude must come to mark landing, m (Debrief's 2 m).
pub const LANDING_HEIGHT_M: f64 = 2.0;
/// The height above the pad the altitude must then stay under, m (Debrief's 5 m)…
pub const LANDED_CEILING_M: f64 = 5.0;
/// …and for how long, s (Debrief's 1 s).
pub const LANDED_FOR_S: f64 = 1.0;
/// How far above the ground the logger may sit on the pad, m: it lands lower than it started by
/// as much, so its landing is read early by the time that height takes. HPR Sim's choice, a tall
/// rocket's electronics bay on a rail.
pub const PAD_ABOVE_GROUND_M: f64 = 3.0;
/// A top speed above this is refused, m/s (Debrief's ceiling).
pub const IMPLAUSIBLE_SPEED_M_S: f64 = 4000.0;
/// A top speed is refused when the climb's most negative speed is more than this share of it: a
/// trace swinging that far has no usable sign (Debrief's 20%).
pub const ASCENT_NOISE_FRACTION: f64 = 0.2;
/// The span of the least-squares fit the top speed is the slope of, s: HPR Sim's choice, long
/// enough to average the barometer's correlated noise down to a few meters a second, short enough
/// to keep most of the speed's peak.
pub const SPEED_WINDOW_S: f64 = 0.5;
/// The fewest samples the fit may take: the top speed is withheld on a log sampled slower than
/// [`SPEED_WINDOW_S`] over this less one.
pub const SPEED_MIN_SAMPLES: usize = 5;
/// The Mach number from which a barometer's port may read the transonic flow over the nose: the
/// ogive-cylinder's pressure coefficient behind its shoulder jumps between Mach 0.9 and 1.0
/// (`docs/research/altimeter-mach-error.md` §1–2), and on the tuning set a speed derived from it
/// was off by up to 850 m/s from Mach 0.9. HPR Sim's margin below it.
pub const TRANSONIC_MACH: f64 = 0.8;
/// The top speed at or above which it is withheld ([`Reason::Transonic`]), m/s:
/// [`TRANSONIC_MACH`] times the speed of sound in the coldest air the bounds allow below 20 km, the
/// standard atmosphere's 216.65 K less [`AIR_TEMPERATURE_SPREAD_K`]: `0.8 √(1.4 · 287.05 ·
/// 201.65)` = 227.7 m/s.
pub const TRANSONIC_SPEED_M_S: f64 = 227.736_107_633_374_67;
/// The pressure coefficient a port one caliber behind the nose's shoulder reads below Mach 0.9,
/// its size: the ogive-cylinder's measured −0.02 (`altimeter-mach-error.md` §1–2), the largest
/// the synthetic flights draw. A climb's dynamic pressure rises with its speed, so the port's
/// error lifts a speed derived while the rocket accelerates.
pub const PORT_PRESSURE_COEFFICIENT: f64 = 0.02;
/// How far the day's air may be from the 1976 standard atmosphere for the bounds to hold, K: the
/// synthetic flights' range ([ADR-280] §2). Where the log's temperature at the pad lies further
/// off and the log gives the pad's height above sea level, [`Readings::day_air`] says so, with the
/// share the day may move a reading by (#1259).
///
/// [ADR-280]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0280-m7-2-in-seven-the-synthetic-flights-first.md
pub const AIR_TEMPERATURE_SPREAD_K: f64 = 15.0;
/// The share of a barometric height its error from the day's air can reach: a height read by the
/// standard atmosphere is `T_std/T` of the true one over the layer it spans (the hypsometric
/// equation), so off by `ΔT/T_std` at most, `T_std` no colder than the standard atmosphere's
/// 216.65 K below 20 km: 15/216.65 = 6.9%. About 0.35% a kelvin near the ground.
pub const TEMPERATURE_SHARE: f64 = AIR_TEMPERATURE_SPREAD_K / 216.65;
/// A barometer's gain after its pad zero, a share of the pressure's change from the pad: an
/// MS5607's, the widest of the synthetic flights' parts ([ADR-280] §3). It is a margin, not a row of the
/// datasheet, whose ±1.0 mbar at 0–50 °C and ±2.5 mbar at −20–85 °C, each over 300–1100 mbar, are
/// gains of ±0.125% and ±0.3125% (an inference). A smaller one would narrow every bound that takes it
/// ([ADR-483]). It is the share of a height the gain moves only at
/// the pad: higher up the share grows, [`barometer_gain_share`], and the readings' bounds take
/// that. The smoother's air prior still carries it as a flat scale, which falls short higher up
/// (#1752).
///
/// [ADR-280]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0280-m7-2-in-seven-the-synthetic-flights-first.md
/// [ADR-483]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0483-synthetic-loggers-written-like-their-families-files.md
pub const BAROMETER_GAIN: f64 = 0.0025;
/// The pressure scale height `R T/g₀` at the 1976 standard atmosphere's coldest below 20 km,
/// 216.65 K, m: 6,341.6 m, the least over the heights the standard reads below 20 km.
pub const BAROMETER_SCALE_HEIGHT_M: f64 =
    hpr_atmos::ussa76::DRY_AIR_GAS_CONSTANT_J_PER_KG_K * 216.65 / STANDARD_GRAVITY_MPS2;

/// The share of a height read off the pad that a barometer's gain [`BAROMETER_GAIN`] can move it
/// by, at a height `h` read above the pad, m: `G (e^x − 1)/x` with `x = h/H`, `H` the
/// [`BAROMETER_SCALE_HEIGHT_M`] (#1741). It is `G` at the pad and grows with the height.
///
/// A gain `G` scales the pressure's change from the pad, `p_pad − p`. A height read by the
/// standard atmosphere moves by that change times `dh/dp = −H(p)/p`, so by
/// `G (p_pad/p − 1) H(p)`, `H(p)` the standard's scale height where `p` is read. A height is read
/// on the standard's scale whatever the day's air, so `p_pad/p = exp(∫dz/H)` over the height
/// read. The standard is no warmer higher up below 20 km, so `H` over the climb is no smaller than
/// at its top, and `∫dz/H ≤ h/H(top)`; `H (e^{h/H} − 1)` falls as `H` grows, and `H(top)` is no
/// smaller than at 216.65 K: the error is at most `G H (e^{h/H} − 1)` with this `H`. The
/// hypsometric equation; U.S. Standard Atmosphere, 1976 (NOAA-S/T 76-1562), eqs. 33a and 33b.
/// The argument needs a top no more than 20 km above sea level, as [`TEMPERATURE_SHARE`] does;
/// above it the standard warms and the bound is unchecked. The synthetic MS5607's gain, which is
/// on the pressure's change, is held under it at pads from 0 to 3,000 m and days 15 K either side
/// of the standard, up to 15 km above the pad (to 11 km above sea level on the RRC3's troposphere
/// formula), in `hpr_forensics`'s synthetic logger test
/// `the_ms5607_gain_stays_within_the_readings_growing_share_of_the_height`. With the pad at sea
/// level it prints 0.26% of the height 1 km up, 0.29% to 0.30% at 3 km and 0.41% to 0.45% at
/// 9 km, against 0.27%, 0.32% and 0.53% to 0.58% here, and the flat 0.25% this replaces.
#[must_use]
pub fn barometer_gain_share(height_m: f64) -> f64 {
    let x = height_m.abs() / BAROMETER_SCALE_HEIGHT_M;
    // (e^x − 1)/x, taken as its limit 1 at the pad; exp_m1 keeps it exact for small x. A height
    // that isn't a number gives none, and an infinite one an infinite share.
    let growth = if x == 0.0 {
        1.0
    } else if x.is_infinite() {
        x
    } else {
        x.exp_m1() / x
    };
    BAROMETER_GAIN * growth
}

/// How fast a barometer's gain error grows with the height read, at a height `h` read above the
/// pad, m per m: `G e^{h/H}`, the slope of [`barometer_gain_share`]'s error `G H (e^{h/H} − 1)`
/// (#1741). A speed read off the heights is off by this share of itself, and a leg of the descent
/// by this share, at its top, of the height it loses, as the slope grows with the height.
#[must_use]
pub fn barometer_gain_slope(height_m: f64) -> f64 {
    BAROMETER_GAIN * (height_m.abs() / BAROMETER_SCALE_HEIGHT_M).exp()
}
/// The barometer's noise at a reading, m: what the fast and slow correlated noise, the part's
/// white noise, the pad's own median and the port's error at apogee's sideways speed add to a
/// height read off the filtered track, tuned on the tuning set.
pub const NOISE_M: f64 = 3.0;
/// The most a barometer's drift moves a height in a second, m: the synthetic flights' fastest
/// drift, 3 Pa in 30 s ([ADR-280] §3), at the density of air 5 km up (0.74 kg/m³).
///
/// [ADR-280]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0280-m7-2-in-seven-the-synthetic-flights-first.md
pub const DRIFT_M_PER_S: f64 = 0.015;
/// What the barometer's noise adds to a derived speed, m/s, tuned on the tuning set.
pub const SPEED_NOISE_M_S: f64 = 5.0;
/// How far the speed must rise to its peak to show that a log that starts in the air starts before
/// that peak, m/s: the noise of three fits. HPR Sim's choice.
const CLIMB_RISE_M_S: f64 = 3.0 * SPEED_NOISE_M_S;
/// How long before its top the track is checked, s. A coast loses `g t²/2` in the last `t` before
/// its top, 78 m in 4 s, gravity slowing it and drag only adding, and a flight whose motor burns
/// into those 4 s less; a track on a clock read a thousand times too slow, as milliseconds read as
/// seconds, loses about 80 µm, so a track must lose more than twice its noise and step. And a
/// coast doesn't fall and rise again: a track that falls more than that after a peak in those 4 s
/// and then climbs to its top has a top that isn't the coast's ([`Reason::DisturbedTop`]).
pub const COAST_CHECK_S: f64 = 4.0;
/// How long either side of its top the track is checked for a spike, s: a second, or two samples
/// of a slower track. A coast slowing at gravity and drag climbs no more than `g Δ²` in its last
/// Δ, and nothing falls from its top faster than gravity pulls it, so a track that climbs into
/// its top and falls from it faster than both holds a spike there ([`Reason::DisturbedTop`]), as
/// a breakup's in a public Blue Raven log does, 1.2 km over the coast. A parachute open before
/// apogee breaks only the first, a charge that lifts the bay's pressure at the top only the
/// second, and their tops are read.
pub const SPIKE_CHECK_S: f64 = 1.0;
/// The window a coast's speed is fitted over where a log slows down by its top, s. Gravity bends the track, but the slope
/// over a window centered on a sample is the speed there whatever the bend, so twice [`SPEED_WINDOW_S`] costs nothing and takes
/// the noise down by a factor of 2.8. The least of many fits stands, so noise in them would end the coast too soon.
const COAST_FIT_S: f64 = 1.0;
/// The fastest the day's pressure changes in the ordinary run of weather, Pa an hour: the
/// National Weather Service's *pressure rising (falling) rapidly*, 0.06 inHg an hour or more
/// (its glossary; the threshold of METAR's `PRESRR` and `PRESFR` remarks).
pub const RAPID_PRESSURE_CHANGE_PA_PER_H: f64 = 0.06 * 3386.389;
/// How far from its zero a track whose heights are above the pad only by a mapping's or a column's
/// word may start and still be taken as a height above the pad, m: a logger zeroes on the pad, and
/// its zero moves by the weather and its noise before launch. An hour on the pad at
/// [`RAPID_PRESSURE_CHANGE_PA_PER_H`], at sea level's standard density, then [`NOISE_M`]: `203.2 /
/// (1.225 · 9.807) + 3` = 19.9 m. The hour is HPR Sim's choice. A track that starts further off is
/// withheld as [`Reason::StartsOffThePad`], as an altitude above sea level a column mapping calls
/// one above the ground reads (#646).
pub const PAD_ZERO_M: f64 =
    RAPID_PRESSURE_CHANGE_PA_PER_H / (1.225 * STANDARD_GRAVITY_MPS2) + NOISE_M;

/// The axial accelerometer's scale error, a share of its reading: the ADXL375's ±10% sensitivity
/// ([ADR-280] §3, the datasheet's p. 3), the widest of the parts the synthetic flights' loggers
/// model.
///
/// That ±10% is a share of the truth, `r = (1 + s) f`, so a part's error is `s/(1 + s)` of its
/// reading: 0.091 for a part 10% high, 0.111 for one 10% low. A tenth of the reading covers a
/// part up to 9.1% low, the flattering side for a load ([#1829], which
/// [`ReadingsIssue::ScaleShare`] names on every top acceleration).
///
/// [#1829]: https://github.com/nrdptel/fusionspace-eridanus/issues/1829
/// [ADR-280]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0280-m7-2-in-seven-the-synthetic-flights-first.md
pub const ACCEL_SCALE_SHARE: f64 = 0.10;
/// Its residual bias after the pad's zero, m/s²: the synthetic flights' 0.05 g, the top of the
/// 10–50 mg the sensor-noise note calls a guess, as no source states one.
pub const ACCEL_BIAS_M_S2: f64 = 0.05 * STANDARD_GRAVITY_MPS2;
/// The most a rail stands from vertical, degrees: the NAR's and Tripoli's high-power safety
/// codes allow 20° (the NAR's model rocket code allows 30°). A logger that zeroes its
/// accelerometer on the pad takes out `g cos θ`, so standard gravity put back is off by up to
/// `g (1 − cos 20°)`, 0.06 g.
pub const RAIL_TILT_DEG: f64 = 20.0;
/// The longest interval between an accelerometer's samples over a burn
/// ([`MaxAcceleration::burn_interval_s`]) at which its highest sample is taken to hold the motor's
/// peak, s: 100 samples a second, less 5% for a clock that runs slow and for a few samples lost.
/// Sampled slower, the top acceleration is a floor ([`MaxAcceleration::is_floor`]).
///
/// A thrust curve's peak can be shorter than the time between two samples, and the jump to the
/// samples beside the highest then says nothing of it. Of the 924 bundled motors with a curve, 607
/// peak within 5% of the peak thrust their ThrustCurve.org record states. Flown at 100 samples a
/// second from 64 even starting phases, none of the 607 reads its top outside the bound in more than
/// one log of ten; at 75, 4 do, at 50, 10 and at 20, 35 (`hpr-forensics`' test
/// `a_motors_peak_is_held_from_100_samples_a_second`). Inside the 5%, from 95 to 99 samples a second,
/// one can, AeroTech's H999N, in up to 14% of its logs.
pub const PEAK_INTERVAL_S: f64 = 0.0105;
/// How near 1 g, or 0, an accelerometer's pad must read, or its coast to apogee 0 or −1 g, to
/// settle whether gravity is in its readings, g: a 20° rail's 0.06 g, a part's zero offset and the
/// small drag near apogee, HPR Sim's choice. Also how far below its part's range a top
/// acceleration is taken as clipped, with two steps.
pub const GRAVITY_TOLERANCE_G: f64 = 0.25;
/// The noise bound on one accelerometer sample, in its measured σ: five, which a normal noise
/// passes, either way, about once in 1.7 million samples.
pub const ACCEL_NOISE_SIGMAS: f64 = 5.0;
/// The span the accelerometer's trace is averaged over to find burnout, s: `2h + 1` samples, `h`
/// half the span in intervals, rounded half away from zero, a tie that a clock's float times leave
/// a hair short included, so 27 at 500 Hz, 7 at 100 Hz and 3 at 20 Hz.
pub const BURNOUT_MEAN_S: f64 = 0.05;
/// How far a coast's drag must ease before a lower reading no longer bears on burnout: the averaged
/// trace back to this share of its least. If that least was a coast's, the rocket has then lost about
/// 30% of its speed, at one drag coefficient. If it was a thrust's held just under the drag, a small
/// easing gets there, and the thrust's last fall is missed. A choice, not a measurement: a second
/// least before it widens burnout's bound, and one after it is taken for the coast's.
pub const COAST_EASED_SHARE: f64 = 0.5;
/// The span either side of the top acceleration its noise is measured over, s.
pub const NOISE_SPAN_S: f64 = 0.5;
/// The window of the Hampel filter the accelerometer's trace is cleaned with before the thrust's
/// start and end and burnout are found on it, s: a spike narrower than half of it, a charge's
/// shock or one bad sample, is taken out, while a step or a steady run, as the thrust's rise and
/// fall are, is kept as it was. HPR Sim's choice; the top is still read off the samples.
pub const SPIKE_WINDOW_S: f64 = 0.1;
/// The Hampel filter's threshold, in robust standard deviations of its window (R. K. Pearson et
/// al., *The Class of Generalized Hampel Filters*, EUSIPCO 2015, §2, `t`): five, as
/// [`ACCEL_NOISE_SIGMAS`] holds the noise, so it takes out what noise alone reaches about once
/// in 1.7 million samples. HPR Sim's choice.
pub const SPIKE_THRESHOLD: f64 = 5.0;
/// The least time a burn holds the cleaned accelerometer trace past
/// [`LIFTOFF_ACCELERATION_M_S2`], s: a span that holds there for less is taken for a shock, a
/// canopy's or a charge's, or a knock, not a burn, unless no span holds that long, when the first
/// is the burn, a short one. Measured once, when the rule was chosen, on the sample logs: of the
/// spans after the first, every one that started within 3 s of apogee held for at most 0.47 s,
/// and every longer one started more than 3 s before it; nothing beside those logs says which of
/// the longer ones are burns. HPR Sim's choice
/// ([#789](https://github.com/nrdptel/fusionspace-eridanus/issues/789)).
pub const BURN_LEAST_S: f64 = 0.5;
/// The least samples of an accelerometer's pad, or its coast, that settle its gravity.
pub const PAD_MIN_SAMPLES: usize = 3;
/// The span of the coast before apogee's earliest time whose median reading settles an
/// accelerometer's gravity, s: near apogee a rocket falls freely but for a drag its slow speed
/// makes small, so a part that holds gravity reads about 0 and one that takes it out about −1 g.
pub const COAST_SPAN_S: f64 = 1.0;
/// A top acceleration held flat over this many samples is clipped: Debrief's.
pub const FLAT_TOP_SAMPLES: usize = 4;
/// Or over this long, s, if that is more samples: Debrief's.
pub const FLAT_TOP_S: f64 = 0.05;
/// Flat: within this share of the top, Debrief's.
pub const FLAT_TOP_SHARE: f64 = 0.003;
/// Or within this, m/s², if that is more: Debrief's.
pub const FLAT_TOP_M_S2: f64 = 0.25;
/// The span of the least-squares fit of the descent's rate, s: a canopy's rate changes slowly,
/// so a fit twice the climb's averages the noise down; it needs [`SPEED_MIN_SAMPLES`], so a log
/// sampled slower than every 0.25 s gives no canopy's rate.
pub const DESCENT_WINDOW_S: f64 = 1.0;
/// The steps of the track a fit of the descent's rate holds at the least: a fit across one step
/// reads a spike, and one across four is off by about a quarter of the rate, which the run's
/// [`MAIN_TOLERANCE_SHARE`] leaves room for. HPR Sim's choice.
pub const DESCENT_FIT_STEPS: f64 = 4.0;
/// The longest fit of the descent's rate, s: a track whose steps need more is too coarse to tell
/// the main's opening by. HPR Sim's choice.
pub const DESCENT_WINDOW_MAX_S: f64 = 10.0;
/// The main's rate is the median over this long before landing, or the fit's span if that is
/// longer, s: Debrief's.
pub const DESCENT_TAIL_S: f64 = 2.0;
/// Its last half is left out, s; and a main opening sooner than this after apogee is none:
/// Debrief's.
pub const DESCENT_GUARD_S: f64 = 0.5;
/// The descent's rate near the ground, which sets the landing's bound, is taken over at least this
/// long before it, s: HPR Sim's choice.
const LAST_FALL_S: f64 = 5.0;
/// The slowest fall that is told from a rest on the ground above the pad, m/s, HPR Sim's choice: over
/// [`LAST_FALL_S`] it passes the margin of a track with a fine step, 6.25 m. The slowest canopies fall at
/// about 3 m/s.
const SLOWEST_FALL_M_S: f64 = 1.25;
/// The run back from landing stays within this share of the main's rate: Debrief's.
pub const MAIN_TOLERANCE_SHARE: f64 = 1.6;
/// Or within this much more, m/s, if that is more: Debrief's.
pub const MAIN_TOLERANCE_M_S: f64 = 3.0;
/// A drogue's leg falls faster than this many times the main's rate, by its median: Debrief's.
pub const DROGUE_RATIO: f64 = 1.4;
/// A leg of the descent loses more than this, m: Debrief's.
pub const LEG_LEAST_M: f64 = 3.0;
/// And more than this share of its top's height: Debrief's.
pub const LEG_LEAST_SHARE: f64 = 0.1;
/// The least density scale height of the troposphere, m: the 1976 standard atmosphere's
/// `R T/(g − R L)`, with its 6.5 K/km lapse `L`, at its coldest, the tropopause's 216.65 K less
/// [`AIR_TEMPERATURE_SPREAD_K`], is 7,289 m, taken down to 7,000 m. A canopy's rate goes as the
/// density to the −½, so it grows by no more than `exp(h/2H)` over `h` of height in the
/// troposphere.
pub const DENSITY_SCALE_HEIGHT_M: f64 = 7_000.0;

/// A reading, or why the log can't support it.
///
/// Serialized, the status goes in beside the reading's own fields (`"status": "read"`), so `T`
/// must serialize as a map, as the reading structs here do.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum Reading<T> {
    /// The reading, with where it came from.
    Read(T),
    /// The log can't support the reading.
    Withheld(Withheld),
}

impl<T> Reading<T> {
    /// The reading, if it wasn't withheld.
    pub fn value(&self) -> Option<&T> {
        match self {
            Self::Read(value) => Some(value),
            Self::Withheld(_) => None,
        }
    }

    /// Why it was withheld, if it was.
    pub fn reason(&self) -> Option<Reason> {
        match self {
            Self::Read(_) => None,
            Self::Withheld(withheld) => Some(withheld.reason),
        }
    }

    /// Of two takes of it, what both bear out: withheld where either is, and else `less_sure` of the two.
    fn and_as(self, other: Self, less_sure: impl FnOnce(T, T) -> T) -> Self {
        match (self, other) {
            (Self::Read(one), Self::Read(other)) => Self::Read(less_sure(one, other)),
            (withheld @ Self::Withheld(_), _) | (_, withheld) => withheld,
        }
    }

    /// Whether it still holds what a reading starts as, withheld with no detail.
    fn is_unread(&self) -> bool {
        matches!(self, Self::Withheld(withheld) if withheld.detail.is_empty())
    }

    fn withheld(reason: Reason, detail: impl Into<String>) -> Self {
        Self::Withheld(Withheld {
            reason,
            detail: detail.into(),
        })
    }
}

/// Why a reading was withheld.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Withheld {
    /// The reason, as a code.
    pub reason: Reason,
    /// The reason in words, with the log's own numbers.
    pub detail: String,
}

/// Declares a fieldless enum and its `ALL`, every variant in the order declared, from one list,
/// so that a new variant can't be left out of `ALL`.
macro_rules! with_all {
    ($(#[$meta:meta])* pub enum $name:ident { $($(#[$variant_meta:meta])* $variant:ident,)* }) => {
        $(#[$meta])*
        pub enum $name {
            $($(#[$variant_meta])* $variant,)*
        }

        impl $name {
            /// Every variant, in the order declared: what a program that maps them, as the
            /// command line does, checks itself against.
            pub const ALL: &'static [Self] = &[$(Self::$variant),*];
        }
    };
}

mod day_air;
mod issues;
pub mod known_air;
mod sensor_temperature;

pub(crate) use day_air::standard_temperature_k;
pub use day_air::{
    COLDEST_STANDARD_K, DayAir, LOGGED_AIR_RANGE_K, PadHeightFrom, UNIT_ZERO_TOLERANCE_K,
    UNIT_ZEROS_K,
};
pub use issues::{Part, ReadingsIssue, saved_issues};
pub use known_air::{
    COLD_DAY_ISSUE_OFFSET_K, Corrected, GivenAir, KnownAir, KnownAirError, KnownAirIssue,
    PadAltitudeFrom, PadPressureAltitude, Uncorrected, known_air, standard_gravity_shortfall,
};
pub use sensor_temperature::{
    SENSOR_MEDIAN_S, SENSOR_MOVE_K, SENSOR_PAD_S, SENSOR_RATE_K_PER_S, SENSOR_RATE_SPAN_S,
    SensorTemperature,
};

with_all! {
/// The reason a reading was withheld.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum Reason {
    /// The track has fewer than three samples, or its top stands within the median's reach of the
    /// log's first three, one or two of which may be bad.
    TooShort,
    /// The altitude never climbs twice [`LIFTOFF_ALLOWANCE_M`] and the step above where the log
    /// starts, or [`LIFTOFF_HEIGHT_M`] above the pad, or the pad's allowance and a step if that is
    /// higher; or does so only by the log's first three samples, one or two of which may be bad;
    /// or, for landing, falls too little past its step and noise for the descent's rate to be
    /// measured.
    NoClimb,
    /// A track whose heights are above the pad only by a mapping's or a column's word starts more
    /// than [`PAD_ZERO_M`] from its zero: the log didn't start on the pad, or its heights aren't
    /// above the pad, such as an altitude above sea level a column mapping calls one above the
    /// ground.
    StartsOffThePad,
    /// The log ends before the rocket is seen to land.
    EndsBeforeLanding,
    /// The altitude reaches the ground sooner than a fall from rest at apogee in vacuum could.
    FasterThanFreeFall,
    /// The top speed is above [`IMPLAUSIBLE_SPEED_M_S`].
    ImplausibleSpeed,
    /// The climb's speed swings negative by more than [`ASCENT_NOISE_FRACTION`] of its top.
    NoisySpeed,
    /// The log has no accelerometer.
    NoAccelerometer,
    /// The reading needs another, which was withheld.
    Needs,
    /// The record breaks what every reader guarantees: a primary track as long as its clock, on
    /// finite times that increase, and channels as long as their clocks. Only a record built by
    /// hand can.
    BadRecord,
    /// The samples come more often than [`MIN_INTERVAL_S`], faster than the bounds were checked
    /// at.
    SampledTooFast,
    /// The log holds no altitude, pressure or GNSS altitude.
    NoHeightTrack,
    /// The log's only height is an altitude whose sensor it doesn't state, such as a table's
    /// `Altitude` column read by its header: a barometer's bounds can't be stated for it.
    UnstatedSensor,
    /// The samples come further apart than [`MAX_INTERVAL_S`], or than the top speed's fit needs.
    SampledTooSlowly,
    /// The track's step is coarser than [`MAX_STEP_M`] or [`MAX_PRESSURE_STEP_PA`].
    StepTooCoarse,
    /// The top speed reaches [`TRANSONIC_SPEED_M_S`], where the barometer's port may read the
    /// transonic flow over the nose.
    Transonic,
    /// The only height is a GNSS receiver's, whose filter lags a climb and overshoots its top.
    ReceiverLag,
    /// The only height is a GNSS receiver's, whose fix drops out or lags at liftoff.
    ReceiverDropout,
    /// The track loses no more than twice its noise and step in the [`COAST_CHECK_S`] before its
    /// top: its clock is in another unit, such as milliseconds read as seconds, its top isn't a
    /// coast's, or it isn't a height.
    SlowerThanFreeCoast,
    /// The log's first samples can't rule out a rocket already more than [`LIFTOFF_ALLOWANCE_M`]
    /// up when it starts: it starts after liftoff, as a logger that records from launch writes
    /// its zero and then the climb, or holds too little of the pad to tell liftoff by. A track on
    /// the logger's own zero, or one a mapping or a header calls above the ground, still gives its
    /// heights from that zero, with the zero's possible error in their bounds, and withholds
    /// liftoff unless a sample after its first three sits within the allowance of it. A track with
    /// no zero still gives its heights from its samples, but where they may be a coast's, or may
    /// leave the pad further off than the rest of the apogee's bound. So is every reading withheld
    /// where the pad rests on the first three samples, one or two of which may be bad, and the
    /// logger's own zero stands more than [`PAD_ZERO_M`] from them, or the track climbs to their
    /// height later and stays there, as a sensor that sticks does.
    ShortPad,
    /// The height track's clock doesn't increase, so no time can be read off it.
    ClockOutOfOrder,
    /// The track's top isn't a coast's: it falls more than twice its noise and step below a peak
    /// in the last [`COAST_CHECK_S`] before its top, then climbs to it, or climbs into it faster
    /// than a coast can and falls from it faster than gravity pulls a body at rest there
    /// ([`SPIKE_CHECK_S`]). A transient after apogee
    /// does either, such as a charge's that lasts longer than the median takes out and stands
    /// above the true top. Or the log slows down by its top, which lies past the end of the coast its faster samples show by more
    /// than the apogee's bound or 4 s. Which is the apogee can't be told, so the apogee, the top speed and
    /// landing are withheld; liftoff is not. Where a top is past that end by less, only what the disturbance itself may be is
    /// withheld: a top speed read after the coast could have ended or by where the log slows, and a canopy's leg that can't be read past it, with the main's then.
    DisturbedTop,
    /// The track falls more than the climb's rise below its start before the climb, then climbs
    /// from the fall without resting again: a disturbance on the pad, such as a pressure pulse at
    /// the barometer at ignition (#1101). The pad is read from before the fall, or from the
    /// logger's zero when too little of it comes before. The top speed is withheld; so is liftoff
    /// when no sample before the fall is on the pad, its bound otherwise reaching back over the
    /// fall; and every reading is withheld when the track has no zero and too little pad before
    /// the fall. So is every one of an RRC3's file whose first rows can't be the climb to its arming
    /// altitude.
    DisturbedPad,
    /// The log's accelerometers don't say which of them lies along the rocket's axis, such as a
    /// board's three axes, a phone's or a table's column read by its header: the top
    /// acceleration and a burnout from the accelerometer need the axial one.
    AxisUnstated,
    /// The axial accelerometer's readings may or may not hold gravity's 1 g, and nothing settles
    /// which: its family doesn't say, and neither its pad (about 1 g or 0) nor its coast to
    /// apogee (about 0 or −1 g) reads either level, or what they say disagrees.
    GravityUnstated,
    /// Which way up the axial accelerometer reads, nose up or nose down, isn't settled, or its
    /// trace shows no thrust. Of its three witnesses, each on the trace as written, none says or
    /// two disagree: the pad (about 1 g nose up, about −1 g nose down), the coast to apogee
    /// (−0.75 g or less nose up, 0.75 g or more nose down) and the thrust (its first span past
    /// [`LIFTOFF_ACCELERATION_M_S2`] to hold there for [`BURN_LEAST_S`], unless a span the other
    /// way comes first). Or, turned as they settle and gravity put back, the trace never passes
    /// [`LIFTOFF_ACCELERATION_M_S2`] from liftoff's earliest time to apogee.
    DirectionUnstated,
    /// The descent shows no drogue's leg. Walked back from landing, its rate at the ground's
    /// density never passes the main's mark, [`MAIN_TOLERANCE_SHARE`] times the rate near the
    /// ground or [`MAIN_TOLERANCE_M_S`] more if that is more, in the [`DESCENT_TAIL_S`] before
    /// the main's leg, or the descent before that leg isn't, on median, [`DROGUE_RATIO`] times
    /// that rate. The rocket came down under one canopy, or under a drogue no faster than the
    /// mark, which reads as one: the main's descent is then the whole descent's, from apogee to
    /// landing, and there is no drogue's.
    OneCanopy,
    /// A leg of the descent loses too little height, under [`LEG_LEAST_M`] or
    /// [`LEG_LEAST_SHARE`] of its top's height, or lasts too little, for its rate to be read.
    ShortLeg,
    /// The track holds no height across a gap that could have moved the reading by more than its
    /// bound: samples lost, blank cells, or a clock that jumped on. A sensor that stays at one height
    /// through the top or in the climb, at the end of its range or stuck, counts as one. So does one that stops
    /// on the way down, for the canopies' readings, and a climb
    /// the log holds none of, its track at the top sooner than a coast gets there. So do two top speeds, where the
    /// log's step isn't stated and two are tried. A gap beside the track's top
    /// may hide the apogee; one over [`SPEED_WINDOW_S`] beside the speed's peak, or elsewhere in the
    /// climb with a motor burning in it, a higher speed; one over [`MAX_INTERVAL_S`] at liftoff or
    /// landing the moment itself; and one the rocket falls into faster than a main lets it down, or a
    /// run of them, the main's opening. A canopy's rate, the
    /// mean descent rate and the flight time are withheld where a gap within them, or a clock the
    /// speeds either side of it don't bear out, moves them by more than their bounds. A burnout and a
    /// top acceleration read from the accelerometer are withheld for a gap in its own samples that the
    /// motor may have burned in.
    TrackGap,
    /// The track comes back within the pad's allowance long after it stopped falling, or after a
    /// gap it stopped falling in: the rocket came down on ground above the pad, or the barometer
    /// has drifted, and the pad's level says nothing of when. Landing is withheld, and all that
    /// needs it.
    DownAboveThePad,
    /// The last seconds before landing fell faster than the leg's rate and its bound allow, by more than
    /// the heights' noise and step: a canopy that failed, tore or tangled on the way down, or rising air that
    /// held the rocket up before. The leg's mean would read under how fast the rocket landed, so the main's descent is withheld, and the reason
    /// gives the rate of those seconds.
    LandsFaster,
}
}

with_all! {
/// The track a reading was read from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum Source {
    /// The logger's barometric altitude, the record's primary track, above the logger's zero.
    Barometer,
    /// A pressure channel, turned into a height by the 1976 standard atmosphere and zeroed on
    /// the pad.
    Pressure,
    /// A barometric altitude channel, above the ground or above sea level, zeroed on the pad.
    AltitudeChannel,
    /// A GNSS receiver's altitude.
    Gnss,
    /// The accelerometer along the rocket's axis.
    Accelerometer,
}
}

impl Source {
    /// Whether the track is a barometer's: the logger's barometric altitude, a pressure channel
    /// or a barometric altitude channel.
    #[must_use]
    pub const fn is_barometric(self) -> bool {
        matches!(
            self,
            Self::Barometer | Self::Pressure | Self::AltitudeChannel
        )
    }
}

with_all! {
/// Whether a reading was measured or derived.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum Provenance {
    /// Read straight off the track: a height or a time it holds.
    Measured,
    /// Worked out from the track, such as a speed from the slope of its heights.
    Derived,
    /// Measured, but at the sensor's range, so the true value may lie beyond it: a top
    /// acceleration at the part's stated range, or held flat at its top as a part that clipped
    /// holds it.
    Clipped,
}
}

with_all! {
/// How a reading was taken from its track.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum Method {
    /// The last sample before apogee within the pad's allowance: [`LIFTOFF_ALLOWANCE_M`], or the
    /// filtered pad's own reach if that is more, and a step.
    LastOnThePad,
    /// The filtered track's highest value, at the middle of its flat run.
    HighestFiltered,
    /// The highest least-squares slope of the filtered track over [`SPEED_WINDOW_S`].
    SteepestSlope,
    /// The first sample after apogee back within the pad's allowance, as liftoff's, that stays
    /// down for [`LANDED_FOR_S`].
    BackOnThePad,
    /// The axial accelerometer's highest reading before apogee.
    HighestReading,
    /// The first sample next to the axial accelerometer's least reading after it falls below
    /// zero: the end of the thrust's fall, where the coast's drag begins to ease.
    LeastAfterThrust,
    /// The top speed's time, a floor: burnout came no sooner than it less its bound.
    SpeedPeak,
    /// Landing's time less liftoff's.
    LiftoffToLanding,
    /// The height a leg of the descent loses over the time it takes, the main's leg found back
    /// from landing as the run of samples descending near the main's rate.
    LegChord,
}
}

/// Liftoff.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Liftoff {
    /// The last sample on the pad, s on the track's clock: the filtered track was within the
    /// pad's allowance then, and never again before apogee.
    pub time_s: f64,
    /// The bound on its error, s: the time to climb three times the allowance at
    /// [`LIFTOFF_ACCELERATION_M_S2`], `√(6a/A)`, more on a pad with an error of its own
    /// ([`Readings::pad_bound_m`]), and the longer interval either side of the sample, twice; the one
    /// after it runs to the next sample that holds a height. It reaches the last sample the rocket
    /// may still sit on a pad that has drifted, and the reading taken without the log's first samples, with its
    /// own bound.
    pub bound_s: f64,
    /// What of the bound the interval's shares leave out, s, as no synthetic logger's pad calls for
    /// it (#773): noise that swings across the whole allowance, up on the pad and down in the climb,
    /// `√(6a/A) − √(4a/A)`, less where the pad's own samples or its error reach further; and how much further off a pad that drifted, or the log's first samples
    /// (#1103), may put liftoff.
    #[serde(default)]
    pub unfitted_s: f64,
    /// Its 90% interval, s on the track's clock ([`interval::LIFTOFF_SHARES`]), its upper end no
    /// earlier than the end of a gap after the sample; `None` on a
    /// disturbed pad ([`Reason::DisturbedPad`]), whose bound reaches back over the fall.
    pub interval_s: Option<Interval>,
    /// The track it came from.
    pub source: Source,
    /// Measured.
    pub provenance: Provenance,
    /// How it was read.
    pub method: Method,
}

impl Liftoff {
    /// The earliest the rocket left a pad that held still, s on the track's clock: what stands
    /// before it is the pad's.
    pub(crate) fn earliest_s(&self) -> f64 {
        self.time_s - (self.bound_s - self.unfitted_s)
    }
}

/// The highest point.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Apogee {
    /// When, s on the track's clock: the middle of the run of samples at the filtered track's
    /// highest value.
    pub time_s: f64,
    /// When, s after liftoff; `None` when liftoff is withheld, or when the track's speeds don't
    /// bear out the log's clock across a gap between them.
    pub time_after_liftoff_s: Option<f64>,
    /// The bound on the time's error, s: the time the top of a coast takes to fall by the
    /// height's noise and step there, `√(2 (noise + step)/g)`, and the longest interval either
    /// side of the peak's flat run, or on to the far end of a gap beside it. Where the log slows down by its top, and that is
    /// past the coast its faster samples show, also how far it is from where that could end.
    pub time_bound_s: f64,
    /// The time's 90% interval, s on the track's clock ([`interval::APOGEE_TIME_SHARES`]);
    /// `None` when the height is a floor.
    pub time_interval_s: Option<Interval>,
    /// The filtered track there, m above the pad, or on a short pad above the track's zero, whose
    /// possible error the bound holds. An RRC3's zero is usually in the climb, so its height is above the pad
    /// placed below that.
    pub height_m: f64,
    /// The bound on the height's error, m: the day's air ([`TEMPERATURE_SHARE`]) and the
    /// barometer's gain ([`barometer_gain_share`], growing with the height) as shares of the
    /// height, then its noise
    /// ([`NOISE_M`]), drift ([`DRIFT_M_PER_S`]) since the log began, a step at the pad and one
    /// at the peak, the median's [`peak_bound_m`], or more where the log slows down by its top, and the
    /// pad's own error whole ([`Readings::pad_bound_m`]). Beside a gap in the heights, also how much
    /// higher a coast through the gap's two ends could have been, up to `g G²/8` over `G` seconds. A
    /// sensor that stays at one height through the top adds the same. Where the log slows
    /// down by its top, also how much higher that is than the coast its faster samples show could end.
    pub bound_m: f64,
    /// The height's 90% interval, m above the pad ([`interval::APOGEE_HEIGHT_SHARES`]); `None`
    /// when the height is a floor.
    pub height_interval_m: Option<Interval>,
    /// The filtered track there, m above the track's own zero: the logger's, for its own
    /// altitude; for a channel's, as the channel or the standard atmosphere gives it.
    pub altitude_m: f64,
    /// Whether the peak lies within half the median's window of the log's end, so the log may
    /// have stopped before the rocket did, or the track stays at its top's height to the log's end longer
    /// than a flight can, as a sensor's at the end of its range: the height is then a floor.
    pub is_floor: bool,
    /// The highest sample the track holds before the filter: above the apogee when the median
    /// set a pulse aside.
    pub highest_sample: Sample,
    /// The track it came from.
    pub source: Source,
    /// Measured.
    pub provenance: Provenance,
    /// How it was read.
    pub method: Method,
}

/// One sample of the track.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Sample {
    /// When, s on the track's clock.
    pub time_s: f64,
    /// The height, m above the track's own zero.
    pub altitude_m: f64,
}

/// The top vertical speed in the climb.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct MaxSpeed {
    /// The speed, m/s, up.
    pub speed_m_s: f64,
    /// The bound on its error, m/s: the day's air and the barometer's gain
    /// ([`barometer_gain_slope`] at the height of the top) as shares of it; the
    /// port's error while the rocket accelerates, [`PORT_PRESSURE_COEFFICIENT`] `v a/g`; the fit
    /// cutting the peak, `(a₁ + a₂) w/4`, the climb's change of speed before and after it
    /// measured on the fits; and [`SPEED_NOISE_M_S`].
    pub bound_m_s: f64,
    /// Its 90% interval, m/s ([`interval::TOP_SPEED_SHARES`]); `None` on a floor.
    pub interval_m_s: Option<Interval>,
    /// Whether the top is a floor, as the apogee's height is: the log ends on the climb, so the
    /// rocket may have gone faster after its last sample, by any amount.
    pub is_floor: bool,
    /// When, s on the track's clock: the middle of the fit.
    pub time_s: f64,
    /// The filtered track then, m above the pad, or on a short pad above the track's zero, which
    /// may be off the pad by as much as the apogee's bound allows for; no bound is given on it. An
    /// RRC3's zero is usually in the climb, so its height is above the pad placed below that.
    pub height_m: f64,
    /// The track it came from.
    pub source: Source,
    /// Derived.
    pub provenance: Provenance,
    /// How it was read.
    pub method: Method,
}

/// The top acceleration in the climb, as the axial accelerometer reads it.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct MaxAcceleration {
    /// The acceleration, m/s², along the rocket's axis, nose up positive, gravity's reaction in it
    /// as an accelerometer reads it: +1 g standing on the pad, the thrust less the drag over the
    /// mass in the climb. Less 9.81 m/s² it is the rocket's own acceleration up on a vertical
    /// climb. A channel written with gravity taken out has it put back.
    pub acceleration_m_s2: f64,
    /// The bound on its error, m/s²: the part's scale ([`ACCEL_SCALE_SHARE`]) as a share of it,
    /// its residual bias ([`ACCEL_BIAS_M_S2`]), gravity's share a tilted rail takes from a channel
    /// zeroed on the pad ([`RAIL_TILT_DEG`]), five times the noise measured around the top, a
    /// step, and the change to the next sample either side, which a peak between them can hide.
    /// When it is clipped, the true top is no lower than the reading less the bound, and may be
    /// higher by any amount.
    pub bound_m_s2: f64,
    /// Its 90% interval, m/s² ([`interval::TOP_ACCELERATION_SHARES`]); `None` on a floor.
    pub interval_m_s2: Option<Interval>,
    /// A clipped top's lower end, m/s² ([`interval::TOP_ACCELERATION_FLOOR_SHARES`]); `None` where
    /// it isn't clipped, as on a floor whose burn the log ends in, which no set tests.
    pub lower_end_m_s2: Option<f64>,
    /// When, s on the accelerometer's clock.
    pub time_s: f64,
    /// The range of the part its family states, m/s², `None` where it doesn't.
    pub range_m_s2: Option<f64>,
    /// Whether the top is a floor: no lower than the reading less its bound, and maybe higher by
    /// any amount. A clipped top is ([`clip`](Self::clip)), and so is one whose burn the
    /// accelerometer ends in, its thrust never falling through zero on the channel before apogee,
    /// or whose burn a gap in the accelerometer's samples meets, or whose burn it samples less often than
    /// every [`PEAK_INTERVAL_S`], as a motor's peak can lie whole between two samples: those are
    /// measured, their [`clip`](Self::clip) `None`.
    pub is_floor: bool,
    /// Whether the accelerometer holds the thrust only in part: with no start to it, no end, or a gap
    /// in it. The top is then a floor, whatever else makes it one. `false` in a record written before
    /// the field was.
    #[serde(default)]
    pub thrust_in_part: bool,
    /// The interval between the accelerometer's samples over the burns the top was searched in, s: the
    /// median or the mean, whichever is longer, as a clock written to 0.01 s can hide a slower rate
    /// from the median; or a slower part's, where two long steps follow one another or they cover more
    /// than a tenth of the burn. 0 in a record written before the field
    /// was. Past [`PEAK_INTERVAL_S`] the top is a floor.
    #[serde(default)]
    pub burn_interval_s: f64,
    /// Why it is clipped, where it is: at the part's stated range, or held flat at its top below
    /// it or with no range stated; `None` where it isn't.
    pub clip: Option<Clip>,
    /// The accelerometer.
    pub source: Source,
    /// Clipped where [`clip`](Self::clip) says why; otherwise measured.
    pub provenance: Provenance,
    /// How it was read.
    pub method: Method,
}

with_all! {
/// Why a top acceleration is clipped.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum Clip {
    /// It reaches the part's range as its family states it, less two steps and
    /// [`GRAVITY_TOLERANCE_G`]: the part read no more.
    Range,
    /// It holds flat at its top for [`FLAT_TOP_SAMPLES`] samples or [`FLAT_TOP_S`], as Debrief
    /// tells a part that clipped, short of any range the family states or with none stated: the
    /// part may have clipped, at a range other than the one stated.
    Flat,
}
}

/// Burnout: when the motor stopped pushing.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Burnout {
    /// When, s on the clock of the track it came from.
    pub time_s: f64,
    /// The bound on its error, s. From the accelerometer: the span of the samples within twice
    /// the noise of the least reading and an interval, or two intervals if that is more, on to a
    /// second reading as low before the trace is back to [`COAST_EASED_SHARE`] of its least. From the
    /// speed's peak, a floor:
    /// the time a coast slowing at g takes to lose twice [`SPEED_NOISE_M_S`], half the speed's
    /// fit and an interval, by which the peak can read late.
    pub bound_s: f64,
    /// Its 90% interval, s on the same clock ([`interval::BURNOUT_SHARES`]); `None` on a floor.
    /// Where a second reading as low follows the least, it runs on to the bound's late end.
    pub interval_s: Option<Interval>,
    /// A floor's lower end, s on the same clock ([`interval::BURNOUT_FLOOR_SHARES`]); `None` where
    /// it isn't a floor.
    pub lower_end_s: Option<f64>,
    /// When, s after liftoff: the burn's length; `None` when liftoff is withheld, or when the
    /// track's speeds don't bear out the log's clock across a gap in the heights between them.
    pub time_after_liftoff_s: Option<f64>,
    /// Whether the time is a floor: burnout came no sooner than it, less its bound, and may have
    /// come later by any amount, as a motor whose thrust tails off below the drag and the weight
    /// keeps burning after the rocket stops gaining speed.
    pub is_floor: bool,
    /// The accelerometer, or the height track the speed came from.
    pub source: Source,
    /// Measured from the accelerometer; derived from the speed's peak.
    pub provenance: Provenance,
    /// How it was read.
    pub method: Method,
}

/// The flight time, liftoff to landing.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct FlightTime {
    /// From liftoff to landing, s.
    pub time_s: f64,
    /// The bound on its error, s: liftoff's and landing's.
    pub bound_s: f64,
    /// What of the bound the interval's shares leave out, s ([`Liftoff::unfitted_s`]).
    #[serde(default)]
    pub unfitted_s: f64,
    /// Its 90% interval, s ([`interval::FLIGHT_TIME_SHARES`]).
    pub interval_s: Option<Interval>,
    /// The track it came from.
    pub source: Source,
    /// Measured: two times on the track.
    pub provenance: Provenance,
    /// How it was read.
    pub method: Method,
}

/// The descent under one canopy: a leg of the descent, from apogee or the main's opening to the
/// main's opening or landing.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Descent {
    /// The mean rate of descent over the leg, m/s, down positive: the filtered height lost over
    /// the time taken. For a leg that ends at landing it is withheld ([`Reason::LandsFaster`]) where
    /// the last seconds fall faster than it and its bound allow.
    pub rate_m_s: f64,
    /// The bound on the rate's error, m/s: the day's air and the barometer's gain
    /// ([`barometer_gain_slope`] at the leg's top) as shares of the height lost, the noise and a step at either end, the drift over the leg, and from
    /// apogee the median's [`peak_bound_m`], over the leg's time.
    pub bound_m_s: f64,
    /// Its 90% interval, m/s ([`interval::DROGUE_RATE_SHARES`] on a drogue's leg,
    /// [`interval::MAIN_RATE_SHARES`] on the main's).
    pub interval_m_s: Option<Interval>,
    /// Where the leg starts, s on the track's clock: apogee, or the main's opening.
    pub from_s: f64,
    /// Where it ends: the main's opening, or landing.
    pub to_s: f64,
    /// The filtered track's height at its start, m above the pad.
    pub from_height_m: f64,
    /// At its end.
    pub to_height_m: f64,
    /// The main's opening, found back from landing, for the main's leg after a drogue's; `None`
    /// for a drogue's leg or a descent under one canopy.
    pub opening: Option<Opening>,
    /// The track it came from.
    pub source: Source,
    /// Derived from the heights.
    pub provenance: Provenance,
    /// How it was read.
    pub method: Method,
}

/// The main's opening, found back from landing.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Opening {
    /// Where the main's descent starts, s on the track's clock: where no gap in the heights may
    /// hide it, the likeliest single change in how often the descent's rate is near the main's
    /// ([ADR-366]).
    ///
    /// [ADR-366]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0366-the-mains-opening-at-the-likeliest-split.md
    pub time_s: f64,
    /// The bound on its error, s: the time the main takes to slow the drogue's descent to the
    /// run's mark, worked out from the rate the main settles to; half the rate's fit; and two
    /// intervals. Where the walk back from landing starts the main later, the time between the
    /// two is added, so the bound holds an opening at either ([ADR-374]). Where the main opens slowly, the bound
    /// also reaches back to where the drogue let go.
    ///
    /// [ADR-374]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0374-the-mains-opening-bound-holds-the-split-and-the-walk.md
    pub bound_s: f64,
    /// Its 90% interval, s on the track's clock ([`interval::MAIN_OPENING_SHARES`]): where the
    /// walk starts later, from the interval about this reading's lower end to the interval about
    /// the walk's start's upper end.
    pub interval_s: Option<Interval>,
    /// The filtered track's height then, m above the pad.
    pub height_m: f64,
    /// Whether that height is a floor: a gap in the heights, or a sensor that stopped, may hide the opening, or the main
    /// opened slowly, so it may have opened any amount higher. `false` in a record written before the field was.
    #[serde(default)]
    pub height_is_floor: bool,
}

/// The axial accelerometer the top acceleration and burnout came from, and how its readings were
/// taken.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Accelerometer {
    /// The channel's column, as the file writes it.
    pub column: String,
    /// Whether its readings hold gravity's 1 g, as an accelerometer's do, or were written with it
    /// taken out; it is put back for the readings.
    pub gravity: Gravity,
    /// How that was settled.
    pub gravity_by: GravityBy,
    /// Whether its readings were turned over, as a part mounted nose down writes the climb's
    /// thrust negative: its largest reading before apogee is negative.
    pub turned_over: bool,
    /// The median interval between its samples, s.
    pub sample_interval_s: f64,
    /// Its step, m/s²: the smallest gap between two of its values.
    pub step_m_s2: f64,
    /// How many spans its cleaned trace holds past [`LIFTOFF_ACCELERATION_M_S2`] from liftoff's
    /// earliest time to apogee, each from a reading past it to where the trace's running mean
    /// next falls through zero: the burns, and the shocks the readings tell from a burn by
    /// [`BURN_LEAST_S`]. Past one, a short second burn can be taken for a shock, or a long shock
    /// for a burn ([#789](https://github.com/nrdptel/fusionspace-eridanus/issues/789)). A read
    /// gives 1 or more; 0 in a record written before the field was, which #789 warns on too.
    #[serde(default)]
    pub spans: usize,
}

with_all! {
/// Whether an accelerometer's readings hold gravity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum Gravity {
    /// They hold it, as the part reads: +1 g on the pad.
    In,
    /// The logger took it out, as its reading on the pad: 0 there.
    Out,
}
}

with_all! {
/// How an accelerometer's [`Gravity`] was settled.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum GravityBy {
    /// Its family says so, and its pad and its coast, where they say, agree.
    Family,
    /// Its pad: about 1 g, or about 0, where its family doesn't say; its coast, where it says,
    /// agrees.
    Pad,
    /// Its coast to apogee: about 0, or about −1 g, where neither its family nor its pad says.
    Coast,
}
}

/// Landing, and the descent before it.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Landing {
    /// The first sample after apogee back within the pad's allowance, at least
    /// [`LANDING_HEIGHT_M`] and, however deep the pad dips, no more than the rise and a step, s on the
    /// track's clock: before touchdown by the time the last meters took.
    pub time_s: f64,
    /// The bound on its error, s: the time the descent takes to fall the pad's allowance, the
    /// barometer's noise and drift, a step and the logger's height on the pad
    /// ([`PAD_ABOVE_GROUND_M`]) and the pad's own error ([`Readings::pad_bound_m`]), at its rate near the
    /// ground taken slow by its step and noise, and the longer interval either side of the sample, twice.
    pub bound_s: f64,
    /// Its 90% interval, s on the track's clock ([`interval::LANDING_SHARES`]).
    pub interval_s: Option<Interval>,
    /// From apogee to landing, s.
    pub descent_time_s: f64,
    /// The mean rate of descent from apogee to landing, m/s: the height lost over the time taken,
    /// drogue and main together.
    pub mean_descent_rate_m_s: f64,
    /// The bound on the rate's error, m/s: the apogee's height bound and the height landing is
    /// read at, then the rate times the apogee's and landing's time bounds, over the descent time.
    pub mean_descent_rate_bound_m_s: f64,
    /// The rate's 90% interval, m/s ([`interval::DESCENT_RATE_SHARES`]).
    pub mean_descent_rate_interval_m_s: Option<Interval>,
    /// The track it came from.
    pub source: Source,
    /// Measured: the time. The rate is derived from it and apogee.
    pub provenance: Provenance,
    /// How it was read.
    pub method: Method,
}

/// What was read from a flight log.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Readings {
    /// The track the readings came from; `None` if the log has none, or is withheld whole as
    /// [`Reason::BadRecord`].
    pub source: Option<Source>,
    /// The median interval between the track's samples, s; `None` for a log too short to read.
    pub sample_interval_s: Option<f64>,
    /// The track's step, m: the reader's for the logger's own altitude, else the smallest gap
    /// between two of its values, a pressure's at the pad.
    pub step_m: Option<f64>,
    /// The running median's span, s, whole samples of the interval: [`MEDIAN_WINDOW_S`] rounded.
    pub median_window_s: Option<f64>,
    /// How far below its true peak the running median can read a peak bent by gravity alone, m
    /// ([`peak_bound_m`]); more where the log samples slower about its top than over most of its length.
    pub peak_bound_m: Option<f64>,
    /// The pad, m on the track's own scale: the median of the samples surely before liftoff, or,
    /// in a log that starts after liftoff, the logger's zero, or below it where the format counts from
    /// its file's first row in the climb, as an RRC3's does; `None` when every reading is
    /// withheld before it is found, or for where it may be. After a fall to a second level, the last rest's (#1158): the
    /// start's level may have been the pad, and the gap enters the bounds, not this value.
    pub pad_altitude_m: Option<f64>,
    /// How far the pad may stand from [`Self::pad_altitude_m`], m, either way: what of it enters
    /// the bounds. 0 for a zero the logger set on the pad, and where the pad's samples hold it for
    /// long enough; `None` with no pad.
    #[serde(default)]
    pub pad_bound_m: Option<f64>,
    /// Whether the track's top lies at the log's end, within half the filter's window, so the log
    /// may have stopped before the rocket did, or it stays at that height to the end longer than a
    /// flight can: the apogee and the top speed are then floors, and
    /// the smoother's apogee too. It holds where the apogee is withheld as well.
    pub ends_on_the_climb: bool,
    /// Liftoff.
    pub liftoff: Reading<Liftoff>,
    /// The highest point.
    pub apogee: Reading<Apogee>,
    /// The top vertical speed from liftoff to apogee.
    pub max_speed: Reading<MaxSpeed>,
    /// The top acceleration, from the axial accelerometer.
    pub max_acceleration: Reading<MaxAcceleration>,
    /// Burnout, from the axial accelerometer or the speed's peak.
    pub burnout: Reading<Burnout>,
    /// Landing, and the descent before it.
    pub landing: Reading<Landing>,
    /// The flight time, liftoff to landing.
    pub flight_time: Reading<FlightTime>,
    /// The descent under the drogue: from apogee to the main's opening.
    pub drogue_descent: Reading<Descent>,
    /// The descent under the main, the canopy the rocket landed under: from the main's opening,
    /// or from apogee when the descent shows one canopy, to landing.
    pub main_descent: Reading<Descent>,
    /// The axial accelerometer the top acceleration and burnout came from; `None` when the log
    /// has none, or none settled.
    pub accelerometer: Option<Accelerometer>,
    /// The day's air at the pad, from the log's own temperature against the standard
    /// atmosphere's, and whether the bounds' allowance for it, [`AIR_TEMPERATURE_SPREAD_K`],
    /// covers it; `None` where the log has no temperature, no height above sea level for the pad,
    /// a temperature outside −100 to 100 °C ([`LOGGED_AIR_RANGE_K`]), a column of one value at a
    /// unit's zero ([`UNIT_ZEROS_K`]: 0 K, 0 °C or 0 °F), or the pad isn't found. Left out of a
    /// record written before the field was.
    #[serde(default)]
    pub day_air: Option<DayAir>,
    /// The pad's pressure altitude, from the log's pressure or barometric altitude above sea
    /// level over the span the pad was taken from: what [`known_air()`] corrects the heights
    /// from when the day's air is given (#1055). `None` where the log has neither, or the pad
    /// isn't found. Left out of a record written before the field was.
    #[serde(default)]
    pub pad_pressure_altitude: Option<PadPressureAltitude>,
    /// The ground elevation the logger states, m above mean sea level, where it is a finite
    /// number: what [`known_air()`] holds a given pressure's altitude to (#1787). It is the
    /// log's, kept whether or not a reading could be taken. `None` where the log states none.
    /// Left out of a record written before the field was.
    #[serde(default)]
    pub stated_ground_elevation_m: Option<f64>,
    /// The altimeter's own temperature from the pad to apogee, where the log holds one and the
    /// apogee is read: whether it moved further or faster than the lines at which a research
    /// note on public logs asks for a note beside the apogee (#871). `None` where the log has
    /// no temperature, one that isn't a sensor's ([`UNIT_ZEROS_K`], [`LOGGED_AIR_RANGE_K`]), no
    /// sample of it from the pad to apogee, or no apogee. Left out of a record written before
    /// the field was.
    #[serde(default)]
    pub sensor_temperature: Option<SensorTemperature>,
    /// The log's file format, which names the logger's family. `None` in a record written before
    /// the field was.
    #[serde(default)]
    pub log_format: Option<LogFormat>,
    /// How long the track holds before liftoff, s: from the first sample the readings keep to the
    /// earliest liftoff its bound allows, less [`Liftoff::unfitted_s`]. `None` where liftoff isn't read, and in a
    /// record written before the field was.
    #[serde(default)]
    pub pad_s: Option<f64>,
    /// How far the pad may lie from [`pad_altitude_m`][Self::pad_altitude_m], m, where the format's rule
    /// places it and the file doesn't hold it, as an RRC3's usually doesn't: that much is in the apogee's bound
    /// and, whole, in its 90% interval and in [`known_air()`]'s (#2212). `None` on any other pad, and in a
    /// record written before the field was.
    #[serde(default)]
    pub pad_placed_within_m: Option<f64>,
    /// Liftoff as the log's first samples alone give it, where the reading is withheld as one or two of them may
    /// be bad. The smoother starts from it on the pad it assumes, and sets such samples aside itself. It isn't
    /// saved ([`smoother::smooth_with`](crate::smoother::smooth_with)).
    #[serde(skip)]
    pub(crate) first_liftoff: Option<Liftoff>,
    /// Where the log slows before its top ([`gaps::about_a_slow_top`]), what the interval on its height corrected for the
    /// day's air is made of, m: the bound its shares are taken of, and how far below and above the reading it holds whole
    /// besides. All that the median may lose there is above, as the shares were fitted on logs that don't slow. In a
    /// record saved before the field was, they are worked out from the interval ([`interval::Shares::part_of`]), which
    /// can't tell that loss apart.
    #[serde(default)]
    pub(crate) slow_apogee: Option<(f64, f64, f64)>,
    /// What the interval on the mean descent rate corrected for the day's air is made of, m/s, as [`Self::slow_apogee`]
    /// is for the height. All the rate could be faster by is above: from as much higher as a gap, a sensor's stay or a slow
    /// log could hide at the top, in a time as much shorter as the apogee could lie later there and as the log's clock
    /// could have jumped on in the descent. `None` where the top hides nothing: the interval then gives it whole
    /// ([`Readings::rate_parts`]). It isn't saved, so from a saved record the clock's part alone is known.
    #[serde(skip)]
    pub(crate) fast_descent: Option<(f64, f64, f64)>,
}

/// The height track the readings take.
pub(crate) struct Track {
    pub(crate) source: Source,
    pub(crate) time_s: Vec<f64>,
    /// Heights, m: above the logger's zero for its own altitude, else as the channel or the
    /// standard atmosphere gives them; the readings measure from the pad.
    pub(crate) height_m: Vec<f64>,
    /// The step, m: at the pad's pressure for a pressure track.
    pub(crate) step_m: f64,
    /// A pressure track's step, Pa.
    pub(crate) pressure_step_pa: Option<f64>,
    /// The part of that step all its values share ([`shared_part`]): 1 where the reader knows the step.
    pub(crate) shared_part: f64,
    /// Whether its heights stand on a zero set on the pad: the logger's own altitude, which a
    /// [`FlightLog`] holds above the logger's zero, or a channel named as above the ground. A
    /// log that starts after liftoff reads its heights from that zero.
    pub(crate) zeroed: bool,
    /// How far below that zero the pad may lie, where the format says the zero is its file's first
    /// row and that the file starts in the climb, as an RRC3's does ([`crate::rrc3`]).
    pub(crate) pad_below: Option<PadBelow>,
}

/// How far below a file's zero the pad may lie, m, from `least_m` to `most_m` and by its logger's
/// own setting `likely_m`. The least is 0, or less where the row the zero was set on may be read low or the
/// rocket was quick.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct PadBelow {
    pub(crate) least_m: f64,
    pub(crate) likely_m: f64,
    pub(crate) most_m: f64,
    /// How the file's rows break the rule they were written by, if they do: the pad can't then be told
    /// from them.
    pub(crate) broken: Option<Broken>,
    /// Whether the rows say where the pad is likely to lie. A file that has lost its first rows, or is too
    /// short, gives only the range.
    pub(crate) says: bool,
    /// Whether the file holds its pad, so that its own samples place it.
    pub(crate) at_rest: bool,
}

/// How a file that starts in the climb breaks its format's rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Broken {
    /// Its rows pass the arming altitude too soon.
    TooSoon,
    /// Its rows aren't at the rate the rule counts them by.
    Clock,
}

impl PadBelow {
    /// The furthest the pad may lie from where it is likely to, m.
    pub(crate) fn error_m(&self) -> f64 {
        (self.likely_m - self.least_m).max(self.most_m - self.likely_m)
    }
}

impl Track {
    /// The track's samples, the rows that hold a height: a gap of blank cells reads as one of lost
    /// samples, and no interval, window or rate counts a row with nothing in it.
    fn samples(self) -> Self {
        let (time_s, height_m) = self
            .time_s
            .iter()
            .zip(&self.height_m)
            .filter(|(_, height_m)| height_m.is_finite())
            .map(|(time_s, height_m)| (*time_s, *height_m))
            .unzip();
        Self {
            time_s,
            height_m,
            ..self
        }
    }

    /// The step at a height of the track, m: a pressure track's step in height grows as the air
    /// thins, `Δh = Δp/(ρ g)`, the density from the standard atmosphere at that height.
    fn step_at(&self, height_m: f64) -> f64 {
        match self.pressure_step_pa {
            Some(step_pa) => step_pa / (standard_density(height_m) * STANDARD_GRAVITY_MPS2),
            None => self.step_m,
        }
    }
}

/// The 1976 standard atmosphere's density at a pressure altitude, kg/m³, its sea-level 1.225
/// outside the model's range.
fn standard_density(height_m: f64) -> f64 {
    Ussa76::standard()
        .sample(height_m)
        .map_or(1.225, |sample| sample.air.density_kg_m3)
}

/// Takes the readings from a flight log.
pub fn read(log: &FlightLog) -> Readings {
    let mut clock = Clock::default();
    let mut readings = heights(log, &mut clock);
    // A canopy's descent and the flight time are read once a landing sample is found; with none,
    // they are withheld as landing is.
    if let Reading::Withheld(withheld) = &readings.landing {
        for descent in [&mut readings.drogue_descent, &mut readings.main_descent] {
            if descent.is_unread() {
                *descent = Reading::Withheld(withheld.clone());
            }
        }
    }
    if readings.flight_time.is_unread() {
        readings.flight_time = flight_time(&readings, 0.0, [Beside::default(); 2]);
    }
    // An apogee that is only a floor may lie below the top: the share stays at the coldest
    // standard air's, the larger, rather than taken at a height the rocket may have passed.
    if let (Some(air), Reading::Read(apogee)) = (&mut readings.day_air, &readings.apogee)
        && !apogee.is_floor
    {
        air.set_top(apogee.height_m);
    }
    let (accelerometer, max_acceleration, burnout) = accelerometer::read(log, &readings);
    readings.accelerometer = accelerometer;
    readings.max_acceleration = max_acceleration;
    readings.burnout = burnout;
    if let Reading::Read(burnout) = &mut readings.burnout
        && !clock.holds(burnout.time_s)
    {
        burnout.time_after_liftoff_s = None;
    }
    readings
}

/// What the 90% interval on a time is made of: its shares were fitted on logs with a sure pad and no
/// gap, so they are taken of the bound such a log would have. The pad's error, a pad that drifted and
/// the gaps stretch it from there.
#[derive(Debug, Clone, Copy, Default)]
struct Beside {
    /// The bound on a sure pad with no gap, s.
    own_bound_s: f64,
    /// How much earlier than that interval's lower end the rest lets the truth lie, s.
    early_s: f64,
    /// And how much later than its upper end.
    late_s: f64,
    /// How much earlier and later than the reading more does, s ([`Fitted::reach_s`]); else none.
    reach_s: Option<(f64, f64)>,
}

/// A time's bound, but for the gaps in the log, s: what its interval's shares were fitted on, and
/// what they weren't.
struct Fitted {
    /// The part the shares are taken of.
    own_bound_s: f64,
    /// What the pad's error adds, which the interval holds whole, as it may lie either way.
    pad_s: f64,
    /// How much earlier and later than the reading the truth may lie, where the pad drifted or the log's
    /// first samples move the reading; else none.
    reach_s: Option<(f64, f64)>,
}

impl Beside {
    /// The interval of a time read at `time_s`, and what the flight time takes from it. The clock may
    /// have jumped in one of the `gaps` between the reading and the truth, so each one met on the way
    /// there is passed over whole ([`gaps::met_s`]); and the truth may lie anywhere in the one `opening` by
    /// the reading ([`gaps::opening`]).
    fn interval(
        shares: interval::Shares,
        time_s: f64,
        fitted: &Fitted,
        (gaps, opening): (&[Gap], Option<&Gap>),
    ) -> (Self, Option<Interval>) {
        let Some(own) = shares.interval(time_s, fitted.own_bound_s) else {
            return (Self::default(), None);
        };
        let whole = own.widened(fitted.pad_s);
        let low = fitted
            .reach_s
            .map_or(whole.low, |(early_s, _)| whole.low.min(time_s - early_s));
        let met_early_s = gaps::met_s(gaps, time_s, (low - time_s).min(0.0));
        let opens_s = opening.map_or(0.0, |gap| gap.to_s - whole.high);
        let met_late_s = gaps::met_s(gaps, time_s, (whole.high - time_s).max(0.0)).max(opens_s);
        let stated = Interval {
            low: low - met_early_s,
            // How much later more reaches is counted on the log's clock, past any gap on the way already.
            high: fitted
                .reach_s
                .map_or(f64::MIN, |(_, late_s)| time_s + late_s)
                .max(whole.high + met_late_s),
        };
        (
            Self {
                own_bound_s: fitted.own_bound_s,
                early_s: own.low - stated.low,
                late_s: stated.high - own.high,
                reach_s: fitted.reach_s,
            },
            Some(stated),
        )
    }
}

/// The flight time, from liftoff and landing; withheld as the first of them withheld is. `jump_s`
/// is the time of the gaps between them the log's clock isn't borne out over: a clock that jumps
/// only makes the flight read long, so the bound and the interval's lower end take it, and a flight
/// time it could move by more than its bound is withheld. Its interval takes what the pad's error and
/// the gaps beside liftoff and beside landing add to theirs.
fn flight_time(readings: &Readings, jump_s: f64, [up, down]: [Beside; 2]) -> Reading<FlightTime> {
    match (&readings.liftoff, &readings.landing) {
        (Reading::Read(liftoff), Reading::Read(landing)) => {
            let (time_s, bound_s) = (
                landing.time_s - liftoff.time_s,
                liftoff.bound_s + landing.bound_s,
            );
            if jump_s > bound_s {
                return Reading::withheld(
                    Reason::TrackGap,
                    format!(
                        "the log holds no height for part of the {time_s:.2} s from liftoff to \
                         landing, and the speeds either side of the gaps don't bear out {jump_s:.2} \
                         s of it. The log's clock may have jumped, by more than the flight time's \
                         bound, {bound_s:.2} s"
                    ),
                );
            }
            Reading::Read(FlightTime {
                time_s,
                bound_s: bound_s + jump_s,
                unfitted_s: liftoff.unfitted_s,
                // Liftoff states none where the rocket may have left at any time in a fall.
                interval_s: liftoff
                    .interval_s
                    .and_then(|_| {
                        interval::FLIGHT_TIME_SHARES
                            .interval(time_s, up.own_bound_s + down.own_bound_s)
                    })
                    .map(|own| Interval {
                        low: own.low - up.late_s - down.early_s,
                        high: own.high + up.early_s + down.late_s,
                    })
                    // The rocket may have left that much later, on a flight as much shorter, or earlier.
                    .map(|stated| match up.reach_s {
                        Some((early_s, late_s)) => {
                            stated.reaching(time_s - late_s, time_s + early_s)
                        }
                        None => stated,
                    })
                    .map(|stated| Interval {
                        low: stated.low - jump_s,
                        ..stated
                    }),
                source: landing.source,
                provenance: Provenance::Measured,
                method: Method::LiftoffToLanding,
            })
        }
        (Reading::Withheld(withheld), _) => Reading::withheld(
            withheld.reason,
            format!(
                "the flight time needs liftoff, which is withheld ({})",
                withheld.detail
            ),
        ),
        (_, Reading::Withheld(withheld)) => Reading::withheld(
            withheld.reason,
            format!(
                "the flight time needs landing, which is withheld ({})",
                withheld.detail
            ),
        ),
    }
}

impl Readings {
    /// What the interval on the mean descent rate corrected for the day's air is made of, m/s: the part of its bound the
    /// shares are taken of, and how far below and above the reading it holds whole. `None` where the rate states no interval.
    pub(crate) fn rate_parts(&self) -> Option<(f64, f64, f64)> {
        self.fast_descent.or_else(|| {
            let landing = self.landing.value()?;
            let stated = landing.mean_descent_rate_interval_m_s?;
            Some(interval::DESCENT_RATE_SHARES.part_of(
                landing.mean_descent_rate_m_s,
                landing.mean_descent_rate_bound_m_s,
                stated,
            ))
        })
    }

    /// Of two takes of one track's heights, by two steps for the logger's, what both bear out. A reading either withholds
    /// is withheld, and a floor in either is one. Else it has the wider bound. The apogee's and the top
    /// speed's intervals hold both takes'; another reading's is that of the take with the wider bound.
    /// Two tops of the speed can't both be the fastest climb: the one leaves out, for a sensor that stopped, the fit the
    /// other reads. That fit may span the jump off a height the sensor held, so neither stands.
    fn and(self, other: Self) -> Self {
        let widest =
            |one: Option<(f64, f64, f64)>, other: Option<(f64, f64, f64)>| match (one, other) {
                (Some(one), Some(other)) => {
                    Some((one.0.max(other.0), one.1.max(other.1), one.2.max(other.2)))
                }
                (one, other) => one.or(other),
            };
        let holds_both = |one: Option<Interval>, other: Option<Interval>| {
            one.zip(other)
                .map(|(one, other)| one.reaching(other.low, other.high))
        };
        let wider = |one: Descent, other: Descent| {
            if other.bound_m_s > one.bound_m_s {
                other
            } else {
                one
            }
        };
        let wider_liftoff = |one: Liftoff, other: Liftoff| {
            if other.bound_s > one.bound_s {
                other
            } else {
                one
            }
        };
        let fast_descent = self
            .fast_descent
            .or(other.fast_descent)
            .and_then(|_| widest(self.rate_parts(), other.rate_parts()));
        Self {
            ends_on_the_climb: self.ends_on_the_climb || other.ends_on_the_climb,
            sensor_temperature: self
                .sensor_temperature
                .filter(|_| other.sensor_temperature.is_some()),
            pad_s: self.pad_s.filter(|_| other.pad_s.is_some()),
            liftoff: self.liftoff.and_as(other.liftoff, wider_liftoff),
            first_liftoff: self
                .first_liftoff
                .zip(other.first_liftoff)
                .map(|(one, other)| wider_liftoff(one, other)),
            slow_apogee: widest(self.slow_apogee, other.slow_apogee),
            fast_descent,
            apogee: self.apogee.and_as(other.apogee, |one, other| Apogee {
                time_after_liftoff_s: one
                    .time_after_liftoff_s
                    .filter(|_| other.time_after_liftoff_s.is_some()),
                time_bound_s: one.time_bound_s.max(other.time_bound_s),
                time_interval_s: holds_both(one.time_interval_s, other.time_interval_s),
                bound_m: one.bound_m.max(other.bound_m),
                height_interval_m: holds_both(one.height_interval_m, other.height_interval_m),
                is_floor: one.is_floor || other.is_floor,
                ..one
            }),
            max_speed: match (self.max_speed, other.max_speed) {
                (Reading::Read(one), Reading::Read(other))
                    if (one.speed_m_s - other.speed_m_s).abs() > 0.0 =>
                {
                    Reading::withheld(
                        Reason::TrackGap,
                        format!(
                            "the log doesn't state its heights' step. Read with two they may come in, the climb is \
                             fastest at {:.1} m/s, at {:.2} s, or at {:.1} m/s, at {:.2} s: by one of them, the heights \
                             beside the other's top stay as a stopped sensor's do. Which the rocket reached can't be told",
                            one.speed_m_s, one.time_s, other.speed_m_s, other.time_s
                        ),
                    )
                }
                (one, other) => one.and_as(other, |one, other| MaxSpeed {
                    bound_m_s: one.bound_m_s.max(other.bound_m_s),
                    interval_m_s: holds_both(one.interval_m_s, other.interval_m_s),
                    is_floor: one.is_floor || other.is_floor,
                    ..one
                }),
            },
            landing: self.landing.and_as(other.landing, |one, other| {
                let bound = |landing: &Landing| landing.mean_descent_rate_bound_m_s;
                if bound(&other) > bound(&one) {
                    other
                } else {
                    one
                }
            }),
            flight_time: self.flight_time.and_as(other.flight_time, |one, other| {
                if other.bound_s > one.bound_s {
                    other
                } else {
                    one
                }
            }),
            drogue_descent: self.drogue_descent.and_as(other.drogue_descent, wider),
            main_descent: self.main_descent.and_as(other.main_descent, wider),
            ..self
        }
    }
}

/// Every reading of a log withheld for one reason.
fn all_withheld(log: &FlightLog, source: Option<Source>, reason: Reason, detail: &str) -> Readings {
    Readings {
        source,
        sample_interval_s: None,
        step_m: None,
        median_window_s: None,
        peak_bound_m: None,
        pad_altitude_m: None,
        pad_bound_m: None,
        ends_on_the_climb: false,
        liftoff: Reading::withheld(reason, detail),
        apogee: Reading::withheld(reason, detail),
        max_speed: Reading::withheld(reason, detail),
        max_acceleration: Reading::withheld(reason, detail),
        burnout: Reading::withheld(reason, detail),
        landing: Reading::withheld(reason, detail),
        // Left with no detail, for `read` to fill from what they need.
        flight_time: Reading::withheld(reason, ""),
        drogue_descent: Reading::withheld(reason, ""),
        main_descent: Reading::withheld(reason, ""),
        accelerometer: None,
        day_air: None,
        pad_pressure_altitude: None,
        stated_ground_elevation_m: log
            .stated
            .ground_elevation_msl_m
            .filter(|height_m| height_m.is_finite()),
        sensor_temperature: None,
        log_format: Some(log.format),
        pad_s: None,
        pad_placed_within_m: None,
        first_liftoff: None,
        slow_apogee: None,
        fast_descent: None,
    }
}

/// The readings of the height track: liftoff, apogee, the top speed, landing and the descent
/// under each canopy. The top acceleration, burnout and the flight time are left for [`read`], with
/// the log's clock from liftoff to apogee in `clock`.
///
/// The rules that tell a sensor that stopped need the logger's step. Where the log doesn't state it, the heights are read
/// twice, with the step they all share and with the smallest gap between them, and each reading is the one that claims
/// less ([`Readings::and`]). The gap between a slow log's few heights would let seconds at one height, or a climb the
/// log never held, pass. A shared step finer than the logger's own would take noise across one of its steps for a climb.
fn heights(log: &FlightLog, clock: &mut Clock) -> Readings {
    if let Err(detail) = check_record(log) {
        return all_withheld(log, None, Reason::BadRecord, &detail);
    }
    let track = match track(log) {
        Ok(track) => track,
        Err((reason, detail)) => return all_withheld(log, None, reason, &detail),
    };
    if track.source == Source::Gnss {
        let mut readings = all_withheld(
            log,
            Some(track.source),
            Reason::ReceiverLag,
            "the log's only height is a GNSS receiver's, whose navigation filter lags a climb and \
             overshoots its top by more than a barometer's bounds allow",
        );
        readings.liftoff = Reading::withheld(
            Reason::ReceiverDropout,
            "the log's only height is a GNSS receiver's, whose fix drops out or lags at liftoff",
        );
        readings.landing = Reading::withheld(
            Reason::Needs,
            "landing is found against the pad after apogee, and liftoff and apogee were withheld",
        );
        return readings;
    }
    let track = track.samples();
    let readings = heights_by(log, &track, track.shared_part, clock);
    if track.shared_part < 1.0 {
        readings.and(heights_by(log, &track, 1.0, clock))
    } else {
        readings
    }
}

/// [`heights`] of a track, a sensor that stopped told by `part` of the smallest gap between its heights as the logger's step.
fn heights_by(log: &FlightLog, track: &Track, part: f64, clock: &mut Clock) -> Readings {
    let every = |source, reason, detail: &str| all_withheld(log, source, reason, detail);
    let source = Some(track.source);
    let time = &track.time_s;
    let n = time.len();
    let mut steps: Vec<f64> = time.windows(2).map(|pair| pair[1] - pair[0]).collect();
    let (Some(interval), true) = (median(&mut steps), n >= 3) else {
        return every(
            source,
            Reason::TooShort,
            &format!("the track has {n} samples, too few to take a reading from"),
        );
    };
    if interval > MAX_INTERVAL_S {
        let mut readings = every(
            source,
            Reason::SampledTooSlowly,
            &format!(
                "the track's samples come every {interval:.3} s, slower than the {MAX_INTERVAL_S} s \
                 the readings were checked at. A clock in milliseconds read as seconds looks so"
            ),
        );
        readings.sample_interval_s = Some(interval);
        return readings;
    }
    if interval < MIN_INTERVAL_S * (1.0 - 1e-3) {
        let mut readings = every(
            source,
            Reason::SampledTooFast,
            &format!(
                "the track's samples come every {interval:.3e} s, faster than the {MIN_INTERVAL_S} \
                 s, 500 samples a second, the readings were checked at"
            ),
        );
        readings.sample_interval_s = Some(interval);
        return readings;
    }
    let half = half_window(interval);
    // Invariant: at MIN_INTERVAL_S the window holds 75 samples either side, far under the cap.
    debug_assert!(half <= MAX_MEDIAN_HALF_WINDOW, "{half}");
    let coarse = match track.pressure_step_pa {
        Some(step) if step > MAX_PRESSURE_STEP_PA => Some(format!(
            "the track's pressure moves in steps of {step:.1} Pa, coarser than the \
             {MAX_PRESSURE_STEP_PA} Pa the readings were checked at"
        )),
        None if track.step_m > MAX_STEP_M => Some(format!(
            "the track moves in steps of {:.2} m, coarser than the {MAX_STEP_M} m the readings \
             were checked at",
            track.step_m
        )),
        _ => None,
    };
    if let Some(detail) = coarse {
        let mut readings = every(source, Reason::StepTooCoarse, &detail);
        readings.sample_interval_s = Some(interval);
        readings.step_m = Some(track.step_m);
        return readings;
    }
    let step = track.step_m;
    let bound = peak_bound_m(half, interval);
    #[expect(
        clippy::cast_precision_loss,
        reason = "a window of a few samples converts exactly"
    )]
    let window_s = 2.0 * half as f64 * interval;
    let mut readings = every(source, Reason::TooShort, "");
    readings.sample_interval_s = Some(interval);
    readings.step_m = Some(step);
    readings.median_window_s = Some(window_s);
    readings.peak_bound_m = Some(bound);

    // The climb: where the filtered track first rises `rise` above where the log starts, twice
    // the pad's allowance and step, which the pad's noise doesn't reach (the allowance is the
    // most it lifts the filtered pad), from below at the start or from above at the climb.
    let rise = 2.0 * (LIFTOFF_ALLOWANCE_M + step);
    let settled = match settle_start(log, track, (half, interval), rise) {
        Ok(settled) => settled,
        Err(NoStart::NoClimb) => return no_climb(readings, rise),
        Err(NoStart::Withheld { reason, detail }) => {
            return withhold_heights(readings, reason, &detail);
        }
    };
    let Settled {
        start,
        pad:
            Pad {
                height_m: pad,
                error_m: samples_error_m,
                gap_m: level_gap_m,
            },
        later,
        first_rows,
        rest_above_m,
        leaves_above_m,
        past_the_zero,
    } = settled;
    let Start {
        heights,
        filtered,
        gaps,
        long,
        holes,
        cuts,
        slows,
        head,
        apogee_index,
        climb,
        pad_from,
        on_pad,
        stay_s,
        climbed_m,
        short_pad,
        start_m,
        pad_fall,
        ..
    } = start;
    let pad_error_m = samples_error_m + level_gap_m;
    let heights = &heights;
    let short_detail = short_pad_detail(rise, stay_s, climbed_m);
    let fall_detail = pad_fall.as_ref().map(fall_detail);
    readings.pad_altitude_m = Some(pad);
    readings.pad_bound_m = Some(pad_error_m);
    // The day's air over the span the pad was taken from; a short pad's, at the log's start.
    let pad_span_s = if short_pad {
        (time[head], time[head])
    } else {
        (time[pad_from], time[on_pad - 1])
    };
    // Whether the file starts in the climb by its format's own rule, which then places the pad.
    let from_the_climb = track.pad_below.is_some();
    readings.pad_placed_within_m = from_the_climb.then_some(pad_error_m);
    // The log's start stands above the pad where its file starts in the climb.
    let above_m = if from_the_climb { -pad } else { 0.0 };
    readings.day_air = day_air::day_air(log, pad_span_s, above_m);
    readings.pad_pressure_altitude = day_air::pad_pressure_altitude(log, pad_span_s, above_m)
        .map(|(height_m, from)| PadPressureAltitude { height_m, from });
    // How far the filtered pad reaches from its median, at least the allowance, which is all a
    // short pad, with no samples of it, has; liftoff is the last sample before apogee within that
    // and a step of the pad.
    let pad_samples = if short_pad {
        &[][..]
    } else {
        &filtered[pad_from..on_pad]
    };
    let reach = pad_samples
        .iter()
        .filter(|h| h.is_finite())
        .map(|h| (h - pad).abs())
        .fold(LIFTOFF_ALLOWANCE_M, f64::max);
    let allowance = reach + step;
    let climb_height = LIFTOFF_HEIGHT_M.max(allowance + step);
    let top = filtered[apogee_index];
    if top < pad + climb_height {
        return no_climb(readings, climb_height);
    }
    // Liftoff: the last sample before apogee within the pad's allowance. A log with none, its
    // pad short, starts above its zero's allowance: after liftoff, and its climb is searched from
    // its start.
    let level = pad + allowance;
    // The filter's first windows are cut short and lean to the climb, so there a sample that has stood
    // within the allowance since the track's first counts too. A file that starts in the climb by its
    // format's own rule has none.
    let last_on_the_pad = |heights: &[f64], filtered: &[f64], head: usize| {
        if from_the_climb {
            return None;
        }
        let read = filtered[..apogee_index]
            .iter()
            .rposition(|h| *h <= level)
            .filter(|k| *k >= head);
        let held = heights[..apogee_index.min(head + half)]
            .iter()
            .enumerate()
            .skip(head)
            .take_while(|(_, h)| h.is_nan() || **h <= level)
            .filter(|(_, h)| h.is_finite())
            .last()
            .map(|(k, _)| k);
        read.max(held)
    };
    let on_the_pad = last_on_the_pad(heights, &filtered, head);
    // The same read without the log's first samples.
    let later_on_the_pad = later
        .as_ref()
        .and_then(|later| last_on_the_pad(&later.heights, &later.filtered, later.head));
    // Nor is there one where only the log's first samples are within it: they may be bad.
    let by_first_alone = on_the_pad.is_some() && later.is_some() && later_on_the_pad.is_none();
    let first_on_the_pad = on_the_pad.filter(|_| by_first_alone);
    let on_the_pad = on_the_pad.filter(|_| !by_first_alone);
    let first = on_the_pad.unwrap_or(head);

    // A top whose window reaches the log's first samples may be a bad one's. Next to a long gap the line
    // reaches further than the median does, so there it is one that isn't the top without them.
    let moved = |later: &Start| {
        later.apogee_index != apogee_index
            || later.filtered[apogee_index].total_cmp(&top).is_ne()
            || apogee_index < first_rows + half
    };
    if later.as_ref().is_some_and(moved) {
        let detail = format!(
            "the track's top, at {:.2} s, stands within reach of the log's first {FIRST_SAMPLES} \
             samples, one or two of which may be bad",
            time[apogee_index]
        );
        return withhold_heights(readings, Reason::TooShort, &detail);
    }

    // The track's step leaves the peak flat over a run of samples: the apogee is the run's
    // middle.
    let run_end = apogee_index
        + filtered[apogee_index..]
            .iter()
            .take_while(|h| **h == top)
            .count()
        - 1;
    // The median's reach at the top, and how low it can read one there: more than on the whole where
    // the log samples slower by then and its windows have no samples left to give up.
    let half_there = if slows {
        gaps::places_at(time, apogee_index, half)
    } else {
        half
    };
    let lost_m = if slows || half == 1 {
        gaps::lost_at_a_top_m(time, (apogee_index, run_end), half_there)
    } else {
        gaps::lost_by_count_m(time, heights, &gaps, (apogee_index, run_end, top), half)
    };
    // The intervals' shares were fitted on logs that don't slow, so what this one loses is held apart.
    let lost_m = if lost_m > bound { lost_m } else { 0.0 };
    // A coast is that far below its top for this long either side, so the median's highest sample may
    // stand anywhere in it.
    let lost_s = (2.0 * lost_m / STANDARD_GRAVITY_MPS2).sqrt();
    let bound = bound.max(lost_m);
    readings.peak_bound_m = Some(bound);
    // The log ends, for its heights, at the last that holds one: blank cells after it hold none.
    let last_held = filtered
        .iter()
        .rposition(|h| h.is_finite())
        .unwrap_or(n - 1);
    // How far a track falls past its top for sure: more than twice its noise and step.
    let top_step = track.step_at(top);
    let least = 2.0 * (NOISE_M + top_step);
    let stay_step = top_step * part;
    let stirs_m = 2.0 * (NOISE_M + stay_step);
    let held = gaps::held(time, heights, &filtered);
    let top_place = held.partition_point(|(k, ..)| *k < apogee_index);
    // The last sample before the top that the pad and its noise may hold. Every one after is in flight.
    // Another level the track rests at too, above the pad read, counts only where the zero bears it out: a sensor may have
    // stuck there in the climb. And a bad first sample can lift the median of a good one, so one that stands on the pad as
    // logged, and without the first ones, counts too.
    // A pad that drifts for hours before the flight takes its level with it.
    let pad_now_m = if short_pad || from_the_climb {
        pad
    } else {
        gaps::drifted_to_m(
            &held[..top_place],
            pad_span_s.1 - pad_span_s.0,
            pad,
            stay_step,
        )
    };
    let on_a_pad_at = |level_m: f64, k: usize, h: f64| {
        let on_pad_m = level_m + leaves_above_m + stirs_m;
        h <= on_pad_m || later_on_the_pad.is_some_and(|last| k <= last && heights[last] <= on_pad_m)
    };
    let last_on_a_pad_at = |level_m: f64| {
        held[..top_place]
            .iter()
            .rposition(|(k, _, h)| on_a_pad_at(level_m, *k, *h))
            .filter(|_| !from_the_climb)
    };
    let on_the_pad_at = |k: usize, h: f64| on_a_pad_at(pad_now_m, k, h);
    let on_pad_place = last_on_a_pad_at(pad_now_m);
    let in_flight = on_pad_place
        .map_or_else(
            || held.partition_point(|(k, ..)| *k < climb),
            |place| place + 1,
        )
        .min(top_place);
    // Whether the track comes into its top straighter than any coast. A stay may be too short to be told, so every climb is
    // asked. A log that ends on the climb has no top to ask of: the rocket went at least that high.
    let climbs_out = run_end + half >= last_held;
    let interval_s = local_interval(time, apogee_index);
    let straight = (!climbs_out)
        .then(|| {
            gaps::comes_in_straight(
                &held,
                (half == 1).then_some(heights),
                (in_flight, top_place),
                interval_s,
                stirs_m,
            )
        })
        .flatten();
    // Where the track stays at one height longer than a flight can. If the log ends in such a stay, the
    // rocket may have gone on up, and the apogee is a floor. So it is where the median's count of samples
    // reaches the log's end, even if the log's rate there asks for fewer.
    let stays_by = |walk: gaps::Walk| {
        let mut stays = gaps::stays(
            time,
            &gaps::as_sampled(&held, heights, &cuts, half),
            (in_flight, top_place),
            &gaps,
            (stay_step, stirs_m),
            walk,
        );
        // A bad first sample may stand at the very height the sensor sticks at later, and hide that it does. So the track is
        // asked without the first samples too. The last of them stands for the pad there, at no height of its own, so a stay may
        // begin right after it. Where no sample after them is on the pad, as where the log's zero shows that the level they are
        // followed by isn't it, the whole of that track is in flight.
        if n > first_rows && !from_the_climb {
            let (heights, filtered, cuts) =
                later.as_ref().map_or((heights, &filtered, &cuts), |later| {
                    (&later.heights, &later.filtered, &later.cuts)
                });
            let pad_at = first_rows - 1;
            let mut seen = vec![(pad_at, time[pad_at], f64::NEG_INFINITY)];
            seen.extend(gaps::held(time, heights, filtered));
            let top_place = seen.partition_point(|(k, ..)| *k < apogee_index);
            let in_flight = seen[..top_place]
                .iter()
                .rposition(|(k, _, h)| on_the_pad_at(*k, *h))
                .map_or(0, |place| place + 1)
                .min(top_place);
            let further = gaps::stays(
                time,
                &gaps::as_sampled(&seen, heights, cuts, half),
                (in_flight, top_place),
                &gaps,
                (stay_step, stirs_m),
                walk,
            );
            for stay in further {
                let known = |known: &gaps::Stay| {
                    known.gap.from_s < stay.gap.to_s && stay.gap.from_s < known.gap.to_s
                };
                if !stays.iter().any(known) {
                    stays.push(stay);
                }
            }
        }
        // A sensor that lets go still has to catch up. Where it does so right up to the track's top, the rocket may have been
        // higher all that while, so the stay counts as lasting to there. Only the last before the top can, and every one that
        // shares samples with it: one stop is found again from each height the track climbs past, and those found later start
        // inside it, where no speed of the climb is left to read.
        let ends = stays.iter().filter(|stay| !stay.to_the_end);
        let last = ends
            .map(|stay| stay.gap.after)
            .filter(|after| *after < apogee_index)
            .max();
        if let Some(after) = last
            && !climbs_out
            && (straight.is_some()
                || gaps::caught_up_late(&held, (after, top_place), interval_s, stirs_m))
        {
            stays.sort_by_key(|stay| std::cmp::Reverse(stay.gap.after));
            let mut from = after;
            for stay in stays
                .iter_mut()
                .filter(|stay| !stay.to_the_end && stay.gap.after <= after)
            {
                if stay.gap.after < from {
                    break;
                }
                from = from.min(stay.gap.before);
                stay.gap.after = apogee_index;
                stay.gap.to_s = time[apogee_index];
                stay.gap.hides = gaps::Hides::Behind;
            }
        }
        stays
    };
    let stays = stays_by(gaps::Walk::Whole);
    // The climb asked again from each fall can only show that the rocket may have gone higher, or that the top speed doesn't
    // stand.
    let after_falls = stays_by(gaps::Walk::FromEachFall);
    // A stay before the top that was told holds what the straight climb shows, where the track coasted into it: then its bound
    // is off the climb's speed. After an earlier stay the track only catches up, which bounds nothing. Then, and where none was
    // told, the straight climb stands on its own. An earlier stay that ended below the top bounds nothing of it either.
    let told = |stay: &gaps::Stay| {
        let from = held
            .partition_point(|(k, ..)| *k < stay.gap.before)
            .min(top_place);
        !stay.to_the_end
            && stay.gap.hides == gaps::Hides::Behind
            && gaps::coasts_into(&held, (in_flight.min(from), from), interval_s)
    };
    let fell_behind = straight.filter(|_| !stays.iter().any(told));
    let is_floor = climbs_out || stays.iter().any(|stay| stay.to_the_end);
    readings.ends_on_the_climb = is_floor;
    // The rocket flew on through a stay that ends, so it hides a speed as it hides a top.
    let still_in = |walks: &[&[gaps::Stay]]| {
        let ended = walks
            .iter()
            .copied()
            .flatten()
            .filter(|stay| !stay.to_the_end);
        let mut still: Vec<Gap> = ended.map(|stay| stay.gap).collect();
        still.sort_by(|a, b| a.from_s.total_cmp(&b.from_s));
        still
    };
    let still = still_in(&[&stays]);
    let apogee_s = 0.5 * (time[apogee_index] + time[run_end]);
    let height = top - pad;
    let bound_but_pad = (TEMPERATURE_SHARE + barometer_gain_share(height)) * height.abs()
        + NOISE_M
        + DRIFT_M_PER_S * (apogee_s - time[0])
        + step
        + top_step
        + bound;
    // With no zero, the samples are all there is to place the pad by. Where they may leave it
    // further off than the rest of the apogee's bound, they don't. Two levels the track rests at
    // are each a pad's own, so the gap between them isn't counted.
    if !track.zeroed && samples_error_m > bound_but_pad {
        let detail = format!(
            "the log's first samples may stand {} m from the pad, more than the rest \
             of the apogee's bound, {} m, and the track has no zero to place the \
             pad by. Either the log starts after liftoff, as a logger recording from launch does, or \
             it holds too little of the pad",
            meters(samples_error_m),
            meters(bound_but_pad)
        );
        // No reading stands on this pad, so none is given for a fit to stand on, nor the air over it for a
        // correction to.
        readings.pad_altitude_m = None;
        readings.pad_bound_m = None;
        readings.day_air = None;
        readings.pad_pressure_altitude = None;
        return withhold_heights(readings, Reason::ShortPad, &detail);
    }
    let own_bound = bound_but_pad + pad_error_m;
    // What the first samples or another level add to the pad's error says nothing of a climb the log doesn't hold. So the
    // checks for one, which ask for half the bound, take only the pad's own noise, or the drift of a word's zero.
    let of_the_pad_m = if zero_by_word(log, track) {
        PAD_ZERO_M
    } else {
        0.5 * rise
    };
    let hiding_bound = bound_but_pad + samples_error_m.min(of_the_pad_m);

    // A coast loses g t²/2 in the last t before its top, and a track on a clock a thousand times
    // too slow next to nothing: a track must lose more than twice its noise and step.
    let before_top = time[apogee_index] - COAST_CHECK_S;
    // The gaps the apogee may lie in: those beside the top, before the track falls from it by more
    // than twice its noise and step. An interval past the longest the bounds were checked at is one
    // whether or not the log samples so throughout.
    let beside: Vec<Gap> = gaps::beside_top(&held, top_place, top, least, SPEED_WINDOW_S)
        .into_iter()
        .filter(|gap| gap.is_long() || gaps::at(&holes, gap.before).is_some())
        .collect();
    // Over a long gap before the top the loss says nothing: it is looked for before the gap.
    let climbed = beside
        .iter()
        .find(|gap| gap.is_long() && gap.before < apogee_index);
    let coast_from = climbed.map_or(before_top, |gap| gap.from_s - COAST_CHECK_S);
    if coast_from > time[first] {
        let index = time.partition_point(|t| *t <= coast_from).saturating_sub(1);
        let lost = top - filtered[index];
        if lost <= least {
            let coast = 0.5 * STANDARD_GRAVITY_MPS2 * COAST_CHECK_S * COAST_CHECK_S;
            let end = climbed.map_or("its top", |_| "the gap before its top");
            let detail = format!(
                "the track loses {lost:.2} m in the {COAST_CHECK_S} s before {end}. That is no \
                 more than twice its noise and step ({least:.1} m), where a coast loses \
                 {coast:.0} m. So either the track's clock is in another unit, such as \
                 milliseconds read as seconds, or it isn't a height"
            );
            let mut withheld = with_track_of(
                &readings,
                every(source, Reason::SlowerThanFreeCoast, &detail),
            );
            withheld.pad_altitude_m = readings.pad_altitude_m;
            withheld.pad_bound_m = readings.pad_bound_m;
            return withheld;
        }
    }
    // A coast doesn't fall and rise again: a track that falls more than twice its noise and step
    // below a peak in the last [`COAST_CHECK_S`] before its top, then climbs to it, holds a top
    // that isn't the coast's, as a deployment's disturbance after apogee does when it lasts longer
    // than the median takes out. Which is the apogee can't be told.
    let window = time
        .partition_point(|t| *t < before_top)
        .max(first)
        .min(apogee_index);
    let mut peak = (f64::NEG_INFINITY, window);
    let mut fall = (0.0, window, window);
    for (index, height) in filtered.iter().enumerate().take(apogee_index).skip(window) {
        if *height > peak.0 {
            peak = (*height, index);
        }
        if peak.0 - height > fall.0 {
            fall = (peak.0 - height, peak.1, index);
        }
    }
    // Nor does a coast climb into its top as fast as a spike does and fall from it as fast. Slowing
    // at `a`, gravity and drag's upward share, a coast climbs `a Δ²/2` in its last Δ, and `a < 2g`
    // while that share, `ρ |v| v_z / (2β)`, is under g: over the last second at sea level, for a
    // ballistic coefficient β = m/(C_D A) over 24 kg/m² on a vertical coast and over 150 kg/m² at
    // 120 m/s across, where a 29 mm rocket of 0.3 kg has about 800. And nothing falls from its top
    // faster than gravity pulls it. The filtered top can trail the true one, but only while the
    // track falls less than its noise and step twice over and the median's window, `w`, lets it:
    // a fall from rest gathers at most `v = √(2g (2(N + s) + g w²/8))` by then, and from the
    // windows' first sample to their last, `L`, falls no more than `v L + g L²/2`. A parachute
    // open before apogee slows the climb harder than that, but not the fall; a charge that lifts
    // the bay's pressure at the top drops the track faster, after the coast's own climb. A track
    // that climbs and falls faster than both, past twice its noise and step, holds a spike at its
    // top, and which is the apogee can't be told. Checked over [`SPIKE_CHECK_S`] either side of
    // the top, or two samples.
    let span_s = SPIKE_CHECK_S.max(2.0 * interval);
    let back = time
        .partition_point(|t| *t <= time[apogee_index] - span_s)
        .saturating_sub(1);
    let climbed = top - filtered[back];
    let climb_s = time[apogee_index] - time[back];
    let climb_most = STANDARD_GRAVITY_MPS2 * climb_s * climb_s + least;
    let window_at = |index: usize| {
        time[(index + half_there).min(n - 1)] - time[index.saturating_sub(half_there)]
    };
    let held_m = least + STANDARD_GRAVITY_MPS2 * window_at(apogee_index).powi(2) / 8.0;
    let gathered_m_s = (2.0 * STANDARD_GRAVITY_MPS2 * held_m).sqrt();
    let falling = (run_end + 1..n)
        .take_while(|&index| time[index] - time[run_end] <= span_s)
        .find_map(|index| {
            let fallen = top - filtered[index];
            let over_s = time[(index + half_there).min(n - 1)]
                - time[apogee_index.saturating_sub(half_there)];
            let most =
                gathered_m_s * over_s + 0.5 * STANDARD_GRAVITY_MPS2 * over_s * over_s + least;
            (fallen > most).then_some((fallen, index, most))
        });
    let spike = falling
        .filter(|_| back >= first && climbed > climb_most)
        .map(|(fallen, index, most)| {
            format!(
                "the track climbs {climbed:.1} m into its top at {:.2} s in {climb_s:.2} s. That is \
                 more than the {climb_most:.1} m a coast slowing at twice gravity climbs. The \
                 track falls {fallen:.1} m from it by {:.2} s, more than the {most:.1} m a body at rest \
                 there can fall. Each is past twice its noise and step. Its top is a spike, such \
                 as a charge's, so which is the apogee can't be told",
                time[apogee_index], time[index]
            )
        });
    let disturbed = spike.or_else(|| {
        (fall.0 > least).then(|| {
        let (fallen, from, to) = fall;
        format!(
            "the track falls {fallen:.1} m from a peak at {:.2} s to {:.2} s. That is more than \
             twice its noise and step ({least:.1} m). The track then climbs to its top at {:.2} s. \
             A coast doesn't fall and then climb, and a disturbance after apogee, such as the \
             deployment's, does, so which is the apogee can't be told",
            time[from], time[to], time[apogee_index]
        )
    })
    });

    // Liftoff is read late by the time the rocket takes to climb out of the pad's reach, once
    // above it and once below, at the least acceleration off the pad, and by a sample either side.
    // The pad's own level may stand as high by its noise again, unless its error holds that.
    // Before a fall into the climb, the rocket may have left the pad at any time from the last
    // sample within the pad's allowance before the fall, read so, to the climb's: the bound
    // reaches back over the fall. A log with no such sample may have started off the pad.
    // The interval after it runs to the end of a gap that opens by it, as the rocket may have
    // left anywhere in it; beside a long gap, liftoff isn't read. A logger may also hold the pad's
    // height for a while as the rocket climbs. The next sample then stands high above the pad. Where that
    // same least acceleration takes longer to climb there than all that, the bound reaches back by the longest
    // climb there: a boost at it, and then a coast.
    let climb_s = |reach_m: f64| (4.0 * reach_m / LIFTOFF_ACCELERATION_M_S2).sqrt();
    // What the pad's error alone adds.
    let lifted_pad_s = climb_s(allowance + pad_error_m) - climb_s(allowance);
    let swing_s =
        climb_s(allowance + pad_error_m.max(0.25 * rise)) - climb_s(allowance + pad_error_m);
    // It is read early where the pad's noise lifts the track out of that reach while the rocket is
    // still on the pad: the level was read with its noise the other way, or the barometer has
    // drifted since. So the rocket may leave as late as the last sample within the rise, the noise
    // at both ends, and the drift.
    let pad_time_s = time[pad_from];
    let still_m = |t: f64| rise + rest_above_m + DRIFT_M_PER_S * (t - pad_time_s);
    let still_at = filtered[..apogee_index]
        .iter()
        .zip(time)
        .rposition(|(h, t)| *h <= pad + still_m(*t));
    let usual_s = |liftoff: usize| {
        let after_s =
            gaps::opening(&gaps, liftoff, half).map_or(0.0, |gap| gap.to_s - time[liftoff]);
        climb_s(allowance + pad_error_m) + 2.0 * local_interval(time, liftoff).max(after_s)
    };
    let climbed_out_s = |liftoff: usize| usual_s(liftoff) + swing_s;
    let jumped_s = |liftoff: usize| {
        let (_, next_s, next_m) = held.iter().find(|(index, ..)| *index > liftoff)?;
        let climbed_m = (next_m - pad + step).max(0.0);
        let over_s = next_s - time[liftoff];
        let boosts_s = (2.0 * climbed_m / LIFTOFF_ACCELERATION_M_S2).sqrt() - over_s;
        // The motor may have burned out below, and a coast then takes longest where the climb ends in its top.
        let share = 1.0 / LIFTOFF_ACCELERATION_M_S2 + 1.0 / STANDARD_GRAVITY_MPS2;
        (boosts_s > usual_s(liftoff)).then(|| (2.0 * climbed_m * share).sqrt() - over_s)
    };
    // Where only the first samples stand on the pad, liftoff is worked out from them all the same, for the smoother.
    let stood = on_the_pad.or(first_on_the_pad);
    // To the sample after one. An interval passes over a gap by the reading itself ([`Beside::interval`]).
    let beside_s = |index: usize| gaps::interval_beside(time, &gaps, index, interval);
    // How long past the reading that is, where it is past the bound of a pad that holds still. The rocket may leave in a gap
    // after that sample, so it is passed over here.
    let late_s = stood.zip(still_at).and_then(|(liftoff, still)| {
        let past_s = time[still] - time[liftoff];
        let late_s = past_s + local_interval(time, still);
        (late_s > climbed_out_s(liftoff)).then_some(late_s)
    });
    // The first samples may be bad, so where liftoff reads elsewhere without them, it may be there.
    let apart = on_the_pad
        .zip(later_on_the_pad)
        .filter(|(liftoff, without)| liftoff != without)
        .map(|(liftoff, without)| {
            (
                time[without] - time[liftoff],
                climbed_out_s(without),
                local_interval(time, without),
            )
        });
    // How far past the reading the two let the truth lie, before it and after, and the bound they need.
    let reach_s = (late_s.is_some() || apart.is_some()).then(|| {
        let (early_s, later_s) = match apart {
            Some((by_s, bound_s, _)) if by_s < 0.0 => (bound_s - by_s, 0.0),
            Some((by_s, _, next_s)) => (0.0, by_s + next_s),
            None => (0.0, 0.0),
        };
        (
            early_s,
            late_s.map_or(later_s, |late_s| later_s.max(late_s)),
        )
    });
    let further_s = apart
        .map_or(0.0, |(by_s, bound_s, _)| by_s.abs() + bound_s)
        .max(late_s.unwrap_or(0.0));
    let lifted = stood.and_then(|liftoff| {
        // With no sample after the first ones on the pad, the rocket had left it by the next.
        let left_by_s = if by_first_alone {
            later
                .as_ref()
                .map_or(0.0, |later| time[later.head] - time[liftoff])
        } else {
            0.0
        };
        let bound_s = climbed_out_s(liftoff)
            .max(further_s)
            .max(left_by_s)
            .max(jumped_s(liftoff).unwrap_or(0.0));
        // A shorter gap in that time before it counts whole: the clock may have jumped by it.
        let bound_s = bound_s + gaps::met_s(&gaps, time[liftoff], -bound_s);
        // A longer interval that starts in that time after it may hold it.
        let bound_s = holes
            .iter()
            .filter(|hole| (0.0..bound_s).contains(&(hole.from_s - time[liftoff])))
            .map(|hole| hole.to_s - time[liftoff])
            .fold(bound_s, f64::max);
        match &pad_fall {
            None => Some((liftoff, bound_s)),
            Some(fall) => filtered[head..fall.begin]
                .iter()
                .rposition(|h| (h - pad).abs() <= allowance)
                .map(|rested| (liftoff, bound_s + time[liftoff] - time[head + rested])),
        }
    });
    // What of the bound the interval's shares leave out: they were fitted on pads that hold still.
    // A height held into the climb is no such pad's: the rocket may have left that much before the reading,
    // so the pad it stood on ends there.
    let left_out_s = |liftoff: usize| {
        let (climbs_s, back_s) = (climbed_out_s(liftoff), jumped_s(liftoff).unwrap_or(0.0));
        // Heights past any a flight has make both infinite, and nothing is left out of such a bound.
        (climbs_s.max(further_s).max(back_s) - (climbs_s - swing_s).max(back_s)).max(0.0)
    };
    // A long gap within the bound of it may hold it: lost samples hide it, and a clock that jumped
    // on leaves the truth on the gap's far side.
    let left_in_gap = lifted.and_then(|(liftoff, bound_s)| {
        long.iter()
            .find(|gap| gap.from_s < time[liftoff] + bound_s && gap.to_s > time[liftoff] - bound_s)
    });
    let lifted = lifted.filter(|_| left_in_gap.is_none());
    let first_lifted = lifted.filter(|_| by_first_alone);
    let lifted = lifted.filter(|_| !by_first_alone && !past_the_zero);
    // Its interval, which none is given of where the pad falls into the climb.
    let (beside_liftoff, lifted_within_s) =
        lifted
            .filter(|_| pad_fall.is_none())
            .map_or_else(Default::default, |(index, _)| {
                // No share was fitted on a pad's height held into the climb: the interval reaches as far as the bound.
                let reach_s = jumped_s(index).map_or(reach_s, |back_s| {
                    let (early_s, late_s) = reach_s.unwrap_or_default();
                    Some((early_s.max(back_s), late_s))
                });
                let fitted = Fitted {
                    // The bound of a log with a sure, still pad and no gap there.
                    own_bound_s: climb_s(allowance) + 2.0 * beside_s(index),
                    pad_s: lifted_pad_s,
                    reach_s,
                };
                let opening = gaps::opening(&gaps, index, half);
                Beside::interval(
                    interval::LIFTOFF_SHARES,
                    time[index],
                    &fitted,
                    (&gaps, opening),
                )
            });
    let liftoff_of = |(index, bound_s): (usize, f64)| Liftoff {
        time_s: time[index],
        bound_s,
        unfitted_s: left_out_s(index),
        interval_s: None,
        source: track.source,
        provenance: Provenance::Measured,
        method: Method::LastOnThePad,
    };
    readings.liftoff = match lifted {
        None if left_in_gap.is_some() => Reading::withheld(
            Reason::TrackGap,
            left_in_gap.map_or_else(String::new, |gap| {
                format!(
                    "{}, and the rocket may have left the pad in that gap",
                    gap.words()
                )
            }),
        ),
        None if from_the_climb && pad_fall.is_some() => Reading::withheld(
            Reason::DisturbedPad,
            format!(
                "the file starts in the climb, after liftoff, and its heights fall {:.1} m before they \
                 climb: a disturbance in its first samples",
                pad_fall.as_ref().map_or(0.0, |fall| fall.depth_m)
            ),
        ),
        None if fall_detail.is_some() => Reading::withheld(
            Reason::DisturbedPad,
            format!(
                "{}, and no sample before the fall is within the pad's {allowance:.1} m \
                 allowance, so the rocket may have left the pad before the log starts",
                fall_detail.clone().unwrap_or_default()
            ),
        ),
        Some(lifted) => Reading::Read(Liftoff {
            // The shares were fitted on liftoffs off a resting pad, not on a bound reaching back
            // over a fall, where the truth can lie at its far end, nor on the pad's error, which
            // can lie either way of them.
            interval_s: lifted_within_s,
            ..liftoff_of(lifted)
        }),
        None if track.pad_below.is_some_and(|below| !below.says) => Reading::withheld(
            Reason::ShortPad,
            format!(
                "the file starts in the climb, but its first rows are missing or too few to say how far \
                 up: it may be anywhere to {:.0} m above the pad",
                rrc3::ARMING_ALTITUDE_M
            ),
        ),
        None if from_the_climb => Reading::withheld(
            Reason::ShortPad,
            format!(
                "the file starts in the climb, {:.1} m above the pad if the RRC3 kept the arming \
                 altitude of 300 ft it ships with: it holds the second before the rocket passed that",
                -pad
            ),
        ),
        None if past_the_zero => Reading::withheld(
            Reason::ShortPad,
            format!(
                "the log stays at {pad:.1} m after its first samples, more than {PAD_ZERO_M:.1} m above the \
                 logger's zero, and one of those samples stands by that zero. The sensor may have stuck \
                 there in the climb, after liftoff"
            ),
        ),
        None if by_first_alone => Reading::withheld(
            Reason::ShortPad,
            format!(
                "only the log's first {FIRST_SAMPLES} samples are within the pad's {allowance:.1} m \
                 allowance, and one or two of them may be bad, so the rocket may have left the pad \
                 before the log starts"
            ),
        ),
        None => Reading::withheld(
            Reason::ShortPad,
            format!(
                "{short_detail}; the track starts {:.2} m above the logger's zero, past the \
                 pad's {allowance:.1} m allowance",
                start_m - pad
            ),
        ),
    };
    if let Reading::Read(liftoff) = &readings.liftoff {
        readings.pad_s = Some(liftoff.earliest_s() - time[head]);
    }
    readings.first_liftoff = first_lifted.map(liftoff_of);
    // The gaps beside the top, as one: the apogee may lie anywhere in it, and its time's bound holds it.
    let within_s = beside
        .iter()
        .fold((apogee_s, apogee_s), |(low, high), gap| {
            (low.min(gap.from_s), high.max(gap.to_s))
        });
    // The clock from liftoff on. Where it may have jumped by more than the two times' bounds leave room
    // for, the time between them isn't given. That holds for burnout's too, which may be read where the
    // apogee is withheld below.
    if let Some((index, ..)) = lifted {
        *clock = Clock::between(
            time,
            (heights, &filtered),
            &gaps,
            (index, apogee_index),
            (index, within_s),
            interval,
        );
    }
    if let Some(detail) = disturbed {
        readings.apogee = Reading::withheld(Reason::DisturbedTop, detail.clone());
        readings.max_speed = Reading::withheld(Reason::DisturbedTop, detail.clone());
        readings.landing = Reading::withheld(Reason::DisturbedTop, detail);
        return readings;
    }
    let speed_from = |heights: &[f64],
                      filtered: &[f64],
                      (gaps, holes, still): (&[Gap], &[Gap], &[Gap]),
                      from: usize| {
        max_speed(
            time,
            (heights, filtered),
            (from, apogee_index),
            pad,
            interval,
            track.source,
            is_floor,
            (gaps, holes, still),
            beside
                .iter()
                .filter(|gap| gap.before >= apogee_index)
                .chain(still.iter().filter(|stay| stay.after > apogee_index))
                .max_by(|a, b| a.to_s.total_cmp(&b.to_s)),
        )
    };
    readings.max_speed = speed_from(heights, &filtered, (&gaps, &holes, &still), first);
    // It stands only as far as the climb asked more strictly bears it out: without the stays the walk from each fall finds,
    // as a sensor's own jump after one would pass for the rocket's speed, and from where the track leaves the pad's level as
    // followed. The pad's own jump on the level read is no climb, and a sensor may have stuck between the two.
    let leaves_at = on_pad_place
        .filter(|_| pad_now_m.total_cmp(&pad).is_ne())
        .map_or(first, |place| held[place].0);
    let more_stay = after_falls.iter().any(|stay| !stay.to_the_end);
    if (more_stay || leaves_at != first) && readings.max_speed.value().is_some() {
        let all = still_in(&[&stays, &after_falls]);
        let stricter = speed_from(heights, &filtered, (&gaps, &holes, &all), leaves_at);
        readings.max_speed = borne_out(
            &readings.max_speed,
            stricter,
            Reason::TrackGap,
            "it is read from where the track leaves the pad's level just before, without the stretches in which the \
             sensor may have stuck",
        );
    }
    // The climb's first fits may reach medians the log's first samples are in: the top speed
    // stands only as far as the climb without them bears it out. Next to a long gap the filter's line
    // reaches further than its medians do, but no fit is taken that close to one.
    let last_reached = (first_rows + half - 1).min(n - 1);
    if let Some(later) = later
        .as_ref()
        .filter(|_| time[first] - 0.5 * SPEED_WINDOW_S <= time[last_reached])
        && readings.max_speed.value().is_some()
    {
        let without = speed_from(
            &later.heights,
            &later.filtered,
            (&later.gaps, &later.holes, &still),
            first.max(first_rows),
        );
        let left_out = format!(
            "the log's first {FIRST_SAMPLES} samples are left out, and one or two of them may be bad"
        );
        readings.max_speed = borne_out(&readings.max_speed, without, Reason::ShortPad, &left_out);
    }
    // A log that starts after liftoff may have missed a faster climb before its first samples. So may one
    // whose pad dips by more than the rise: the climb is searched from as far up as the dip is deep. It
    // shows that it didn't where the speed rises to its peak by more than the noise of three fits: the
    // peak and the slowest are each the extreme of many, and in a coast two fits' noise passes for a rise. A coast only
    // slows, so with no pad the rise is from the first fit, which only noise puts under a later one.
    // Those fits rest neither on the first samples nor on medians whose windows the log's start cuts
    // short, which read a steady climb slow.
    if let Some(speed) = readings.max_speed.value()
        && let (clear, starts) = later
            .as_ref()
            .map_or((&filtered, head), |later| (&later.filtered, later.head))
        // A short pad has no samples of its own to show the dip, so the track shows it, below the pad or the highest level
        // that may be it instead. The jump back up is no climb.
        && let dips_to = (starts..=first).rev().find(|k| clear[*k] < pad + rest_above_m - rise)
        && let jumps = dips_to.is_some_and(|k| {
            let reach_s = 0.5 * (SPEED_WINDOW_S + window_s) + interval;
            speed.time_s - reach_s <= time[k]
        })
        && (on_the_pad.is_none() || reach > rise || dips_to.is_some())
    {
        let (starts, clear_s) = if on_the_pad.is_none() {
            (
                starts,
                time[(starts + half).min(n - 1)] + 0.5 * SPEED_WINDOW_S,
            )
        } else {
            (starts.max(first), time[first])
        };
        let mut before = (starts..n)
            .skip_while(|k| time[*k] < clear_s)
            .take_while(|k| time[*k] < speed.time_s)
            .filter_map(|k| slope(time, clear, k));
        let from_m_s = if on_the_pad.is_none() {
            before.next()
        } else {
            before.min_by(f64::total_cmp)
        };
        let rises = from_m_s.is_some_and(|from| speed.speed_m_s - from > CLIMB_RISE_M_S);
        if speed.time_s - time[starts] < SPEED_WINDOW_S || !rises || jumps {
            readings.max_speed = Reading::withheld(
                Reason::ShortPad,
                format!(
                    "the climb's speed peaks within {SPEED_WINDOW_S} s of where the climb is searched from, or \
                     doesn't rise to its peak by more than the noise of three fits, {CLIMB_RISE_M_S:.0} m/s, and \
                     the log holds no pad, one that dips, or one in its first {FIRST_SAMPLES} samples alone, which may \
                     be bad. The rocket may have climbed faster before"
                ),
            );
        }
    }
    if let Some(detail) = &fall_detail {
        readings.max_speed = Reading::withheld(
            Reason::DisturbedPad,
            format!("{detail}. The climb's first speeds may be the disturbance's"),
        );
    }
    let highest = arg_max(heights).unwrap_or(apogee_index);
    // A sensor at the end of its range, or stuck, stays at one height through the top. That says no
    // more of it than a gap as long, so it counts as one. But the smoother takes those heights for the
    // rocket's, so the apogee goes sooner: past half its bound, which the smoothed one's interval passes.
    let on_pad_at = on_pad_place.map(|place| held[place].0);
    // The first samples may be bad, and slow the climb into the stay, so the speed is asked without them too, as at a
    // gap below. Where the stay begins at one of them, only the fall after it binds.
    let top_while_stuck_m = |gap: &Gap| {
        let from = |heights: &[f64], filtered: &[f64]| {
            gaps::top_while_stuck_m(time, heights, filtered, gap, stay_step, on_pad_at)
        };
        let with_m = if gap.before < head {
            gaps::fell_from_m(&filtered, gap)
        } else {
            from(heights, &filtered)
        };
        later.as_ref().map_or(with_m, |later| {
            with_m.max(if gap.before < later.head {
                gaps::fell_from_m(&filtered, gap)
            } else {
                from(&later.heights, &later.filtered)
            })
        })
    };
    let stuck: Vec<(gaps::Stay, f64)> = stays
        .iter()
        .chain(&after_falls)
        .filter(|stay| !stay.to_the_end)
        .map(|stay| (*stay, (top_while_stuck_m(&stay.gap) - top).max(0.0)))
        .collect();
    let stuck_m = stuck.iter().map(|(_, past_m)| *past_m).fold(0.0, f64::max);
    let hides = stuck
        .iter()
        .find(|(_, past_m)| *past_m >= stuck_m && stuck_m > 0.5 * hiding_bound)
        .map(|(stay, _)| {
            let (from_s, to_s) = (stay.gap.from_s, stay.gap.to_s);
            let sticks = if stay.gap.hides == gaps::Hides::Behind {
                format!(
                    "from {from_s:.2} s for longer than a flight does, and then comes into its top at {to_s:.2} s as no \
                     coast does. The sensor may have stuck, let go and still have been catching up"
                )
            } else {
                format!(
                    "from {from_s:.2} s to {to_s:.2} s, longer than a flight does. The sensor may have reached the end \
                     of its range, or stuck"
                )
            };
            format!(
                "the track stays at one height, {:.1} m above the pad, {sticks}. The \
                 rocket could have coasted {stuck_m:.0} m above the track's top in that time, more than \
                 half the apogee's {hiding_bound:.1} m bound",
                stay.altitude_m - pad
            )
        });
    // Or the log holds none of the climb: from the pad's level its next sample is at the top already, to within
    // what the heights can be off by, and the track only falls from there. A floor says no more than that the
    // rocket was so high, so this is asked of a whole top alone.
    let in_one_interval = on_pad_place.filter(|_| !is_floor).filter(|&place| {
        held.get(place + 1)
            .is_some_and(|(_, _, to_m)| *to_m - held[place].2 > stirs_m && *to_m >= top - stirs_m)
    });
    let no_climb_held = in_one_interval.and_then(|place| {
        let ((before, from_s, from_m), (_, to_s, _)) = (held[place], *held.get(place + 1)?);
        let parted = holes.iter().any(|hole| hole.before == before);
        let why = if parted {
            "Its samples were lost there"
        } else {
            "The logger may have held one height as it climbed, or it samples too slowly for so low a flight"
        };
        let detail = format!(
            "the track goes from {:.1} m above the pad at {from_s:.2} s to its top, {height:.1} m up, \
             at {to_s:.2} s, with no sample between. The log holds none of the climb, so nothing says the \
             rocket went no higher. {why}",
            from_m - pad
        );
        Some((parted, detail))
    });
    // Where samples were lost there, the gap's own rule below says whether the apogee still reads.
    let from_the_pad = no_climb_held
        .as_ref()
        .filter(|(parted, _)| !parted)
        .map(|(_, detail)| detail.clone());
    // Or it jumps to its top from anywhere, across lost samples too, sooner than a coast climbs so far into one. The
    // noise and steps of the two heights may have added `stirs_m` to the climb between them. A jump of no more than half
    // the bound, as a charge at the top can make, isn't asked.
    let too_soon = held[..top_place]
        .iter()
        .rposition(|(.., h)| *h < top - stirs_m)
        .filter(|_| !is_floor)
        .and_then(|place| {
            let ((_, from_s, from_m), (_, to_s, to_m)) = (held[place], *held.get(place + 1)?);
            let climbed_m = to_m - from_m - stirs_m;
            let coasts_s = gaps::least_coast_s(climbed_m.max(0.0), stirs_m);
            let hides = climbed_m > 0.0 && to_m - from_m > 0.5 * hiding_bound;
            (hides && to_s - from_s < coasts_s).then(|| {
                let detail = format!(
                    "the track climbs {:.1} m in {:.2} s, to its top at {to_s:.2} s. A coast takes {coasts_s:.2} s or \
                     more to climb so far into its top. The logger may have held one height as the rocket climbed, \
                     and then nothing says it went no higher. Or something stopped the climb, such as a canopy that \
                     opened at speed",
                    to_m - from_m,
                    to_s - from_s
                );
                (detail, from_m <= pad + stirs_m)
            })
        });
    // Or it climbs into its top straighter than any coast, as a sensor that fell behind and catches up does.
    let fell_behind = fell_behind.filter(|_| !is_floor).map(|straight| {
        format!(
            "the track climbs the last {:.1} m into its top in {:.2} s nearly straight and turns there at once: it stands no \
             more than {:.1} m above the line between the two, and gravity alone bends a coast {:.1} m or more above it. The \
             sensor may have stuck or fallen behind and still have been catching up, and then nothing says the rocket went \
             no higher",
            straight.climbs_m,
            straight.over_s,
            straight.bends_m.max(0.0),
            straight.least_m
        )
    });
    let off_the_pad = from_the_pad.is_some() || too_soon.as_ref().is_some_and(|(_, pad)| *pad);
    let no_climb_seen = from_the_pad
        .or(too_soon.map(|(detail, _)| detail))
        .or(fell_behind);
    // Nor does such a log say how fast the rocket climbed, or, where the jump starts at the pad, when it left.
    if let Some(detail) = &no_climb_seen {
        readings.max_speed = Reading::withheld(Reason::TrackGap, detail.clone());
        if off_the_pad {
            readings.liftoff = Reading::withheld(Reason::TrackGap, detail.clone());
            readings.pad_s = None;
            readings.first_liftoff = None;
        }
    }
    // A log may also hold the pad's height for part of the climb alone, and its top is then seen. By a sample at the
    // pad's level a rocket may be `s`, `stirs_m`, up at `√(2 a s)`, and in an interval `Δ` it climbs `Δ √(2 a s) + a Δ²/2`
    // more. A track that leaves faster at 100 g, by more than its noise and steps, doesn't say when the rocket left, or
    // how fast it went by then. Where a fall into the climb is told, the liftoff's bound already reaches back over it.
    let leaps = |place: usize| {
        let ((_, from_s, from_m), (_, to_s, to_m)) = (held[place], *held.get(place + 1)?);
        let over_s = to_s - from_s;
        let climbs_m = over_s
            * ((2.0 * FASTEST_BOOST_M_S2 * stirs_m).sqrt() + 0.5 * FASTEST_BOOST_M_S2 * over_s);
        (to_m - from_m > climbs_m + stirs_m).then(|| {
            format!(
                "the track leaves the pad's level by {:.1} m in {over_s:.2} s, at {to_s:.2} s. A rocket at \
                 {:.0} g climbs no more than {climbs_m:.1} m in that time. The logger may have held the pad's \
                 height as the rocket left it, or the air over its port may have read low",
                to_m - from_m,
                FASTEST_BOOST_M_S2 / STANDARD_GRAVITY_MPS2
            )
        })
    };
    let undisturbed = pad_fall.is_none();
    let leapt = on_pad_place.filter(|_| undisturbed).and_then(leaps);
    // Nor does such a jump leave the pad, where the level is further from the logger's own zero than a zero stands from its
    // pad: the log may have started in the climb, with a sensor that stuck there. The level the pad was followed to says nothing
    // of that, so the level read is asked too.
    let own_zero = track.zeroed && !zero_by_word(log, track);
    let from_the_level_read = last_on_a_pad_at(pad).filter(|_| undisturbed);
    if let Some(detail) = leapt
        .clone()
        .or_else(|| from_the_level_read.and_then(leaps))
        .filter(|_| own_zero && pad.abs() > PAD_ZERO_M)
    {
        let detail = format!(
            "{detail}. That level is {} m from the logger's zero, further than a zero stands from its pad, so \
             the log may start in the climb, with a sensor that stuck there",
            meters(pad.abs())
        );
        readings.pad_s = None;
        readings.first_liftoff = None;
        readings.pad_altitude_m = None;
        readings.pad_bound_m = None;
        readings.day_air = None;
        readings.pad_pressure_altitude = None;
        return withhold_heights(readings, Reason::ShortPad, &detail);
    }
    if let Some(detail) = &leapt {
        if no_climb_seen.is_none() {
            readings.max_speed = Reading::withheld(Reason::TrackGap, detail.clone());
        }
        readings.liftoff = Reading::withheld(Reason::TrackGap, detail.clone());
        readings.pad_s = None;
        readings.first_liftoff = None;
    }
    let lifted = lifted.filter(|_| leapt.is_none());
    let hides = hides.or(no_climb_seen);
    if let Some(detail) = hides {
        readings.apogee = Reading::withheld(Reason::TrackGap, detail.clone());
        readings.landing = Reading::withheld(
            Reason::TrackGap,
            format!("the descent is timed from apogee, which is withheld ({detail})"),
        );
        return readings;
    }
    // What a gap beside the top could hide goes in the bound, and withholds the apogee where it is
    // more than the bound itself.
    let (mut gap_m, mut hides) = (0.0, None);
    // The first samples may be bad, so it is asked without them too; where the gap opens at one of them, only
    // the fall after it binds.
    let top_in_m = |gap: &Gap| {
        let with_m = gaps::top_in_m(time, heights, &filtered, gap);
        later.as_ref().map_or(with_m, |later| {
            with_m.max(if gap.before < later.head {
                gaps::fell_from_m(&filtered, gap)
            } else {
                gaps::top_in_m(time, &later.heights, &later.filtered, gap)
            })
        })
    };
    for gap in &beside {
        let past_m = top_in_m(gap) - top;
        if past_m > gap_m {
            (gap_m, hides) = (past_m, Some(gap));
        }
    }
    if let Some(gap) = hides.filter(|_| gap_m > own_bound) {
        let detail = format!(
            "{}, beside the highest it holds, {height:.1} m above the pad. The rocket could have \
             coasted {gap_m:.0} m higher in that gap, more than the apogee's {own_bound:.1} m bound",
            gap.words()
        );
        // With none of the climb held, nothing says when the rocket left or how fast it went either.
        if let Some((_, no_climb)) = no_climb_held {
            readings.max_speed = Reading::withheld(Reason::TrackGap, no_climb.clone());
            readings.liftoff = Reading::withheld(Reason::TrackGap, no_climb);
            readings.pad_s = None;
            readings.first_liftoff = None;
        }
        readings.apogee = Reading::withheld(Reason::TrackGap, detail.clone());
        readings.landing = Reading::withheld(
            Reason::TrackGap,
            format!("the descent is timed from apogee, which is withheld ({detail})"),
        );
        return readings;
    }
    let gap_m = gap_m.max(stuck_m);
    let beside: Vec<Gap> = stuck
        .iter()
        .filter(|(stay, past_m)| {
            *past_m > 0.0 || (stay.gap.before < apogee_index && stay.gap.after > run_end)
        })
        .map(|(stay, _)| stay.gap)
        .chain(beside)
        .collect();
    let height_bound = own_bound + gap_m;
    let gap_s = beside
        .iter()
        .map(|gap| (gap.to_s - apogee_s).max(apogee_s - gap.from_s))
        .fold(0.0, f64::max);
    let own_time_bound = (2.0 * (NOISE_M + top_step) / STANDARD_GRAVITY_MPS2).sqrt()
        + local_interval(time, apogee_index)
            .max(local_interval(time, run_end))
            .max(gap_s);
    let coast_time_bound = own_time_bound.max(lost_s);
    let past = past_its_coast(
        time,
        &filtered,
        (first, half),
        (apogee_index, run_end),
        (apogee_s, top),
        (least, coast_time_bound),
    );
    // How far the top is past that coast's end goes in its bounds, as what a gap could hide does, and withholds the apogee
    // where it is more than the bound itself, or than the time a coast is checked over. Real tracks' tops often lie about a
    // second past, within a few meters of the coast's own height. A top too high for the coast may come before its end
    // too, and then the rocket's own may be as late as that.
    let (over_m, off_s) = past.as_ref().map_or((0.0, 0.0), |past| {
        (
            (top - past.coast_m).max(0.0),
            (apogee_s - past.latest_s).abs(),
        )
    });
    if let Some(past) = past
        .as_ref()
        .filter(|_| over_m > own_bound || off_s > COAST_CHECK_S)
    {
        let detail = format!(
            "the log samples slower from {:.2} s on. The coast it shows before that could end no higher than {:.1} m \
             above the pad and no later than {:.2} s. The track's top is {height:.1} m up at {apogee_s:.2} s, off that by \
             more than the apogee's {own_bound:.1} m bound or {COAST_CHECK_S:.0} s. So a disturbance, such as a charge's, \
             holds its top, and which is the apogee can't be told",
            time[past.slows_at],
            past.coast_m - pad,
            past.latest_s
        );
        readings.apogee = Reading::withheld(Reason::DisturbedTop, detail.clone());
        readings.max_speed = Reading::withheld(Reason::DisturbedTop, detail.clone());
        readings.landing = Reading::withheld(Reason::DisturbedTop, detail);
        return readings;
    }
    // The top speed is looked for up to that top, so one read after the coast could have ended, or by where the log slows, is
    // the disturbance's: the coast had slowed before it.
    if let (Some(past), Some(speed)) = (&past, readings.max_speed.value())
        && speed.time_s
            > past
                .latest_s
                .min(time[past.slows_at] - 0.5 * SPEED_WINDOW_S)
    {
        let detail = format!(
            "the climb's fastest, {:.1} m/s at {:.2} s, comes after its coast could have ended, {:.2} s, or by where the \
             log samples slower, {:.2} s. A disturbance, such as a charge's, climbs there, up to a top past the end of that coast",
            speed.speed_m_s, speed.time_s, past.latest_s, time[past.slows_at]
        );
        readings.max_speed = Reading::withheld(Reason::DisturbedTop, detail);
    }
    let height_bound = height_bound + over_m;
    let time_bound = coast_time_bound + off_s;
    // A floor's truth may lie any amount above it: it states no interval.
    let stated = |shares: interval::Shares, value: f64, bound: f64| {
        (!is_floor).then(|| shares.interval(value, bound)).flatten()
    };
    readings.apogee = Reading::Read(Apogee {
        time_s: apogee_s,
        time_after_liftoff_s: lifted
            .filter(|_| clock.holds(within_s.0))
            .map(|(index, _)| apogee_s - time[index]),
        time_bound_s: time_bound,
        time_interval_s: stated(
            interval::APOGEE_TIME_SHARES,
            apogee_s,
            own_time_bound + off_s,
        )
        .map(|stated| {
            let stated = stated.reaching(apogee_s - lost_s, apogee_s + lost_s);
            let stated = beside
                .iter()
                .fold(stated, |stated, gap| stated.reaching(gap.from_s, gap.to_s));
            past.as_ref().map_or(stated, |past| {
                stated.reaching(
                    past.latest_s - coast_time_bound,
                    apogee_s.max(past.latest_s),
                )
            })
        }),
        height_m: height,
        bound_m: height_bound,
        height_interval_m: stated(interval::APOGEE_HEIGHT_SHARES, height, bound_but_pad).map(
            |stated| {
                let own = Interval {
                    high: stated.high.max(height + lost_m),
                    ..stated
                }
                .widened(pad_error_m);
                Interval {
                    low: own.low - over_m,
                    // As far up: an interval's reach above its shares holds that below them (`Shares::part_of`).
                    high: own.high + gap_m + over_m,
                }
            },
        ),
        altitude_m: top,
        is_floor,
        highest_sample: Sample {
            time_s: time[highest],
            altitude_m: heights[highest],
        },
        source: track.source,
        provenance: Provenance::Measured,
        method: Method::HighestFiltered,
    });
    readings.slow_apogee = (lost_m > 0.0).then_some((
        bound_but_pad - lost_m,
        pad_error_m + over_m,
        lost_m + pad_error_m + gap_m + over_m,
    ));
    readings.sensor_temperature = sensor_temperature::read(log, pad_span_s, apogee_s);
    // The descent began somewhere in the stays of a stuck sensor too.
    let within_s = beside.iter().fold(within_s, |(low, high), gap| {
        (low.min(gap.from_s), high.max(gap.to_s))
    });
    let apex = Apex {
        index: apogee_index,
        time_s: apogee_s,
        height_bound_m: height_bound,
        time_bound_s: time_bound,
        within_s,
        beside,
        gap_m,
        lost: (lost_m, lost_s),
        over_m,
        off_s,
    };
    // A file that starts in the climb doesn't show its pad, but one that ends at rest shows the ground.
    // Landing is read on that where it lies within the pad's error: the pad placed may stand too far
    // under it to come back to, or over it, and then early. As far as the ground lies above the pad
    // placed, the rocket may still have had to fall. A canopy held up by rising air for the file's last
    // two seconds ends it the same way, and nothing here can tell.
    let (ground, ground_error_m) = if from_the_climb {
        let rests = rrc3::rests_at(&filtered, time, apogee_index, step)
            .filter(|rest| (rest - pad).abs() <= pad_error_m);
        let Some(rest) = rests else {
            let detail = format!(
                "the file starts in the climb, so its pad is placed only to within {pad_error_m:.1} m, \
                 and it doesn't end at rest that near to it. When the rocket landed can't be told"
            );
            readings.landing = Reading::withheld(Reason::EndsBeforeLanding, detail);
            return readings;
        };
        (rest, (rest - pad).max(0.0))
    } else {
        (pad, pad_error_m)
    };
    let landed;
    (landed, readings.landing) = landing(
        track,
        &filtered,
        ground,
        &apex,
        // A pad that dips hundreds of meters doesn't raise the mark by as much: the main may open under it, and the
        // rate the bound takes from the fall there isn't the main's.
        (reach.min(rise) + step, ground_error_m),
        &gaps,
        (half, interval),
    );
    if let Some(Landed {
        before,
        falling_to,
        jump_s,
        rate_parts,
        beside,
    }) = landed
    {
        readings.fast_descent = rate_parts.filter(|_| matches!(readings.landing, Reading::Read(_)));
        // A log that slows as the rocket lands may hold its last sample in the air a long interval before
        // the landing's. The time it rested in there is no canopy's either, so the legs end before it.
        let before = holes
            .iter()
            .find(|hole| hole.after == before)
            .map_or(before, |hole| hole.before);
        let last = before.max(apogee_index + 1);
        let falling_to = falling_to.min(last).max(apogee_index + 1);
        // A sensor that stays at one height on the way down says as little of it as a gap does, so the canopies
        // are read as if its samples there were lost. One from the top on is no canopy's either, though apogee's
        // own time holds it too.
        let stays =
            gaps::stays_on_the_way_down(time, &filtered, (apogee_index, last), &gaps, stay_step);
        let falling =
            (!stays.is_empty()).then(|| gaps::Falling::new(track, &filtered, &gaps, &stays));
        let legs_to = |end| {
            if let Some(told) = &falling {
                let end = told.upto(end);
                canopies::read(
                    &told.track,
                    &told.filtered,
                    pad,
                    &apex,
                    end,
                    bound,
                    &told.gaps,
                )
            } else {
                canopies::read(track, &filtered, pad, &apex, end, bound, &gaps)
            }
        };
        let mut legs = legs_to(last);
        // Where the rocket may have rested before it came to the landing's mark, the legs to it stand
        // only if the time it may have rested moves neither.
        if falling_to < last {
            let surely = legs_to(falling_to);
            if !canopies::agree(&legs, &surely) {
                legs = surely;
            }
        }
        (readings.drogue_descent, readings.main_descent) = legs;
        readings.flight_time = flight_time(
            &readings,
            clock.unexplained_s() + jump_s,
            [beside_liftoff, beside],
        );
    }
    readings
}

/// `withheld`, holding what `read` says of the track itself.
fn with_track_of(read: &Readings, mut withheld: Readings) -> Readings {
    withheld.sample_interval_s = read.sample_interval_s;
    withheld.step_m = read.step_m;
    withheld.median_window_s = read.median_window_s;
    withheld.peak_bound_m = read.peak_bound_m;
    withheld
}

/// The readings of a track that never climbs `climb_height` above the pad.
fn no_climb(readings: Readings, climb_height: f64) -> Readings {
    let detail = format!("the altitude never climbs {climb_height:.1} m above the pad");
    withhold_heights(readings, Reason::NoClimb, &detail)
}

/// `readings` with each reading of the height track withheld for one reason.
fn withhold_heights(mut readings: Readings, reason: Reason, detail: &str) -> Readings {
    readings.liftoff = Reading::withheld(reason, detail);
    readings.apogee = Reading::withheld(reason, detail);
    readings.max_speed = Reading::withheld(reason, detail);
    readings.landing = Reading::withheld(reason, detail);
    readings
}

/// The longer of the two intervals either side of sample `index`: a logger that samples the pad
/// slowly and the flight fast leaves its liftoff sample a pad's interval from the next.
fn local_interval(time: &[f64], index: usize) -> f64 {
    let gap = |a: usize, b: usize| match (time.get(a), time.get(b)) {
        (Some(a), Some(b)) => b - a,
        _ => 0.0,
    };
    gap(index.wrapping_sub(1), index).max(gap(index, index + 1))
}

/// Where a file that starts in the climb by its format's own rule is smoothed from, its pad placed by `read`: its first
/// sample, in the place of a liftoff it doesn't hold, which it takes the bound to reach at the least acceleration off the
/// pad. `None` of any other file.
pub(crate) fn from_the_climb(track: &Track, read: &Readings) -> Option<Liftoff> {
    let below = track.pad_below.filter(|below| below.broken.is_none())?;
    let pad_m = read.pad_altitude_m?;
    let held = |(t, h): &(&f64, &f64)| t.is_finite() && h.is_finite();
    let (time_s, _) = track.time_s.iter().zip(&track.height_m).find(held)?;
    let climbed_m = below.error_m() - pad_m;
    Some(Liftoff {
        time_s: *time_s,
        bound_s: (2.0 * climbed_m.max(0.0) / LIFTOFF_ACCELERATION_M_S2).sqrt(),
        unfitted_s: 0.0,
        interval_s: None,
        source: track.source,
        provenance: Provenance::Derived,
        method: Method::LastOnThePad,
    })
}

/// How far above the pad `read` places it the zero of `log`'s own heights stands, m: 0 but for a
/// format that counts them from its file's first row, in the climb, as an RRC3's does. `None` where that
/// format's pad isn't placed, so that no height above it is known.
pub(crate) fn zero_above_pad_m(log: &FlightLog, read: &Readings) -> Option<f64> {
    if log.format == LogFormat::Rrc3Csv {
        read.pad_altitude_m.map(|pad_m| -pad_m)
    } else {
        Some(0.0)
    }
}

/// Whether the track's zero is the pad's only by a word: a mapped table's primary track is a height
/// above the pad only by the mapping's word (#646), and a channel above the ground only by its
/// column's; a reader's own altitude is by its format's.
pub(crate) fn zero_by_word(log: &FlightLog, track: &Track) -> bool {
    let mapped = matches!(
        log.format,
        LogFormat::GenericTable | LogFormat::BinaryRecords | LogFormat::ConsoleCapture
    );
    match track.source {
        Source::Barometer => mapped,
        Source::AltitudeChannel => track.zeroed,
        Source::Pressure | Source::Gnss | Source::Accelerometer => false,
    }
}

/// The heights the readings take, on the scale of [`Readings::pad_altitude_m`], and their times, s
/// on the log's clock; `None` if the log holds no track. A channel-only log's `altitude_m` is empty,
/// so a caller after the log's height takes it from here.
#[must_use]
pub fn height_track(log: &FlightLog) -> Option<(Vec<f64>, Vec<f64>)> {
    track(log).ok().map(|track| (track.time_s, track.height_m))
}

/// Which sensor the readings' height track comes from, as [`height_track`] takes it; `None` if
/// the log holds no track.
#[must_use]
pub fn height_track_source(log: &FlightLog) -> Option<Source> {
    track(log).ok().map(|track| track.source)
}

/// The track the readings take, the first the log holds: the logger's own altitude, a pressure,
/// a barometric altitude channel, a GNSS altitude; or why there is none.
pub(crate) fn track(log: &FlightLog) -> Result<Track, (Reason, String)> {
    if !log.time_s.is_empty() {
        let declared = log.format.altitude_resolution_m();
        let step = if declared > 0.0 {
            declared
        } else {
            smallest_step(&log.altitude_m)
        };
        return Ok(Track {
            source: Source::Barometer,
            time_s: log.time_s.clone(),
            height_m: log.altitude_m.clone(),
            step_m: step,
            pressure_step_pa: None,
            shared_part: if declared > 0.0 {
                1.0
            } else {
                shared_part(&log.altitude_m)
            },
            zeroed: true,
            pad_below: (log.format == LogFormat::Rrc3Csv)
                .then(|| rrc3::pad_below_zero(&log.time_s, &log.altitude_m))
                .filter(|below| !below.at_rest),
        });
    }
    let first = |quantity: Quantity| log.channels_of(quantity).next();
    if let Some(channel) = first(Quantity::Pressure) {
        let (time_s, values) = clocked(channel)?;
        let air = Ussa76::standard();
        let height_m: Vec<f64> = values
            .iter()
            .map(|p| air.pressure_altitude_m(*p).unwrap_or(f64::NAN))
            .collect();
        let step_pa = smallest_step(&values);
        // The step in height at the pad's pressure, dh/dp = −1/(ρg), the pad's density from the
        // standard atmosphere at the track's first height.
        let pad_m = height_m
            .iter()
            .copied()
            .find(|h| h.is_finite())
            .unwrap_or(0.0);
        return Ok(Track {
            source: Source::Pressure,
            time_s,
            height_m,
            step_m: step_pa / (standard_density(pad_m) * STANDARD_GRAVITY_MPS2),
            pressure_step_pa: Some(step_pa),
            shared_part: shared_part(&values),
            zeroed: false,
            pad_below: None,
        });
    }
    let channel_track = |channel: &Channel, source: Source| Track {
        source,
        time_s: channel.time_s.clone(),
        height_m: channel.values.clone(),
        step_m: smallest_step(&channel.values),
        pressure_step_pa: None,
        shared_part: shared_part(&channel.values),
        zeroed: false,
        pad_below: None,
    };
    if let Some(channel) =
        first(Quantity::AltitudeAboveGround).or_else(|| first(Quantity::AltitudeMsl))
    {
        let (time_s, height_m) = clocked(channel)?;
        return Ok(Track {
            source: Source::AltitudeChannel,
            step_m: smallest_step(&height_m),
            shared_part: shared_part(&height_m),
            time_s,
            height_m,
            pressure_step_pa: None,
            zeroed: channel.quantity == Quantity::AltitudeAboveGround,
            pad_below: None,
        });
    }
    if let Some(channel) = first(Quantity::GnssAltitude) {
        return Ok(channel_track(channel, Source::Gnss));
    }
    if let Some(channel) = first(Quantity::Altitude) {
        // A GPX track's elevation is its receiver's: the format carries GNSS tracks.
        if log.format == LogFormat::Gpx {
            return Ok(channel_track(channel, Source::Gnss));
        }
        return Err((
            Reason::UnstatedSensor,
            format!(
                "the log's only height, `{}`, doesn't say whether a barometer or a GNSS receiver \
                 measured it. A column mapping can mark it as the barometer's primary track",
                channel.column
            ),
        ));
    }
    Err((
        Reason::NoHeightTrack,
        "the log holds no altitude, pressure or GNSS altitude".to_owned(),
    ))
}

/// The track's distinct finite values, lowest first.
fn levels(values: &[f64]) -> Vec<f64> {
    let mut sorted: Vec<f64> = values.iter().copied().filter(|v| v.is_finite()).collect();
    sorted.sort_by(f64::total_cmp);
    sorted.dedup();
    sorted
}

/// The smallest gap between two of `levels`, or 0 if there are fewer than two.
fn smallest_gap(levels: &[f64]) -> f64 {
    let smallest = levels
        .windows(2)
        .map(|pair| pair[1] - pair[0])
        .fold(f64::INFINITY, f64::min);
    if smallest.is_finite() { smallest } else { 0.0 }
}

/// The smallest gap between two of the track's distinct finite values, or 0 if it holds fewer
/// than two: a track's step, as a track in steps passes every level between its lowest and its
/// highest. Successive changes would miss it on a track sampled so slowly that every sample moves
/// several steps. A log that holds few heights passes over most levels, and this is then several of the
/// logger's steps: the bounds it widens stay the wider for it, and [`shared_part`] says how many.
fn smallest_step(values: &[f64]) -> f64 {
    smallest_gap(&levels(values))
}

/// The most of a logger's steps [`shared_part`] looks for in a track's smallest gap: from the coarsest step a
/// reading takes, 10 m, to 0.1 m.
const MOST_STEPS_IN_A_GAP: u32 = 100;

/// How far from a whole number of steps a value may lie, in steps. In feet written as meters to two decimals the first is
/// off by up to 0.033 of one. As the step is measured again at each value, a later one can be off by more. Such a log may
/// then find a step finer than its own, or none. That asks more of it, so a sensor that stopped is told no less often.
const OFF_A_STEP: f64 = 0.05;

/// The least gaps between a track's values that show it holds most of the logger's levels, and the most their mean may
/// be, in smallest gaps. A pressure's steps make a height's grow by a third from sea level to 3 km.
const HOLDS_EVERY_LEVEL: (usize, f64) = (20, 1.5);

/// The largest step that every one of the track's values lies on, as a part of its smallest gap
/// ([`smallest_step`]). In heights of 0, 9, 20 and 37 m the smallest gap is 9 m, but they share no step over 1 m:
/// this is 1/9.
///
/// The gap is split into 1, 2, 3 steps and so on, until the values are each a whole number of them above the
/// lowest. As they are written to a few decimals, the step is measured again at each value from the lowest to
/// it. Where no split fits, the track has no step worth the name, and this is the finest split tried.
///
/// Heights worked out from a pressure in coarse steps lie on no even step either. But a log that holds most of its
/// levels shows the logger's step as its smallest gap, and this is then 1 ([`HOLDS_EVERY_LEVEL`]).
fn shared_part(values: &[f64]) -> f64 {
    let levels = levels(values);
    let gap = smallest_gap(&levels);
    let Some((lowest, above)) = levels.split_first().filter(|_| gap > 0.0) else {
        return 1.0;
    };
    let (least_gaps, most_gaps) = HOLDS_EVERY_LEVEL;
    let range = above.last().map_or(0.0, |highest| highest - lowest);
    if above.len() >= least_gaps && range <= most_gaps * gap * above.len() as f64 {
        return 1.0;
    }
    let shares = |split: &u32| {
        let mut step = gap / f64::from(*split);
        above.iter().all(|value| {
            let climbed = value - lowest;
            let steps = (climbed / step).round();
            let on_it = (climbed / step - steps).abs() <= OFF_A_STEP;
            step = climbed / steps;
            on_it
        })
    };
    let split = (1..=MOST_STEPS_IN_A_GAP).find(shares);
    1.0 / f64::from(split.unwrap_or(MOST_STEPS_IN_A_GAP))
}

/// Whole samples either side of the running median's center: [`MEDIAN_WINDOW_S`] over two
/// intervals, rounded half up, at least one. At 20 Hz it is 3. A log's intervals are written to a
/// few decimals, so a rounding tie, such as 1.5 at 10 Hz, must not turn on the last bit of the
/// interval's median: a part in 10⁹ settles it upwards.
fn half_window(interval: f64) -> usize {
    let exact = MEDIAN_WINDOW_S / (2.0 * interval);
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a positive, finite count of samples, rounded, clamped to at least one"
    )]
    let half = (exact * (1.0 + 1e-9)).round().max(1.0) as usize;
    half
}

/// How far below its true peak the running median of `half` samples either side can read a trace
/// sampled every `interval` s and bent by gravity alone near its peak, m:
/// `g ((⌈half/2⌉ + ½) Δt)² / 2`. At the highest sample, `half + 1` of the window's samples lie
/// within `⌈half/2⌉` places of it, so the median is no lower than they are, and the true peak lies
/// within half a sample of the highest sample. At 20 Hz, 0.077 m.
pub fn peak_bound_m(half: usize, interval: f64) -> f64 {
    #[expect(
        clippy::cast_precision_loss,
        reason = "a window of a few samples converts exactly"
    )]
    let reach = (half.div_ceil(2) as f64 + 0.5) * interval;
    0.5 * STANDARD_GRAVITY_MPS2 * reach * reach
}

/// Where the coast a log's fast samples show ends, for a track whose top is past that.
struct PastCoast {
    /// The sample the log slows down after.
    slows_at: usize,
    /// The highest the coast could end at the speed as read, m on the track: what a top's bound is widened from.
    coast_m: f64,
    /// The latest it could end, s.
    latest_s: f64,
}

/// Whether the track's top lies past the end of its own coast, where the log slows down by it.
///
/// The running median takes three samples at least, so where a log slows to two a second it spans a second, and a disturbance
/// of a second or two, as one after a charge can be, can come through it as the track's top. A logger that saves its fast rate for the
/// climb has sampled the coast well before that. Gravity and drag both slow a coast, so from a height `h` and a climb at
/// `v` it ends within `v/g`, no higher than `h + v^2/(2g)`. Each fit of the speed over [`COAST_FIT_S`] in the
/// [`COAST_CHECK_S`] before the log slows says so, up to the first that no longer climbs, and the least of each stands. A
/// top above that by more than `least`, or later by more than its time's own bound, `time_bound_s`, isn't the coast's
/// alone, and the reading's bounds must hold how far past it is.
///
/// The speed is taken [`SPEED_NOISE_M_S`] fast for the height. No fit counts before the speed has fallen by that much
/// from its highest, as a motor still pushes then, nor one whose window or medians reach a slow sample.
///
/// A log samples slowly where a [`MEDIAN_WINDOW_S`] of the climb's own steps, three at least, takes over half as long
/// again, so one lost sample doesn't count, nor do a few rows close together end it. It must do so by the top, or
/// within [`SPIKE_CHECK_S`] after: one that slowed for a while in the climb, as rows lost by radio make it, says nothing
/// of where a coast ends if a stage lights after. So `None` too where `v/g` gives the coast more than [`COAST_CHECK_S`]
/// still to run when the log slowed. Drag ends it sooner, so that can be a log that slows well under [`COAST_CHECK_S`] before its
/// top, and a top past the true end can lie short of the one told here ([#2276][i2276]). `None` as well and where the climb is too short, or its fast samples too far apart, for a fit. A stage
/// that lights with less to run, on a log already slow, can't be told from a swing: a top far past is withheld.
///
/// [i2276]: https://github.com/nrdptel/fusionspace-eridanus/issues/2276
fn past_its_coast(
    time: &[f64],
    filtered: &[f64],
    (first, half): (usize, usize),
    (apogee_index, run_end): (usize, usize),
    (apogee_s, top): (f64, f64),
    (least, time_bound_s): (f64, f64),
) -> Option<PastCoast> {
    let n = time.len();
    let mut steps: Vec<f64> = time[first..=apogee_index]
        .windows(2)
        .map(|pair| pair[1] - pair[0])
        .collect();
    let usual_s = median(&mut steps)?;
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_precision_loss,
        reason = "a count of samples, at least three and no more than the log's own"
    )]
    let run = (MEDIAN_WINDOW_S / usual_s)
        .round()
        .clamp(3.0, n.max(3) as f64) as usize;
    #[expect(
        clippy::cast_precision_loss,
        reason = "a count of samples converts exactly"
    )]
    let slow_run_s = 1.5 * run as f64 * usual_s;
    let is_slow = |k: usize| k + 1 < n && time[k + 1] - time[k] > 1.5 * usual_s;
    let ends_slow_run = |k: usize| k >= first + run && time[k] - time[k - run] > slow_run_s;
    // From the top's own window, or as long after it as a spike is looked for, back to where the slow stretch starts.
    let by = (run_end + half)
        .max(time.partition_point(|t| *t <= time[run_end] + SPIKE_CHECK_S))
        .saturating_add(3)
        .min(n - 1);
    let end = (apogee_index.saturating_sub(half).max(first)..=by)
        .rev()
        .find(|&k| ends_slow_run(k))?;
    let mut start = end;
    while ends_slow_run(start - 1) {
        start -= 1;
    }
    let slows_at = (start - run..end)
        .find(|&k| is_slow(k) && (k..k + 5).filter(|&step| is_slow(step)).count() >= 3)?;
    let clear_s = time[slows_at.checked_sub(half).filter(|&k| k > first)?] - 0.5 * COAST_FIT_S;
    let (mut fastest, mut slowing) = (f64::NEG_INFINITY, false);
    let (mut highest_m, mut coast_m, mut latest_s) = (f64::INFINITY, f64::INFINITY, f64::INFINITY);
    let rise_m = |speed_m_s: f64| speed_m_s * speed_m_s / (2.0 * STANDARD_GRAVITY_MPS2);
    for k in (first..slows_at).take_while(|&k| time[k] <= clear_s) {
        let Some(speed_m_s) = slope_over(time, filtered, k, COAST_FIT_S) else {
            continue;
        };
        fastest = fastest.max(speed_m_s);
        slowing |= speed_m_s < fastest - SPEED_NOISE_M_S;
        if !slowing || time[slows_at] - time[k] > COAST_CHECK_S {
            continue;
        }
        let climbs_m_s = speed_m_s.max(0.0);
        highest_m = highest_m.min(filtered[k] + rise_m(climbs_m_s + SPEED_NOISE_M_S));
        coast_m = coast_m.min(filtered[k] + rise_m(climbs_m_s));
        latest_s = latest_s.min(time[k] + climbs_m_s / STANDARD_GRAVITY_MPS2);
        if speed_m_s <= 0.0 {
            break;
        }
    }
    // Neither is finite where no fit counted.
    let ending = highest_m.is_finite() && latest_s - time[slows_at] <= COAST_CHECK_S;
    // The coast's end is told to a sample.
    let past = top > highest_m + least || apogee_s + usual_s > latest_s + time_bound_s;
    (ending && past).then_some(PastCoast {
        slows_at,
        coast_m,
        latest_s,
    })
}

/// Whether the record holds to what every reader guarantees: one time per altitude, each channel
/// as long as its clock, and finite times that increase on the record's clock.
fn check_record(log: &FlightLog) -> Result<(), String> {
    let n = log.time_s.len();
    let channels = [
        ("altitude", Some(log.altitude_m.len())),
        ("speed", log.vertical_speed_m_s.as_ref().map(Vec::len)),
        ("temperature", log.temperature_k.as_ref().map(Vec::len)),
        ("battery", log.battery_v.as_ref().map(Vec::len)),
    ];
    for (name, len) in channels {
        if let Some(len) = len
            && len != n
        {
            return Err(format!(
                "the record has {n} times and {len} {name} samples: a reader gives each channel \
                 one sample per time"
            ));
        }
    }
    increasing("the record's", &log.time_s)?;
    for channel in &log.channels {
        if channel.values.len() != channel.time_s.len() {
            return Err(format!(
                "channel `{}` has {} times and {} values: a reader gives a channel one value per \
                 time",
                channel.column,
                channel.time_s.len(),
                channel.values.len()
            ));
        }
    }
    Ok(())
}

/// A channel's samples on its clock, those with no time dropped, as a track takes them; or, if
/// its clock doesn't increase, why not. A reader keeps a channel's clock as the file writes it,
/// which can repeat or run back, as a GNSS receiver's fixes or a team's merged table do.
fn clocked(channel: &Channel) -> Result<(Vec<f64>, Vec<f64>), (Reason, String)> {
    let (time_s, values): (Vec<f64>, Vec<f64>) = channel
        .time_s
        .iter()
        .zip(&channel.values)
        .filter(|(t, _)| t.is_finite())
        .map(|(t, v)| (*t, *v))
        .unzip();
    increasing(&format!("channel `{}`'s", channel.column), &time_s)
        .map_err(|detail| (Reason::ClockOutOfOrder, detail))?;
    Ok((time_s, values))
}

/// Whether `times` are finite and increase.
fn increasing(whose: &str, times: &[f64]) -> Result<(), String> {
    match times
        .windows(2)
        .position(|pair| !(pair[0].is_finite() && pair[1].is_finite() && pair[1] > pair[0]))
    {
        Some(index) => Err(format!(
            "{whose} times don't increase at sample {}: {} s, then {} s",
            index + 1,
            times[index],
            times[index + 1]
        )),
        None => Ok(()),
    }
}

/// The index of the first greatest finite value.
fn arg_max(values: &[f64]) -> Option<usize> {
    values
        .iter()
        .enumerate()
        .filter(|(_, value)| value.is_finite())
        .fold(
            None,
            |best: Option<(usize, f64)>, (index, value)| match best {
                Some((_, top)) if *value <= top => best,
                _ => Some((index, *value)),
            },
        )
        .map(|(index, _)| index)
}

/// The least-squares slope of `heights` against `times` over the samples within half of
/// [`SPEED_WINDOW_S`] of `times[center]`, skipping gaps; `None` with fewer than
/// [`SPEED_MIN_SAMPLES`].
fn slope(times: &[f64], heights: &[f64], center: usize) -> Option<f64> {
    slope_over(times, heights, center, SPEED_WINDOW_S)
}

/// The most samples a slope's window of `window_s` is read at: twice the window's steps at the
/// fastest rate the readings were checked at, one every [`MIN_INTERVAL_S`], plus one (501 for the
/// 0.5 s speed window, which holds 251 at that rate; a clock a part in a thousand faster still
/// reads, and its window holds the same 251). A log sampled no faster is read whole; a
/// burst of samples close together, which the median interval doesn't see, costs each of them at
/// most this many steps, not a walk over the burst, so that the slopes over a climb or a descent
/// take time linear in its samples, but for a binary search's logarithm (#1250).
fn slope_samples(window_s: f64) -> usize {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a window of at most DESCENT_WINDOW_MAX_S is at most 10,000 steps, positive"
    )]
    let steps = (2.0 * window_s / MIN_INTERVAL_S).ceil() as usize;
    steps + 1
}

/// The samples a slope's window of `window_s` about `times[center]` is read at: those within half
/// of it, at every n-th sample where the window holds more than [`slope_samples`], n the least
/// whole number that brings the count within it; a window of no more is read whole.
fn slope_indices(times: &[f64], center: usize, window_s: f64) -> StepBy<Range<usize>> {
    let t0 = times[center];
    let reach = 0.5 * window_s;
    let from = times.partition_point(|t| *t < t0 - reach);
    let to = times.partition_point(|t| *t <= t0 + reach);
    let stride = (to - from).div_ceil(slope_samples(window_s)).max(1);
    (from..to).step_by(stride)
}

/// The least-squares slope of `heights` against `times` over the samples within half of
/// `window_s` of `times[center]`, skipping gaps; `None` with fewer than [`SPEED_MIN_SAMPLES`], or
/// where they and the interval after them take up less than half the window, as gaps close together
/// leave them: the noise takes over so short a slope. The window is read at [`slope_indices`].
fn slope_over(times: &[f64], heights: &[f64], center: usize, window_s: f64) -> Option<f64> {
    let t0 = times[center];
    let indices = slope_indices(times, center, window_s);
    let window = || {
        indices
            .clone()
            .map(|k| (times[k], heights[k]))
            .filter(|(_, h)| h.is_finite())
            .map(|(t, h)| (t - t0, h))
    };
    let (count, sum_t, sum_h) = window().fold((0_usize, 0.0, 0.0), |(c, st, sh), (t, h)| {
        (c + 1, st + t, sh + h)
    });
    if count < SPEED_MIN_SAMPLES {
        return None;
    }
    #[expect(
        clippy::cast_precision_loss,
        reason = "a window of at most a few thousand samples converts exactly"
    )]
    let count_f = count as f64;
    // A window with samples on one side of its center alone still passes.
    let span_s = window().next_back()?.0 - window().next()?.0;
    if span_s * count_f / (count_f - 1.0) < 0.5 * window_s * (1.0 - 1e-9) {
        return None;
    }
    let (mean_t, mean_h) = (sum_t / count_f, sum_h / count_f);
    let (num, den) = window().fold((0.0, 0.0), |(num, den), (t, h)| {
        (
            num + (t - mean_t) * (h - mean_h),
            den + (t - mean_t) * (t - mean_t),
        )
    });
    (den > 0.0).then(|| num / den)
}

/// The top speed read with a part of the log in doubt, its first samples (#1103) or its stays, as far as
/// `later`, read without it, bears it out: its bound holds `later`'s, or it is withheld for `reason` where
/// the two lie further apart than that. `left_out` says what `later` leaves out, and why.
fn borne_out(
    with: &Reading<MaxSpeed>,
    later: Reading<MaxSpeed>,
    reason: Reason,
    left_out: &str,
) -> Reading<MaxSpeed> {
    let (Reading::Read(with), Reading::Read(later)) = (with, &later) else {
        return later;
    };
    let apart_m_s = (with.speed_m_s - later.speed_m_s).abs();
    if apart_m_s > later.bound_m_s {
        return Reading::withheld(
            reason,
            format!(
                "the climb's speed peaks at {:.1} m/s, but at {:.1} m/s once {left_out}",
                with.speed_m_s, later.speed_m_s
            ),
        );
    }
    let bound_m_s = with.bound_m_s.max(later.bound_m_s + apart_m_s);
    Reading::Read(MaxSpeed {
        bound_m_s,
        interval_m_s: (!with.is_floor)
            .then(|| interval::TOP_SPEED_SHARES.interval(with.speed_m_s, bound_m_s))
            .flatten(),
        ..*with
    })
}

/// The top vertical speed from liftoff to apogee, or why it is withheld, given the log's gaps, its holes and
/// the gap the climb may run on into past the track's top.
#[expect(
    clippy::too_many_arguments,
    reason = "the track, the climb's ends and what is known of its top, each used once"
)]
fn max_speed(
    time: &[f64],
    (heights, filtered): (&[f64], &[f64]),
    (liftoff, apogee): (usize, usize),
    pad: f64,
    interval: f64,
    source: Source,
    is_floor: bool,
    (gaps, holes, still): (&[Gap], &[Gap], &[Gap]),
    after_top: Option<&Gap>,
) -> Reading<MaxSpeed> {
    #[expect(
        clippy::cast_precision_loss,
        reason = "a handful of samples converts exactly"
    )]
    let slowest = SPEED_WINDOW_S / (SPEED_MIN_SAMPLES - 1) as f64;
    // The climb's own rate: an Eggtimer writes 20 samples a second up and 2 a second down, and most of a long
    // flight's are its descent's.
    let mut steps: Vec<f64> = time[liftoff..=apogee]
        .windows(2)
        .map(|pair| pair[1] - pair[0])
        .collect();
    let interval = median(&mut steps).unwrap_or(interval);
    if interval > slowest {
        return Reading::withheld(
            Reason::SampledTooSlowly,
            format!(
                "the climb's samples come every {interval:.3} s, too far apart for a \
                 {SPEED_WINDOW_S} s fit of {SPEED_MIN_SAMPLES} samples. That fit needs them at most \
                 {slowest} s apart"
            ),
        );
    }
    // A fit whose window, or its medians' windows, reach a hole may read low. One that reaches a stay, where the
    // sensor held one height, reads the sensor: too low as it stops, and any speed as the track jumps on from it.
    let reach_s = 0.5 * (SPEED_WINDOW_S + MEDIAN_WINDOW_S);
    let stood = gaps::joined(still);
    let fitted: Vec<(usize, f64)> = (liftoff..=apogee)
        .filter_map(|index| slope(time, filtered, index).map(|v| (index, v)))
        .collect();
    let speeds: Vec<(usize, f64)> = fitted
        .iter()
        .copied()
        .filter(|&(index, _)| !gaps::within(&stood, time[index], reach_s))
        .collect();
    let stays_from = |gap: &Gap| {
        still
            .iter()
            .find(|stay| stay.from_s < gap.to_s && gap.from_s < stay.to_s)
            .map(|stay| {
                let (from_s, to_s) = (stay.from_s, stay.to_s);
                if stay.hides == gaps::Hides::Behind {
                    return stay.words();
                }
                format!(
                    "the track stays at one height from {from_s:.2} s to {to_s:.2} s, longer than a flight does. The sensor \
                     may have reached the end of its range, or stuck"
                )
            })
    };
    if let (true, Some(said)) = (speeds.is_empty(), still.first().and_then(stays_from)) {
        return Reading::withheld(
            Reason::TrackGap,
            format!("{said}, and the climb beside it is too short for a fit of the speed"),
        );
    }
    let Some(&(index, top)) = speeds
        .iter()
        .fold(None, |best: Option<&(usize, f64)>, item| match best {
            Some(b) if item.1 <= b.1 => best,
            _ => Some(item),
        })
    else {
        return Reading::withheld(
            Reason::SampledTooSlowly,
            "the climb is too short for a single fit of the speed",
        );
    };
    // A sensor that only stops reads no fall, so a fall counts beside a stay too: the track there is no climb's.
    let worst = fitted.iter().map(|(_, v)| *v).fold(f64::INFINITY, f64::min);
    if top > IMPLAUSIBLE_SPEED_M_S {
        return Reading::withheld(
            Reason::ImplausibleSpeed,
            format!("the climb's speed peaks at {top:.1} m/s, above {IMPLAUSIBLE_SPEED_M_S} m/s"),
        );
    }
    if top >= TRANSONIC_SPEED_M_S {
        return Reading::withheld(
            Reason::Transonic,
            format!(
                "the climb's speed reaches {top:.1} m/s, at or above {TRANSONIC_SPEED_M_S:.1} m/s, \
                 where the barometer's port may read the transonic flow over the nose"
            ),
        );
    }
    if top <= 0.0 || -worst > ASCENT_NOISE_FRACTION * top {
        return Reading::withheld(
            Reason::NoisySpeed,
            format!(
                "the speed from liftoff to apogee swings from {worst:.1} to {top:.1} m/s: a \
                 negative swing over {:.0}% of the top has no usable sign",
                ASCENT_NOISE_FRACTION * 100.0
            ),
        );
    }
    // A stretch longer than a fit with no fit in it, beside the peak, may hide a higher speed: the
    // peak is seen on a side once the speed falls from it by the noise of two fits.
    // One that reaches a hole shows no fall.
    let mut fits: Vec<(usize, f64, f64)> = speeds
        .iter()
        .map(|(k, v)| (*k, time[*k], *v))
        .filter(|(k, t, _)| *k == index || !gaps::within(holes, *t, reach_s))
        .collect();
    // The gaps in the climb, with the one it may run on into. The speed may peak in one, before the top or
    // past it, where a motor still burned as the gap opened.
    let climb: Vec<Gap> = gaps
        .iter()
        .chain(still)
        .copied()
        .filter(|gap| liftoff <= gap.before && gap.before < apogee)
        .chain(after_top.copied().filter(|gap| gap.before >= apogee))
        .collect();
    let words = |gap: &Gap| stays_from(gap).unwrap_or_else(|| gap.words());
    let peaked = climb
        .iter()
        .find(|gap| gaps::peaks_in(time, heights, &fits, gap));
    // The climb starts slow, so a gap between its start and the first clear fit may hide the peak.
    if fits.first().is_some_and(|(k, ..)| *k > liftoff) {
        fits.insert(0, (liftoff, time[liftoff], f64::NEG_INFINITY));
    }
    let peak = fits.partition_point(|(k, ..)| *k < index);
    // It ends at rest, so one between the last clear fit and the track's top may too, or on into the
    // gap that top opens.
    if let Some(gap) = after_top {
        fits.push((gap.after, gap.to_s, f64::NEG_INFINITY));
    } else if fits.last().is_some_and(|(k, ..)| *k < apogee) {
        fits.push((apogee, time[apogee], f64::NEG_INFINITY));
    }
    let missing = gaps::beside_top(&fits, peak, top, 2.0 * SPEED_NOISE_M_S, SPEED_WINDOW_S);
    if let Some(said) = missing.iter().find_map(stays_from) {
        return Reading::withheld(
            Reason::TrackGap,
            format!(
                "{said}. It does so beside the fastest climb the heights show, {top:.1} m/s, and the rocket may have \
                 climbed faster then"
            ),
        );
    }
    if let Some(gap) = missing.first() {
        return Reading::withheld(
            Reason::TrackGap,
            format!(
                "the heights hold no {SPEED_WINDOW_S} s fit of the speed for {:.2} s, from {:.2} s \
                 to {:.2} s, beside the fastest they show, {top:.1} m/s. The rocket may have \
                 climbed faster in that gap",
                gap.length_s(),
                gap.from_s,
                gap.to_s
            ),
        );
    }
    if let Some(gap) = peaked {
        return Reading::withheld(
            Reason::TrackGap,
            format!(
                "{}, and the climb still gathers speed as that gap opens but not as it ends. A motor burned \
                 out in it, and the rocket may have climbed faster than the fastest the heights show, \
                 {top:.1} m/s",
                words(gap)
            ),
        );
    }
    // Another motor's burn may lie in one whole, with a speed no fit saw.
    if let Some(gap) = gaps::first_pushed(time, heights, filtered, &climb) {
        return Reading::withheld(
            Reason::TrackGap,
            format!(
                "{}, and ends it {:.1} m higher, more than a coast from its speed there could climb. A \
                 motor burned in that gap, and the rocket may have climbed faster than the fastest the \
                 heights show, {top:.1} m/s",
                words(gap),
                filtered[gap.after] - filtered[gap.before]
            ),
        );
    }
    // The climb's change of speed either side of the top, from the fits a window away: a fit
    // cuts a peak by about (a₁ + a₂) w/8; twice that is allowed.
    let at = |t: f64| {
        let target = time.partition_point(|s| *s < t).clamp(liftoff, apogee);
        speeds
            .iter()
            .min_by_key(|(i, _)| (i.abs_diff(target), *i))
            .map_or(top, |(_, v)| *v)
    };
    let rising = ((top - at(time[index] - SPEED_WINDOW_S)) / SPEED_WINDOW_S).max(0.0);
    let falling = ((top - at(time[index] + SPEED_WINDOW_S)) / SPEED_WINDOW_S).max(0.0);
    let bound_m_s = (TEMPERATURE_SHARE + barometer_gain_slope(filtered[index] - pad)) * top
        + PORT_PRESSURE_COEFFICIENT * top * rising / STANDARD_GRAVITY_MPS2
        + 0.25 * (rising + falling) * SPEED_WINDOW_S
        + SPEED_NOISE_M_S;
    Reading::Read(MaxSpeed {
        speed_m_s: top,
        bound_m_s,
        interval_m_s: (!is_floor)
            .then(|| interval::TOP_SPEED_SHARES.interval(top, bound_m_s))
            .flatten(),
        is_floor,
        time_s: time[index],
        height_m: filtered[index] - pad,
        source,
        provenance: Provenance::Derived,
        method: Method::SteepestSlope,
    })
}

/// A fall before the climb: where it leaves the start's band, how deep it goes, and the rest it
/// lacks.
#[derive(Clone, Copy)]
struct Fall {
    /// The sample after the last at or above the start's band before the fall's lowest point.
    begin: usize,
    /// How far below the start the filtered track falls, m.
    depth_m: f64,
    /// The time the track would have to stay within the band to rest, s.
    resting_s: f64,
    /// Whether it falls from the last rest before the climb (#1158), not from the log's start.
    after_rest: bool,
}

/// What the track does before the climb, for reading the pad.
#[derive(Clone, Copy)]
enum BeforeClimb {
    /// It falls no further below its start than the rise and the drift, or (as the caller decides)
    /// rests last at a level whose median lies within the rise of the start's: the pad is read
    /// from its start.
    AtStart,
    /// It falls further, to a level it rests at: the pad is the last rest before the climb
    /// (#1158).
    Rests {
        /// The first sample of the last rest before the climb.
        from: usize,
        /// The last sample whose window rested in it.
        last: usize,
        /// The lowest filtered height of that last window, m: where the rest ends.
        level_m: f64,
        /// The sample after the track's last at or above half the rise below its start, before the
        /// fall's lowest point.
        before_end: usize,
        /// A fall from the rest into the climb, deeper than the rise below `level_m`: a pulse at
        /// ignition after the rest (#1101).
        then_falls: Option<Fall>,
    },
    /// It falls further and goes into the climb without resting (#1101).
    Falls(Fall),
}

/// The samples of the last rest before the climb, as a range `pad_from..on_pad` of `filtered`
/// (#1158): from its last sample within half the rise of `level_m`, where it ends, back while the
/// samples rest, their highest and lowest within the rise. `from..=last` is the rest's run of
/// resting windows.
fn last_rest_samples(
    filtered: &[f64],
    (from, last): (usize, usize),
    level_m: f64,
    rise: f64,
) -> (usize, usize) {
    let on_pad = filtered[from..=last]
        .iter()
        .rposition(|h| *h <= level_m + 0.5 * rise)
        .map_or(from + 1, |found| from + found + 1);
    let (mut lowest, mut highest) = (f64::INFINITY, f64::NEG_INFINITY);
    let mut pad_from = on_pad - 1;
    for index in (from..on_pad).rev() {
        let h = filtered[index];
        lowest = lowest.min(h);
        highest = highest.max(h);
        if !h.is_finite() || highest - lowest > rise {
            break;
        }
        pad_from = index;
    }
    (pad_from, on_pad)
}

/// What the track does before the climb: stays near its start, falls to a level it rests at
/// (the last such rest is the pad, #1158), or falls into the climb without resting (#1101).
///
/// A rocket on the pad doesn't sink below it. A filtered track that falls more than `rise` and the
/// drift ([`DRIFT_M_PER_S`]) below its start before the climb, then goes into the climb without
/// resting anywhere on the way down or up, isn't the pad: by its look it is a pressure pulse at
/// the barometer at ignition. Resting is staying within half the rise of one height for as long
/// as a rocket leaving the pad at [`LIFTOFF_ACCELERATION_M_S2`] takes to cross the rise,
/// `√(2 rise/A)`, with no gap in the heights nor a sample that isn't a number among them, so a fall to a level the track then holds, as a logger carried down to the pad
/// or the weather moving the pressure, is no disturbance. The pad is then the level the track
/// rests at last before the climb: a logger switched on above the pad and carried down to it
/// reads from the pad. The caller widens the pad's error by the gap to the start's level, as
/// either may be the pad. A rest is a run of windows that each rest, every one ending on the
/// sample after the one before. Its level is where it ends, the lowest filtered height of its
/// last window: the climb only rises from it, and the weather may have moved the pad's reading
/// while it rested. A fall from it deeper than the rise before the climb is a pulse at ignition,
/// as a fall from the start is. The samples before a fall into the climb are the pad only if they
/// rest too; else the pad is the logger's zero, or can't be placed.
fn before_climb(
    filtered: &[f64],
    time: &[f64],
    (head, climb): (usize, usize),
    start: f64,
    rise: f64,
    gaps: &[Gap],
) -> BeforeClimb {
    let Some(low) = (head..climb)
        .filter(|index| filtered[*index].is_finite())
        .min_by(|a, b| filtered[*a].total_cmp(&filtered[*b]))
    else {
        return BeforeClimb::AtStart;
    };
    let depth_m = start - filtered[low];
    if depth_m <= rise + DRIFT_M_PER_S * (time[low] - time[head]) {
        return BeforeClimb::AtStart;
    }
    let band = 0.5 * rise;
    let begin = filtered[head..low]
        .iter()
        .rposition(|h| *h >= start - band)
        .map_or(head, |last| head + last + 1);
    let resting_s = (2.0 * rise / LIFTOFF_ACCELERATION_M_S2).sqrt();
    // A rest is a run of finite samples whose highest and lowest lie within the rise, so all
    // within half of it of their middle, for `resting_s`: the window's least and most are kept in
    // two queues of indexes, each sample entering and leaving each once.
    let mut from = begin;
    let mut lows: VecDeque<usize> = VecDeque::new();
    let mut highs: VecDeque<usize> = VecDeque::new();
    // The last rest so far: its first sample, its last window's lowest height, and the last
    // sample whose window rested.
    let mut last_rest: Option<(usize, f64, usize)> = None;
    for index in begin..climb {
        let h = filtered[index];
        // What the track did in a gap isn't known, so no rest runs across one.
        if !h.is_finite() || gaps.binary_search_by_key(&index, |gap| gap.after).is_ok() {
            lows.clear();
            highs.clear();
            from = index;
        }
        if !h.is_finite() {
            from = index + 1;
            continue;
        }
        while lows.back().is_some_and(|&k| filtered[k] >= h) {
            lows.pop_back();
        }
        lows.push_back(index);
        while highs.back().is_some_and(|&k| filtered[k] <= h) {
            highs.pop_back();
        }
        highs.push_back(index);
        while let (Some(&low), Some(&high)) = (lows.front(), highs.front())
            && filtered[high] - filtered[low] > 2.0 * band
        {
            from = low.min(high) + 1;
            while lows.front().is_some_and(|&k| k < from) {
                lows.pop_front();
            }
            while highs.front().is_some_and(|&k| k < from) {
                highs.pop_front();
            }
        }
        if time[index] - time[from] >= resting_s {
            // The window's lowest is at the front of `lows`, which holds `index` at least.
            let level_m = lows.front().map_or(h, |&k| filtered[k]);
            last_rest = match last_rest {
                Some((first, _, last)) if last + 1 == index => Some((first, level_m, index)),
                _ => Some((from, level_m, index)),
            };
        }
    }
    let Some((from, level_m, last)) = last_rest else {
        return BeforeClimb::Falls(Fall {
            begin,
            depth_m,
            resting_s,
            after_rest: false,
        });
    };
    let then_falls = (last + 1..climb)
        .filter(|index| filtered[*index].is_finite())
        .map(|index| filtered[index])
        .min_by(f64::total_cmp)
        .map(|lowest| level_m - lowest)
        .filter(|depth_m| *depth_m > rise)
        .map(|depth_m| Fall {
            begin: last + 1,
            depth_m,
            resting_s,
            after_rest: true,
        });
    BeforeClimb::Rests {
        from,
        last,
        level_m,
        before_end: begin,
        then_falls,
    }
}

/// Where a log's start puts the pad, and the heights the readings are then taken from.
struct Start {
    /// The heights, with any bad first samples taken out.
    heights: Vec<f64>,
    /// Their running median, cut at each long hole: across one it would mix the heights either side.
    filtered: Vec<f64>,
    /// The gaps in the heights: samples lost, blank cells or a clock that jumped.
    gaps: Vec<Gap>,
    /// Those longer than the bounds were checked at.
    long: Vec<Gap>,
    /// The gaps, and where the log goes from a slow rate to a fast one, or back ([`gaps::holes`]).
    holes: Vec<Gap>,
    /// The long ones of those, which the median doesn't reach across.
    cuts: Vec<Gap>,
    /// Whether the log slows down before its top, and the median about it goes by the rate there
    /// ([`gaps::about_a_slow_top`]).
    slows: bool,
    /// The first sample kept that holds a height.
    head: usize,
    /// The highest filtered sample.
    apogee_index: usize,
    /// Where the filtered track first stands the rise above its start.
    climb: usize,
    /// The pad's samples, `pad_from..on_pad`.
    pad_from: usize,
    on_pad: usize,
    /// How long the track stays at the pad's level, s.
    stay_s: f64,
    /// How far up the stay lets the rocket be when it begins, m.
    climbed_m: f64,
    /// How far the median of its samples may stand from the pad, m.
    level_error_m: f64,
    /// Whether the samples are no pad: that is too far, or the stay may be a coast's, or a fall
    /// into the climb leaves too little rest. The pad is then the track's zero, if it has one.
    short_pad: bool,
    /// The pad's samples' median, m.
    level_m: f64,
    /// The first height, m: on a short pad, the zero a logger that records from launch writes first,
    /// or the climb's first height in one that writes none.
    first_m: f64,
    /// The gap from an earlier level that may have been the pad instead, m (#1158).
    level_gap_m: f64,
    /// The filtered height the log starts at, m.
    start_m: f64,
    /// A fall into the climb.
    pad_fall: Option<Fall>,
}

/// The pad's height on the track, m, and how far off it may be.
#[derive(Clone, Copy)]
struct Pad {
    height_m: f64,
    /// How far the samples or the zero it is read from may stand from it, m.
    error_m: f64,
    /// How far off another level stands that may be the pad instead, m: the track rests at both, or its own zero and
    /// its samples bear each out. The error is beside it.
    gap_m: f64,
}

/// Why a log's start gives no pad.
enum NoStart {
    /// The track never climbs the rise above its start.
    NoClimb,
    /// Every reading of the height track is withheld.
    Withheld { reason: Reason, detail: String },
}

/// A height for a withheld reading's detail, to a tenth of a meter; one no flight reaches, as a bad sample can give, by its
/// power of ten.
fn meters(height_m: f64) -> String {
    if height_m.abs() < 1e6 {
        format!("{height_m:.1}")
    } else {
        format!("{height_m:.1e}")
    }
}

/// Why a short pad's samples aren't one, for a withheld reading's detail.
fn short_pad_detail(rise: f64, stay_s: f64, climbed_m: f64) -> String {
    if climbed_m <= LIFTOFF_ALLOWANCE_M {
        return format!(
            "the track stays within {:.1} m of its start for {stay_s:.2} s, and its top stands no \
             higher above that than a coast through it could climb. So the log may start in the \
             coast, and not on the pad",
            0.5 * rise
        );
    }
    // One sample alone says nothing of how fast the rocket was climbing.
    let climbed = if climbed_m.is_finite() {
        format!("{} m", meters(climbed_m))
    } else {
        "any height".to_owned()
    };
    format!(
        "the track stays within {:.1} m of its start for {stay_s:.2} s, so the rocket may have \
         climbed {climbed} before the log starts. That is more than the pad's {:.0} m \
         allowance. Either the log starts after liftoff, as a logger recording from launch \
         does, or it holds too little of the pad to tell liftoff",
        0.5 * rise,
        LIFTOFF_ALLOWANCE_M
    )
}

/// The fall into the climb, for a withheld reading's detail.
fn fall_detail(fall: &Fall) -> String {
    let below = if fall.after_rest {
        "the level it rests at last"
    } else {
        "its start"
    };
    format!(
        "the track falls {:.1} m below {below} before the climb, and climbs from the fall \
         without resting again for {:.2} s: a disturbance on the pad, such as a pressure \
         pulse at ignition",
        fall.depth_m, fall.resting_s
    )
}

/// When a stay at the pad's level was seen: on the log's clock, s.
///
/// The stay is told by the filtered track, whose first samples are medians of windows the log's
/// start cuts short. On a climb such a median is the height at its window's middle, later than
/// the sample it stands for, so a short stay shows less of the climb than its samples span.
struct Stay {
    /// The first raw sample.
    first_s: f64,
    /// When the filter reads the first filtered sample, and the last.
    seen_s: (f64, f64),
    /// How much of a climb at [`LIFTOFF_ACCELERATION_M_S2`] the filter's bend hides at the two, m
    /// ([`seen_by_the_filter`]).
    bend_m: f64,
    /// The stay's middle sample, or its middle two: its median, on a climb.
    middle_s: (f64, f64),
}

/// When the filter reads its sample `k`, s, and how far above the climb's own height then it puts it, m, on
/// a climb at [`LIFTOFF_ACCELERATION_M_S2`].
///
/// It is told by filtering the clock itself, and the climb `A t²/2`, over the rows about `k` that hold a
/// height. A median of an odd count is one of its samples: that sample's time, with nothing off. One of an
/// even count is the mean of two samples `d` apart: the time between them, and `A d²/8` above. The line read next
/// to a gap ([`gaps::median_between`]) is a chord of the climb read at its end: that sample's own time, and
/// below.
fn seen_by_the_filter(
    time: &[f64],
    heights: &[f64],
    k: usize,
    (half, interval): (usize, f64),
    cuts: &[Gap],
) -> (f64, f64) {
    // Past the median's window and the line's, what the rows hold doesn't reach `k`.
    let rows = k.saturating_sub(2 * half + 5)..(k + 2 * half + 6).min(time.len());
    let from = rows.start;
    let from_s = time[from];
    let cuts: Vec<Gap> = cuts
        .iter()
        .filter(|gap| rows.start <= gap.before && gap.after < rows.end)
        .map(|gap| Gap {
            before: gap.before - from,
            after: gap.after - from,
            ..*gap
        })
        .collect();
    let at_k = |of: &dyn Fn(f64) -> f64| {
        let values: Vec<f64> = rows
            .clone()
            .map(|j| {
                if heights[j].is_finite() {
                    of(time[j] - from_s)
                } else {
                    f64::NAN
                }
            })
            .collect();
        gaps::median_between(&time[rows.clone()], &values, (half, interval), &cuts)[k - from]
    };
    let climb_m = |t: f64| 0.5 * LIFTOFF_ACCELERATION_M_S2 * t * t;
    let seen_s = at_k(&|t| t);
    (seen_s + from_s, at_k(&climb_m) - climb_m(seen_s))
}

impl Stay {
    /// The stay `range` of a track, filtered over `half` samples either side of a log that samples
    /// every `interval` s, its windows cut at `cuts`.
    fn new(
        time: &[f64],
        heights: &[f64],
        range: Range<usize>,
        filter: (usize, f64),
        cuts: &[Gap],
    ) -> Option<Self> {
        let held: Vec<f64> = range
            .clone()
            .filter(|k| heights[*k].is_finite())
            .map(|k| time[k])
            .collect();
        let last = held.len().checked_sub(1)?;
        let (from_s, above_m) = seen_by_the_filter(time, heights, range.start, filter, cuts);
        let (to_s, above_end_m) = seen_by_the_filter(time, heights, range.end - 1, filter, cuts);
        Some(Self {
            first_s: time[range.start],
            seen_s: (from_s, to_s),
            // Read high at its start, or low at its end, the stay shows less of a climb than it holds.
            bend_m: above_m.max(0.0) + (-above_end_m).max(0.0),
            middle_s: (held[last / 2], held[last.div_ceil(2)]),
        })
    }

    /// How long the filtered track shows it to be, s.
    fn shown_s(&self) -> f64 {
        self.seen_s.1 - self.seen_s.0
    }

    /// The most the stay hides of a climb, m: `3r/2` ([`Self::climbing_s`]), and the filter's bend.
    fn hidden_m(&self, rise: f64) -> f64 {
        1.5 * rise + self.bend_m
    }

    /// The most the stay hides of a climb over how long it is shown to be: the rocket's mean speed in
    /// it at most, m/s.
    fn mean_speed_m_s(&self, rise: f64) -> f64 {
        let shown_s = self.shown_s();
        if shown_s > 0.0 {
            self.hidden_m(rise) / shown_s
        } else {
            f64::INFINITY
        }
    }

    /// How long a rocket may have been climbing by `at_s`, s: nothing or less where it hadn't
    /// left the pad.
    ///
    /// It leaves the pad at `A`, [`LIFTOFF_ACCELERATION_M_S2`], or more. The track stays within
    /// half the rise `r` of its start, or rests at the last rest's level. The noise the rise is sized
    /// for, `r/2` at each end, can hide `r` of a climb, and the track itself moves up to `r/2`
    /// (#773): the stay hides a climb of `3r/2`, and a little more by the filter
    /// ([`Self::hidden_m`]). From rest at `A` that takes `x = √(3r/A)`. So a
    /// stay shown for `x` or longer holds the pad's last sample, and the rocket left it at most `x`
    /// before the stay's end. In a shorter one, shown for `t`, it climbs at `3r/(2t)` on the
    /// mean, its speed at the middle, `3r/(2 A t)` after it left.
    fn climbing_s(&self, rise: f64, at_s: f64) -> f64 {
        let (from_s, to_s) = self.seen_s;
        let hidden_s = (2.0 * self.hidden_m(rise) / LIFTOFF_ACCELERATION_M_S2).sqrt();
        if self.shown_s() < hidden_s {
            self.mean_speed_m_s(rise) / LIFTOFF_ACCELERATION_M_S2 + at_s - 0.5 * (from_s + to_s)
        } else {
            hidden_s + at_s - to_s
        }
    }

    /// How far up a rocket may be at `at_s`, m.
    fn up_m(&self, rise: f64, at_s: f64) -> f64 {
        0.5 * LIFTOFF_ACCELERATION_M_S2 * self.climbing_s(rise, at_s).max(0.0).powi(2)
    }

    /// How far up a rocket may already be at the stay's first sample, m.
    fn climbed_m(&self, rise: f64) -> f64 {
        self.up_m(rise, self.first_s)
    }

    /// How far the median of the stay's samples may stand from the pad, m.
    ///
    /// It is the climb's height at the stay's middle sample, or the mean of its heights at the
    /// middle two. That is nothing where they are the pad's, as in a stay of `2x` or longer at an
    /// even rate. So short a stay can't average the pad's noise out either, so half the rise, the
    /// noise it is sized for, is added (#773).
    fn median_error_m(&self, rise: f64) -> f64 {
        let (low_s, high_s) = self.middle_s;
        let lifted_m = 0.5 * (self.up_m(rise, low_s) + self.up_m(rise, high_s));
        if lifted_m > 0.0 {
            lifted_m + 0.5 * rise
        } else {
            0.0
        }
    }

    /// Whether the stay may be a coast's, on a track whose top stands `top_m` above its median.
    ///
    /// A log that starts in a coast, however high, has a stay too. The rocket moves through it at
    /// [`Self::mean_speed_m_s`] at most, and a coast at `v` climbs `v²/(2g)` more. A coast whose
    /// top lies within the stay falls no more than `3r/2` either side of it, and half of the
    /// samples lie within a quarter of that. It spends no longer there than `2 √(3r/g)`, so a longer stay
    /// is no such coast's, however low the hop after it. A top no higher than either, and the rise for the
    /// noise, may be a coast's.
    fn may_be_a_coast(&self, rise: f64, top_m: f64) -> bool {
        let (from_s, to_s) = self.seen_s;
        let early_s = (0.5 * (from_s + to_s) - self.middle_s.0).max(0.0);
        let speed_m_s = self.mean_speed_m_s(rise) + STANDARD_GRAVITY_MPS2 * early_s;
        let over_the_top_s = 2.0 * (2.0 * self.hidden_m(rise) / STANDARD_GRAVITY_MPS2).sqrt();
        let past_its_top_m = if self.shown_s() <= over_the_top_s {
            0.375 * rise
        } else {
            0.0
        };
        let coast_m = (speed_m_s * speed_m_s / (2.0 * STANDARD_GRAVITY_MPS2)).max(past_its_top_m);
        // A height that isn't a number may be.
        top_m.is_nan() || top_m <= coast_m + rise
    }
}

/// Where `heights` put the pad, or `None` if they never climb the rise above their start.
fn place_start(
    time: &[f64],
    heights: Vec<f64>,
    zeroed: bool,
    (half, interval): (usize, f64),
    rise: f64,
) -> Option<Start> {
    // Rows with no height at the log's start aren't time on the pad.
    let head = heights.iter().take_while(|h| !h.is_finite()).count();
    let gaps = gaps::gaps(time, &heights, SPEED_WINDOW_S);
    let long: Vec<Gap> = gaps.iter().copied().filter(Gap::is_long).collect();
    let holes = gaps::holes(time, &heights, SPEED_WINDOW_S);
    let cuts: Vec<Gap> = holes.iter().copied().filter(Gap::is_long).collect();
    let filtered = gaps::median_between(time, &heights, (half, interval), &cuts);
    let start = filtered[head..]
        .iter()
        .copied()
        .find(|h| h.is_finite())
        .unwrap_or(f64::NAN);
    let apogee_index = arg_max(&filtered[head..])? + head;
    // A log that slows down before its top spans seconds with the median's count of samples there,
    // and would read the top low: its windows about the top are then a steady log's at that rate.
    let from_top = (head, start + rise, apogee_index);
    let slowed = gaps::about_a_slow_top(time, &heights, &filtered, from_top, half);
    let slows = slowed.is_some();
    let filtered = slowed.unwrap_or(filtered);
    let apogee_index = arg_max(&filtered[head..]).map_or(apogee_index, |index| index + head);
    let climb = filtered[head..=apogee_index]
        .iter()
        .position(|h| *h >= start + rise)?
        + head;
    let before_climb = before_climb(&filtered, time, (head, climb), start, rise, &gaps);
    // After a fall to a level the track rests at: the medians of the stay at the start and of the
    // last rest. Within the rise of each other they are one level, the start's pad: a noisy pad's
    // lowest filtered heights can stand the rise below its first. Further apart, the last rest is
    // the pad, and the other may have been it (#1158): a logger carried down to the pad and a
    // level the pressure moved to before liftoff look alike, so the gap enters the pad's error.
    let mut one_level_m = None;
    let (before_climb, level_gap_m) = match before_climb {
        BeforeClimb::Rests {
            from,
            last,
            level_m,
            before_end,
            ..
        } => {
            let (pad_from, on_pad) = last_rest_samples(&filtered, (from, last), level_m, rise);
            let level = |range: &[f64]| {
                let mut finite: Vec<f64> =
                    range.iter().copied().filter(|h| h.is_finite()).collect();
                median(&mut finite)
            };
            match (
                level(&heights[pad_from..on_pad]),
                level(&heights[head..before_end]),
            ) {
                (Some(last_m), Some(start_m)) if (last_m - start_m).abs() > rise => {
                    (before_climb, (last_m - start_m).abs())
                }
                (last_m, _) => {
                    one_level_m = last_m;
                    (BeforeClimb::AtStart, 0.0)
                }
            }
        }
        other => (other, 0.0),
    };
    let pad_fall = match before_climb {
        BeforeClimb::Falls(fall) => Some(fall),
        BeforeClimb::Rests { then_falls, .. } => then_falls,
        BeforeClimb::AtStart => None,
    };
    // The pad: the median of the samples to the last within half the rise of the start before
    // the climb, the allowance and a step, so that the pad's noise doesn't end it early and the
    // climb lends it few samples; before a fall into the climb, those before the fall; after a
    // fall to a level the track rests at, the last rest before the climb (#1158): back from its
    // last sample within half the rise of where it ends, for as long as the samples rest.
    let (pad_from, on_pad) = match before_climb {
        BeforeClimb::Falls(fall) => (head, fall.begin.max(head + 1)),
        BeforeClimb::AtStart => (
            head,
            filtered[head..climb]
                .iter()
                .rposition(|h| *h <= start + 0.5 * rise)
                .map_or(head + 1, |last| head + last + 1),
        ),
        BeforeClimb::Rests {
            from,
            last,
            level_m,
            ..
        } => last_rest_samples(&filtered, (from, last), level_m, rise),
    };
    // A log that may start further up than the allowance has no pad to tell liftoff by: a logger
    // that records from launch writes its zero, then climbs.
    let stay_s = time[on_pad - 1] - time[pad_from];
    let stay = Stay::new(time, &heights, pad_from..on_pad, (half, interval), &cuts)?;
    let climbed_m = stay.climbed_m(rise);
    let finite =
        |range: &[f64]| -> Vec<f64> { range.iter().copied().filter(|h| h.is_finite()).collect() };
    // Between two rests at one level the track fell away from it, for longer, maybe, than it rested: the
    // samples in that fall are no pad's.
    let mut level = finite(&heights[pad_from..on_pad]);
    if let Some(one_level_m) = one_level_m {
        level.retain(|h| (h - one_level_m).abs() <= rise);
    }
    let level_m = median(&mut level).unwrap_or(start);
    // A track on a zero has it to read from, so its samples are the pad only where the rocket
    // can't be past the allowance. Nor are they where they may be a coast's, or where they don't
    // rest before a fall into the climb.
    let short_pad = zeroed && climbed_m > LIFTOFF_ALLOWANCE_M
        || stay.may_be_a_coast(rise, filtered[apogee_index] - level_m)
        || pad_fall
            .as_ref()
            .is_some_and(|fall| stay_s < fall.resting_s);
    let first_m = heights[head];
    Some(Start {
        heights,
        filtered,
        gaps,
        long,
        holes,
        cuts,
        slows,
        head,
        apogee_index,
        climb,
        pad_from,
        on_pad,
        stay_s,
        climbed_m,
        level_error_m: stay.median_error_m(rise),
        short_pad,
        level_m,
        first_m,
        level_gap_m,
        start_m: start,
        pad_fall,
    })
}

/// How far a zero that is the pad's only by a word may stand from it, m, by a first sample `s`
/// above it (#646).
///
/// The zero sits within [`PAD_ZERO_M`] of the pad, as a zero set on the pad drifts. The sample
/// reads `s = c − z + n` after a climb `c` of up to `climbed_m` before the log, `z` the zero's
/// height above the pad and `n` the barometer's noise, up to [`NOISE_M`] (#773). So the zero
/// stands `c + n − s` above the pad: as far as `s` below it or `climbed_m − s` above it, the noise
/// more either way.
fn word_zero_error_m(first_m: f64, climbed_m: f64) -> f64 {
    (first_m.abs().max(climbed_m - first_m) + NOISE_M).min(PAD_ZERO_M)
}

impl Start {
    /// The pad this start gives, or why it gives none: the samples that rest on it, else the
    /// track's zero.
    fn pad(&self, track: &Track, by_word: bool, rise: f64) -> Result<Pad, NoStart> {
        let start_m = if self.short_pad {
            self.first_m
        } else {
            self.level_m
        };
        if by_word && start_m.abs() > PAD_ZERO_M {
            return Err(NoStart::Withheld {
                reason: Reason::StartsOffThePad,
                detail: format!(
                    "the log starts {start_m:.2} m from the logger's zero. That is more than the \
                     {PAD_ZERO_M:.1} m the weather and the noise move a zero on the pad. It didn't \
                     start on the pad, or its heights aren't above the pad. An altitude above sea \
                     level mapped as one above the ground reads so: map it as altitude_msl"
                ),
            });
        }
        // With no pad, a track whose heights stand on a zero reads from that zero; one with no
        // such zero, as a pressure track, can't place the pad.
        if self.short_pad && !track.zeroed {
            let (reason, detail) = match &self.pad_fall {
                Some(fall) => (
                    Reason::DisturbedPad,
                    format!(
                        "{}; and before the fall the track stays within {:.1} m of its start \
                         for only {:.2} s, with no zero to place the pad by",
                        fall_detail(fall),
                        0.5 * rise,
                        self.stay_s
                    ),
                ),
                None => (
                    Reason::ShortPad,
                    format!(
                        "the track stays within {:.1} m of its start for {:.2} s, too short to \
                         show that the rocket wasn't already climbing, and it has no zero to place \
                         the pad by. Either the log starts after liftoff, as a logger recording \
                         from launch does, or it holds too little of the pad",
                        0.5 * rise,
                        self.stay_s
                    ),
                ),
            };
            return Err(NoStart::Withheld { reason, detail });
        }
        // A short pad read from a zero is as far off as the zero: a zero the logger set on the
        // pad is the pad's. A pad of samples is as far off as their median may stand from it, and
        // no further than it stands from such a zero.
        let (height_m, error_m) = if !self.short_pad {
            let error_m = self.level_error_m;
            let own_zero = track.zeroed && !by_word;
            (
                self.level_m,
                if own_zero {
                    error_m.min(self.level_m.abs())
                } else {
                    error_m
                },
            )
        } else if by_word {
            (0.0, word_zero_error_m(self.first_m, self.climbed_m))
        } else {
            (0.0, 0.0)
        };
        Ok(Pad {
            height_m,
            error_m,
            gap_m: self.level_gap_m,
        })
    }

    /// The heights the pad may lie between, m, by a start too short to be a pad: the logger's own
    /// zero, a word's give or take how far off it may be, or, with no zero, from half the rise
    /// above its samples' median, for their noise, down to as far as it may stand above the pad.
    fn pad_range(&self, track: &Track, by_word: bool, rise: f64) -> (f64, f64) {
        if by_word {
            let error_m = if self.first_m.abs() > PAD_ZERO_M {
                PAD_ZERO_M
            } else {
                word_zero_error_m(self.first_m, self.climbed_m)
            };
            (-error_m, error_m)
        } else if track.zeroed {
            (0.0, 0.0)
        } else {
            (self.level_m - self.level_error_m, self.level_m + 0.5 * rise)
        }
    }
}

/// A log's start, settled on.
struct Settled {
    start: Start,
    pad: Pad,
    /// The start without the log's first [`FIRST_SAMPLES`] samples, where `start` holds any of them.
    later: Option<Start>,
    /// The rows those samples take, with any blank ones among them.
    first_rows: usize,
    /// How far above the pad another level that may be the pad instead stands, m: the rocket may leave from either.
    rest_above_m: f64,
    /// How far above the pad the highest level stands that is no height a sensor may have stuck at in the climb, m: the
    /// pad's own, or one the log's zero bears out. Below 0 where the pad read may be such a height itself.
    leaves_above_m: f64,
    /// Whether the pad read stands further above the logger's own zero than a zero drifts, with one of the first samples by
    /// that zero. It may then be a height the sensor stuck at in the climb, and liftoff isn't read off it.
    past_the_zero: bool,
}

/// Settles where the pad is without trusting the log's first samples (#1103).
///
/// One or two of a log's first [`FIRST_SAMPLES`] samples may be bad, and no log shows that they
/// aren't. So the start is placed twice: with those samples, less any that
/// [`without_bad_start`] takes out, and without any of them, which holds no bad one.
///
/// - **The pad stands without them.** Where both starts place it alike, within half the rise, the
///   first stands. Else some of them are bad, and the start is the one without them. They aren't, and
///   the first start stands, where it is a level of the track's own: where all three are off the
///   later level and stand together, as at least one of them is good; or where the track rests at
///   that level again, below the later one or after a jump no rocket makes. Another
///   higher level may be one a sensor stuck at in the climb, with one or two bad samples at the same
///   height. The first start stands
///   too where all three are off and the later pad's error holds it, as where the climb takes them
///   apart. Where all three are off and the first start doesn't stand, any that a zero
///   bears out may be the pad, or with no zero any at all, so the pad's error holds the farthest. Whichever stands, where the track rests again at the level of one
///   of the three away from the pad, that may be the pad, so the gap between the two enters the pad's error.
/// - **The pad rests on them.** Without them the log holds too little of the pad, and places it
///   no better than [`Start::pad_range`]. The pad's error takes in that range. On the logger's own
///   zero the readings are withheld where it passes [`PAD_ZERO_M`], the most they let a zero stand
///   from the pad. On a word's zero it may be twice that, as the samples and the zero may each
///   stand that far off. With no zero, [`heights`] weighs it against the rest of the apogee's bound.
/// - **The climb rests on them**: the readings are withheld.
///
/// A file that starts in the climb by its format's own rule holds no pad to read, so the rule alone places it
/// ([`start_in_the_climb`]).
fn settle_start(
    log: &FlightLog,
    track: &Track,
    (half, interval): (usize, f64),
    rise: f64,
) -> Result<Settled, NoStart> {
    let time = &track.time_s;
    // The rows of the log's first samples that hold a height.
    let first_rows = track
        .height_m
        .iter()
        .enumerate()
        .filter(|(_, h)| h.is_finite())
        .nth(FIRST_SAMPLES - 1)
        .map_or(track.height_m.len(), |(row, _)| row + 1);
    let mut later = track.height_m.clone();
    later[..first_rows].fill(f64::NAN);
    // The log starts for the readings after any bad first samples, or they would take them for
    // the pad.
    let heights = without_bad_start(&track.height_m, time, half, rise)
        .unwrap_or_else(|| track.height_m.clone());
    if let Some(below) = track.pad_below {
        return start_in_the_climb(time, heights, below, (half, interval), rise);
    }
    let by_word = zero_by_word(log, track);
    let with = place_start(time, heights, track.zeroed, (half, interval), rise);
    let without = place_start(time, later, track.zeroed, (half, interval), rise);
    let Some(without) = without else {
        return Err(match with {
            None => NoStart::NoClimb,
            Some(_) => NoStart::Withheld {
                reason: Reason::NoClimb,
                detail: format!(
                    "the altitude never climbs {rise:.1} m above where the log starts once its \
                     first {FIRST_SAMPLES} samples are left out, and one or two of them may be bad"
                ),
            },
        });
    };
    let first: Vec<f64> = track.height_m[..first_rows]
        .iter()
        .copied()
        .filter(|h| h.is_finite())
        .collect();
    if !without.short_pad {
        let later_pad = without.pad(track, by_word, rise)?;
        let pad = with
            .as_ref()
            .ok_or(NoStart::NoClimb)
            .and_then(|start| start.pad(track, by_word, rise));
        let level_m = without.level_m;
        let off: Vec<f64> = first
            .iter()
            .copied()
            .filter(|h| (h - level_m).abs() > rise)
            .collect();
        // Two bad ones can make a level, so all three are the track's own only where they stand
        // together, or where the climb takes them apart by no more than the later pad's error.
        let together = off.iter().copied().fold(f64::MIN, f64::max)
            - off.iter().copied().fold(f64::MAX, f64::min)
            <= rise;
        let held = |pad: &Pad| {
            let (low_m, high_m) = (level_m - later_pad.error_m, level_m + 0.5 * rise);
            (pad.height_m - low_m).max(high_m - pad.height_m) <= later_pad.error_m
        };
        // A higher level the track rests at again may be a sensor's that stuck in the climb, unless the track gets there faster
        // than a rocket.
        let own = off.len() == FIRST_SAMPLES && (together || pad.as_ref().is_ok_and(held))
            || off.iter().any(|h| {
                (*h < level_m || !climbs_to(&without, time, *h, rise))
                    && rests_from(&without, time, 0, *h, rise)
                    && !pad
                        .as_ref()
                        .is_ok_and(|pad| (h - pad.height_m).abs() > rise)
            });
        let alike = pad
            .as_ref()
            .is_ok_and(|pad| (pad.height_m - level_m).abs() <= 0.5 * rise);
        let all_off = off.len() == FIRST_SAMPLES && !together && !pad.as_ref().is_ok_and(held);
        // A sensor that stuck as the rocket climbed makes a level as well, and then the three are good, and in the climb.
        let from_a_climb =
            !alike && !own && sticks_in_a_climb(&first, &track.height_m, &without, time, rise);
        let (start, mut pad, later) = if alike || own {
            match (with, pad) {
                (Some(start), Ok(pad)) => {
                    let pad = Pad {
                        error_m: pad.error_m.max(later_pad.error_m),
                        gap_m: pad.gap_m.max(later_pad.gap_m),
                        ..pad
                    };
                    (start, pad, Some(without))
                }
                (None, _) => return Err(NoStart::NoClimb),
                (_, Err(why)) => return Err(why),
            }
        } else {
            // Where all three stand on the level and the start with them is no pad, it is none without them.
            if off.is_empty()
                && with.is_some()
                && let Err(why) = pad
            {
                return Err(why);
            }
            // On the logger's own zero that shows where neither the level nor any of them is as near it as a zero stands to
            // its pad. With no zero it shows where they climb to the level.
            let own_zero = track.zeroed && !by_word;
            let far = |h: &f64| h.abs() > PAD_ZERO_M;
            let why = if own_zero && far(&level_m) && first.iter().all(far) {
                Some(format!(
                    "stands within {PAD_ZERO_M:.1} m of the logger's zero"
                ))
            } else if !track.zeroed
                && (from_a_climb || climbs_from_one(&first, &without, time, rise))
            {
                Some("shows that the rocket wasn't climbing by then".to_owned())
            } else {
                None
            };
            if let Some(why) = why {
                return Err(NoStart::Withheld {
                    reason: Reason::ShortPad,
                    detail: format!(
                        "the log stays at {level_m:.1} m after its first {FIRST_SAMPLES} samples, but neither that \
                         level nor any of the three {why}. The log may start in the climb, with a sensor \
                         that then stuck"
                    ),
                });
            }
            (without, later_pad, None)
        };
        let seen = later.as_ref().unwrap_or(&start);
        let mut above = rests_again(&first, seen, time, &start, &pad, rise);
        let mut may_leave_above_m: f64 = 0.0;
        // Those a zero bears out: it stands within [`PAD_ZERO_M`] of the pad.
        let by_zero = off
            .iter()
            .filter(|h| h.abs() <= PAD_ZERO_M)
            .map(|h| h - pad.height_m);
        if all_off && track.zeroed {
            // One of the three at least is good, and the pad has moved since or the climb has begun: any the zero bears
            // out may be the pad.
            above.extend(by_zero);
            if above.is_empty() {
                return Err(NoStart::Withheld {
                    reason: Reason::ShortPad,
                    detail: format!(
                        "none of the log's first {FIRST_SAMPLES} samples stands on the level after them, or \
                         within {PAD_ZERO_M:.1} m of the logger's zero, and one or two of them may be bad"
                    ),
                });
            }
        } else if all_off {
            // And with no zero, any at all, whether or not the track rests at its level again.
            above.clear();
            let from_pad = off.iter().map(|h| h - pad.height_m);
            let farthest_m = from_pad.clone().map(f64::abs).fold(0.0, f64::max);
            pad.error_m = pad.error_m.max(farthest_m + 0.5 * rise);
            may_leave_above_m = from_pad.fold(0.0, f64::max);
        } else if track.zeroed && !by_word && level_m.abs() > PAD_ZERO_M {
            // A pad further from the logger's own zero than one drifts, and samples of the three on that zero: either
            // may be right.
            above.extend(by_zero);
        }
        if track.zeroed && from_a_climb {
            // Nearer the zero than that, the zero may be the pad.
            above.push(-pad.height_m);
        }
        // Nor is a rest at a level so far above the logger's own zero cleared of being a stuck sensor's where one of the three
        // stands by that zero.
        let past_the_zero = track.zeroed
            && !by_word
            && level_m > PAD_ZERO_M
            && first.iter().any(|h| h.abs() <= PAD_ZERO_M);
        let leaves_above_m = if past_the_zero || track.zeroed && from_a_climb {
            // The level may be a height the sensor stuck at, and then the rocket left from the zero.
            -pad.height_m
        } else {
            highest_pad_m(&above, track, seen, time, &pad, rise)
        };
        let mut settled = Settled::new(
            start,
            pad,
            later,
            first_rows,
            (&above, leaves_above_m),
            rise,
        );
        settled.rest_above_m = settled.rest_above_m.max(may_leave_above_m);
        settled.past_the_zero = past_the_zero && settled.pad.height_m > PAD_ZERO_M;
        return Ok(settled);
    }
    let with = with.ok_or(NoStart::NoClimb)?;
    let pad = with.pad(track, by_word, rise)?;
    let (low_m, high_m) = without.pad_range(track, by_word, rise);
    let far_m = (pad.height_m - low_m)
        .abs()
        .max((pad.height_m - high_m).abs());
    // The logger's own zero bears the samples out where they are no farther from it than the pad's
    // noise moves them.
    let borne_out = track.zeroed && !by_word && far_m <= 0.5 * rise;
    let most_m = if track.zeroed { PAD_ZERO_M } else { f64::MAX };
    if !by_word && far_m > most_m {
        let elsewhere = if track.zeroed {
            format!("the logger's zero is {far_m:.1} m from them")
        } else {
            "the rest of the log is a climb, which can't place the pad".to_owned()
        };
        return Err(NoStart::Withheld {
            reason: Reason::ShortPad,
            detail: format!(
                "the log's pad rests on its first {FIRST_SAMPLES} samples, one or two of which may \
                 be bad, and {elsewhere}"
            ),
        });
    }
    // Where the zero places the pad though the log starts further below it than a zero drifts, the zero may be wrong.
    if with.short_pad && track.zeroed && !by_word && starts_far_below(track, first_rows, rise) {
        return Err(NoStart::Withheld {
            reason: Reason::ShortPad,
            detail: format!(
                "the log starts {:.1} m below the logger's zero, more than the {PAD_ZERO_M:.1} m a zero may stand \
                 from its pad, and climbs from there. The zero may be wrong, or the air at the sensor's port disturbed, \
                 and the log holds too little of the pad to tell",
                -first.iter().copied().fold(f64::MAX, f64::min)
            ),
        });
    }
    // A pad read from the logger's own zero is as far off as the lowest of the samples stands below it. No climb takes the
    // rocket down, so where that sample is good the pad is there, or lower still where the track never comes back so low, as it
    // may be in the climb. Below what a zero drifts by, and the pad's noise under that, it is a bad one.
    let under_m = if with.short_pad && track.zeroed && !by_word {
        let near = 0.5 * rise;
        let below = || {
            first
                .iter()
                .map(|h| -h)
                .filter(|m| (near..=PAD_ZERO_M + near).contains(m))
        };
        let lowest_m = below().fold(0.0, f64::max);
        let so_low = below().filter(|m| lowest_m - m <= near).count();
        let comes_back = without.heights[..without.apogee_index]
            .iter()
            .any(|h| *h <= near - lowest_m);
        if so_low == 1 && !comes_back {
            PAD_ZERO_M
        } else {
            lowest_m.min(PAD_ZERO_M)
        }
    } else {
        0.0
    };
    let error_m = if borne_out {
        pad.error_m.max(under_m)
    } else {
        pad.error_m.max(far_m).max(under_m)
    };
    let above = rests_again(&first, &without, time, &with, &pad, rise);
    // Two bad samples may have placed the pad at a height the sensor sticks at later, with the good one below it. So where the
    // rest of the log allows no pad that high, the rocket left from as high as it does allow.
    let highest_m = if track.zeroed { 0.0 } else { high_m };
    let too_high = pad.height_m > highest_m + rise;
    let one_below = first.iter().any(|h| *h < pad.height_m - 0.5 * rise);
    if too_high
        && one_below
        && rests_from(&without, time, 0, pad.height_m, rise)
        && climbs_to(&without, time, pad.height_m, rise)
    {
        return Err(NoStart::Withheld {
            reason: Reason::ShortPad,
            detail: format!(
                "the log's pad rests on its first {FIRST_SAMPLES} samples, one or two of which may be bad, and the \
                 track climbs to their height, {:.1} m, and stays there. The sensor may have stuck in the climb",
                pad.height_m
            ),
        });
    }
    let above_m = highest_pad_m(&above, track, &without, time, &pad, rise);
    let leaves_above_m = if above_m > 0.0 || too_high && !one_below {
        above_m
    } else {
        (highest_m - pad.height_m).min(0.0)
    };
    let pad = Pad { error_m, ..pad };
    Ok(Settled::new(
        with,
        pad,
        Some(without),
        first_rows,
        (&above, leaves_above_m),
        rise,
    ))
}

/// Whether a log on its logger's own zero starts further below it than a zero drifts from its pad, [`PAD_ZERO_M`], with half the
/// `rise` for the pad's noise, and climbs on from there. A bad sample's track jumps back to a pad instead.
///
/// Any of the log's first samples may be bad, but not all, and the ones after them are good. So the climb is looked for from a
/// first sample down there to a good one no longer so low, however the first ones lie. A rocket that left at the first such one
/// must get there at [`FASTEST_BOOST_M_S2`].
/// - Where the first good sample is far below too, that one climb is enough, or one from the speed the good ones already have
///   where none of them falls.
/// - Where it isn't, and stands clear of the low ones, they may all be bad. The track must also go on at half that climb's mean speed or more, as a
///   rocket does and a pad doesn't.
///
/// No climb goes below the good one of the first samples. So a later one that stands below them all, by more than the noise at
/// both, shows a disturbance of the pressure instead, and the zero stands.
fn starts_far_below(track: &Track, first_rows: usize, rise: f64) -> bool {
    let near = 0.5 * rise;
    let far = |h: f64| -h > PAD_ZERO_M + near;
    let samples = || {
        (track.height_m.iter().zip(&track.time_s).enumerate())
            .filter(|(_, (h, _))| h.is_finite())
            .map(|(row, (h, t))| (row, *h, *t))
    };
    let first = || samples().take_while(|(row, ..)| *row < first_rows);
    let low = || first().filter(|(_, h, _)| far(*h));
    let Some((.., from_s)) = low().next() else {
        return false;
    };
    // How far a rocket that left with the first low sample climbs from one time to another at most, m.
    let boosts_m = |last_s: f64, t: f64| {
        0.5 * FASTEST_BOOST_M_S2 * ((t - from_s).powi(2) - (last_s - from_s).powi(2))
    };
    let mut good = samples().skip_while(|(row, ..)| *row < first_rows);
    let Some((_, mut last_m, mut last_s)) = good.next() else {
        return false;
    };
    // The pad's noise alone can lift a sample over the limit, so one that has left it stands clear of the low ones as well.
    if !far(last_m) && low().all(|(_, h, _)| last_m - h > near) {
        // Others of the first may be bad, so the climb is looked for without one of them, too, and without those no climb off the
        // zero passes through.
        let climbs_on = |bad: &dyn Fn(usize, f64) -> bool| {
            let kept = || samples().filter(|(row, h, _)| *row >= first_rows || !bad(*row, *h));
            (kept().zip(kept().skip(1)).zip(kept().skip(2)))
                .take_while(|(((row, ..), _), _)| *row < first_rows)
                .any(|(((_, h, t), (_, on_m, on_s)), (_, next_m, next_s))| {
                    let (climbed_m, over_s) = (on_m - h, on_s - t);
                    far(h)
                        && !far(on_m)
                        && climbed_m <= boosts_m(t, on_s) + near
                        && (next_m - on_m) / (next_s - on_s) >= 0.5 * climbed_m / over_s
                })
        };
        let off_the_zero =
            |at: usize| climbs_on(&|row, h| row != at && (far(h) || h > last_m + near));
        return climbs_on(&|_, _| false)
            || first().any(|(at, ..)| climbs_on(&|row, _| row == at))
            || first().any(|(at, ..)| off_the_zero(at));
    }
    let lowest_first_m = first().map(|(_, h, _)| h).fold(f64::MAX, f64::min);
    let (mut speed_m_s, mut falls) = (0.0, false);
    if last_m < lowest_first_m - rise {
        return false;
    }
    for (_, h, t) in good {
        let (climbed_m, over_s) = (h - last_m, t - last_s);
        if !far(h) {
            let flies_on_m = speed_m_s * over_s + FASTEST_BOOST_M_S2 * over_s * over_s;
            return climbed_m <= boosts_m(last_s, t) + near
                || !falls && climbed_m <= flies_on_m + near;
        }
        if h < lowest_first_m - rise {
            return false;
        }
        falls |= climbed_m < -near;
        speed_m_s = climbed_m / over_s;
        (last_m, last_s) = (h, t);
    }
    false
}

/// The start of a file that begins in the climb by its format's own rule, as an RRC3's does: it holds no pad, however near
/// its first rows come to where that may lie, and the pad is as far `below` its zero as the rule says.
fn start_in_the_climb(
    time: &[f64],
    heights: Vec<f64>,
    below: PadBelow,
    filter: (usize, f64),
    rise: f64,
) -> Result<Settled, NoStart> {
    let start = place_start(time, heights, true, filter, rise).ok_or(NoStart::NoClimb)?;
    if let Some(broken) = below.broken {
        let how = match broken {
            Broken::TooSoon => {
                "Its samples pass that too soon, so its start is a disturbance, such as a surge of \
                 pressure in the bay, and can't place the pad"
            }
            Broken::Clock => {
                "Its first samples aren't 0.05 s apart, as an RRC3 writes them, so some are missing \
                 or the clock is wrong, and they can't place the pad"
            }
        };
        return Err(NoStart::Withheld {
            reason: Reason::DisturbedPad,
            detail: format!(
                "the file starts in the climb, {} samples up to the one that passed the altimeter's \
                 arming altitude, {:.0} m at most. {how}",
                rrc3::SAMPLES_TO_ARMING,
                rrc3::ARMING_ALTITUDE_M
            ),
        });
    }
    Ok(Settled {
        start: Start {
            short_pad: true,
            ..start
        },
        pad: Pad {
            height_m: 0.0 - below.likely_m,
            error_m: below.error_m(),
            gap_m: 0.0,
        },
        later: None,
        first_rows: 0,
        rest_above_m: 0.0,
        leaves_above_m: 0.0,
        past_the_zero: false,
    })
}

/// Whether the level a log rests at `without` its `first` samples may be a sensor's that stuck as the rocket climbed, not
/// the pad's. Two things show it:
///
/// - The first samples climb to it: the lowest, more than `rise` under it, comes first, none falls by more than the
///   heights' noise or passes the level by more than half the rise, and none climbs faster than
///   [`FASTEST_CLIMB_M_S`], as the step up from a bad sample can.
/// - The track reaches its top no later after the level begins than a rocket that climbs there could. With `H` from the
///   level to the top and `v` its mean speed from the first sample to the first on the level, it takes no more than `H/v`
///   while its motor burns, as that only makes it faster, and `√(2H/g)` for the coast, as drag only shortens it. A second
///   more is allowed for the noise in `v`. A level that lasts longer is the pad's. Where the track goes no higher
///   above the level than twice its noise and steps, the sensor may have let go after the top, so the time says nothing.
fn sticks_in_a_climb(
    first: &[f64],
    heights: &[f64],
    without: &Start,
    time: &[f64],
    rise: f64,
) -> bool {
    let finite = || heights.iter().zip(time).filter(|(h, _)| h.is_finite());
    let climbs = finite()
        .zip(finite().skip(1))
        .take(first.len().saturating_sub(1))
        .all(|((h1, t1), (h2, t2))| {
            (-NOISE_M..=FASTEST_CLIMB_M_S * (t2 - t1)).contains(&(h2 - h1))
        });
    let level_m = without.level_m;
    let on_level = finite().find(|(h, _)| **h >= level_m - 0.5 * rise);
    let (Some((first_m, first_s)), Some((begins_m, begins_s))) = (finite().next(), on_level) else {
        return false;
    };
    let speed_m_s = (begins_m - first_m) / (begins_s - first_s);
    let no_longer =
        time[without.apogee_index] - begins_s <= longest_climb_s(without, speed_m_s, rise);
    climbs
        && *first_m < level_m - rise
        && first.iter().all(|h| *h <= level_m + 0.5 * rise)
        && no_longer
}

/// Whether one of the log's `first` samples may be good, and the level the log rests at `without` them one a sensor stuck at
/// as the rocket climbed on from there, the others being bad. [`sticks_in_a_climb`] needs all three to climb to it, so one bad
/// one would hide that. The level is taken to begin at the first sample after the three, the latest it may, which leaves it
/// the longest climb.
///
/// Where two of the three stand on the level, or one does and a later one stands below it, they are taken for the pad's and the
/// lower ones for bad. For a stuck sensor's, a bad one would have to stand by chance at the height it sticks at later.
fn climbs_from_one(first: &[f64], without: &Start, time: &[f64], rise: f64) -> bool {
    let level_m = without.level_m;
    let on_level = |h: &f64| (h - level_m).abs() <= 0.5 * rise;
    let begins_s = time[without.head];
    let lasts_s = time[without.apogee_index] - begins_s;
    let on_it = first.iter().position(on_level);
    on_it.is_none_or(|k| k + 1 == first.len())
        && first.iter().zip(time).any(|(h, t)| {
            *h < level_m - rise
                && lasts_s <= longest_climb_s(without, (level_m - h) / (begins_s - t), rise)
        })
}

/// The longest a rocket that reached the level a log rests at `without` its first samples at a mean `speed_m_s` takes from
/// there to the log's top, s ([`sticks_in_a_climb`]). Infinite where the top stands no higher above the level than twice its
/// noise and steps, as the sensor may then have let go after the rocket's own top.
fn longest_climb_s(without: &Start, speed_m_s: f64, rise: f64) -> f64 {
    let above_m = without.filtered[without.apogee_index] - without.level_m;
    if above_m <= rise + 2.0 * (NOISE_M - LIFTOFF_ALLOWANCE_M) {
        return f64::INFINITY;
    }
    above_m / speed_m_s + (2.0 * above_m / STANDARD_GRAVITY_MPS2).sqrt() + 1.0
}

/// Whether the track rests at `level_m` from its sample `from` on, before its top.
fn rests_from(start: &Start, time: &[f64], from: usize, level_m: f64, rise: f64) -> bool {
    let top = start.apogee_index;
    from < top
        && stays_as_a_pad(
            &start.filtered[from..],
            &time[from..],
            top - from,
            level_m,
            rise,
        )
}

/// How far above a start's pad the levels of the log's `first` samples stand that the track, seen `without` them,
/// rests at again once it has left that pad, m.
fn rests_again(
    first: &[f64],
    without: &Start,
    time: &[f64],
    start: &Start,
    pad: &Pad,
    rise: f64,
) -> Vec<f64> {
    first
        .iter()
        .filter(|h| rests_from(without, time, start.on_pad, **h, rise))
        .map(|h| h - pad.height_m)
        .collect()
}

/// How far above the pad the highest of the levels `above` it stands that the rocket may have left from, m, or 0. One or two
/// bad samples may stand at a height where the sensor then stuck in the climb, so that the track rests there again shows
/// nothing by itself. The log's zero must stand within half the `rise` of the level, as a pad's noise does, and the track, seen
/// `without` its first samples, get there faster than a rocket ([`climbs_to`]).
fn highest_pad_m(
    above: &[f64],
    track: &Track,
    without: &Start,
    time: &[f64],
    pad: &Pad,
    rise: f64,
) -> f64 {
    above
        .iter()
        .copied()
        .filter(|m| {
            let level_m = pad.height_m + m;
            track.zeroed && level_m.abs() <= 0.5 * rise && !climbs_to(without, time, level_m, rise)
        })
        .fold(0.0, f64::max)
}

/// Whether a rocket may have climbed from a start's pad to a higher level at `level_m`, each time the track gets there before its
/// top: it takes no less time than one that leaves at [`FASTEST_BOOST_M_S2`] does, from half the `rise` up at the last sample
/// on the pad. A pad's level that comes back after a dip jumps there sooner, between two samples.
fn climbs_to(start: &Start, time: &[f64], level_m: f64, rise: f64) -> bool {
    let (on_pad_m, there_m) = (start.level_m + 0.5 * rise, level_m - rise);
    let (mut left_s, mut below) = (f64::NEG_INFINITY, true);
    for (h, t) in start.filtered[..start.apogee_index].iter().zip(time) {
        if *h <= on_pad_m {
            left_s = *t;
        }
        if below && *h >= there_m {
            let over_s = t - left_s;
            let fastest_m =
                over_s * ((FASTEST_BOOST_M_S2 * rise).sqrt() + 0.5 * FASTEST_BOOST_M_S2 * over_s);
            if h - on_pad_m <= fastest_m {
                return true;
            }
        }
        if h.is_finite() {
            below = *h < there_m;
        }
    }
    false
}

impl Settled {
    /// The start and its pad, and what the levels `above` the pad that may be the pad instead add, as those the track
    /// rests at again ([`rests_again`]). So past the rise the farthest is the pad's gap, unless that
    /// is wider already, and the rocket may leave from the highest. [`Settled::leaves_above_m`] is given beside them.
    fn new(
        start: Start,
        pad: Pad,
        later: Option<Start>,
        first_rows: usize,
        (above, leaves_above_m): (&[f64], f64),
        rise: f64,
    ) -> Self {
        let gap_m = above
            .iter()
            .map(|m| m.abs())
            .filter(|m| *m > rise)
            .fold(pad.gap_m, f64::max);
        Self {
            start,
            pad: Pad { gap_m, ..pad },
            later,
            first_rows,
            rest_above_m: above.iter().copied().fold(0.0, f64::max),
            leaves_above_m,
            past_the_zero: false,
        }
    }
}

/// How many of a log's first samples are looked at for being bad.
const FIRST_SAMPLES: usize = 3;

/// The fastest a rocket is taken to climb where its log starts, m/s: Mach 3.5, the fastest HPR Sim is checked to, at
/// 20 °C.
const FASTEST_CLIMB_M_S: f64 = 1_200.0;

/// The log's heights with its bad first samples taken out, or `None` if it starts well (#1076).
///
/// One of the first three is bad if it stands more than `rise` and three times the barometer's
/// noise above the second lowest of the samples after them. A raw sample carries the noise the
/// filtered track doesn't, and the second lowest leaves out a low sample among them, the second of
/// two bad ones. Those samples span the median's window, and at least five, so that the slowest
/// logs' short window sees past two bad samples. A sample low on the start is left, and so is one
/// the climb reaches among those samples: a logger that writes its zero and then the climb from
/// some meters up looks the same. [`settle_start`] answers for both (#1103).
///
/// All three standing apart is a fall of the track's own, a pressure pulse on the pad at ignition
/// by its look (#1101), and Juno III's dip of 8.5 m stays under the margin. A level the filtered
/// track returns to and stays at is the pad, and the low stretch after the first samples is the
/// disturbance: from rest at [`LIFTOFF_ACCELERATION_M_S2`] a rocket leaves that band sooner than
/// the stay asked for. Crossing it slower still, in `T` seconds with no thrust in the band's upper
/// part, it is within `b + (2 b / T)² / (2 g)` of its top, `b` the band's half width: its speed at
/// the band's upper edge is at most its mean through the band, and it slows at `g` or more. So a
/// level that near the top is no pad.
fn without_bad_start(heights: &[f64], time: &[f64], half: usize, rise: f64) -> Option<Vec<f64>> {
    let span = (2 * half + 1).max(5);
    let mut after: Vec<f64> = heights
        .get(FIRST_SAMPLES..FIRST_SAMPLES + span)?
        .iter()
        .copied()
        .filter(|h| h.is_finite())
        .collect();
    if after.len() < 3 {
        return None;
    }
    after.sort_by(f64::total_cmp);
    let above = after[1] + rise + 3.0 * NOISE_M;
    let bad: Vec<usize> = (0..FIRST_SAMPLES).filter(|k| heights[*k] > above).collect();
    let first = *bad.first()?;
    if bad.len() == FIRST_SAMPLES {
        return None;
    }
    let mut kept = heights.to_vec();
    for &k in &bad {
        kept[k] = f64::NAN;
    }
    let filtered = running_median(&kept, half);
    let top = arg_max(&filtered)?;
    (!stays_as_a_pad(&filtered, time, top, heights[first], rise)).then_some(kept)
}

/// Whether the filtered track stays within `rise` of `level_m`, before its top, as a pad does and
/// a flight doesn't: for as long as a rocket at [`LIFTOFF_ACCELERATION_M_S2`] from rest takes to
/// leave that band, and further below the top than a coast through it reaches
/// ([`without_bad_start`]).
fn stays_as_a_pad(filtered: &[f64], time: &[f64], top: usize, level_m: f64, rise: f64) -> bool {
    let mut stay_from = None;
    let mut longest_s: f64 = 0.0;
    for (h, t) in filtered[..top].iter().zip(time) {
        if (h - level_m).abs() <= rise {
            let from = *stay_from.get_or_insert(*t);
            longest_s = longest_s.max(t - from);
        } else {
            stay_from = None;
        }
    }
    let leaving_s = (4.0 * rise / LIFTOFF_ACCELERATION_M_S2).sqrt();
    longest_s > 0.0 && longest_s >= leaving_s && {
        let crossing_m_s = 2.0 * rise / longest_s;
        filtered[top] > level_m + rise + crossing_m_s * crossing_m_s / (2.0 * STANDARD_GRAVITY_MPS2)
    }
}

/// The first sample from `from` on whose height is under `mark` and from which the heights stay
/// under `ceiling` for `span_s`, the span ending by the last sample that holds a height; `heights`
/// and `time` are as long as each other or `time` longer, `time` increasing. A row with no height
/// says nothing, as a lost sample does.
///
/// `high` is the first sample from the candidate on that isn't under the ceiling; it only moves
/// forward, so the scan is linear in the samples, but for a binary search's logarithm at each
/// candidate, where checking each candidate's span sample by sample costs a burst's square
/// (#1250).
fn first_settled(
    heights: &[f64],
    time: &[f64],
    from: usize,
    (mark, ceiling): (f64, f64),
    span_s: f64,
) -> Option<usize> {
    let n = heights.len();
    let end = time[heights.iter().rposition(|h| h.is_finite())?];
    let mut high = from;
    (from..n).find(|&index| {
        high = high.max(index);
        if !(heights[index] < mark && time[index] + span_s <= end) {
            return false;
        }
        while high < n && (heights[high].is_nan() || heights[high] < ceiling) {
            high += 1;
        }
        let span_end = index + time[index..n].partition_point(|t| *t <= time[index] + span_s);
        high >= span_end
    })
}

/// Apogee, as landing and the canopies need it.
struct Apex {
    index: usize,
    time_s: f64,
    height_bound_m: f64,
    time_bound_s: f64,
    /// Where the gaps beside the top, taken together, start and end, s: the apogee may lie
    /// anywhere from the first to the second. Both are its time where there is none.
    within_s: (f64, f64),
    /// Those gaps, each lost samples or a sensor's stay.
    beside: Vec<Gap>,
    /// Where the track's top is past the end of its coast ([`past_its_coast`]), how far above it, m, and how far from it
    /// in time either way, s: 0 where it isn't.
    over_m: f64,
    off_s: f64,
    /// How much higher than the track's top it may lie in them, m.
    gap_m: f64,
    /// Where the log slows before its top, how much higher the median may have left it, m, and how much earlier or
    /// later, s.
    lost: (f64, f64),
}

/// A landing the canopies' legs can be read back from.
struct Landed {
    /// The sample the legs are timed to: its own, or where the rocket came down in a gap, a short one,
    /// the last height before that. To the first after it they would take in time on the ground.
    before: usize,
    /// The last one the track surely still falls at.
    falling_to: usize,
    /// The time of the gaps from apogee to it that the log's clock isn't borne out over, s, but for one
    /// that ends at it, which is in its bound.
    jump_s: f64,
    /// What the mean rate's corrected interval is made of ([`Readings::fast_descent`]).
    rate_parts: Option<(f64, f64, f64)>,
    /// What its interval is made of.
    beside: Beside,
}

/// Landing and the descent, or why they are withheld, in a log that samples every `interval_s`; and
/// the landing itself, where one is found, for what is read back from it.
fn landing(
    track: &Track,
    filtered: &[f64],
    pad: f64,
    apex: &Apex,
    (allowance, pad_error_m): (f64, f64),
    gaps: &[Gap],
    (half, interval_s): (usize, f64),
) -> (Option<Landed>, Reading<Landing>) {
    let time = &track.time_s;
    let last = filtered
        .iter()
        .rposition(|h| h.is_finite())
        .unwrap_or(filtered.len() - 1);
    let end = time[last];
    // Debrief's marks, raised to the pad's own reach and step where those are more, as the
    // liftoff's is, so a coarse or noisy track flickering on the ground doesn't hold landing off.
    let level = LANDING_HEIGHT_M.max(allowance);
    let ceiling = level + (LANDED_CEILING_M - LANDING_HEIGHT_M) + track.step_m;
    let landed = first_settled(
        filtered,
        time,
        apex.index + 1,
        (pad + level, pad + ceiling),
        LANDED_FOR_S,
    );
    let Some(index) = landed else {
        return (
            None,
            Reading::withheld(
                Reason::EndsBeforeLanding,
                format!(
                    "the log ends at {end:.2} s, {:.1} m above the pad. It ends before the \
                     altitude comes within {level:.1} m of the pad and stays under {ceiling:.1} m \
                     for {LANDED_FOR_S} s",
                    filtered[last] - pad
                ),
            ),
        );
    };
    let descent_time_s = time[index] - apex.time_s;
    let drop = filtered[apex.index] - filtered[index];
    // The quickest any fall from rest at apogee can lose that height: in vacuum. Both heights
    // are stepped, so the drop can read up to one step long; and the apogee's time, the middle
    // of its flat run, can sit about half a sample from the true one, so a sample is allowed. A
    // test passes a vacuum fall in feet at 10 to 100 samples a second, wherever its apogee falls
    // within a foot and its liftoff between samples, and fails without either.
    let quickest = (2.0 * (drop - track.step_m).max(0.0) / STANDARD_GRAVITY_MPS2).sqrt();
    if descent_time_s + local_interval(time, index) < quickest {
        return (
            None,
            Reading::withheld(
                Reason::FasterThanFreeFall,
                format!(
                    "the altitude reaches the pad {descent_time_s:.2} s after apogee, sooner than \
                     a fall from rest in vacuum could ({quickest:.2} s). The trace isn't a height \
                     there"
                ),
            ),
        );
    }
    // The rocket came down somewhere in a gap that ends at the landing's sample, or within the median's
    // window before it where the median reaches across the gap.
    let down_in = gaps.iter().find(|gap| {
        let window = if gap.is_long() { 0 } else { half };
        gap.before < index && index <= gap.after + window
    });
    if let Some(gap) = down_in.filter(|gap| gap.is_long()) {
        return (
            None,
            Reading::withheld(
                Reason::TrackGap,
                format!(
                    "{}, and the rocket came down in that gap, from {:.1} m above the pad",
                    gap.words(),
                    filtered[gap.before] - pad
                ),
            ),
        );
    }
    // The descent's rate near the ground, which sets how early the landing mark and the logger's
    // height on the pad put it: over the last [`LAST_FALL_S`] before landing, or back to where the track was
    // four times its step and noise higher if that is longer, and taken a step and the noise at
    // either end slow, as a stepped, noisy drop can read that much long.
    let margin_m = track.step_m + 2.0 * NOISE_M;
    let back = time
        .partition_point(|t| *t < time[index] - LAST_FALL_S)
        .min(
            (apex.index..index)
                .rev()
                .find(|&back| filtered[back] - filtered[index] >= 4.0 * margin_m)
                .unwrap_or(apex.index),
        )
        .max(apex.index);
    let rate = (filtered[back] - filtered[index] - margin_m) / (time[index] - time[back]);
    if rate.is_nan() || rate <= 0.0 {
        return (
            None,
            Reading::withheld(
                Reason::NoClimb,
                format!(
                    "the track falls {drop:.1} m from apogee to landing, too little past its step \
                     and noise ({margin_m:.1} m) to time the descent"
                ),
            ),
        );
    }
    let mean_rate = drop / descent_time_s;
    let early_m = level
        + NOISE_M
        + pad_error_m
        + PAD_ABOVE_GROUND_M
        + track.step_m
        + DRIFT_M_PER_S * (time[index] - time[0]);
    // What the pad's error alone adds.
    let pad_s = pad_error_m / rate;
    let before_s = down_in.map_or(0.0, |gap| time[index] - gap.from_s);
    let beside_s = 2.0 * local_interval(time, index).max(before_s);
    let bound_s = early_m / rate + beside_s;
    // A short gap in that time after it counts whole: the clock may have jumped by it.
    let bound_s = bound_s + gaps::met_s(gaps, time[index], bound_s);
    // The track was last above the landing's ceiling here, so the rocket came down after it, on
    // ground as high as the ceiling or lower. At the rate it fell at up to here, the rest takes no
    // longer than the bound. A track that takes longer had stopped falling: it rests on ground
    // above the pad's allowance, and dips under it later by noise or by the day's drift.
    let above = (apex.index..index)
        .rev()
        .find(|&k| filtered[k] >= pad + ceiling)
        .unwrap_or(apex.index);
    // The rate it fell at up to there, or `None` that soon after the top. It is nil where the track
    // rests, above the ceiling or by it. It is taken over the last [`LAST_FALL_S`], or as long as a
    // fall at [`SLOWEST_FALL_M_S`] takes to pass the margin, if that is longer.
    let over_s = LAST_FALL_S.max(margin_m / SLOWEST_FALL_M_S);
    let falling = time
        .partition_point(|t| *t <= time[above] - over_s)
        .checked_sub(1)
        .filter(|&back| back >= apex.index)
        .map(|back| (filtered[back] - filtered[above] - margin_m) / (time[above] - time[back]))
        .map(|rate| rate.max(0.0));
    let most_s = falling.map_or(bound_s, |rate| {
        if rate > 0.0 {
            bound_s.min(early_m / rate + beside_s)
        } else {
            0.0
        }
    });
    // A long gap after that sample, up to the bound past the landing, may hold it: lost samples hide
    // it, and a clock that jumped there leaves the truth on the gap's far side.
    let hiding = gaps
        .iter()
        .find(|gap| gap.is_long() && gap.after > above && gap.from_s < time[index] + bound_s);
    if let Some(gap) = hiding {
        return (
            None,
            Reading::withheld(
                Reason::TrackGap,
                format!(
                    "{}, by where the track comes back to the pad, at {:.2} s. The rocket may have \
                     come down in that gap",
                    gap.words(),
                    time[index]
                ),
            ),
        );
    }
    let near_ground_s = time[index] - time[above];
    if near_ground_s > most_s {
        return (
            None,
            Reading::withheld(
                Reason::DownAboveThePad,
                format!(
                    "the track comes within {level:.1} m of the pad at {:.2} s, {near_ground_s:.1} s \
                     after it was last {ceiling:.1} m above it. {}. So the rocket had come down by \
                     then, on ground above the pad or under a barometer that has drifted, and when \
                     can't be told",
                    time[index],
                    if most_s > 0.0 {
                        format!(
                            "At the rate it fell at before, that takes no more than {most_s:.1} s"
                        )
                    } else {
                        "It had stopped falling before that".to_owned()
                    }
                ),
            ),
        );
    }
    // On ground a little above the pad the track may rest a while, inside the bound, before it comes
    // to the mark. Over that time the main would read slow, and the drogue as the main. So the last
    // sample it surely fell at goes out too, for the canopies' legs.
    let falls_m = filtered[above] - filtered[index] + track.step_m;
    let falling_to = match falling {
        Some(rate) if near_ground_s > falls_m / rate + beside_s => above,
        _ => index,
    };
    // A clock that jumped in the descent makes it read long and slow: by up to the time of its
    // gaps the speeds either side of them don't bear out.
    let clock = Clock::between(
        time,
        (&track.height_m, filtered),
        gaps,
        (apex.index, index),
        (index, apex.within_s),
        interval_s,
    );
    let jump_s = clock.unexplained_s();
    let fitted = Fitted {
        own_bound_s: early_m / rate - pad_s
            + 2.0 * gaps::interval_beside(time, gaps, index, interval_s),
        pad_s,
        reach_s: None,
    };
    let opening = gaps::opening(gaps, index, half);
    let (beside, within_s) = Beside::interval(
        interval::LANDING_SHARES,
        time[index],
        &fitted,
        (gaps, opening),
    );
    let faster = drop / (descent_time_s - jump_s) - mean_rate;
    // A top before its coast's end leaves the descent less time: the rate over the rest, not a share of it all.
    let off_rate_m_s = mean_rate * apex.off_s / (descent_time_s - apex.off_s).max(interval_s);
    let rate_bound =
        (apex.height_bound_m + early_m + mean_rate * (apex.time_bound_s - apex.off_s + bound_s))
            / descent_time_s
            + off_rate_m_s;
    // What the pad's error alone adds: in the apogee's height, in the landing's and in its time. And what a top past the
    // end of its coast does, in the apogee's height and its time.
    let pad_rate_m_s = (2.0 * pad_error_m + mean_rate * pad_s) / descent_time_s;
    let whole_m_s = pad_rate_m_s + apex.over_m / descent_time_s + off_rate_m_s;
    // How much faster it could have been in all: from the highest top the log could hide, in the least time left. A gap
    // by the top that is one of `gaps` is in `jump_s` whole already. The rest of the time the top may lie later by, as in a
    // hole that is none of them, isn't. With nothing hidden this is `faster`.
    let latest_s = apex.within_s.1.max(apex.time_s + apex.lost.1);
    let counted_s: f64 = gaps
        .iter()
        .map(|gap| (gap.to_s.min(latest_s) - gap.from_s.max(apex.time_s)).max(0.0))
        .sum();
    let late_s = (latest_s - apex.time_s - counted_s).max(0.0);
    let least_s = (descent_time_s - jump_s - late_s).max(interval_s);
    let fastest = (drop + apex.gap_m + apex.lost.0) / least_s - mean_rate;
    let landed = Some(Landed {
        before: down_in.map_or(index, |gap| gap.before),
        falling_to,
        jump_s,
        rate_parts: (fastest > faster).then_some((
            rate_bound - whole_m_s,
            whole_m_s,
            whole_m_s + fastest,
        )),
        beside,
    });
    if jump_s > bound_s + apex.time_bound_s || jump_s >= descent_time_s {
        return (
            landed,
            Reading::withheld(
                Reason::TrackGap,
                format!(
                    "the log holds no height for part of the {descent_time_s:.2} s from apogee to \
                     landing, and the speeds either side of the gaps don't bear out {jump_s:.2} s \
                     of it. The log's clock may have jumped, so neither the landing's time nor the \
                     descent's rate from apogee can be told"
                ),
            ),
        );
    }
    let landing = Reading::Read(Landing {
        time_s: time[index],
        bound_s,
        interval_s: within_s,
        descent_time_s,
        mean_descent_rate_m_s: mean_rate,
        mean_descent_rate_bound_m_s: rate_bound + faster,
        mean_descent_rate_interval_m_s: interval::DESCENT_RATE_SHARES
            .interval(mean_rate, rate_bound - whole_m_s)
            .map(|stated| stated.widened(whole_m_s))
            .map(|stated| Interval {
                high: stated.high + faster,
                ..stated
            }),
        source: track.source,
        provenance: Provenance::Measured,
        method: Method::BackOnThePad,
    });
    (landed, landing)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::log::Stated;

    const DT: f64 = 0.05;

    /// A log sampled every 0.05 s to `end_s`, its height from `flight`.
    fn log(end_s: f64, flight: impl Fn(f64) -> f64) -> FlightLog {
        log_every(DT, end_s, flight)
    }

    /// A log sampled every `dt` s to `end_s`, its height from `flight`.
    fn log_every(dt: f64, end_s: f64, flight: impl Fn(f64) -> f64) -> FlightLog {
        let times: Vec<f64> = (0..)
            .map(|i| f64::from(i) * dt)
            .take_while(|t| *t <= end_s + 1e-9)
            .collect();
        let altitude_m: Vec<f64> = times.iter().map(|t| flight(*t)).collect();
        FlightLog {
            format: LogFormat::PerfectFlitePf2,
            logger: "PerfectFlite Pnut".to_owned(),
            serial_number: None,
            firmware: None,
            flight_number: None,
            stated: Stated::default(),
            time_s: times,
            altitude_m,
            vertical_speed_m_s: None,
            temperature_k: None,
            battery_v: None,
            channels: Vec::new(),
            events: Vec::new(),
            notes: Vec::new(),
        }
    }

    /// The same log with its track moved to a channel of `quantity`, the record's own emptied,
    /// each height turned by `value`.
    fn as_channel(log: &FlightLog, quantity: Quantity, value: impl Fn(f64) -> f64) -> FlightLog {
        let mut moved = log.clone();
        moved.format = LogFormat::GenericTable;
        moved.channels = vec![Channel::new(
            "track",
            quantity,
            log.time_s.clone(),
            log.altitude_m.iter().map(|h| value(*h)).collect(),
        )];
        moved.time_s.clear();
        moved.altitude_m.clear();
        moved
    }

    /// A climb at 4 g from 1 s to 2 s (19.6 m, 39.2 m/s), a vacuum coast to apogee at 6 s
    /// (98.1 m, `10 g` in meters), then down at `descent` m/s to the pad.
    fn flight(descent: f64) -> impl Fn(f64) -> f64 {
        let g = STANDARD_GRAVITY_MPS2;
        move |t| {
            if t <= 1.0 {
                0.0
            } else if t < 2.0 {
                2.0 * g * (t - 1.0).powi(2)
            } else if t < 6.0 {
                let c = t - 2.0;
                2.0 * g + 4.0 * g * c - 0.5 * g * c * c
            } else {
                let h = 10.0 * g - descent * (t - 6.0);
                h.max(0.0)
            }
        }
    }

    /// One or two bad samples among the first three; three apart is a fall of the track's own; a
    /// level held again is the pad (#1076).
    #[test]
    fn bad_first_samples_are_told_from_a_fall_on_the_pad() {
        let rise = 5.0;
        let out = |heights: &[f64], half: usize| -> Vec<usize> {
            let time: Vec<f64> = (0..heights.len()).map(|k| 0.05 * k as f64).collect();
            without_bad_start(heights, &time, half, rise).map_or(Vec::new(), |kept| {
                (0..kept.len()).filter(|k| kept[*k].is_nan()).collect()
            })
        };
        let climbing =
            |from: f64| -> Vec<f64> { (0..40).map(|k| from + 9.0 * f64::from(k)).collect() };
        let pad_then_climb = || -> Vec<f64> {
            let mut heights = vec![0.0; 20];
            heights.extend(climbing(0.0));
            heights
        };
        // A clean climb, and noise on a flat pad.
        assert_eq!(out(&climbing(0.0), 3), [0_usize; 0]);
        let noise: Vec<f64> = (0..40)
            .map(|k| f64::from(k % 3))
            .chain(climbing(0.0))
            .collect();
        assert_eq!(out(&noise, 3), [0_usize; 0]);
        // Bad samples first, one or two of the three, high on a climb or on a pad, at both ends of
        // the median's reach.
        for half in [1, 3] {
            for bad in [&[0_usize][..], &[1], &[2], &[0, 1], &[0, 2], &[1, 2]] {
                let mut high = climbing(0.0);
                let mut up = pad_then_climb();
                for &k in bad {
                    high[k] += 1_000.0;
                    up[k] += 1_000.0;
                }
                assert_eq!(out(&high, half), bad, "high {half}");
                assert_eq!(out(&up, half), bad, "up {half}");
            }
            // Low on a pad: a logger's zero before the climb looks the same, and they stay.
            for bad in [&[0_usize][..], &[1], &[2], &[0, 1], &[0, 2], &[1, 2]] {
                let mut low = pad_then_climb();
                for &k in bad {
                    low[k] -= 1_000.0;
                }
                assert_eq!(out(&low, half), [0_usize; 0], "low {half}");
            }
        }
        // Three: the track's own.
        let mut heights = climbing(0.0);
        for sample in &mut heights[..3] {
            *sample += 1_000.0;
        }
        assert_eq!(out(&heights, 3), [0_usize; 0]);
        // Juno III's first rows, then the climb, with no bad sample among them; a far larger fall.
        for first in [
            &[0.0, 0.0, 0.0, -0.9, -2.8, -7.6, -8.5, -8.5, -7.6, -2.8, 0.0][..],
            &[
                0.0, 0.0, 0.0, -28.0, -30.0, -44.0, -92.0, -193.0, -348.0, -500.0, -900.0,
            ],
        ] {
            let mut heights = first.to_vec();
            heights.extend(climbing(2.0));
            assert_eq!(out(&heights, 3), [0_usize; 0], "{first:?}");
        }
        // Good samples, a low stretch, and the pad held again: nothing taken out, though two of
        // them stand above it.
        let mut held: Vec<f64> = vec![0.0, 0.0];
        held.extend(vec![-1_000.0; 8]);
        held.extend(vec![0.0; 40]);
        held.extend(climbing(0.0));
        assert_eq!(out(&held, 3), [0_usize; 0]);
        // At the margin exactly nothing stands apart. Too short a log to tell.
        let mut at_rise = pad_then_climb();
        at_rise[0] = rise + 3.0 * NOISE_M;
        assert_eq!(out(&at_rise, 3), [0_usize; 0]);
        assert_eq!(out(&[1_000.0, 0.0, 1.0], 3), [0_usize; 0]);
        // A bad level the track reaches only near its top is no pad: the arc lingers there.
        let arc: Vec<f64> = (0..200)
            .map(|k| 500.0 - 0.5 * STANDARD_GRAVITY_MPS2 * (0.05 * (f64::from(k) - 100.0)).powi(2))
            .collect();
        let mut near_top = arc.clone();
        near_top[0] = 498.0;
        near_top[1] = 498.0;
        assert_eq!(out(&near_top, 3), [0, 1]);
        // Nothing after the first samples to judge them by: good ones stay.
        assert_eq!(out(&[f64::NAN; 40], 3), [0_usize; 0]);
        let mut dropout = vec![f64::NAN; 40];
        dropout[0] = 5.0;
        dropout[1] = 6.0;
        assert_eq!(out(&dropout, 3), [0_usize; 0]);
        // One high sample and one low among those after: the low one isn't what the high is judged by.
        // Too few samples after them to judge them by.
        let mut few = vec![f64::NAN; 40];
        few[0] = 300.0;
        few[1] = 300.0;
        few[3] = 0.0;
        assert_eq!(out(&few, 3), [0_usize; 0]);
        few[4] = 0.0;
        assert_eq!(out(&few, 3), [0_usize; 0]);
        // A boost at the least the readings take stays at a level longer than the median's span,
        // and leaves it sooner than a pad.
        let mut slow_boost: Vec<f64> = (0..200)
            .map(|k| 0.5 * LIFTOFF_ACCELERATION_M_S2 * (0.05 * f64::from(k)).powi(2))
            .collect();
        slow_boost[0] = 20.0;
        slow_boost[1] = 20.0;
        assert_eq!(out(&slow_boost, 3), [0, 1]);
        let mut mixed = pad_then_climb();
        mixed[0] += 300.0;
        mixed[3] -= 1_000.0;
        assert_eq!(out(&mixed, 3), [0]);
        // A low sample just after the three doesn't make good ones bad, at either end of the
        // median's reach, nor one low among the three and one after.
        for half in [1, 3] {
            let mut third = pad_then_climb();
            third[3] -= 100.0;
            assert_eq!(out(&third, half), [0_usize; 0]);
            third[2] -= 100.0;
            assert_eq!(out(&third, half), [0_usize; 0]);
        }
    }

    /// A log cut on the climb holds neither the rocket's top height nor, for all it knows, its top
    /// speed: both are floors with no interval (#1089). The whole flight's top speed states one.
    #[test]
    fn a_log_cut_on_the_climb_states_its_top_speed_as_a_floor() {
        let whole = log(30.0, flight(10.0));
        let read_whole = read(&whole);
        let top = read_whole.max_speed.value().unwrap();
        assert!(!top.is_floor, "{top:?}");
        assert!(top.interval_m_s.is_some(), "{top:?}");
        let apogee_s = read_whole.apogee.value().unwrap().time_s;
        let mut cut = whole.clone();
        // Halfway to apogee: the track's top is at the log's end.
        let keep = cut.time_s.iter().position(|t| *t > apogee_s / 2.0).unwrap();
        cut.time_s.truncate(keep);
        cut.altitude_m.truncate(keep);
        let read_cut = read(&cut);
        assert!(read_cut.apogee.value().unwrap().is_floor);
        let top = read_cut.max_speed.value().unwrap();
        assert!(top.is_floor, "{top:?}");
        assert_eq!(top.interval_m_s, None, "{top:?}");
    }

    /// Each reading of the height track states the 90% interval its own shares make of its own
    /// value and bound, less what no synthetic pad calls for ([`Liftoff::unfitted_s`]), no other's
    /// ([ADR-308](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0308-m7-2e-in-four-the-intervals-by-reading-then-the-surfaces.md)).
    #[test]
    fn each_reading_states_the_interval_its_own_shares_make() {
        use interval::*;
        let readings = read(&log(30.0, flight(10.0)));
        let liftoff = readings.liftoff.value().unwrap();
        let apogee = readings.apogee.value().unwrap();
        let speed = readings.max_speed.value().unwrap();
        let landing = readings.landing.value().unwrap();
        let flight_time = readings.flight_time.value().unwrap();
        let stated = [
            (
                liftoff.interval_s,
                LIFTOFF_SHARES,
                liftoff.time_s,
                liftoff.bound_s - liftoff.unfitted_s,
            ),
            (
                apogee.height_interval_m,
                APOGEE_HEIGHT_SHARES,
                apogee.height_m,
                apogee.bound_m,
            ),
            (
                apogee.time_interval_s,
                APOGEE_TIME_SHARES,
                apogee.time_s,
                apogee.time_bound_s,
            ),
            (
                speed.interval_m_s,
                TOP_SPEED_SHARES,
                speed.speed_m_s,
                speed.bound_m_s,
            ),
            (
                landing.interval_s,
                LANDING_SHARES,
                landing.time_s,
                landing.bound_s,
            ),
            (
                flight_time.interval_s,
                FLIGHT_TIME_SHARES,
                flight_time.time_s,
                flight_time.bound_s - flight_time.unfitted_s,
            ),
            (
                landing.mean_descent_rate_interval_m_s,
                DESCENT_RATE_SHARES,
                landing.mean_descent_rate_m_s,
                landing.mean_descent_rate_bound_m_s,
            ),
        ];
        for (k, (interval, shares, value, bound)) in stated.into_iter().enumerate() {
            let interval = interval.unwrap();
            assert_eq!(Some(interval), shares.interval(value, bound), "reading {k}");
            assert_eq!(interval.low, value - shares.high * bound, "reading {k}");
            assert_eq!(interval.high, value - shares.low * bound, "reading {k}");
        }
        // No two readings share their shares, so a reading wired to another's would fail above.
        let all = [
            LIFTOFF_SHARES,
            APOGEE_HEIGHT_SHARES,
            APOGEE_TIME_SHARES,
            TOP_SPEED_SHARES,
            LANDING_SHARES,
            FLIGHT_TIME_SHARES,
            DESCENT_RATE_SHARES,
        ];
        for (i, a) in all.iter().enumerate() {
            for b in &all[i + 1..] {
                assert_ne!(a, b);
            }
        }
        // Liftoff is read late and the flight time short, so their intervals lie wholly before
        // and wholly after the reading.
        assert!(liftoff.interval_s.unwrap().high < liftoff.time_s);
        assert!(flight_time.interval_s.unwrap().low > flight_time.time_s);
    }

    /// The test flight reads: liftoff by the allowance's climb after 1 s, apogee at 6 s, the top
    /// speed at 2 s, landing below 2 m, each within its bound.
    #[test]
    fn a_plain_flight_reads() {
        let readings = read(&log(30.0, flight(10.0)));
        assert_eq!(readings.source, Some(Source::Barometer));
        let liftoff = readings.liftoff.value().unwrap();
        // 2 m above the pad at 1 + √(1/g) = 1.32 s: the last sample at or below it.
        assert!((liftoff.time_s - 1.3).abs() < 1e-9, "{}", liftoff.time_s);
        assert!(liftoff.time_s - 1.0 <= liftoff.bound_s);
        let apogee = readings.apogee.value().unwrap();
        let g = STANDARD_GRAVITY_MPS2;
        assert!((apogee.time_s - 6.0).abs() <= apogee.time_bound_s);
        assert!((apogee.height_m - 10.0 * g).abs() <= apogee.bound_m);
        // The peak is a corner, the descent starting at once: the median takes 0.36 m off it.
        assert!(
            (apogee.height_m - 10.0 * g).abs() < 0.5,
            "{}",
            apogee.height_m
        );
        assert_eq!(apogee.provenance, Provenance::Measured);
        let speed = readings.max_speed.value().unwrap();
        assert!((speed.speed_m_s - 4.0 * g).abs() <= speed.bound_m_s);
        assert!(
            (speed.time_s - 2.0).abs() <= 0.5 * SPEED_WINDOW_S,
            "{}",
            speed.time_s
        );
        assert_eq!(speed.provenance, Provenance::Derived);
        assert_eq!(speed.method, Method::SteepestSlope);
        let landing = readings.landing.value().unwrap();
        // 98.1 m at 10 m/s from 6 s: down at 15.81 s.
        let touchdown = 6.0 + g;
        assert!((landing.time_s - touchdown).abs() <= landing.bound_s);
        assert!(landing.time_s < touchdown);
        let rate = 10.0 * g / (touchdown - 6.0);
        assert!(
            (landing.mean_descent_rate_m_s - rate).abs() <= landing.mean_descent_rate_bound_m_s
        );
        assert_eq!(
            readings.max_acceleration.reason(),
            Some(Reason::NoAccelerometer)
        );
    }

    /// The same flight reads alike from a pressure channel, a barometric altitude channel above
    /// sea level and a primary track; a GNSS altitude gives no reading, by name.
    #[test]
    fn every_track_reads_but_gnss() {
        let primary = log(30.0, flight(10.0));
        let air = Ussa76::standard();
        let site = 1200.0;
        let pressure = as_channel(&primary, Quantity::Pressure, |h| {
            air.sample(site + h).unwrap().air.pressure_pa
        });
        let msl = as_channel(&primary, Quantity::AltitudeMsl, |h| site + h);
        let base = read(&primary);
        let height = base.apogee.value().unwrap().height_m;
        for (record, source) in [
            (&pressure, Source::Pressure),
            (&msl, Source::AltitudeChannel),
        ] {
            let readings = read(record);
            assert_eq!(readings.source, Some(source));
            let apogee = readings.apogee.value().unwrap();
            assert_eq!(apogee.source, source);
            // Geometric and geopotential heights differ by 0.02% here.
            assert!(
                (apogee.height_m - height).abs() < 0.05,
                "{source:?}: {}",
                apogee.height_m
            );
            assert!(readings.landing.value().is_some(), "{source:?}");
            assert!(readings.liftoff.value().is_some(), "{source:?}");
        }
        let gnss = read(&as_channel(&primary, Quantity::GnssAltitude, |h| site + h));
        assert_eq!(gnss.source, Some(Source::Gnss));
        assert_eq!(gnss.liftoff.reason(), Some(Reason::ReceiverDropout));
        assert_eq!(gnss.apogee.reason(), Some(Reason::ReceiverLag));
        assert_eq!(gnss.max_speed.reason(), Some(Reason::ReceiverLag));
        assert_eq!(gnss.landing.reason(), Some(Reason::Needs));
        let mut gpx = as_channel(&primary, Quantity::Altitude, |h| site + h);
        assert_eq!(read(&gpx).apogee.reason(), Some(Reason::UnstatedSensor));
        gpx.format = LogFormat::Gpx;
        assert_eq!(read(&gpx).apogee.reason(), Some(Reason::ReceiverLag));
        let mut nothing = as_channel(&primary, Quantity::Temperature, |h| h);
        assert_eq!(read(&nothing).apogee.reason(), Some(Reason::NoHeightTrack));
        nothing.channels.clear();
        assert_eq!(read(&nothing).landing.reason(), Some(Reason::NoHeightTrack));
    }

    /// Each withheld reading names the reason that fired, and only the readings that need it go.
    #[test]
    fn each_refusal_names_its_reason() {
        let short = read(&log(0.05, flight(10.0)));
        for reason_of in [
            short.liftoff.reason(),
            short.apogee.reason(),
            short.max_speed.reason(),
            short.landing.reason(),
        ] {
            assert_eq!(reason_of, Some(Reason::TooShort));
        }

        let flat = read(&log(10.0, |_| 0.5));
        assert_eq!(flat.apogee.reason(), Some(Reason::NoClimb));
        assert_eq!(flat.landing.reason(), Some(Reason::NoClimb));

        // Starting 19.6 m up and climbing, as a log that starts after liftoff: no pad. A reader's
        // altitude stands on the logger's zero, so the apogee reads from it; liftoff, before the
        // log, and the top speed, at its start, are withheld.
        let aloft = read(&log(30.0, |t| flight(10.0)(t + 2.0)));
        assert_eq!(aloft.pad_altitude_m, Some(0.0));
        assert_eq!(aloft.liftoff.reason(), Some(Reason::ShortPad));
        assert_eq!(aloft.max_speed.reason(), Some(Reason::ShortPad));
        // The median reads the sharp top, where the descent starts at 10 m/s, 0.11 m low.
        let apogee = aloft.apogee.value().unwrap();
        assert!(
            (apogee.height_m - 10.0 * STANDARD_GRAVITY_MPS2).abs() < 0.2,
            "{}",
            apogee.height_m
        );
        assert_eq!(apogee.time_after_liftoff_s, None);
        assert!(aloft.landing.value().is_some());
        assert_eq!(aloft.flight_time.reason(), Some(Reason::ShortPad));
        // A mapped table that writes its zero, then the climb from 23.5 m up, as a logger that
        // records from launch does: its first sample says its heights stand on the pad, which
        // the median, lifted into the climb at the start, wouldn't.
        let mut zero_first = log(30.0, |t| flight(10.0)(t + 2.1));
        zero_first.format = LogFormat::GenericTable;
        zero_first.altitude_m[0] = 0.0;
        let zero_first = read(&zero_first);
        assert_eq!(zero_first.pad_altitude_m, Some(0.0));
        assert_eq!(zero_first.liftoff.reason(), Some(Reason::ShortPad));
        assert!(zero_first.apogee.value().is_some());
        // A track with no zero on the pad, as a pressure track, can't place it: every height
        // reading is withheld.
        let pressure = as_channel(
            &log(30.0, |t| flight(10.0)(t + 2.0)),
            Quantity::Pressure,
            |h| 101_325.0 - 12.0 * h,
        );
        let pressure = read(&pressure);
        for reason_of in [
            pressure.liftoff.reason(),
            pressure.apogee.reason(),
            pressure.max_speed.reason(),
            pressure.landing.reason(),
        ] {
            assert_eq!(reason_of, Some(Reason::ShortPad));
        }

        // A record a reader would never give: refused whole, and saying why.
        let mut short_speed = log(20.0, flight(10.0));
        short_speed.vertical_speed_m_s = Some(vec![0.0; 3]);
        let refused = read(&short_speed);
        assert_eq!(refused.apogee.reason(), Some(Reason::BadRecord));
        assert_eq!(refused.landing.reason(), Some(Reason::BadRecord));
        let mut repeated = log(20.0, flight(10.0));
        repeated.time_s[10] = repeated.time_s[9];
        assert_eq!(read(&repeated).liftoff.reason(), Some(Reason::BadRecord));
        // A channel's clock is the file's: one that runs back can't be read off, and one with a
        // time that isn't a number drops that sample.
        let pressure = as_channel(&log(20.0, flight(10.0)), Quantity::Pressure, |h| {
            101_325.0 - 12.0 * h
        });
        let mut channel_back = pressure.clone();
        channel_back.channels[0].time_s[10] = 0.0;
        assert_eq!(
            read(&channel_back).apogee.reason(),
            Some(Reason::ClockOutOfOrder)
        );
        let mut channel_gap = pressure;
        channel_gap.channels[0].time_s[10] = f64::NAN;
        assert!(read(&channel_gap).apogee.value().is_some());

        let cut = read(&log(8.0, flight(10.0)));
        assert_eq!(cut.landing.reason(), Some(Reason::EndsBeforeLanding));
        assert!(cut.apogee.value().is_some());

        // 98.1 m in 2.5 s: a vacuum fall from rest takes √(2 · 98.1/g) = 4.5 s.
        let dropped = read(&log(20.0, flight(4.0 * STANDARD_GRAVITY_MPS2)));
        assert_eq!(dropped.landing.reason(), Some(Reason::FasterThanFreeFall));

        // Still climbing at the end: the apogee is a floor.
        let climbing = read(&log(4.0, flight(10.0)));
        let floor = climbing.apogee.value().unwrap();
        assert!(floor.is_floor);
        // A floor's truth may lie any amount above it, so it states no 90% interval; the same
        // flight read whole states both.
        assert!(floor.height_interval_m.is_none() && floor.time_interval_s.is_none());
        let whole = cut.apogee.value().unwrap();
        assert!(!whole.is_floor);
        assert!(whole.height_interval_m.is_some() && whole.time_interval_s.is_some());
        assert_eq!(climbing.landing.reason(), Some(Reason::EndsBeforeLanding));

        // An accelerometer that doesn't say it lies along the axis gives no top acceleration.
        let mut accelerometer = log(30.0, flight(10.0));
        accelerometer.channels.push(Channel::new(
            "accel",
            Quantity::Acceleration,
            accelerometer.time_s.clone(),
            vec![0.0; accelerometer.time_s.len()],
        ));
        assert_eq!(
            read(&accelerometer).max_acceleration.reason(),
            Some(Reason::AxisUnstated)
        );
    }

    /// The pad is the median of everything before the climb: a jitter in the first samples
    /// doesn't move liftoff to the start of the log.
    #[test]
    fn early_jitter_leaves_the_pad_where_it_is() {
        let foot = crate::perfectflite::FOOT_M;
        let mut log = log(30.0, |t| flight(10.0)(t - 2.0));
        for (index, feet) in [0.0, -1.0, -1.0, 0.0].into_iter().enumerate() {
            log.altitude_m[index] = feet * foot;
        }
        let read = read(&log);
        assert_eq!(read.pad_altitude_m, Some(0.0));
        assert!((read.liftoff.value().unwrap().time_s - 3.3).abs() < 1e-9);
    }

    /// Noise on the pad up to the allowance doesn't move liftoff earlier: at half a foot, the
    /// rule before the readings were taken on every logger, it read at the pad's last low sample,
    /// two seconds early.
    #[test]
    fn pad_noise_within_the_allowance_leaves_liftoff() {
        let mut noisy = log(40.0, |t| flight(10.0)(t - 5.0));
        // The pad from 0 to 6 s, its last two seconds 1.5 m up, below the 2 m allowance.
        for (time, height) in noisy.time_s.iter().zip(noisy.altitude_m.iter_mut()) {
            if (4.0..=6.0).contains(time) {
                *height = 1.5;
            }
        }
        let readings = read(&noisy);
        let liftoff = readings.liftoff.value().unwrap();
        assert!((liftoff.time_s - 6.3).abs() < 1e-9, "{}", liftoff.time_s);
        assert!(liftoff.time_s - 6.0 <= liftoff.bound_s);
    }

    /// A vacuum hop from `t0` to `apogee_m`, falling back at `fall_g` times gravity, its heights
    /// rounded to whole feet as a PerfectFlite writes them; and when it is back on the pad.
    fn hop(apogee_m: f64, t0: f64, fall_g: f64) -> (impl Fn(f64) -> f64, f64) {
        let g = STANDARD_GRAVITY_MPS2;
        let foot = crate::perfectflite::FOOT_M;
        let v0 = (2.0 * g * apogee_m).sqrt();
        let top = t0 + v0 / g;
        let fall = fall_g * g;
        let down = top + (2.0 * apogee_m / fall).sqrt();
        let flight = move |t: f64| {
            let h = if t <= t0 {
                0.0
            } else if t <= top {
                v0 * (t - t0) - 0.5 * g * (t - t0).powi(2)
            } else if t < down {
                apogee_m - 0.5 * fall * (t - top).powi(2)
            } else {
                0.0
            };
            (h / foot).round() * foot
        };
        (flight, down)
    }

    /// The free-fall check passes a fall in vacuum wherever it falls between samples, with the
    /// heights rounded to feet, at 10 to 100 samples a second, and refuses one at 1.3 g. A low hop,
    /// just past the climb's mark of twice the allowance and the step, passes it and is then withheld,
    /// as it falls too little past its step and the noise for the descent's rate to be measured;
    /// the higher ones land. One below the mark never climbs.
    #[test]
    fn a_vacuum_fall_lands_and_a_faster_one_is_refused() {
        let foot = crate::perfectflite::FOOT_M;
        // Low hops, their apogees a fiftieth of a foot apart, where the rounding matters most,
        // just past the 4.6 m mark; and higher ones.
        let mark = 2.0 * (LIFTOFF_ALLOWANCE_M + foot);
        assert!(16.0 * foot > mark && 15.0 * foot < mark);
        let apogees: Vec<f64> = (0..50)
            .map(|k| (16.0 + f64::from(k) / 50.0) * foot)
            .chain([30.0, 300.0, 3000.0])
            .collect();
        for dt in [0.01, 0.05, 0.1] {
            for &apogee_m in &apogees {
                for step in 0..13 {
                    let t0 = 1.0 + f64::from(step) * dt / 13.0;
                    let (flight, down) = hop(apogee_m, t0, 1.0);
                    let read = read(&log_every(dt, down + 3.0, flight));
                    let low = apogee_m < 30.0;
                    let lands = match &read.landing {
                        Reading::Read(_) => !low,
                        Reading::Withheld(withheld) => {
                            low && withheld.reason == Reason::NoClimb
                                && withheld.detail.contains("to time the descent")
                        }
                    };
                    assert!(
                        lands,
                        "{dt} s, {apogee_m} m, from {t0} s: {:?}",
                        read.landing
                    );
                }
            }
        }
        let (below, down) = hop(15.0 * foot, 1.0, 1.0);
        assert_eq!(
            read(&log(down + 3.0, below)).apogee.reason(),
            Some(Reason::NoClimb)
        );
        for apogee_m in [100.0, 1000.0] {
            let (flight, down) = hop(apogee_m, 1.0, 1.3);
            let read = read(&log(down + 3.0, flight));
            assert_eq!(
                read.landing.reason(),
                Some(Reason::FasterThanFreeFall),
                "{apogee_m} m"
            );
        }
    }

    /// The climb of [`flight`] lifting off at `t0`, read through a pulse at the barometer from
    /// `t0` that reads the track `depth` m low at `t0 + 0.4` s and is gone by `t0 + 0.8` s, as a
    /// pressure pulse on the pad at ignition might (#1101).
    fn pulsed(t0: f64, depth: f64) -> impl Fn(f64) -> f64 {
        let climb = flight(10.0);
        move |t| {
            let k = t - t0;
            let pulse = if (0.0..0.8).contains(&k) {
                depth * (1.0 - (k - 0.4).abs() / 0.4)
            } else {
                0.0
            };
            climb(k + 1.0) - pulse
        }
    }

    /// A fall into the climb isn't the pad (#1101): the pad is read from before it, or from the
    /// logger's zero when too little comes before it, so the apogee holds its bound of the truth.
    /// The top speed is withheld; liftoff holds its bound, which reaches back over the fall, or is
    /// withheld where the log starts in the fall. With no zero and too little pad, every reading
    /// is withheld. A fall to a level the track then holds is no disturbance, and the last level
    /// it holds before the climb is the pad (#1158).
    #[test]
    fn a_pulse_at_ignition_isnt_the_pad() {
        let truth_m = 10.0 * STANDARD_GRAVITY_MPS2;
        let holds = |read: &Readings, liftoff_s: Option<f64>, case: &str| {
            let apogee = read.apogee.value().unwrap();
            assert!(
                (apogee.height_m - truth_m).abs() <= apogee.bound_m,
                "{case}: {} m, bound {} m",
                apogee.height_m,
                apogee.bound_m
            );
            assert_eq!(
                read.max_speed.reason(),
                Some(Reason::DisturbedPad),
                "{case}"
            );
            match liftoff_s {
                Some(truth_s) => {
                    let liftoff = read.liftoff.value().unwrap();
                    assert!(liftoff.interval_s.is_none(), "{case}");
                    assert!(
                        (liftoff.time_s - truth_s).abs() <= liftoff.bound_s,
                        "{case}: liftoff {} s, bound {} s",
                        liftoff.time_s,
                        liftoff.bound_s
                    );
                }
                None => {
                    assert_eq!(read.liftoff.reason(), Some(Reason::DisturbedPad), "{case}");
                    assert!(apogee.time_after_liftoff_s.is_none(), "{case}");
                }
            }
        };
        // On the logger's zero: a few samples of pad, a long pad, or none, the log starting in
        // the fall after a liftoff before it.
        for (t0, depth, lifted) in [
            (0.25, 300.0, true),
            (0.25, 30.0, true),
            (3.0, 300.0, true),
            (-0.2, 300.0, false),
        ] {
            let read = read(&log(t0 + 30.0, pulsed(t0, depth)));
            let case = format!("zero, liftoff at {t0} s, fall {depth} m");
            holds(&read, lifted.then_some(t0), &case);
            assert_eq!(read.pad_altitude_m, Some(0.0), "{case}");
        }
        // A pressure track has no zero: a long pad before the pulse places it, a short one can't.
        let on_pressure = |t0: f64| {
            let pressure = as_channel(
                &log(t0 + 30.0, pulsed(t0, 300.0)),
                Quantity::Pressure,
                |h| 101_325.0 - 12.0 * h,
            );
            read(&pressure)
        };
        holds(&on_pressure(3.0), Some(3.0), "pressure, pad 3 s");
        let short = on_pressure(0.25);
        for reason in [
            short.liftoff.reason(),
            short.apogee.reason(),
            short.max_speed.reason(),
            short.landing.reason(),
        ] {
            assert_eq!(reason, Some(Reason::DisturbedPad));
        }
        // Carried 30 m down to the pad and set there for 4 s: the pad is where it rests, its
        // filtered heights spread over more than half the rise from any one of them, though
        // within the rise (4.61 m on a PerfectFlite).
        let climb = flight(10.0);
        for spread_m in [0.0, 1.6] {
            let walked = read(&log(40.0, |t| {
                let noise = if (t / DT).round() % 2.0 == 0.0 {
                    spread_m
                } else {
                    -spread_m
                };
                if t < 2.0 {
                    30.0
                } else if t < 6.0 {
                    noise
                } else {
                    climb(t - 5.0)
                }
            }));
            assert!(
                walked.liftoff.value().is_some(),
                "{spread_m}: {:?}",
                walked.liftoff
            );
            assert!(
                walked.max_speed.reason() != Some(Reason::DisturbedPad),
                "{spread_m}"
            );
            assert!(
                walked.pad_altitude_m.unwrap().abs() <= spread_m,
                "{spread_m}"
            );
            let apogee = walked.apogee.value().unwrap();
            assert!(
                (apogee.height_m - truth_m).abs() <= apogee.bound_m,
                "{spread_m}"
            );
        }
        // A gap in the samples during the fall isn't a rest, though the track is as low after it as
        // before: the fall is still found. Here the pulse is 2 s long, and its middle 1.2 s are lost or
        // blank. Two samples of a fall are bad ones to the median, and then the gap withholds the speed.
        let slow = |t: f64| climb(t - 2.0) - 100.0 * (1.0 - (t - 4.0).abs()).max(0.0);
        let whole = [log(33.0, slow), log(33.0, pulsed(3.0, 300.0))];
        for (log, (from_s, to_s), seen) in [
            (&whole[0], (3.41, 4.59), Reason::DisturbedPad),
            (&whole[1], (3.12, 3.78), Reason::TrackGap),
        ] {
            let lost = |t: &f64| (from_s..to_s).contains(t);
            let (mut blank, mut gone) = (log.clone(), log.clone());
            for (t, h) in blank.time_s.iter().zip(&mut blank.altitude_m) {
                if lost(t) {
                    *h = f64::NAN;
                }
            }
            gone.time_s.retain(|t| !lost(t));
            gone.altitude_m = (0..)
                .zip(&log.altitude_m)
                .filter(|(k, _)| !lost(&log.time_s[*k]))
                .map(|(_, h)| *h)
                .collect();
            for read in [read(&blank), read(&gone)] {
                assert_eq!(read.max_speed.reason(), Some(seen), "{from_s}");
                let apogee = read.apogee.value().unwrap();
                assert!(
                    (apogee.height_m - truth_m).abs() <= apogee.bound_m,
                    "{from_s}: {} m, bound {} m",
                    apogee.height_m,
                    apogee.bound_m
                );
                let liftoff = read.liftoff.value();
                assert!(
                    liftoff.is_none_or(|lift| (lift.time_s - 3.0).abs() <= lift.bound_s),
                    "{from_s}: {liftoff:?}"
                );
            }
        }
    }

    /// A log that rests at a higher level, then on the pad before the climb (#1158). The median of
    /// every sample near the log's start took the higher level for the pad, and the apogee read low
    /// by the drop, outside its bound. Now the last rest before the climb is the pad, and the gap
    /// to the start's level enters the pad's error, as a logger carried down to the pad and a level
    /// the pressure moved to before liftoff look alike. So the apogee holds its bound, or is
    /// withheld, on every shape here: carried down, sunk to a plateau and stepped or walked back
    /// up, a stretch far below, a pulse after the rest. Each runs on the logger's zero and on a
    /// pressure track, most quiet and with heights alternating 3.2 m apart, more than half the rise
    /// (2.30 m on a PerfectFlite) though within it (4.61 m).
    #[test]
    fn the_pad_is_the_last_rest_before_the_climb() {
        let truth_m = 10.0 * STANDARD_GRAVITY_MPS2;
        let climb = flight(10.0);
        // The log's height from `before` until `liftoff_s`, then the climb from `from_m`; read on
        // both tracks.
        let both = |liftoff_s: f64, from_m: f64, spread_m: f64, before: &dyn Fn(f64) -> f64| {
            let carried = log(liftoff_s + 30.0, |t| {
                let noise = if (t / DT).round() % 2.0 == 0.0 {
                    spread_m
                } else {
                    -spread_m
                };
                if t < liftoff_s {
                    before(t) + noise
                } else {
                    from_m + climb(t - liftoff_s + 1.0)
                }
            });
            let pressure = as_channel(&carried, Quantity::Pressure, |h| 101_325.0 - 12.0 * h);
            [("zero", read(&carried)), ("pressure", read(&pressure))]
        };
        // The apogee holds its bound of the truth, or is withheld.
        let holds = |read: &Readings, case: &str| {
            if let Some(apogee) = read.apogee.value() {
                assert!(
                    (apogee.height_m - truth_m).abs() <= apogee.bound_m,
                    "{case}: {} m, bound {} m",
                    apogee.height_m,
                    apogee.bound_m
                );
            }
        };
        // Read from the pad: its level, the apogee and liftoff within their bounds.
        let reads = |read: &Readings, liftoff_s: f64, pad_m: f64, case: &str| {
            if let Some(pad) = read.pad_altitude_m.filter(|_| case.starts_with("zero")) {
                assert!((pad - pad_m).abs() <= 1.6, "{case}: pad {pad} m");
            }
            assert!(read.apogee.value().is_some(), "{case}: {:?}", read.apogee);
            holds(read, case);
            let liftoff = read.liftoff.value().unwrap();
            assert!(
                (liftoff.time_s - liftoff_s).abs() <= liftoff.bound_s,
                "{case}: liftoff {} s, bound {} s",
                liftoff.time_s,
                liftoff.bound_s
            );
        };
        // Carried 30 or 60 m down: the issue's three cases, a stay on the pad a little over the
        // 0.69 s a rest takes, and longer stays on the pad. Read from the pad.
        for (above_s, high_m, pad_s) in [
            (5.0, 30.0, 3.0),
            (20.0, 30.0, 10.0),
            (2.0, 30.0, 4.0),
            (10.0, 30.0, 0.8),
            (3.0, 30.0, 5.0),
            (2.0, 60.0, 4.0),
        ] {
            for spread_m in [0.0, 1.6] {
                let liftoff_s = above_s + pad_s;
                let before = |t: f64| if t < above_s { high_m } else { 0.0 };
                for (track, read) in both(liftoff_s, 0.0, spread_m, &before) {
                    let case = format!(
                        "{track}: {above_s} s at {high_m} m, {pad_s} s on the pad, spread {spread_m} m"
                    );
                    reads(&read, liftoff_s, 0.0, &case);
                    assert!(
                        read.max_speed.reason() != Some(Reason::DisturbedPad),
                        "{case}"
                    );
                }
            }
        }
        // Above the apogee, the track never climbs from its start: withheld.
        let before = |t: f64| if t < 5.0 { 300.0 } else { 0.0 };
        for (track, read) in both(8.0, 0.0, 0.0, &before) {
            assert_eq!(read.apogee.reason(), Some(Reason::NoClimb), "{track}");
        }
        // Carried down slowly, at 1 m/s, then 2 s on the pad: the pad is read back from the climb,
        // not from where the walk down began to count as a rest.
        let before = |t: f64| (30.0 - (t - 2.0).max(0.0)).max(0.0);
        for (track, read) in both(34.0, 0.0, 0.0, &before) {
            reads(&read, 34.0, 0.0, &format!("{track}: carried down slowly"));
        }
        // Carried down, resting 5 s on the pad, then a pulse at ignition: read from the rest, the
        // top speed withheld as for a pulse from the start (#1101).
        let pulse = pulsed(7.0, 30.0);
        let carried = log(37.0, |t| {
            if t < 2.0 {
                30.0
            } else if t < 7.0 {
                0.0
            } else {
                pulse(t)
            }
        });
        let pressure = as_channel(&carried, Quantity::Pressure, |h| 101_325.0 - 12.0 * h);
        for (track, read) in [("zero", read(&carried)), ("pressure", read(&pressure))] {
            let case = format!("{track}: carried down, then a pulse");
            assert!(read.apogee.value().is_some(), "{case}: {:?}", read.apogee);
            holds(&read, &case);
            assert_eq!(
                read.max_speed.reason(),
                Some(Reason::DisturbedPad),
                "{case}"
            );
        }
        // Sunk 30, 60 or 100 m below the start for 1 to 5 s after 3 s there, then back up to the
        // start's level in a step or over 0.3 s, and the climb from there; or climbed from the
        // plateau, a level the pressure moved to. Quiet and noisy.
        for (low_m, plateau_s) in [
            (30.0, 1.0),
            (30.0, 3.0),
            (30.0, 5.0),
            (60.0, 3.0),
            (100.0, 3.0),
            (100.0, 5.0),
        ] {
            for spread_m in [0.0, 1.6] {
                for (back_s, from_m) in [(0.0, 0.0), (0.3, 0.0), (0.0, -low_m)] {
                    let sunk_s = 3.0 + plateau_s;
                    let before = |t: f64| {
                        if t < 3.0 {
                            0.0
                        } else if t < sunk_s {
                            -low_m
                        } else {
                            -low_m * (1.0 - (t - sunk_s) / back_s)
                        }
                    };
                    for (track, read) in both(sunk_s + back_s, from_m, spread_m, &before) {
                        holds(
                            &read,
                            &format!(
                                "{track}: {plateau_s} s at -{low_m} m, back over {back_s} s, \
                                 climbing from {from_m} m, spread {spread_m} m"
                            ),
                        );
                    }
                }
            }
        }
        // A stretch 30 or 1,000 m below for 1 s with a short return to the pad before liftoff.
        for (low_m, back_s) in [(30.0, 0.1), (1_000.0, 0.1), (1_000.0, 0.2)] {
            let before = |t: f64| if (3.0..4.0).contains(&t) { -low_m } else { 0.0 };
            for (track, read) in both(4.0 + back_s, 0.0, 0.0, &before) {
                holds(
                    &read,
                    &format!("{track}: 1 s at -{low_m} m, back {back_s} s"),
                );
            }
        }
    }

    /// A log that starts 0.1 s before a fast liftoff, as a logger that records from launch writes
    /// its pad: its samples can't rule out that the rocket had climbed 52 m before the log, so the
    /// pad is the logger's zero. Its first three samples alone lie within the allowance, and two of
    /// them may be bad, so liftoff isn't read (#773). On a 0.2 s pad it is, at the last sample
    /// within the allowance.
    #[test]
    fn a_short_pad_is_the_loggers_zero() {
        let (flight, down) = hop(300.0, 0.1, 1.0);
        let short = read(&log(down + 3.0, flight));
        assert_eq!(short.pad_altitude_m, Some(0.0));
        assert_eq!(short.liftoff.reason(), Some(Reason::ShortPad));
        let apogee = short.apogee.value().unwrap();
        assert!(apogee.time_after_liftoff_s.is_none());
        let (flight, down) = hop(300.0, 0.2, 1.0);
        let read = read(&log(down + 3.0, flight));
        assert_eq!(read.pad_altitude_m, Some(0.0));
        let liftoff = read.liftoff.value().unwrap();
        assert!((liftoff.time_s - 0.2).abs() < 1e-9, "{}", liftoff.time_s);
        let apogee = read.apogee.value().unwrap();
        assert!(apogee.time_after_liftoff_s.is_some());

        // A mapped table's track is above the pad only by the mapping's word (#646). Its zero sits
        // within 19.9 m of the pad, and with no pad to place, the first sample stands on it after
        // a climb of up to the pad's error: each bound takes the most the zero can then be off. So
        // the apogee, and liftoff and landing where given, hold whatever the zero's offset, from a
        // log that starts on the pad, or up the climb with its zero set there. A 60 m hop keeps
        // the bound's share for the day's air under the offsets, so each is seen.
        let foot = crate::perfectflite::FOOT_M;
        let truth_m = (60.0 / foot).round() * foot;
        for (t0, offset_m) in [
            (0.1, Some(0.0)),
            (0.1, Some(1.5)),
            (0.1, Some(15.0)),
            (0.1, Some(-10.0)),
            (-0.25, None),
            (-0.5, None),
        ] {
            let (flight, down) = hop(60.0, t0, 1.0);
            // With no offset given, the zero is where the log starts, up the climb.
            let offset_m = offset_m.unwrap_or(-flight(0.0));
            let mut mapped = log(down + 3.0, move |t| offset_m + flight(t));
            mapped.format = LogFormat::GenericTable;
            let got = super::read(&mapped);
            let apogee = got.apogee.value().unwrap();
            assert!(
                (apogee.height_m - truth_m).abs() <= apogee.bound_m,
                "{t0} {offset_m}: {} against {}",
                apogee.height_m - truth_m,
                apogee.bound_m
            );
            if let Some(liftoff) = got.liftoff.value() {
                assert!(
                    (liftoff.time_s - t0).abs() <= liftoff.bound_s,
                    "{t0} {offset_m}"
                );
            }
            if let Some(landing) = got.landing.value() {
                assert!(
                    (landing.time_s - down).abs() <= landing.bound_s,
                    "{t0} {offset_m}"
                );
            }
        }
        // Taking the zero's error as the first sample's distance from it alone fails the zero set
        // up the climb: the bound must allow for the climb before the log.
        let (flight, down) = hop(60.0, -0.5, 1.0);
        let start_m = flight(0.0);
        let mut mapped = log(down + 3.0, |t| flight(t) - start_m);
        mapped.format = LogFormat::GenericTable;
        let apogee_bound = super::read(&mapped).apogee.value().unwrap().bound_m;
        assert!(apogee_bound > start_m + NOISE_M, "{apogee_bound} {start_m}");
        // Sampled at 5 Hz, the track leaves its start at once, so the rocket may have climbed any
        // height before the log: the zero's error is the 19.9 m cap, and the bound stays finite.
        let mut coarse = log_every(0.2, down + 3.0, move |t| flight(t) - start_m);
        coarse.format = LogFormat::GenericTable;
        let coarse_bound = super::read(&coarse).apogee.value().unwrap().bound_m;
        assert!(
            coarse_bound > PAD_ZERO_M && coarse_bound < truth_m,
            "{coarse_bound}"
        );
    }

    /// The pad is short where its samples can't rule out a rocket already past the allowance: a
    /// PerfectFlite's track 1 m off its zero, on the pad for `pad_s`, then climbing at 10 g for a
    /// second and coasting at gravity, sampled at 500 Hz, stays within half the 4.61 m rise of its
    /// start until 0.216 s after liftoff. The filter's first window is cut to 0.15 s, so the stay
    /// shows from 0.075 s on. It hides a climb of up to 6.91 m, once and a half the rise, at
    /// `6.91/shown` on the mean, so a rocket at 2 g had left the pad `6.91/(2 g shown)` before its
    /// middle and may have climbed 1.88 m before a 0.33 s pad, within the 2 m allowance, so the pad
    /// is its samples'; 2.49 m before 0.30 s, past it, so the pad is the zero.
    #[test]
    fn the_pad_is_short_where_the_rocket_may_have_left_it() {
        let g = STANDARD_GRAVITY_MPS2;
        let climb = |pad_s: f64| {
            move |t: f64| {
                let c = (t - pad_s).clamp(0.0, 1.0);
                let coast = (t - pad_s - 1.0).max(0.0);
                1.0 + 5.0 * g * c * c + 10.0 * g * coast - 0.5 * g * coast * coast
            }
        };
        let after = log_every(MIN_INTERVAL_S, 14.0, climb(0.33));
        let read_after = read(&after);
        let step = read_after.step_m.unwrap();
        let rise = 2.0 * (LIFTOFF_ALLOWANCE_M + step);
        assert_eq!(read_after.pad_altitude_m, Some(1.0));
        let before = read(&log_every(MIN_INTERVAL_S, 14.0, climb(0.30)));
        assert_eq!(before.pad_altitude_m, Some(0.0));
        // The stay ends at the last sample within half the rise: the median of a rising track
        // is its sample.
        let samples = |pad_s: f64, rise: f64| {
            (0_u32..)
                .take_while(|k| climb(pad_s)(f64::from(*k) * MIN_INTERVAL_S) <= 1.0 + 0.5 * rise)
                .count()
        };
        // How long before `at_s` a rocket at 2 g had left the pad at most, for a stay shown from
        // `from_s` to `to_s`.
        // The filter's first window holds an even count of samples, 0.002 s apart: the mean of its
        // middle two hides 2 g · (0.002 s)²/8 more.
        let left_s = |rise: f64, from_s: f64, to_s: f64, at_s: f64| {
            (1.5 * rise + 2.0 * g * MIN_INTERVAL_S.powi(2) / 8.0) / (2.0 * g * (to_s - from_s))
                - (0.5 * (from_s + to_s) - at_s)
        };
        let times: Vec<f64> = (0_u32..7_000)
            .map(|k| f64::from(k) * MIN_INTERVAL_S)
            .collect();
        for (pad_s, climbed_m) in [(0.33, 1.88), (0.30, 2.49)] {
            let end = samples(pad_s, rise);
            let by_hand = g * left_s(rise, 0.075, times[end - 1], 0.0).powi(2);
            assert!((by_hand - climbed_m).abs() < 0.01, "{by_hand}");
            let half = half_window(MIN_INTERVAL_S);
            let filter = (half, MIN_INTERVAL_S);
            let stay = Stay::new(&times, &vec![1.0; times.len()], 0..end, filter, &[]).unwrap();
            assert!((stay.climbed_m(rise) - by_hand).abs() < 1e-9);
        }

        // The bound's share, against the same flight after a 3 s pad, whose samples rule it out.
        // The logger's zero is the pad's, so the samples are no further off than they stand from it:
        // 1 m. With no zero, their median may stand as high as the climb at their middle, and half
        // the rise more, read without the log's first three samples: 6.06 m, as a mapped column of
        // unrounded heights has no step, so a rise of 4 m.
        let long = log_every(MIN_INTERVAL_S, 17.0, climb(3.0));
        let above_sea = |log: &FlightLog| as_channel(log, Quantity::AltitudeMsl, |h| h + 200.0);
        let rise = 2.0 * (LIFTOFF_ALLOWANCE_M + read(&above_sea(&after)).step_m.unwrap());
        assert!((rise - 4.0).abs() < 0.01, "{rise}");
        let end_s = times[samples(0.33, rise) - 1];
        let first_s = 3.0 * MIN_INTERVAL_S;
        let level_m = g * left_s(rise, first_s + 0.075, end_s, 0.5 * (first_s + end_s)).powi(2);
        let pad_error_m = level_m + 0.5 * rise;
        assert!((pad_error_m - 6.06).abs() < 0.01, "{pad_error_m}");
        let bound = |log: &FlightLog| read(log).apogee.value().unwrap().bound_m;
        let drift = DRIFT_M_PER_S * (0.33 - 3.0);
        for (after, long, error_m) in [
            (after.clone(), long.clone(), 1.0),
            (above_sea(&after), above_sea(&long), pad_error_m),
        ] {
            let more_m = bound(&after) - bound(&long);
            assert!(
                (more_m - (error_m + drift)).abs() < 3e-3,
                "{more_m} {error_m}"
            );
        }
        // Shorter still, the pad's error passes the rest of the apogee's bound. The readings are
        // withheld, and with them the pad, or a fit would stand on it (#773).
        // So is the day's air over it, or a correction would stand on it.
        let (mut given, mut refused) = (0, 0);
        for pad_s in (-15..=33).map(|k| f64::from(k) * 0.01) {
            let mut short = above_sea(&log_every(MIN_INTERVAL_S, 14.0, climb(pad_s)));
            let time_s = short.channels[0].time_s.clone();
            let warm = vec![300.0; time_s.len()];
            short.channels.push(Channel::new(
                "temperature",
                Quantity::Temperature,
                time_s,
                warm,
            ));
            let short = read(&short);
            match short.apogee.value() {
                Some(apogee) => {
                    given += 1;
                    assert!(short.day_air.is_some(), "{pad_s}");
                    assert!(short.pad_pressure_altitude.is_some(), "{pad_s}");
                    let off_m = short.pad_bound_m.unwrap();
                    assert!(off_m <= 0.5 * apogee.bound_m, "{pad_s}: {off_m} {apogee:?}");
                }
                None => {
                    refused += 1;
                    assert_eq!(short.apogee.reason(), Some(Reason::ShortPad), "{pad_s}");
                    assert_eq!(short.pad_altitude_m, None, "{pad_s}");
                    assert_eq!(short.pad_bound_m, None, "{pad_s}");
                    assert!(short.day_air.is_none(), "{pad_s}");
                    assert!(short.pad_pressure_altitude.is_none(), "{pad_s}");
                }
            }
        }
        assert!(given > 5 && refused > 5, "{given} {refused}");
    }

    /// What a bad sample or a single one makes of the pad's size prints short, and never as `inf`.
    #[test]
    fn a_refused_pads_reason_prints_no_infinity_and_no_long_number() {
        let g = STANDARD_GRAVITY_MPS2;
        // One sample a second, off the pad's 2 m allowance from the first.
        let climb = [
            10.0, 60.0, 150.0, 250.0, 330.0, 390.0, 430.0, 450.0, 450.0, 430.0, 400.0,
        ];
        let alone = read(&log_every(1.0, 10.0, |t| climb[t.round() as usize]));
        let mut reads = vec![alone];
        // Above sea level, the first two samples at 1e300 m and the third on a pad of 8 s or 30 m off it. Off it, none
        // of the three says which is good, so the pad may be as far off as the farthest.
        for (dt, third_m) in [(0.1, 200.0), (0.1, 230.0), (1.0, 200.0), (1.0, 230.0)] {
            let log = log_every(dt, 28.0, |t| {
                let up = (t - 8.0).max(0.0);
                match (t / dt).round() as u32 {
                    0 | 1 => 1e300,
                    2 => third_m,
                    _ => (200.0 + 80.0 * up - 0.5 * g * up * up).max(200.0),
                }
            });
            reads.push(read(&as_channel(&log, Quantity::AltitudeMsl, |h| h)));
        }
        let detail = |withheld: &Withheld| withheld.detail.clone();
        let mut details = Vec::new();
        for read in &reads {
            if let Reading::Withheld(why) = &read.liftoff {
                details.push(detail(why));
            }
            if let Reading::Withheld(why) = &read.apogee {
                details.push(detail(why));
            }
            if let Reading::Withheld(why) = &read.max_speed {
                details.push(detail(why));
            }
        }
        assert!(details.len() > 2, "{details:?}");
        for detail in &details {
            assert!(!detail.contains("inf m"), "{detail}");
            assert!(detail.split(' ').all(|word| word.len() < 40), "{detail}");
        }
        for reached in [
            "climbed any height before",
            "may stand 1.0e300 m from the pad",
        ] {
            assert!(
                details.iter().any(|detail| detail.contains(reached)),
                "{reached}: {details:?}"
            );
        }
        assert_eq!(meters(1e300), "1.0e300");
        assert_eq!(meters(5.44), "5.4");
        assert!(short_pad_detail(4.0, 0.0, 1e300).contains("climbed 1.0e300 m before"));
    }

    /// The pad's error against the climb a stay can hide, worked out sample by sample and through
    /// the filter (#773): the median of a stay stands no higher above the pad than
    /// [`Stay::median_error_m`] less the noise's half rise, whenever the rocket leaves at 2 g, and
    /// somewhere it stands about that high. The first sample stands no higher than
    /// [`Stay::climbed_m`]. Taken over the samples' span, without the filter's cut windows, the
    /// error doesn't hold.
    #[test]
    fn a_stays_median_stands_no_higher_than_the_pads_error() {
        let a = LIFTOFF_ACCELERATION_M_S2;
        let mut span_missed = 0;
        for (rise, dt) in [4.0, 4.61, 12.0]
            .into_iter()
            .flat_map(|rise| [0.01, 0.05, 0.1, 0.2, 0.5, 2.0].map(|dt| (rise, dt)))
        {
            let half = half_window(dt);
            let hidden_s = (3.0 * rise / a).sqrt();
            for samples in (2..60).filter(|n| f64::from(*n) * dt < 3.5 * hidden_s + 4.0 * dt) {
                let times: Vec<f64> = (0_u32..samples + 40).map(|k| f64::from(k) * dt).collect();
                let stay_in = 0..samples as usize;
                let stay = Stay::new(
                    &times,
                    &vec![0.0; times.len()],
                    stay_in.clone(),
                    (half, dt),
                    &[],
                )
                .unwrap();
                let span_s = f64::from(samples - 1) * dt;
                let (mut highest, mut first): (f64, f64) = (0.0, 0.0);
                for k in -1_600..=400 {
                    // The rocket leaves this long after the stay begins, 16 s before it at most.
                    let left_s = f64::from(k) * if k < 0 { 0.01 } else { 0.02 };
                    let heights: Vec<f64> = times
                        .iter()
                        .map(|t| 0.5 * a * (t - left_s).max(0.0).powi(2))
                        .collect();
                    let shown = running_median(&heights[..samples as usize + half], half);
                    if shown[samples as usize - 1] - shown[0] <= 1.5 * rise {
                        highest =
                            highest.max(median(&mut heights[stay_in.clone()].to_vec()).unwrap());
                        first = first.max(heights[0]);
                    }
                }
                let what = format!("{rise} m, {samples} every {dt} s");
                let error_m = stay.median_error_m(rise);
                let lifted_m = (error_m - 0.5 * rise).max(0.0);
                assert!(highest <= lifted_m + 1e-9, "{what}: {highest} {lifted_m}");
                assert!(first <= stay.climbed_m(rise) + 1e-9, "{what}: {first}");
                // Samples 2 s apart leave more: a rocket that left between the first two hides less than
                // the whole of `A d²/8`.
                let spare_m = if dt > 1.0 { 1.0 } else { 0.5 };
                assert!(
                    highest >= 0.8 * lifted_m - spare_m || lifted_m > 1_000.0,
                    "{what}: {highest} {lifted_m}"
                );
                if span_s >= 2.0 * hidden_s + half as f64 * dt {
                    assert!(error_m.abs() < f64::EPSILON, "{what}: {error_m}");
                }
                // What the samples' span alone would give.
                let speed_m_s = 1.5 * rise / span_s;
                span_missed += u32::from(
                    span_s < hidden_s && highest > speed_m_s * speed_m_s / (2.0 * a) + 0.5 * rise,
                );
            }
        }
        assert!(span_missed > 5, "{span_missed}");
        // A stay of one sample shows nothing.
        let one = Stay::new(&[0.0, 9.0], &[0.0, 9.0], 0..1, (0, 9.0), &[]).unwrap();
        assert!(one.median_error_m(4.0).is_infinite() && one.may_be_a_coast(4.0, 1e6));
    }

    /// Noise that swings from one end of the stay to the other, up to the 2 m the rise is sized for
    /// at each, leaves liftoff and the apogee within their bounds on a rocket leaving at 2 g, the
    /// log starting from 1 s before liftoff to 2.8 s after (#773). The check before budgeted half
    /// that noise, `v ≤ (r − A t²/2)/t`, and took the pad's error as `v²/(2A)`: on the same logs it
    /// put liftoff outside its bound.
    #[test]
    fn noise_at_both_ends_of_the_pad_holds_liftoff() {
        let a = LIFTOFF_ACCELERATION_M_S2;
        let g = STANDARD_GRAVITY_MPS2;
        let (burnt_s, burnt_m, burnt_m_s) = (3.0, 4.5 * a, 3.0 * a);
        let apogee_s = burnt_s + burnt_m_s / g;
        let top_m = burnt_m + burnt_m_s * burnt_m_s / (2.0 * g);
        let truth = move |t: f64| {
            if t <= 0.0 {
                0.0
            } else if t <= burnt_s {
                0.5 * a * t * t
            } else if t <= apogee_s {
                burnt_m + burnt_m_s * (t - burnt_s) - 0.5 * g * (t - burnt_s).powi(2)
            } else {
                top_m - 0.5 * g * (t - apogee_s).powi(2)
            }
        };
        let swings: [fn(f64) -> f64; 4] = [
            |x| 1.0 - 2.0 * x,
            |x| 2.0 * x - 1.0,
            |x| if x < 0.5 { 1.0 } else { -1.0 },
            |x| if x < 0.5 { -1.0 } else { 1.0 },
        ];
        let (mut held, mut old_missed) = (0, 0);
        for dt in [0.01, 0.05, 0.1] {
            for (from, over_s, noise_m) in (-20..=56).flat_map(|k| {
                [0.2, 0.4, 0.6, 0.8, 1.0, 1.3]
                    .into_iter()
                    .flat_map(move |over| [1.0, 1.5, 2.0].map(|n| (f64::from(k) * 0.05, over, n)))
            }) {
                for swing in swings {
                    let own = log_every(dt, apogee_s - from + 3.0, |t| {
                        truth(t + from) + noise_m * swing((t / over_s).min(1.0))
                    });
                    let noisy = as_channel(&own, Quantity::AltitudeMsl, |h| h + 200.0);
                    let got = read(&noisy);
                    let what = format!("{dt} s, from {from:.2} s, {noise_m} m over {over_s} s");
                    if let Some(apogee) = got.apogee.value() {
                        let off_m = (apogee.height_m - top_m).abs();
                        assert!(
                            off_m <= apogee.bound_m,
                            "{what}: {off_m} {}",
                            apogee.bound_m
                        );
                    }
                    let Some(liftoff) = got.liftoff.value() else {
                        continue;
                    };
                    held += 1;
                    let off_s = (liftoff.time_s + from).abs();
                    assert!(
                        off_s <= liftoff.bound_s,
                        "{what}: {off_s} {}",
                        liftoff.bound_s
                    );

                    // The old check's bound on the same stay.
                    let track = track(&noisy).unwrap();
                    let rise = 2.0 * (LIFTOFF_ALLOWANCE_M + track.step_m);
                    let start = place_start(
                        &track.time_s,
                        track.height_m,
                        true,
                        (half_window(dt), dt),
                        rise,
                    )
                    .unwrap();
                    let stay_s = start.stay_s;
                    let speed_m_s = ((rise - 0.5 * a * stay_s * stay_s) / stay_s).max(0.0);
                    let old_error_m = speed_m_s * speed_m_s / (2.0 * a);
                    let reach_m = start.filtered[start.pad_from..start.on_pad]
                        .iter()
                        .map(|h| (h - start.level_m).abs())
                        .fold(LIFTOFF_ALLOWANCE_M, f64::max);
                    let old_bound_s =
                        (4.0 * (reach_m + track.step_m + old_error_m) / a).sqrt() + 2.0 * dt;
                    old_missed += u32::from(off_s > old_bound_s);
                }
            }
        }
        assert!(held > 1_000 && old_missed > 20, "{held} {old_missed}");
    }

    /// Noise of 2 m that swings about liftoff on a pad of 3 s, up on the pad and down in the climb or
    /// the other way: liftoff stays in its bound at rates from 500 samples a second to 10, and
    /// wouldn't without [`Liftoff::unfitted_s`] (#773).
    #[test]
    fn noise_that_swings_at_liftoff_stays_in_its_bound() {
        let a = LIFTOFF_ACCELERATION_M_S2;
        let mut without_missed = 0;
        for dt in [0.002, 0.01, 0.05, 0.1] {
            for (swings_s, noise_m) in
                (-10..=20).flat_map(|k| [2.0, -2.0].map(|n| (f64::from(k) * 0.05, n)))
            {
                let noisy = log_every(dt, 20.0, |t| {
                    let up_s = t - 3.0;
                    let climb = 0.5 * a * up_s.clamp(0.0, 2.0).powi(2);
                    let coast_s = (up_s - 2.0).max(0.0);
                    climb + 2.0 * a * coast_s - 0.5 * STANDARD_GRAVITY_MPS2 * coast_s * coast_s
                        + if up_s < swings_s { noise_m } else { -noise_m }
                });
                let liftoff = read(&noisy).liftoff;
                let liftoff = liftoff.value().unwrap();
                let off_s = (liftoff.time_s - 3.0).abs();
                assert!(
                    off_s <= liftoff.bound_s,
                    "{noise_m} m until {swings_s:.2} s after, every {dt} s: {off_s} {}",
                    liftoff.bound_s
                );
                without_missed += u32::from(off_s > liftoff.bound_s - liftoff.unfitted_s);
            }
        }
        assert!(without_missed > 5, "{without_missed}");
    }

    /// A word's zero is placed by the log's first sample, which carries the barometer's noise
    /// (#773): the error holds a zero up to 16.9 m either side of the pad, the noise's 3 m short of
    /// [`PAD_ZERO_M`], whatever the climb before the log and the noise. Without the noise in it,
    /// it doesn't.
    #[test]
    fn a_words_zero_error_holds_the_first_samples_noise() {
        let most_m = PAD_ZERO_M - NOISE_M;
        let mut without_missed = 0;
        for climbed_m in [0.0, 1.0, 2.5, 6.0, 12.0, 40.0] {
            for (zero, climb) in (-20..=20).flat_map(|z| (0..=10).map(move |c| (z, c))) {
                let zero_m = f64::from(zero) / 20.0 * most_m;
                for noise_m in [-NOISE_M, 0.0, NOISE_M] {
                    let first_m = f64::from(climb) / 10.0 * climbed_m + noise_m - zero_m;
                    let error_m = word_zero_error_m(first_m, climbed_m);
                    assert!(
                        zero_m.abs() <= error_m + 1e-9,
                        "{zero_m} {first_m} {climbed_m}: {error_m}"
                    );
                    let without_m = first_m.abs().max((climbed_m - first_m).min(PAD_ZERO_M));
                    without_missed += u32::from(zero_m.abs() > without_m + 1e-9);
                }
            }
        }
        assert!(without_missed > 100, "{without_missed}");

        // The same on logs read: a mapped table's bound over the logger's own, whose zero is the
        // pad, is the zero's error. From 0.3 s after liftoff, 500 times a second.
        let (flight, down) = hop(60.0, -0.3, 1.0);
        for noise_m in [0.0, -NOISE_M] {
            let own = log_every(MIN_INTERVAL_S, down + 3.0, |t| flight(t) + noise_m);
            let mut mapped = own.clone();
            mapped.format = LogFormat::GenericTable;
            let bound = |log: &FlightLog| super::read(log).apogee.value().unwrap().bound_m;
            let error_m = bound(&mapped) - bound(&own);
            assert!(
                error_m > flight(0.0) + noise_m + NOISE_M && error_m <= PAD_ZERO_M + 1e-9,
                "{noise_m}: {error_m}"
            );
        }
    }

    /// Which of the two starts a log is read from, one case for each rule of [`settle_start`] (#1103).
    /// The flight climbs at 5 g for 2 s and coasts, on a pad of 10 s at 10 samples a second.
    #[test]
    fn each_rule_for_a_logs_first_samples_settles_its_own_case() {
        let g = STANDARD_GRAVITY_MPS2;
        let climb = |pad_s: f64, t: f64| {
            let up_s = (t - pad_s).max(0.0);
            let (burn_s, coast_s) = (up_s.min(2.0), (up_s - 2.0).max(0.0));
            2.5 * g * burn_s * burn_s + 10.0 * g * coast_s - 0.5 * g * coast_s * coast_s
        };
        let logged = |pad_s: f64, extra: &dyn Fn(f64) -> f64| {
            log_every(0.1, pad_s + 14.0, |t| climb(pad_s, t) + extra(t))
        };
        let above_sea = |log: &FlightLog| as_channel(log, Quantity::AltitudeMsl, |h| h + 200.0);
        let top_m = climb(0.0, 12.0);
        // Two bad samples: the log is read without them, on the pad after them.
        let two_bad = above_sea(&logged(10.0, &|t| if t < 0.15 { 15.0 } else { 0.0 }));
        let got = read(&two_bad);
        assert_eq!(got.pad_altitude_m, Some(200.0));
        assert!(got.pad_bound_m.unwrap() < 1e-9, "{:?}", got.pad_bound_m);
        // All three at a level of their own: it may be the pad, so the gap from it goes in the error.
        let three = above_sea(&logged(10.0, &|t| if t < 0.25 { 15.0 } else { 0.0 }));
        let got = read(&three);
        assert!(got.pad_bound_m.unwrap() > 14.0, "{:?}", got.pad_bound_m);
        // Two at a level the track comes back to and rests at: that is the pad, and the stretch between is
        // the disturbance.
        let back = |t: f64| if (0.15..4.0).contains(&t) { -15.0 } else { 0.0 };
        let got = read(&above_sea(&logged(10.0, &back)));
        assert_eq!(got.pad_altitude_m, Some(200.0));
        let apogee = got.apogee.value().unwrap();
        assert!(
            (apogee.height_m - top_m).abs() <= apogee.bound_m,
            "{apogee:?}"
        );
        // Two at the logger's own zero, and the rest of the pad well off it: the heights are read from where the
        // track stands, as they are with all three samples there.
        let own = logged(10.0, &|t| if t < 0.15 { 0.0 } else { 30.0 });
        assert_eq!(read(&own).pad_altitude_m, Some(30.0));
        // Two at one level, the third at another that the track rests at again after a dip below both: that or the dip's
        // may be the pad, so the gap between them is in the error, and liftoff reaches the last rest.
        let dip = |t: f64| match t {
            t if t < 0.15 => -20.0,
            t if (0.25..2.5).contains(&t) => -30.0,
            _ => 0.0,
        };
        let got = read(&logged(10.0, &dip));
        assert_eq!(got.pad_altitude_m, Some(-30.0));
        assert!(
            (got.pad_bound_m.unwrap() - 30.0).abs() < 1e-9,
            "{:?}",
            got.pad_bound_m
        );
        let liftoff = got.liftoff.value().unwrap();
        assert!(
            (liftoff.time_s - 10.0).abs() <= liftoff.bound_s,
            "{liftoff:?}"
        );
        // A pad long enough with its first three samples and too short without them: its error is the
        // larger, the one without. By hand, with none of the climb in the filter's windows: 1.3 s of the pad
        // and 0.2 s of the climb are left, so the middle sample may be 0.03 s into the climb, and 2 m for the noise.
        let short = above_sea(&logged(1.6, &|_| 0.0));
        let whole = track(&short).unwrap();
        let rise = 2.0 * (LIFTOFF_ALLOWANCE_M + whole.step_m);
        let error_m = |heights: Vec<f64>| {
            let filter = (half_window(0.1), 0.1);
            place_start(&whole.time_s, heights, false, filter, rise)
                .unwrap()
                .level_error_m
        };
        let mut later = whole.height_m.clone();
        later[..FIRST_SAMPLES].fill(f64::NAN);
        let (with_m, without_m) = (error_m(whole.height_m.clone()), error_m(later));
        assert!(with_m < 1e-9 && without_m > 2.0, "{with_m} {without_m}");
        let got = read(&short).pad_bound_m.unwrap();
        assert!((got - without_m).abs() < 1e-9, "{got} {without_m}");
        // A pad longer than a coast spends about its top is one before a low hop: 5 m off the logger's
        // zero for 3 s, before a hop of 6 m in steps of a foot. Before a shorter one the stay may be a coast's.
        let low_hop = |pad_s: f64| {
            let (hop, down) = hop(6.0, pad_s, 1.0);
            let feet = move |h: f64| {
                (h / crate::perfectflite::FOOT_M).round() * crate::perfectflite::FOOT_M
            };
            read(&log(down + 5.0, move |t| feet(5.0 + hop(t))))
        };
        let long = low_hop(3.0);
        assert!(
            (long.pad_altitude_m.unwrap() - 5.0).abs() < 0.16,
            "{:?}",
            long.pad_altitude_m
        );
        let apogee = long.apogee.value().unwrap();
        assert!((apogee.height_m - 6.0).abs() < 0.4, "{apogee:?}");
        assert_eq!(low_hop(1.6).pad_altitude_m, Some(0.0));
    }

    /// The top speed read with a log's first samples stands as far as the climb without them bears it
    /// out: further apart than the later reading's bound it is withheld, and nearer its bound reaches
    /// as far as the later one's (#1103).
    #[test]
    fn a_top_speed_is_borne_out_without_the_first_samples() {
        let (flight, down) = hop(300.0, 3.0, 1.0);
        let read = read(&log(down + 3.0, flight)).max_speed;
        let speed = *read.value().unwrap();
        let slower = |by_m_s: f64| {
            Reading::Read(MaxSpeed {
                speed_m_s: speed.speed_m_s - by_m_s,
                ..speed
            })
        };
        let borne_out =
            |later| super::borne_out(&read, later, Reason::ShortPad, "some are left out");
        let near = borne_out(slower(0.9 * speed.bound_m_s));
        let near = near.value().unwrap();
        assert_eq!(near.speed_m_s, speed.speed_m_s);
        assert!((near.bound_m_s - 1.9 * speed.bound_m_s).abs() < 1e-9);
        let far = borne_out(slower(1.1 * speed.bound_m_s));
        assert_eq!(far.reason(), Some(Reason::ShortPad));
        let gone = borne_out(Reading::withheld(Reason::TrackGap, ""));
        assert_eq!(gone.reason(), Some(Reason::TrackGap));
    }

    /// When the filter reads a sample, and how far off it puts a climb there, against the medians worked
    /// out by hand: at a log's start, inside it, and next to a gap, at 0.5 and 2 s between samples.
    #[test]
    fn the_filter_is_seen_where_its_windows_are() {
        let a = LIFTOFF_ACCELERATION_M_S2;
        for dt in [0.5, 2.0] {
            let half = half_window(dt);
            let time: Vec<f64> = (0_u32..40).map(|k| 7.0 + f64::from(k) * dt).collect();
            let heights = vec![0.0; time.len()];
            let filter = (half, dt);
            let count = f64::from(u32::try_from(half).unwrap());
            // The first window holds `half + 1` samples: its middle, and the mean of two if it's even.
            let (seen_s, above_m) = seen_by_the_filter(&time, &heights, 0, filter, &[]);
            assert!((seen_s - (7.0 + 0.5 * count * dt)).abs() < 1e-9, "{seen_s}");
            let even = (half + 1).is_multiple_of(2);
            let by_hand_m = if even { a * dt * dt / 8.0 } else { 0.0 };
            assert!((above_m - by_hand_m).abs() < 1e-9, "{above_m} {by_hand_m}");
            let (seen_s, above_m) = seen_by_the_filter(&time, &heights, 20, filter, &[]);
            assert!((seen_s - time[20]).abs() < 1e-9 && above_m.abs() < 1e-9);
            // Before a gap, the line is read at the sample, below a climb that bends up.
            let mut after = time.clone();
            for t in &mut after[21..] {
                *t += 30.0;
            }
            let gap = Gap {
                before: 20,
                after: 21,
                from_s: after[20],
                to_s: after[21],
                hides: gaps::Hides::Lost,
            };
            let (seen_s, above_m) = seen_by_the_filter(&after, &heights, 20, filter, &[gap]);
            assert!((seen_s - after[20]).abs() < 1e-9, "{seen_s}");
            assert!(above_m < 0.0, "{above_m}");
            // So a stay that ends there hides that much more of the climb.
            let stay = Stay::new(&after, &heights, 10..21, filter, &[gap]).unwrap();
            assert!((stay.bend_m + above_m).abs() < 1e-9, "{above_m}");
            // The rows it looks at are enough: the whole log filtered says the same.
            let clock: Vec<f64> = after.iter().map(|t| t - 7.0).collect();
            for k in 0..after.len() {
                let whole = gaps::median_between(&after, &clock, filter, &[gap])[k];
                let (seen_s, _) = seen_by_the_filter(&after, &heights, k, filter, &[gap]);
                assert!((seen_s - 7.0 - whole).abs() < 1e-9, "{k}: {seen_s} {whole}");
            }
        }
    }

    /// A time's 90% interval holds the pad's error whole, beside its shares of the rest of the bound, and reaches
    /// what a drift or the log's first samples add.
    #[test]
    fn a_times_interval_holds_the_pads_error_whole() {
        let of = |pad_s: f64, reach_s: Option<(f64, f64)>| {
            let fitted = Fitted {
                own_bound_s: 1.0,
                pad_s,
                reach_s,
            };
            let (_, stated) =
                Beside::interval(interval::LIFTOFF_SHARES, 10.0, &fitted, (&[], None));
            stated.unwrap()
        };
        let (still, lifted) = (of(0.0, None), of(0.3, None));
        assert!((still.low - lifted.low - 0.3).abs() < 1e-12, "{lifted:?}");
        assert!((lifted.high - still.high - 0.3).abs() < 1e-12, "{lifted:?}");
        let further = of(0.3, Some((2.0, 3.0)));
        assert!((further.low - 8.0).abs() < 1e-12, "{further:?}");
        assert!((further.high - 13.0).abs() < 1e-12, "{further:?}");
    }

    /// A noisy pad sampled slowly is still a pad: its first samples wobble by more than a meter,
    /// which the pad's start doesn't take for a climb, as a 1 m rise from the first sample did.
    #[test]
    fn a_noisy_slow_pad_is_still_a_pad() {
        let wobble = [
            -0.19, -2.42, -0.06, -1.71, -0.9, -1.3, -0.4, -2.0, -1.1, -0.7,
        ];
        let mut noisy = log_every(0.2, 40.0, |t| flight(10.0)(t - 2.0));
        for (height, noise) in noisy.altitude_m.iter_mut().zip(wobble.iter().cycle()) {
            *height += noise;
        }
        let read = read(&noisy);
        let liftoff = read.liftoff.value().unwrap();
        assert!(
            (liftoff.time_s - 3.0).abs() <= liftoff.bound_s,
            "{} within {}",
            liftoff.time_s,
            liftoff.bound_s
        );
        let pad = read.pad_altitude_m.unwrap();
        assert!((-2.42..=-0.06).contains(&pad), "{pad}");
    }

    /// Two takes of one track, by two steps: what either withholds is withheld, what either calls a floor is one, and else
    /// the bound is the wider and the interval holds both. It is the same whichever comes first.
    #[test]
    fn two_takes_leave_what_both_bear_out() {
        let one = read(&log(30.0, flight(10.0)));
        assert_eq!(one.clone().and(one.clone()), one);
        let gone = |what: &str| Withheld {
            reason: Reason::TrackGap,
            detail: what.to_owned(),
        };
        let mut other = one.clone();
        other.liftoff = Reading::Withheld(gone("liftoff"));
        other.pad_s = None;
        let Reading::Read(apogee) = &mut other.apogee else {
            panic!("the test flight reads whole");
        };
        apogee.time_after_liftoff_s = None;
        apogee.bound_m += 5.0;
        apogee.height_interval_m.as_mut().unwrap().high += 5.0;
        let Reading::Read(speed) = &mut other.max_speed else {
            panic!("the test flight reads whole");
        };
        speed.bound_m_s += 1.0;
        (speed.is_floor, speed.interval_m_s) = (true, None);
        for both in [
            one.clone().and(other.clone()),
            other.clone().and(one.clone()),
        ] {
            assert_eq!(both.liftoff, other.liftoff);
            assert_eq!(both.pad_s, None);
            assert_eq!(both.apogee, other.apogee);
            assert_eq!(both.max_speed, other.max_speed);
            assert_eq!(both.landing, one.landing);
        }
        let Reading::Read(speed) = &mut other.max_speed else {
            panic!("the test flight reads whole");
        };
        speed.speed_m_s += 2.0;
        for both in [one.clone().and(other.clone()), other.and(one.clone())] {
            assert_eq!(both.max_speed.reason(), Some(Reason::TrackGap));
        }
        // Either way round, each wider bound stands.
        let mut wide = one.clone();
        let (
            Reading::Read(liftoff),
            Reading::Read(landing),
            Reading::Read(flight_time),
            Reading::Read(main),
        ) = (
            &mut wide.liftoff,
            &mut wide.landing,
            &mut wide.flight_time,
            &mut wide.main_descent,
        )
        else {
            panic!("the test flight reads whole");
        };
        liftoff.bound_s += 1.0;
        landing.mean_descent_rate_bound_m_s += 1.0;
        flight_time.bound_s += 1.0;
        main.bound_m_s += 1.0;
        assert_eq!(one.clone().and(wide.clone()), wide);
        assert_eq!(wide.clone().and(one), wide);
    }

    /// A pad under the logger's own zero is part of the climb: a flight logged 1.5 m lower has the same apogee.
    #[test]
    fn a_pad_under_the_loggers_zero_counts_in_the_climb() {
        let right = log(30.0, flight(10.0));
        let mut lower = right.clone();
        for height in &mut lower.altitude_m {
            *height -= 1.5;
        }
        let (right, lower) = (read(&right), read(&lower));
        let height_m = |read: &Readings| read.apogee.value().unwrap().height_m;
        assert!((lower.pad_altitude_m.unwrap() + 1.5).abs() < 1e-6);
        let apart = height_m(&right) - height_m(&lower);
        assert!(apart.abs() < 1e-6, "{apart} m apart");
    }

    /// #646, both ways: a mapped altitude above sea level is refused as starting off the pad,
    /// and a millisecond clock read as seconds as sampled too slowly, or, from a logger fast
    /// enough to pass that, as slower than a coast; the same flights in their right units read.
    #[test]
    fn a_track_in_the_wrong_unit_is_refused() {
        let right = log(30.0, flight(10.0));
        assert!(read(&right).apogee.value().is_some());
        let mut msl = right.clone();
        msl.format = LogFormat::GenericTable;
        for height in &mut msl.altitude_m {
            *height += 1188.7;
        }
        let readings = read(&msl);
        assert_eq!(readings.apogee.reason(), Some(Reason::StartsOffThePad));
        let detail = match &readings.apogee {
            Reading::Withheld(withheld) => withheld.detail.clone(),
            Reading::Read(_) => String::new(),
        };
        assert!(detail.contains("above sea level"), "{detail}");
        // At the edge of a zero's hour of weather: just inside it reads, from the pad; just
        // outside, refused. A reader's altitude is above the pad by its format, so the same offset
        // in a PerfectFlite's log reads.
        let offset = |format: LogFormat, by: f64| {
            let mut moved = right.clone();
            moved.format = format;
            for height in &mut moved.altitude_m {
                *height += by;
            }
            read(&moved)
        };
        let inside = offset(LogFormat::GenericTable, PAD_ZERO_M - 0.01);
        assert_eq!(inside.pad_altitude_m, Some(PAD_ZERO_M - 0.01));
        assert!(inside.apogee.value().is_some());
        let outside = offset(LogFormat::GenericTable, PAD_ZERO_M + 0.01);
        assert_eq!(outside.apogee.reason(), Some(Reason::StartsOffThePad));
        assert_eq!(outside.liftoff.reason(), Some(Reason::StartsOffThePad));
        let reader = offset(LogFormat::PerfectFlitePf2, PAD_ZERO_M + 0.01);
        assert!(reader.apogee.value().is_some());
        assert!(reader.liftoff.value().is_some());
        // A channel's column says the same: above the ground, refused; above sea level, read
        // from its pad.
        let agl = as_channel(&right, Quantity::AltitudeAboveGround, |h| h + 1188.7);
        assert_eq!(read(&agl).apogee.reason(), Some(Reason::StartsOffThePad));
        let msl = read(&as_channel(&right, Quantity::AltitudeMsl, |h| h + 1188.7));
        assert!((msl.pad_altitude_m.unwrap() - 1188.7).abs() < 1e-9);
        assert!(msl.apogee.value().is_some());

        // 20 Hz in milliseconds read as seconds: samples 50 s apart.
        let mut millis = right.clone();
        for time in &mut millis.time_s {
            *time *= 1000.0;
        }
        assert_eq!(
            read(&millis).apogee.reason(),
            Some(Reason::SampledTooSlowly)
        );
        // 500 Hz, the fastest the readings take, so 2 s apart when misread, the slowest they
        // take: the climb takes 1,000 times as long, and loses nothing in the last 4 s before its
        // top.
        let fast = log_every(MIN_INTERVAL_S, 30.0, flight(10.0));
        assert!(read(&fast).apogee.value().is_some());
        let mut fast_millis = fast;
        for (index, time) in fast_millis.time_s.iter_mut().enumerate() {
            *time = f64::from(u32::try_from(index).unwrap()) * 2.0;
        }
        let readings = read(&fast_millis);
        assert_eq!(readings.apogee.reason(), Some(Reason::SlowerThanFreeCoast));
        assert_eq!(readings.liftoff.reason(), Some(Reason::SlowerThanFreeCoast));
    }

    /// A track whose step is coarser than the bounds were checked at is withheld, at the edge.
    #[test]
    fn a_coarse_step_is_withheld() {
        // The flight ten times as high and √10 times as long, so it coasts at gravity still.
        let stepped = |step: f64| {
            let tall = |t: f64| 10.0 * flight(10.0)(t / 10f64.sqrt());
            let mut log = log(60.0, |t| (tall(t) / step).round() * step);
            log.format = LogFormat::GenericTable;
            read(&log)
        };
        assert!(stepped(MAX_STEP_M).apogee.value().is_some());
        assert_eq!(
            stepped(MAX_STEP_M * 1.01).apogee.reason(),
            Some(Reason::StepTooCoarse)
        );
    }

    /// A clock faster than the bounds were checked at is withheld whole, saying so, at the edge:
    /// 500 samples a second, and a part in a thousand faster, reads; 800 a second, as one sample
    /// log's is, and two parts in a thousand faster than 500, don't.
    #[test]
    fn a_clock_too_fine_for_the_window_is_withheld() {
        let with_interval = |interval: f64| {
            let mut log = log(30.0, flight(10.0));
            for (index, time) in log.time_s.iter_mut().enumerate() {
                *time = f64::from(u32::try_from(index).unwrap()) * interval;
            }
            read(&log)
        };
        for interval in [1e-30, 1e-6, 0.001_25, MIN_INTERVAL_S * (1.0 - 2e-3)] {
            let read = with_interval(interval);
            assert_eq!(
                read.apogee.reason(),
                Some(Reason::SampledTooFast),
                "{interval}"
            );
            assert_eq!(read.landing.reason(), Some(Reason::SampledTooFast));
            assert_eq!(read.sample_interval_s.map(|s| s > 0.0), Some(true));
        }
        for interval in [MIN_INTERVAL_S, MIN_INTERVAL_S * (1.0 - 5e-4)] {
            let read = with_interval(interval);
            assert_ne!(
                read.apogee.reason(),
                Some(Reason::SampledTooFast),
                "{interval}"
            );
            let window_s = read.median_window_s.unwrap();
            assert!((window_s - 0.3).abs() < 1e-3, "{window_s}");
        }
    }

    /// The window's half-width at a rounding tie doesn't turn on the interval's last bit.
    #[test]
    fn the_window_settles_ties_upwards() {
        assert_eq!(half_window(0.05), 3);
        for interval in [0.1, 0.1 + 1e-15, 0.1 - 1e-15, 0.2 - 0.1] {
            assert_eq!(half_window(interval), 2, "{interval}");
        }
        assert_eq!(half_window(1.0), 1);
        assert!((peak_bound_m(3, 0.05) - 0.076_614).abs() < 1e-6);
    }

    /// The constants worked out from others say so.
    #[test]
    fn derived_constants_follow_their_formulas() {
        let sound = (1.4 * 287.05 * (216.65 - AIR_TEMPERATURE_SPREAD_K)).sqrt();
        assert!((TRANSONIC_SPEED_M_S - TRANSONIC_MACH * sound).abs() < 1e-9);
        assert!((TEMPERATURE_SHARE - 0.069_236).abs() < 1e-6);
    }

    /// The barometer's gain share is the gain at the pad and grows as `(e^x − 1)/x`, its slope as
    /// `e^x`, `x` the height over 6,341.6 m (#1741); a reading's bounds take them, not the flat
    /// gain, which the synthetic MS5607 passes 9 km up.
    #[test]
    fn the_barometers_gain_share_grows_with_the_height() {
        assert!((BAROMETER_SCALE_HEIGHT_M - 6_341.6).abs() < 0.1);
        assert_eq!(
            barometer_gain_share(0.0).to_bits(),
            BAROMETER_GAIN.to_bits()
        );
        assert_eq!(
            barometer_gain_slope(0.0).to_bits(),
            BAROMETER_GAIN.to_bits()
        );
        let e = std::f64::consts::E;
        let one = BAROMETER_SCALE_HEIGHT_M;
        assert!((barometer_gain_share(one) - BAROMETER_GAIN * (e - 1.0)).abs() < 1e-15);
        assert!((barometer_gain_slope(one) - BAROMETER_GAIN * e).abs() < 1e-15);
        // Below the pad, as above it; and near it, the limit without a jump.
        assert_eq!(barometer_gain_share(-one), barometer_gain_share(one));
        assert!((barometer_gain_share(1e-9) - BAROMETER_GAIN).abs() < 1e-15);
        // A height that isn't a number reads no share, as the slope does; an infinite one an
        // infinite share.
        assert!(barometer_gain_share(f64::NAN).is_nan() && barometer_gain_slope(f64::NAN).is_nan());
        assert_eq!(barometer_gain_share(f64::INFINITY), f64::INFINITY);
        let mut last = (BAROMETER_GAIN, BAROMETER_GAIN);
        for k in 1..=200 {
            let h = 100.0 * f64::from(k);
            let (share, slope) = (barometer_gain_share(h), barometer_gain_slope(h));
            assert!(share > last.0 && slope > last.1 && slope > share, "{h}");
            last = (share, slope);
        }
    }

    proptest::proptest! {
        /// The median's peak bound holds wherever the true peak falls between samples, at any
        /// half-width, and the median never reads above the peak.
        #[test]
        fn the_peak_bound_holds(phase in 0.0..1.0_f64, half in 1_usize..7, dt in 0.01..0.2_f64) {
            let trace: Vec<f64> = (-60..=60)
                .map(|i| {
                    let t = (f64::from(i) - phase) * dt;
                    -0.5 * STANDARD_GRAVITY_MPS2 * t * t
                })
                .collect();
            let top = running_median(&trace, half)
                .into_iter()
                .fold(f64::NEG_INFINITY, f64::max);
            proptest::prop_assert!(top <= 0.0);
            proptest::prop_assert!(-top <= peak_bound_m(half, dt) * (1.0 + 1e-12));
        }
    }

    /// A coast doesn't fall and rise again, and nothing falls from its top faster than gravity
    /// pulls it: a transient that stands above the coast's top, as a charge's does, holds the
    /// apogee, the top speed and landing back, by name; liftoff is read. A step 20 m above the
    /// top, 0.6 s wide, 0.3 s after apogee, before the track has fallen past twice its noise and
    /// step (6.6 m), falls 29.0 m from its top in a sample, where a body at rest there falls at
    /// most 20.9 m past the median's window and the noise; a climb at 12 m/s from 10 m below the
    /// top to 26 m above it, then down at 10 m/s, falls no faster than that, but follows a fall of
    /// 8.9 m. Each is caught by its own rule, and the same flight with neither reads its apogee at
    /// the coast's top.
    #[test]
    fn a_transient_top_is_withheld() {
        let g = STANDARD_GRAVITY_MPS2;
        let plain = read(&log(30.0, flight(10.0)));
        let apogee = plain.apogee.value().unwrap();
        assert!((apogee.time_s - 6.0).abs() <= apogee.time_bound_s);

        fn by<T: std::fmt::Debug>(reading: &Reading<T>, rule: &str) {
            let Reading::Withheld(withheld) = reading else {
                panic!("{reading:?}");
            };
            assert_eq!(withheld.reason, Reason::DisturbedTop);
            assert!(withheld.detail.contains(rule), "{}", withheld.detail);
        }
        let withheld = |read: &Readings, rule: &str| {
            assert!(read.liftoff.value().is_some());
            by(&read.apogee, rule);
            by(&read.max_speed, rule);
            by(&read.landing, rule);
        };
        let stepped = |t: f64| {
            if (6.3..6.9).contains(&t) {
                10.0 * g + 20.0
            } else {
                flight(10.0)(t)
            }
        };
        withheld(&read(&log(30.0, stepped)), "a body at rest there can fall");
        let returning = |t: f64| {
            if t < 7.0 {
                flight(10.0)(t)
            } else if t < 10.0 {
                10.0 * g - 10.0 + 12.0 * (t - 7.0)
            } else {
                (10.0 * g + 26.0 - 10.0 * (t - 10.0)).max(0.0)
            }
        };
        withheld(&read(&log(30.0, returning)), "then climbs to its top");
    }

    /// A top that is the vehicle's is read, whichever half of a spike follows it. A parachute open
    /// before apogee slows the climb into the top, not the fall from it: a coast that opens its
    /// chute at 40 m/s and stops at 40 m/s² climbs 20 m in its last second, more than a coast
    /// slowing at twice gravity could, then falls at gravity to 8 m/s. A charge that lifts the
    /// bay's pressure at the top drops the track after the coast's own climb: 50 m for half a
    /// second from 0.4 s after the top.
    #[test]
    fn a_top_that_isnt_a_spike_is_read() {
        let g = STANDARD_GRAVITY_MPS2;
        // Off the pad at 1 s at 40 m/s² for 3 s (180 m, 120 m/s), a vacuum coast to 40 m/s, then
        // 40 m/s² to the top 20 m higher, and down at gravity to 8 m/s.
        let coast_s = 80.0 / g;
        let opened_m = 180.0 + 120.0 * coast_s - 0.5 * g * coast_s * coast_s;
        let (top_s, top_m) = (4.0 + coast_s + 1.0, opened_m + 20.0);
        let chuted = move |t: f64| {
            if t <= 1.0 {
                0.0
            } else if t < 4.0 {
                20.0 * (t - 1.0).powi(2)
            } else if t < 4.0 + coast_s {
                let c = t - 4.0;
                180.0 + 120.0 * c - 0.5 * g * c * c
            } else if t < top_s {
                let c = top_s - t;
                top_m - 20.0 * c * c
            } else {
                let d = t - top_s;
                let speeding = (8.0 / g).min(d);
                (top_m - 0.5 * g * speeding * speeding - 8.0 * (d - speeding)).max(0.0)
            }
        };
        let chute = read(&log(140.0, chuted));
        let apogee = chute.apogee.value().unwrap();
        assert!(
            (apogee.height_m - top_m).abs() <= apogee.bound_m,
            "{apogee:?}"
        );
        assert!(
            (apogee.time_s - top_s).abs() <= apogee.time_bound_s,
            "{apogee:?}"
        );
        assert!(chute.landing.value().is_some(), "{:?}", chute.landing);

        let charged = read(&log(30.0, |t| {
            let dropped = if (6.4..6.9).contains(&t) { 50.0 } else { 0.0 };
            flight(10.0)(t) - dropped
        }));
        let apogee = charged.apogee.value().unwrap();
        assert!(
            (apogee.height_m - 10.0 * g).abs() <= apogee.bound_m,
            "{apogee:?}"
        );
        assert!(
            (apogee.time_s - 6.0).abs() <= apogee.time_bound_s,
            "{apogee:?}"
        );
    }

    /// A charge's transient, in the shapes of two public logs whose licenses keep them out of
    /// the repository, with invented numbers: a telemetry logger that sends a sample a second on
    /// the pad and after its charge and ten a second between, its charge at the top of a 914 m
    /// coast, then one sample 130 m under the top and the next 150 m over it, reads the coast's
    /// top, the spike taken out by the median; a breakup that reads a climb to 40% over the
    /// coast's top within a second, mid-coast, and back in half a second, is withheld by name: it
    /// falls 50.0 m in a sample from its top, where a body at rest there falls at most 13.6 m.
    #[test]
    fn a_charges_transient_reads_the_coast_or_is_withheld() {
        let g = STANDARD_GRAVITY_MPS2;
        // Off the pad at 300 s at 40 m/s² for 3 s (180 m, 120 m/s), a vacuum coast to the top
        // at 315.23 s (913.9 m), then down at 30 m/s.
        let (top_s, top_m) = (303.0 + 120.0 / g, 180.0 + 120.0 * 120.0 / (2.0 * g));
        let flight = move |t: f64| {
            if t <= 300.0 {
                0.0
            } else if t < 303.0 {
                20.0 * (t - 300.0).powi(2)
            } else if t < top_s {
                let c = t - 303.0;
                180.0 + 120.0 * c - 0.5 * g * c * c
            } else {
                (top_m - 30.0 * (t - top_s)).max(0.0)
            }
        };
        let made = |time_s: Vec<f64>, height: &dyn Fn(usize, f64) -> f64| {
            let mut made = log_every(1.0, 0.0, |_| 0.0);
            made.altitude_m = time_s
                .iter()
                .enumerate()
                .map(|(i, t)| height(i, *t))
                .collect();
            made.time_s = time_s;
            made
        };

        let mut time_s: Vec<f64> = (0..=300).map(f64::from).collect();
        time_s.extend((1..=153).map(|k| 300.0 + 0.1 * f64::from(k)));
        let charge = time_s.len();
        time_s.extend((1..=37).map(|k| 315.3 + f64::from(k)));
        let telemetry = read(&made(time_s, &|i, t| match i.checked_sub(charge) {
            Some(0) => top_m - 130.0,
            Some(1) => top_m + 150.0,
            _ => flight(t),
        }));
        let apogee = telemetry.apogee.value().unwrap();
        assert!(
            (apogee.height_m - top_m).abs() <= apogee.bound_m,
            "{apogee:?}"
        );
        assert!(
            (apogee.time_s - top_s).abs() <= apogee.time_bound_s,
            "{apogee:?}"
        );

        let time_s: Vec<f64> = (0..=1200).map(|k| 295.0 + 0.05 * f64::from(k)).collect();
        let breakup = read(&made(time_s, &|_, t| {
            let over = 1.4 * top_m - flight(308.0);
            let lift = if (308.0..309.0).contains(&t) {
                over * (t - 308.0)
            } else if (309.0..309.5).contains(&t) {
                over * (1.0 - 2.0 * (t - 309.0))
            } else {
                0.0
            };
            flight(t) + lift
        }));
        assert!(breakup.liftoff.value().is_some());
        for reason in [
            breakup.apogee.reason(),
            breakup.max_speed.reason(),
            breakup.landing.reason(),
        ] {
            assert_eq!(reason, Some(Reason::DisturbedTop));
        }
    }

    /// The top speed's guards, each on its own.
    #[test]
    fn a_top_speed_is_refused_by_name() {
        let g = STANDARD_GRAVITY_MPS2;
        // A climb at `a` m/s² for 3 s from 1 s, then a vacuum coast and a 30 m/s descent.
        let boost = |a: f64| {
            move |t: f64| {
                let v = a * 3.0;
                let coast = v / g;
                let top = 4.5 * a + 0.5 * v * coast;
                if t <= 1.0 {
                    0.0
                } else if t < 4.0 {
                    0.5 * a * (t - 1.0).powi(2)
                } else if t < 4.0 + coast {
                    let c = t - 4.0;
                    4.5 * a + v * c - 0.5 * g * c * c
                } else {
                    (top - 30.0 * (t - 4.0 - coast)).max(0.0)
                }
            }
        };
        // 3 s at 70 m/s² is 210 m/s, under the transonic mark; at 80 m/s², 240 m/s, over it.
        let below = read(&log(300.0, boost(70.0)));
        let speed = below.max_speed.value().unwrap();
        assert!((speed.speed_m_s - 210.0).abs() <= speed.bound_m_s);
        assert!(speed.speed_m_s < TRANSONIC_SPEED_M_S);
        let over = read(&log(300.0, boost(80.0)));
        assert_eq!(over.max_speed.reason(), Some(Reason::Transonic));
        assert!(over.apogee.value().is_some());
        // 1,400 m/s² for 3 s: implausible, refused ahead of the transonic mark.
        let absurd = read(&log(2000.0, boost(1400.0)));
        assert_eq!(absurd.max_speed.reason(), Some(Reason::ImplausibleSpeed));
        // A 60 m dip in the coast 4.4 s before the top, down and back at 200 m/s, where the
        // coast climbs at 43 m/s: the climb's speed swings past −42 m/s, 20% of its top.
        let dipped = read(&log(300.0, |t| {
            let dip = if (21.0..21.3).contains(&t) {
                200.0 * (t - 21.0)
            } else if (21.3..21.6).contains(&t) {
                200.0 * (21.6 - t)
            } else {
                0.0
            };
            boost(70.0)(t) - dip
        }));
        assert_eq!(dipped.max_speed.reason(), Some(Reason::NoisySpeed));
        // Logged at 10 Hz the 0.5 s fit has 5 or 6 samples; at 8 Hz 5; at 7.7 Hz, too few.
        let slow = |dt: f64| read(&log_every(dt, 30.0, flight(10.0))).max_speed;
        assert!(slow(0.1).value().is_some());
        assert!(slow(0.125).value().is_some());
        assert_eq!(slow(0.13).reason(), Some(Reason::SampledTooSlowly));
    }

    /// The slow stretch by a track's top is told by as many steps as the climb writes in 0.3 s, six at 20 samples a second. So
    /// five rows close together among the slow ones, before a swing that holds the top, don't hide where it starts. Told by three
    /// steps, it would start at those rows, 3 s late.
    #[test]
    fn a_slow_stretch_starts_before_its_close_rows() {
        // A coast from 98 m/s that ends at 10 s and 490 m, slowing from 20 samples a second to 2 at 10.2 s.
        let mut time: Vec<f64> = (0..=204).map(|k| f64::from(k) * 0.05).collect();
        let slows_at = time.len() - 1;
        let slow_s = |k: i32| 10.2 + 0.5 * f64::from(k);
        time.extend((1..=6).map(slow_s));
        time.extend((1..=5).map(|k| slow_s(6) + 0.04 * f64::from(k)));
        time.extend((7..=30).map(slow_s));
        let height_m = |t: f64| {
            let coast_m = 490.0 - 0.5 * STANDARD_GRAVITY_MPS2 * (t - 10.0).powi(2);
            // A swing of 400 m to its peak at 14.2 s, from a fall at 15 m/s.
            let swing_m = 400.0 * (1.0 - (t - 14.2).abs() / 1.1).max(0.0);
            if t < 11.0 {
                coast_m
            } else {
                485.0 - 15.0 * (t - 11.0) + swing_m
            }
        };
        let track: Vec<f64> = time.iter().map(|&t| height_m(t)).collect();
        let top = time.iter().position(|&t| (t - 14.2).abs() < 1e-9).unwrap();
        assert!(track.iter().all(|&m| m <= track[top]));
        let past = past_its_coast(
            &time,
            &track,
            (0, 1),
            (top, top),
            (14.2, track[top]),
            (5.0, 1.0),
        )
        .unwrap();
        assert_eq!(past.slows_at, slows_at);
        // The coast it shows ends where it did, a little over, as each fit's speed is a window's mean.
        assert!((past.coast_m - 490.0).abs() < 1.0, "{}", past.coast_m);
        assert!((past.latest_s - 10.0).abs() < 0.1, "{}", past.latest_s);
    }

    /// An Eggtimer climbs at 20 samples a second and descends at 2, so on a long descent most of its log's are
    /// half a second apart. Its top speed is read from the climb, whose rate is what it needs.
    #[test]
    fn a_slow_descent_costs_no_top_speed() {
        // 50 m/s² for 1.5 s, a coast at gravity to 343 m, then 2 m/s to the ground.
        let every = log(200.0, |t| {
            let (g, t) = (STANDARD_GRAVITY_MPS2, t - 1.0);
            let coast_s = 75.0 / g;
            if t <= 0.0 {
                0.0
            } else if t < 1.5 {
                25.0 * t * t
            } else if t < 1.5 + coast_s {
                56.25 + 75.0 * (t - 1.5) - 0.5 * g * (t - 1.5).powi(2)
            } else {
                (56.25 + 37.5 * coast_s - 2.0 * (t - 1.5 - coast_s)).max(0.0)
            }
        });
        let whole = read(&every);
        let top = whole.apogee.value().unwrap();
        let mut slowing = every.clone();
        let kept: Vec<usize> = (0..every.time_s.len())
            .filter(|&k| every.time_s[k] <= top.time_s || k % 10 == 0)
            .collect();
        slowing.time_s = kept.iter().map(|&k| every.time_s[k]).collect();
        slowing.altitude_m = kept.iter().map(|&k| every.altitude_m[k]).collect();
        let slowed = read(&slowing);
        assert!((slowed.sample_interval_s.unwrap() - 0.5).abs() < 1e-9);
        let speed = slowed.max_speed.value().unwrap();
        let apart = speed.speed_m_s - whole.max_speed.value().unwrap().speed_m_s;
        assert!(apart.abs() < 1.0, "{apart}");
        // One that climbs at 2 a second too has none.
        let mut slow = every.clone();
        slow.time_s = every.time_s.iter().copied().step_by(10).collect();
        slow.altitude_m = every.altitude_m.iter().copied().step_by(10).collect();
        assert_eq!(
            read(&slow).max_speed.reason(),
            Some(Reason::SampledTooSlowly)
        );
    }

    /// `ALL` is built from the enum's own list, so it can't miss a variant; each is listed once,
    /// with its own code.
    #[test]
    fn all_lists_every_variant_once() {
        fn codes<T: Serialize>(all: &[T]) -> (usize, usize) {
            let mut codes: Vec<String> = all
                .iter()
                .map(|value| serde_json::json!(value).to_string())
                .collect();
            let listed = codes.len();
            codes.sort();
            codes.dedup();
            (listed, codes.len())
        }
        assert_eq!(codes(Reason::ALL), (31, 31));
        assert_eq!(codes(Source::ALL), (5, 5));
        assert_eq!(codes(Provenance::ALL), (3, 3));
        assert_eq!(codes(Method::ALL), (9, 9));
        assert_eq!(codes(Gravity::ALL), (2, 2));
        assert_eq!(codes(GravityBy::ALL), (3, 3));
        assert_eq!(codes(Clip::ALL), (2, 2));
    }

    /// Serialized, a reading carries its status beside its fields.
    #[test]
    fn a_reading_serializes_with_its_status() {
        let read = read(&log(30.0, flight(10.0)));
        let json = serde_json::to_value(&read).unwrap();
        assert_eq!(json["apogee"]["status"], "read");
        assert_eq!(json["apogee"]["source"], "barometer");
        assert_eq!(json["apogee"]["provenance"], "measured");
        assert_eq!(json["max_speed"]["provenance"], "derived");
        assert_eq!(json["max_acceleration"]["status"], "withheld");
        assert_eq!(json["max_acceleration"]["reason"], "no_accelerometer");
        let back: Readings = serde_json::from_value(json).unwrap();
        assert_eq!(back, read);
    }

    /// A window of exactly [`slope_samples`] is read whole, every sample in the sums as a fit
    /// over them all takes them; one sample more is read at every second.
    #[test]
    fn a_window_of_the_cap_is_read_whole_and_one_more_is_not() {
        // Twice the steps at the fastest rate the readings were checked at, plus one.
        assert_eq!(slope_samples(SPEED_WINDOW_S), 501);
        assert_eq!(slope_samples(DESCENT_WINDOW_S), 1_001);
        assert_eq!(slope_samples(DESCENT_WINDOW_MAX_S), 10_001);
        let window_s = SPEED_WINDOW_S;
        let cap = slope_samples(window_s);
        let fit = |times: &[f64], heights: &[f64], center: usize| {
            let t0 = times[center];
            let count = times.len() as f64;
            let mean_t = times.iter().map(|t| t - t0).sum::<f64>() / count;
            let mean_h = heights.iter().sum::<f64>() / count;
            let (num, den) = times
                .iter()
                .zip(heights)
                .fold((0.0, 0.0), |(n, d), (t, h)| {
                    let dt = t - t0 - mean_t;
                    (n + dt * (h - mean_h), d + dt * dt)
                });
            num / den
        };
        for samples in [cap, cap + 1] {
            // All within the window, 0.9 of it end to end.
            let step = 0.9 * window_s / (samples - 1) as f64;
            let times: Vec<f64> = (0..samples).map(|k| 10.0 + step * k as f64).collect();
            let heights: Vec<f64> = times
                .iter()
                .enumerate()
                .map(|(k, t)| 40.0 * t + (k % 3) as f64)
                .collect();
            let center = samples / 2;
            let slope = slope_over(&times, &heights, center, window_s).unwrap();
            let whole = fit(&times, &heights, center);
            if samples == cap {
                assert_eq!(slope.to_bits(), whole.to_bits(), "{slope} against {whole}");
            } else {
                assert_ne!(slope.to_bits(), whole.to_bits(), "{slope}");
            }
        }
    }

    /// A burst of samples close together, which the median interval doesn't see, is read by a
    /// slope's fit at no more than [`slope_samples`] of them, for the top speed's window and the
    /// descent's alike, rather than every sample of the burst for each of them (#1250).
    #[test]
    fn a_burst_is_read_at_no_more_than_the_cap() {
        let burst: u32 = 1_000_000;
        let times: Vec<f64> = (0..500)
            .map(|k| 0.002 * f64::from(k))
            .chain((0..burst).map(|k| 1.0 + 0.4 * f64::from(k) / f64::from(burst)))
            .chain((0..500).map(|k| 1.4 + 0.002 * f64::from(k)))
            .collect();
        let center = 500 + 500_000;
        for window_s in [SPEED_WINDOW_S, DESCENT_WINDOW_S, DESCENT_WINDOW_MAX_S] {
            let cap = slope_samples(window_s);
            let read = slope_indices(&times, center, window_s).len();
            assert!(
                read <= cap && 2 * read >= cap,
                "{window_s} s: {read} of {cap}"
            );
        }
    }

    /// The landing's scan finds the sample the rule names, checking each candidate's span sample
    /// by sample, on tracks with gaps, dips and bursts.
    #[test]
    fn the_settled_scan_is_the_rule_written_out() {
        let rule = |heights: &[f64],
                    time: &[f64],
                    from: usize,
                    (mark, ceiling): (f64, f64),
                    span_s: f64| {
            let end = time[heights.iter().rposition(|h| h.is_finite())?];
            (from..heights.len()).find(|&index| {
                heights[index] < mark
                    && time[index] + span_s <= end
                    && heights[index..]
                        .iter()
                        .zip(&time[index..])
                        .take_while(|(_, t)| **t <= time[index] + span_s)
                        .all(|(h, _)| h.is_nan() || *h < ceiling)
            })
        };
        // A linear congruential generator, so the tracks are the same on every run.
        let mut state: u64 = 0x2545_f491_4f6c_dd1d;
        let mut next = move || {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            f64::from(u32::try_from(state >> 40).unwrap_or(0)) / f64::from(1_u32 << 24)
        };
        let mut found = 0;
        for _ in 0..2_000 {
            let n = 2 + (next() * 300.0) as usize;
            let mut t = 0.0;
            let (mut time, mut heights) = (Vec::new(), Vec::new());
            for _ in 0..n {
                t += if next() < 0.2 {
                    1e-4
                } else {
                    0.05 + 0.2 * next()
                };
                time.push(t);
                let u = next();
                heights.push(if u < 0.05 {
                    f64::NAN
                } else if u < 0.5 {
                    3.0 * next()
                } else {
                    12.0 * next()
                });
            }
            let from = (next() * n as f64) as usize;
            let span_s = 0.2 + 2.0 * next();
            let want = rule(&heights, &time, from, (2.0, 7.0), span_s);
            assert_eq!(
                first_settled(&heights, &time, from, (2.0, 7.0), span_s),
                want
            );
            found += usize::from(want.is_some());
        }
        assert!(found > 200, "{found}");
    }

    /// The step a slow log's few heights share, each worked out by hand: whole meters whose smallest gap is 9 m, a
    /// foot written in meters to two and to four decimals, 10 m steps two apart or more, and whole pascals from the
    /// pad up. A log that holds every level keeps its smallest gap, and heights on no step at all are given the
    /// finest split tried.
    #[test]
    fn few_heights_share_a_smaller_step_than_their_smallest_gap() {
        let feet = |feet: &[f64], decimals: i32| -> Vec<f64> {
            let tens = 10_f64.powi(decimals);
            let written = |f: &f64| (f * 0.3048 * tens).round() / tens;
            feet.iter().map(written).collect()
        };
        let few = [0.0, 57.0, 115.0, 65.0, 8.0, 0.0];
        for (values, gap, step) in [
            (
                vec![0.0, 20.0, 111.0, 143.0, 122.0, 94.0, 65.0, 37.0, 9.0],
                9.0,
                1.0,
            ),
            (feet(&few, 2), 2.44, 0.3048),
            (feet(&few, 4), 2.4384, 0.3048),
            (vec![0.0, 40.0, 110.0, 130.0, 60.0], 20.0, 10.0),
            (
                vec![101_325.0, 101_308.0, 98_310.0, 97_702.0, 97_733.0, 98_931.0],
                17.0,
                1.0,
            ),
            ((0..200).map(f64::from).collect(), 1.0, 1.0),
            (vec![0.0, 3.0, 6.0, 12.0], 3.0, 3.0),
        ] {
            let found = smallest_step(&values) * shared_part(&values);
            assert!((smallest_step(&values) - gap).abs() < 1e-9, "{values:?}");
            assert!(
                (found / step - 1.0).abs() < 0.01,
                "{found} of {step}: {values:?}"
            );
        }
        let off_any = [0.0, 17.2817, 34.1593, 141.4214, 271.8282, 314.1593];
        let found = smallest_step(&off_any) * shared_part(&off_any);
        assert!((found - 0.168_776).abs() < 1e-9, "{found}");
        // A pressure in steps of 108.6 Pa, a 10-bit converter's, gives heights 9.0 to 10.1 m apart up to 1,136 m, on no even
        // step. A log that holds them all keeps their smallest gap.
        let height_m = |p: f64| (1.0 - (p / 101_325.0).powf(0.190_263)) / 2.255_77e-5;
        let counted: Vec<f64> = (0..120_u32)
            .map(|k| height_m(101_325.0 - 108.6 * f64::from(k)))
            .collect();
        assert!((smallest_step(&counted) - 9.044).abs() < 0.001);
        assert!((shared_part(&counted) - 1.0).abs() < f64::EPSILON);
        // Whole meters 9 and then 17 apart, and so on, are 1.4 smallest gaps apart in the mean, and pass for levels where
        // there are 20 such gaps, not 19. At 9 and 20 apart they are 1.6 in the mean, and don't.
        let apart = |wide_m: f64, gaps: usize| -> Vec<f64> {
            let climbs = [9.0, wide_m].into_iter().cycle().take(gaps);
            let above = climbs.scan(0.0, |h, climb| {
                *h += climb;
                Some(*h)
            });
            std::iter::once(0.0).chain(above).collect()
        };
        for (wide_m, gaps, part) in [
            (17.0, 20, 1.0),
            (17.0, 19, 1.0 / 9.0),
            (20.0, 20, 1.0 / 9.0),
        ] {
            let found = shared_part(&apart(wide_m, gaps));
            assert!(
                (found - part).abs() < 1e-12,
                "{found} of {part}: {wide_m} m, {gaps}"
            );
        }
        // One height, or none, has no step to share.
        assert!((shared_part(&[5.0, 5.0]) - 1.0).abs() < f64::EPSILON);
        assert!((shared_part(&[f64::NAN]) - 1.0).abs() < f64::EPSILON);
    }

    /// Landing over a burst under the mark that rises past the ceiling at its end, as a descent's
    /// track might dip and recover, takes time in proportion to the burst, to within a binary
    /// search's logarithm: checking each candidate's span sample by sample, as `landing` did before
    /// [`first_settled`], took 47 s on this burst of 600,000 samples on a fast desktop, and grows
    /// as the square of the burst (#1250). The clock times `landing` alone, and nothing it reads
    /// reaches a result.
    #[test]
    #[allow(clippy::disallowed_types, reason = "the clock times landing alone")]
    fn landing_over_a_burst_is_not_walked_for_each_sample() {
        let burst: u32 = 600_000;
        // Down at 10 m/s from 100 m at apogee, a dip to the pad in 0.4 s at 8 s that rises past
        // the ceiling at its end, the rest of the descent, and 3 s on the ground.
        let (mut time_s, mut height_m) = (Vec::new(), Vec::new());
        for k in 0..160 {
            let t = 0.05 * f64::from(k);
            time_s.push(t);
            height_m.push(100.0 - 10.0 * t);
        }
        for k in 0..burst {
            time_s.push(8.0 + 0.4 * f64::from(k) / f64::from(burst));
            height_m.push(if k + 5_000 < burst { 0.0 } else { 50.0 });
        }
        for k in 0..92 {
            let t = 8.4 + 0.05 * f64::from(k);
            time_s.push(t);
            height_m.push((16.0 - 10.0 * (t - 8.4)).max(0.0));
        }
        let track = Track {
            source: Source::Barometer,
            time_s,
            height_m,
            step_m: 0.0,
            pressure_step_pa: None,
            shared_part: 1.0,
            zeroed: true,
            pad_below: None,
        };
        let apex = Apex {
            index: 0,
            time_s: 0.0,
            height_bound_m: 1.0,
            time_bound_s: 0.1,
            within_s: (0.0, 0.0),
            beside: Vec::new(),
            gap_m: 0.0,
            lost: (0.0, 0.0),
            over_m: 0.0,
            off_s: 0.0,
        };
        let began = std::time::Instant::now();
        let height_m = &track.height_m;
        let (_, landed) = landing(&track, height_m, 0.0, &apex, (1.0, 0.5), &[], (3, 0.05));
        let elapsed = began.elapsed();
        let landed_s = landed.value().map(|l| l.time_s);
        assert!(landed_s.is_some_and(|t| t > 9.5 && t < 10.5), "{landed:?}");
        assert!(elapsed.as_secs_f64() < 5.0, "{elapsed:?}");
    }

    /// A descent under a drogue, then a main, whose main leg holds a burst of samples that makes
    /// most of the descent's, still reads both legs, the main's opening where it reads without the
    /// burst: the descent rates' median is sized at no faster than the readings accept. Sized at
    /// the burst's interval, its window would span the whole descent, and the walk back from
    /// landing would find no drogue's leg (#1250).
    #[test]
    fn a_burst_in_the_main_leg_keeps_the_drogues_leg() {
        let g = STANDARD_GRAVITY_MPS2;
        // A climb at 4 g for 3 s from 1 s, a vacuum coast to 883 m at 16 s, 25 m/s under the
        // drogue to 200 m at 43.3 s, then 6 m/s under the main to the pad at 76.6 s.
        let fly = move |t: f64| {
            if t <= 1.0 {
                0.0
            } else if t < 4.0 {
                2.0 * g * (t - 1.0).powi(2)
            } else if t < 16.0 {
                let c = t - 4.0;
                18.0 * g + 12.0 * g * c - 0.5 * g * c * c
            } else {
                let top = 18.0 * g + 72.0 * g;
                let main_s = 16.0 + (top - 200.0) / 25.0;
                if t < main_s {
                    top - 25.0 * (t - 16.0)
                } else {
                    (200.0 - 6.0 * (t - main_s)).max(0.0)
                }
            }
        };
        let pad_s = 200.0;
        // Every 2 ms, with `burst` samples in 0.4 s from 55 s after the pad.
        let log_of = |burst: u32| {
            let (mut time_s, mut altitude_m) = (Vec::new(), Vec::new());
            let mut t: f64 = 0.0;
            while t <= pad_s + 90.0 {
                let since = t - pad_s;
                if burst > 0 && (since - 55.0).abs() < 1e-9 {
                    for k in 0..burst {
                        let at = 55.0 + 0.4 * f64::from(k) / f64::from(burst);
                        time_s.push(pad_s + at);
                        altitude_m.push(fly(at));
                    }
                    t += 0.4;
                    continue;
                }
                time_s.push(t);
                altitude_m.push(fly(since.max(0.0)));
                t = (t * 500.0 + 1.0).round() / 500.0;
            }
            let mut log = log_every(DT, 0.0, |_| 0.0);
            log.time_s = time_s;
            log.altitude_m = altitude_m;
            log
        };
        let opening = |log: &FlightLog| {
            let readings = read(log);
            let drogue = readings.drogue_descent.value().copied();
            assert!(drogue.is_some(), "{:?}", readings.drogue_descent);
            readings.main_descent.value().map(|d| d.from_s)
        };
        let clean_log = log_of(0);
        let burst_log = log_of(60_000);
        // The burst's 60,000 samples, in place of the 200 its 0.4 s holds at 500 a second.
        assert_eq!(burst_log.time_s.len(), clean_log.time_s.len() + 59_800);
        let clean = opening(&clean_log).unwrap();
        // 60,000 samples in the burst against about 30,000 in the rest of the descent.
        let burst = opening(&burst_log).unwrap();
        assert!((burst - clean).abs() < 0.5, "{burst} against {clean}");
    }

    /// Logs with a burst of samples in the climb, in the descent's last seconds, or just before
    /// landing, where the track dips to the pad and rises past the landed ceiling and the
    /// descent's median interval falls into the burst, still give the reading each stresses, and
    /// read well within the smoother's burst bound, 60 s (#1250). A pad at 500 samples a second,
    /// 10% longer than the burst's samples need, holds the median at 2 ms. The clock times each
    /// read alone, and nothing it reads reaches a result.
    #[test]
    #[allow(clippy::disallowed_types, reason = "the clock times each read alone")]
    fn a_burst_of_samples_still_gives_the_readings() {
        let fly = flight(10.0);
        // A log with a burst from `start` s after the pad, its height at each time, and its pad.
        let with_burst = |start: f64, burst: u32, height: &dyn Fn(u32, f64) -> f64| {
            let pad_s = (1.1 * f64::from(burst) * MIN_INTERVAL_S).ceil();
            let (mut time_s, mut altitude_m) = (Vec::new(), Vec::new());
            let mut t: f64 = 0.0;
            while t <= pad_s + 45.0 {
                let since = t - pad_s;
                if (since - start).abs() < 1e-9 {
                    for k in 0..burst {
                        let at = start + 0.4 * f64::from(k) / f64::from(burst);
                        time_s.push(pad_s + at);
                        altitude_m.push(height(k, at));
                    }
                    t += 0.4;
                    continue;
                }
                time_s.push(t);
                altitude_m.push(fly(since.max(0.0)));
                t = (t * 500.0 + 1.0).round() / 500.0;
            }
            let mut log = log_every(DT, 0.0, |_| 0.0);
            log.time_s = time_s;
            log.altitude_m = altitude_m;
            (log, pad_s)
        };
        let timed = |log: &FlightLog| {
            let began = std::time::Instant::now();
            let readings = read(log);
            (readings, began.elapsed().as_secs_f64())
        };
        let (log, _) = with_burst(1.2, 200_000, &|_, at| fly(at));
        let (climb, elapsed) = timed(&log);
        assert!(climb.max_speed.value().is_some(), "{:?}", climb.max_speed);
        assert!(elapsed < 60.0, "climb: {elapsed} s");
        let (log, _) = with_burst(14.0, 200_000, &|_, at| fly(at));
        let (tail, elapsed) = timed(&log);
        assert!(
            tail.main_descent.value().is_some(),
            "{:?}",
            tail.main_descent
        );
        assert!(elapsed < 60.0, "descent: {elapsed} s");
        let dip = |k: u32, _: f64| if k + 5_000 < 300_000 { 0.0 } else { 50.0 };
        let (log, pad_s) = with_burst(13.0, 300_000, &dip);
        let (dipped, elapsed) = timed(&log);
        let landing = dipped.landing.value().map(|l| l.time_s - pad_s);
        assert!(landing.is_some_and(|t| t > 13.4), "{:?}", dipped.landing);
        assert!(elapsed < 60.0, "landing: {elapsed} s");
    }

    /// The apogee's bound is the sum of its parts, worked here by hand on a flight where each one
    /// counts: a pressure logged once a second in 10 Pa steps, an hour on a pad 1,200 m up, then a
    /// climb of 9.8 km. A part left out, or taken at the pad and not at the top, would state the
    /// apogee closer than the barometer can tell it.
    #[test]
    fn the_apogees_bound_adds_up_its_parts() {
        let g = STANDARD_GRAVITY_MPS2;
        // Off the pad at 3,600 s: 4 g for 10 s, a vacuum coast for 40 s to 1,000 g in meters, then
        // down at 30 m/s.
        let climb = |t: f64| {
            let since = t - 3600.0;
            if since <= 0.0 {
                0.0
            } else if since < 10.0 {
                2.0 * g * since * since
            } else if since < 50.0 {
                let coast = since - 10.0;
                200.0 * g + 40.0 * g * coast - 0.5 * g * coast * coast
            } else {
                (1000.0 * g - 30.0 * (since - 50.0)).max(0.0)
            }
        };
        let air = Ussa76::standard();
        let log = as_channel(&log_every(1.0, 4100.0, climb), Quantity::Pressure, |h| {
            (air.sample(1200.0 + h).unwrap().air.pressure_pa / 10.0).round() * 10.0
        });
        let readings = read(&log);
        let apogee = readings.apogee.value().unwrap();
        assert_eq!(apogee.source, Source::Pressure);
        assert!((apogee.height_m - 9_790.0).abs() < 20.0, "{apogee:?}");
        let x = apogee.height_m / 6_341.6;
        let parts = [
            // A day 15 K off the standard, against the standard's coldest 216.65 K.
            15.0 / 216.65 * apogee.height_m,
            // The sensor's gain, 0.25% at the pad and growing with the height as (e^x − 1)/x.
            0.0025 * apogee.height_m * x.exp_m1() / x,
            // The noise, and 0.015 m/s of drift since the log started.
            3.0,
            0.015 * apogee.time_s,
            // A 10 Pa step, Δp/(ρ g): at the pad's 1.090 kg/m³ and at the top's 0.364 kg/m³.
            0.94,
            2.80,
            // What a median of three samples a second apart can take off the peak: ½ g (1.5 s)².
            11.03,
        ];
        let by_hand: f64 = parts.iter().sum();
        assert!(
            (apogee.bound_m - by_hand).abs() < 0.1,
            "{apogee:?} against {by_hand}"
        );
    }

    /// The top speed's bound counts both sides of the peak, worked by hand on the test flight. A
    /// 0.5 s fit of its heights, 16 a second, is steepest 0.125 s past burnout: 37.516 m/s, from
    /// 24.517 m/s half a second before to 33.097 m/s half a second after. The port's error goes
    /// with the climb's gain in speed, not the coast's loss, and the fit cuts the peak by both. A
    /// sixteenth of a second is exact in binary, so no rounding drops the window's last sample.
    #[test]
    fn the_top_speeds_bound_counts_the_climb_and_the_coast() {
        let readings = read(&log_every(0.0625, 30.0, flight(10.0)));
        let speed = readings.max_speed.value().unwrap();
        assert!((speed.speed_m_s - 37.516).abs() < 0.02, "{speed:?}");
        let (rising, falling) = ((37.516 - 24.517) / 0.5, (37.516 - 33.097) / 0.5);
        let by_hand = (15.0 / 216.65 + 0.0025) * 37.516
            + 0.02 * 37.516 * rising / STANDARD_GRAVITY_MPS2
            + 0.25 * (rising + falling) * 0.5
            + 5.0;
        assert!(
            (speed.bound_m_s - by_hand).abs() < 0.05,
            "{speed:?} against {by_hand}"
        );
    }

    /// The mean descent rate's bound, worked by hand on the test flight: over the time from apogee
    /// to landing, the apogee's own bound, the height landing may be read at, and the rate times the
    /// two times' bounds. That height is the 2.3 m mark (2 m and the log's step of a foot), 3 m of
    /// noise, a logger up to 3 m above the ground on the pad, a step, and the drift since the start.
    #[test]
    fn the_mean_descent_rates_bound_adds_up_its_parts() {
        let readings = read(&log(30.0, flight(10.0)));
        let apogee = readings.apogee.value().unwrap();
        let landing = readings.landing.value().unwrap();
        let landed_m = 2.0 + 0.3048 + 3.0 + 3.0 + 0.3048 + 0.015 * landing.time_s;
        let times_s = apogee.time_bound_s + landing.bound_s;
        let by_hand = (apogee.bound_m + landed_m + landing.mean_descent_rate_m_s * times_s)
            / (landing.time_s - apogee.time_s);
        assert!(
            (landing.mean_descent_rate_bound_m_s - by_hand).abs() < 1e-3,
            "{landing:?} against {by_hand}"
        );
    }
}
