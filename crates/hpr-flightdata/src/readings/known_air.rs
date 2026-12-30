//! The apogee height, the top speed and the mean descent rate corrected for the day's air, when
//! the flyer gives the pad's temperature (#1055, #1061).
//!
//! **Why it matters.** A barometric logger turns pressure into height by the 1976 standard
//! atmosphere, so on a day warmer than standard its heights read low, and the speeds and rates
//! taken from them read low too: the flattering side for a waiver's ceiling, a fin's margin and a
//! landing's speed. Without the day's air the readings' intervals allow for it: they hold the
//! truth about 90% of the time over days spread evenly within 15 K of standard, but their misses
//! gather on the warmest and coldest days (`validation/reports/synthetic-flights.md`, *By logger
//! and by the day's air*). With the pad's temperature given, the heights can be corrected.
//!
//! **The correction.** By the hypsometric equation, `dz = −(R T/g) dp/p`, the height between two
//! pressures goes as the air's temperature between them (U.S. Standard Atmosphere, 1976,
//! NOAA-S/T 76-1562, eq. 33a; `docs/research/altimeter-height-formulas.md`). The logger's height
//! `h` above the pad is the standard's, `dh = −(R T_std(H)/g) dp/p`, `H` the pressure altitude.
//! Take the day's air to keep the standard's lapse, 6.5 K/km, through the pad's temperature
//! `T_pad`: at a height `z` above the pad it is `T_pad − L z`, as `Ussa76::with_offset` and
//! `Ussa76::anchored` make it. Then `dz/dh = (T_pad − L z)/(T_std(H_pad) − L h)`, whose solution
//! from the pad is `T_pad − L z = k (T_std(H_pad) − L h)`, so
//!
//! ```text
//! z = k h,   k = T_pad / T_std(H_pad)
//! ```
//!
//! in geopotential height, exactly, below the tropopause. `H_pad` is the pad's pressure altitude
//! and `T_std(H_pad) = 288.15 K − 6.5 K/km · H_pad`. Heights are then turned from geopotential to
//! geometric (the standard's eq. 18, `Z = r₀ H/(r₀ − H)`), which adds about 0.1% at 3 km above a
//! 1,500 m pad. A speed, the height's rate, goes as `k` times `dZ/dH` at its height, and the mean
//! descent rate, the apogee's height over the descent's time, as the apogee's height does.
//!
//! **The latitude's part (#1942).** That turn takes the standard's sea-level gravity,
//! g₀ = 9.80665 m/s², at every latitude, while the hypsometric equation holds in `g dz`. Where
//! the real gravity at the surface, the WGS 84 normal gravity γ(φ), is lower than g₀, below
//! about 45.5° latitude, a geopotential meter is a longer geometric one, so the corrected
//! heights and speeds read low against their geometric truth by `1 − γ(φ)/g₀`
//! ([`standard_gravity_shortfall`]): 0.04% at 41° N, 0.12% at 32° N and 0.17% at 25° N, the
//! flattering side for a waiver and a fin's margin; above it they read high, about 0.03% at
//! 49° N. The correction doesn't take the pad's latitude, and the intervals don't draw this
//! term, so it sits on every corrected reading at a given latitude with the same sign
//! ([`KnownAirIssue::ThermometerAndPad`] names it).
//!
//! **How far to trust it.** The real air's lapse is not the standard's. On afternoons above
//! 30 °C at nine sonde stations this correction reads heights high, by +0.79 ± 0.42% at 1 km and
//! +1.67 ± 0.50% at 3 km (`docs/research/hot-day-lapse-rate.md` §5); the flyer's thermometer errs
//! too, about 0.35% of the height a kelvin. So the corrected readings state 90% intervals of their
//! own, fitted on the synthetic flights' calibration set with both errors drawn, and held to the
//! coverage test of [ADR-257][adr-257] in each band of the day's air on sets A and B
//! (`cargo xtask synthetic`; [ADR-409][adr-409]). They state no bound: the drawn errors are a
//! model of the air, not a limit on it. No real flight has checked one.
//!
//! **What is refused.** A reading that wasn't read, or was read only as a floor, has nothing to
//! correct. A flight whose top, by the log or by the correction, passes the standard's tropopause,
//! 11 km of pressure altitude, leaves the lapse the formula takes. A top speed whose correction
//! reaches [`TRANSONIC_SPEED_M_S`] is withheld as the reading itself would be.
//!
//! [adr-257]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0257-the-2026-10-13-review-calibrated-intervals-and-the-post-flight-comparison.md
//! [adr-409]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0409-the-intervals-on-a-given-days-air.md

use hpr_atmos::Ussa76;
use hpr_atmos::ussa76::{EARTH_RADIUS_M, geometric_from_geopotential_m};
use hpr_core::gravity::{NormalGravity, STANDARD_GRAVITY_MPS2};
use serde::{Deserialize, Serialize};

use super::interval::{self, Interval, Shares};
use super::{LOGGED_AIR_RANGE_K, Readings, TRANSONIC_SPEED_M_S};

/// The standard atmosphere's tropopause, m of geopotential height: its lapse of
/// [`STANDARD_LAPSE_K_PER_M`] holds below it (U.S. Standard Atmosphere, 1976, table 4).
pub const TROPOPAUSE_M: f64 = 11_000.0;

/// The standard atmosphere's lapse below [`TROPOPAUSE_M`], K/m.
pub const STANDARD_LAPSE_K_PER_M: f64 = 0.0065;

/// The standard atmosphere's sea-level temperature, K.
pub const STANDARD_SEA_LEVEL_K: f64 = 288.15;

/// The pressures a pad's given pressure may take, Pa: from the standard's at its tropopause,
/// 22,632 Pa, to 110,000 Pa, an upper limit chosen above the sea-level pressures a launch sees.
/// A pressure outside it is refused, and a log's pad pressure altitude outside the heights these
/// give is not used.
pub const GIVEN_PRESSURE_RANGE_PA: (f64, f64) = (22_632.06, 110_000.0);

/// How far the pressure altitude a given pressure makes may lie from the ground elevation the
/// log states, m: past it the pressure is refused ([`KnownAirError::GivenPressureOffGround`],
/// #1787).
///
/// **Why.** A weather report gives pressure reduced to sea level. Given for a high field it
/// puts the pad near sea level, where the standard is warmer than at the pad's own pressure
/// altitude, so `k = T_pad / T_std(H_pad)` comes out small and every corrected height reads low:
/// the flattering side for a waiver.
///
/// **What it allows.** A station's altimeter setting is the pressure that, set on an altimeter
/// at the field, makes it read the field's elevation (Federal Meteorological Handbook No. 1,
/// 2019, chapter 11, *Pressure*). An altimeter's scale is the standard atmosphere's, so a
/// station pressure's altitude lies above the field's surveyed elevation by the standard's
/// pressure altitude of the day's altimeter setting, `d`: 499.2 m at 954.7 hPa and −499.4 m at
/// 1,074.7 hPa (U.S. Standard Atmosphere, 1976, eq. 33a). Against a surveyed elevation, a
/// station pressure is taken on any day whose altimeter setting lies between those. Where the
/// stated elevation is itself barometric, the logger's own pressure altitude at the pad, the
/// two differ by the sensors' errors alone.
///
/// **What it leaves.** The 500 m is chosen, not measured. A pressure reduced to sea level is
/// near the day's altimeter setting, so its pressure altitude is near `d`, and the pad's is then
/// wrong by the field's height.
///
/// - Against a barometric stated elevation it passes for a field within about 500 m of sea
///   level. The line moves a little with the day: a pressure reduced to sea level isn't the
///   altimeter setting exactly. At 500 m that lowers the corrected heights by about
///   `L · 500 m / T_std(d)`, 1.1%: with the turn to geometric height, 1.14% at a 499 m field on
///   a day of standard pressure and temperature.
/// - Against a surveyed one it passes for a field up to about `500 m + d`, higher on a day of low
///   pressure: a 700 m field passes on a 985 hPa day, and reads about 1.6% low.
/// - A log that states no ground elevation is not checked at all.
pub const GIVEN_PRESSURE_GROUND_REACH_M: f64 = 500.0;

/// The share by which a corrected height or speed reads low against its geometric truth at a
/// pad at geodetic latitude `latitude_deg` (#1942): `1 − γ(φ)/g₀`, negative where it reads high.
///
/// The correction turns geopotential height into geometric by the 1976 standard's eq. 18,
/// `Z = r₀ H/(r₀ − H)`, whose gravity is g₀ = 9.80665 m/s² at sea level at every latitude
/// (U.S. Standard Atmosphere, 1976, NOAA-S/T 76-1562, eqs. 17–18). The air's pressure falls as
/// `dp = −ρ g dz` with the real gravity, so a geopotential step `dH = g dz/g₀` is a geometric
/// step `dz = (g₀/g) dH`: where `g` is below g₀ the standard's turn makes the height, and the
/// speed its rate, short by `1 − γ/g₀`, to first order. `γ(φ)` is the WGS 84 normal gravity on
/// the ellipsoid, Somigliana's closed form (NIMA TR8350.2, 3rd ed., 2000, eq. 4-1;
/// [`NormalGravity::surface_mps2`]); the height's own change of gravity is the standard's, and
/// the turn already takes it. The values: 0.043% at 40.8° N, 0.12% at 31.9° N, 0.17% at 25° N,
/// zero near 45.5°, and −0.03% at 49° N (`docs/research/known-air-speed-error.md`, §4, and
/// issue #1942). The correction doesn't apply it and the intervals don't draw it; the warning on
/// any corrected reading names it instead ([`KnownAirIssue::ThermometerAndPad`]).
///
/// None for a latitude past ±90° or not a number.
#[must_use]
pub fn standard_gravity_shortfall(latitude_deg: f64) -> Option<f64> {
    let gamma = NormalGravity::wgs84()
        .surface_mps2(latitude_deg.to_radians())
        .ok()?;
    Some(1.0 - gamma / STANDARD_GRAVITY_MPS2)
}

