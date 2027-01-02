//! Each published fin's error and side pinned, the inputs that are worked out worked out again, and
//! two other calculators on the same fins.

use std::path::Path;

use super::Side::{Band, Flutter, Safe};
use super::*;

/// Every scored fin: the error in percent, the least figure 3 ratio and its side, one of each a
/// reading of the modulus, in the data file's order.
///
/// Worked out by eq. 18's `q_f = π G_E / (24 ε K (λ + 1))` in a script of its own, not by HPR Sim.
type Pin = (&'static str, &'static [(f64, f64, Side)]);

#[rustfmt::skip]
const PINS: &[Pin] = &[
    ("belgrade-eglass", &[(-45.24, 1005.206, Flutter), (-59.76, 1861.405, Flutter)]),
    ("belgrade-pla", &[(-58.13, 5992.002, Flutter)]),
    ("liege-plate-1", &[(-19.07, 220.737, Flutter)]),
    ("liege-plate-2", &[(-49.42, 315.625, Flutter)]),
    ("tm-x-53-1a", &[(-66.22, 4.740, Flutter)]),
    ("tm-x-53-1b", &[(-68.45, 4.080, Flutter)]),
    ("tm-x-53-1c", &[(-60.04, 1.624, Flutter)]),
    ("tm-x-53-2a", &[(-75.57, 5.606, Flutter)]),
    ("tm-x-53-2b", &[(-60.36, 1.235, Flutter)]),
    ("tm-x-53-2c", &[(-53.42, 0.710, Flutter)]),
    ("asroc-fin", &[(-30.08, 3.018, Flutter)]),
    ("tm-4180-h1", &[(-38.17, 2.372, Flutter)]),
    ("tm-4180-l1", &[(-23.34, 1.543, Flutter)]),
    ("d1594-645", &[(20.76, 0.516, Flutter)]),
    ("agard-445.6-solid", &[(-0.58, 4.861, Flutter)]),
    ("agard-445.6-weakened", &[(53.33, 0.404, Flutter)]),
    ("l55j21-1", &[(-44.58, 2.496, Flutter), (-43.23, 2.379, Flutter), (-24.19, 1.334, Flutter)]),
    ("l55j21-2", &[(-45.77, 2.571, Flutter), (-44.45, 2.450, Flutter), (-25.45, 1.361, Flutter)]),
    ("l55j21-3", &[(-43.52, 3.264, Flutter), (-42.14, 3.111, Flutter), (-31.92, 2.247, Flutter)]),
    ("l52k14-steel", &[(55.82, 0.420, Flutter)]),
    ("tn-3902-aluminum", &[(57.01, 0.456, Flutter)]),
    ("baghdad-glass", &[(26.37, 23.842, Flutter)]),
    ("rm-3231-tunnel", &[(-13.30, 95.893, Flutter)]),
    ("mit-0-0-90", &[(-36.22, 424.378, Flutter), (-38.38, 454.691, Flutter), (-36.22, 424.378, Flutter), (-38.38, 454.691, Flutter)]),
    ("mit-45-45-0", &[(46.95, 73.558, Flutter), (27.68, 97.444, Flutter), (-37.19, 402.606, Flutter), (-39.32, 431.364, Flutter)]),
    ("mit-30-30-0", &[(27.70, 96.695, Flutter), (11.69, 126.395, Flutter), (-38.81, 421.107, Flutter), (-40.88, 451.186, Flutter)]),
    ("mit-15-15-0", &[(-2.16, 193.565, Flutter), (-11.50, 236.558, Flutter), (-32.78, 410.034, Flutter), (-35.06, 439.323, Flutter)]),
    ("mit-15-m15-0", &[(-12.65, 193.565, Flutter), (-20.98, 236.558, Flutter), (-39.98, 410.034, Flutter), (-42.02, 439.323, Flutter)]),
    ("mit-m15-15-0", &[(16.47, 193.565, Flutter), (5.36, 236.558, Flutter), (-19.98, 410.034, Flutter), (-22.69, 439.323, Flutter)]),
    ("mit-fwd-0-0-90", &[(-4.82, 319.581, Flutter), (-8.05, 342.408, Flutter), (-4.82, 319.581, Flutter), (-8.05, 342.408, Flutter)]),
    ("mit-fwd-15-m15-0", &[(10.82, 150.864, Flutter), (0.25, 184.374, Flutter), (-23.86, 319.581, Flutter), (-26.44, 342.408, Flutter)]),
    ("mit-fwd-30-m30-0", &[(80.57, 73.383, Flutter), (57.93, 95.922, Flutter), (-13.48, 319.581, Flutter), (-16.41, 342.408, Flutter)]),
    ("rm-2944-1101", &[(7.19, 1.981, Flutter)]),
    ("rm-2944-1102", &[(8.04, 2.528, Flutter)]),
    ("rm-2944-1108", &[(9.29, 1.906, Flutter)]),
    ("rm-2944-1110", &[(11.93, 1.919, Flutter)]),
    ("rm-2944-1111", &[(13.51, 1.892, Flutter)]),
    ("rm-2944-1112", &[(11.05, 2.467, Flutter)]),
    ("rm-2944-1113", &[(7.11, 2.532, Flutter)]),
    ("rm-2944-1114", &[(14.76, 2.311, Flutter)]),
    ("rm-2944-1115", &[(13.27, 2.372, Flutter)]),
    ("rm-2944-1117", &[(9.06, 4.277, Flutter)]),
    ("rm-2944-1118", &[(2.33, 3.419, Flutter)]),
    ("rm-2944-1121", &[(-7.71, 3.411, Flutter)]),
    ("rm-2944-1122", &[(14.63, 3.508, Flutter)]),
    ("rm-2944-1123", &[(1.83, 3.231, Flutter)]),
    ("rm-2944-1127", &[(8.35, 1.487, Flutter)]),
    ("rm-2944-1136", &[(33.54, 0.588, Flutter)]),
    ("rm-2944-1137", &[(32.99, 0.691, Flutter)]),
    ("rm-2944-1138", &[(41.77, 0.694, Flutter)]),
    ("rm-2944-1139", &[(38.99, 0.881, Flutter)]),
    ("rm-2944-1140", &[(23.88, 1.061, Flutter)]),
    ("rm-2944-1142", &[(26.72, 0.869, Flutter)]),
    ("rm-2944-1143", &[(38.71, 0.929, Flutter)]),
    ("rm-2949-20-1120", &[(24.27, 1.772, Flutter), (18.36, 1.953, Flutter)]),
    ("rm-2949-20-1160", &[(25.80, 0.596, Flutter), (35.50, 0.513, Flutter)]),
    ("rm-2949-20-1161", &[(41.08, 0.385, Flutter), (46.51, 0.357, Flutter)]),
    ("rm-2949-20-1162", &[(33.22, 0.522, Flutter), (37.12, 0.493, Flutter)]),
    ("rm-2949-20-1163", &[(25.81, 0.324, Flutter), (30.26, 0.302, Band)]),
    ("rm-2949-20-1164", &[(22.57, 1.579, Flutter), (27.21, 1.465, Flutter)]),
    ("rm-2949-20-1166", &[(20.00, 1.001, Flutter), (22.32, 0.963, Flutter)]),
    ("rm-2949-20-1167", &[(31.01, 2.196, Flutter), (38.31, 1.971, Flutter)]),
    ("rm-2949-40-1124", &[(31.36, 0.912, Flutter), (31.03, 0.917, Flutter)]),
    ("rm-2949-40-1125", &[(7.93, 1.672, Flutter), (24.60, 1.255, Flutter)]),
    ("rm-2949-40-1129", &[(14.92, 1.003, Flutter), (31.57, 0.765, Flutter)]),
    ("rm-2949-40-1130", &[(9.74, 1.035, Flutter), (21.41, 0.846, Flutter)]),
    ("rm-2949-40-1131", &[(8.97, 3.737, Flutter), (-12.18, 5.754, Flutter)]),
    ("rm-2949-40-1132", &[(9.30, 1.672, Flutter), (26.17, 1.255, Flutter)]),
    ("rm-2949-40-1133", &[(21.26, 2.006, Flutter), (26.64, 1.840, Flutter)]),
    ("rm-2949-40-1144", &[(13.97, 0.758, Flutter), (29.84, 0.584, Flutter)]),
    ("rm-2949-40-1145", &[(27.05, 0.662, Flutter), (46.64, 0.497, Flutter)]),
    ("rm-2949-40-1146", &[(26.80, 0.618, Flutter), (43.23, 0.484, Flutter)]),
    ("rm-2949-40-1147", &[(4.14, 0.713, Flutter), (34.07, 0.430, Flutter)]),
    ("rm-2949-40-1150", &[(21.86, 0.593, Flutter), (33.95, 0.491, Flutter)]),
    ("rm-2949-40-1151", &[(25.86, 0.585, Flutter), (36.97, 0.494, Flutter)]),
    ("rm-2949-40-1152", &[(21.26, 0.502, Flutter), (27.24, 0.456, Flutter)]),
    ("rm-2949-40-1155", &[(10.48, 1.678, Flutter), (8.66, 1.735, Flutter)]),
    ("rm-2949-60-1168", &[(-6.35, 1.366, Flutter), (37.88, 0.630, Flutter)]),
    ("rm-2949-60-1169", &[(2.74, 0.848, Flutter), (34.36, 0.496, Flutter)]),
    ("rm-2949-60-1170", &[(-15.71, 0.992, Flutter), (25.76, 0.446, Flutter)]),
    ("rm-2949-60-1171", &[(-18.43, 0.750, Flutter), (15.36, 0.375, Flutter)]),
    ("rm-2949-60-1172", &[(17.59, 0.700, Flutter), (42.69, 0.475, Flutter)]),
    ("rm-2949-60-1173", &[(-8.86, 2.895, Flutter), (-12.88, 3.168, Flutter)]),
    ("rm-2949-60-1174", &[(-8.08, 1.552, Flutter), (21.68, 0.886, Flutter)]),
    ("rm-2949-60-1175", &[(17.08, 1.967, Flutter), (22.79, 1.788, Flutter)]),
    ("rm-2949-60-1178", &[(17.46, 0.597, Flutter), (36.51, 0.442, Flutter)]),
    ("rm-3231-40-1176", &[(-9.44, 2.154, Flutter)]),
    ("rm-3231-40-1193", &[(-5.78, 1.990, Flutter)]),
    ("rm-3231-50-1177", &[(-12.54, 1.629, Flutter)]),
    ("rm-3231-50-1195", &[(-19.15, 2.303, Flutter)]),
    ("rm-3231-60-1196", &[(-33.88, 2.688, Flutter)]),
    ("rm-3231-60-1198", &[(-21.70, 1.261, Flutter)]),
];

