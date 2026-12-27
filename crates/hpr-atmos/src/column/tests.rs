use super::*;
use crate::air::Atmosphere;
use crate::ussa76::Ussa76;

const CODED: ColumnSource = ColumnSource::Balloon { whole_hpa: true };
const FINE: ColumnSource = ColumnSource::Balloon { whole_hpa: false };
const FORECAST: ColumnSource = ColumnSource::Model { ground: true };
const LEVELS: ColumnSource = ColumnSource::Model { ground: false };

/// Air at `pressure_hpa`, `height_m` and `virtual_k`.
fn at(pressure_hpa: f64, height_m: f64, virtual_k: f64) -> Air {
    Air {
        pressure_pa: pressure_hpa * 100.0,
        geopotential_height_m: height_m,
        virtual_temperature_k: virtual_k,
        slack_m: 0.0,
        slack_k: 0.0,
    }
}

/// A level in hPa, m, °C and a humidity in %.
fn level(pressure_hpa: f64, height_m: f64, temperature_c: f64, humidity_pct: f64) -> ColumnLevel {
    ColumnLevel {
        pressure_pa: pressure_hpa * 100.0,
        geopotential_height_m: height_m,
        temperature_k: temperature_c + 273.15,
        relative_humidity: Some(humidity_pct / 100.0),
        wind_speed_m_s: Some(10.0),
    }
}

/// The 1976 standard atmosphere, dry, at `heights_m` (geopotential, near enough here).
fn standard(heights_m: &[f64]) -> Vec<ColumnLevel> {
    heights_m
        .iter()
        .map(|&height| {
            let air = Ussa76::standard().air(height).unwrap().air;
            ColumnLevel {
                pressure_pa: air.pressure_pa,
                geopotential_height_m: height,
                temperature_k: air.temperature_k,
                relative_humidity: None,
                wind_speed_m_s: Some(10.0),
            }
        })
        .collect()
}

const HEIGHTS_M: [f64; 7] = [
    1_500.0, 2_000.0, 3_000.0, 4_000.0, 5_500.0, 7_000.0, 9_000.0,
];

/// Dry air at 288.15 K from 1000 to 900 hPa: `R_d T / g₀ = 8,434.5 m` and the thickness
/// 888.665 m. Rounded to 1 hPa the pressures can move it 8.903 m, so the allowance is
/// 44.433 + 8.903 + 30 = 83.336 m; rounded to 0.1 hPa (1000.5 to 900.5 hPa, thickness
/// 888.197 m), 75.300 m. Worked out by hand from the equation, not by the code.
#[test]
fn a_layer_fits_within_its_allowance() {
    let lower = at(1_000.0, 0.0, 288.15);
    for (thickness, allowance, source) in [(888.665, 83.336, CODED), (888.197, 75.300, FINE)] {
        let (lower, upper_hpa) = if source == CODED {
            (lower, 900.0)
        } else {
            (at(1_000.5, 0.0, 288.15), 900.5)
        };
        for sign in [1.0, -1.0] {
            let height = |miss: f64| thickness + sign * miss;
            let inside = at(upper_hpa, height(allowance - 0.01), 288.15);
            let outside = at(upper_hpa, height(allowance + 0.01), 288.15);
            assert!(fits(&lower, &inside, source), "{source:?} {sign}");
            assert!(!fits(&lower, &outside, source), "{source:?} {sign}");
        }
    }
    // A coarse answer's step is 1 hPa only at 100 hPa or more: at 50 to 45 hPa, 0.1 hPa.
    let high = at(50.0, 20_000.0, 288.15);
    let thickness = 8_434.49 * (50.0_f64 / 45.0).ln();
    let allowance = 0.05 * thickness + 8_434.49 * (5.0 / 5_000.0 + 5.0 / 4_500.0) + 30.0;
    let upper = at(45.0, 20_000.0 + thickness + allowance + 0.1, 288.15);
    assert!(!fits(&high, &upper, CODED));
    // The layer's mean: 288.15 K below and 278.15 K above give 8,288.16 m and 873.245 m, with
    // an allowance of 82.411 m.
    let cooler = |height: f64| at(900.0, height, 278.15);
    assert!(fits(&lower, &cooler(873.245 + 82.40), CODED));
    assert!(!fits(&lower, &cooler(873.245 + 82.42), CODED));
    // Downward, as a falling balloon's rows are: the same layer, the other way.
    assert!(fits(&at(900.0, 888.665, 288.15), &lower, CODED));
}