/// The day's air as the flyer gives it.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct GivenAir {
    /// The air's temperature at the pad, K, as measured on the day.
    pub pad_temperature_k: f64,
    /// The air's pressure at the pad, Pa, the station's own (not reduced to sea level): used for
    /// the pad's pressure altitude where the log gives none.
    pub pad_pressure_pa: Option<f64>,
}

/// The pad's pressure altitude as the log gives it.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct PadPressureAltitude {
    /// Its height, m of geopotential height above sea level.
    pub height_m: f64,
    /// Where it came from: [`PadAltitudeFrom::LogPressure`] or
    /// [`PadAltitudeFrom::LogAltitudeMsl`].
    pub from: PadAltitudeFrom,
}

/// Where a correction's pad pressure altitude came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum PadAltitudeFrom {
    /// The log's pressure channel over the pad, by the standard atmosphere.
    LogPressure,
    /// The log's barometric altitude above sea level over the pad.
    LogAltitudeMsl,
    /// The pad's pressure the flyer gave, by the standard atmosphere.
    GivenPressure,
}

/// Why a reading has no corrected value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum Uncorrected {
    /// The log withheld the reading, or read it only as a floor, with no interval: nothing to
    /// correct.
    NotRead,
    /// The flight's top, as logged or as corrected, passes the standard's tropopause, 11 km of
    /// pressure altitude, above which its lapse isn't the standard's 6.5 K/km.
    AboveTropopause,
    /// The corrected top speed reaches [`TRANSONIC_SPEED_M_S`], where the barometer's port may
    /// read the transonic flow over the nose.
    Transonic,
}

/// A reading corrected for the day's air, or why it isn't.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Corrected {
    /// The corrected value, in the reading's unit, with its 90% interval.
    Read {
        /// The value.
        value: f64,
        /// Its 90% interval: on the synthetic flights, with the air's errors drawn, the truth lay
        /// below it about 5% of the time and above it about 5%.
        interval: Interval,
    },
    /// No corrected value, and why.
    Uncorrected(Uncorrected),
}

impl Corrected {
    /// The corrected value and its interval, if there is one.
    pub fn value_and_interval(&self) -> Option<(f64, Interval)> {
        match *self {
            Self::Read { value, interval } => Some((value, interval)),
            Self::Uncorrected(_) => None,
        }
    }
}

/// The readings corrected for the day's air.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct KnownAir {
    /// The pad's temperature given, K.
    pub pad_temperature_k: f64,
    /// The pad's pressure altitude, m of geopotential height above sea level.
    pub pad_pressure_altitude_m: f64,
    /// Where that came from.
    pub pad_altitude_from: PadAltitudeFrom,
    /// The standard atmosphere's temperature there, K.
    pub pad_standard_temperature_k: f64,
    /// The day's offset from standard at the pad, K: `T_pad − T_std(H_pad)`.
    pub offset_k: f64,
    /// The heights' factor, `k = T_pad / T_std(H_pad)`, before the turn to geometric height.
    pub factor: f64,
    /// The apogee's height above the pad, m.
    pub apogee_height_m: Corrected,
    /// The top vertical speed, m/s.
    pub top_speed_m_s: Corrected,
    /// The mean descent rate from apogee to landing, m/s.
    pub descent_rate_m_s: Corrected,
}

/// The day's offset from standard at the pad (negative: colder) below which the corrected heights warn of
/// [`KnownAirIssue::ColdDay`] (#1888), K: the coldest day the shares are fitted on,
/// [`interval::KNOWN_AIR_FITTED_DAYS_K`] under standard,
/// less the reach of the thermometer's error and the pad's pressure altitude together,
/// [`interval::KNOWN_AIR_EDGE_REACH_K`], taken negative. A day given within that
/// reach of the edge may truly lie past it, as the shares near a band's edge already take it to.
/// Until #1786 was fixed ([ADR-416][adr-416], the decision that set the cold band's upper limit
/// farther out) the warning began at the cold band's edge less that reach.
///
/// [adr-416]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0416-the-cold-bands-flattering-end-at-wilkss-95-95-rank.md
pub const COLD_DAY_ISSUE_OFFSET_K: f64 =
    -(interval::KNOWN_AIR_FITTED_DAYS_K - interval::KNOWN_AIR_EDGE_REACH_K);

/// A known issue the readings corrected for the day's air meet, by its number on GitHub: where
/// a corrected reading or its interval is known to lean, or isn't checked
/// ([`KnownAir::issues`]; [ADR-414][adr-414], the decision that made these warnings).
///
/// [adr-414]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0414-m10-2b3-in-ten-the-warnings-by-where-their-numbers-print.md
///
/// | issue | what it says | where it warns |
/// |---|---|---|
/// | #1782 | the intervals are fitted on synthetic flights alone; no real flight has checked them | any reading corrected |
/// | #1788 | the thermometer's error is drawn within 2 K, which may be narrow for a station's temperature; a logger that takes its pad as sea level makes the corrected heights read high where the pad's pressure is below the standard's at sea level, 1,013.25 hPa, and low where it is above; beside it, #1942: the turn to geometric height takes the standard's gravity, so the readings read low below about 45.5° latitude and high above ([`standard_gravity_shortfall`]) | any reading corrected |
/// | #1790 | the moisture's share is drawn from nine dry stations; on 12 humid and coastal stations' midday soundings, on days more than 10 K warmer than standard, a corrected speed 100 to 500 m above the pad reads 0.4 to 0.5% of the speed lower against the truth than on the dry stations', in the mean and at the 5th percentile, so on a humid field the true speed may lie above the interval more often than it allows; beside it, #1977: with humid midday soundings drawn on the synthetic sets, the truth lay above the interval more often than 1 time in 20 | the top speed corrected |
/// | #1805 | the corrected heights draw their moisture from the same nine dry stations, unsized, so on a humid field they may read low past their intervals; and a temperature given more than 2 K off can hide a day colder than #1888's line | the apogee or the descent rate corrected |
/// | #1888 | on days more than 15 K colder than standard, colder than any the intervals are fitted on, the soundings put a corrected height lower still, so the truth may lie above the height's and the descent rate's intervals more often than 1 time in 20 | the apogee or the descent rate corrected, on a day under standard by more than [`COLD_DAY_ISSUE_OFFSET_K`] |
///
/// The sign of each, from the issue's own evidence: #1790, #1805, #1888 and #1977 flattering
/// (the reading or its interval low), #1788 and #1942 mixed, #1782 not yet known.
/// `docs/research/flattering-side-sort.toml` holds each one's row.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum KnownAirIssue {
    /// [#1782](https://github.com/nrdptel/fusionspace-eridanus/issues/1782): no real flight has
    /// checked the corrected readings' intervals.
    NoRealFlight,
    /// [#1788](https://github.com/nrdptel/fusionspace-eridanus/issues/1788): the thermometer's
    /// drawn error may be narrow for a station's temperature, and a logger that takes its pad as
    /// sea level makes the corrected heights read high or low, by the pad's pressure. Its message
    /// names [#1942](https://github.com/nrdptel/fusionspace-eridanus/issues/1942) beside it: the
    /// turn to geometric height takes the standard's gravity at every latitude, so the corrected
    /// readings read low below about 45.5° latitude and high above, by the issue's figures 0.04%
    /// at 40.8° N, 0.17% at 25° N and about 0.03% high at 49° N ([`standard_gravity_shortfall`]).
    ThermometerAndPad,
    /// [#1790](https://github.com/nrdptel/fusionspace-eridanus/issues/1790): on a humid field the
    /// true top speed may lie above the corrected one's interval more often than it allows. On 12
    /// humid and coastal stations' midday soundings, on days more than 10 K warmer than standard,
    /// a corrected speed 100 to 500 m above the pad reads 0.4 to 0.5% of the speed lower against
    /// the truth than on the dry stations' soundings the interval's synthetic flights draw from, in
    /// the mean and at the 5th percentile (`docs/research/humid-midday-vs-evening-profile.md`, §5).
    /// Its message names [#1977](https://github.com/nrdptel/fusionspace-eridanus/issues/1977)
    /// beside it: with the humid midday soundings drawn for the top speed on the synthetic sets,
    /// the truth lay above the interval more often than 1 time in 20 on days within 10 K of
    /// standard, the flattering side for a fin's margin. The issue's counts aren't in a committed
    /// report, so the message gives none.
    HumidField,
    /// [#1805](https://github.com/nrdptel/fusionspace-eridanus/issues/1805): the corrected apogee
    /// and descent rate may read low past their intervals, the flattering side for a waiver and a
    /// landing's speed. Their height draw takes its moisture from the same nine dry stations'
    /// soundings as the top speed's (`docs/research/known-air-height-error.md`), and humidity's
    /// pull on a height isn't sized. And a temperature given more than 2 K off the pad's air,
    /// which #1788 raises, moves a day across [`COLD_DAY_ISSUE_OFFSET_K`]: a day truly colder
    /// than the intervals' coldest may be given warmer than the line and get no [`Self::ColdDay`]
    /// warning.
    HumidHeights,
    /// [#1888](https://github.com/nrdptel/fusionspace-eridanus/issues/1888): on a day colder
    /// than any the intervals are fitted on, more than 15 K under standard, the truth may lie
    /// above the corrected height's and descent rate's intervals more often than they allow.
    ColdDay,
}

impl KnownAirIssue {
    /// Every issue, in the order of their numbers.
    pub const ALL: [Self; 5] = [
        Self::NoRealFlight,
        Self::ThermometerAndPad,
        Self::HumidField,
        Self::HumidHeights,
        Self::ColdDay,
    ];

