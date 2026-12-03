//! The flight's surroundings: the Earth model with the launch site, the atmosphere and the wind.

use std::sync::Arc;

use hpr_atmos::{AirState, Atmosphere, AtmosphereModel, ConstantWind, Wind};
use hpr_core::DVec3;
use hpr_core::earth::Earth;
use hpr_core::geodesy::Geodetic;
use hpr_core::interp::Side;
use serde::{Deserialize, Serialize};

use crate::error::SimError;

/// The Earth, atmosphere and wind a flight sees.
///
/// Heights: the state and the Earth model use the launch frame and ellipsoidal heights. The
/// atmosphere and wind take height above mean sea level, `H = h − N`, with the geoid undulation
/// `N` at the site given here (HPR Sim has no geoid model; `docs/physics/geodesy.md`). The ground is
/// the ellipsoidal height of the site. Wind vectors are taken in the launch frame's axes.
#[derive(Debug, Clone)]
pub struct Environment {
    /// The Earth: the launch site and frame, gravity and rotation.
    pub earth: Earth,
    /// The geoid undulation `N` at the site, m (`h = H + N`).
    pub geoid_undulation_m: f64,
    /// The atmosphere, by height above mean sea level. Shared, so environments clone cheaply
    /// across threads.
    pub atmosphere: Arc<dyn Atmosphere>,
    /// The wind, by height above mean sea level, in launch-frame axes.
    pub wind: Arc<dyn Wind>,
}

impl Environment {
    /// An environment from its parts, with `N = 0`.
    pub fn new(
        earth: Earth,
        atmosphere: impl Atmosphere + 'static,
        wind: impl Wind + 'static,
    ) -> Self {
        Self {
            earth,
            geoid_undulation_m: 0.0,
            atmosphere: Arc::new(atmosphere),
            wind: Arc::new(wind),
        }
    }

    /// WGS 84 at `site` (ellipsoidal height), the 1976 standard atmosphere and no wind.
    ///
    /// # Errors
    ///
    /// [`SimError::Core`] for an invalid site.
    pub fn standard(site: Geodetic) -> Result<Self, SimError> {
        Ok(Self::new(
            Earth::wgs84(site)?,
            AtmosphereModel::default(),
            ConstantWind::calm(),
        ))
    }

    /// The same environment with geoid undulation `N`, m.
    #[must_use]
    pub fn with_geoid_undulation_m(mut self, undulation_m: f64) -> Self {
        self.geoid_undulation_m = undulation_m;
        self
    }

    /// The same environment with `wind` in place of its wind.
    #[must_use]
    pub fn with_wind(mut self, wind: impl Wind + 'static) -> Self {
        self.wind = Arc::new(wind);
        self
    }

    /// Where a flight whose heights ran from `heights_msl_m[0]` to `heights_msl_m[1]` above mean
    /// sea level went past an end of the wind's or the air's table
    /// ([`Wind::table_heights_msl_m`], [`Atmosphere::table_heights_msl_m`]), wind first, then
    /// air, each below then above. A flight that only reaches an end level is inside the table,
    /// as the table reads it there. A NaN height counts as past both ends of every table, so a
    /// broken height can't hide one. A model given at every height has no ends, so none.
    #[must_use]
    pub fn beyond_tables(&self, heights_msl_m: [f64; 2]) -> Vec<BeyondTable> {
        let [lowest_msl_m, highest_msl_m] = heights_msl_m;
        let tables = [
            (ProfileTable::Wind, self.wind.table_heights_msl_m()),
            (ProfileTable::Air, self.atmosphere.table_heights_msl_m()),
        ];
        let mut beyond = Vec::new();
        for (table, ends) in tables {
            let Some([bottom_msl_m, top_msl_m]) = ends else {
                continue;
            };
            if lowest_msl_m.is_nan() || lowest_msl_m < bottom_msl_m {
                beyond.push(BeyondTable {
                    table,
                    side: Side::Below,
                    level_msl_m: bottom_msl_m,
                    reached_msl_m: lowest_msl_m,
                });
            }
            if highest_msl_m.is_nan() || highest_msl_m > top_msl_m {
                beyond.push(BeyondTable {
                    table,
                    side: Side::Above,
                    level_msl_m: top_msl_m,
                    reached_msl_m: highest_msl_m,
                });
            }
        }
        beyond
    }

