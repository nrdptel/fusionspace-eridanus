//! Cone-cylinders with a tip of 10° to 40° in the wind tunnel, against HPR Sim's body as a flight
//! reads it (M1.14d, issue #121). Written by `cargo xtask aero` to
//! `validation/fixtures/aero/cone-cylinders.json`.
//!
//! - **NASA CR-413** (Hamner and Leff, *Linear Aerodynamic Loads on Cone-Cylinders at Mach Numbers
//!   from 0.7 to 2.0*, 1966): force tests of cones of 10°, 20°, 33° and 40° on cylinders of 2.5 and
//!   5 calibers in MSFC's 14-inch tunnel at Mach 1.46 and 1.96, straight lines over about ±4°. The
//!   slopes and the moments about the shoulder are read off Figs. 7(h), 7(i), 8(h) and 8(i)
//!   (printed pp. 62, 63, 71, 72), to about ±0.03 per radian and ±0.03 calibers; the report states
//!   no test accuracy.
//! - **ARC CP 507** (Huntley, RAE, 1959): cones of 10° and 20° on a cylinder of 5.1 calibers at Mach
//!   1.42 and 2.00, tabulated (p. 6), from fits over about ±2°. Their tips are rounded to a fifth
//!   of the body's radius, and HPR Sim's are sharp. The report finds half the radius reads the same
//!   as a fifth; it ran no sharp tip.
//!
//! `docs/research/steep-tip-body-measured.md` has the reports, the readings and a second reading of
//! each. A **caliber** is the cylinder's diameter, and a center of pressure is that far behind the
//! shoulder, where the cone meets the cylinder.

use std::f64::consts::PI;
use std::path::Path;

use hpr_aero::{AeroModel, Flow};
use serde_json::{Value, json};

use crate::aero_body::flight_bodies;

pub const FIXTURE: &str = "validation/fixtures/aero/cone-cylinders.json";

/// Where the rocket's center of gravity is taken to be, calibers behind the shoulder, to say what
/// a body's slope and center of pressure are worth together: its moment there is what the fins
/// have to outweigh. A body whose moment reads low flatters the margin.
const CG_CALIBERS: f64 = 8.0;

const CYLINDER_RADIUS_M: f64 = 0.05;

struct Body {
    source: &'static str,
    half_angle_deg: f64,
    cylinder_calibers: f64,
    mach: f64,
    slope_per_rad: f64,
    cp_calibers: f64,
    /// The largest angle of attack the slopes were fitted over, degrees.
    fitted_to_deg: f64,
}

const fn cr_413(
    half_angle_deg: f64,
    cylinder_calibers: f64,
    mach: f64,
    slope: f64,
    cp: f64,
) -> Body {
    Body {
        source: "NASA CR-413",
        half_angle_deg,
        cylinder_calibers,
        mach,
        slope_per_rad: slope,
        cp_calibers: cp,
        fitted_to_deg: 4.0,
    }
}

const fn cp_507(half_angle_deg: f64, mach: f64, slope: f64, cp: f64) -> Body {
    Body {
        source: "ARC CP 507",
        half_angle_deg,
        cylinder_calibers: 5.1,
        mach,
        slope_per_rad: slope,
        cp_calibers: cp,
        fitted_to_deg: 2.0,
    }
}

const BODIES: [Body; 20] = [
    cr_413(10.0, 2.5, 1.46, 2.647, -0.47),
    cr_413(10.0, 5.0, 1.46, 2.552, -0.56),
    cr_413(10.0, 2.5, 1.96, 2.984, -0.24),
    cr_413(10.0, 5.0, 1.96, 2.902, -0.35),
    cp_507(10.0, 1.42, 2.378, -0.77),
    cp_507(10.0, 2.00, 2.624, -0.55),
    cr_413(20.0, 2.5, 1.46, 2.896, 0.12),
    cr_413(20.0, 5.0, 1.46, 2.726, -0.02),
    cr_413(20.0, 2.5, 1.96, 3.304, 0.28),
    cr_413(20.0, 5.0, 1.96, 3.177, 0.12),
    cp_507(20.0, 1.42, 2.527, -0.22),
    cp_507(20.0, 2.00, 2.968, 0.07),
    cr_413(33.0, 2.5, 1.46, 2.781, 0.48),
    cr_413(33.0, 5.0, 1.46, 2.403, 0.08),
    cr_413(33.0, 2.5, 1.96, 3.016, 0.54),
    cr_413(33.0, 5.0, 1.96, 2.877, 0.40),
    cr_413(40.0, 2.5, 1.46, 2.751, 0.58),
    cr_413(40.0, 5.0, 1.46, 2.255, -0.01),
    cr_413(40.0, 2.5, 1.96, 2.624, 0.72),
    cr_413(40.0, 5.0, 1.96, 2.461, 0.57),
];