    /// The issue's number on GitHub.
    #[must_use]
    pub const fn number(self) -> u32 {
        match self {
            Self::NoRealFlight => 1782,
            Self::ThermometerAndPad => 1788,
            Self::HumidField => 1790,
            Self::HumidHeights => 1805,
            Self::ColdDay => 1888,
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

    /// What the issue means for the corrected readings, in a sentence that starts with its
    /// number.
    #[must_use]
    pub const fn message(self) -> &'static str {
        match self {
            Self::NoRealFlight => {
                "issue #1782: the corrected readings' intervals are fitted on synthetic flights \
                 alone; no real flight has checked them"
            }
            Self::ThermometerAndPad => {
                "issue #1788: the intervals take the temperature given to be within 2 K of the \
                 pad's air, which may be too narrow for a weather station's temperature; and a \
                 logger that takes its pad as sea level makes the corrected heights read high \
                 where the pad's pressure is below 1,013.25 hPa, and low where it is above. \
                 Beside it (#1942: the turn to geometric height takes the standard's gravity \
                 at every latitude), the corrected readings read low below about 45.5° \
                 latitude, by 0.04% at 40.8° N and 0.17% at 25° N, and high above, about 0.03% \
                 at 49° N"
            }
            Self::HumidField => {
                "issue #1790: the corrected top speed's interval takes the air's moisture from \
                 nine stations' soundings, none humid or coastal. On 12 humid and coastal \
                 stations' midday soundings, on days more than 10 K warmer than standard, a \
                 corrected speed 100 to 500 m above the pad reads 0.4 to 0.5% of the speed lower \
                 against the truth than on the nine stations', in the mean and at the 5th \
                 percentile, and more on a morning flight; higher up it isn't sized. So on a \
                 humid field the true speed may lie above the interval more often than the \
                 interval allows (#1977: with humid midday soundings drawn on the synthetic \
                 flights, the truth lay above it more often than 1 time in 20 on days within \
                 10 K of standard)"
            }
            Self::HumidHeights => {
                "issue #1805: the corrected apogee and descent rate take the air's moisture from \
                 the same nine dry stations' soundings as the top speed, and how far humidity \
                 pulls a corrected height low isn't sized, so on a humid field they may read low \
                 past their intervals; and a temperature given more than 2 K off the pad's air \
                 can put a day colder than the intervals' coldest on the warm side of the \
                 cold-day warning's line, with no cold-day warning"
            }
            Self::ColdDay => {
                "issue #1888: on days more than 15 K colder than standard, colder than any day \
                 the intervals are fitted on, the soundings put a corrected height lower still, \
                 so the corrected apogee and descent rate may read low past their intervals; a \
                 day given within 2.1 K of that edge may lie past it"
            }
        }
    }
}

impl KnownAir {
    /// The known issues these corrected readings meet, in the order of their numbers
    /// ([`KnownAirIssue`]): none when no reading is corrected. A day's offset that isn't a number
    /// warns of the cold day, so a broken number can't hide it.
    #[must_use]
    pub fn issues(&self) -> Vec<KnownAirIssue> {
        let read = |c: &Corrected| matches!(c, Corrected::Read { .. });
        let height_or_rate = read(&self.apogee_height_m) || read(&self.descent_rate_m_s);
        let any = height_or_rate || read(&self.top_speed_m_s);
        KnownAirIssue::ALL
            .into_iter()
            .filter(|issue| match issue {
                KnownAirIssue::NoRealFlight | KnownAirIssue::ThermometerAndPad => any,
                KnownAirIssue::HumidField => read(&self.top_speed_m_s),
                KnownAirIssue::HumidHeights => height_or_rate,
                KnownAirIssue::ColdDay => {
                    height_or_rate
                        && (self.offset_k.is_nan() || self.offset_k < COLD_DAY_ISSUE_OFFSET_K)
                }
            })
            .collect()
    }
}

/// Why the day's air given can't correct a log's readings.
#[derive(Debug, Clone, Copy, PartialEq, thiserror::Error)]
#[non_exhaustive]
pub enum KnownAirError {
    /// The pad's temperature isn't a number in −100 to 100 °C.
    #[error(
        "the pad's temperature, {} K, isn't a number from 173.15 K to 373.15 K (−100 °C to 100 °C)",
        shown(*.0)
    )]
    PadTemperature(f64),
    /// The pad's pressure isn't a number in [`GIVEN_PRESSURE_RANGE_PA`].
    #[error(
        "the pad's pressure, {} Pa, isn't a number from 22,633 Pa to 110,000 Pa",
        shown(*.0)
    )]
    PadPressure(f64),
    /// Neither the log nor the flyer gives the pad's pressure altitude: the log has no pressure
    /// and no barometric altitude above sea level, or no pad was found in it.
    #[error(
        "no pressure altitude for the pad can be read from the log: give the pad's pressure too"
    )]
    NoPadAltitude,
    /// The log's pad pressure altitude, m, lies outside the heights a pad's pressure may give
    /// ([`GIVEN_PRESSURE_RANGE_PA`]), and the flyer gave no pressure to use instead.
    #[error(
        "the log's altitude above sea level at its pad, {} m, isn't a pad's below the \
         tropopause: give the pad's pressure instead",
        shown(*.0)
    )]
    LogPadAltitude(f64),
    /// The pressure given, used for the pad's pressure altitude, puts the pad more than
    /// [`GIVEN_PRESSURE_GROUND_REACH_M`] from the ground elevation the log states. A pressure
    /// altitude below the stated ground is most likely a pressure reduced to sea level, as a
    /// weather report gives it, for a high field.
    #[error(
        "the pad's pressure given, {} Pa, is a pressure altitude of {} m in the standard \
         atmosphere, but the log states a ground elevation of {} m, more than {} m away: give \
         the station's own pressure at the pad",
        shown(*pressure_pa),
        shown(*pressure_altitude_m),
        shown(*ground_elevation_m),
        GIVEN_PRESSURE_GROUND_REACH_M
    )]
    GivenPressureOffGround {
        /// The pressure given, Pa.
        pressure_pa: f64,
        /// The standard atmosphere's pressure altitude of it, m.
        pressure_altitude_m: f64,
        /// The ground elevation the log states, m above mean sea level.
        ground_elevation_m: f64,
    },
}

/// A refused value as a message shows it: to two decimals while it is under a million, else in
/// exponent form, so a hostile `1e300` prints in a few characters, not three hundred digits.
fn shown(value: f64) -> String {
    if value.is_finite() && value.abs() < 1e6 {
        let rounded = (value * 100.0).round() / 100.0;
        format!("{rounded}")
    } else {
        format!("{value:.3e}")
    }
}

/// The standard atmosphere's temperature at a geopotential height below the tropopause, K.
fn standard_temperature_k(height_m: f64) -> f64 {
    STANDARD_SEA_LEVEL_K - STANDARD_LAPSE_K_PER_M * height_m
}

