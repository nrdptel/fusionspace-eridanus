//! Whether levels read from a file could be one column of the Earth's air.
//!
//! A sounding or a forecast can be damaged, or hold a number in another unit than it says, and
//! still read: 860 hPa as 86,000 hPa, or a wind of 18,882 m/s after one bit flips. Every weather
//! reader holds its levels to [`check_column`], so there is one set of limits:
//!
//! 1. **Each level's own numbers** lie within what the Earth's air has shown
//!    ([`ColumnLevel::out_of_range`]).
//! 2. **The levels fit each other.** The height between two levels is the thickness the
//!    hypsometric equation gives the air between their pressures (WMO-No. 8 (2023), Vol. I,
//!    eqs. 12.17 and 12.18), within [`THICKNESS_SHARE`] and [`THICKNESS_SLACK_M`]. A model's ground
//!    is given more room ([`GROUND_SHARE`]). Nor is the air above the ground denser than the air
//!    under it, which would overturn ([`OVERTURNING_K_PER_M`]), nor far warmer than it
//!    ([`INVERSION_K`]): that tells one level's wrong temperature.
//! 3. **The lowest level's pressure is one its height has had** ([`recorded_pressures_pa`]). Levels
//!    whose pressures are all 100 times too small still fit each other; this is what tells them.
//!
//! A level that fails 1 or 2 is left out, for the reader to list. A column that fails as a whole
//! is refused ([`ColumnError`]), as nothing says which of its numbers are right. The refusal of a
//! model's column names the unit the numbers look to be in, when one mistaken unit explains it.
//!
//! The limits come from MIL-HDBK-310 (1997), *Global Climatic Data for Developing Military
//! Products*, section 5.3.1: the highest and lowest values recorded at each height to 30 km, and
//! above that the values passed 1% of the time in the worst place and month. It leaves out
//! Antarctica, whose record cold comes from the World Meteorological Organization's archive of
//! weather extremes.
//!
//! > **How far to trust it.** It catches gross errors only. A wrong number that stays within the
//! > limits and the allowances is kept: a wind of 30 m/s that should be 15 m/s; a height 30 m off,
//! > and 5% of the layer more; or a temperature. Where the levels are 250 m apart, one level of a
//! > model's can read 11.9 K too cold, one of a balloon's 16.9 K, and the ground of either 49 K. More
//! > passes where they are farther apart. Nothing here looks at the wind's direction.

use std::fmt;

use hpr_core::gravity::STANDARD_GRAVITY_MPS2;

use crate::moist::{WATER_VAPOR_MOLECULAR_WEIGHT_KG_PER_KMOL, saturation_vapor_pressure_pa};
use crate::ussa76::{DRY_AIR_GAS_CONSTANT_J_PER_KG_K, SEA_LEVEL_MOLECULAR_WEIGHT_KG_PER_KMOL};

/// The most levels the chain of levels that fit may skip at a time. In a balloon's sounding it is
/// also the most that may follow the chain's end: more mean the end, or all of them, are wrong (a
/// block of heights 1 km off), and the sounding is refused. In a balloon's file with a row a second,
/// 10 rows are some 50 m of its climb; in a coded message they can span kilometers.
pub const MAX_MISFITS: usize = 10;

/// The share of a layer's hypsometric thickness a level's height may miss it by, beyond rounding
/// and [`THICKNESS_SLACK_M`]: 5%, for a layer whose inner levels are missing, which the mean of its
/// two ends' temperatures gives less well. A model's file may hold few levels, far apart: a layer
/// whose bottom has over e times its top's pressure (some 7 km deep) is given 5% for each factor of
/// e there, as the mean of two ends says less the further apart they are. A balloon's rows are close,
/// so a layer that deep lost its rows' temperatures, and stays held to 5%.
///
/// A judgment. The standard atmosphere's own layer from 1,000 to 100 hPa is 5.4% thinner than its
/// two ends say, where this allows 11.5%.
pub const THICKNESS_SHARE: f64 = 0.05;

/// The fall of temperature with height, K/m, at which air is as dense as the air under it:
/// `g₀/R_d`, 34.2 K/km, the *autoconvective lapse rate*. Setting `dρ/dz = 0` in the ideal gas law
/// `p = ρ R_d T_v` and the hydrostatic equation `dp/dz = −ρ g₀` gives `dT_v/dz = −g₀/R_d`. Air that
/// cools faster than this with height is top-heavy and turns over by itself. That none but the few
/// meters over hot ground holds it is a judgment.
///
/// It tells one level's wrong temperature, which the thickness can't where the levels are close: 40 K
/// too warm at 800 hPa moves a 250 m layer's thickness by 18 m, but asks for 160 K/km above it.
pub const OVERTURNING_K_PER_M: f64 = STANDARD_GRAVITY_MPS2 / DRY_AIR_GAS_CONSTANT_J_PER_KG_K;

