//! The margin of a rocket with one fin set behind another reads high, so it carries its low end
//! ([#730](https://github.com/nrdptel/fusionspace-eridanus/issues/730), ADR-498).

use std::f64::consts::PI;

use hpr_aero::fins_in_line::IN_LINE_SHARE;
use hpr_aero::{AeroModel, Flow, NormalForceColumn, NormalForceTable};
use hpr_atmos::ConstantWind;
use hpr_core::DVec3;
use hpr_core::interp::{Extrapolation, Interpolation, Table1D};
use hpr_design::{Part, Rocket};
use proptest::prelude::*;
use serde_json::{Value, json};

use crate::envelope::EnvelopeFlag;
use crate::environment::Environment;
use crate::flight::{EventKind, FlightSettings, Simulation};
use crate::metrics::{FlightMetrics, LeastMargin, Margin, margin, weakest_margin};
use crate::rail::Rail;
use crate::recovery::{CanopyType, Device, DeviceDrag, Separation, Trigger};

use crate::testing::{design, site, windy_environment};

const IN: f64 = 0.0254;

fn material() -> Value {
    json!({"name": "test", "density": {"kind": "bulk", "kg_m3": 1000.0}})
}

/// A fin set's part, its lengths in inches, with its root's leading edge `station_in` from the nose
/// tip.
fn fins(
    id: &str,
    count: u32,
    [root, tip, sweep, span]: [f64; 4],
    turn_deg: f64,
    station_in: f64,
) -> Value {
    json!({"id": id, "name": "", "position": {"from": "absolute", "station_m": station_in * IN},
        "part": {"fin_set": {
            "count": count,
            "planform": {"kind": "trapezoidal", "root_chord_m": root * IN, "tip_chord_m": tip * IN,
                "span_m": span * IN, "sweep_m": sweep * IN},
            "thickness_m": 0.002, "base_angle_rad": turn_deg.to_radians(),
            "material": material()}}})
}

fn tube(id: &str, length_in: f64, diameter_in: f64, children: Vec<Value>) -> Value {
    json!({"id": id, "name": "", "children": children, "part": {"body_tube": {
        "length_m": length_in * IN, "outer_radius_m": 0.5 * diameter_in * IN,
        "thickness_m": 0.001, "material": material()}}})
}

fn aero(stages: &Value) -> AeroModel {
    let rocket: Rocket = serde_json::from_value(json!({
        "name": "", "stages": stages, "reference_diameter": {"kind": "maximum"},
        "configurations": []
    }))
    .unwrap();
    AeroModel::new(&rocket.layout().unwrap()).unwrap()
}

/// Hagerty's two-stage tunnel model of 1975 (configuration 1), at the stations worked out in
/// `docs/research/hagerty-full-paper.md` (section 2): a 1.75 in camera nose whose slope acts 2 in
/// from the tip, its shoulder down to the 1.625 in body 7 in back, and two sets of four fins in
/// line with their trailing edges 5.0 in apart. With `booster_fins` false, his configuration 1a.
fn hagerty(booster_fins: bool) -> AeroModel {
    let ogive = json!({"id": "nose", "name": "", "part": {"nose_cone": {
        "shape": {"kind": "ogive", "radius_ratio": 1.0}, "length_m": 4.29 * IN,
        "base_radius_m": 0.875 * IN, "wall": {"kind": "filled"}, "shoulder": null,
        "material": material()}}});
    let shoulder = json!({"id": "shoulder", "name": "", "part": {"transition": {
        "shape": {"kind": "conical"}, "length_m": 0.2 * IN, "fore_radius_m": 0.875 * IN,
        "aft_radius_m": 0.8125 * IN, "wall": {"kind": "filled"}, "material": material()}}});
    let upper = fins("upper-fins", 4, [3.0, 2.0, 0.5, 2.25], 0.0, 20.0);
    let booster = fins("booster-fins", 4, [3.5, 2.5, 0.5, 2.75], 0.0, 24.5);
    let behind = if booster_fins {
        vec![booster]
    } else {
        Vec::new()
    };
    aero(&json!([
        {"id": "upper", "name": "", "components": [
            ogive, tube("camera", 2.61, 1.75, vec![]), shoulder,
            tube("upper-tube", 15.9, 1.625, vec![upper])]},
        {"id": "booster", "name": "", "components": [tube("booster-tube", 5.0, 1.625, behind)]}
    ]))
}