/// `readings` corrected for the day's air `given`, each with its 90% interval.
///
/// Correct the readings [`read`](super::read) gives. Ones read back from a saved record don't say how much of a bound is
/// what a gap at the top or a slowing log could hide there, so their intervals hold it only by the correction's share.
///
/// # Errors
///
/// [`KnownAirError`] if the given temperature or pressure isn't one a pad's air can have, or if
/// neither the log nor `given` has the pad's pressure altitude, or if the pressure given, where
/// it is used, lies more than [`GIVEN_PRESSURE_GROUND_REACH_M`] of pressure altitude from the
/// ground elevation the log states.
pub fn known_air(readings: &Readings, given: GivenAir) -> Result<KnownAir, KnownAirError> {
    let t_pad = given.pad_temperature_k;
    if !(LOGGED_AIR_RANGE_K.0..=LOGGED_AIR_RANGE_K.1).contains(&t_pad) {
        return Err(KnownAirError::PadTemperature(t_pad));
    }
    let given_altitude = match given.pad_pressure_pa {
        Some(p) if !(GIVEN_PRESSURE_RANGE_PA.0..=GIVEN_PRESSURE_RANGE_PA.1).contains(&p) => {
            return Err(KnownAirError::PadPressure(p));
        }
        Some(p) => Ussa76::standard()
            .pressure_altitude_m(p)
            .ok()
            .map(|height_m| (p, height_m)),
        None => None,
    };
    // The log's pad is held to the heights a given pressure may take: a log's altitude above sea
    // level far off it (a wrong offset in a logger's setup) would scale every reading by a wrong
    // factor, and the flyer's pressure, where given, is used instead.
    let standard = Ussa76::standard();
    let lowest_m = standard
        .pressure_altitude_m(GIVEN_PRESSURE_RANGE_PA.1)
        .unwrap_or(f64::NEG_INFINITY);
    let log_pad = readings.pad_pressure_altitude;
    let log_pad_held = log_pad.filter(|pad| (lowest_m..=TROPOPAUSE_M).contains(&pad.height_m));
    let (pad_m, from) = match (log_pad_held, given_altitude, log_pad) {
        (Some(pad), _, _) => (pad.height_m, pad.from),
        (None, Some((pressure_pa, height_m)), _) => {
            // The pressure given sets the factor here, so it is held to the ground elevation
            // the log states: one reduced to sea level, for a high field, would lower every
            // corrected height.
            if let Some(ground_elevation_m) = readings.stated_ground_elevation_m
                && (height_m - ground_elevation_m).abs() > GIVEN_PRESSURE_GROUND_REACH_M
            {
                return Err(KnownAirError::GivenPressureOffGround {
                    pressure_pa,
                    pressure_altitude_m: height_m,
                    ground_elevation_m,
                });
            }
            (height_m, PadAltitudeFrom::GivenPressure)
        }
        (None, None, Some(pad)) => return Err(KnownAirError::LogPadAltitude(pad.height_m)),
        (None, None, None) => return Err(KnownAirError::NoPadAltitude),
    };
    let pad_standard = standard_temperature_k(pad_m.min(TROPOPAUSE_M));
    let factor = t_pad / pad_standard;
    let offset_k = t_pad - pad_standard;
    let correction = Correction { pad_m, factor };
    // The apogee's height above the pad sets whether the climb stays below the tropopause, and
    // the descent's factor.
    let apogee = readings
        .apogee
        .value()
        .and_then(|a| Some((a, a.height_interval_m?)));
    let below_tropopause = |height_m: f64| correction.top_geopotential_m(height_m) <= TROPOPAUSE_M;
    let apogee_height_m = match apogee {
        None => Corrected::Uncorrected(Uncorrected::NotRead),
        Some((a, _)) if !below_tropopause(a.height_m) => {
            Corrected::Uncorrected(Uncorrected::AboveTropopause)
        }
        Some((a, stated)) => corrected(
            interval::KNOWN_AIR_APOGEE_HEIGHT_SHARES.for_offset(offset_k),
            a.height_m,
            readings.slow_apogee.unwrap_or_else(|| {
                interval::APOGEE_HEIGHT_SHARES.part_of(a.height_m, a.bound_m, stated)
            }),
            correction.height_m(a.height_m),
        ),
    };
    let climb_below = apogee.is_none_or(|(a, _)| below_tropopause(a.height_m));
    let top_speed_m_s = match readings
        .max_speed
        .value()
        .filter(|s| s.interval_m_s.is_some())
    {
        None => Corrected::Uncorrected(Uncorrected::NotRead),
        Some(s) if !climb_below || !below_tropopause(s.height_m) => {
            Corrected::Uncorrected(Uncorrected::AboveTropopause)
        }
        Some(s) => {
            let value = s.speed_m_s * correction.slope(s.height_m);
            if value >= TRANSONIC_SPEED_M_S {
                Corrected::Uncorrected(Uncorrected::Transonic)
            } else {
                corrected(
                    interval::KNOWN_AIR_TOP_SPEED_SHARES.for_offset(offset_k),
                    s.speed_m_s,
                    (s.bound_m_s, 0.0, 0.0),
                    value,
                )
            }
        }
    };
    // The mean descent rate is the apogee's height over the descent's time, so it is corrected
    // as the apogee's height is.
    let landing = readings.landing.value().zip(readings.rate_parts());
    let descent_rate_m_s = match (landing, readings.apogee.value()) {
        (Some(_), Some(a)) if !below_tropopause(a.height_m) => {
            Corrected::Uncorrected(Uncorrected::AboveTropopause)
        }
        (Some((l, parts)), Some(a)) if a.height_m > 0.0 => corrected(
            interval::KNOWN_AIR_DESCENT_RATE_SHARES.for_offset(offset_k),
            l.mean_descent_rate_m_s,
            parts,
            l.mean_descent_rate_m_s * correction.height_m(a.height_m) / a.height_m,
        ),
        _ => Corrected::Uncorrected(Uncorrected::NotRead),
    };
    Ok(KnownAir {
        pad_temperature_k: t_pad,
        pad_pressure_altitude_m: pad_m,
        pad_altitude_from: from,
        pad_standard_temperature_k: pad_standard,
        offset_k,
        factor,
        apogee_height_m,
        top_speed_m_s,
        descent_rate_m_s,
    })
}

/// A reading's corrected value with its interval: the known air's `shares` of the reading's
/// own bound, scaled by the correction as the value is, `bound · value/reading`. The bound serves
/// as the reading's scale; the shares are fitted to it on the calibration set. What the reading's
/// own interval holds whole beside its shares, for the pad's error or a gap in the log, this one does
/// too ([`Shares::part_of`]). On a warm day the shares take a tenth of a bound on the high side, so of a gap in
/// the bound they would leave out nine tenths. What a gap could hide is in true meters, so a cold day's factor
/// doesn't shrink what is held above.
fn corrected(
    shares: Shares,
    reading: f64,
    (bound, below, above): (f64, f64, f64),
    value: f64,
) -> Corrected {
    let turned = if reading == 0.0 {
        1.0
    } else {
        (value / reading).abs()
    };
    match shares.interval(value, bound * turned) {
        Some(stated) if (above * turned.max(1.0)).is_finite() => Corrected::Read {
            value,
            interval: Interval {
                low: stated.low - below * turned,
                high: stated.high + above * turned.max(1.0),
            },
        },
        _ => Corrected::Uncorrected(Uncorrected::NotRead),
    }
}

/// The correction from the log's heights to the day's.
#[derive(Debug, Clone, Copy)]
struct Correction {
    /// The pad's pressure altitude, m.
    pad_m: f64,
    /// `k`.
    factor: f64,
}

impl Correction {
    /// The highest geopotential height, logged or corrected, that a height `h` above the pad
    /// reaches, m: the formula holds while both stay below the tropopause.
    fn top_geopotential_m(self, h: f64) -> f64 {
        self.pad_m + h.max(self.factor * h)
    }

    /// The geometric height above the pad of the log's height `h`, m.
    fn height_m(self, h: f64) -> f64 {
        let geometric = |height: f64| geometric_from_geopotential_m(height).unwrap_or(f64::NAN);
        geometric(self.pad_m + self.factor * h) - geometric(self.pad_m)
    }