/// How much colder than [`OVERTURNING_K_PER_M`] allows a model's level may be than one under it, K:
/// 5 K, a judgment.
pub const OVERTURNING_SLACK_MODEL_K: f64 = 5.0;

/// The room a model's ground has on top of [`OVERTURNING_SLACK_MODEL_K`], K: 10 K, a judgment. Its
/// temperature is the air's 2 m up, over ground the sun can heat.
pub const OVERTURNING_SLACK_GROUND_K: f64 = 10.0;

/// The same as [`OVERTURNING_SLACK_MODEL_K`] for a balloon's row, K: 10 K, a judgment. Its rows can
/// be meters apart, and a sensor wet from a cloud reads cold as it dries.
pub const OVERTURNING_SLACK_BALLOON_K: f64 = 10.0;

/// How much warmer a level may be than one under it, K, beyond [`INVERSION_K_PER_M`]: 45 K, a
/// judgment. Cold ground lies under warmer air, an *inversion*. This is what tells a ground read far
/// too cold, such as −60 °C under air at 7 °C, since no level lies under the ground to overturn.
pub const INVERSION_K: f64 = 45.0;

/// What a level may be warmer than one under it by for each meter between them, K/m, beyond
/// [`INVERSION_K`]: 10 K/km, a judgment, for levels far apart.
pub const INVERSION_K_PER_M: f64 = 0.010;

/// The meters a level's height may miss its layer's thickness by, beyond the share and the
/// pressures' rounding: 30 m. A coded message's heights from 500 hPa up are rounded to 10 m; a
/// height 30 m off misplaces its level by as much as a pressure error of 0.33% to 0.55% (the air's
/// scale height, the climb over which pressure falls by a factor of e, is 5.5 to 9 km), so the check
/// is for gross errors, not for these.
pub const THICKNESS_SLACK_M: f64 = 30.0;

/// How much more a model's ground may miss the level above it by, as a share of the ground's height
/// above sea level: 15%.
///
/// A judgment. A forecast service can work a site's pressure out from sea level's, with the
/// temperature at 2 m standing for the air between. That air's temperature wrong by a share moves
/// the ground by the same share of its height, and 40 K of 270 K is 15%.
pub const GROUND_SHARE: f64 = 0.15;

/// The highest pressure a level may have, Pa: 1,200 hPa. The highest recorded at sea level is
/// 1,084 hPa (MIL-HDBK-310, 5.3.1.12.1), and the lowest land, the Dead Sea's shore at about
/// −430 m, adds some 5%.
pub const MAX_PRESSURE_PA: f64 = 120_000.0;

/// The lowest pressure a level may have, Pa: 0.001 hPa. The lowest of a forecast's levels is
/// 0.01 hPa (GFS), about 80 km up; there MIL-HDBK-310 (5.3.1.13.2) gives 0.0035 to 0.015 hPa.
pub const MIN_PRESSURE_PA: f64 = 0.1;

/// The warmest a level may be, K: 80 °C. The warmest recorded is 58 °C, at the ground
/// (MIL-HDBK-310, 5.3.1.1.1).
pub const MAX_TEMPERATURE_K: f64 = 80.0 + 273.15;

/// The coldest a level may be up to [`LOW_LEVELS_TO_M`], K: −95 °C. The coldest recorded at the ground
/// is −89.2 °C, at Vostok in Antarctica, 3.5 km up, in 1983 (the World Meteorological Organization's
/// archive of weather extremes). Outside Antarctica it is −68 °C at sea level, and at 1 to 4 km no
/// colder than −54 °C (MIL-HDBK-310, 5.3.1.2.1). Files that write −99 or −999 for a number they
/// don't have are told by it.
pub const MIN_TEMPERATURE_LOW_K: f64 = -95.0 + 273.15;

/// The coldest a level may be from [`LOW_LEVELS_TO_M`] to [`RECORDS_TO_M`], K: −110 °C. The coldest
/// recorded there is −88 °C, at 18 km (MIL-HDBK-310, 5.3.1.2.1), Antarctica left out; the rest is
/// margin.
pub const MIN_TEMPERATURE_K: f64 = -110.0 + 273.15;

/// The coldest a level may be above [`RECORDS_TO_M`], K: −150 °C. No record is given there, and
/// −145 °C is passed 1% of the time at 80 km in the worst place and month (MIL-HDBK-310,
/// 5.3.1.2.2).
pub const MIN_TEMPERATURE_ALOFT_K: f64 = -150.0 + 273.15;

/// The geopotential heights a level may have, m: from −1,000 m (the Dead Sea's shore is at about
/// −430 m, and a model gives levels some way under the ground) to 90 km, past a forecast's top
/// level.
pub const HEIGHTS_M: (f64, f64) = (-1_000.0, 90_000.0);

/// The fastest wind a level may have up to [`LOW_LEVELS_TO_M`], m/s. The fastest recorded there are
/// 95 m/s at the ground, 57 m/s at 2 km and 76 m/s at 4 km (MIL-HDBK-310, 5.3.1.7.1); the rest is
/// margin, wide for a hurricane's gusts.
pub const MAX_WIND_LOW_M_S: f64 = 130.0;