/// The soundings page's worked example, from a coded message's rows at 557 hPa (5,035 m, −1.7 °C,
/// 79%) and 549 hPa (−2.5 °C, 81%): `T_v` 272.238 and 271.420 K, `R_d T̄_v / g₀` 7,956.79 m,
/// thickness 115.109 m and allowance 5.755 + 14.389 + 30 = 50.145 m, by hand. Taken as dry,
/// the thickness would be 0.33 m less.
#[test]
fn the_guides_example_fits_as_worked() {
    let air = |p, z, t, rh| Air::from(&level(p, z, t, rh));
    let lower = air(557.0, 5_035.0, -1.7, 79.0);
    assert!((lower.virtual_temperature_k - 272.238).abs() < 1e-3);
    let upper = |height: f64| air(549.0, height, -2.5, 81.0);
    assert!((upper(0.0).virtual_temperature_k - 271.420).abs() < 1e-3);
    for sign in [1.0, -1.0] {
        let height = |miss: f64| 5_035.0 + 115.109 + sign * miss;
        assert!(fits(&lower, &upper(height(50.135)), CODED), "{sign}");
        assert!(!fits(&lower, &upper(height(50.155)), CODED), "{sign}");
    }
    // A 557 hPa row with a digit lost, 57 hPa at 5,035 m, misses the 570 hPa row at 4,852 m by
    // 18.4 km.
    let below = air(570.0, 4_852.0, -0.5, 75.0);
    let lost = air(57.0, 5_035.0, -1.7, 79.0);
    assert!(!fits(&below, &lost, CODED));
}

/// Saturated air at 30 °C: `T_v` is 308.081 K at 1000 hPa and 308.638 K at 900 hPa (WMO-No. 8
/// eq. 12.18 with eq. 4.B.1's 4,233.8 Pa), by hand. A humidity above 100% is taken as 100%;
/// vapor at more than the air's pressure counts as all of it, so `T_v` stays finite.
#[test]
fn virtual_temperature_follows_the_humidity() {
    for (pressure_pa, expected) in [(100_000.0, 308.081), (90_000.0, 308.638)] {
        let t_v = virtual_temperature_k(303.15, 1.0, pressure_pa);
        assert!((t_v - expected).abs() < 1e-3, "{t_v}");
        assert_eq!(virtual_temperature_k(303.15, 1.03, pressure_pa), t_v);
    }
    assert_eq!(virtual_temperature_k(288.15, 0.0, 100_000.0), 288.15);
    let ratio = WATER_VAPOR_MOLECULAR_WEIGHT_KG_PER_KMOL / SEA_LEVEL_MOLECULAR_WEIGHT_KG_PER_KMOL;
    let all_vapor = virtual_temperature_k(333.15, 1.0, 1_000.0);
    assert!((all_vapor - 333.15 / ratio).abs() < 1e-9, "{all_vapor}");
}

