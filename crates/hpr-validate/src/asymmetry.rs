//! Rockets built a little off, flown in HPR Sim as RocketPy flew its own: the flights behind
//! `validation/reports/asymmetries.json` ([the physics gaps, first increment][m1-14f1]).
//!
//! `validation/fixtures/flight/rocketpy-asymmetries.json` holds thirteen designs built from
//! RocketPy's examples, each flown by RocketPy in still air with its tip-off phase, first as
//! drawn, then with one small error at a time ([`BuildError`]). [`fly`] flies one of them in HPR
//! Sim from that record: the public design built from the same example, on the record's rail, site,
//! parachutes and drag coefficient, turned on the rail so that the two codes' body axes point the
//! same way, with the same error given as [`hpr_sim::Asymmetries`] or as the design's own
//! off-axis center of gravity.
//!
//! What is compared is what an error moves: the flight with it less the flight without it, each
//! code's own. The two codes' flights as drawn differ by a little themselves, and that is
//! `validation/reports/tip-off-model.json`'s to hold.
//!
//! **The center of gravity.** RocketPy's 1 mm is the whole rocket's, loaded and spent, and HPR
//! Sim's input is a stage's, without its motor, so the same 1 mm there is less of the whole. To
//! fly RocketPy's case, the motor's tube is moved 1 mm too, which puts the motor's mass off by the
//! same, and its thrust is moved 1 mm back onto the axis. The stage states its inertia, so the
//! tube's move doesn't change it.
//!
//! [m1-14f1]: https://hpr.fusionspace.co/decisions-and-roadmap.html#m1-14f1

use std::path::Path;

use hpr_aero::{AeroModel, FinSetAero};
use hpr_core::DVec3;
use hpr_design::{Component, Part, Rocket};
use hpr_sim::{Asymmetries, FinMisalignment, Rail, ThrustMisalignment};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::run::ValidateError;
use crate::tip_off::{Landed, NormalForce, OwnForce, prepare};

/// One small error in how a rocket is built, as the record flies them. Each is toward the body's
/// `x_B` axis, or fin 0.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BuildError {
    /// The thrust's line moved 1 mm, still along the axis.
    ThrustOffset,
    /// The thrust turned 0.1° about the center of the nozzle exit.
    ThrustTilt,
    /// The whole rocket's center of gravity moved 1 mm, loaded and spent.
    CgOffset,
    /// Every fin off, fin `k` by 0.25° times `cos(θ_k − θ_0)`: a push to one side, and no spin.
    FinTrim,
    /// Fin 0 alone off, by 0.25°: a push to one side, and a spin.
    OneFin,
}

impl BuildError {
    /// All of them, in the report's order.
    pub const ALL: [Self; 5] = [
        Self::ThrustOffset,
        Self::ThrustTilt,
        Self::CgOffset,
        Self::FinTrim,
        Self::OneFin,
    ];

    /// Its key in the record.
    #[must_use]
    pub fn key(self) -> &'static str {
        match self {
            Self::ThrustOffset => "thrust_offset",
            Self::ThrustTilt => "thrust_tilt",
            Self::CgOffset => "cg_offset",
            Self::FinTrim => "fin_trim",
            Self::OneFin => "one_fin",
        }
    }
}

/// One flight's figures, measured from where the center of dry mass started.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Flown {
    /// The apogee above the starting height, m.
    pub apogee_agl_m: f64,
    /// The center of dry mass at the apogee, m east and north.
    pub apogee_point_m: [f64; 2],
    /// It as the rocket comes back to its starting height, m east and north.
    pub landing_point_m: [f64; 2],
    /// The unit vector of the velocity at burnout, east, north and up.
    pub burnout_direction: [f64; 3],
    /// The roll rate at burnout about `z_B`, rad/s.
    pub burnout_roll_rate_rad_s: f64,
}

/// Whose force a turned fin pushes with, per radian: HPR Sim's own whichever normal force the rocket
/// flies on, unless it is given RocketPy's from the record.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FinSlope {
    /// HPR Sim's own.
    Own,
    /// RocketPy's, against Mach number, as the record holds it.
    Recorded,
}