/// The geopotential height, m, up to which [`MAX_WIND_LOW_M_S`] and [`MIN_TEMPERATURE_LOW_K`] hold:
/// 5 km. The record winds grow from 76 m/s at 4 km to 92 at 6 km and 129 at 8 km (MIL-HDBK-310,
/// 5.3.1.7.1).
pub const LOW_LEVELS_TO_M: f64 = 5_000.0;

/// The fastest wind a level may have from [`LOW_LEVELS_TO_M`] to [`RECORDS_TO_M`], m/s. The
/// fastest recorded to 30 km is 153 m/s, at 10 km (MIL-HDBK-310, 5.3.1.7.1); the rest is margin.
pub const MAX_WIND_M_S: f64 = 200.0;

/// The fastest wind a level may have above [`RECORDS_TO_M`], m/s. No record is given there,
/// and 213 m/s is passed 1% of the time at 50 km in the worst place and month (MIL-HDBK-310,
/// 5.3.1.7.2).
pub const MAX_WIND_ALOFT_M_S: f64 = 300.0;

/// The height MIL-HDBK-310's records reach, geopotential m; above it, the handbook gives the values
/// passed 1% of the time.
pub const RECORDS_TO_M: f64 = 30_000.0;

/// How far past the recorded pressures at its height the lowest level's may lie, as a share of
/// them: 10%, a judgment, for weather past the records of a handbook of 1997.
pub const PRESSURE_MARGIN: f64 = 0.1;

/// The lowest and highest pressures by height: geopotential km, then hPa. To 30 km they are the
/// lowest and highest recorded (MIL-HDBK-310, 5.3.1.13.1 and 5.3.1.12.1); above, those passed 1%
/// of the time in the worst place and month (5.3.1.13.2 and 5.3.1.12.2). Those above 30 km are at
/// geometric heights, read here as geopotential: 80 km of the one is 79 km of the other.
const PRESSURES_KM_HPA: [(f64, f64, f64); 27] = [
    (0.0, 870.0, 1084.0),
    (1.0, 842.0, 930.0),
    (2.0, 736.0, 821.0),
    (4.0, 548.0, 643.0),
    (6.0, 406.0, 501.0),
    (8.0, 296.0, 385.0),
    (10.0, 215.0, 294.0),
    (12.0, 154.0, 226.0),
    (14.0, 111.0, 168.0),
    (16.0, 79.0, 123.0),
    (18.0, 56.0, 88.0),
    (20.0, 40.0, 65.0),
    (22.0, 28.0, 45.0),
    (24.0, 20.0, 35.0),
    (26.0, 14.0, 26.0),
    (28.0, 10.0, 20.0),
    (30.0, 7.0, 15.0),
    (35.0, 3.1, 7.6),
    (40.0, 1.5, 4.1),
    (45.0, 0.67, 2.2),
    (50.0, 0.31, 1.2),
    (55.0, 0.15, 0.71),
    (60.0, 0.074, 0.39),
    (65.0, 0.035, 0.19),
    (70.0, 0.017, 0.086),
    (75.0, 0.0080, 0.037),
    (80.0, 0.0035, 0.015),
];

/// The lowest and highest pressures recorded at a geopotential height, Pa, from MIL-HDBK-310
/// (5.3.1.12 and 5.3.1.13), interpolated in the pressure's logarithm as it advises. Below sea level
/// and above 80 km the nearest two heights are carried on.
#[must_use]
pub fn recorded_pressures_pa(geopotential_height_m: f64) -> (f64, f64) {
    let km = geopotential_height_m / 1_000.0;
    let table = &PRESSURES_KM_HPA;
    let upper = table
        .partition_point(|&(at, _, _)| at < km)
        .clamp(1, table.len() - 1);
    let ((z0, low0, high0), (z1, low1, high1)) = (table[upper - 1], table[upper]);
    let along = (km - z0) / (z1 - z0);
    let between = |a: f64, b: f64| 100.0 * a * (b / a).powf(along);
    (between(low0, low1), between(high0, high1))
}

/// One level as a file gives it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ColumnLevel {
    /// Pressure, Pa.
    pub pressure_pa: f64,
    /// Geopotential height above mean sea level, m.
    pub geopotential_height_m: f64,
    /// Temperature, K.
    pub temperature_k: f64,
    /// Relative humidity over liquid water, a fraction. The air is taken as dry with none, or with
    /// one below zero, and as saturated with one above 1.
    pub relative_humidity: Option<f64>,
    /// Wind speed, m/s, when the file gives one.
    pub wind_speed_m_s: Option<f64>,
}

/// One of a level's numbers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Quantity {
    /// Its pressure.
    Pressure,
    /// Its geopotential height.
    Height,
    /// Its temperature.
    Temperature,
    /// Its wind's speed.
    WindSpeed,
}