    /// The geometric height's rate per meter of the log's height at `h`: `k (r₀/(r₀ − H))²`.
    fn slope(self, h: f64) -> f64 {
        let r = EARTH_RADIUS_M / (EARTH_RADIUS_M - (self.pad_m + self.factor * h));
        self.factor * r * r
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::log::{Channel, FlightLog, LogFormat, Quantity, Stated};
    use crate::readings::{Reading, read};
    use hpr_core::gravity::STANDARD_GRAVITY_MPS2;

    /// Air `offset_k` off standard at every height, through `sea_level_pa`: the day the
    /// correction takes, as the synthetic flights fly it.
    fn day(offset_k: f64, sea_level_pa: f64) -> Ussa76 {
        Ussa76::with_offset(offset_k, sea_level_pa).unwrap()
    }

    /// The pressure altitude of `pressure_pa`, m.
    fn pressure_altitude(pressure_pa: f64) -> f64 {
        Ussa76::standard().pressure_altitude_m(pressure_pa).unwrap()
    }

    /// The day's correction for a pad `pad_m` above sea level, with the log's height above the
    /// pad of a true height `above_m` over it.
    fn logged(air: &Ussa76, pad_m: f64, above_m: f64) -> (Correction, f64) {
        let pad = air.sample(pad_m).unwrap().air;
        let at = air.sample(pad_m + above_m).unwrap().air;
        let pad_altitude = pressure_altitude(pad.pressure_pa);
        let correction = Correction {
            pad_m: pad_altitude,
            factor: pad.temperature_k / standard_temperature_k(pad_altitude),
        };
        (correction, pressure_altitude(at.pressure_pa) - pad_altitude)
    }

    /// In air off standard by a constant offset, as `Ussa76::with_offset` makes it, the
    /// correction gives the true geometric height above the pad from the log's standard height,
    /// where the uncorrected height is off by up to 9%. The pad's pressure altitude stands for its
    /// geopotential height in the turn to geometric height, off by the day's pressure and
    /// temperature: 235 m at a sea-level pad under 985 hPa, so up to `2 · 235/r₀`, 7.4 parts in
    /// 100,000, remain (7 mm at 100 m): 1 in 10,000 is allowed.
    #[test]
    fn the_correction_gives_the_shifted_airs_heights() {
        for offset in [-15.0, -4.0, 0.0, 12.0, 25.0] {
            for sea_level in [101_325.0, 98_500.0] {
                for pad in [0.0, 1_500.0] {
                    for above in [100.0, 1_000.0, 3_000.0, 8_000.0] {
                        let (correction, h) = logged(&day(offset, sea_level), pad, above);
                        let z = correction.height_m(h);
                        assert!(
                            (z - above).abs() < 1e-4 * above,
                            "{offset} K, {sea_level} Pa, pad {pad} m, {above} m: {z} from {h}"
                        );
                    }
                }
            }
        }
        // The uncorrected height is off by about ΔT/T: the size the correction removes.
        let (_, h) = logged(&day(15.0, 101_325.0), 0.0, 3_000.0);
        assert!((3_000.0 - h) / 3_000.0 > 0.045, "{h}");
    }

    /// The speed's factor is the corrected height's slope against the log's height.
    #[test]
    fn the_speeds_factor_is_the_heights_slope() {
        let (correction, _) = logged(&day(12.0, 100_000.0), 1_200.0, 0.0);
        for h in [0.0, 500.0, 2_500.0, 7_000.0] {
            let step = 0.5;
            let numeric =
                (correction.height_m(h + step) - correction.height_m(h - step)) / (2.0 * step);
            assert!(
                (correction.slope(h) - numeric).abs() < 1e-9,
                "{h}: {} against {numeric}",
                correction.slope(h)
            );
        }
    }

    /// A flight of the readings' own tests, climbing 98.1 m, its heights logged as pressures in
    /// air `offset_k` off standard above a pad `pad_m` above sea level, or as heights above the
    /// pad alone.
    fn flight_log(offset_k: f64, pad_m: f64, pressure: bool) -> (FlightLog, f64) {
        flight_log_grown(1.0, offset_k, pad_m, pressure)
    }

    /// [`flight_log`]'s flight grown `grown`² times as high and `grown` times as long, so its
    /// accelerations are the same, logged at the same rate.
    fn flight_log_grown(grown: f64, offset_k: f64, pad_m: f64, pressure: bool) -> (FlightLog, f64) {
        let g = STANDARD_GRAVITY_MPS2;
        // A 3 s pad: a shorter one has an error of its own in the bounds (#773).
        let shape = |at: f64| {
            let t = at - 2.0;
            if t <= 1.0 {
                0.0
            } else if t < 2.0 {
                2.0 * g * (t - 1.0).powi(2)
            } else if t < 6.0 {
                let c = t - 2.0;
                2.0 * g + 4.0 * g * c - 0.5 * g * c * c
            } else {
                (10.0 * g - 6.0 * (t - 6.0)).max(0.0)
            }
        };
        let flight = |at: f64| grown * grown * shape(at / grown);
        let air = day(offset_k, 101_325.0);
        let time_s: Vec<f64> = (0..)
            .map(|i| f64::from(i) * 0.05)
            .take_while(|at| *at <= 32.0 * grown + 1e-9)
            .collect();
        let pressures: Vec<f64> = time_s
            .iter()
            .map(|t| air.sample(pad_m + flight(*t)).unwrap().air.pressure_pa)
            .collect();
        let pad_temperature = air.sample(pad_m).unwrap().air.temperature_k;
        let pad_altitude = pressure_altitude(pressures[0]);
        let heights: Vec<f64> = pressures
            .iter()
            .map(|p| pressure_altitude(*p) - pad_altitude)
            .collect();
        let mut log = FlightLog {
            format: LogFormat::GenericTable,
            logger: "test".to_owned(),
            serial_number: None,
            firmware: None,
            flight_number: None,
            stated: Stated::default(),
            time_s: time_s.clone(),
            altitude_m: heights,
            vertical_speed_m_s: None,
            temperature_k: None,
            battery_v: None,
            channels: Vec::new(),
            events: Vec::new(),
            notes: Vec::new(),
        };
        if pressure {
            log.channels
                .push(Channel::new("p", Quantity::Pressure, time_s, pressures));
        }
        (log, pad_temperature)
    }

    /// #1052's warning says the bounds allow for a day 15 K over the standard atmosphere, that a
    /// hotter one can pass even those, and to give the day's temperature.
    /// Here the rocket tops out at 2,833 m from a sea-level pad: at 30 °C the true top lies past the
    /// 90% interval and inside the bound, at 40 °C past the bound too. Given the temperature, the
    /// corrected interval holds it on both days.
    #[test]
    fn a_hot_days_top_passes_the_bound_as_the_warning_says() {
        let grown = 5.375;
        let top_m = grown * grown * 10.0 * STANDARD_GRAVITY_MPS2;
        for (offset_k, inside_the_bound) in [(15.0, true), (25.0, false)] {
            let (log, pad_temperature_k) = flight_log_grown(grown, offset_k, 0.0, false);
            let readings = read(&log);
            let apogee = readings.apogee.value().unwrap();
            let stated = apogee.height_interval_m.unwrap();
            assert!(stated.high < top_m, "{offset_k}: {stated:?}");
            assert_eq!(
                apogee.height_m + apogee.bound_m >= top_m,
                inside_the_bound,
                "{offset_k}: {} within {}",
                apogee.height_m,
                apogee.bound_m
            );
            let given = GivenAir {
                pad_temperature_k,
                pad_pressure_pa: Some(101_325.0),
            };
            let air = known_air(&readings, given).unwrap();
            let (_, corrected) = air.apogee_height_m.value_and_interval().unwrap();
            assert!(
                corrected.low <= top_m && top_m <= corrected.high,
                "{offset_k}: {corrected:?}"
            );
        }
        let message = super::super::issues::ReadingsIssue::NoIndependentTruth.message();
        assert!(
            message.contains("15 K, about 30 °C at sea level, and a hotter day can pass"),
            "{message}"
        );
    }

    /// How far above the reading the corrected intervals of the apogee, m, and of the mean descent rate,
    /// m/s, reach whole, past the shares of their bounds.
    fn held_above(readings: &Readings) -> (f64, f64) {
        let apogee = readings.apogee.value().unwrap();
        let (_, _, above_m) = readings.slow_apogee.unwrap_or_else(|| {
            let stated = apogee.height_interval_m.unwrap();
            interval::APOGEE_HEIGHT_SHARES.part_of(apogee.height_m, apogee.bound_m, stated)
        });
        (above_m, readings.rate_parts().unwrap().2)
    }

    /// A gap at the top of the log can hide a higher top, and the interval of the corrected apogee
    /// takes in the whole of it, as the reading's own does. On a day 13 K warm the shares are a
    /// tenth of a bound on the high side, so the gap's part, taken by them, would leave the true top
    /// above the interval's end. The flight coasts to `10 g` = 98.07 m at 8 s and comes down
    /// at 6 m/s; its log holds nothing from 6.81 to 9.19 s. The descent's rate takes the gap whole
    /// too.
    #[test]
    fn a_gap_at_the_top_counts_whole_in_the_corrected_readings() {
        let (whole, pad_temperature_k) = flight_log(13.0, 0.0, false);
        let mut log = whole.clone();
        (log.time_s, log.altitude_m) = whole
            .time_s
            .iter()
            .zip(&whole.altitude_m)
            .filter(|(t, _)| !(6.81..9.19).contains(*t))
            .unzip();
        let given = GivenAir {
            pad_temperature_k,
            pad_pressure_pa: Some(101_325.0),
        };
        let readings = read(&log);
        let (above_m, above_m_s) = held_above(&readings);
        assert!(above_m > 1.0 && above_m_s > 0.5, "{above_m} {above_m_s}");
        // The fastest descent falls the hidden height too, in the time the clock's part leaves.
        let apogee = readings.apogee.value().unwrap();
        let landing = readings.landing.value().unwrap();
        let mean = landing.mean_descent_rate_m_s;
        let latest_s = apogee.time_interval_s.unwrap().high;
        let drop = mean * landing.descent_time_s + above_m;
        let fastest = drop / (landing.time_s - latest_s);
        assert!(
            (above_m_s - (fastest - mean)).abs() < 1e-9,
            "{above_m_s} against {fastest} less {mean}"
        );
        let air = known_air(&readings, given).unwrap();
        let top_m = 10.0 * STANDARD_GRAVITY_MPS2;
        let (value, interval) = air.apogee_height_m.value_and_interval().unwrap();
        assert!(value < top_m, "{value}");
        assert!(
            interval.low <= top_m && top_m <= interval.high,
            "{interval:?}"
        );
        let (_, rate) = air.descent_rate_m_s.value_and_interval().unwrap();
        assert!(rate.low <= 6.0 && 6.0 <= rate.high, "{rate:?}");

        // With no gap there is nothing to add, to the last bit.
        assert_eq!(held_above(&read(&whole)), (0.0, 0.0));
    }

    /// A logger that slows down at the top, as many do for the descent, leaves a hole there and no
    /// gap: its new interval is its own rate. The clock's part of the descent then says nothing of
    /// it, so the time the apogee could lie later in the hole counts by itself. Left out, the rate
    /// could be faster by the hidden height over the descent's time alone.
    #[test]
    fn a_hole_at_the_top_shortens_the_descent_too() {
        let (mut log, _) = flight_log(0.0, 0.0, false);
        // Every sample to 7 s, then one in 14: 0.7 s apart.
        let kept = |k: usize| k <= 140 || (k - 140).is_multiple_of(14);
        (log.time_s, log.altitude_m) = log
            .time_s
            .iter()
            .zip(&log.altitude_m)
            .enumerate()
            .filter(|(k, _)| kept(*k))
            .map(|(_, sample)| sample)
            .unzip();
        let readings = read(&log);
        let apogee = readings.apogee.value().unwrap();
        let landing = readings.landing.value().unwrap();
        let later_s = apogee.time_interval_s.unwrap().high - apogee.time_s;
        assert!(later_s >= 0.7, "{later_s}");
        let (above_m, above_m_s) = held_above(&readings);
        let hidden_alone = above_m / landing.descent_time_s;
        let late = 0.5 * 0.7 * landing.mean_descent_rate_m_s / landing.descent_time_s;
        assert!(
            above_m_s > hidden_alone + late,
            "{above_m_s} against {hidden_alone} and {late}"
        );
        // Worked by hand: the hidden height fallen too, from the latest the top could be.
        let mean = landing.mean_descent_rate_m_s;
        let latest_s = apogee.time_interval_s.unwrap().high;
        let fastest = (mean * landing.descent_time_s + above_m) / (landing.time_s - latest_s);
        assert!(
            (above_m_s - (fastest - mean)).abs() < 1e-9,
            "{above_m_s} against {fastest} less {mean}"
        );
    }

    /// A hole and a gap side by side after the top: the log slows down to one sample in 0.7 s at the
    /// top, then holds none for 2 s. The clock's part takes the gap alone, so the hole's time counts
    /// beside it. The fastest descent is then from the latest the top could be, the gap's end.
    #[test]
    fn a_hole_beside_a_gap_at_the_top_counts_too() {
        let (mut log, _) = flight_log(0.0, 0.0, false);
        // Every sample to 8 s, one at 8.7 s, then from 10.7 s on one in 14.
        let kept = |k: usize| k <= 160 || k == 174 || (k >= 214 && (k - 214).is_multiple_of(14));
        (log.time_s, log.altitude_m) = log
            .time_s
            .iter()
            .zip(&log.altitude_m)
            .enumerate()
            .filter(|(k, _)| kept(*k))
            .map(|(_, sample)| sample)
            .unzip();
        let readings = read(&log);
        let apogee = readings.apogee.value().unwrap();
        let landing = readings.landing.value().unwrap();
        let latest_s = apogee.time_interval_s.unwrap().high;
        assert!((latest_s - 10.7).abs() < 1e-9, "{latest_s}");
        let mean = landing.mean_descent_rate_m_s;
        let (above_m, above_m_s) = held_above(&readings);
        let drop = mean * landing.descent_time_s + above_m;
        let fastest = drop / (landing.time_s - latest_s);
        assert!(
            (above_m_s - (fastest - mean)).abs() < 1e-9,
            "{above_m_s} against {fastest} less {mean}"
        );
        // The gap alone would leave the hole's 0.7 s and more in the descent.
        assert!(fastest > drop / (landing.descent_time_s - 2.7), "{fastest}");
    }

    /// On a cold day the correction shrinks a height, but not what a gap could hide: a coast through
    /// it is in true meters. So the interval's high end is the shares' own and the gap, unshrunk.
    #[test]
    fn a_cold_day_doesnt_shrink_a_gap_at_the_top() {
        let (mut log, pad_temperature_k) = flight_log(-13.0, 0.0, false);
        (log.time_s, log.altitude_m) = log
            .time_s
            .iter()
            .zip(&log.altitude_m)
            .filter(|(t, _)| !(6.81..9.19).contains(*t))
            .unzip();
        let readings = read(&log);
        let apogee = readings.apogee.value().unwrap();
        let (gap_m, _) = held_above(&readings);
        assert!(gap_m > 1.0, "{gap_m}");
        let given = GivenAir {
            pad_temperature_k,
            pad_pressure_pa: Some(101_325.0),
        };
        let air = known_air(&readings, given).unwrap();
        let (value, interval) = air.apogee_height_m.value_and_interval().unwrap();
        let factor = value / apogee.height_m;
        assert!(factor < 0.97, "{factor}");
        let own = interval::KNOWN_AIR_APOGEE_HEIGHT_SHARES
            .for_offset(air.offset_k)
            .interval(value, (apogee.bound_m - gap_m) * factor)
            .unwrap();
        assert!(
            (interval.high - own.high - gap_m).abs() < 1e-9,
            "{interval:?} against {own:?} and {gap_m}"
        );
        assert!((interval.low - own.low).abs() < 1e-9);
    }

    /// A log whose clock jumped on by 2 s on the way down reads the descent long and slow. How
    /// much faster it could have been goes whole into the corrected rate's interval as into the
    /// reading's own: 98.07 m in 16.34 s is 6 m/s, which the shares alone left above its end.
    #[test]
    fn a_clock_that_jumped_in_the_descent_counts_whole_in_the_corrected_rate() {
        let (mut log, pad_temperature_k) = flight_log(13.0, 0.0, false);
        for time in log.time_s.iter_mut().filter(|time| **time >= 14.0) {
            *time += 2.0;
        }
        let readings = read(&log);
        let (above_m, above_m_s) = held_above(&readings);
        assert!(above_m == 0.0 && above_m_s > 0.5, "{above_m} {above_m_s}");
        let given = GivenAir {
            pad_temperature_k,
            pad_pressure_pa: Some(101_325.0),
        };
        let air = known_air(&readings, given).unwrap();
        let (value, interval) = air.descent_rate_m_s.value_and_interval().unwrap();
        assert!(value < 6.0, "{value}");
        assert!(interval.low <= 6.0 && 6.0 <= interval.high, "{interval:?}");
    }

    /// A day read a little warmer than −10 K may be one colder than it, whose corrected heights
    /// read low. Its apogee's interval reaches as far above the corrected height as a cold
    /// day's, and as far below it as a middle day's. An upper end that falls short is the
    /// flattering side for a waiver: this pins that the day keeps the cold band's.
    #[test]
    fn a_day_read_near_minus_10_k_keeps_a_cold_days_reach_above() {
        let (log, pad_temperature) = flight_log(-9.0, 1_000.0, true);
        let readings = read(&log);
        let air = known_air(
            &readings,
            GivenAir {
                pad_temperature_k: pad_temperature,
                pad_pressure_pa: None,
            },
        )
        .unwrap();
        assert!(
            -10.0 < air.offset_k && air.offset_k < -8.0,
            "{}",
            air.offset_k
        );
        let apogee = readings.apogee.value().unwrap();
        let (value, interval) = air.apogee_height_m.value_and_interval().unwrap();
        let scale = apogee.bound_m * value / apogee.height_m;
        let shares = interval::KNOWN_AIR_APOGEE_HEIGHT_SHARES;
        assert!(shares.cold.low < shares.middle.low);
        assert!(shares.middle.high > shares.cold.high);
        let reach = Shares {
            low: shares.cold.low,
            high: shares.middle.high,
        };
        assert_eq!(interval, reach.interval(value, scale).unwrap());
        // The middle band's own interval ends below it.
        assert!(shares.middle.interval(value, scale).unwrap().high < interval.high);
    }

    /// On a warm day the corrected readings lie above the log's, by the correction's own
    /// factors, each with an interval about it from the known air's shares; on a cold day below.
    /// A warm day's heights read low, the flattering side for a waiver, so the correction must
    /// raise them: this pins which way it moves them.
    #[test]
    fn a_warm_days_readings_are_raised_and_a_cold_days_lowered() {
        for (offset, warm) in [(14.0, true), (-14.0, false)] {
            let (log, pad_temperature) = flight_log(offset, 1_000.0, true);
            let readings = read(&log);
            let air = known_air(
                &readings,
                GivenAir {
                    pad_temperature_k: pad_temperature,
                    pad_pressure_pa: None,
                },
            )
            .unwrap();
            assert_eq!(air.pad_altitude_from, PadAltitudeFrom::LogPressure);
            assert!((air.offset_k - offset).abs() < 0.5, "{}", air.offset_k);
            let apogee = readings.apogee.value().unwrap();
            let speed = readings.max_speed.value().unwrap();
            let landing = readings.landing.value().unwrap();
            for (corrected, reading, bound, shares) in [
                (
                    air.apogee_height_m,
                    apogee.height_m,
                    apogee.bound_m,
                    interval::KNOWN_AIR_APOGEE_HEIGHT_SHARES.for_offset(air.offset_k),
                ),
                (
                    air.top_speed_m_s,
                    speed.speed_m_s,
                    speed.bound_m_s,
                    interval::KNOWN_AIR_TOP_SPEED_SHARES.for_offset(air.offset_k),
                ),
                (
                    air.descent_rate_m_s,
                    landing.mean_descent_rate_m_s,
                    landing.mean_descent_rate_bound_m_s,
                    interval::KNOWN_AIR_DESCENT_RATE_SHARES.for_offset(air.offset_k),
                ),
            ] {
                let (value, interval) = corrected.value_and_interval().unwrap();
                assert_eq!(value > reading, warm, "{offset}: {value} from {reading}");
                // By about the day's offset over the pad's temperature.
                let share = value / reading - 1.0;
                assert!((share.abs() - 14.0 / 281.65).abs() < 0.003, "{share}");
                let scale = bound * (value / reading);
                assert_eq!(
                    interval,
                    shares.interval(value, scale).unwrap(),
                    "{offset}: {value}"
                );
            }
            // The correction brings the log's apogee to the flight's own 98.1 m, within the
            // running median's cut of a peak.
            let (height, _) = air.apogee_height_m.value_and_interval().unwrap();
            assert!(
                (height - 10.0 * STANDARD_GRAVITY_MPS2).abs() < 0.5,
                "{height}"
            );
        }
    }

    /// A log with no pressure at the pad needs the pad's pressure given, and takes it; one with
    /// both takes its own. A temperature or a pressure no pad's air has is refused.
    #[test]
    fn the_pads_altitude_comes_from_the_log_or_the_pressure_given() {
        let (log, pad_temperature) = flight_log(10.0, 800.0, false);
        let readings = read(&log);
        let given = |pad_pressure_pa| GivenAir {
            pad_temperature_k: pad_temperature,
            pad_pressure_pa,
        };
        assert_eq!(
            known_air(&readings, given(None)),
            Err(KnownAirError::NoPadAltitude)
        );
        let air = known_air(&readings, given(Some(92_000.0))).unwrap();
        assert_eq!(air.pad_altitude_from, PadAltitudeFrom::GivenPressure);
        assert!((air.pad_pressure_altitude_m - pressure_altitude(92_000.0)).abs() < 1e-9);
        let (log, _) = flight_log(10.0, 800.0, true);
        let air = known_air(&read(&log), given(Some(92_000.0))).unwrap();
        assert_eq!(air.pad_altitude_from, PadAltitudeFrom::LogPressure);
        for bad in [f64::NAN, 173.0, 373.2] {
            let refused = known_air(
                &readings,
                GivenAir {
                    pad_temperature_k: bad,
                    pad_pressure_pa: Some(92_000.0),
                },
            );
            assert!(
                matches!(refused, Err(KnownAirError::PadTemperature(_))),
                "{bad}"
            );
        }
        for bad in [f64::NAN, 22_000.0, 111_000.0] {
            assert!(
                matches!(
                    known_air(&readings, given(Some(bad))),
                    Err(KnownAirError::PadPressure(_))
                ),
                "{bad}"
            );
        }
    }

    /// A pressure reduced to sea level, given for a log that states a ground elevation of 1,200 m,
    /// is refused, not warned on; the station's own pressure at that field is taken. Without the
    /// check the sea-level pressure makes the corrected apogee read low, the flattering side for a
    /// waiver, which the log that states no elevation shows (#1787).
    #[test]
    fn a_sea_level_pressure_given_for_a_high_field_is_refused() {
        const FIELD_M: f64 = 1_200.0;
        for (offset_k, sea_level_pa) in [
            (0.0, 101_325.0),
            (12.0, 98_000.0),
            (-12.0, 104_000.0),
            (8.0, 96_000.0),
        ] {
            let station_pa = day(offset_k, sea_level_pa)
                .sample(FIELD_M)
                .unwrap()
                .air
                .pressure_pa;
            let (mut log, pad_temperature) = flight_log(offset_k, FIELD_M, false);
            let given = |pressure_pa| GivenAir {
                pad_temperature_k: pad_temperature,
                pad_pressure_pa: Some(pressure_pa),
            };
            // No stated elevation: nothing to check either pressure against, and the sea-level
            // one lowers the corrected apogee.
            let unchecked = read(&log);
            let apogee = |pressure_pa| {
                let air = known_air(&unchecked, given(pressure_pa)).unwrap();
                air.apogee_height_m.value_and_interval().unwrap().0
            };
            assert!(
                apogee(sea_level_pa) < apogee(station_pa),
                "{offset_k} K, {sea_level_pa} Pa"
            );
            log.stated.ground_elevation_msl_m = Some(FIELD_M);
            let readings = read(&log);
            let refused = known_air(&readings, given(sea_level_pa));
            assert_eq!(
                refused,
                Err(KnownAirError::GivenPressureOffGround {
                    pressure_pa: sea_level_pa,
                    pressure_altitude_m: pressure_altitude(sea_level_pa),
                    ground_elevation_m: FIELD_M,
                }),
                "{offset_k} K, {sea_level_pa} Pa"
            );
            let air = known_air(&readings, given(station_pa)).unwrap();
            assert_eq!(air.pad_altitude_from, PadAltitudeFrom::GivenPressure);
            assert!((air.pad_pressure_altitude_m - pressure_altitude(station_pa)).abs() < 1e-9);
        }
    }

    /// What the check leaves: a sea-level pressure given for a field within the reach is taken,
    /// and at a 499 m field on a day of standard pressure lowers the corrected apogee by
    /// `L · 499 m / T_std` and the turn to geometric height, 1.14%. Against a surveyed elevation a day of low pressure lets a
    /// higher field through: 700 m at 985 hPa, about 1.6% low.
    #[test]
    fn a_sea_level_pressure_given_for_a_low_field_is_taken_and_reads_a_percent_low() {
        const FIELD_M: f64 = 499.0;
        let (mut log, pad_temperature) = flight_log(0.0, FIELD_M, false);
        log.stated.ground_elevation_msl_m = Some(FIELD_M);
        let readings = read(&log);
        let apogee = |pressure_pa: f64| {
            let given = GivenAir {
                pad_temperature_k: pad_temperature,
                pad_pressure_pa: Some(pressure_pa),
            };
            let air = known_air(&readings, given).unwrap();
            air.apogee_height_m.value_and_interval().unwrap().0
        };
        let station_pa = day(0.0, 101_325.0).sample(FIELD_M).unwrap().air.pressure_pa;
        let low_by = 1.0 - apogee(101_325.0) / apogee(station_pa);
        let expected = STANDARD_LAPSE_K_PER_M * FIELD_M / STANDARD_SEA_LEVEL_K;
        assert!(
            (low_by - expected).abs() < 2e-4,
            "{low_by} against {expected}"
        );
        assert!((0.0114..0.01145).contains(&low_by), "{low_by}");

        const HIGHER_M: f64 = 700.0;
        let low_day = day(0.0, 98_500.0);
        let (mut log, pad_temperature) = flight_log(0.0, HIGHER_M, false);
        log.stated.ground_elevation_msl_m = Some(HIGHER_M);
        let readings = read(&log);
        let apogee = |pressure_pa: f64| {
            let given = GivenAir {
                pad_temperature_k: pad_temperature,
                pad_pressure_pa: Some(pressure_pa),
            };
            let air = known_air(&readings, given).unwrap();
            air.apogee_height_m.value_and_interval().unwrap().0
        };
        let station_pa = low_day.sample(HIGHER_M).unwrap().air.pressure_pa;
        let low_by = 1.0 - apogee(98_500.0) / apogee(station_pa);
        assert!((0.0159..0.0161).contains(&low_by), "{low_by}");
        // On a day of standard pressure that field's sea-level pressure is refused.
        let refused = known_air(
            &readings,
            GivenAir {
                pad_temperature_k: pad_temperature,
                pad_pressure_pa: Some(101_325.0),
            },
        );
        assert!(
            matches!(refused, Err(KnownAirError::GivenPressureOffGround { .. })),
            "{refused:?}"
        );
    }

    /// The pressure given is refused past [`GIVEN_PRESSURE_GROUND_REACH_M`] on either side of the
    /// stated ground elevation, and taken up to it. A stated elevation that isn't a finite
    /// number checks nothing. A log whose own pressure at the pad is taken doesn't use the
    /// pressure given, so it isn't checked. A log too short to read keeps its stated elevation.
    #[test]
    fn the_pressure_given_is_held_to_the_stated_ground_elevation() {
        let (mut log, pad_temperature) = flight_log(5.0, 800.0, false);
        let given = GivenAir {
            pad_temperature_k: pad_temperature,
            pad_pressure_pa: Some(92_000.0),
        };
        let altitude = pressure_altitude(92_000.0);
        let mut stating = |elevation_m: f64| {
            log.stated.ground_elevation_msl_m = Some(elevation_m);
            known_air(&read(&log), given)
        };
        let reach = GIVEN_PRESSURE_GROUND_REACH_M;
        for inside in [-reach + 0.001, -250.0, 0.0, 250.0, reach - 0.001] {
            let air = stating(altitude + inside).unwrap();
            assert_eq!(
                air.pad_altitude_from,
                PadAltitudeFrom::GivenPressure,
                "{inside}"
            );
        }
        for outside in [-1e300, -reach - 0.001, reach + 0.001, 9_000.0] {
            assert!(
                matches!(
                    stating(altitude + outside),
                    Err(KnownAirError::GivenPressureOffGround { .. })
                ),
                "{outside}"
            );
        }
        for no_number in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert!(stating(no_number).is_ok(), "{no_number}");
        }
        let (mut log, _) = flight_log(5.0, 800.0, true);
        log.stated.ground_elevation_msl_m = Some(3_000.0);
        let air = known_air(&read(&log), given).unwrap();
        assert_eq!(air.pad_altitude_from, PadAltitudeFrom::LogPressure);
        // Every reading withheld, the stated elevation is still the log's: the pressure given
        // is refused there too, before a factor is printed.
        log.channels.clear();
        log.time_s.truncate(2);
        log.altitude_m.truncate(2);
        let short = read(&log);
        assert!(short.apogee.value().is_none());
        assert_eq!(short.stated_ground_elevation_m, Some(3_000.0));
        assert!(matches!(
            known_air(&short, given),
            Err(KnownAirError::GivenPressureOffGround { .. })
        ));
    }