/// The margin and its low end, calibers.
fn ends(margin: &Margin) -> (f64, f64) {
    let low = margin.low_end.expect("one fin set flies behind another");
    (low.margin_cal.unwrap(), margin.margin_cal.unwrap())
}

/// The issue's own test: summed, Hagerty's model reads its margin high, by 1.0 to 2.0 calibers.
///
/// His slopes are the project's fits of the report's graphs, per radian on 15.5 cm², one pair for
/// each fit and copy (`docs/research/hagerty-tunnel-lift.md`, section 3): without the booster's
/// fins, then with them. He measured no moment, so what they added is put at their own center of
/// pressure; the last pair is the third of their lift they kept at 23°.
#[test]
fn the_summed_margin_reads_high_on_hagertys_two_stage_model() {
    let mach = 0.03;
    let (one, two) = (hagerty(false), hagerty(true));
    let slope = |model: &AeroModel| model.normal_force(&Flow::axial(mach)).unwrap();
    let (front, both) = (slope(&one), slope(&two));
    let booster_slope = both.slope_per_rad - front.slope_per_rad;
    let booster_m = (both.moment_slope_m - front.moment_slope_m) / booster_slope;
    // Barrowman's own values, worked out by hand in the note: 36.58 per radian, with the center of
    // pressure at 22.55 in and the booster's fins' 20.59 at 25.49 in.
    assert!((both.slope_per_rad - 36.58).abs() < 0.05, "{both:?}");
    assert!((booster_slope - 20.59).abs() < 0.05, "{booster_slope}");
    assert!((booster_m / IN - 25.49).abs() < 0.01, "{}", booster_m / IN);
    let cp_m = both.cp_station_m.unwrap();
    assert!((cp_m / IN - 22.55).abs() < 0.03, "{}", cp_m / IN);

    let given = margin(&two, &Flow::axial(mach), 18.0 * IN).unwrap();
    let (low, high) = ends(&given);
    let d = two.reference_diameter_m();
    let measured = |without: f64, with: f64| {
        let front_m = front.cp_station_m.unwrap();
        ((without * front_m + (with - without) * booster_m) / with - 18.0 * IN) / d
    };
    let fits = [
        (13.6, 17.5),
        (14.6, 17.1),
        (13.0, 15.4),
        (14.0, 14.8),
        (16.3, 18.7),
        (16.0, 19.2),
    ];
    for (without, with) in fits {
        // The tunnel's slope is under half the sum's to just over half of it.
        assert!(with < 0.55 * both.slope_per_rad, "{with}");
        let reads_high = high - measured(without, with);
        assert!((1.3..2.0).contains(&reads_high), "{with}: {reads_high}");
        assert!(measured(without, with) >= low, "{with}: {low}");
    }
    // At 23° they kept a third of their lift, and the sum still reads a caliber high.
    let kept = front.slope_per_rad + 0.33 * booster_slope;
    let reads_high = high - measured(front.slope_per_rad, kept);
    assert!((0.95..1.1).contains(&reads_high), "{reads_high}");
    // The low end is the booster's fins at the least share measured on them, 0.03.
    let least = front.slope_per_rad + IN_LINE_SHARE * booster_slope;
    let by_hand = measured(front.slope_per_rad, least);
    assert!((low - by_hand).abs() < 1e-9, "{low} {by_hand}");
}