/// What is wrong with one level.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LevelFault {
    /// A number no air on Earth has.
    OutOfRange(Quantity),
    /// A height or a temperature that doesn't fit the levels around it: the thickness of the air
    /// between is wrong, or one is denser than the air under it, or far warmer.
    Misfit,
}

impl ColumnLevel {
    /// The first of the level's numbers outside what the Earth's air has shown: its pressure
    /// ([`MIN_PRESSURE_PA`] to [`MAX_PRESSURE_PA`]), height ([`HEIGHTS_M`]), temperature
    /// ([`MIN_TEMPERATURE_LOW_K`], [`MIN_TEMPERATURE_K`], [`MIN_TEMPERATURE_ALOFT_K`] and
    /// [`MAX_TEMPERATURE_K`]) or wind ([`MAX_WIND_LOW_M_S`], [`MAX_WIND_M_S`],
    /// [`MAX_WIND_ALOFT_M_S`]). A number that is not finite is out of range.
    #[must_use]
    pub fn out_of_range(&self) -> Option<Quantity> {
        let (coldest_k, max_wind_m_s) = if self.geopotential_height_m > RECORDS_TO_M {
            (MIN_TEMPERATURE_ALOFT_K, MAX_WIND_ALOFT_M_S)
        } else if self.geopotential_height_m > LOW_LEVELS_TO_M {
            (MIN_TEMPERATURE_K, MAX_WIND_M_S)
        } else {
            (MIN_TEMPERATURE_LOW_K, MAX_WIND_LOW_M_S)
        };
        if !(MIN_PRESSURE_PA..=MAX_PRESSURE_PA).contains(&self.pressure_pa) {
            Some(Quantity::Pressure)
        } else if !(HEIGHTS_M.0..=HEIGHTS_M.1).contains(&self.geopotential_height_m) {
            Some(Quantity::Height)
        } else if !(coldest_k..=MAX_TEMPERATURE_K).contains(&self.temperature_k) {
            Some(Quantity::Temperature)
        } else if self
            .wind_speed_m_s
            .is_some_and(|speed| !(0.0..=max_wind_m_s).contains(&speed))
        {
            Some(Quantity::WindSpeed)
        } else {
            None
        }
    }

    /// The level's virtual temperature, K.
    fn virtual_temperature_k(&self) -> f64 {
        virtual_temperature_k(
            self.temperature_k,
            self.relative_humidity.filter(|h| *h >= 0.0).unwrap_or(0.0),
            self.pressure_pa,
        )
    }

    /// What is wrong with the level, in words for a message: `one has a wind of 18882.0 m/s`.
    #[must_use]
    pub fn said(&self, fault: LevelFault) -> String {
        match fault {
            LevelFault::OutOfRange(quantity) => format!("one has {}", self.named(quantity)),
            LevelFault::Misfit => format!(
                "{} hPa and {} °C at {} m doesn't fit the levels around it",
                short(self.pressure_pa / 100.0),
                short(self.temperature_k - 273.15),
                short(self.geopotential_height_m)
            ),
        }
    }

    /// One of its numbers, with its unit, as an error names it.
    fn named(&self, quantity: Quantity) -> String {
        match quantity {
            Quantity::Pressure => format!("a pressure of {} hPa", short(self.pressure_pa / 100.0)),
            Quantity::Height => format!("a height of {} m", short(self.geopotential_height_m)),
            Quantity::Temperature => {
                format!("a temperature of {} °C", short(self.temperature_k - 273.15))
            }
            Quantity::WindSpeed => format!(
                "a wind of {} m/s",
                short(self.wind_speed_m_s.unwrap_or(f64::NAN))
            ),
        }
    }
}

/// A number for an error's text: to one decimal, or by its power of ten when it is too large for
/// that to be short.
fn short(value: f64) -> String {
    if value.abs() < 1e7 {
        format!("{value:.1}")
    } else {
        format!("{value:.3e}")
    }
}

/// What a column's levels come from, which sets how they are checked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColumnSource {
    /// A balloon's sounding: many rows, the first at the ground, each rounded. At most
    /// [`MAX_MISFITS`] rows may follow the last that fits.
    Balloon {
        /// Whether pressures of 100 hPa or more are rounded to 1 hPa, as a coded message's are.
        /// Others, and all of a file's that isn't so rounded, are taken as rounded to 0.1 hPa.
        whole_hpa: bool,
    },
    /// A weather model's levels, lowest first: tens of them. More than half must hold.
    Model {
        /// Whether the first level is the ground, which can't be left out.
        ground: bool,
    },
}

impl ColumnSource {
    fn has_ground(self) -> bool {
        matches!(self, Self::Balloon { .. } | Self::Model { ground: true })
    }