    /// The launch site.
    #[must_use]
    pub fn site(&self) -> Geodetic {
        self.earth.frame().origin()
    }

    /// The wind's velocity at `height_msl_m` above mean sea level, in the launch frame's
    /// East-North-Up axes, m/s. Every place the flight reads the wind reads it here, so a wind of
    /// a program's own that returns a velocity that is not finite (NaN or infinite) is refused
    /// where it is read, naming the wind and the height, rather than surfacing later as some other
    /// quantity that isn't finite (issue #237).
    ///
    /// # Errors
    ///
    /// [`SimError::Atmosphere`] if the wind refuses the height; [`SimError::Domain`] with
    /// [`WIND_NOT_FINITE`] and the height above mean sea level, m, if any component of the
    /// velocity is not finite.
    pub(crate) fn wind_enu_m_s(&self, height_msl_m: f64) -> Result<DVec3, SimError> {
        let velocity_enu_m_s = self.wind.wind(height_msl_m)?.velocity_enu_m_s;
        if velocity_enu_m_s.is_finite() {
            Ok(velocity_enu_m_s)
        } else {
            Err(SimError::Domain {
                what: WIND_NOT_FINITE,
                value: height_msl_m,
            })
        }
    }

    /// The air at `height_msl_m` above mean sea level. Every place the flight reads the air reads
    /// it here, so an atmosphere of a program's own that returns air the flight can't use is
    /// refused where it is read, naming the field and the height, rather than flying on with a
    /// wrong number (issue #301). Before, a density that was NaN or negative turned the drag off
    /// without an error: a separated body landed at about 140 m/s, a climb went twice as high.
    ///
    /// Every field must be finite. The temperature, speed of sound and viscosity must also be
    /// positive. The density and pressure may be zero, as in a vacuum or far above the 1976
    /// standard atmosphere's top, where both shrink toward zero, but not negative. The air is
    /// returned unchanged, so good air flies exactly as it did before the check.
    ///
    /// # Errors
    ///
    /// [`SimError::Atmosphere`] if the atmosphere refuses the height; [`SimError::Domain`] with
    /// the field's constant ([`AIR_DENSITY_REFUSED`], [`AIR_PRESSURE_REFUSED`],
    /// [`AIR_TEMPERATURE_REFUSED`], [`AIR_SPEED_OF_SOUND_REFUSED`] or
    /// [`AIR_VISCOSITY_REFUSED`]) and the height above mean sea level, m, for the first field,
    /// in that order, the flight can't use.
    pub(crate) fn air_at(&self, height_msl_m: f64) -> Result<AirState, SimError> {
        let air = self.atmosphere.air(height_msl_m)?.air;
        let not_negative = |x: f64| x.is_finite() && x >= 0.0;
        let positive = |x: f64| x.is_finite() && x > 0.0;
        let refused = if !not_negative(air.density_kg_m3) {
            AIR_DENSITY_REFUSED
        } else if !not_negative(air.pressure_pa) {
            AIR_PRESSURE_REFUSED
        } else if !positive(air.temperature_k) {
            AIR_TEMPERATURE_REFUSED
        } else if !positive(air.speed_of_sound_m_s) {
            AIR_SPEED_OF_SOUND_REFUSED
        } else if !positive(air.dynamic_viscosity_pa_s) {
            AIR_VISCOSITY_REFUSED
        } else {
            return Ok(air);
        };
        Err(SimError::Domain {
            what: refused,
            value: height_msl_m,
        })
    }
}

/// What a [`SimError::Domain`] names when the wind's velocity is not finite; its value is the
/// height above mean sea level, m, at which the wind was read.
pub(crate) const WIND_NOT_FINITE: &str =
    "height above sea level, m, at which the wind's velocity is not finite";

