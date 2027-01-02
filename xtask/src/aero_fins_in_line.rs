//! The low end of a margin with one fin set behind another, against the two tunnel tests that
//! measured such models (issue #730, ADR-498), written by `cargo xtask aero` to
//! `validation/fixtures/aero/fins-in-line.json`.
//!
//! - **Grigsby** (NACA RM L51J15, 1952, Mach 1.62): 28 models of a front and a rear set of four
//!   fins on one body, in line and turned 45°, each at two rolls. Table III's slopes are in
//!   `validation/fixtures/aero/grigsby-rm-l51j15.json`. The report measured the pitching moment, so
//!   each margin about its moment center is a measurement.
//! - **Hagerty** (1975, about Mach 0.03): a two-stage model rocket whose lift was measured with the
//!   booster's fins and without. It measured no moment, so each margin puts the measured lifts at
//!   HPR Sim's own centers of pressure. The slopes and stations are those of the project's notes,
//!   `docs/research/hagerty-tunnel-lift.md` (section 3) and `hagerty-full-paper.md` (section 2).
//!
//! Each row holds HPR Sim's margin and its low end against the measured margin, and the same two
//! worked out from the tunnel's own parts, which leave HPR Sim's body and fins out of the
//! comparison. A measured margin below the low end is a miss, listed with its size.

use std::f64::consts::PI;
use std::path::Path;

use hpr_aero::{AeroModel, Flow};
use hpr_design::{
    BodyTube, Component, FinCrossSection, FinPlanform, FinSet, Material, NoseCone, NoseShape,
    Overrides, Part, Position, ReferenceDiameter, Rocket, Stage, Transition, Wall,
};
use hpr_sim::metrics::{Margin, margin};
use serde_json::{Value, json};

use crate::aero_finner::{number, read};

pub const FIXTURE: &str = "validation/fixtures/aero/fins-in-line.json";
pub const REFERENCE: &str = "validation/fixtures/aero/grigsby-rm-l51j15.json";
/// An inch, m.
const IN: f64 = 0.0254;

/// Hagerty's fitted normal-force slopes, per radian on 15.5 cm²: the model with a finless booster
/// (configuration 1a) and with the booster's fins (configuration 1). One pair for each fit and each
/// version of the graphs (`docs/research/hagerty-tunnel-lift.md`, section 3's table).
const HAGERTY_SLOPES: [(f64, f64); 6] = [
    (13.6, 17.5),
    (14.6, 17.1),
    (13.0, 15.4),
    (14.0, 14.8),
    (16.3, 18.7),
    (16.0, 19.2),
];
/// Hagerty's speed in the angle sweeps, inferred: about 9 m/s.
const HAGERTY_MACH: f64 = 0.03;

/// A set of four fins, its dimensions in inches.
struct Fins {
    root_chord_in: f64,
    tip_chord_in: f64,
    tip_sweep_in: f64,
    /// From the body's side to the tip.
    span_in: f64,
    thickness_in: f64,
    leading_edge_in: f64,
    turned_deg: f64,
}

/// One of a report's fin sets on a body `diameter_in` across, turned `turned_deg`.
fn fins(set: &Value, diameter_in: f64, turned_deg: f64) -> Result<Fins, String> {
    let get = |key: &str| number(&set[key], key);
    let root_chord_in = get("root_chord_in")?;
    Ok(Fins {
        root_chord_in,
        tip_chord_in: get("tip_chord_in")?,
        tip_sweep_in: get("tip_sweep_in")?,
        span_in: 0.5 * (get("total_span_in")? - diameter_in),
        thickness_in: get("thickness_over_root_chord")? * root_chord_in,
        leading_edge_in: get("leading_edge_in")?,
        turned_deg,
    })
}

fn component(
    id: &str,
    part: Part,
    position: Option<Position>,
    children: Vec<Component>,
) -> Component {
    Component {
        id: id.to_owned(),
        name: String::new(),
        part,
        position,
        auto: Vec::new(),
        motor_mount: None,
        finish: None,
        overrides: Overrides::default(),
        overrides_include_children: false,
        drag_override: None,
        children,
    }
}