    /// How much colder than [`OVERTURNING_K_PER_M`] allows a level may be than one under it, K.
    fn overturning_slack_k(self) -> f64 {
        match self {
            Self::Balloon { .. } => OVERTURNING_SLACK_BALLOON_K,
            Self::Model { .. } => OVERTURNING_SLACK_MODEL_K,
        }
    }

    /// Half the step a pressure is rounded to, Pa.
    fn half_step_pa(self, pressure_pa: f64) -> f64 {
        match self {
            Self::Balloon { whole_hpa: true } if pressure_pa >= 10_000.0 => 50.0,
            _ => 5.0,
        }
    }
}

/// Checks the levels of one column, lowest first, and gives what is wrong with each, or `None` for
/// a level that holds, in the same order. The module's documentation gives the rules.
///
/// The levels that fit are the longest chain in which each fits the one before it, skipping at most
/// [`MAX_MISFITS`] at a time; of equally long chains, the one whose layers miss by the smallest
/// total share of their allowances. It starts at the ground when there is one. A level whose
/// pressure, height or temperature is out of range isn't in the chain, nor counted as skipped; one
/// whose wind alone is can be, so a bad wind doesn't widen the layers checked. This is linear in
/// the levels.
///
/// # Errors
/// [`ColumnError`] when the column can't be used whole: its [`ColumnRefusal`] says why.
pub fn check_column(
    levels: &[ColumnLevel],
    source: ColumnSource,
) -> Result<Vec<Option<LevelFault>>, ColumnError> {
    faults(levels, source).map_err(|refusal| ColumnError {
        refusal,
        seems: match source {
            ColumnSource::Model { ground } => mistaken_unit(levels, ground),
            ColumnSource::Balloon { .. } => None,
        },
    })
}

/// Why a column can't be used whole. Levels are given by their index in those checked.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub enum ColumnRefusal {
    /// The ground has a number no air on Earth has, and it can't be left out.
    Ground {
        /// The ground as given.
        ground: ColumnLevel,
        /// The number.
        quantity: Quantity,
    },
    /// A chain of levels that fit without the ground beats every chain with it.
    GroundMisfit {
        /// The ground as given.
        ground: ColumnLevel,
        /// The first level of the better chain.
        first: usize,
    },
    /// More than [`MAX_MISFITS`] of a balloon's rows follow the last that fits.
    Top {
        /// The last row that fits.
        last: usize,
        /// The first after it.
        next: usize,
    },
    /// Half of a model's levels, or more, have something wrong.
    Most {
        /// How many levels have something wrong.
        wrong: usize,
        /// How many were checked.
        count: usize,
        /// The first of them.
        level: ColumnLevel,
        /// What is wrong with it.
        fault: LevelFault,
    },
    /// The lowest level that fits has a pressure no weather has brought to its height.
    Lowest {
        /// The level as given.
        level: ColumnLevel,
        /// The lowest pressure its height has had, less [`PRESSURE_MARGIN`], Pa.
        from_pa: f64,
        /// The highest, and [`PRESSURE_MARGIN`] more, Pa.
        to_pa: f64,
    },
}

impl fmt::Display for ColumnRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let hpa = |pa: f64| short(pa / 100.0);
        match self {
            Self::Ground { ground, quantity } => write!(
                f,
                "the ground has {}, which no air on Earth has",
                ground.named(*quantity)
            ),
            Self::GroundMisfit { ground, .. } => write!(
                f,
                "the ground, {} hPa and {} °C at {} m, doesn't fit the levels above it, which fit \
                 each other",
                hpa(ground.pressure_pa),
                short(ground.temperature_k - 273.15),
                short(ground.geopotential_height_m)
            ),
            Self::Top { last, next } => write!(
                f,
                "level {last} is the last that fits the levels below it, and level {next} and those \
                 after it don't"
            ),
            Self::Most {
                wrong,
                count,
                level,
                fault,
            } => write!(
                f,
                "{wrong} of its {count} levels can't be air on Earth: {}",
                level.said(*fault)
            ),
            Self::Lowest {
                level,
                from_pa,
                to_pa,
            } => write!(
                f,
                "its lowest level has {} hPa at {} m, where {} to {} hPa is the most weather has \
                 brought, with {:.0}% to spare",
                hpa(level.pressure_pa),
                short(level.geopotential_height_m),
                hpa(*from_pa),
                hpa(*to_pa),
                100.0 * PRESSURE_MARGIN
            ),
        }
    }
}

/// A column that can't be used whole, and the unit its numbers look to be in when one mistaken unit
/// explains it.
#[derive(Debug, Clone, PartialEq)]
pub struct ColumnError {
    /// Why.
    pub refusal: ColumnRefusal,
    /// What the numbers look to be, such as `the ground's temperature looks to be in kelvin, read
    /// as °C`: with that one unit put right, every level holds. For a model's levels only; a guess
    /// for the message, never used to change a number.
    pub seems: Option<String>,
}

impl fmt::Display for ColumnError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.refusal)?;
        match &self.seems {
            Some(seems) => write!(f, "; {seems}"),
            None => Ok(()),
        }
    }
}