/// What a [`SimError::Domain`] names when the air's density is negative or not finite; its value
/// is the height above mean sea level, m, at which the air was read.
pub(crate) const AIR_DENSITY_REFUSED: &str =
    "height above sea level, m, at which the air's density is negative or not finite";

/// What a [`SimError::Domain`] names when the air's pressure is negative or not finite; its value
/// is the height above mean sea level, m, at which the air was read.
pub(crate) const AIR_PRESSURE_REFUSED: &str =
    "height above sea level, m, at which the air's pressure is negative or not finite";

/// What a [`SimError::Domain`] names when the air's temperature is zero, negative or not finite;
/// its value is the height above mean sea level, m, at which the air was read.
pub(crate) const AIR_TEMPERATURE_REFUSED: &str =
    "height above sea level, m, at which the air's temperature is zero, negative or not finite";

/// What a [`SimError::Domain`] names when the air's speed of sound is zero, negative or not
/// finite; its value is the height above mean sea level, m, at which the air was read.
pub(crate) const AIR_SPEED_OF_SOUND_REFUSED: &str = "height above sea level, m, at which the \
     air's speed of sound is zero, negative or not finite";

/// What a [`SimError::Domain`] names when the air's dynamic viscosity is zero, negative or not
/// finite; its value is the height above mean sea level, m, at which the air was read.
pub(crate) const AIR_VISCOSITY_REFUSED: &str = "height above sea level, m, at which the air's \
     viscosity is zero, negative or not finite";

/// Which of a flight's tables it went past an end of ([`BeyondTable`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum ProfileTable {
    /// The wind's levels: past an end, the end level's wind is held ([`hpr_atmos::LayeredWind`]).
    Wind,
    /// The air's levels: past an end, the air is the standard atmosphere's, continued from the
    /// end level ([`hpr_atmos::SoundingProfile`]).
    Air,
}

/// A flight that went past an end of its wind's or its air's table ([`Environment::beyond_tables`],
/// [issue #1222](https://github.com/nrdptel/fusionspace-eridanus/issues/1222)): what it flew there
/// is no measurement or forecast, but the end level's wind held, or the standard atmosphere's
/// shape continued from the end level's air.
///
/// Which way that errs depends on the day. Above the top, where the real wind keeps its direction
/// and grows with height, as it does up to a jet stream, the held wind is too weak: the drift
/// there is too short, and the landing reads too far upwind, which for a flight that drifts
/// downwind of the pad is too close to it, the flattering side for a range safety officer. A
/// table cut at 500 hPa (about 5.6 km above sea level) under a jet stream of 20, 30 and 38 m/s at
/// 5.6, 7.2 and 9.2 km, flown to 9.0 km, drifts about 1.3 km short on a drogue falling at 25 m/s
/// between 9.0 and 5.6 km alone (`the_issues_worked_case_drifts_about_1_3_km_short`).
///
/// A NaN height ([`Environment::beyond_tables`]) writes as `null` in JSON and doesn't read back.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BeyondTable {
    /// The table.
    pub table: ProfileTable,
    /// Which end: below the lowest level or above the highest.
    pub side: Side,
    /// That end level's height, m above mean sea level.
    pub level_msl_m: f64,
    /// The flight's lowest height (below) or highest (above), m above mean sea level: as far past
    /// the end as it went.
    pub reached_msl_m: f64,
}

impl BeyondTable {
    /// How far past the end level the flight went, m: positive, or NaN for a NaN height.
    #[must_use]
    pub fn past_m(&self) -> f64 {
        match self.side {
            Side::Below => self.level_msl_m - self.reached_msl_m,
            Side::Above => self.reached_msl_m - self.level_msl_m,
        }
    }
}