/// Flies, in HPR Sim, `case` of the record `reference` with `error`, or as drawn for `None`, on
/// `normal_force` and, for a turned fin, `fin_slope`.
///
/// # Errors
///
/// [`ValidateError`] if the record is not the oracle's shape, the design is not the rocket the
/// record flew ([`crate::tip_off::fly`]), or the flight fails or does not end at the ground.
pub fn fly(
    root: &Path,
    reference: &Value,
    case: &Value,
    error: Option<BuildError>,
    (normal_force, fin_slope): (NormalForce, FinSlope),
) -> Result<Flown, ValidateError> {
    let label = format!(
        "{}, {}, {}{}",
        case["name"].as_str().unwrap_or("(unnamed)"),
        error.map_or("as drawn", BuildError::key),
        match normal_force {
            NormalForce::Own => "its own normal force",
            NormalForce::Recorded => "the recorded normal force",
        },
        match fin_slope {
            FinSlope::Own => "",
            FinSlope::Recorded => " and one fin's recorded slope",
        },
    );
    let refuse = |what: &str| ValidateError::Flight {
        case: label.clone(),
        what: what.to_owned(),
        source: None,
    };
    let size = |key: &str| {
        reference["sizes"][key]
            .as_f64()
            .filter(|x| x.is_finite())
            .ok_or_else(|| refuse(&format!("the record gives no size for {key}")))
    };
    let start = |axis: &str| -> Result<DVec3, ValidateError> {
        let read = |k: usize| case["body_axes_at_start"][axis][k].as_f64();
        match (read(0), read(1), read(2)) {
            (Some(x), Some(y), Some(z)) => Ok(DVec3::new(x, y, z)),
            _ => Err(refuse(&format!("the record has no body {axis} axis"))),
        }
    };
    let (x_axis, z_axis) = (start("x")?, start("z")?);
    let mut asymmetries = Asymmetries::default();
    let one = |tilt_rad: f64, offset_m: f64| {
        vec![ThrustMisalignment {
            tilt_rad: [tilt_rad, 0.0],
            offset_m: [offset_m, 0.0],
        }]
    };
    let mut off_center_m = 0.0;
    match error {
        None => {}
        Some(BuildError::ThrustOffset) => asymmetries.thrust = one(0.0, size("thrust_offset_m")?),
        Some(BuildError::ThrustTilt) => {
            asymmetries.thrust = one(size("thrust_tilt_deg")?.to_radians(), 0.0);
        }
        Some(BuildError::CgOffset) => {
            off_center_m = size("cg_offset_m")?;
            asymmetries.thrust = one(0.0, -off_center_m);
        }
        // Given below, once the design's fin set is known to be the record's.
        Some(BuildError::FinTrim | BuildError::OneFin) => {}
    }
    let still = serde_json::json!({
        "wind": "still",
        "wind_east_m_s": 0.0,
        "wind_north_m_s": 0.0,
        "flown_with": case["flown_with"],
    });
    let mut moved = true;
    let mut prepared = prepare(
        root,
        case,
        &still,
        &reference["drag"]["declared_cd0"],
        (normal_force, true, OwnForce::SHIPPED),
        (&label, |rocket: &mut Rocket, rail: &mut Rail| {
            // Turned about the rail until `x_B` points as RocketPy's does.
            let attitude = rail.attitude();
            let (x, y) = (attitude.mul_vec3(DVec3::X), attitude.mul_vec3(DVec3::Y));
            rail.roll_rad = x_axis.dot(y).atan2(x_axis.dot(x));
            if off_center_m != 0.0 {
                moved = off_center(rocket, off_center_m);
            }
        }),
    )?;
    if !moved {
        return Err(refuse(
            "the design hasn't one stage, with its inertia stated and its motor in a tube",
        ));
    }
    // The two codes' body axes agree, or the errors point different ways.
    let attitude = prepared.simulation.initial_state().attitude;
    for (ours, theirs) in [(DVec3::X, x_axis), (DVec3::Z, z_axis)] {
        if (attitude.mul_vec3(ours) - theirs).length() > 1e-9 {
            return Err(refuse("the body's axes on the rail are not the record's"));
        }
    }
    let ([set], [recorded]) = (
        prepared.simulation.aero().fin_sets(),
        case["fin_sets"].as_array().map_or(&[][..], Vec::as_slice),
    ) else {
        return Err(refuse(
            "the design or the record has other than one fin set",
        ));
    };
    if !same_fins(set, recorded) {
        return Err(refuse(
            "the design's fins don't stand where the record's do",
        ));
    }
    if let Some(which @ (BuildError::FinTrim | BuildError::OneFin)) = error {
        asymmetries.fins = vec![FinMisalignment {
            fin_set: set.id.clone(),
            incidence_rad: recorded["cant_deg"][which.key()]
                .as_array()
                .and_then(|cants| cants.iter().map(Value::as_f64).collect::<Option<Vec<_>>>())
                .ok_or_else(|| refuse("the record gives no cant for each fin"))?
                .into_iter()
                .map(f64::to_radians)
                .collect(),
            slope_per_rad: match fin_slope {
                FinSlope::Own => Vec::new(),
                FinSlope::Recorded => recorded_slope(recorded)
                    .ok_or_else(|| refuse("the record gives no slope for one fin"))?,
            },
        }];
    }
    prepared.simulation = prepared
        .simulation
        .with_asymmetries(asymmetries)
        .map_err(|source| ValidateError::Flight {
            case: label.clone(),
            what: "the asymmetries were refused".to_owned(),
            source: Some(Box::new(source)),
        })?;
    let Landed {
        burnout,
        apogee,
        landing,
        ..
    } = prepared.land(&label, &mut ())?;
    let (top, ground) = (
        prepared.displacement_m(&apogee),
        prepared.displacement_m(&landing),
    );
    // RocketPy's velocity is the center of dry mass's, which is the center of mass at burnout.
    let direction = burnout.cg_velocity_enu_m_s.normalize();
    let flown = Flown {
        apogee_agl_m: apogee.height_above_ground_m - prepared.origin.z,
        apogee_point_m: [top.x, top.y],
        landing_point_m: [ground.x, ground.y],
        burnout_direction: direction.to_array(),
        burnout_roll_rate_rad_s: burnout.state.body_rate_rad_s.z,
    };
    if ![flown.apogee_agl_m, flown.burnout_roll_rate_rad_s]
        .iter()
        .chain(&flown.apogee_point_m)
        .chain(&flown.landing_point_m)
        .chain(&flown.burnout_direction)
        .all(|figure| figure.is_finite())
    {
        return Err(refuse(&format!("a figure is not a number: {flown:?}")));
    }
    Ok(flown)
}