/// The material no margin here depends on: the centers of mass are given.
fn material() -> Material {
    Material::bulk("tunnel model", 2700.0)
}

fn nose(shape: NoseShape, length_in: f64, diameter_in: f64) -> Component {
    let part = Part::NoseCone(NoseCone {
        shape,
        length_m: length_in * IN,
        base_radius_m: 0.5 * diameter_in * IN,
        wall: Wall::Filled {},
        shoulder: None,
        material: material(),
    });
    component("nose", part, None, Vec::new())
}

fn tube(id: &str, length_in: f64, diameter_in: f64, children: Vec<Component>) -> Component {
    let outer_radius_m = 0.5 * diameter_in * IN;
    let part = Part::BodyTube(BodyTube {
        length_m: length_in * IN,
        outer_radius_m,
        thickness_m: 0.1 * outer_radius_m,
        material: material(),
    });
    component(id, part, None, children)
}

fn fin_set(id: &str, fins: &Fins) -> Component {
    let part = Part::FinSet(FinSet {
        count: 4,
        planform: FinPlanform::Trapezoidal {
            root_chord_m: fins.root_chord_in * IN,
            tip_chord_m: fins.tip_chord_in * IN,
            span_m: fins.span_in * IN,
            sweep_m: fins.tip_sweep_in * IN,
        },
        thickness_m: fins.thickness_in * IN,
        cross_section: FinCrossSection::Square,
        tab: None,
        fillet: None,
        cant_rad: 0.0,
        base_angle_rad: fins.turned_deg.to_radians(),
        material: material(),
    });
    let position = Position::Absolute {
        station_m: fins.leading_edge_in * IN,
    };
    component(id, part, Some(position), Vec::new())
}

fn stage(id: &str, components: Vec<Component>) -> Stage {
    Stage {
        id: id.to_owned(),
        name: String::new(),
        components,
        overrides: Overrides::default(),
        override_rule: Default::default(),
        added_mass: None,
        drag_override: None,
        parallel: None,
    }
}

fn aero(stages: Vec<Stage>) -> Result<AeroModel, String> {
    let rocket = Rocket {
        name: String::new(),
        stages,
        reference_diameter: ReferenceDiameter::Maximum {},
        configurations: Vec::new(),
    };
    let layout = rocket.layout().map_err(|e| e.to_string())?;
    AeroModel::new(&layout).map_err(|e| e.to_string())
}

/// Grigsby's body with a front and a rear set.
fn grigsby_model(body: &Value, front: &Fins, rear: &Fins) -> Result<AeroModel, String> {
    let get = |key: &str| number(&body[key], key);
    let (length_in, diameter_in) = (get("length_in")?, get("diameter_in")?);
    let nose_in = get("nose_length_in")?;
    aero(vec![stage(
        "model",
        vec![
            nose(
                NoseShape::ParabolicSeries { parameter: 1.0 },
                nose_in,
                diameter_in,
            ),
            tube(
                "body",
                length_in - nose_in,
                diameter_in,
                vec![fin_set("front", front), fin_set("rear", rear)],
            ),
        ],
    )])
}