/// The wings seen fluttering: the figure 3 ratio at sea-level pressure, and its side.
#[rustfmt::skip]
const SEEN: &[(&str, f64, Side)] = &[
    ("l55a14-1", 0.7444, Flutter),
    ("l55a14-2", 1.1550, Flutter),
    ("l55a14-3", 0.4612, Flutter),
    ("l55a14-4", 0.6255, Flutter),
    ("l55a14-5", 1.7553, Flutter),
    ("l52e06a", 1.9273, Flutter),
    ("l52e06a", 1.5173, Flutter),
    ("l54d12a", 0.1774, Safe),
    ("l54d12a", 0.7097, Flutter),
    ("sl54g29-3", 0.0971, Safe),
    ("rm-3231-1179", 0.2348, Safe),
];

/// The plates that diverged: eq. 18's flutter speed at sea level over the divergence speed, one a
/// reading of the modulus, by the same script.
#[rustfmt::skip]
const DIVERGED: &[(&str, &[f64])] = &[
    ("mit-m15-m15-0", &[1.3588, 1.2292]),
    ("mit-m30-30-0", &[1.4613, 1.2781]),
    ("mit-m30-m30-0", &[2.9578, 2.5870]),
    ("mit-m45-45-0", &[1.7871, 1.5527]),
    ("mit-m45-m45-0", &[3.1742, 2.7578]),
    ("rm-2944-1126", &[1.7131]),
    ("mit-fwd-m15-15-0", &[1.4582, 1.3190]),
    ("mit-fwd-m15-m15-0", &[1.8470, 1.6708]),
    ("mit-fwd-m30-30-0", &[2.3367, 2.0438]),
    ("mit-fwd-m30-m30-0", &[3.6113, 3.1587]),
    ("mit-fwd-45-45-0", &[2.2267, 1.9346]),
    ("mit-fwd-45-m45-0", &[2.2267, 1.9346]),
    ("mit-fwd-m45-45-0", &[3.1810, 2.7637]),
    ("mit-fwd-m45-m45-0", &[4.4534, 3.8692]),
];