fn design(body: &Body) -> Result<AeroModel, String> {
    let r = CYLINDER_RADIUS_M;
    let part = |id: &str, part: Value| json!({"id": id, "name": "", "part": part, "finish": {"kind": "polished"}});
    let material =
        json!({"name": "Steel (plain carbon)", "density": {"kind": "bulk", "kg_m3": 7850.0}});
    let rocket = json!({
        "name": "cone-cylinder",
        "stages": [{"id": "s", "name": "", "components": [
            part("nose", json!({"nose_cone": {
                "shape": {"kind": "conical"}, "length_m": r / body.half_angle_deg.to_radians().tan(),
                "base_radius_m": r, "wall": {"kind": "filled"}, "shoulder": null, "material": material,
            }})),
            part("tube", json!({"body_tube": {
                "length_m": 2.0 * r * body.cylinder_calibers, "outer_radius_m": r, "thickness_m": r,
                "material": material,
            }})),
        ]}],
        "reference_diameter": {"kind": "maximum"},
        "configurations": [],
    });
    let rocket: hpr_design::Rocket = serde_json::from_value(rocket).map_err(|e| e.to_string())?;
    let layout = rocket.layout().map_err(|e| e.to_string())?;
    AeroModel::new(&layout).map_err(|e| e.to_string())
}

/// A reading beside the measured one: its slope, its center of pressure, and its moment about
/// [`CG_CALIBERS`].
fn compared(body: &Body, slope: f64, cp: f64) -> Value {
    let moment = |slope: f64, cp: f64| slope * (CG_CALIBERS - cp);
    json!({
        "c_n_alpha": slope,
        "cp_calibers": cp,
        "c_n_alpha_error": slope / body.slope_per_rad - 1.0,
        "cp_error_calibers": cp - body.cp_calibers,
        "body_moment_error": moment(slope, cp) / moment(body.slope_per_rad, body.cp_calibers) - 1.0,
    })
}