    /// A log with a barometric altitude above sea level and no pressure takes the pad's from it.
    /// One far outside the heights a pad's pressure may give (a wrong offset in the logger's
    /// setup) isn't used: the pressure given is, and with none the correction is refused, not
    /// scaled by a wrong factor.
    #[test]
    fn the_logs_altitude_above_sea_level_is_held_to_a_pads() {
        let msl_log = |pad_msl_m: f64| {
            let (mut log, pad_temperature) = flight_log(10.0, 800.0, false);
            let msl: Vec<f64> = log.altitude_m.iter().map(|h| h + pad_msl_m).collect();
            log.channels.push(Channel::new(
                "msl",
                Quantity::AltitudeMsl,
                log.time_s.clone(),
                msl,
            ));
            (read(&log), pad_temperature)
        };
        let (readings, pad_temperature) = msl_log(800.0);
        let air = known_air(
            &readings,
            GivenAir {
                pad_temperature_k: pad_temperature,
                pad_pressure_pa: Some(50_000.0),
            },
        )
        .unwrap();
        assert_eq!(air.pad_altitude_from, PadAltitudeFrom::LogAltitudeMsl);
        assert!((air.pad_pressure_altitude_m - 800.0).abs() < 1e-6);

        let (readings, pad_temperature) = msl_log(-9_000.0);
        let given = |pad_pressure_pa| GivenAir {
            pad_temperature_k: pad_temperature,
            pad_pressure_pa,
        };
        let air = known_air(&readings, given(Some(92_000.0))).unwrap();
        assert_eq!(air.pad_altitude_from, PadAltitudeFrom::GivenPressure);
        assert!((air.pad_pressure_altitude_m - pressure_altitude(92_000.0)).abs() < 1e-9);
        assert!(matches!(
            known_air(&readings, given(None)),
            Err(KnownAirError::LogPadAltitude(h)) if (h + 9_000.0).abs() < 1e-6
        ));
        let (readings, _) = msl_log(12_000.0);
        assert!(matches!(
            known_air(&readings, given(None)),
            Err(KnownAirError::LogPadAltitude(_))
        ));
    }

