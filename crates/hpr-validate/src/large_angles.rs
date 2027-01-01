//! Large angles of attack ([M1.14e][m1-14e]): HPR Sim's normal force there against finned rockets
//! in wind tunnels, and what it costs a flight in a crosswind.
//!
//! - [`tunnel`] scores a normal force against `validation/fixtures/aero/finned-rockets-at-angle.json`,
//!   seven finned models measured from 4° to 28° at Mach 0.12 to 0.8.
//! - [`fly`] flies one of the tip-off reference's flights ([`crate::tip_off`]) on that normal
//!   force and times how long the rocket meets the air steeply once it has left the rail.
//!
//! `cargo xtask large-angles` writes both to `validation/reports/large-angles.json` and `.md`.
//!
//! [m1-14e]: https://hpr.fusionspace.co/decisions-and-roadmap.html#m1-14e

use std::path::Path;

use hpr_aero::{AeroModel, Flow};
use hpr_design::Rocket;
use hpr_sim::{EventKind, FlightEvent, FlightStep, Observer, Phase, SimError};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::run::ValidateError;
use crate::tip_off::{Flown, NormalForce, OwnForce, fly_watched};

/// The wind-tunnel reference.
pub const TUNNEL: &str = "validation/fixtures/aero/finned-rockets-at-angle.json";

/// The angles a flight is timed above, degrees.
pub const STEEP_DEG: [f64; 3] = [5.0, 10.0, 15.0];

/// How long after the last guide leaves a flight is watched for them, s: past any crosswind
/// transient, before a flight's path turns over at the top.
pub const WATCHED_S: f64 = 5.0;

/// The bands of angle the wind-tunnel points are gathered in, degrees: from the first up to, not
/// including, the second. The first starts 0.1° under 4°, the accuracy the Arcas report gives its
/// angle, so its points at a nominal 4° that read 3.99° count.
pub const BANDS_DEG: [(f64, f64); 3] = [(3.9, 10.0), (10.0, 15.0), (15.0, 30.0)];

/// Where the center of mass is set for the restoring moment of [`Error::moment_percent`]:
/// this many calibers ahead of HPR Sim's center of pressure at small angles.
pub const MARGIN_CALIBERS: f64 = 1.5;

/// The reference's models.
#[derive(Debug, Deserialize)]
pub struct Tunnel {
    /// Each model.
    pub models: Vec<TunnelModel>,
}

/// One wind-tunnel model.
#[derive(Debug, Deserialize)]
pub struct TunnelModel {
    /// Its name.
    pub id: String,
    /// The model as a design.
    pub design: Option<Rocket>,
    /// Or the committed design's file, under `validation/designs/`.
    pub design_file: Option<String>,
    /// Its runs.
    pub runs: Vec<TunnelRun>,
}

/// One run: a Mach number and a roll angle.
#[derive(Debug, Deserialize)]
pub struct TunnelRun {
    /// The Mach number.
    pub mach: f64,
    /// The roll angle: 0 with a fin in the plane of the flow.
    pub roll_deg: f64,
    /// The measured points.
    pub points: Vec<TunnelPoint>,
}

/// One measured point.
#[derive(Debug, Clone, Copy, Deserialize)]
pub struct TunnelPoint {
    /// The angle of attack.
    pub alpha_deg: f64,
    /// The normal-force coefficient on the largest cross-section.
    pub c_n: f64,
    /// The center of pressure, calibers aft of the nose tip.
    pub cp_calibers: f64,
}

/// How far HPR Sim is from one measured point: its value less the measured one.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Error {
    /// The angle of attack, degrees.
    pub alpha_deg: f64,
    /// Of the normal force, percent of the measured.
    pub c_n_percent: f64,
    /// Of the center of pressure, calibers, positive aft: the side that reads a rocket more
    /// stable than it is.
    pub cp_calibers: f64,
    /// Of the moment that turns the rocket back into the air, about a center of mass
    /// [`MARGIN_CALIBERS`] ahead of HPR Sim's small-angle center of pressure, percent of what
    /// its small-angle slope times `sin α` gives there. Not of the measured, which passes through
    /// zero on some models.
    pub moment_percent: f64,
}