/// A 54 mm ogive and tube with fin sets given as `(count, turn, span, root's leading edge)`, the
/// lengths in inches, their roots 3 in.
fn with_sets(sets: &[(u32, f64, f64, f64)]) -> AeroModel {
    let sets: Vec<Value> = sets
        .iter()
        .enumerate()
        .map(|(index, &(count, turn_deg, span, station))| {
            let shape = [3.0, 1.5, 1.0, span];
            fins(&format!("set{index}"), count, shape, turn_deg, station)
        })
        .collect();
    aero(&json!([{"id": "stage", "name": "", "components": [
        {"id": "nose", "name": "", "part": {"nose_cone": {
            "shape": {"kind": "ogive", "radius_ratio": 1.0}, "length_m": 8.0 * IN,
            "base_radius_m": 1.1 * IN, "wall": {"kind": "filled"}, "shoulder": null,
            "material": material()}}},
        tube("body", 40.0, 2.2, sets)
    ]}]))
}

/// The margin about `cg_m` with each rear set at the share `kept` picks from its least one to 1,
/// worked out here from the model's parts.
fn margin_keeping(model: &AeroModel, flow: &Flow, cg_m: f64, kept: &[f64]) -> Option<f64> {
    let parts = model.components(flow).unwrap();
    let (mut slope, mut moment_m) = (0.0, 0.0);
    for (index, part) in parts.iter().enumerate() {
        let rear = model
            .rear_fin_sets()
            .iter()
            .position(|set| set.component == index);
        let share = rear.map_or(1.0, |at| {
            let least = model.rear_fin_sets()[at].least_share;
            least + kept[at] * (1.0 - least)
        });
        slope += share * part.normal_force.slope_per_rad;
        moment_m += share * part.normal_force.moment_slope_m;
    }
    (slope > 0.0).then(|| (moment_m / slope - cg_m) / model.reference_diameter_m())
}

proptest! {
    // A model a case, half a second each in a debug build; 256 cases passed when it was written.
    #![proptest_config(ProptestConfig::with_cases(32))]

    /// The low end is the least margin the rear sets' shares can give: never above the margin
    /// itself, nor above the margin at any mix of shares from each set's least one to 1. In the
    /// weakest plane too, where a set is a pair of fins or one.
    #[test]
    fn the_low_end_is_the_least_over_every_share(
        counts in prop::array::uniform3(1_u32..5),
        turns in prop::array::uniform3(0.0_f64..90.0),
        spans in prop::array::uniform3(0.5_f64..4.0),
        gaps in prop::array::uniform2(0.0_f64..8.0),
        three in any::<bool>(),
        mach in 0.0_f64..2.0,
        roll in 0.0_f64..6.3,
        kept in prop::array::uniform3(0.0_f64..=1.0),
        cg_in in 10.0_f64..45.0,
    ) {
        let last_in = 45.0;
        let middle_in = last_in - 3.0 - gaps[0];
        let first_in = middle_in - 3.0 - gaps[1];
        let mut sets = vec![
            (counts[0], turns[0], spans[0], last_in),
            (counts[1], turns[1], spans[1], middle_in),
        ];
        if three {
            sets.push((counts[2], turns[2], spans[2], first_in));
        }
        let model = with_sets(&sets);
        prop_assert_eq!(model.rear_fin_sets().len(), sets.len() - 1);
        let flow = Flow::new(mach, 0.0, roll);
        let cg_m = cg_in * IN;
        let given = margin(&model, &flow, cg_m).unwrap();
        let low = given.low_end.unwrap();
        // A low end that can't be given stands: it says no margin can be.
        if let Some(low_cal) = low.margin_cal {
            prop_assert!(low_cal <= given.margin_cal.unwrap());
            let mixed = margin_keeping(&model, &flow, cg_m, &kept).unwrap();
            prop_assert!(low_cal <= mixed + 1e-9 * (1.0 + mixed.abs()), "{low_cal} {mixed}");
        }
        let weakest = weakest_margin(&model, mach, cg_m).unwrap();
        let weakest_low = weakest.low_end.unwrap();
        if let (Some(weakest_cal), Some(low_cal)) = (weakest_low.margin_cal, low.margin_cal) {
            prop_assert!(weakest_cal <= low_cal + 1e-9 * (1.0 + low_cal.abs()));
            prop_assert!(weakest_cal <= weakest.margin_cal.unwrap());
        }
    }
}