impl std::error::Error for ColumnError {}

fn faults(
    levels: &[ColumnLevel],
    source: ColumnSource,
) -> Result<Vec<Option<LevelFault>>, ColumnRefusal> {
    let mut faults: Vec<Option<LevelFault>> = levels
        .iter()
        .map(|level| level.out_of_range().map(LevelFault::OutOfRange))
        .collect();
    if let (true, Some(&ground), Some(&Some(LevelFault::OutOfRange(quantity)))) =
        (source.has_ground(), levels.first(), faults.first())
    {
        return Err(ColumnRefusal::Ground { ground, quantity });
    }
    let checked: Vec<(usize, Air)> = levels
        .iter()
        .enumerate()
        .filter(|&(i, _)| {
            matches!(
                faults[i],
                None | Some(LevelFault::OutOfRange(Quantity::WindSpeed))
            )
        })
        .map(|(i, level)| (i, Air::from(level)))
        .collect();
    let mut air: Vec<Air> = checked.iter().map(|&(_, air)| air).collect();
    if let (ColumnSource::Model { ground: true }, Some(ground)) = (source, air.first_mut()) {
        ground.slack_m = GROUND_SHARE * ground.geopotential_height_m.abs();
        ground.slack_k = OVERTURNING_SLACK_GROUND_K;
    }
    let mut lowest = None;
    if !air.is_empty() {
        let ground = source.has_ground();
        let best = chains(
            &air,
            source,
            |k| if ground { k == 0 } else { k <= MAX_MISFITS },
        );
        let last = longest(&best);
        if ground {
            // Nothing before the ground checks it: a better chain starting after it, among the
            // levels it could reach, says it is the odd one out, and it can't be left out.
            let without = chains(&air, source, |k| (1..=MAX_MISFITS + 1).contains(&k));
            let other = longest(&without);
            if without[other].is_some_and(|link| link.beats(best[last])) {
                let first = walk(&without, other).last().copied().unwrap_or(other);
                return Err(ColumnRefusal::GroundMisfit {
                    ground: levels[0],
                    first: checked[first].0,
                });
            }
        }
        if matches!(source, ColumnSource::Balloon { .. }) && air.len() - 1 - last > MAX_MISFITS {
            return Err(ColumnRefusal::Top {
                last: checked[last].0,
                next: checked[last + 1].0,
            });
        }
        let chain = walk(&best, last);
        lowest = chain.last().map(|&k| checked[k].0);
        let mut fits = vec![false; air.len()];
        for k in chain {
            fits[k] = true;
        }
        for (&(i, _), fits) in checked.iter().zip(fits) {
            if !fits {
                faults[i] = Some(LevelFault::Misfit);
            }
        }
    }
    if matches!(source, ColumnSource::Model { .. }) {
        let wrong = faults.iter().flatten().count();
        let first = levels
            .iter()
            .zip(&faults)
            .find_map(|(&level, fault)| fault.map(|fault| (level, fault)));
        if let Some((level, fault)) = first
            && 2 * wrong >= levels.len()
        {
            return Err(ColumnRefusal::Most {
                wrong,
                count: levels.len(),
                level,
                fault,
            });
        }
    }
    if let Some(i) = lowest {
        let level = levels[i];
        let (low, high) = recorded_pressures_pa(level.geopotential_height_m);
        let (from_pa, to_pa) = (
            low * (1.0 - PRESSURE_MARGIN),
            high * (1.0 + PRESSURE_MARGIN),
        );
        if !(from_pa..=to_pa).contains(&level.pressure_pa) {
            return Err(ColumnRefusal::Lowest {
                level,
                from_pa,
                to_pa,
            });
        }
    }
    Ok(faults)
}

/// A unit a file can give a number in while it, or its reader, takes it for another: the number,
/// the value it has when read in its own unit, that unit, and the one it was read as.
type Slip = (Quantity, fn(f64) -> f64, &'static str, &'static str);

const SLIPS: [Slip; 6] = [
    (Quantity::Pressure, |pa| pa * 100.0, "hPa", "Pa"),
    (Quantity::Pressure, |pa| pa / 100.0, "Pa", "hPa"),
    (Quantity::Height, |m| m * 0.3048, "feet", "meters"),
    (
        Quantity::Height,
        |m| m / STANDARD_GRAVITY_MPS2,
        "m²/s² (geopotential)",
        "meters",
    ),
    (Quantity::Temperature, |k| k - 273.15, "kelvin", "°C"),
    (Quantity::Temperature, |k| k + 273.15, "°C", "kelvin"),
];