/// The errors gathered in one band of angle.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Band {
    /// The band's first angle, degrees.
    pub from_deg: f64,
    /// The angle it ends before, degrees.
    pub to_deg: f64,
    /// How many points it holds.
    pub points: usize,
    /// The mean and root-mean-square error of the normal force, percent.
    pub c_n_percent: [f64; 2],
    /// The mean and root-mean-square error of the center of pressure, calibers.
    pub cp_calibers: [f64; 2],
    /// At how many of the points the center of pressure is aft of the measured, the side that
    /// flatters, which the mean can hide.
    pub cp_points_aft: usize,
    /// The farthest aft of the measured it is at any point, calibers; negative if it is ahead at
    /// all of them.
    pub cp_farthest_aft_calibers: f64,
    /// The mean and root-mean-square error of the restoring moment, percent.
    pub moment_percent: [f64; 2],
}

/// Reads the wind-tunnel reference under `root`.
///
/// # Errors
///
/// [`ValidateError`] if the file is missing or not of this shape.
pub fn read_tunnel(root: &Path) -> Result<Tunnel, ValidateError> {
    read_json(root, TUNNEL)
}

fn read_json<T: serde::de::DeserializeOwned>(root: &Path, file: &str) -> Result<T, ValidateError> {
    let path = root.join(file);
    let text = std::fs::read_to_string(&path).map_err(|source| ValidateError::Io {
        what: "reading a wind-tunnel reference",
        path: file.to_owned(),
        source,
    })?;
    serde_json::from_str(&text).map_err(|source| ValidateError::Json {
        path: file.to_owned(),
        source: Box::new(source),
    })
}

/// HPR Sim's errors at every measured point of `model`, its normal force as `own` has it.
///
/// # Errors
///
/// [`ValidateError`] if the design can't be read, laid out or modeled.
pub fn tunnel(
    root: &Path,
    model: &TunnelModel,
    own: OwnForce,
) -> Result<Vec<Error>, ValidateError> {
    let refuse = |what: String| ValidateError::Flight {
        case: model.id.clone(),
        what,
        source: None,
    };
    let rocket = match (&model.design, &model.design_file) {
        (Some(rocket), None) => rocket.clone(),
        (None, Some(file)) => read_json(root, &format!("validation/designs/{file}"))?,
        _ => {
            return Err(refuse(
                "it needs one design, inline or as a file".to_owned(),
            ));
        }
    };
    let layout = rocket
        .layout()
        .map_err(|error| refuse(format!("the design doesn't lay out: {error}")))?;
    let aero = AeroModel::new(&layout)
        .and_then(|aero| {
            aero.with_fins_at_angle(own.fins_at_angle)
                .with_body_lift(own.body_lift)
        })
        .map_err(|error| refuse(format!("the design has no aerodynamic model: {error}")))?;
    let d = aero.reference_diameter_m();
    let mut errors = Vec::new();
    for run in &model.runs {
        let roll = run.roll_deg.to_radians();
        let force = |alpha: f64| {
            aero.normal_force(&Flow::new(run.mach, alpha, roll))
                .map_err(|error| refuse(format!("at Mach {}: {error}", run.mach)))
        };
        let small = force(0.0)?;
        let center_of_mass = small
            .cp_station_m
            .ok_or_else(|| refuse("no center of pressure at small angles".to_owned()))?
            / d
            - MARGIN_CALIBERS;
        for point in &run.points {
            let alpha = point.alpha_deg.to_radians();
            let got = force(alpha)?;
            let cp = got.moment_m / got.coefficient / d;
            errors.push(Error {
                alpha_deg: point.alpha_deg,
                c_n_percent: 100.0 * (got.coefficient / point.c_n - 1.0),
                cp_calibers: cp - point.cp_calibers,
                moment_percent: 100.0
                    * (got.coefficient * (cp - center_of_mass)
                        - point.c_n * (point.cp_calibers - center_of_mass))
                    / (small.slope_per_rad * alpha.sin() * MARGIN_CALIBERS),
            });
        }
    }
    Ok(errors)
}