/// The margin itself stays the sum of the sets, and a rocket with one set is told of no low end.
#[test]
fn only_a_set_behind_another_gives_a_low_end() {
    let (one, two) = (
        with_sets(&[(3, 0.0, 2.0, 45.0)]),
        with_sets(&[(3, 0.0, 2.0, 45.0), (3, 0.0, 2.0, 30.0)]),
    );
    let flow = Flow::axial(0.3);
    let single = margin(&one, &flow, 0.6).unwrap();
    assert!(single.low_end.is_none() && single.margin_cal.is_some());
    assert!(weakest_margin(&one, 0.0, 0.6).unwrap().low_end.is_none());

    let pair = margin(&two, &flow, 0.6).unwrap();
    let sum = two.normal_force(&flow).unwrap();
    assert_eq!(pair.normal_force_slope_per_rad, sum.slope_per_rad);
    assert_eq!(pair.cp_station_m, sum.cp_station_m);
    let (low, high) = ends(&pair);
    // The three fins aft lose nearly all their lift: over a caliber on this rocket.
    assert!(low < high - 1.0, "{low} {high}");
    let (weak_low, weak_high) = ends(&weakest_margin(&two, 0.3, 0.6).unwrap());
    assert!((weak_low - low).abs() < 1e-9 && (weak_high - high).abs() < 1e-9);

    // A normal-force table stands for the whole rocket, tandem fins and all.
    let table = hpr_aero::NormalForceTable::from_rasaero_csv(
        "Mach,Alpha,CN,CN Potential,CP\n0,0,0,0,40\n1,0,0,0,40\n0,2,0.3,0.3,40\n1,2,0.3,0.3,40\n",
    )
    .unwrap();
    let tabled = two.with_normal_force_table(table).unwrap();
    assert!(tabled.rear_fin_sets().is_empty());
    assert!(margin(&tabled, &flow, 0.6).unwrap().low_end.is_none());
}

/// A rear set ahead of the center of pressure holds the margin down, so counting less of it would
/// raise the margin: the low end leaves it whole.
#[test]
fn a_cut_that_would_raise_the_margin_is_not_taken() {
    // Two small sets near the nose, and a large one at the tail that keeps most of its lift.
    let model = with_sets(&[
        (4, 0.0, 6.0, 45.0),
        (4, 0.0, 0.6, 16.0),
        (4, 0.0, 0.6, 12.0),
    ]);
    let [tail, canard] = model.rear_fin_sets() else {
        panic!("{:?}", model.rear_fin_sets())
    };
    assert!(tail.least_share > 0.5 && canard.least_share == IN_LINE_SHARE);
    let flow = Flow::axial(0.3);
    let given = margin(&model, &flow, 0.6).unwrap();
    let (low, _) = ends(&given);
    let by_shares = |tail_kept: f64, canard_kept: f64| {
        margin_keeping(&model, &flow, 0.6, &[tail_kept, canard_kept]).unwrap()
    };
    assert!((low - by_shares(0.0, 1.0)).abs() < 1e-9);
    assert!(low < by_shares(0.0, 0.0) - 0.01);
}

/// The synthetic two-stage design, flown from a 6 m rail with the sustainer released 0.5 s after
/// the booster burns out.
fn two_stage() -> Simulation {
    let sim = Simulation::new(
        &design("synthetic-two-stage-75mm-54mm"),
        "j760-i175",
        Environment::standard(site()).unwrap(),
        Rail::vertical(6.0),
        FlightSettings::default(),
    )
    .unwrap();
    let booster = sim
        .assembly()
        .motors
        .iter()
        .position(|motor| motor.mount == "booster-motor-mount")
        .unwrap();
    let tumble = DeviceDrag::tumbling_stages(sim.assembly(), (1, 1)).unwrap();
    let release = Trigger::Burnout {
        motor: booster,
        delay_s: 0.5,
    };
    sim.with_recovery(vec![
        Device::new(
            "main",
            DeviceDrag::canopy(CanopyType::FlatCircular, 1.2),
            Trigger::Apogee,
        ),
        Device::new("tumble", tumble, Trigger::Time { time_s: 0.0 }).on_body(1),
    ])
    .unwrap()
    .with_separation(Separation::new(release, 0))
    .unwrap()
}