/// The least and the most of a ratio over a range of Mach numbers.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Range {
    /// The least.
    pub least: f64,
    /// The most.
    pub most: f64,
}

/// One fin's force per radian of its own incidence in HPR Sim over RocketPy's, at the record's
/// Mach numbers, by range.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SlopeRatios {
    /// Up to Mach 0.8.
    pub subsonic: Range,
    /// Mach 0.8 to 1.2, both included.
    pub transonic: Range,
    /// From Mach 1.2.
    pub supersonic: Range,
}

/// One fin's force slope in the record, as rows of `[Mach, slope]`; `None` for a fin set without
/// one, or with a value that isn't a number.
fn recorded_slope(fin_set: &Value) -> Option<Vec<[f64; 2]>> {
    let machs = fin_set["mach"].as_array()?;
    let slopes = fin_set["force_slope_per_rad"].as_array()?;
    if machs.len() != slopes.len() {
        return None;
    }
    machs
        .iter()
        .zip(slopes)
        .map(|(mach, slope)| Some([mach.as_f64()?, slope.as_f64()?]))
        .collect()
}

/// [`SlopeRatios`] for `case` of the record.
///
/// # Errors
///
/// [`ValidateError`] if the design can't be read, or it or the record has other than one fin set.
pub fn incidence_slopes(root: &Path, case: &Value) -> Result<SlopeRatios, ValidateError> {
    let name = case["name"].as_str().unwrap_or("(unnamed)");
    let refuse = |what: String| ValidateError::Flight {
        case: format!("{name}, one fin's slope"),
        what,
        source: None,
    };
    let path = root.join(format!("validation/designs/rocketpy-{name}.json"));
    let text = std::fs::read_to_string(&path).map_err(|source| ValidateError::Io {
        what: "reading a design",
        path: path.display().to_string(),
        source,
    })?;
    let rocket: Rocket = serde_json::from_str(&text).map_err(|source| ValidateError::Json {
        path: path.display().to_string(),
        source: Box::new(source),
    })?;
    let aero = rocket
        .layout()
        .map_err(|error| refuse(error.to_string()))
        .and_then(|layout| AeroModel::new(&layout).map_err(|error| refuse(error.to_string())))?;
    let [set] = aero.fin_sets() else {
        return Err(refuse("the design has other than one fin set".to_owned()));
    };
    let recorded = recorded_slope(&case["fin_sets"][0])
        .ok_or_else(|| refuse("the record gives no slope for one fin".to_owned()))?;
    let mut ranges = [Range {
        least: f64::INFINITY,
        most: f64::NEG_INFINITY,
    }; 3];
    for [mach, theirs] in recorded {
        let ours = set
            .incidence(mach)
            .map_err(|error| refuse(error.to_string()))?
            .slope_per_rad;
        let ratio = ours / theirs;
        for (range, inside) in ranges.iter_mut().zip([
            mach <= 0.8 + 1e-9,
            (0.8 - 1e-9..=1.2 + 1e-9).contains(&mach),
            mach >= 1.2 - 1e-9,
        ]) {
            if inside {
                range.least = range.least.min(ratio);
                range.most = range.most.max(ratio);
            }
        }
    }
    let [subsonic, transonic, supersonic] = ranges;
    if ranges
        .iter()
        .any(|range| !(range.least.is_finite() && range.most.is_finite()))
    {
        return Err(refuse(
            "the record's Mach numbers leave a range empty".to_owned(),
        ));
    }
    Ok(SlopeRatios {
        subsonic,
        transonic,
        supersonic,
    })
}