/// The table is MIL-HDBK-310's: its heights rise, its pressures fall, and the 1976 standard's
/// pressure at each height (geometric, some 0.5% high in height at 30 km) lies between its two.
/// Between heights the logarithm is interpolated: at 1.5 km, √(842 × 736) and √(930 × 821) hPa.
#[test]
fn the_recorded_pressures_hold_the_standard_atmosphere() {
    for pair in PRESSURES_KM_HPA.windows(2) {
        assert!(pair[0].0 < pair[1].0 && pair[0].1 > pair[1].1 && pair[0].2 > pair[1].2);
    }
    for (km, low, high) in PRESSURES_KM_HPA {
        let standard = Ussa76::standard()
            .air(km * 1_000.0)
            .unwrap()
            .air
            .pressure_pa
            / 100.0;
        assert!(low < standard && standard < high, "{km} km: {standard}");
        let (from, to) = recorded_pressures_pa(km * 1_000.0);
        assert!((from / (100.0 * low) - 1.0).abs() < 1e-12, "{km} km");
        assert!((to / (100.0 * high) - 1.0).abs() < 1e-12, "{km} km");
    }
    let (from, to) = recorded_pressures_pa(1_500.0);
    assert!((from - 78_721.8).abs() < 0.1, "{from}");
    assert!((to - 87_380.2).abs() < 0.1, "{to}");
    // The Dead Sea's shore, 430 m below sea level, has some 1,065 hPa in fair weather.
    let (from, to) = recorded_pressures_pa(-430.0);
    assert!(from < 106_500.0 && 106_500.0 < to, "{from} {to}");
}

#[test]
fn a_number_at_its_limit_is_kept_and_past_it_is_not() {
    let with = |p: f64, z: f64, t: f64, wind: f64| {
        ColumnLevel {
            wind_speed_m_s: Some(wind),
            ..level(p, z, t, 50.0)
        }
        .out_of_range()
    };
    for (p, z, t, wind) in [
        (0.001, 5_000.0, -10.0, 10.0),
        (1_200.0, 5_000.0, -10.0, 10.0),
        (500.0, -1_000.0, -10.0, 10.0),
        (500.0, 90_000.0, -10.0, 10.0),
        (500.0, 5_000.0, -95.0, 10.0),
        (500.0, 5_000.1, -110.0, 10.0),
        (500.0, 30_000.0, -110.0, 10.0),
        (500.0, 30_000.1, -150.0, 10.0),
        (500.0, 5_000.0, 80.0, 10.0),
        (500.0, 5_000.0, -10.0, 0.0),
        (500.0, 5_000.0, -10.0, 130.0),
        (500.0, 5_000.1, -10.0, 200.0),
        (500.0, 30_000.0, -10.0, 200.0),
        (500.0, 30_000.1, -10.0, 300.0),
    ] {
        assert_eq!(with(p, z, t, wind), None, "{p} {z} {t} {wind}");
    }
    for (p, z, t, wind, quantity) in [
        (0.000_99, 5_000.0, -10.0, 10.0, Quantity::Pressure),
        (1_200.1, 5_000.0, -10.0, 10.0, Quantity::Pressure),
        (f64::NAN, 5_000.0, -10.0, 10.0, Quantity::Pressure),
        (500.0, -1_000.1, -10.0, 10.0, Quantity::Height),
        (500.0, 90_000.1, -10.0, 10.0, Quantity::Height),
        (500.0, 5_000.0, -95.1, 10.0, Quantity::Temperature),
        (500.0, 5_000.1, -110.1, 10.0, Quantity::Temperature),
        (500.0, 30_000.0, -110.1, 10.0, Quantity::Temperature),
        (500.0, 30_000.1, -150.1, 10.0, Quantity::Temperature),
        (500.0, 5_000.0, 80.1, 10.0, Quantity::Temperature),
        (500.0, 5_000.0, -10.0, -0.1, Quantity::WindSpeed),
        (500.0, 5_000.0, -10.0, 130.1, Quantity::WindSpeed),
        (500.0, 30_000.0, -10.0, 200.1, Quantity::WindSpeed),
        (500.0, 30_000.1, -10.0, 300.1, Quantity::WindSpeed),
    ] {
        assert_eq!(with(p, z, t, wind), Some(quantity), "{p} {z} {t} {wind}");
    }
}

/// What a test does to a level to make it wrong.
type Spoil = fn(&mut ColumnLevel);