    /// A top speed the correction raises to the transonic speed or past it is withheld, as the
    /// reading itself would be; the same speed on a cold day, lowered, is corrected. A warm day
    /// raises speeds, so this is the refusal on the side that matters.
    #[test]
    fn a_top_speed_raised_past_the_transonic_speed_is_withheld() {
        for (offset, transonic) in [(14.0, true), (-14.0, false)] {
            let (log, pad_temperature) = flight_log(offset, 1_000.0, true);
            let mut readings = read(&log);
            let Reading::Read(speed) = &mut readings.max_speed else {
                panic!("the test flight's top speed is read");
            };
            // Just under the transonic speed as logged: the warm day's factor (about 1.05)
            // carries it past, the cold day's keeps it under.
            speed.speed_m_s = TRANSONIC_SPEED_M_S - 1.0;
            let air = known_air(
                &readings,
                GivenAir {
                    pad_temperature_k: pad_temperature,
                    pad_pressure_pa: None,
                },
            )
            .unwrap();
            if transonic {
                assert_eq!(
                    air.top_speed_m_s,
                    Corrected::Uncorrected(Uncorrected::Transonic)
                );
            } else {
                let (value, _) = air.top_speed_m_s.value_and_interval().unwrap();
                assert!(value < TRANSONIC_SPEED_M_S - 1.0, "{value}");
            }
        }
    }