/// Every margin in `value`, by its path: each object with a `margin_cal`, and each `min_*_margin_cal`
/// of a summary. Returns the paths whose margin comes with no low end. A parsed map loses its order,
/// so [`low_ends_come_first`] holds that.
fn margins_given_alone(value: &Value, path: &str, seen: &mut usize) -> Vec<String> {
    let mut alone = Vec::new();
    match value {
        Value::Object(map) => {
            let is_margin = path.ends_with("_margin_cal") || map.contains_key("margin_cal");
            // The low end itself has a margin and no low end of its own.
            if is_margin && !path.ends_with("low_end") {
                *seen += 1;
                let high = if map.contains_key("margin_cal") {
                    "margin_cal"
                } else {
                    "value"
                };
                assert!(map[high].is_number(), "{path}");
                if map["low_end"].is_null() {
                    alone.push(path.to_owned());
                }
            }
            for (key, child) in map {
                alone.extend(margins_given_alone(child, &format!("{path}.{key}"), seen));
            }
        }
        Value::Array(items) => {
            for (index, child) in items.iter().enumerate() {
                alone.extend(margins_given_alone(
                    child,
                    &format!("{path}[{index}]"),
                    seen,
                ));
            }
        }
        _ => {}
    }
    alone
}

/// Whether each margin in the JSON text `json` comes after a low end: in the text, no `margin_cal` or
/// least margin's `value` opens an object that has one.
fn low_ends_come_first(json: &str) -> bool {
    let after = |key: &str, from: usize| json[from..].find(key).map(|at| from + at);
    let mut margins = 0;
    let mut at = 0;
    while let Some(found) = after("_margin_cal\":{\"", at) {
        at = found + "_margin_cal\":{".len();
        margins += 1;
        if !json[at..].starts_with("\"low_end\":") {
            return false;
        }
    }
    margins > 0
}

/// A two-stage flight's summary gives no margin without its low end ahead of it. The booster's fins
/// leave with it, so the sustainer alone has neither.
#[test]
fn a_two_stage_summary_never_gives_the_high_margin_alone() {
    let sim = two_stage();
    let mut metrics = FlightMetrics::new();
    let result = sim.run(&mut metrics).unwrap();
    let summary = metrics.summary(&result, sim.environment()).unwrap();

    assert!(low_ends_come_first(
        &serde_json::to_string(&summary).unwrap()
    ));
    // In a margin itself too, and in the flag of a flight unstable under power.
    let margin = serde_json::to_string(&summary.pad_stability.unwrap().static_margin).unwrap();
    let low_end = margin.find("low_end").unwrap();
    assert!(low_end < margin.find("\"margin_cal\"").unwrap(), "{margin}");
    assert!(
        low_end < margin.find("\"cp_station_m\"").unwrap(),
        "{margin}"
    );
    let mut stack = serde_json::to_value(&summary).unwrap();
    let sustainer =
        ["static", "flight"].map(|kind| stack[format!("min_sustainer_{kind}_margin_cal")].take());
    let mut seen = 0;
    let alone = margins_given_alone(&stack, "summary", &mut seen);
    assert!(alone.is_empty(), "{alone:?}");
    // The pad's two, the rail exit's two, and the four least margins over the climb.
    assert_eq!(seen, 8, "{stack}");
    for margin in sustainer {
        assert!(margin["value"].is_number() && margin["low_end"].is_null());
    }

    let least = |margin: Option<LeastMargin>| {
        let margin = margin.unwrap();
        let low = margin.low_end.unwrap();
        (low.value.unwrap(), margin.value)
    };
    for margin in [
        summary.min_static_margin_cal,
        summary.min_flight_margin_cal,
        summary.min_powered_static_margin_cal,
        summary.min_powered_flight_margin_cal,
    ] {
        let (low, high) = least(margin);
        assert!(low < high, "{low} {high}");
    }
    let rail = summary.rail_exit_stability.unwrap();
    let (rail_low, rail_high) = ends(&rail.static_margin);
    assert!(least(summary.min_static_margin_cal).0 <= rail_low && rail_low < rail_high);
}