fn root() -> &'static Path {
    Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))
}

fn inputs() -> (Onsets, Calculators) {
    (
        read_onsets(root()).expect("the measured fins read"),
        read_calculators(root()).expect("the calculators' answers read"),
    )
}

fn scored() -> FlutterReport {
    let (data, calculators) = inputs();
    score(&data, &calculators).expect("every fin scores")
}

/// The outline and thickness of a scored fin, by its id.
fn outline<'a>(data: &'a Onsets, id: &str) -> &'a Outline {
    data.fin
        .iter()
        .find(|fin| fin.id == id)
        .map(|fin| &fin.planform)
        .or_else(|| {
            let (set, _) = id.rsplit_once('-')?;
            let set = data.wing_set.iter().find(|wings| wings.id == set)?;
            Some(&set.planform)
        })
        .expect("a scored fin is in the data")
}

#[test]
fn each_fins_error_and_side_are_pinned() {
    let report = scored();
    assert_eq!(report.fins.len(), PINS.len(), "a fin without a pin");
    for (fin, (id, readings)) in report.fins.iter().zip(PINS) {
        assert_eq!(fin.id, *id);
        assert_eq!(fin.readings.len(), readings.len(), "{id}");
        for (reading, (percent, ratio, side)) in fin.readings.iter().zip(*readings) {
            let name = format!("{id}, {}", reading.reading);
            let error = 100.0 * reading.relative_error;
            assert!(
                (error - percent).abs() < 0.02,
                "{name}: {error} for {percent}%"
            );
            let off = reading.figure_3_ratio / ratio - 1.0;
            assert!(
                off.abs() < 2e-3,
                "{name}: D/G_E {} for {ratio}",
                reading.figure_3_ratio
            );
            assert_eq!(reading.side, *side, "{name}");
        }
    }
}

#[test]
fn each_seen_wings_side_is_pinned() {
    let report = scored();
    assert_eq!(report.seen.len(), SEEN.len());
    for (wing, (id, ratio, side)) in report.seen.iter().zip(SEEN) {
        assert_eq!(wing.id, *id);
        let off = wing.figure_3_ratio / ratio - 1.0;
        assert!(
            off.abs() < 2e-3,
            "{id}: D/G_E {} for {ratio}",
            wing.figure_3_ratio
        );
        assert_eq!(wing.side, *side, "{id}");
    }
}

#[test]
fn each_diverged_plates_ratio_is_pinned() {
    let report = scored();
    let readings: usize = DIVERGED.iter().map(|(_, ratios)| ratios.len()).sum();
    assert_eq!(report.diverged.len(), readings);
    let mut scores = report.diverged.iter();
    for (id, ratios) in DIVERGED {
        for ratio in *ratios {
            let plate = scores.next().expect("a reading");
            assert_eq!(plate.id, *id);
            let found = plate.flutter_speed_m_s / plate.divergence_speed_m_s;
            assert!(
                (found / ratio - 1.0).abs() < 1e-3,
                "{id}: {found} for {ratio}"
            );
        }
    }
    // The page: on one ply's modulus, 6.0 or 5.6 GPa by MIT's two sets of constants, up to 8 of its
    // 13 plates still read above, by up to 1.9 times. The speed goes as the modulus's square root.
    let on_one_ply = [("in-plane", 6.0), ("bending", 5.6)].map(|(constants, ply_gpa)| {
        let ratios: Vec<f64> = report
            .diverged
            .iter()
            .filter(|plate| plate.id.starts_with("mit-") && plate.reading.contains(constants))
            .map(|plate| {
                plate.flutter_speed_m_s / plate.divergence_speed_m_s
                    * (ply_gpa * 1e9 / plate.shear_modulus_pa).sqrt()
            })
            .collect();
        let above = ratios.iter().filter(|ratio| **ratio > 1.0).count();
        (ratios.len(), above, ratios.into_iter().fold(0.0, f64::max))
    });
    let [(plates, above, most), (_, fewer, _)] = on_one_ply;
    assert_eq!((plates, above, fewer), (13, 8, 7));
    assert!((most - 1.90).abs() < 0.005, "{most}");
    // The page's "1.23 to 4.45 times".
    let every = || DIVERGED.iter().flat_map(|(_, ratios)| *ratios).copied();
    let [least, most] = [
        every().fold(f64::MAX, f64::min),
        every().fold(0.0, f64::max),
    ];
    assert!(
        (least - 1.23).abs() < 0.005 && (most - 4.45).abs() < 0.005,
        "{least} {most}"
    );
}