/// `errors` gathered in each of [`BANDS_DEG`] that holds any.
#[must_use]
pub fn bands(errors: &[Error]) -> Vec<Band> {
    BANDS_DEG
        .iter()
        .filter_map(|&(from_deg, to_deg)| {
            let held: Vec<&Error> = errors
                .iter()
                .filter(|error| (from_deg..to_deg).contains(&error.alpha_deg))
                .collect();
            let n = held.len() as f64;
            let spread = |of: fn(&Error) -> f64| {
                [
                    held.iter().map(|error| of(error)).sum::<f64>() / n,
                    (held.iter().map(|error| of(error).powi(2)).sum::<f64>() / n).sqrt(),
                ]
            };
            (!held.is_empty()).then(|| Band {
                from_deg,
                to_deg,
                points: held.len(),
                c_n_percent: spread(|error| error.c_n_percent),
                cp_calibers: spread(|error| error.cp_calibers),
                cp_points_aft: held.iter().filter(|error| error.cp_calibers > 0.0).count(),
                cp_farthest_aft_calibers: held
                    .iter()
                    .map(|error| error.cp_calibers)
                    .fold(f64::NEG_INFINITY, f64::max),
                moment_percent: spread(|error| error.moment_percent),
            })
        })
        .collect()
}

/// How steeply a rocket met the air in the first [`WATCHED_S`] after its last guide left.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Steep {
    /// The largest angle of attack, degrees.
    pub largest_deg: f64,
    /// For each of [`STEEP_DEG`], how long after the last guide left the angle was last above it,
    /// s; 0 if it never was.
    pub last_above_s: [f64; STEEP_DEG.len()],
}

/// Watches a flight for [`Steep`].
#[derive(Debug, Default)]
struct SteepWatch {
    left_s: Option<f64>,
    largest_deg: f64,
    last_above_s: [f64; STEEP_DEG.len()],
}

/// How finely each step is looked at, parts.
const PARTS: u32 = 16;

/// Halvings that place a crossing inside one part of a step: a part is under a second, so 40 of
/// them leave less than a picosecond.
const HALVINGS: u32 = 40;

/// The instant between `above_s` and `below_s` where `angle_deg` falls through `line_deg`, by
/// halving. The parts' own times move with the solver's steps, and those differ from one platform
/// to the next; the instant moves only as far as the solver's own error does.
fn falls_through(
    angle_deg: impl Fn(f64) -> Result<f64, SimError>,
    mut above_s: f64,
    mut below_s: f64,
    line_deg: f64,
) -> Result<f64, SimError> {
    for _ in 0..HALVINGS {
        let middle_s = 0.5 * (above_s + below_s);
        if angle_deg(middle_s)? > line_deg {
            above_s = middle_s;
        } else {
            below_s = middle_s;
        }
    }
    Ok(above_s)
}

impl Observer for SteepWatch {
    fn step(&mut self, step: &dyn FlightStep) -> Result<(), SimError> {
        let Some(left_s) = self.left_s else {
            return Ok(());
        };
        if step.phase() != Phase::Free || step.start_s() - left_s > WATCHED_S {
            return Ok(());
        }
        let (start, end) = (step.start_s(), step.end_s());
        let angle_deg = |time_s: f64| -> Result<f64, SimError> {
            Ok(step.sample(time_s)?.angle_of_attack_rad.to_degrees())
        };
        let mut before = (start, angle_deg(start)?);
        for part in 0..=PARTS {
            let share = f64::from(part) / f64::from(PARTS);
            let time_s = start + share * (end - start);
            let angle = angle_deg(time_s)?;
            // A NaN angle would hide here, but a flight that had one would not have landed.
            self.largest_deg = self.largest_deg.max(angle);
            for (last, line) in self.last_above_s.iter_mut().zip(STEEP_DEG) {
                if angle > line {
                    *last = time_s - left_s;
                } else if before.1 > line {
                    *last = falls_through(angle_deg, before.0, time_s, line)? - left_s;
                }
            }
            before = (time_s, angle);
        }
        Ok(())
    }

    fn event(&mut self, event: &FlightEvent) {
        if event.kind == EventKind::RailExit {
            self.left_s = Some(event.sample.time_s);
            self.largest_deg = event.sample.angle_of_attack_rad.to_degrees();
        }
    }
}