/// Whether the design's fin set holds as many fins as the `recorded` one, at the same angles about
/// the axis.
fn same_fins(set: &FinSetAero, recorded: &Value) -> bool {
    let angles = recorded["angle_rad"]
        .as_array()
        .map_or(&[][..], Vec::as_slice);
    set.count as usize == angles.len()
        && angles.iter().enumerate().all(|(k, angle)| {
            let ours =
                set.base_angle_rad + 2.0 * std::f64::consts::PI * k as f64 / f64::from(set.count);
            // Half a turn off is another fin, so the cosine has to agree too.
            angle
                .as_f64()
                .is_some_and(|theirs| (ours - theirs).cos() > 1.0 - 1e-12)
        })
}

/// Moves `rocket`'s dry center of mass and its motor's tube `offset_m` toward `x_B`; `false`, and
/// the rocket as it was, unless it has one stage whose inertia is stated and a motor in one tube.
fn off_center(rocket: &mut Rocket, offset_m: f64) -> bool {
    fn tube<'a>(components: &'a mut [Component], id: &str) -> Option<&'a mut Component> {
        for component in components {
            if component.id == id {
                return Some(component);
            }
            if let Some(found) = tube(&mut component.children, id) {
                return Some(found);
            }
        }
        None
    }
    let [mounted] = rocket.configurations[0].motors.as_slice() else {
        return false;
    };
    let mount = mounted.mount.clone();
    let [stage] = rocket.stages.as_mut_slice() else {
        return false;
    };
    let on_axis = matches!(stage.overrides.cg_xy_m, None | Some([0.0, 0.0]));
    if !on_axis || stage.overrides.inertia.is_none() {
        return false;
    }
    let Some(Component {
        part: Part::InnerTube(tube),
        ..
    }) = tube(&mut stage.components, &mount)
    else {
        return false;
    };
    tube.radial_offset_m = offset_m;
    tube.angle_rad = 0.0;
    stage.overrides.cg_xy_m = Some([offset_m, 0.0]);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn root() -> std::path::PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    fn record() -> Value {
        let path = root().join("validation/fixtures/flight/rocketpy-asymmetries.json");
        serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
    }

    fn case<'a>(record: &'a Value, name: &str) -> &'a Value {
        let cases = record["cases"].as_array().unwrap();
        cases.iter().find(|case| case["name"] == name).unwrap()
    }

    /// The case built for [`BuildError::CgOffset`] is RocketPy's: the whole rocket's center of
    /// mass 1 mm off, with its motor full and with it spent, and the motor's thrust on the axis.
    #[test]
    fn the_center_of_gravity_is_moved_whole() {
        for name in ["valetudo", "bella-lui", "ndrt-2020-nose-to-tail"] {
            let path = root().join(format!("validation/designs/rocketpy-{name}.json"));
            let mut rocket: Rocket =
                serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
            let id = rocket.configurations[0].id.clone();
            let before = rocket.assemble(&id).unwrap();
            assert!(off_center(&mut rocket, 0.001), "{name}");
            let after = rocket.assemble(&id).unwrap();
            for time_s in [0.0, 0.5, 1e6] {
                let ends = |assembly: &hpr_design::Assembly| assembly.mass_properties(time_s);
                let (was, is) = (ends(&before), ends(&after));
                let moved = is.cg_m - was.cg_m;
                assert!(
                    (moved - DVec3::new(0.001, 0.0, 0.0)).length() < 1e-12,
                    "{name} at {time_s} s: {moved}"
                );
                assert_eq!(is.mass_kg, was.mass_kg);
            }
            let nozzle = after.motors[0].nozzle_m - before.motors[0].nozzle_m;
            assert!((nozzle - DVec3::new(0.001, 0.0, 0.0)).length() < 1e-15);
        }
        // A rocket already off its axis, or of two stages, isn't RocketPy's case.
        let two: Rocket = serde_json::from_str(include_str!(
            "../../../validation/designs/synthetic-two-stage-75mm-54mm.json"
        ))
        .unwrap();
        let mut moved = two.clone();
        assert!(!off_center(&mut moved, 0.001));
        assert_eq!(moved, two);
    }

    /// Each error turns Valetudo's path as it turns RocketPy's: the same way to a few degrees and
    /// as far to 5%, on RocketPy's normal force. With an error's sign flipped, or an axis swapped,
    /// the two would point apart.
    #[test]
    fn each_error_turns_the_path_the_way_rocketpy_does() {
        let record = record();
        let case = case(&record, "valetudo");
        let on = (NormalForce::Recorded, FinSlope::Own);
        let ours = |error| fly(&root(), &record, case, error, on).unwrap();
        let theirs = |key: &str| {
            let velocity = &case["flights"][key]["burnout"]["velocity_m_s"];
            DVec3::from_array([0, 1, 2].map(|k| velocity[k].as_f64().unwrap())).normalize()
        };
        let drawn = DVec3::from_array(ours(None).burnout_direction);
        for error in BuildError::ALL {
            let turned = DVec3::from_array(ours(Some(error)).burnout_direction) - drawn;
            let from = case["moved"][error.key()]["from"].as_str().unwrap();
            let expected = theirs(error.key()) - theirs(from);
            let apart = turned.angle_between(expected).to_degrees();
            assert!(apart < 5.0, "{error:?}: {apart}° apart");
            let ratio = turned.length() / expected.length();
            assert!((ratio - 1.0).abs() < 0.05, "{error:?}: {ratio}");
        }
    }

    /// The record's fins have to be the design's: another count, or a set turned, is refused, so
    /// a cant is never put on another fin.
    #[test]
    fn fins_that_stand_elsewhere_are_refused() {
        let record = record();
        let case = case(&record, "valetudo");
        let mut turned = case.clone();
        for angle in turned["fin_sets"][0]["angle_rad"].as_array_mut().unwrap() {
            *angle = Value::from(angle.as_f64().unwrap() + 0.01);
        }
        let mut fewer = case.clone();
        fewer["fin_sets"][0]["angle_rad"]
            .as_array_mut()
            .unwrap()
            .pop();
        for other in [&turned, &fewer] {
            let error = fly(
                &root(),
                &record,
                other,
                Some(BuildError::OneFin),
                (NormalForce::Recorded, FinSlope::Own),
            )
            .unwrap_err();
            assert!(error.to_string().contains("fins"), "{error}");
        }
    }
}