/// The air a fin fluttered in: the standard day's at sea level where it is assumed, and else from
/// the table's own speed, Mach number and dynamic pressure.
#[test]
fn an_onsets_air_is_its_own() {
    let report = scored();
    let onset = |id: &str| {
        report
            .fins
            .iter()
            .find(|fin| fin.id == id)
            .expect("a fin")
            .onset
    };
    let assumed = onset("belgrade-eglass");
    assert!((assumed.temperature_k - 288.15).abs() < 0.05, "{assumed:?}");
    assert!(
        (assumed.pressure_pa - 101_325.0).abs() < 1e-6,
        "{assumed:?}"
    );
    // ½ρV² in the standard day's 1.225 kg/m³, at Belgrade's 19.6 m/s.
    assert!(
        (assumed.dynamic_pressure_pa / (0.5 * 1.225 * 19.6 * 19.6) - 1.0).abs() < 1e-4,
        "{assumed:?}"
    );
    // NASA TM 100492 Table II: 1,008.4 ft/s at Mach 0.954 and 60.6 lb/ft². T = a²/(γR) with a in
    // m/s, and p = 2q/(γM²).
    let thin = onset("agard-445.6-weakened");
    let sound: f64 = 1_008.4 / 0.954 * 0.3048;
    assert!(
        (thin.temperature_k - sound * sound / (1.4 * 287.053)).abs() < 0.05,
        "{thin:?}"
    );
    let pressure = 2.0 * 60.6 * 47.880_26 / (1.4 * 0.954 * 0.954);
    assert!((thin.pressure_pa / pressure - 1.0).abs() < 1e-6, "{thin:?}");
}

/// What the flutter page and the evidence register say of the set: its size, its spread and its
/// largest flattering error.
#[test]
fn the_set_and_its_largest_flattering_error() {
    let report = scored();
    assert_eq!(report.fins.len(), 92);
    assert_eq!(report.designs(), 85);
    assert_eq!(report.groups().len(), 6);
    let worst = report.worst().expect("a worst reading");
    assert_eq!(worst.tool, "HPR Sim");
    assert_eq!(worst.fin, "mit-fwd-30-m30-0");
    assert!((100.0 * worst.relative_error - 80.57).abs() < 0.02);
    let every = report.fins.iter().flat_map(|fin| &fin.readings);
    assert!(
        every
            .clone()
            .all(|reading| reading.relative_error <= worst.relative_error)
    );
    // Martin's figure 4 covers thickness ratios from 1% to 10%: some of the fins lie inside.
    let inside = |fin: &&FinScore| (0.01..=0.10).contains(&fin.thickness_ratio);
    assert_eq!(report.fins.iter().filter(inside).count(), 76);
    let [slow, fast] = report.mach_range();
    assert!(
        (slow - 0.0309).abs() < 1e-4 && (fast - 3.0).abs() < 1e-12,
        "{slow} {fast}"
    );
    // The onsets scored stop at Mach 1.64, and every fin that reads high at 1.42. The faster ones
    // are thin aluminum plates', none of them scored: the flutter page says so.
    let [slow, fast] = report.scored_mach_range();
    assert!(
        (slow - 0.0309).abs() < 1e-4 && (fast - 1.64).abs() < 1e-12,
        "{slow} {fast}"
    );
    let high = |fin: &&FinScore| fin.readings.iter().any(|r| r.relative_error > 0.0);
    let fastest_high = report
        .fins
        .iter()
        .filter(high)
        .map(|fin| fin.onset.mach)
        .fold(0.0, f64::max);
    assert!((fastest_high - 1.415).abs() < 5e-3, "{fastest_high}");
    let faster: Vec<_> = report
        .fins
        .iter()
        .filter(|fin| fin.mach_range[1] > 1.64)
        .collect();
    assert_eq!(faster.len(), 6);
    assert!(
        faster
            .iter()
            .all(|fin| fin.thickness_ratio < 0.003 && !high(fin))
    );
    let [thin, thick] = report.thickness_range();
    assert!(
        (thin - 0.002_167).abs() < 1e-5 && (thick - 0.1).abs() < 1e-12,
        "{thin} {thick}"
    );
}

/// The onset scored is the one that shows HPR Sim's speed at its highest: no other row of a fin's
/// table gives a larger error.
#[test]
fn no_other_onset_of_a_fin_reads_higher() {
    let (data, calculators) = inputs();
    let report = score(&data, &calculators).expect("every fin scores");
    let mut rows = 0;
    for fin in &data.fin {
        let scored = &report
            .fins
            .iter()
            .find(|score| score.id == fin.id)
            .expect("scored")
            .readings;
        for row in &fin.onset.rows {
            let mut alone = data.clone();
            alone.fin = vec![Fin {
                onset: OnsetTable {
                    columns: fin.onset.columns.clone(),
                    rows: vec![row.clone()],
                },
                ..fin.clone()
            }];
            alone.wing_set.clear();
            let alone = score(&alone, &calculators).expect("one onset scores");
            for (one, all) in alone.fins[0].readings.iter().zip(scored) {
                assert!(
                    one.relative_error <= all.relative_error + 1e-12,
                    "{}: {row:?}",
                    fin.id
                );
            }
            rows += 1;
        }
    }
    assert!(rows > data.fin.len());
}