pub fn generate(_root: &Path) -> Result<Value, String> {
    let area = PI * CYLINDER_RADIUS_M * CYLINDER_RADIUS_M;
    let mut rows = Vec::new();
    for body in &BODIES {
        let model = design(body)?;
        let shoulder = 0.5 / body.half_angle_deg.to_radians().tan();
        let behind = |station_m: f64| station_m / (2.0 * CYLINDER_RADIUS_M) - shoulder;
        let (_, slope, cp) = flight_bodies(&model, body.mach, area)?;
        let cp = behind(cp.ok_or("a cone-cylinder with no lift")?);
        // As the measured slopes were taken: least squares through the origin over the angles.
        let mut sums = (0.0, 0.0, 0.0);
        for step in 1..=8 {
            let alpha = (body.fitted_to_deg * f64::from(step) / 8.0).to_radians();
            let force = model
                .normal_force(&Flow::new(body.mach, alpha, 0.0))
                .map_err(|e| e.to_string())?;
            sums.0 += alpha * alpha;
            sums.1 += alpha * force.coefficient;
            sums.2 += alpha * force.moment_m;
        }
        let (fitted_slope, fitted_cp) = (sums.1 / sums.0, behind(sums.2 / sums.1));
        // Slender-body theory as the old rule flew it has the same body lift, which the fit adds.
        let lift = fitted_slope - slope;
        let lift_moment = fitted_slope * fitted_cp - slope * cp;
        let slender_cp = -shoulder / 3.0;
        let limit = hpr_aero::shock_expansion::steepest_tip_rad(body.mach)
            .ok_or("no limit on the tip's angle")?
            .to_degrees();
        rows.push(json!({
            "source": body.source,
            "half_angle_deg": body.half_angle_deg,
            "cylinder_calibers": body.cylinder_calibers,
            "mach": body.mach,
            "tip_read_at_deg": body.half_angle_deg.min(limit),
            "measured": {
                "c_n_alpha": body.slope_per_rad,
                "cp_calibers": body.cp_calibers,
                "fitted_to_deg": body.fitted_to_deg,
            },
            "hpr": compared(body, slope, cp),
            "hpr_fitted": compared(body, fitted_slope, fitted_cp),
            "slender_body": compared(body, 2.0, slender_cp),
            "slender_body_fitted":
                compared(body, 2.0 + lift, (2.0 * slender_cp + lift_moment) / (2.0 + lift)),
        }));
    }
    Ok(json!({
        "generator": "cargo xtask aero (xtask/src/aero_cone_cylinders.rs)",
        "note": "Cone-cylinders measured in NASA CR-413 (Figs. 7(h), 7(i), 8(h), 8(i), read off the \
                 charts to about 0.03 per radian and 0.03 calibers; the report states no test \
                 accuracy) and ARC CP 507 (p. 6, tabulated; tips rounded to a fifth of the body's \
                 radius), against HPR Sim's body as a flight reads it, per radian on the \
                 cylinder's cross-section. cp_calibers is behind the shoulder. hpr is the slope \
                 where the angle of attack vanishes, the shock-expansion method's own (blended \
                 with slender-body theory below Mach 1.5); hpr_fitted is a straight line through \
                 HPR Sim's force over fitted_to_deg, as the measured slope is one, so it holds \
                 body lift too, and is the like-for-like reading. slender_body is what a tip \
                 past 30 degrees read before, and slender_body_fitted the same with HPR Sim's \
                 body lift added. \
                 body_moment_error is the error in the body's moment about a point 8 calibers \
                 behind the shoulder, minus being the side that flatters a rocket's stability. \
                 tip_read_at_deg is the angle the tip is read at: its own, or 2 degrees short of \
                 the one whose surface flow is sonic.",
        "rows": rows,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn committed_fixture_is_current() {
        let root = crate::designs::root().unwrap();
        let text = std::fs::read_to_string(root.join(FIXTURE)).unwrap();
        let committed: Value = serde_json::from_str(&text).unwrap();
        let fresh = generate(&root).unwrap();
        assert!(
            crate::designs::same(&committed, &fresh),
            "{FIXTURE} differs from `cargo xtask aero`: {}",
            crate::designs::difference(&committed, &fresh).unwrap_or_default()
        );
    }

    /// Which way the body errs, as `docs/physics/aero.md` states it, at no angle of attack and like
    /// for like: fitted over the tunnel's angles, body lift included. The moment the fins have to
    /// outweigh reads closer to the tunnel's than slender-body theory's does on all twenty runs at
    /// no angle, and on sixteen like for like. Slender-body theory reads low on every run either
    /// way, the side that flatters.
    #[test]
    fn the_body_errs_as_the_docs_say() {
        let fresh = generate(&crate::designs::root().unwrap()).unwrap();
        let rows = fresh["rows"].as_array().unwrap();
        let ends = |of: &str, what: &str, steep: bool| {
            let values = rows
                .iter()
                .filter(|row| (row["half_angle_deg"].as_f64().unwrap() > 30.0) == steep)
                .map(|row| row[of][what].as_f64().unwrap());
            values.fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), value| {
                (low.min(value), high.max(value))
            })
        };
        for (steep, of, what, want) in [
            (true, "hpr", "c_n_alpha_error", (-0.2458, 0.1182)),
            (true, "hpr", "cp_error_calibers", (-0.4625, 0.3499)),
            (true, "hpr", "body_moment_error", (-0.2168, 0.0694)),
            (true, "hpr_fitted", "c_n_alpha_error", (-0.1972, 0.2453)),
            (true, "hpr_fitted", "cp_error_calibers", (-0.4098, 0.5559)),
            (true, "hpr_fitted", "body_moment_error", (-0.1715, 0.1589)),
            (true, "slender_body", "c_n_alpha_error", (-0.3369, -0.1131)),
            (
                true,
                "slender_body",
                "body_moment_error",
                (-0.2661, -0.0922),
            ),
            (false, "hpr", "c_n_alpha_error", (-0.1157, 0.1771)),
            (false, "hpr", "cp_error_calibers", (-0.1254, 0.5629)),
            (false, "hpr", "body_moment_error", (-0.1016, 0.0996)),
            (
                false,
                "slender_body",
                "body_moment_error",
                (-0.3368, -0.1422),
            ),
        ] {
            let got = ends(of, what, steep);
            assert!(
                (got.0 - want.0).abs() < 5e-4 && (got.1 - want.1).abs() < 5e-4,
                "steep tips {steep}, {of}'s {what}: {got:?}, not {want:?}"
            );
        }
        // By the tube's length, as #2139's warning quotes them: aft on every long one.
        let long = |row: &Value| row["cylinder_calibers"].as_f64().unwrap() > 4.0;
        for (of, tube_is_long, runs, want) in [
            ("hpr", true, 12, (0.0451, 0.5629)),
            ("hpr", false, 8, (-0.4625, 0.0459)),
            ("hpr_fitted", true, 12, (0.2321, 0.6635)),
            ("hpr_fitted", false, 8, (-0.4098, 0.1122)),
        ] {
            let calibers: Vec<f64> = rows
                .iter()
                .filter(|row| long(row) == tube_is_long)
                .map(|row| row[of]["cp_error_calibers"].as_f64().unwrap())
                .collect();
            let low = calibers.iter().copied().fold(f64::INFINITY, f64::min);
            let high = calibers.iter().copied().fold(f64::NEG_INFINITY, f64::max);
            assert_eq!(calibers.len(), runs);
            assert!(
                (low - want.0).abs() < 5e-4 && (high - want.1).abs() < 5e-4,
                "{of}, long tubes {tube_is_long}: {low} to {high}, not {want:?}"
            );
        }
        // How many runs read the moment low, and how many closer than slender-body theory, behind
        // (long tubes, short ones).
        for (hpr, slender, low, closer) in [
            ("hpr", "slender_body", (4, 8), (12, 8)),
            ("hpr_fitted", "slender_body_fitted", (2, 6), (8, 8)),
        ] {
            let error = |row: &Value, of: &str| row[of]["body_moment_error"].as_f64().unwrap();
            let count = |keep: &dyn Fn(&Value) -> bool| {
                let kept = |is: bool| {
                    let runs = rows.iter().filter(|row| long(row) == is && keep(row));
                    runs.count()
                };
                (kept(true), kept(false))
            };
            assert_eq!(count(&|row| error(row, hpr) < 0.0), low, "{hpr} low");
            assert_eq!(
                count(&|row| error(row, hpr).abs() < error(row, slender).abs()),
                closer,
                "{hpr} closer"
            );
            assert_eq!(
                count(&|row| error(row, slender) < 0.0),
                (12, 8),
                "{slender}"
            );
        }
    }

    /// `docs/physics/aero.md`'s *A steep pointed tip* holds the steep tips' rows, cell by cell.
    #[test]
    fn the_page_quotes_the_fixture() {
        let root = crate::designs::root().unwrap();
        let page = std::fs::read_to_string(root.join("docs/physics/aero.md")).unwrap();
        let fresh = generate(&root).unwrap();
        let minus = |text: String| text.replace('-', "−");
        let mut held = 0;
        for row in fresh["rows"].as_array().unwrap() {
            let at = |pointer: &str| row.pointer(pointer).unwrap().as_f64().unwrap();
            if at("/half_angle_deg") < 30.0 {
                continue;
            }
            let percent = |pointer: &str| minus(format!("{:+.1}%", 100.0 * at(pointer)));
            let line = format!(
                "| {}° | {} | {} | {:.1}° | {:.2} | {:.2} | {} | {} | {} | {} |",
                at("/half_angle_deg"),
                at("/cylinder_calibers"),
                at("/mach"),
                at("/tip_read_at_deg"),
                at("/measured/c_n_alpha"),
                at("/hpr/c_n_alpha"),
                minus(format!("{:.2}", at("/measured/cp_calibers"))),
                minus(format!("{:.2}", at("/hpr/cp_calibers"))),
                percent("/hpr/body_moment_error"),
                percent("/slender_body/body_moment_error"),
            );
            assert!(page.contains(&line), "aero.md is missing {line}");
            held += 1;
        }
        assert_eq!(held, 8);
    }
}