/// A flight unstable under power raises its flag on the margin it flew, and the flag carries the low
/// end, given first in what it says.
#[test]
fn an_unstable_stacks_flag_gives_the_low_end_first() {
    let sim = two_stage();
    let mut metrics = FlightMetrics::new();
    let result = sim.run(&mut metrics).unwrap();
    let mut summary = metrics.summary(&result, sim.environment()).unwrap();
    // As flown the stack is stable on both ends, and raises no such flag.
    let unstable = |summary: &crate::FlightSummary| {
        let flags = summary.envelope_flags();
        let of = |flag: &&EnvelopeFlag| flag.name() == "unstable_under_power";
        flags.iter().find(of).copied()
    };
    assert!(unstable(&summary).is_none());
    // The low end alone below zero raises none either: the flight flew the sum.
    let mut least = summary.min_powered_static_margin_cal.unwrap();
    let mut low = least.low_end.unwrap();
    (low.value, low.time_s) = (Some(-2.0), 0.25);
    least.low_end = Some(low);
    summary.min_powered_static_margin_cal = Some(least);
    assert!(unstable(&summary).is_none());
    (least.value, least.time_s) = (-0.3, 0.75);
    summary.min_powered_static_margin_cal = Some(least);
    let flag = unstable(&summary).unwrap();
    let EnvelopeFlag::UnstableUnderPower { low_end, .. } = flag else {
        panic!("{flag:?}")
    };
    assert_eq!(low_end, Some(low));
    let message = flag.message();
    assert!(
        message.starts_with(
            "the static margin falls to -2.00 calibers at its low end, at 0.25 s, and to -0.30 at \
             most, at 0.75 s while a motor burns"
        ),
        "{message}"
    );
}

/// A two-stage flight's summary with the least of two margins while a motor burns, the static one and
/// the one at the flight's own Mach number, set to `static_cal` and `flight_cal`: each its low end and
/// then its value, calibers.
fn with_powered_leasts(static_cal: (f64, f64), flight_cal: (f64, f64)) -> crate::FlightSummary {
    let sim = two_stage();
    let mut metrics = FlightMetrics::new();
    let result = sim.run(&mut metrics).unwrap();
    let mut summary = metrics.summary(&result, sim.environment()).unwrap();
    let set = |margin: &mut Option<LeastMargin>, (low, high): (f64, f64)| {
        let margin = margin.as_mut().unwrap();
        margin.value = high;
        margin.time_s = 0.75;
        let low_end = margin.low_end.as_mut().unwrap();
        low_end.value = Some(low);
        low_end.time_s = 0.25;
    };
    set(&mut summary.min_powered_static_margin_cal, static_cal);
    set(&mut summary.min_powered_flight_margin_cal, flight_cal);
    summary
}

/// A flight unstable only at its own Mach number raises its flag on that margin, and the flag gives
/// that margin's low end first. A flight unstable at Mach 0 gives the static margin's.
#[test]
fn a_flag_gives_the_low_end_of_the_margin_that_raised_it() {
    let flag = |summary: &crate::FlightSummary| {
        let flags = summary.envelope_flags();
        let of = |flag: &&EnvelopeFlag| flag.name() == "unstable_under_power";
        flags.iter().find(of).copied()
    };
    let at_speed = flag(&with_powered_leasts((-1.5, 0.21), (-2.5, -0.3))).unwrap();
    assert!(
        at_speed.message().starts_with(
            "the margin at the flight's own Mach number falls to -2.50 calibers at its low end, at \
             0.25 s, and to -0.30 at most, at 0.75 s while a motor burns"
        ),
        "{}",
        at_speed.message()
    );
    let at_rest = flag(&with_powered_leasts((-1.5, -0.1), (-2.5, -0.3))).unwrap();
    assert!(
        at_rest.message().starts_with(
            "the static margin falls to -1.50 calibers at its low end, at 0.25 s, and to -0.10 at \
             most, at 0.75 s while a motor burns"
        ),
        "{}",
        at_rest.message()
    );
    // The low ends alone below zero raise nothing: the flight flew the sum.
    assert_eq!(flag(&with_powered_leasts((-1.5, 0.21), (-2.5, 0.3))), None);
}