/// Hagerty's two-stage model, 28 in long: the camera nose, 1.75 in across, whose slope of 2 acts
/// 2 in from the tip; its shoulder down to the 1.625 in body 7 in from the tip; the upper stage to
/// 23 in and the booster behind it. The fins are the report's plans, symmetric trapezoids; the
/// stations come from the kit's tube lengths. A tangent ogive 4.29 in long puts its center of
/// pressure 2.0 in back.
fn hagerty_model() -> Result<AeroModel, String> {
    let upper = Fins {
        root_chord_in: 3.0,
        tip_chord_in: 2.0,
        tip_sweep_in: 0.5,
        span_in: 2.25,
        thickness_in: 0.09,
        leading_edge_in: 20.0,
        turned_deg: 0.0,
    };
    let booster = Fins {
        root_chord_in: 3.5,
        tip_chord_in: 2.5,
        tip_sweep_in: 0.5,
        span_in: 2.75,
        thickness_in: 0.09,
        leading_edge_in: 24.5,
        turned_deg: 0.0,
    };
    let (camera_in, body_in) = (1.75, 1.625);
    let shoulder = Part::Transition(Transition {
        shape: NoseShape::Conical {},
        clipped: false,
        length_m: 0.2 * IN,
        fore_radius_m: 0.5 * camera_in * IN,
        aft_radius_m: 0.5 * body_in * IN,
        wall: Wall::Filled {},
        fore_shoulder: None,
        aft_shoulder: None,
        material: material(),
    });
    let nose_in = 4.29;
    aero(vec![
        stage(
            "upper",
            vec![
                nose(NoseShape::TANGENT_OGIVE, nose_in, camera_in),
                tube("camera", 6.9 - nose_in, camera_in, Vec::new()),
                component("shoulder", shoulder, None, Vec::new()),
                tube(
                    "upper-tube",
                    23.0 - 7.1,
                    body_in,
                    vec![fin_set("upper-fins", &upper)],
                ),
            ],
        ),
        stage(
            "booster",
            vec![tube(
                "booster-tube",
                5.0,
                body_in,
                vec![fin_set("booster-fins", &booster)],
            )],
        ),
    ])
}

/// A normal-force slope, per radian, and its moment slope about the moment center, per radian on
/// the reference length, nose-up positive.
#[derive(Clone, Copy)]
struct Slopes {
    /// The lift slope as the table prints it, per degree.
    lift_per_deg: f64,
    force: f64,
    moment: f64,
}

impl Slopes {
    /// Table III's row `row` at its roll `at`. Near zero lift `C_N = C_L + C_D α`, so the least
    /// drag adds to the lift slope.
    fn read(row: &Value, at: usize) -> Result<Self, String> {
        let get = |key: &str| {
            let value = &row[key];
            number(if value.is_array() { &value[at] } else { value }, key)
        };
        let lift_per_deg = get("lift_slope_per_deg")?;
        Ok(Self {
            lift_per_deg,
            force: lift_per_deg * 180.0 / PI + get("least_drag")?,
            moment: get("moment_slope_per_deg")? * 180.0 / PI,
        })
    }

    /// The margin about the moment center, calibers.
    fn margin_cal(self) -> f64 {
        -self.moment / self.force
    }
}

/// The margin the tunnel's own parts give, calibers: the front set's body with `share` of what the
/// rear set added to the body alone.
fn parts_margin_cal(alone: Slopes, with_front: Slopes, with_rear: Slopes, share: f64) -> f64 {
    let force = with_front.force + share * (with_rear.force - alone.force);
    let moment = with_front.moment + share * (with_rear.moment - alone.moment);
    -moment / force
}

/// HPR Sim's margin with its low end and the one rear set's share, for `model` about `cg_m`.
fn hpr(model: &AeroModel, mach: f64, cg_m: f64) -> Result<(Margin, f64, f64, f64), String> {
    let margin = margin(model, &Flow::axial(mach), cg_m).map_err(|e| e.to_string())?;
    let [rear] = model.rear_fin_sets() else {
        return Err("the model must have one fin set behind another".to_owned());
    };
    let whole = margin.margin_cal.ok_or("no margin")?;
    let low = margin
        .low_end
        .and_then(|low| low.margin_cal)
        .ok_or("no low end")?;
    Ok((margin, whole, low, rear.least_share))
}