#[test]
fn a_row_that_contradicts_itself_is_refused() {
    let (data, calculators) = inputs();
    let mut refused = 0;
    for (at, fin) in data.fin.iter().enumerate() {
        for row in &fin.refused {
            let mut with = data.clone();
            with.fin[at].onset.rows.push(row.row.clone());
            let error = score(&with, &calculators)
                .expect_err("the row is refused")
                .to_string();
            assert!(
                error.contains(&fin.id) && error.contains("contradicts itself"),
                "{error}"
            );
            refused += 1;
        }
    }
    assert_eq!(refused, 2);
}

/// The RAE's Mach numbers are its speeds over 1,117 ft/s. Three disagree by over 1%, one
/// by 4%, which would hide 5 points of a flattering error: the speed is what is scored.
#[test]
fn a_printed_mach_number_that_disagrees_with_its_speed_is_not_scored() {
    let (data, calculators) = inputs();
    let mut off = Vec::new();
    for wing in data.wing_set.iter().flat_map(|set| &set.wing) {
        if (wing.mach * 1117.0 / wing.speed_ft_s - 1.0).abs() > 0.01 {
            off.push(wing.model);
        }
    }
    assert_eq!(off, [1127, 1169, 1173]);
    let report = score(&data, &calculators).expect("every fin scores");
    let wing = report
        .fins
        .iter()
        .find(|fin| fin.id == "rm-2944-1127")
        .expect("the wing");
    assert!(
        (wing.onset.mach - 845.0 / 1116.45).abs() < 1e-4,
        "{}",
        wing.onset.mach
    );
}

#[test]
fn an_outline_or_a_source_that_is_missing_is_refused() {
    let (data, calculators) = inputs();
    let mut both = data.clone();
    both.fin[0].planform.thickness_ratio = Some(0.01);
    assert!(score(&both, &calculators).is_err());
    let mut unknown = data.clone();
    unknown.fin[0].source = "nowhere".to_owned();
    let error = score(&unknown, &calculators)
        .expect_err("no such source")
        .to_string();
    assert!(error.contains("nowhere"), "{error}");
    let mut empty = data;
    empty.fin[0].onset.rows.clear();
    assert!(score(&empty, &calculators).is_err());
}

/// Inputs that would score without a word and come out wrong.
#[test]
fn an_input_no_test_can_give_is_refused() {
    let (data, calculators) = inputs();
    let refused = |what: &str, change: &dyn Fn(&mut Onsets)| {
        let mut changed = data.clone();
        change(&mut changed);
        let error = score(&changed, &calculators).expect_err(what).to_string();
        assert!(error.contains(what), "{error}");
    };
    refused("named twice", &|data| {
        data.fin[1].id = data.fin[0].id.clone()
    });
    refused("named twice", &|data| {
        data.wing_set[0].wing[1].model = data.wing_set[0].wing[0].model
    });
    refused("no modulus", &|data| data.fin[0].modulus.clear());
    refused("no modulus", &|data| data.seen[0].modulus.clear());
    refused("no modulus", &|data| data.diverged[0].modulus.clear());
    refused("two readings of one name", &|data| {
        data.fin[0].modulus[1].reading = data.fin[0].modulus[0].reading.clone();
    });
    refused("a modulus that isn't positive", &|data| {
        data.seen[0].modulus[0].value = -1.0
    });
    refused("no wing of the set", &|data| {
        data.wing_set[0].wing[0].design = 1
    });
    // A repeat of a repeat would count a design of its own.
    refused("no wing of the set", &|data| {
        let repeat = data.wing_set[0]
            .wing
            .iter()
            .position(|wing| wing.design != wing.model)
            .expect("a repeat");
        data.wing_set[0].wing[0].design = data.wing_set[0].wing[repeat].model;
    });
    refused("a source named twice", &|data| {
        data.source[1].id = data.source[0].id.clone()
    });
    refused("a column given twice", &|data| {
        data.fin[0].onset.columns.push(Column::SpeedFtS);
        data.fin[0].onset.rows[0].push(64.3);
    });
    refused("taken as assumed", &|data| {
        data.fin[0].onset.columns.push(Column::Mach);
        data.fin[0].onset.rows[0].push(0.0576);
    });
    refused("at sea level only", &|data| {
        data.wing_set[0].air.basis = Basis::Measured
    });
    refused("taken as assumed", &|data| {
        let fin = data
            .fin
            .iter_mut()
            .find(|fin| fin.id == "asroc-fin")
            .expect("the fin");
        fin.air.basis = Basis::Assumed;
    });
    refused("an onset that isn't positive", &|data| {
        data.fin[0].onset.rows[0][0] = -19.6
    });
    refused("measured off the wing", &|data| {
        data.wing_set[0].stiffness_arm = 70.0
    });
    refused("a speed or a stiffness", &|data| {
        data.wing_set[0].wing[0].stiffness_lb_ft = 0.0
    });
    refused("a divergence speed", &|data| {
        data.diverged[0].speed_m_s = 0.0
    });
}