/// The one mistaken unit, of the ground alone, of the levels above it, or of both, with which put
/// right every level holds, in words; `None` when there is none.
fn mistaken_unit(levels: &[ColumnLevel], ground: bool) -> Option<String> {
    let scopes: &[(&str, std::ops::Range<usize>)] = &if ground {
        [
            ("the ground's", 0..1),
            ("the levels'", 1..levels.len()),
            ("every level's", 0..levels.len()),
        ]
    } else {
        // Without a ground there is one scope; the empty ones change nothing and are passed by.
        [("the levels'", 0..levels.len()), ("", 0..0), ("", 0..0)]
    };
    for (whose, scope) in scopes.iter().filter(|(_, scope)| !scope.is_empty()) {
        for (quantity, put_right, seems, read_as) in SLIPS {
            let mut tried = levels.to_vec();
            for level in &mut tried[scope.clone()] {
                let value = match quantity {
                    Quantity::Pressure => &mut level.pressure_pa,
                    Quantity::Height => &mut level.geopotential_height_m,
                    Quantity::Temperature => &mut level.temperature_k,
                    Quantity::WindSpeed => continue,
                };
                *value = put_right(*value);
            }
            // The levels a reader would then take as under the ground say nothing.
            if ground && let Some(&first) = tried.first() {
                let mut at_ground = true;
                tried.retain(|level| {
                    std::mem::take(&mut at_ground) || level.pressure_pa < first.pressure_pa
                });
            }
            let whole = faults(&tried, ColumnSource::Model { ground })
                .is_ok_and(|faults| faults.iter().all(Option::is_none));
            if whole && tried.len() > 1 {
                let (one, many) = match quantity {
                    Quantity::Pressure => ("pressure looks", "pressures look"),
                    Quantity::Height => ("height looks", "heights look"),
                    _ => ("temperature looks", "temperatures look"),
                };
                let looks = if scope.len() == 1 { one } else { many };
                return Some(format!(
                    "{whose} {looks} to be in {seems}, read as {read_as}"
                ));
            }
        }
    }
    None
}

/// What the thickness check needs of a level.
#[derive(Debug, Clone, Copy)]
struct Air {
    pressure_pa: f64,
    geopotential_height_m: f64,
    virtual_temperature_k: f64,
    /// How much more the layer above it may miss by, m: a model's ground's [`GROUND_SHARE`].
    slack_m: f64,
    /// How much warmer it may be than the air above it allows, K, beyond what any level of its source
    /// has: a model's ground's [`OVERTURNING_SLACK_GROUND_K`].
    slack_k: f64,
}

impl From<&ColumnLevel> for Air {
    fn from(level: &ColumnLevel) -> Self {
        Self {
            pressure_pa: level.pressure_pa,
            geopotential_height_m: level.geopotential_height_m,
            virtual_temperature_k: level.virtual_temperature_k(),
            slack_m: 0.0,
            slack_k: 0.0,
        }
    }
}

/// The best chain of levels ending at a level: how many levels it holds, the sum of its layers' miss
/// shares (see `miss_share`), and the level before, as indices into the levels checked.
#[derive(Clone, Copy)]
struct Link {
    levels: usize,
    share: f64,
    before: Option<usize>,
}

impl Link {
    /// Whether this chain beats `other`: more levels, or as many whose layers fit more closely.
    fn beats(self, other: Option<Link>) -> bool {
        other.is_none_or(|o| {
            self.levels > o.levels || (self.levels == o.levels && self.share < o.share)
        })
    }
}

/// For each level, the best chain ending at it in which every level fits the one before it and at
/// most [`MAX_MISFITS`] are skipped at a time, or `None` if no such chain reaches it. A chain may
/// begin at level `k` when `start(k)`. Each level looks at most `MAX_MISFITS + 1` back, so this is
/// linear in the levels.
fn chains(air: &[Air], source: ColumnSource, start: impl Fn(usize) -> bool) -> Vec<Option<Link>> {
    let mut best: Vec<Option<Link>> = Vec::with_capacity(air.len());
    for (k, level) in air.iter().enumerate() {
        let mut link = start(k).then_some(Link {
            levels: 1,
            share: 0.0,
            before: None,
        });
        for j in (k.saturating_sub(MAX_MISFITS + 1)..k).rev() {
            let Some(from) = best[j] else { continue };
            if !fits(&air[j], level, source) {
                continue;
            }
            let candidate = Link {
                levels: from.levels + 1,
                share: from.share + miss_share(&air[j], level, source),
                before: Some(j),
            };
            if candidate.beats(link) {
                link = Some(candidate);
            }
        }
        best.push(link);
    }
    best
}

/// The level the best of `chains` ends at: the first of the best, or 0 if none has any.
fn longest(chains: &[Option<Link>]) -> usize {
    let mut best: Option<(usize, Link)> = None;
    for (k, link) in chains.iter().enumerate() {
        if let Some(link) = *link
            && link.beats(best.map(|(_, b)| b))
        {
            best = Some((k, link));
        }
    }
    best.map_or(0, |(k, _)| k)
}

/// The levels of the chain ending at `k`, from `k` back to its first.
fn walk(chains: &[Option<Link>], k: usize) -> Vec<usize> {
    let mut levels = Vec::new();
    let mut at = chains[k].map(|_| k);
    while let Some(k) = at {
        levels.push(k);
        at = chains[k].and_then(|link| link.before);
    }
    levels
}