/// Grigsby's rows, and each measured margin under a low end.
fn grigsby(reference: &Value) -> Result<(Vec<Value>, Vec<Value>), String> {
    let mach = number(&reference["mach"], "mach")?;
    let cg_m = number(&reference["reference"]["moment_center_in"], "moment center")? * IN;
    let body = &reference["body"];
    let diameter_in = number(&body["diameter_in"], "diameter_in")?;
    let rolls = reference["rolls_deg"].as_array().ok_or("no rolls")?;
    let (mut rows, mut misses) = (Vec::new(), Vec::new());
    for model in reference["models"].as_array().ok_or("no models")? {
        let name = |key: &str| model[key].as_str().ok_or(format!("a model has no {key}"));
        let (front, rear) = (name("front")?, name("rear")?);
        let turned_deg = number(&model["turned_deg"], "turned_deg")?;
        let (front_set, rear_set) = (
            &reference["front_sets"][front],
            &reference["rear_sets"][rear],
        );
        let built = grigsby_model(
            body,
            &fins(front_set, diameter_in, 0.0)?,
            &fins(rear_set, diameter_in, turned_deg)?,
        )?;
        let (margin, whole, low, share) = hpr(&built, mach, cg_m)?;
        let id = format!("{front}-{rear}-{turned_deg}");
        let (whole, low) = (calibers(&id, whole)?, calibers(&id, low)?);
        let mut measured = Vec::new();
        for (at, roll) in rolls.iter().enumerate() {
            let alone = Slopes::read(&body["alone"], at)?;
            let with_front = Slopes::read(&front_set["on_body"], at)?;
            let with_rear = Slopes::read(&rear_set["on_body"], at)?;
            let both = Slopes::read(model, at)?;
            let margin_cal = calibers(&id, both.margin_cal())?;
            let parts = |share| {
                let margin_cal = parts_margin_cal(alone, with_front, with_rear, share);
                calibers(&id, margin_cal)
            };
            let (parts_low, parts_sum) = (parts(share)?, parts(1.0)?);
            let measured_share = (both.lift_per_deg - with_front.lift_per_deg)
                / (with_rear.lift_per_deg - alone.lift_per_deg);
            for (basis, end) in [("hpr", low), ("tunnel_parts", parts_low)] {
                if margin_cal < end {
                    misses.push(json!({
                        "id": id,
                        "roll_deg": roll,
                        "basis": basis,
                        "measured_margin_cal": margin_cal,
                        "low_end_cal": end,
                        "below_by_cal": end - margin_cal,
                    }));
                }
            }
            measured.push(json!({
                "roll_deg": roll,
                "measured_share": measured_share,
                "measured_normal_force_slope_per_rad": both.force,
                "measured_margin_cal": margin_cal,
                "low_end_less_measured_cal": low - margin_cal,
                "margin_less_measured_cal": whole - margin_cal,
                "tunnel_parts_low_end_cal": parts_low,
                "tunnel_parts_sum_cal": parts_sum,
            }));
        }
        rows.push(json!({
            "id": id,
            "least_share": share,
            "low_end_cal": low,
            "margin_cal": whole,
            "low_end_normal_force_slope_per_rad":
                margin.low_end.map(|low| low.normal_force_slope_per_rad),
            "normal_force_slope_per_rad": margin.normal_force_slope_per_rad,
            "measured": measured,
        }));
    }
    Ok((rows, misses))
}

/// A margin of the fixture, `model`'s, rounded to six decimals of a caliber where each platform
/// rounds it alike ([`crate::aero_blunt::sweep_number`]). A margin is a small difference of two
/// stations several calibers down the body, so it holds fewer digits than they do. One low end
/// read 0.05833145081438744 on the Mac and 0.05833145081456228 on Windows for ARM: 1.7e-13 apart,
/// where the fixture check allows 1e-13. The guide quotes two decimals. Every difference in the
/// fixture is taken from the rounded margins.
fn calibers(model: &str, margin_cal: f64) -> Result<f64, String> {
    crate::aero_blunt::sweep_number(&format!("{model}, a margin in calibers"), margin_cal)
}