/// RocketPy's flutter function on the same fins and moduli: √2 above HPR Sim's speed, as its
/// constant, 1.337 per psi, is half of eq. 18's 39.3/14.7. The flattering side.
#[test]
fn rocketpys_speed_is_the_square_root_of_two_above() {
    let (data, calculators) = inputs();
    let report = score(&data, &calculators).expect("every fin scores");
    let mut readings = 0;
    for fin in &report.fins {
        for reading in &fin.readings {
            let answer = calculators
                .rocketpy
                .fins
                .iter()
                .find(|answer| answer.id == fin.id && answer.reading == reading.reading)
                .expect("RocketPy answered");
            // The effective modulus the script worked out for itself.
            let modulus = answer.shear_modulus_pa / reading.shear_modulus_pa - 1.0;
            assert!(modulus.abs() < 1e-9, "{}: {modulus:e}", fin.id);
            let theirs = 1.0 + rocketpy_error(&calculators, fin, reading).expect("answered");
            let ratio = theirs / (1.0 + reading.relative_error);
            assert!(
                (ratio / 2f64.sqrt() - 1.0).abs() < 1e-3,
                "{}: {ratio}",
                fin.id
            );
            readings += 1;
        }
    }
    assert_eq!(readings, calculators.rocketpy.fins.len());
    let [_, theirs, _] = &report.worst[..] else {
        panic!("three tools are compared");
    };
    assert_eq!(theirs.fin, report.worst[0].fin);
    assert!(
        (100.0 * theirs.relative_error - 155.35).abs() < 0.02,
        "{}",
        theirs.relative_error
    );
}

/// Bennett's calculator on the same fins and on its own examples. It takes `ε`, the place of the
/// section's mass behind the quarter chord, from the outline's centroid over the root chord, where
/// Martin's constant and HPR Sim hold it at 0.25. Divided out, the two agree within 0.1%.
#[test]
fn bennetts_calculator_agrees_but_for_its_centroid() {
    let (data, calculators) = inputs();
    let report = score(&data, &calculators).expect("every fin scores");
    let agree = |name: &str, ours: f64, theirs: f64, epsilon: f64| {
        let ratio = ours / theirs;
        let explained = (epsilon / 0.25).sqrt();
        assert!(
            (ratio / explained - 1.0).abs() < 1e-3,
            "{name}: {ratio} for {explained}"
        );
        // Where its ε is within 2% of 0.25, no choice is left to name.
        (ratio - 1.0).abs() < 0.01
    };
    let (mut within, mut unanswered) = (0, 0);
    let mut answers = calculators.bennett.fins.iter();
    for fin in &report.fins {
        let shape = outline(&data, &fin.id);
        let panel = panel(&fin.id, shape).expect("a panel");
        // The trapezoid's centroid behind the root's leading edge, so that an outline or a sweep
        // edited since the calculator ran is caught.
        let (root, tip) = (shape.root, shape.tip);
        let sweep = shape.span * shape.le_sweep_deg.to_radians().tan();
        let centroid = (sweep * (root + 2.0 * tip) + root * root + root * tip + tip * tip)
            / (3.0 * (root + tip));
        for reading in &fin.readings {
            let answer = answers.next().expect("Bennett's calculator answered");
            assert_eq!((&answer.id, &answer.reading), (&fin.id, &reading.reading));
            let off = answer.epsilon - (centroid / root - 0.25);
            assert!(
                off.abs() < 1e-6,
                "{}: its ε is {off} off: run it again",
                fin.id
            );
            let (Some(sound_speed_m_s), Some(flutter_speed_m_s)) =
                (answer.sound_speed_m_s, answer.flutter_speed_m_s)
            else {
                // The same choice again: ahead of the quarter chord, its ε is negative, and it has
                // no speed to give.
                assert!(
                    answer.epsilon < 0.0 && fin.id.starts_with("mit-fwd-"),
                    "{}",
                    fin.id
                );
                unanswered += 1;
                continue;
            };
            let ours = panel
                .flutter_speed_m_s(
                    reading.shear_modulus_pa,
                    answer.pressure_pa,
                    sound_speed_m_s,
                )
                .expect("a flutter speed");
            within += usize::from(agree(&fin.id, ours, flutter_speed_m_s, answer.epsilon));
        }
    }
    assert!(answers.next().is_none(), "an answer without a fin");
    // Its ε lowers a swept fin's speed, so its largest flattering error is on an unswept wing.
    let theirs = report.worst.last().expect("three tools are compared");
    assert_eq!(theirs.fin, "tn-3902-aluminum");
    assert!(
        (100.0 * theirs.relative_error - 57.01).abs() < 0.1,
        "{}",
        theirs.relative_error
    );
    assert_eq!((within, unanswered), (53, 12));

    let (mut examples, mut others) = (Vec::new(), Vec::new());
    for example in &calculators.bennett.examples {
        // The program takes any polygon; eq. 18 and HPR Sim take a trapezoid.
        let Some([root, tip, span, sweep, thickness]) = example.trapezoid_m else {
            others.push(example.file.as_str());
            continue;
        };
        let outline = Outline {
            unit: LengthUnit::Mm,
            root: 1e3 * root,
            tip: 1e3 * tip,
            span: 1e3 * span,
            thickness: Some(1e3 * thickness),
            thickness_ratio: None,
            le_sweep_deg: (sweep / span).atan().to_degrees(),
            basis: Basis::Stated,
        };
        let ours = panel(&example.file, &outline)
            .expect("a panel")
            .flutter_speed_m_s(
                example.shear_modulus_pa,
                example.pressure_pa,
                example.sound_speed_m_s,
            )
            .expect("a flutter speed");
        // trap_SI.csv holds the vertices to a millimeter and the input file the chords in full, so
        // its area is 0.4% small there. Eq. 18 takes the aspect ratio as A³/(A + 2).
        let shape = |a: f64| a.powi(3) / (a + 2.0);
        let rounded = shape(example.aspect_ratio) / shape(2.0 * span / (root + tip));
        let limit = if example.file == "trap_rocket_SI.py" {
            0.011
        } else {
            1e-3
        };
        assert!((rounded - 1.0).abs() < limit, "{}: {rounded}", example.file);
        agree(
            &example.file,
            ours,
            example.flutter_speed_m_s,
            example.epsilon * rounded,
        );
        examples.push(example.file.as_str());
    }
    assert_eq!(
        examples,
        ["trap_rocket.py", "trap_rocket_SI.py", "tri_rocket.py"]
    );
    // The two that aren't trapezoids: a curved outline and one of six corners.
    assert_eq!(others, ["peregrine_rocket.py", "poly_rocket.py"]);
}