/// One bad number costs its level alone, with its reason, and the rest hold.
#[test]
fn one_bad_level_is_named_and_the_rest_hold() {
    let good = standard(&HEIGHTS_M);
    for source in [FORECAST, LEVELS] {
        assert_eq!(check_column(&good, source), Ok(vec![None; 7]));
        for k in 1..7 {
            let spoiled: [(Spoil, LevelFault); 4] = [
                (
                    |l| l.wind_speed_m_s = Some(18_882.1),
                    LevelFault::OutOfRange(Quantity::WindSpeed),
                ),
                (
                    |l| l.temperature_k += 273.15,
                    LevelFault::OutOfRange(Quantity::Temperature),
                ),
                (|l| l.geopotential_height_m += 2_000.0, LevelFault::Misfit),
                (|l| l.pressure_pa /= 10.0, LevelFault::Misfit),
            ];
            for (spoil, fault) in spoiled {
                let mut levels = good.clone();
                spoil(&mut levels[k]);
                let mut expected = vec![None; 7];
                expected[k] = Some(fault);
                assert_eq!(
                    check_column(&levels, source),
                    Ok(expected),
                    "{source:?} {k}"
                );
            }
        }
    }
    // Without a ground, the lowest level is one like the others.
    let mut levels = good.clone();
    levels[0].geopotential_height_m += 2_000.0;
    let expected = [vec![Some(LevelFault::Misfit)], vec![None; 6]].concat();
    assert_eq!(check_column(&levels, LEVELS), Ok(expected));
}

/// One level's temperature wrong either way asks the air to cool faster than it can on one side of
/// it, `g₀/R_d` = 34.16 K/km, so the level is left out and its neighbors kept. The thickness alone would
/// pass it: 40 K at one end moves a 250 m layer by `287.05 × 20 / 9.80665 × ln(p₁/p₂)`, under 18 m.
#[test]
fn a_level_warmer_or_colder_than_its_neighbors_allow_is_left_out() {
    let heights: Vec<f64> = (0..12).map(|k| 1_000.0 + 250.0 * f64::from(k)).collect();
    let good = standard(&heights);
    for source in [FORECAST, LEVELS] {
        for off_k in [41.0, -20.5, 13.0, -13.0] {
            let mut levels = good.clone();
            levels[5].temperature_k += off_k;
            let mut expected = vec![None; 12];
            expected[5] = Some(LevelFault::Misfit);
            assert_eq!(
                check_column(&levels, source),
                Ok(expected),
                "{source:?} {off_k}"
            );
        }
    }
    // 250 m allow 8.54 K and the slack of 5 K; the standard air cools 1.625 K of it. So 11.9 K
    // too cold is kept and 12.0 K isn't.
    for (off_k, kept) in [(-11.9, true), (-12.0, false)] {
        let mut levels = good.clone();
        levels[5].temperature_k += off_k;
        let faults = check_column(&levels, LEVELS).unwrap();
        assert_eq!(faults[5].is_none(), kept, "{off_k}");
    }
    // A model's ground has 10 K more: 21.9 K too warm is kept and 22.0 K refused, as it can't be left
    // out. Air above it may be 45 K and 2.5 K for the 250 m warmer, and the standard air is 1.625 K
    // colder: a ground 49.1 K too cold is kept and one 49.2 K isn't.
    for (off_k, kept) in [(21.9, true), (22.0, false), (-49.1, true), (-49.2, false)] {
        let mut levels = good.clone();
        levels[0].temperature_k += off_k;
        assert_eq!(check_column(&levels, FORECAST).is_ok(), kept, "{off_k}");
        if off_k < 0.0 {
            assert_eq!(check_column(&levels, FINE).is_ok(), kept, "{off_k}");
        }
    }
    // A balloon's rows have 10 K: 16.9 K too cold is kept and 17.0 K isn't.
    for (off_k, kept) in [(-16.9, true), (-17.0, false)] {
        let mut levels = good.clone();
        levels[5].temperature_k += off_k;
        let faults = check_column(&levels, FINE).unwrap();
        assert_eq!(faults[5].is_none(), kept, "{off_k}");
    }
}