/// Flies `case` in `wind` as [`crate::tip_off::fly`] does, with the tip-off phase, on HPR Sim's
/// own normal force as `own` has it, and says how steeply it met the air.
///
/// # Errors
///
/// As [`crate::tip_off::fly`].
pub fn fly(
    root: &Path,
    case: &Value,
    wind: &Value,
    declared_cd0: &Value,
    own: OwnForce,
) -> Result<(Flown, Steep), ValidateError> {
    let mut watch = SteepWatch::default();
    let how = (NormalForce::Own, true, own);
    let flown = fly_watched(root, case, wind, declared_cd0, how, &mut watch)?;
    let steep = Steep {
        largest_deg: watch.largest_deg,
        last_above_s: watch.last_above_s,
    };
    Ok((flown, steep))
}

#[cfg(test)]
mod tests {
    use hpr_aero::FinsAtAngle;

    use super::*;

    fn root() -> std::path::PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    /// Where Cranfield's printed table is kept on a machine that has it: the report shows no license,
    /// so its rows aren't in the repository.
    const CRANFIELD_TABLE: &str =
        "refs/research/finned-normal-force-at-angle/cranfield-note-29-table.json";

    /// The Cranfield points are its printed table's, folded about each run's zero-lift angle. The
    /// table is read where the machine has it; without it the test checks nothing.
    #[test]
    fn the_cranfield_points_follow_from_its_printed_table() {
        let Ok(text) = std::fs::read_to_string(root().join(CRANFIELD_TABLE)) else {
            eprintln!("no {CRANFIELD_TABLE}: Cranfield's points are not checked against it");
            return;
        };
        let table: Value = serde_json::from_str(&text).unwrap();
        let fixture: Value = read_json(&root(), TUNNEL).unwrap();
        let mut checked = 0;
        for model in fixture["models"].as_array().unwrap() {
            for run in model["runs"].as_array().unwrap() {
                let Some(zero) = run["zero_lift_deg"].as_f64() else {
                    continue;
                };
                let roll = format!("{:.0}", run["roll_deg"].as_f64().unwrap());
                let rows = &table["rows"][model["id"].as_str().unwrap()][roll.as_str()];
                let (rows, points) = (rows.as_array().unwrap(), run["points"].as_array().unwrap());
                assert_eq!(rows.len(), points.len());
                for (row, point) in rows.iter().zip(points) {
                    let row: Vec<f64> = serde_json::from_value(row.clone()).unwrap();
                    let from_zero = row[0] - zero;
                    let alpha = from_zero.abs().to_radians();
                    let c_n = row[1].abs() * alpha.cos() + row[3] * alpha.sin();
                    let pivot_in = 19.81 - 8.5;
                    let cp = (pivot_in - from_zero.signum() * row[2] * 19.81 / c_n) / 2.35;
                    let near = |got: &Value, want: f64, by: f64| {
                        assert!((got.as_f64().unwrap() - want).abs() < by, "{point}: {want}");
                    };
                    near(&point["alpha_deg"], from_zero.abs(), 0.006);
                    near(&point["c_n"], c_n, 0.0006);
                    near(&point["cp_calibers"], cp, 0.0006);
                    checked += 1;
                }
            }
        }
        assert_eq!(checked, 52);
    }

    fn rms(errors: &[Error], of: fn(&Error) -> f64) -> f64 {
        (errors.iter().map(|error| of(error).powi(2)).sum::<f64>() / errors.len() as f64).sqrt()
    }

    /// The fins' curve through their stall reads each rocket model's restoring moment nearer than
    /// the slope times `sin α` did, and its center of pressure nearer too. The winged body, whose
    /// wing sits at its middle, reads both a little worse: its center of pressure within 0.04 calibers
    /// of the slope's miss, its moment within 3 points.
    #[test]
    fn the_curve_is_nearer_every_rocket_than_the_slope_was() {
        let root = root();
        let before = OwnForce {
            fins_at_angle: FinsAtAngle::SinAlpha,
            ..OwnForce::SHIPPED
        };
        for model in &read_tunnel(&root).unwrap().models {
            let (old, new) = (
                tunnel(&root, model, before).unwrap(),
                tunnel(&root, model, OwnForce::SHIPPED).unwrap(),
            );
            let winged = model.design_file.is_none() && model.id.starts_with("jorgensen");
            for (what, of, slack) in [
                (
                    "center of pressure",
                    (|error| error.cp_calibers) as fn(&Error) -> f64,
                    if winged { 0.04 } else { 0.0 },
                ),
                (
                    "restoring moment",
                    |error| error.moment_percent,
                    if winged { 3.0 } else { 0.0 },
                ),
            ] {
                assert!(
                    rms(&new, of) < rms(&old, of) + slack,
                    "{} {what}: {} against {}",
                    model.id,
                    rms(&new, of),
                    rms(&old, of)
                );
            }
        }
    }