/// The moduli the data file calls derived, worked out again from what their sources print.
#[test]
fn derived_moduli_follow_from_their_sources() {
    let (data, _) = inputs();
    let fin = |id: &str| data.fin.iter().find(|fin| fin.id == id).expect("a fin");
    let gpa = |modulus: &Modulus| modulus.value * modulus.unit.pascals() / 1e9;
    // Lamination theory: a ply's in-plane stiffness in shear, turned by an angle.
    let turned = |[e1, e2, nu, g]: [f64; 4], degrees: f64| {
        let held = 1.0 - nu * nu * e2 / e1;
        let (q11, q22, q12) = (e1 / held, e2 / held, nu * e2 / held);
        let (sin, cos) = degrees.to_radians().sin_cos();
        (q11 + q22 - 2.0 * q12 - 2.0 * g) * (sin * cos).powi(2) + g * (sin.powi(4) + cos.powi(4))
    };
    // Belgrade's eight plies, a quarter each way, in the plate's own plane (Table 3 p. 583; ν from
    // the 2024 article, Aerospace 11(1):26, Fig. 15).
    let eglass = [41.0, 10.4, 0.28, 4.3];
    let plane = [0.0, 45.0, -45.0, 90.0].map(|angle| turned(eglass, angle));
    let effective = plane.iter().sum::<f64>() / 4.0;
    assert!((effective / gpa(&fin("belgrade-eglass").modulus[0]) - 1.0).abs() < 1e-6);
    // MIT's six plies in twist: 12 D66/t³, where a ply's share goes as the cube of its distance
    // from the middle, 19, 7 and 1 of 27 (Hollowell Table A-1 p. 110).
    let plies = [[130.0, 10.5, 0.28, 6.0], [98.0, 7.9, 0.28, 5.6]];
    let layups: [(&str, [f64; 3]); 22] = [
        ("mit-0-0-90", [0.0, 0.0, 90.0]),
        ("mit-45-45-0", [45.0, 45.0, 0.0]),
        ("mit-30-30-0", [30.0, 30.0, 0.0]),
        ("mit-15-15-0", [15.0, 15.0, 0.0]),
        ("mit-15-m15-0", [15.0, -15.0, 0.0]),
        ("mit-m15-15-0", [-15.0, 15.0, 0.0]),
        ("mit-m15-m15-0", [-15.0, -15.0, 0.0]),
        ("mit-m30-30-0", [-30.0, 30.0, 0.0]),
        ("mit-m30-m30-0", [-30.0, -30.0, 0.0]),
        ("mit-m45-45-0", [-45.0, 45.0, 0.0]),
        ("mit-m45-m45-0", [-45.0, -45.0, 0.0]),
        ("mit-fwd-0-0-90", [0.0, 0.0, 90.0]),
        ("mit-fwd-15-m15-0", [15.0, -15.0, 0.0]),
        ("mit-fwd-30-m30-0", [30.0, -30.0, 0.0]),
        ("mit-fwd-m15-15-0", [-15.0, 15.0, 0.0]),
        ("mit-fwd-m15-m15-0", [-15.0, -15.0, 0.0]),
        ("mit-fwd-m30-30-0", [-30.0, 30.0, 0.0]),
        ("mit-fwd-m30-m30-0", [-30.0, -30.0, 0.0]),
        ("mit-fwd-45-45-0", [45.0, 45.0, 0.0]),
        ("mit-fwd-45-m45-0", [45.0, -45.0, 0.0]),
        ("mit-fwd-m45-45-0", [-45.0, 45.0, 0.0]),
        ("mit-fwd-m45-m45-0", [-45.0, -45.0, 0.0]),
    ];
    for (id, layup) in layups {
        let moduli = data
            .fin
            .iter()
            .map(|fin| (&fin.id, &fin.modulus))
            .chain(
                data.diverged
                    .iter()
                    .map(|plate| (&plate.id, &plate.modulus)),
            )
            .find_map(|(plate, moduli)| (plate == id).then_some(moduli))
            .expect("a plate");
        for (modulus, ply) in moduli.iter().zip(plies) {
            let [outer, middle, inner] = layup.map(|angle| turned(ply, angle));
            let twist = (19.0 * outer + 7.0 * middle + inner) / 27.0;
            assert!(
                (twist - gpa(modulus)).abs() < 0.006,
                "{id}: {twist} for {}",
                gpa(modulus)
            );
        }
    }
    // E/(2(1 + ν)) for the printed PLA and for Liège's aluminum.
    assert!((gpa(&fin("belgrade-pla").modulus[0]) - 1.25 / 2.6).abs() < 5e-5);
    for plate in ["liege-plate-1", "liege-plate-2"] {
        assert!((gpa(&fin(plate).modulus[0]) - 70.0 / 2.66).abs() < 5e-4);
    }
    // The Wood Handbook's Sitka spruce: a bending modulus of 1.57 Msi raised by 10%, times each
    // ratio.
    for wing in ["l55j21-1", "l55j21-2", "l55j21-3"] {
        for (modulus, ratio) in fin(wing).modulus.iter().zip([0.061, 0.064]) {
            assert!((modulus.value - 1.57 * 1.1 * ratio).abs() < 6e-5, "{wing}");
        }
    }
    // A panel's twist under a couple, by TN 4197's eqs. 11 and 12: θ = ∫ 6M/(G_E c t³) dy from the
    // root to the station, with c linear and t/c constant.
    let twisted = |outline: &Outline, [couple_lb_in, twist_rad, station_in]: [f64; 3]| {
        let lost = (outline.root - outline.tip) / outline.span;
        let there = outline.root - lost * station_in;
        let integral = (there.powi(-3) - outline.root.powi(-3)) / (3.0 * lost);
        let ratio = outline.thickness_ratio.expect("a ratio");
        6.0 * couple_lb_in * integral / (twist_rad * ratio.powi(3)) / 1e6
    };
    let seen = |id: &str| data.seen.iter().find(|wing| wing.id == id).expect("a wing");
    let loaded = [
        // RM L55J21 Tables III to V, the third panel's stations measured to its rounded tip.
        (
            &fin("l55j21-1").planform,
            fin("l55j21-1").modulus.last(),
            [53.68, 0.015_257, 0.7 * 15.0],
        ),
        (
            &fin("l55j21-2").planform,
            fin("l55j21-2").modulus.last(),
            [39.96, 0.011_687, 0.7 * 15.0],
        ),
        (
            &fin("l55j21-3").planform,
            fin("l55j21-3").modulus.last(),
            [62.90, 0.019_397, 0.625 * 12.36],
        ),
        // RM L52E06a Table IV and RM L54D12a Table II.
        (
            &seen("l52e06a").planform,
            seen("l52e06a").modulus.last(),
            [84.0, 0.010_68, 10.6],
        ),
        (
            &seen("l54d12a").planform,
            seen("l54d12a").modulus.last(),
            [186.75, 0.010_803, 10.0],
        ),
    ];
    for (planform, modulus, load) in loaded {
        let modulus = modulus.expect("a measured one");
        assert_eq!(
            modulus.reading,
            "effective, from the measured twist under load"
        );
        let found = twisted(planform, load);
        assert!(
            (found / modulus.value - 1.0).abs() < 0.01,
            "{found} for {}",
            modulus.value
        );
    }
    // RAE's stiffnesses in lb ft per radian at 0.7 of the span, on tapered wings: one radian of
    // twist under twelve times that in lb in. The sets' own moduli are pinned with their errors.
    let stiff = [
        (
            &fin("rm-3231-tunnel").planform,
            fin("rm-3231-tunnel").modulus.last(),
            62.0,
        ),
        (
            &seen("rm-3231-1179").planform,
            seen("rm-3231-1179").modulus.last(),
            4_450.0,
        ),
    ];
    for (planform, modulus, lb_ft) in stiff {
        let modulus = modulus.expect("a measured one");
        let found = 6.894_757 * twisted(planform, [12.0 * lb_ft, 1.0, 0.7 * planform.span]);
        assert!(
            (found / gpa(modulus) - 1.0).abs() < 5e-4,
            "{found} for {}",
            modulus.value
        );
    }
    // Baghdad's calculated GJ, 4.202 N·m², on a chord of 100 mm and a thickness of 6 mm: 6 GJ/(c t³).
    let glass = 6.0 * 4.202 / (0.1 * 0.006_f64.powi(3)) / 1e9;
    assert!((glass / gpa(&fin("baghdad-glass").modulus[0]) - 1.0).abs() < 5e-4);
}