/// The same two levels, the lower one first or last: a falling balloon's rows are held to the same
/// rate as a rising one's.
#[test]
fn air_denser_than_the_air_under_it_overturns_whichever_comes_first() {
    let warm = at(800.0, 2_000.0, 300.0);
    // 100 m allow 3.416 K, and a balloon's slack 10 K.
    for (over_k, overturned) in [(286.6, false), (286.57, true)] {
        let cold = at(790.0, 2_100.0, over_k);
        assert_eq!(overturns(&warm, &cold, FINE), overturned, "{over_k}");
        assert_eq!(overturns(&cold, &warm, FINE), overturned, "{over_k}");
    }
    // Warmer air above doesn't overturn, at any strength.
    assert!(!overturns(&warm, &at(790.0, 2_100.0, 380.0), FINE));
}

/// Air may be 45 K warmer than the air under it, and 10 K more for each kilometer between: 46 K over
/// 100 m, whichever level comes first.
#[test]
fn air_far_warmer_than_the_air_under_it_doesnt_fit() {
    let cold = at(800.0, 2_000.0, 240.0);
    for (over_k, inverted) in [(285.9, false), (286.1, true)] {
        let warm = at(790.0, 2_100.0, over_k);
        assert_eq!(inverts(&cold, &warm), inverted, "{over_k}");
        assert_eq!(inverts(&warm, &cold), inverted, "{over_k}");
    }
    // Colder air above doesn't invert, at any strength.
    assert!(!inverts(
        &at(800.0, 2_000.0, 380.0),
        &at(790.0, 2_100.0, 240.0)
    ));
}

/// The ground's temperature can't be left out, so one that can't be right refuses the file: a code for
/// a missing value, −99 or −999 °C, and one far colder than the air above it, −60 °C under 6.9 °C. The
/// coldest ever recorded, −89.2 °C at Vostok in Antarctica, some 3.4 km of geopotential up, is kept
/// under air 35 K warmer.
#[test]
fn a_ground_far_too_cold_is_refused_and_the_coldest_recorded_kept() {
    let heights: Vec<f64> = (0..12).map(|k| 1_000.0 + 250.0 * f64::from(k)).collect();
    for source in [FORECAST, FINE] {
        for (ground_c, said) in [
            (
                -999.0,
                "a temperature of -999.0 °C, which no air on Earth has",
            ),
            (
                -99.0,
                "a temperature of -99.0 °C, which no air on Earth has",
            ),
            (
                -60.0,
                "and -60.0 °C at 1000.0 m, doesn't fit the levels above it",
            ),
        ] {
            let mut levels = standard(&heights);
            levels[0].temperature_k = ground_c + 273.15;
            let error = check_column(&levels, source).unwrap_err();
            assert!(error.to_string().contains(said), "{source:?}: {error}");
        }
        // Dry air at 610 hPa and −89.2 °C, −54 °C 500 m up and 6 K/km colder from there, its pressures
        // by the hypsometric equation.
        let mut levels = vec![level(610.0, 3_420.0, -89.2, 0.0)];
        for k in 1..8 {
            let below = levels[k - 1];
            let height_m = 3_420.0 + 500.0 * k as f64;
            let temperature_c = -54.0 - 3.0 * (k - 1) as f64;
            let mean_k = 0.5 * (below.temperature_k + temperature_c + 273.15);
            let hpa = below.pressure_pa / 100.0
                * (-STANDARD_GRAVITY_MPS2 * 500.0 / (DRY_AIR_GAS_CONSTANT_J_PER_KG_K * mean_k))
                    .exp();
            levels.push(level(hpa, height_m, temperature_c, 0.0));
        }
        assert_eq!(
            check_column(&levels, source),
            Ok(vec![None; 8]),
            "{source:?}"
        );
    }
}

/// A file with few levels, far apart, holds true air: the standard atmosphere at 1000 and 100 hPa, whose
/// layer is 5.4% thinner than the mean of its two ends' temperatures says, and at 1000 and 50 hPa,
/// 7.5%. The same height some 12% off isn't.
#[test]
fn levels_far_apart_hold_the_standard_atmosphere() {
    for top_m in [16_180.0, 20_580.0] {
        let levels = standard(&[111.0, top_m]);
        assert_eq!(check_column(&levels, LEVELS), Ok(vec![None; 2]), "{top_m}");
    }
    let mut levels = standard(&[111.0, 16_180.0]);
    levels[1].geopotential_height_m *= 0.88;
    assert!(check_column(&levels, LEVELS).is_err());
}