    /// An angle of 20° dying away as e^(−t) falls through 15° at ln(4/3) s, whichever two times about
    /// it a step's parts land on.
    #[test]
    fn a_fall_through_a_line_is_timed_the_same_from_any_step() {
        let angle_deg = |time_s: f64| Ok(20.0 * (-time_s).exp());
        for (above_s, below_s) in [(0.0, 0.5), (0.28, 0.29), (0.2, 0.9)] {
            let fell_s = falls_through(angle_deg, above_s, below_s, 15.0).unwrap();
            assert!((fell_s - (4.0_f64 / 3.0).ln()).abs() < 1e-11, "{fell_s}");
        }
    }

    /// The steep moment is timed from the last guide's leaving, to the instant the angle was last
    /// above each line. Valetudo leaves at its steepest in the 8.94 m/s crosswind, 21.6°, and swings
    /// past 15° for the last time a quarter of a second later.
    #[test]
    fn the_steep_moment_runs_from_the_last_guides_leaving() {
        let root = root();
        let reference: Value = read_json(&root, "validation/reports/tip-off.json").unwrap();
        let flown = &reference["flown"];
        let named = |rows: &Value, key: &str, name: &str| -> Value {
            let rows = rows.as_array().unwrap();
            rows.iter().find(|row| row[key] == name).unwrap().clone()
        };
        let case = named(&flown["cases"], "name", "valetudo");
        let wind = named(&case["winds"], "wind", "crosswind");
        let cd0 = &flown["drag"]["declared_cd0"];
        let (_, steep) = fly(&root, &case, &wind, cd0, OwnForce::SHIPPED).unwrap();
        assert!((steep.largest_deg - 21.64).abs() < 0.01, "{steep:?}");
        for (last, want) in steep.last_above_s.into_iter().zip([0.9417, 0.5933, 0.2509]) {
            assert!((last - want).abs() < 5e-4, "{steep:?}");
        }
    }

    /// Which way the shipped normal force errs: too far aft a center of pressure reads a rocket
    /// more stable than it is, the side that flatters. A band's mean reads aft on Trailblazer alone,
    /// below 15°, by up to 0.37 calibers. Point by point it reads aft on both Arcas models too, near
    /// 4° at Mach 0.8, and on Trailblazer to 20°: by up to 0.45 calibers. The small-angle slope read
    /// up to 0.97 aft.
    #[test]
    fn where_the_center_of_pressure_at_an_angle_flatters_and_by_how_much() {
        let root = root();
        let reference = read_tunnel(&root).unwrap();
        let (mut means, mut points) = (Vec::new(), Vec::new());
        for model in &reference.models {
            let errors = tunnel(&root, model, OwnForce::SHIPPED).unwrap();
            for band in bands(&errors) {
                let mean = band.cp_calibers[0];
                if mean > 0.0 {
                    assert!(mean < 0.365, "{} {band:?}", model.id);
                    means.push((model.id.as_str(), band.from_deg));
                }
            }
            let aft: Vec<&Error> = errors.iter().filter(|e| e.cp_calibers > 0.0).collect();
            if !aft.is_empty() {
                let most = aft.iter().fold(0.0_f64, |most, e| most.max(e.cp_calibers));
                let last = aft.iter().fold(0.0_f64, |last, e| last.max(e.alpha_deg));
                points.push((model.id.as_str(), aft.len(), most, last));
            }
        }
        assert_eq!(means, [("trailblazer", 3.9), ("trailblazer", 10.0)]);
        let bounds = [
            ("trailblazer", 8, 0.45, 20.5),
            ("arcas-robin-short", 3, 0.26, 4.1),
            ("arcas-robin-long", 2, 0.29, 4.1),
        ];
        assert_eq!(points.len(), bounds.len(), "{points:?}");
        for ((id, count, most, last), (model, points_aft, aft, to_deg)) in
            points.into_iter().zip(bounds)
        {
            assert_eq!((id, count), (model, points_aft));
            assert!(most < aft && last < to_deg, "{id}: {most} aft, to {last}°");
        }
    }
}