/// What `beyond` means for `flight` (such as "the flight"), one sentence an end: the wind's and
/// the air's ends at one height (as a weather profile's are) in one sentence, as "the weather
/// profile's"; a wind's or an air's alone as that table's. Heights to the meter. In the order of
/// `beyond`'s first entry at each end.
#[must_use]
pub fn beyond_table_messages(beyond: &[BeyondTable], flight: &str) -> Vec<String> {
    let mut ends: Vec<(BeyondTable, bool, bool)> = Vec::new();
    for entry in beyond {
        let same = |(end, _, _): &&mut (BeyondTable, bool, bool)| {
            end.side == entry.side && end.level_msl_m.to_bits() == entry.level_msl_m.to_bits()
        };
        let index = match ends.iter_mut().position(|end| same(&end)) {
            Some(index) => index,
            None => {
                ends.push((*entry, false, false));
                ends.len() - 1
            }
        };
        match entry.table {
            ProfileTable::Wind => ends[index].1 = true,
            ProfileTable::Air => ends[index].2 = true,
        }
    }
    ends.into_iter()
        .map(|(end, wind, air)| {
            let (whose, held) = match (wind, air) {
                (true, true) => (
                    "the weather profile's",
                    "the end level's wind is held and the air is the standard atmosphere's, \
                     continued from that level",
                ),
                (true, false) => ("the wind table's", "the end level's wind is held"),
                _ => (
                    "the air table's",
                    "the air is the standard atmosphere's, continued from the end level",
                ),
            };
            // Only a held wind makes the drift short; the air alone is just no measurement.
            let unmeasured = "what the flight met there is no measurement or forecast";
            let (went, past, beyond, consequence) = match end.side {
                Side::Below => ("went down to", "below", "lowest", unmeasured),
                Side::Above if wind => (
                    "rose to",
                    "above",
                    "highest",
                    "where the real wind keeps its direction and grows with height above that \
                     level, the drift there is too short: the landing reads too far upwind, \
                     which for a flight that drifts downwind of the pad is too close to it",
                ),
                Side::Above => ("rose to", "above", "highest", unmeasured),
            };
            format!(
                "{flight} {went} {:.0} m above sea level, {:.0} m {past} {whose} {beyond} \
                 level at {:.0} m; {past} it, {held}, so {consequence}",
                end.reached_msl_m,
                end.past_m(),
                end.level_msl_m,
            )
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use hpr_atmos::ConstantWind;

    use std::sync::Arc;

    use hpr_atmos::Atmosphere;

    use super::Environment;
    use crate::testing::site;

    #[test]
    fn with_wind_replaces_only_the_wind() {
        let calm = Environment::standard(site()).unwrap();
        // 5 m/s from the west blows toward the east.
        let windy = calm
            .clone()
            .with_wind(ConstantWind::new(5.0, 1.5 * std::f64::consts::PI).unwrap());
        let at =
            |environment: &Environment| environment.wind.wind(1500.0).unwrap().velocity_enu_m_s;
        assert_eq!(at(&calm).length(), 0.0);
        assert!((at(&windy).x - 5.0).abs() < 1e-12 && at(&windy).y.abs() < 1e-12);
        assert_eq!(windy.site(), calm.site());
        assert_eq!(windy.geoid_undulation_m, calm.geoid_undulation_m);
        assert_eq!(
            windy.atmosphere.air(1500.0).unwrap(),
            calm.atmosphere.air(1500.0).unwrap()
        );
    }

    /// The check on the air refuses nothing hpr's own atmospheres return, from 5 km below sea
    /// level to a million kilometers up, where the standard's pressure and density have shrunk to
    /// zero: the standard, offset as far as it allows either way, a humid sounding extrapolated
    /// past both ends, and the tests' vacuum. It returns the air unchanged.
    #[test]
    fn the_check_on_the_air_takes_every_stock_atmosphere() {
        use hpr_atmos::{AtmosphereModel, Ussa76};

        use crate::testing::UniformAir;

        let sounding: AtmosphereModel = serde_json::from_str(
            r#"{"model":"sounding","latitude_rad":0.6,"levels":[
            {"height_msl_m":1400.0,"temperature_k":300.0,"pressure_pa":85000.0,
             "relative_humidity":1.0},
            {"height_msl_m":3000.0,"temperature_k":290.0,"pressure_pa":70000.0,
             "relative_humidity":0.5}]}"#,
        )
        .unwrap();
        let atmospheres: [Arc<dyn Atmosphere>; 5] = [
            Arc::new(Ussa76::standard()),
            Arc::new(Ussa76::with_offset(-186.0, 30_000.0).unwrap()),
            Arc::new(Ussa76::with_offset(60.0, 110_000.0).unwrap()),
            Arc::new(sounding),
            Arc::new(UniformAir::vacuum()),
        ];
        // Every 500 m from 5 km below sea level to 1 km above it, then 25% higher each time, and
        // last a million kilometers up.
        let mut heights_msl_m: Vec<f64> = (-10..=2).map(|i| f64::from(i) * 500.0).collect();
        while let Some(&last) = heights_msl_m.last().filter(|&&h| h < 1.0e9) {
            heights_msl_m.push((last * 1.25).min(1.0e9));
        }
        assert_eq!(heights_msl_m.last(), Some(&1.0e9));
        for atmosphere in atmospheres {
            let mut environment = Environment::standard(site()).unwrap();
            environment.atmosphere = atmosphere;
            for &height_msl_m in &heights_msl_m {
                let air = environment.air_at(height_msl_m).unwrap();
                assert_eq!(
                    air,
                    environment.atmosphere.air(height_msl_m).unwrap().air,
                    "{height_msl_m}"
                );
            }
        }
        // The standard's own air at the top of the sweep has a density and pressure of zero, so
        // the check must take a zero.
        let far = Environment::standard(site())
            .unwrap()
            .air_at(1.0e9)
            .unwrap();
        assert_eq!((far.density_kg_m3, far.pressure_pa), (0.0, 0.0));
    }

    /// Each field the flight can't use is refused by name, with the height; the first such field,
    /// in the order density, pressure, temperature, speed of sound, viscosity, is the one named.
    #[test]
    fn the_check_on_the_air_names_the_field_and_the_height() {
        use super::{
            AIR_DENSITY_REFUSED, AIR_PRESSURE_REFUSED, AIR_SPEED_OF_SOUND_REFUSED,
            AIR_TEMPERATURE_REFUSED, AIR_VISCOSITY_REFUSED,
        };
        use crate::error::SimError;
        use crate::testing::UniformAir;

        let refusals = [
            (AIR_DENSITY_REFUSED, true),
            (AIR_PRESSURE_REFUSED, true),
            (AIR_TEMPERATURE_REFUSED, false),
            (AIR_SPEED_OF_SOUND_REFUSED, false),
            (AIR_VISCOSITY_REFUSED, false),
        ];
        let set = |air: &mut hpr_atmos::AirState, field: usize, value: f64| {
            *[
                &mut air.density_kg_m3,
                &mut air.pressure_pa,
                &mut air.temperature_k,
                &mut air.speed_of_sound_m_s,
                &mut air.dynamic_viscosity_pa_s,
            ]
            .into_iter()
            .nth(field)
            .unwrap() = value;
        };
        let check = |air: hpr_atmos::AirState| {
            let mut environment = Environment::standard(site()).unwrap();
            environment.atmosphere = Arc::new(UniformAir(air));
            environment.air_at(1234.5)
        };
        for (field, (refusal, takes_zero)) in refusals.into_iter().enumerate() {
            let mut bad = vec![
                f64::NAN,
                f64::INFINITY,
                f64::NEG_INFINITY,
                -1.0,
                -f64::MIN_POSITIVE,
            ];
            if !takes_zero {
                bad.extend([0.0, -0.0]);
            }
            for value in bad {
                // Every later field spoilt too: the first is the one named.
                let mut air = UniformAir::sea_level().0;
                for later in field..5 {
                    set(&mut air, later, value);
                }
                match check(air) {
                    Err(SimError::Domain {
                        what,
                        value: height,
                    }) => {
                        assert_eq!(what, refusal, "{field} {value}");
                        assert_eq!(height, 1234.5, "{field} {value}");
                    }
                    other => panic!("{field} {value}: {other:?}"),
                }
            }
            let mut tiny = UniformAir::sea_level().0;
            set(&mut tiny, field, f64::MIN_POSITIVE);
            assert_eq!(check(tiny).unwrap(), tiny, "{field}");
            if takes_zero {
                for zero in [0.0, -0.0] {
                    let mut air = UniformAir::sea_level().0;
                    set(&mut air, field, zero);
                    assert_eq!(check(air).unwrap(), air, "{field} {zero}");
                }
            }
        }
    }

    /// A profile from 1,000 to 5,600 m above sea level with a wind on every level, as a weather
    /// profile cut at 500 hPa is (issue #1222's worked case).
    fn cut_profile() -> hpr_atmos::SoundingProfile {
        let level = |height_msl_m: f64, temperature_k: f64, pressure_pa: Option<f64>| {
            hpr_atmos::SoundingLevel {
                height_msl_m,
                temperature_k,
                pressure_pa,
                relative_humidity: None,
                wind_speed_m_s: Some(20.0),
                wind_direction_from_rad: Some(4.7),
            }
        };
        hpr_atmos::SoundingProfile::new(
            vec![
                level(1000.0, 290.0, Some(90_000.0)),
                level(5600.0, 260.0, None),
            ],
            0.58,
            hpr_atmos::WindInterpolation::default(),
        )
        .unwrap()
    }

    /// Issue #1222's worked case, the figure [`BeyondTable`]'s documentation and the pages
    /// give: a wind of 20, 30 and 38 m/s at 5.6, 7.2 and 9.2 km, held at its 5.6 km value above a
    /// table cut there, on a drogue falling at 25 m/s from 9.0 km down to 5.6 km, drifts
    /// 1,299 m less than in the whole wind, about 1.3 km: the held wind is weaker at every height.
    #[test]
    fn the_issues_worked_case_drifts_about_1_3_km_short() {
        use hpr_atmos::{LayeredWind, Wind, WindInterpolation, WindLevel};
        let level = |height_msl_m: f64, speed_m_s: f64| WindLevel {
            height_msl_m,
            speed_m_s,
            direction_from_rad: 4.7,
        };
        let whole = LayeredWind::new(
            vec![
                level(5600.0, 20.0),
                level(7200.0, 30.0),
                level(9200.0, 38.0),
            ],
            WindInterpolation::SpeedDirection,
        )
        .unwrap();
        let cut =
            LayeredWind::new(vec![level(5600.0, 20.0)], WindInterpolation::SpeedDirection).unwrap();
        // The drift is the wind's integral over the time to fall: dz / 25 m/s a step, by the
        // midpoint rule on 1 m steps, exact here to well under a meter as the wind is linear in
        // height between levels.
        let drift_m = |wind: &LayeredWind| -> f64 {
            (0..3400)
                .map(|step| {
                    let z = 5600.0 + f64::from(step) + 0.5;
                    let v = wind.wind(z).unwrap().velocity_enu_m_s;
                    v.x.hypot(v.y) / 25.0
                })
                .sum()
        };
        let short_m = drift_m(&whole) - drift_m(&cut);
        assert!((short_m - 1299.2).abs() < 0.5, "{short_m}");
        // 136 s of fall, as the issue gives.
        assert_eq!((9000.0 - 5600.0) / 25.0, 136.0);
    }

    /// Issue #1222: a flight past the top of its profile, or below its bottom, is told how far,
    /// for the wind and for the air; one that stays inside, ends included, is told nothing.
    #[test]
    fn a_flight_past_its_profiles_ends_is_told_how_far() {
        use super::{BeyondTable, ProfileTable, beyond_table_messages};
        use hpr_core::interp::Side;
        let profile = cut_profile();
        let mut environment = Environment::standard(site()).unwrap();
        environment = environment.with_wind(profile.wind().unwrap().clone());
        environment.atmosphere = Arc::new(profile);
        // Inside, ends included: nothing.
        assert!(environment.beyond_tables([1000.0, 5600.0]).is_empty());
        assert!(environment.beyond_tables([1300.0, 4000.0]).is_empty());
        // Issue #1222's case: from 1,300 m to 9,000 m, past the top of both.
        let above = environment.beyond_tables([1300.0, 9000.0]);
        let expected = |table, side, level_msl_m, reached_msl_m| BeyondTable {
            table,
            side,
            level_msl_m,
            reached_msl_m,
        };
        assert_eq!(
            above,
            [
                expected(ProfileTable::Wind, Side::Above, 5600.0, 9000.0),
                expected(ProfileTable::Air, Side::Above, 5600.0, 9000.0),
            ]
        );
        assert_eq!(above[0].past_m(), 3400.0);
        assert_eq!(
            beyond_table_messages(&above, "the flight"),
            [
                "the flight rose to 9000 m above sea level, 3400 m above the weather profile's \
              highest level at 5600 m; above it, the end level's wind is held and the air is \
              the standard atmosphere's, continued from that level, so where the real wind \
              keeps its direction and grows with height above that level, the drift there is \
              too short: the landing reads too far upwind, which for a flight that drifts \
              downwind of the pad is too close to it"
            ]
        );
        // Below the bottom, as only the library can fly (the command line refuses such a site).
        let below = environment.beyond_tables([800.0, 3000.0]);
        assert_eq!(
            below,
            [
                expected(ProfileTable::Wind, Side::Below, 1000.0, 800.0),
                expected(ProfileTable::Air, Side::Below, 1000.0, 800.0),
            ]
        );
        assert_eq!(below[0].past_m(), 200.0);
        let [message] = &beyond_table_messages(&below, "the flight")[..] else {
            panic!("{below:?}")
        };
        assert!(
            message.starts_with(
                "the flight went down to 800 m above sea level, 200 m below the weather \
                 profile's lowest level at 1000 m; below it,"
            ),
            "{message}"
        );
        // Both ends at once, and a NaN height counts as past every end.
        assert_eq!(environment.beyond_tables([800.0, 9000.0]).len(), 4);
        assert_eq!(environment.beyond_tables([f64::NAN, f64::NAN]).len(), 4);
        // A wind's table alone, under the standard atmosphere, is named as the wind's.
        let wind_only = Environment::standard(site())
            .unwrap()
            .with_wind(cut_profile().wind().unwrap().clone());
        let beyond = wind_only.beyond_tables([1300.0, 9000.0]);
        assert_eq!(
            beyond,
            [expected(ProfileTable::Wind, Side::Above, 5600.0, 9000.0)]
        );
        assert!(
            beyond_table_messages(&beyond, "the flight")[0].contains(
                "above the wind table's highest level at 5600 m; above it, the end \
                           level's wind is held, so"
            ),
            "{beyond:?}"
        );
        // An air table alone says nothing of the drift.
        let mut air_only = Environment::standard(site()).unwrap();
        air_only.atmosphere = Arc::new(cut_profile());
        let beyond = air_only.beyond_tables([1300.0, 9000.0]);
        assert_eq!(
            beyond,
            [expected(ProfileTable::Air, Side::Above, 5600.0, 9000.0)]
        );
        let [message] = &beyond_table_messages(&beyond, "the flight")[..] else {
            panic!("{beyond:?}")
        };
        assert!(
            message.ends_with(
                "above the air table's highest level at 5600 m; above it, the air is the \
                 standard atmosphere's, continued from the end level, so what the flight met \
                 there is no measurement or forecast"
            ),
            "{message}"
        );
        // Models given at every height have no ends.
        assert!(
            Environment::standard(site())
                .unwrap()
                .with_wind(ConstantWind::new(5.0, 1.0).unwrap())
                .beyond_tables([0.0, 30_000.0])
                .is_empty()
        );
    }
}