/// #670's warning on a sustainer that still has one fin set behind another gives the low end of the
/// margin that is below zero, the one at the flight's own Mach number too.
#[test]
fn an_unstable_sustainers_warning_gives_the_low_end_first() {
    let mut summary = with_powered_leasts((-1.5, 0.21), (-2.5, -0.3));
    summary.min_sustainer_static_margin_cal = summary.min_powered_static_margin_cal;
    summary.min_sustainer_flight_margin_cal = summary.min_powered_flight_margin_cal;
    let warned = crate::issues::sustainer_issue_warnings(&summary);
    let message = warned[0].message();
    assert!(
        message.contains(
            "the sustainer's margin at the flight's own Mach number falls to -2.50 calibers at its \
             low end, at 0.25 s, and to -0.30 at most, at 0.75 s, after the stages part"
        ),
        "{message}"
    );
    let detail = serde_json::to_string(&warned[0].detail).unwrap();
    let low_at = detail.find("\"low_end\"").unwrap();
    assert!(low_at < detail.find("\"margin_cal\"").unwrap(), "{detail}");
    summary
        .min_sustainer_static_margin_cal
        .as_mut()
        .unwrap()
        .value = -0.1;
    let message = crate::issues::sustainer_issue_warnings(&summary)[0].message();
    assert!(
        message.contains(
            "the sustainer's static margin falls to -1.50 calibers at its low end, at 0.25 s, and to \
             -0.10 at most, at 0.75 s"
        ),
        "{message}"
    );
}

/// A summary saved before the margins at the flight's own Mach number had a low end still reads.
#[test]
fn a_saved_flight_margin_without_a_low_end_reads() {
    let summary = with_powered_leasts((-1.5, 0.21), (-2.5, -0.3));
    let mut saved = serde_json::to_value(&summary).unwrap();
    for key in [
        "min_powered_flight_margin_cal",
        "min_sustainer_flight_margin_cal",
    ] {
        saved[key].as_object_mut().unwrap().remove("low_end");
    }
    let read: crate::FlightSummary = serde_json::from_value(saved).unwrap();
    let margin = read.min_powered_flight_margin_cal.unwrap();
    assert_eq!((margin.low_end, margin.value), (None, -0.3));
    assert!(read.min_sustainer_flight_margin_cal.is_some());
}

/// The flight itself flies the sum: nothing about it moves with the low end.
#[test]
fn a_rear_set_flies_at_its_whole_force() {
    let mut rocket = design("synthetic-two-stage-75mm-54mm");
    let model = AeroModel::new(&rocket.layout().unwrap()).unwrap();
    let [rear] = model.rear_fin_sets() else {
        panic!("{:?}", model.rear_fin_sets())
    };
    assert_eq!(
        (rear.id.as_str(), rear.behind.as_str()),
        ("booster-fins", "sustainer-fins")
    );
    let flow = Flow::axial(0.5);
    let whole = model.components(&flow).unwrap()[rear.component].normal_force;
    // The booster's fins on the same body with the sustainer's taken off.
    let airframe = &mut rocket.stages[0].components[1];
    airframe
        .children
        .retain(|child| !matches!(child.part, Part::FinSet(_)));
    let alone = AeroModel::new(&rocket.layout().unwrap()).unwrap();
    assert!(alone.rear_fin_sets().is_empty());
    let parts = alone.components(&flow).unwrap();
    assert_eq!(parts.last().unwrap().normal_force, whole);
}