    /// A refused value prints in a few characters whatever its size, and a small one to two
    /// decimals.
    #[test]
    fn a_refused_value_prints_short() {
        for (value, text) in [
            (-26.850_000_000_000_023, "-26.85"),
            (1e300, "1.000e300"),
            (f64::INFINITY, "inf"),
            (f64::NAN, "NaN"),
            (-0.0, "-0"),
            (500.0, "500"),
        ] {
            assert_eq!(shown(value), text);
        }
        let error = KnownAirError::PadTemperature(1e300).to_string();
        assert!(error.len() < 120, "{error}");
    }

    /// A pad just below the tropopause leaves the climb above it: nothing is corrected.
    #[test]
    fn a_climb_past_the_tropopause_is_not_corrected() {
        let (log, _) = flight_log(0.0, 0.0, false);
        let readings = read(&log);
        let air = known_air(
            &readings,
            GivenAir {
                pad_temperature_k: 220.0,
                pad_pressure_pa: Some(22_800.0),
            },
        )
        .unwrap();
        for corrected in [air.apogee_height_m, air.top_speed_m_s, air.descent_rate_m_s] {
            assert_eq!(
                corrected,
                Corrected::Uncorrected(Uncorrected::AboveTropopause)
            );
        }
    }

    /// Corrected readings `offset_k` off standard, each of the three read or not as `read` says
    /// (apogee, top speed, descent rate): what [`KnownAir::issues`] reads.
    fn corrected_air(offset_k: f64, read: [bool; 3]) -> KnownAir {
        let reading = |is: bool| {
            if is {
                Corrected::Read {
                    value: 100.0,
                    interval: Interval {
                        low: 95.0,
                        high: 105.0,
                    },
                }
            } else {
                Corrected::Uncorrected(Uncorrected::NotRead)
            }
        };
        KnownAir {
            pad_temperature_k: 288.15 + offset_k,
            pad_pressure_altitude_m: 0.0,
            pad_altitude_from: PadAltitudeFrom::LogPressure,
            pad_standard_temperature_k: 288.15,
            offset_k,
            factor: (288.15 + offset_k) / 288.15,
            apogee_height_m: reading(read[0]),
            top_speed_m_s: reading(read[1]),
            descent_rate_m_s: reading(read[2]),
        }
    }

    fn numbers(air: &KnownAir) -> Vec<u32> {
        air.issues()
            .into_iter()
            .map(KnownAirIssue::number)
            .collect()
    }

    /// Each issue warns on its own side of its condition and not on the other (ADR-414,
    /// M10.2b9): #1782 and #1788 on any reading corrected; #1888 on a corrected apogee or
    /// descent rate past [`COLD_DAY_ISSUE_OFFSET_K`], its edge exclusive, and on an offset that
    /// isn't a number; #1805 on a corrected apogee or descent rate on any day; #1790 on a
    /// corrected top speed alone. None warns with nothing corrected.
    /// A day given no more than 12.9 K under standard doesn't warn of #1888, in the cold band or
    /// out of it (ADR-416).
    #[test]
    fn each_corrected_readings_issue_warns_on_its_side_of_its_condition() {
        let all = [true; 3];
        assert_eq!(numbers(&corrected_air(0.0, all)), [1782, 1788, 1790, 1805]);
        assert_eq!(numbers(&corrected_air(25.0, all)), [1782, 1788, 1790, 1805]);
        // The cold day's edge, −12.9 K: exclusive, as the envelope's edges are.
        assert!((COLD_DAY_ISSUE_OFFSET_K + 12.9).abs() < 1e-12);
        let edge = COLD_DAY_ISSUE_OFFSET_K;
        // Up to the line, on either side of the cold band's edge at −10 K: no warning of the
        // cold day.
        for fitted in [-7.95, -9.9, -10.5, -12.0] {
            assert_eq!(
                numbers(&corrected_air(fitted, all)),
                [1782, 1788, 1790, 1805]
            );
        }
        assert_eq!(numbers(&corrected_air(edge, all)), [1782, 1788, 1790, 1805]);
        assert_eq!(
            numbers(&corrected_air(edge + 0.05, all)),
            [1782, 1788, 1790, 1805]
        );
        assert_eq!(
            numbers(&corrected_air(edge - 0.05, all)),
            [1782, 1788, 1790, 1805, 1888]
        );
        assert_eq!(
            numbers(&corrected_air(f64::NAN, all)),
            [1782, 1788, 1790, 1805, 1888]
        );
        // The cold day bears on the height and the descent rate: either one corrected warns.
        let cold = -14.0;
        assert_eq!(
            numbers(&corrected_air(cold, [true, false, false])),
            [1782, 1788, 1805, 1888]
        );
        assert_eq!(
            numbers(&corrected_air(cold, [false, false, true])),
            [1782, 1788, 1805, 1888]
        );
        // A top speed alone: the humid field, not the cold day nor the humid field's heights.
        assert_eq!(
            numbers(&corrected_air(cold, [false, true, false])),
            [1782, 1788, 1790]
        );
        assert_eq!(
            numbers(&corrected_air(0.0, [false, true, false])),
            [1782, 1788, 1790]
        );
        // The humid field's heights (#1805) on a warm day too, on either one corrected.
        assert_eq!(
            numbers(&corrected_air(12.0, [true, false, false])),
            [1782, 1788, 1805]
        );
        assert_eq!(
            numbers(&corrected_air(12.0, [false, false, true])),
            [1782, 1788, 1805]
        );
        assert!(numbers(&corrected_air(cold, [false; 3])).is_empty());
        assert!(numbers(&corrected_air(0.0, [false; 3])).is_empty());
    }

    /// Each issue's message starts with its own number, and its page is the issue's.
    #[test]
    fn each_corrected_readings_issue_names_itself() {
        for issue in KnownAirIssue::ALL {
            let number = issue.number();
            assert!(
                issue.message().starts_with(&format!("issue #{number}: ")),
                "{}",
                issue.message()
            );
            assert!(issue.url().ends_with(&format!("/issues/{number}")));
        }
        // The cold day's figures are the library's own, so one moved moves its message too.
        let cold = KnownAirIssue::ColdDay.message();
        for figure in [
            interval::KNOWN_AIR_FITTED_DAYS_K,
            interval::KNOWN_AIR_EDGE_REACH_K,
        ] {
            assert!(cold.contains(&format!(" {figure} K ")), "{figure}: {cold}");
        }
        let mut numbers: Vec<u32> = KnownAirIssue::ALL.map(KnownAirIssue::number).to_vec();
        numbers.sort_unstable();
        assert_eq!(numbers, KnownAirIssue::ALL.map(KnownAirIssue::number));
    }

    /// Through the log: a day 14 K colder than standard warns of #1888 and one 14 K warmer
    /// doesn't, nor one 12 K colder, inside the days fitted; each warns of the other four, the
    /// log's three readings all corrected.
    #[test]
    fn a_cold_logged_day_warns_of_its_band_and_a_warm_one_does_not() {
        for (offset, want) in [
            (-14.0, vec![1782, 1788, 1790, 1805, 1888]),
            (-12.0, vec![1782, 1788, 1790, 1805]),
            (14.0, vec![1782, 1788, 1790, 1805]),
        ] {
            let (log, pad_temperature) = flight_log(offset, 1_000.0, true);
            let air = known_air(
                &read(&log),
                GivenAir {
                    pad_temperature_k: pad_temperature,
                    pad_pressure_pa: None,
                },
            )
            .unwrap();
            assert_eq!(numbers(&air), want, "{offset} K");
        }
    }

    /// #1942's done-when: the latitude's part of the turn to geometric height, pinned in sign
    /// and size at 32° and 41° N (the issue's 0.12% at 31.9° N and 0.04% at 40.8° N, the
    /// latitudes of the soundings), and its turn of sign near 45.5°: low below, high above
    /// (about 0.03% at 49° N). The same at the south's latitudes, normal gravity being
    /// symmetric.
    #[test]
    fn the_latitudes_part_of_the_turn_to_geometric_height() {
        let share = |deg: f64| standard_gravity_shortfall(deg).unwrap();
        // 1 − γ(φ)/g₀ by Somigliana's formula; the reading low by that share.
        assert!(
            (share(32.0) - 0.001_204).abs() < 0.000_002,
            "{}",
            share(32.0)
        );
        assert!(
            (share(41.0) - 0.000_414).abs() < 0.000_002,
            "{}",
            share(41.0)
        );
        assert!(
            (share(31.9) * 100.0 - 0.12).abs() < 0.005,
            "{}",
            share(31.9)
        );
        assert!(
            (share(40.8) * 100.0 - 0.04).abs() < 0.005,
            "{}",
            share(40.8)
        );
        assert!(
            (share(25.0) * 100.0 - 0.17).abs() < 0.005,
            "{}",
            share(25.0)
        );
        assert!(
            (share(49.0) * 100.0 + 0.03).abs() < 0.005,
            "{}",
            share(49.0)
        );
        assert!(share(45.0) > 0.0 && share(46.0) < 0.0);
        assert_eq!(share(-32.0), share(32.0));
        assert!(standard_gravity_shortfall(91.0).is_none());
        assert!(standard_gravity_shortfall(f64::NAN).is_none());
        // The warning on any corrected reading names it with the figures it quotes.
        let message = KnownAirIssue::ThermometerAndPad.message();
        assert!(message.contains("(#1942: "), "{message}");
        for figure in [
            "0.04% at 40.8° N",
            "0.17% at 25° N",
            "0.03% at 49° N",
            "45.5°",
        ] {
            assert!(message.contains(figure), "{figure}: {message}");
        }
    }

    /// The top speed's humid-field warning names #1977 beside #1790, on the same condition.
    #[test]
    fn the_humid_fields_warning_names_the_humid_draws_misses() {
        let message = KnownAirIssue::HumidField.message();
        assert!(message.starts_with("issue #1790: "), "{message}");
        assert!(message.contains("(#1977: "), "{message}");
        assert!(
            message.contains("more often than 1 time in 20"),
            "{message}"
        );
    }
}