/// Whether `upper`'s geopotential height above `lower` (below it, if negative) is the thickness
/// the hypsometric equation gives the layer between their pressures, with the layer's mean virtual
/// temperature `T̄_v` (WMO-No. 8 (2023), Vol. I, eqs. 12.17 and 12.18):
///
/// ```text
/// ΔZ = (R_d T̄_v / g₀) ln(p_bottom / p_top)
/// ```
///
/// It may miss by [`THICKNESS_SHARE`] of `|ΔZ|` (for each factor of e between a model's pressures,
/// when there is more than one), plus what rounding each pressure can move it (half its step, over the
/// pressure, times `R_d T̄_v / g₀`), plus [`THICKNESS_SLACK_M`], plus the lower level's own slack.
/// [`ColumnSource`] says what the step is. Nor may the one overturn the other ([`overturns`]), or lie
/// far too cold under it ([`inverts`]).
fn fits(lower: &Air, upper: &Air, source: ColumnSource) -> bool {
    miss_share(lower, upper, source) <= 1.0
        && !overturns(lower, upper, source)
        && !inverts(lower, upper)
}

/// Whether the higher of two levels is warmer than the lower one by more than [`INVERSION_K`] and
/// [`INVERSION_K_PER_M`] over the height between them. The temperatures are virtual.
fn inverts(first: &Air, next: &Air) -> bool {
    let rise_m = next.geopotential_height_m - first.geopotential_height_m;
    // A falling balloon's next row is the lower one.
    let warming_k = (next.virtual_temperature_k - first.virtual_temperature_k) * rise_m.signum();
    warming_k > INVERSION_K + INVERSION_K_PER_M * rise_m.abs()
}

/// Whether the higher of two levels is colder than the lower one by more than
/// [`OVERTURNING_K_PER_M`] over the height between them, and the source's slack and the first
/// level's own more. The temperatures are virtual, as the air's density goes by those.
fn overturns(first: &Air, next: &Air, source: ColumnSource) -> bool {
    let rise_m = next.geopotential_height_m - first.geopotential_height_m;
    // A falling balloon's next row is the lower one.
    let cooling_k = (first.virtual_temperature_k - next.virtual_temperature_k) * rise_m.signum();
    cooling_k > OVERTURNING_K_PER_M * rise_m.abs() + source.overturning_slack_k() + first.slack_k
}

/// How far `upper`'s height misses the thickness from `lower`, as a share of what [`fits`] allows:
/// at most 1 when it fits; infinite when it can't be worked out.
fn miss_share(lower: &Air, upper: &Air, source: ColumnSource) -> f64 {
    let scale_height_m = DRY_AIR_GAS_CONSTANT_J_PER_KG_K
        * 0.5
        * (lower.virtual_temperature_k + upper.virtual_temperature_k)
        / STANDARD_GRAVITY_MPS2;
    let thickness_m = scale_height_m * (lower.pressure_pa / upper.pressure_pa).ln();
    let rounding_m = scale_height_m
        * (source.half_step_pa(lower.pressure_pa) / lower.pressure_pa
            + source.half_step_pa(upper.pressure_pa) / upper.pressure_pa);
    let miss_m = upper.geopotential_height_m - lower.geopotential_height_m - thickness_m;
    // How many times over the layer's pressure falls by a factor of e: a model's levels can be few.
    let deep = match source {
        ColumnSource::Model { .. } => (lower.pressure_pa / upper.pressure_pa).ln().abs().max(1.0),
        ColumnSource::Balloon { .. } => 1.0,
    };
    let allowance_m =
        THICKNESS_SHARE * deep * thickness_m.abs() + rounding_m + THICKNESS_SLACK_M + lower.slack_m;
    let share = miss_m.abs() / allowance_m;
    if share.is_finite() {
        share
    } else {
        f64::INFINITY
    }
}

/// The virtual temperature, K, of air at `temperature_k` with relative humidity `humidity` (a
/// fraction over liquid water, taken as at most 1) and pressure `pressure_pa`, as [`crate::moist`]
/// has it: `T_v = T / (1 − x_v (1 − M_v/M₀))`, with the vapor's share of the pressure `x_v = e/p`
/// at most 1.
fn virtual_temperature_k(temperature_k: f64, humidity: f64, pressure_pa: f64) -> f64 {
    let vapor_pa = humidity.min(1.0) * saturation_vapor_pressure_pa(temperature_k);
    let share = (vapor_pa / pressure_pa).min(1.0);
    let ratio = WATER_VAPOR_MOLECULAR_WEIGHT_KG_PER_KMOL / SEA_LEVEL_MOLECULAR_WEIGHT_KG_PER_KMOL;
    temperature_k / (1.0 - share * (1.0 - ratio))
}

#[cfg(test)]
mod tests;