/// Hagerty's model: HPR Sim's centers of pressure with the booster's fins whole and at their least
/// share, against the one each pair of measured slopes gives.
fn hagerty() -> Result<Value, String> {
    let model = hagerty_model()?;
    let d = model.reference_diameter_m();
    // A margin's low end does not depend on the center of mass: any station will do.
    let (margin, whole, low, share) = hpr(&model, HAGERTY_MACH, 0.5)?;
    let components = model
        .components(&Flow::axial(HAGERTY_MACH))
        .map_err(|e| e.to_string())?;
    let rear = model.rear_fin_sets()[0].component;
    let (mut force, mut moment_m) = (0.0, 0.0);
    let mut booster = (0.0, 0.0);
    for (index, part) in components.iter().enumerate() {
        let normal = &part.normal_force;
        if index == rear {
            booster = (normal.slope_per_rad, normal.moment_slope_m);
        } else {
            force += normal.slope_per_rad;
            moment_m += normal.moment_slope_m;
        }
    }
    let (front_m, booster_m) = (moment_m / force, booster.1 / booster.0);
    let cp_m = margin.cp_station_m.ok_or("no center of pressure")?;
    let apart = calibers("Hagerty's low end", whole - low)?;
    let (mut rows, mut misses) = (Vec::new(), Vec::new());
    for (without, with) in HAGERTY_SLOPES {
        let added = with - without;
        let measured_m = (without * front_m + added * booster_m) / with;
        // Calibers aft of the measured center of pressure: how far each margin reads high.
        let reads_high = calibers("Hagerty's margin", (cp_m - measured_m) / d)?;
        let low_reads_high = reads_high - apart;
        if low_reads_high > 0.0 {
            misses
                .push(json!({ "with_booster_fins_per_rad": with, "below_by_cal": low_reads_high }));
        }
        rows.push(json!({
            "without_booster_fins_per_rad": without,
            "with_booster_fins_per_rad": with,
            "measured_share": added / booster.0,
            "cp_from_measured_lift_in": measured_m / IN,
            "margin_less_measured_cal": reads_high,
            "low_end_less_measured_cal": low_reads_high,
        }));
    }
    Ok(json!({
        "source": "J. J. Hagerty's 1975 wind-tunnel report on a two-stage Estes Omega, by the project's readings: docs/research/hagerty-tunnel-lift.md (section 3's slopes) and docs/research/hagerty-full-paper.md (section 2's stations). The report has no license, so its graphs' points are not committed.",
        "note": "The report measured lift and drag, no moment. cp_from_measured_lift_in puts the slope measured without the booster's fins at HPR Sim's center of pressure for the parts ahead of them, and what the booster's fins added at HPR Sim's for them. Calibers of 1.75 in.",
        "mach": HAGERTY_MACH,
        "least_share": share,
        "normal_force_slope_per_rad": margin.normal_force_slope_per_rad,
        "low_end_normal_force_slope_per_rad":
            margin.low_end.map(|low| low.normal_force_slope_per_rad),
        "booster_fins_slope_per_rad": booster.0,
        "cp_in": cp_m / IN,
        "margin_less_low_end_cal": apart,
        "rows": rows,
        "misses": misses,
    }))
}

/// The fixture, from the committed reference and HPR Sim's model.
pub fn generate(root: &Path) -> Result<Value, String> {
    let reference = read(root, REFERENCE)?;
    let (rows, misses) = grigsby(&reference)?;
    let hagerty = hagerty()?;
    println!(
        "fins in line: {} of Grigsby's {} measured margins below a low end, {} of Hagerty's {}",
        misses.iter().filter(|miss| miss["basis"] == "hpr").count(),
        2 * rows.len(),
        hagerty["misses"].as_array().map_or(0, Vec::len),
        HAGERTY_SLOPES.len(),
    );
    Ok(json!({
        "generator": "cargo xtask aero",
        "reference": REFERENCE,
        "note": "HPR Sim's margin with one fin set behind another, and its low end (issue #730, \
                 ADR-498), against two tunnel tests. margin_cal counts each set as if alone; \
                 low_end_cal sets the rear one at least_share of its lift. Each is calibers about \
                 the report's moment center. *_less_measured_cal is HPR Sim's less the measured: \
                 above zero reads high. measured_share is what the rear set added to the front \
                 set and body over what it adds to the body alone, on lift. \
                 tunnel_parts_* are the same two margins from the tunnel's own body, front and \
                 rear slopes, so they test the share without HPR Sim's body and fins. misses lists \
                 each measured margin below a low end, on both bases.",
        "grigsby": { "rows": rows, "misses": misses },
        "hagerty": hagerty,
    }))
}

#[cfg(test)]
mod tests;