/// A whole column in another unit is refused, and the message names the unit.
#[test]
fn a_column_in_another_unit_is_refused_and_the_unit_named() {
    let of_the_ground: [(Spoil, &str); 4] = [
        (
            |l| l.pressure_pa *= 100.0,
            "pressure looks to be in Pa, read as hPa",
        ),
        (
            |l| l.pressure_pa /= 100.0,
            "pressure looks to be in hPa, read as Pa",
        ),
        (
            |l| l.geopotential_height_m /= 0.3048,
            "height looks to be in feet, read as meters",
        ),
        (
            |l| l.temperature_k += 273.15,
            "temperature looks to be in kelvin, read as °C",
        ),
    ];
    let good = standard(&HEIGHTS_M);
    for (spoil, seems) in of_the_ground {
        let mut levels = good.clone();
        spoil(&mut levels[0]);
        let error = check_column(&levels, FORECAST).unwrap_err();
        assert_eq!(
            error.seems,
            Some(format!("the ground's {seems}")),
            "{error}"
        );
    }
    let of_the_levels: [(Spoil, &str); 5] = [
        (
            |l| l.pressure_pa /= 100.0,
            "pressures look to be in hPa, read as Pa",
        ),
        (
            |l| l.geopotential_height_m /= 0.3048,
            "heights look to be in feet, read as meters",
        ),
        (
            |l| l.geopotential_height_m *= STANDARD_GRAVITY_MPS2,
            "heights look to be in m²/s² (geopotential), read as meters",
        ),
        (
            |l| l.temperature_k += 273.15,
            "temperatures look to be in kelvin, read as °C",
        ),
        (
            |l| l.temperature_k -= 273.15,
            "temperatures look to be in °C, read as kelvin",
        ),
    ];
    for (spoil, seems) in of_the_levels {
        let mut levels = good.clone();
        levels[1..].iter_mut().for_each(spoil);
        let error = check_column(&levels, FORECAST).unwrap_err();
        assert_eq!(error.seems, Some(format!("the levels' {seems}")), "{error}");
        let mut levels = good.clone();
        levels.iter_mut().for_each(spoil);
        let error = check_column(&levels, LEVELS).unwrap_err();
        assert_eq!(error.seems, Some(format!("the levels' {seems}")), "{error}");
    }
}

/// Pressures all 100 times too small fit each other: only the height the lowest has tells them.
/// Its message gives the pressures its height has had, with 10% each way.
#[test]
fn a_column_that_fits_itself_is_held_to_the_recorded_pressures() {
    let mut levels = standard(&HEIGHTS_M);
    for level in &mut levels {
        level.pressure_pa /= 100.0;
    }
    let error = check_column(&levels, LEVELS).unwrap_err();
    assert!(matches!(error.refusal, ColumnRefusal::Lowest { .. }));
    assert_eq!(
        error.to_string(),
        "its lowest level has 8.5 hPa at 1500.0 m, where 708.5 to 961.2 hPa is the most weather has \
         brought, with 10% to spare; the levels' pressures look to be in hPa, read as Pa"
    );
}

/// A forecast's ground may miss its levels by 15% of its height more than they may miss each other:
/// a service can work a site's pressure out from sea level's. A
/// balloon's ground is measured, and gets no such room.
#[test]
fn a_forecasts_ground_has_room_for_a_pressure_worked_out_from_sea_level() {
    let good = standard(&HEIGHTS_M);
    // The ground at 1,500 m, 500 m under its next level: 30 m, 5% of 500 m and 15% of 1,500 m are
    // 280 m, and rounding the pressures adds about 1 m.
    let raised = |miss_m: f64| {
        let mut levels = good.clone();
        for level in &mut levels[1..] {
            level.geopotential_height_m += miss_m;
        }
        levels
    };
    for miss_m in [275.0, -275.0] {
        assert_eq!(
            check_column(&raised(miss_m), FORECAST),
            Ok(vec![None; 7]),
            "{miss_m}"
        );
    }
    for (miss_m, source) in [(290.0, FORECAST), (-290.0, FORECAST), (275.0, FINE)] {
        let error = check_column(&raised(miss_m), source).unwrap_err();
        assert!(
            matches!(error.refusal, ColumnRefusal::GroundMisfit { first: 1, .. }),
            "{miss_m} {source:?}: {error:?}"
        );
    }
}