/// The model's own normal force as a table from Mach 0 to 1.8 at angles from 0° to 15°, with each
/// rear set at its least share when `cut`. A table gives the static force; the damping stays each
/// part's own, the booster's fins whole, in both.
fn as_table(aero: &AeroModel, cut: bool) -> NormalForceTable {
    let machs: Vec<f64> = (0..=180).map(|i| 0.01 * f64::from(i)).collect();
    let share = |index: usize| {
        let rear = aero
            .rear_fin_sets()
            .iter()
            .find(|set| set.component == index);
        rear.filter(|_| cut).map_or(1.0, |set| set.least_share)
    };
    let columns = [0.0, 1.0, 2.0, 4.0, 6.0, 8.0, 10.0, 12.0, 15.0].map(|alpha_deg: f64| {
        let alpha = alpha_deg.to_radians();
        let (mut slopes, mut cps) = (Vec::new(), Vec::new());
        for &mach in &machs {
            let (mut force, mut moment_m) = (0.0, 0.0);
            let parts = aero.components(&Flow::new(mach, alpha, 0.0)).unwrap();
            for (index, part) in parts.iter().enumerate() {
                let normal = &part.normal_force;
                let (own, own_moment_m) = if alpha == 0.0 {
                    (normal.slope_per_rad, normal.moment_slope_m)
                } else {
                    (normal.coefficient / alpha, normal.moment_m / alpha)
                };
                force += share(index) * own;
                moment_m += share(index) * own_moment_m;
            }
            slopes.push(force);
            cps.push(moment_m / force);
        }
        let table = |ys| {
            Table1D::new(
                machs.clone(),
                ys,
                Interpolation::Linear,
                Extrapolation::Clamp,
            )
            .unwrap()
        };
        NormalForceColumn::new(alpha, table(slopes), table(cps))
    });
    NormalForceTable::new(columns.to_vec()).unwrap()
}

/// How far the low end would move a flight, the figures ADR-498 gives: the synthetic two-stage
/// rocket, flown whole from a 6 m rail in a 5 m/s wind, on tables of its own normal force and of
/// the same with the booster's fins at their least share. A flight stays on the sum. On the low end
/// it would turn over under power: past 15° its table holds the last column, so the heights it then
/// reaches size the difference and predict nothing.
#[test]
fn the_low_end_would_move_a_two_stage_flight_this_far() {
    let fly = |table: Option<bool>| {
        let mut sim = Simulation::new(
            &design("synthetic-two-stage-75mm-54mm"),
            "j760-i175",
            windy_environment(ConstantWind::new(5.0, 1.5 * PI).unwrap()),
            Rail::vertical(6.0),
            FlightSettings::default(),
        )
        .unwrap();
        if let Some(cut) = table {
            let table = as_table(sim.aero(), cut);
            sim = sim.with_normal_force_table(table).unwrap();
        }
        let mut metrics = FlightMetrics::new();
        let result = sim.run(&mut metrics).unwrap();
        let summary = metrics.summary(&result, sim.environment()).unwrap();
        let burnout = result.event(EventKind::Burnout).unwrap().sample;
        let apogee = result.event(EventKind::Apogee).unwrap().sample;
        let axis = burnout.state.unit_attitude().mul_vec3(DVec3::Z);
        [
            axis.z.acos().to_degrees(),
            burnout.cg_enu_m.z,
            apogee.cg_enu_m.z,
            apogee.cg_enu_m.x,
            summary.min_static_margin_cal.unwrap().value,
        ]
    };
    let (own, sum, low) = (fly(None), fly(Some(false)), fly(Some(true)));
    // The table of the whole force flies the model's own flight, so what the low one moves is the
    // shares' doing.
    for (a, b) in own.iter().zip(&sum) {
        assert!((a - b).abs() < 0.2, "{own:?} {sum:?}");
    }
    let [tilt_deg, _, apogee_m, _, margin_cal] = sum;
    assert!((tilt_deg - 2.4).abs() < 0.05, "{sum:?}");
    assert!((apogee_m - 2455.0).abs() < 1.0, "{sum:?}");
    assert!((margin_cal - 0.97).abs() < 0.005, "{sum:?}");
    // Below zero from the rail, it is past the horizontal by burnout.
    let [tilt_deg, _, apogee_m, _, margin_cal] = low;
    assert!((tilt_deg - 135.0).abs() < 2.0, "{low:?}");
    assert!((apogee_m - 84.0).abs() < 5.0, "{low:?}");
    assert!((margin_cal + 1.71).abs() < 0.005, "{low:?}");
}