/// `cargo xtask validate --check` compares the committed section through this.
#[test]
fn a_moved_number_or_word_is_a_difference() {
    let report = scored();
    assert_eq!(report.difference(&report.clone()), None);
    let mut moved = report.clone();
    moved.fins[3].readings[0].relative_error += 1e-5;
    assert!(
        report
            .difference(&moved)
            .is_some_and(|what| what.contains("relative_error"))
    );
    let mut side = report.clone();
    side.fins[3].readings[0].side = Safe;
    assert!(report.difference(&side).is_some());
    let mut fewer = report.clone();
    fewer.left_out.pop();
    assert!(report.difference(&fewer).is_some());
}

#[test]
fn the_section_names_every_fin_and_its_error() {
    let report = scored();
    let text = report.to_markdown();
    for fin in &report.fins {
        let row = text
            .lines()
            .find(|line| line.starts_with(&format!("| {} |", fin.id)))
            .unwrap_or_else(|| panic!("no row for {}", fin.id));
        let error = format!("{:+.1}%", 100.0 * fin.readings[0].relative_error);
        assert!(row.contains(&error), "{row}");
    }
    // A row left out of a scored fin's table is named with its reason.
    let refused: Vec<_> = report.fins.iter().flat_map(|fin| &fin.refused).collect();
    assert_eq!(refused.len(), 2);
    for row in refused {
        assert!(text.contains(&row.why), "{}", row.why);
    }
    // Every fin is under one of the steps, a set of wings by its own name.
    let steps = text
        .split("### How finely each onset is known")
        .nth(1)
        .expect("the steps");
    let steps = steps.split("\n### ").next().expect("the section");
    for fin in &report.fins {
        let name = fin.set.as_deref().unwrap_or(&fin.id);
        let named = |line: &str| {
            let names = line
                .trim_start_matches("- ")
                .split(':')
                .next()
                .unwrap_or_default();
            line.contains(&fin.step) && names.split(", ").any(|one| one == name)
        };
        assert_eq!(
            steps.lines().filter(|line| named(line)).count(),
            1,
            "{name}"
        );
    }
    assert!(text.contains("The largest is +80.6%, on mit-fwd-30-m30-0"));
    assert!(
        text.contains("The scored onsets lie at Mach 0.03 to 1.64, on fins 0.22% to 10.0% thick")
    );
    assert!(text.contains("other onsets reach Mach 3.00"));
}