/// Half or more of the levels wrong leaves nothing to say which are right. A ground no level fits
/// is refused, as it can't be left out; so is one with an impossible number.
#[test]
fn a_column_mostly_wrong_or_with_a_bad_ground_is_refused() {
    let good = standard(&HEIGHTS_M);
    let windy = |count: usize| {
        let mut levels = good.clone();
        for level in levels.iter_mut().rev().take(count) {
            level.wind_speed_m_s = Some(8_798.5);
        }
        check_column(&levels, LEVELS)
    };
    assert_eq!(windy(3).unwrap().iter().flatten().count(), 3);
    let error = windy(4).unwrap_err();
    assert_eq!(
        error.to_string(),
        "4 of its 7 levels can't be air on Earth: one has a wind of 8798.5 m/s"
    );
    let mut levels = good.clone();
    levels[0].geopotential_height_m += 400.0;
    let error = check_column(&levels, FORECAST).unwrap_err();
    assert!(
        matches!(error.refusal, ColumnRefusal::GroundMisfit { first: 1, .. }),
        "{error:?}"
    );
    levels[0].geopotential_height_m = f64::NAN;
    let error = check_column(&levels, FORECAST).unwrap_err();
    assert_eq!(
        error.to_string(),
        "the ground has a height of NaN m, which no air on Earth has"
    );
    // A number too large to print whole is given by its power of ten.
    levels[0].geopotential_height_m = 1e300;
    let error = check_column(&levels, FORECAST).unwrap_err();
    assert_eq!(
        error.to_string(),
        "the ground has a height of 1.000e300 m, which no air on Earth has"
    );
    assert_eq!(check_column(&[], LEVELS), Ok(vec![]));
}

/// Exactly half the levels wrong refuses the file, as one more does: nothing says which half is right.
#[test]
fn a_column_with_half_its_levels_wrong_is_refused() {
    let mut levels = standard(&HEIGHTS_M[..6]);
    for level in &mut levels[3..] {
        level.wind_speed_m_s = Some(8_798.5);
    }
    let error = check_column(&levels, LEVELS).unwrap_err();
    assert!(
        matches!(
            error.refusal,
            ColumnRefusal::Most {
                wrong: 3,
                count: 6,
                ..
            }
        ),
        "{error:?}"
    );
    levels[3].wind_speed_m_s = Some(10.0);
    assert!(check_column(&levels, LEVELS).is_ok());
}

/// A level with a wrong wind alone still says how its neighbors fit, so the layers checked stay thin.
/// A level 100 m off is told by the one under it, the one with the wrong wind: 30 m and 5% of 500 m
/// allow 55 m. With that one passed by, the 1,500 m to the next would allow 105 m.
#[test]
fn a_level_with_a_wrong_wind_still_holds_its_neighbors() {
    let mut levels = standard(&[500.0, 1_500.0, 2_000.0]);
    levels[1].wind_speed_m_s = Some(8_798.5);
    levels[2].geopotential_height_m += 100.0;
    let bad = [
        None,
        Some(LevelFault::OutOfRange(Quantity::WindSpeed)),
        Some(LevelFault::Misfit),
    ];
    assert_eq!(faults(&levels, FINE), Ok(bad.to_vec()));
}

/// A mistaken unit is named only when putting it right leaves nothing wrong.
#[test]
fn a_unit_that_doesnt_explain_every_level_isnt_named() {
    let mut levels = standard(&HEIGHTS_M);
    for level in &mut levels {
        level.pressure_pa /= 100.0;
    }
    assert!(check_column(&levels, LEVELS).unwrap_err().seems.is_some());
    levels[3].wind_speed_m_s = Some(8_798.5);
    assert_eq!(check_column(&levels, LEVELS).unwrap_err().seems, None);
}
