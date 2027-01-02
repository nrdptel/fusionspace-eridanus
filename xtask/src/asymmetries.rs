//! What a rocket built a little off flies in HPR Sim, held to RocketPy's (M1.14f1), written by
//! `cargo xtask asymmetries` to `validation/reports/asymmetries.json` and `.md`.
//!
//! - **The question.** A thrust line 1 mm off the axis or leaning 0.1°, a center of gravity 1 mm
//!   to one side, or a fin a quarter of a degree off turns the flight. HPR Sim takes each as an
//!   input. Does each move the flight as far, and the same way, as it does in RocketPy?
//! - **The reference** is `validation/fixtures/flight/rocketpy-asymmetries.json`: thirteen of
//!   RocketPy's example rockets in still air, as drawn and with one error at a time, flown by
//!   `validation/oracles/rocketpy/asymmetry.py`.
//! - **HPR Sim's flights** are [`hpr_validate::asymmetry::fly`]'s, on that record's rail, site,
//!   parachutes and drag coefficient, twice: on RocketPy's normal force, which the record holds,
//!   and on HPR Sim's own.
//! - **What is compared** is the move: the flight with the error less the one without, each
//!   code's own. Three moves are held: the apogee's height, and the points where the rocket is at
//!   its apogee and where it lands, as vectors.
//! - **The bar** was set before HPR Sim flew any of them: on RocketPy's normal force each move
//!   within 5% of RocketPy's, or 0.1% of the apogee where that is larger. Moves on HPR Sim's own
//!   normal force are reported beside it and not held: they differ as the two codes' stability
//!   does. How many bars the apogee's share sets, and how many of RocketPy's moves are smaller
//!   than it, are counted: those bars say little.
//! - **A miss is traced, not excused.** A turned fin differs between the two codes in two known
//!   ways. Its push per radian is HPR Sim's own even on RocketPy's normal force, which is the drawn
//!   rocket's. And RocketPy's separate fins damp a spin less than Barrowman's do, so a rocket with
//!   one fin off spins faster there. Each flight with a turned fin is flown again with both taken
//!   away: HPR Sim on RocketPy's slope for the fin, which scales its spin's damping too, against
//!   RocketPy's flight with Barrowman's damping (`one_fin_span_damped`). A miss is traced when that
//!   pair is inside every bar. It is still counted and shown as a miss; `--check` fails on one that
//!   isn't traced. How every such pair fares is counted, not the misses' alone, so a flight that is
//!   inside its bars by two differences that cancel shows.

use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use hpr_validate::asymmetry::{BuildError, FinSlope, Flown, fly, incidence_slopes};
use hpr_validate::tip_off::NormalForce;
use serde_json::{Value, json};

use crate::tip_off::{fixed, list, number, signed, text};
use crate::tip_off_model::differs;

pub const USAGE: &str = "\
  asymmetries [--check]    Fly the rockets of validation/fixtures/flight/rocketpy-asymmetries.json
                           in HPR Sim as drawn and with each small build error, on RocketPy's
                           normal force and on its own, and write what each error moves beside
                           RocketPy's to validation/reports/asymmetries.json and .md. --check
                           fails if the committed report is not this run's instead of writing.";

const REFERENCE: &str = "validation/fixtures/flight/rocketpy-asymmetries.json";
const REPORT: &str = "validation/reports/asymmetries.json";
const REPORT_MD: &str = "validation/reports/asymmetries.md";

/// A move may differ from RocketPy's by this share of RocketPy's,
const MOVE_FRACTION: f64 = 0.05;
/// or by this, percent of RocketPy's apogee as drawn, whichever is larger.
const MOVE_FLOOR_PERCENT: f64 = 0.1;

/// The two normal forces each flight is flown on, by the report's key.
const FORCES: [(&str, NormalForce); 2] = [
    ("recorded_normal_force", NormalForce::Recorded),
    ("own_normal_force", NormalForce::Own),
];
/// The moves held to the bar, by the report's key and the words for them.
const MOVES: [(&str, &str); 3] = [
    ("apogee_height", "apogee height"),
    ("apogee_point", "apogee point"),
    ("landing_point", "landing point"),
];

/// The record's flight that a miss with `error` is traced against, where the two codes are known to
/// treat a turned fin differently; `None` for an error with no such difference.
fn traced_against(error: BuildError) -> Option<&'static str> {
    match error {
        // No spin, so no damping: only the fin's slope differs.
        BuildError::FinTrim => Some("fin_trim"),
        BuildError::OneFin => Some("one_fin_span_damped"),
        BuildError::ThrustOffset | BuildError::ThrustTilt | BuildError::CgOffset => None,
    }
}

/// The words for an error: what it is and its size.
fn words(error: BuildError) -> &'static str {
    match error {
        BuildError::ThrustOffset => "thrust line 1 mm (0.04 in) off the axis",
        BuildError::ThrustTilt => "thrust tilted 0.1° off the axis",
        BuildError::CgOffset => "center of gravity 1 mm (0.04 in) off the axis",
        BuildError::FinTrim => "fins turned up to 0.25°, all to one side",
        BuildError::OneFin => "one fin turned 0.25°",
    }
}

fn sha256(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// One flight as the comparison takes it: heights and points in m, the burnout velocity's unit
/// vector and the roll rate there, rad/s.
#[derive(Debug, Clone, Copy)]
struct Figures {
    apogee_m: f64,
    apogee_point: [f64; 2],
    landing_point: [f64; 2],
    direction: [f64; 3],
    roll_rad_s: f64,
}

impl Figures {
    /// HPR Sim's.
    fn ours(flown: &Flown) -> Self {
        Self {
            apogee_m: flown.apogee_agl_m,
            apogee_point: flown.apogee_point_m,
            landing_point: flown.landing_point_m,
            direction: flown.burnout_direction,
            roll_rad_s: flown.burnout_roll_rate_rad_s,
        }
    }

    /// RocketPy's, from the record's flight.
    fn theirs(flight: &Value) -> Result<Self, String> {
        let at = |value: &Value, k: usize| -> Result<f64, String> {
            value[k]
                .as_f64()
                .filter(|x| x.is_finite())
                .ok_or_else(|| format!("no number {k} in {value}"))
        };
        let burnout = &flight["burnout"];
        let velocity = &burnout["velocity_m_s"];
        let v = [at(velocity, 0)?, at(velocity, 1)?, at(velocity, 2)?];
        let speed = v[0].hypot(v[1]).hypot(v[2]);
        Ok(Self {
            apogee_m: number(flight, "apogee_agl_m")?,
            apogee_point: [
                number(flight, "apogee_east_m")?,
                number(flight, "apogee_north_m")?,
            ],
            landing_point: [
                number(flight, "landing_east_m")?,
                number(flight, "landing_north_m")?,
            ],
            direction: v.map(|part| part / speed),
            roll_rad_s: at(&burnout["body_rates_rad_s"], 2)?,
        })
    }

    /// What an error moves: this flight less `drawn`, the one without it.
    fn moved(&self, drawn: &Self) -> Value {
        let less = |a: [f64; 2], b: [f64; 2]| [a[0] - b[0], a[1] - b[1]];
        let cross = |a: [f64; 3], b: [f64; 3]| {
            [
                a[1] * b[2] - a[2] * b[1],
                a[2] * b[0] - a[0] * b[2],
                a[0] * b[1] - a[1] * b[0],
            ]
        };
        let turn = cross(drawn.direction, self.direction);
        json!({
            "apogee_height_m": self.apogee_m - drawn.apogee_m,
            "apogee_point_m": less(self.apogee_point, drawn.apogee_point),
            "landing_point_m": less(self.landing_point, drawn.landing_point),
            "burnout_turn_deg":
                turn[0].hypot(turn[1]).hypot(turn[2]).atan2(
                    drawn.direction.iter().zip(&self.direction).map(|(a, b)| a * b).sum::<f64>(),
                ).to_degrees(),
            "burnout_roll_rate_rad_s": self.roll_rad_s,
        })
    }
}

/// A move's parts: one for a height, two for a point.
fn parts(moved: &Value, key: &str) -> Result<[f64; 2], String> {
    let value = &moved[format!("{key}_m")];
    let one = |value: &Value| {
        value
            .as_f64()
            .filter(|x| x.is_finite())
            .ok_or_else(|| format!("no number for {key} in {moved}"))
    };
    Ok(if value.is_array() {
        [one(&value[0])?, one(&value[1])?]
    } else {
        [one(value)?, 0.0]
    })
}

/// How far each of HPR Sim's moves is from RocketPy's, m, beside its bar, and which are past it.
/// `apogee_m` is RocketPy's as drawn, whose share is the least a bar can be.
fn differences(ours: &Value, theirs: &Value, apogee_m: f64) -> Result<Value, String> {
    let mut out = serde_json::Map::new();
    let mut past = Vec::new();
    for (key, _) in MOVES {
        let (a, b) = (parts(ours, key)?, parts(theirs, key)?);
        let apart = (a[0] - b[0]).hypot(a[1] - b[1]);
        let bar = (MOVE_FRACTION * b[0].hypot(b[1])).max(0.01 * MOVE_FLOOR_PERCENT * apogee_m);
        out.insert(format!("{key}_m"), json!(apart));
        out.insert(format!("{key}_bar_m"), json!(bar));
        // A figure that is not a number is past its bar.
        if apart.is_nan() || apart > bar {
            past.push(json!(key));
        }
    }
    out.insert("past".to_owned(), Value::Array(past));
    Ok(Value::Object(out))
}

/// One rocket with one error on one normal force: what the error moves in HPR Sim and how far
/// that is from RocketPy's.
fn hpr_row(
    root: &Path,
    (reference, case): (&Value, &Value),
    (error, force, slope): (BuildError, NormalForce, FinSlope),
    (drawn, rocketpy, apogee_m): (&Figures, &Value, f64),
) -> Result<Value, String> {
    let flown =
        fly(root, reference, case, Some(error), (force, slope)).map_err(|e| e.to_string())?;
    let moved = Figures::ours(&flown).moved(drawn);
    let differences = differences(&moved, rocketpy, apogee_m)?;
    Ok(json!({ "moved": moved, "differences": differences }))
}

/// What RocketPy's flight `key` of `case` moves from the one the record measures it from, and that
/// one's apogee, m.
fn rocketpy_move(case: &Value, key: &str) -> Result<(Value, f64), String> {
    let recorded = &case["flights"];
    let before = Figures::theirs(&recorded[text(&case["moved"][key], "from")?])?;
    Ok((
        Figures::theirs(&recorded[key])?.moved(&before),
        before.apogee_m,
    ))
}

/// The middle of `values`.
fn median(mut values: Vec<f64>) -> f64 {
    values.sort_by(f64::total_cmp);
    let half = values.len() / 2;
    if values.len() % 2 == 1 {
        values[half]
    } else {
        0.5 * (values[half - 1] + values[half])
    }
}

/// Each move's largest difference over `flights`, as a share of its bar, on the flight's row `key`.
fn largest_shares(flights: &[&Value], key: &str) -> Result<Value, String> {
    let mut worst = serde_json::Map::new();
    for (name, _) in MOVES {
        let mut largest = 0.0_f64;
        for flight in flights {
            let differences = &flight[key]["differences"];
            let share = number(differences, &format!("{name}_m"))?
                / number(differences, &format!("{name}_bar_m"))?;
            largest = largest.max(share);
        }
        worst.insert(name.to_owned(), json!(largest));
    }
    Ok(Value::Object(worst))
}

/// Over the rockets, one error's reading: how many flights are inside every bar on each normal
/// force, each move past one, and how far the error moves the flight in HPR Sim on its own normal
/// force, as the middle and the ends over the rockets.
fn reading_of(flights: &[&Value]) -> Result<Value, String> {
    let mut out = serde_json::Map::new();
    for (key, _) in FORCES {
        let mut past = Vec::new();
        let mut inside = 0;
        for flight in flights {
            let names = list(&flight[key]["differences"], "past")?;
            inside += usize::from(names.is_empty());
            for name in names {
                let mut miss = json!({ "case": text(flight, "case")?, "move": name });
                if key == FORCES[0].0 {
                    let again = &flight["traced"]["differences"];
                    miss["traced"] = json!(!again.is_null() && list(again, "past")?.is_empty());
                }
                past.push(miss);
            }
        }
        // The landing's largest difference, as a share of RocketPy's own move.
        let mut landing_percent = 0.0_f64;
        for flight in flights {
            let [east, north] = parts(&flight["rocketpy"], "landing_point")?;
            let apart = number(&flight[key]["differences"], "landing_point_m")?;
            landing_percent = landing_percent.max(100.0 * apart / east.hypot(north));
        }
        out.insert(
            key.to_owned(),
            json!({
                "flights": flights.len(),
                "inside_every_bar": inside,
                "past": past,
                "largest_share_of_the_bar": largest_shares(flights, key)?,
                "largest_landing_difference_percent_of_the_move": landing_percent,
            }),
        );
    }
    let again: Vec<&Value> = flights
        .iter()
        .copied()
        .filter(|flight| !flight["traced"].is_null())
        .collect();
    if !again.is_empty() {
        let mut inside = 0;
        // HPR Sim's change in the apogee's height less RocketPy's, m, with its sign: what the two
        // known differences leave.
        let (mut least, mut most) = (f64::INFINITY, f64::NEG_INFINITY);
        for flight in &again {
            inside += usize::from(list(&flight["traced"]["differences"], "past")?.is_empty());
            let height = |of: &Value| number(of, "apogee_height_m");
            let left = height(&flight["traced"]["moved"])? - height(&flight["traced"]["rocketpy"])?;
            (least, most) = (least.min(left), most.max(left));
        }
        out.insert(
            "traced".to_owned(),
            json!({
                "flights": again.len(),
                "inside_every_bar": inside,
                "largest_share_of_the_bar": largest_shares(&again, "traced")?,
                "apogee_height_left_m": [least, most],
            }),
        );
    }
    // What a bar can tell: where the apogee's share sets it, it is looser than the move's own
    // share, and where RocketPy's move is smaller than that share, a move left out would pass.
    let (mut floor_sets, mut below_floor) = (serde_json::Map::new(), serde_json::Map::new());
    for (name, _) in MOVES {
        let (mut sets, mut below) = (0, 0);
        for flight in flights {
            let floor = 0.01 * MOVE_FLOOR_PERCENT * number(flight, "rocketpy_apogee_agl_m")?;
            let [a, b] = parts(&flight["rocketpy"], name)?;
            let size = a.hypot(b);
            sets += usize::from(MOVE_FRACTION * size < floor);
            below += usize::from(size <= floor);
        }
        floor_sets.insert(name.to_owned(), json!(sets));
        below_floor.insert(name.to_owned(), json!(below));
    }
    out.insert("bars_the_apogees_share_sets".to_owned(), json!(floor_sets));
    out.insert(
        "rocketpy_moves_below_the_apogees_share".to_owned(),
        json!(below_floor),
    );
    let own = FORCES[1].0;
    let spread = |value: &dyn Fn(&Value) -> Result<f64, String>| -> Result<Value, String> {
        let values = flights
            .iter()
            .map(|flight| value(flight))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(json!({
            "least": values.iter().copied().fold(f64::INFINITY, f64::min),
            "median": median(values.clone()),
            "most": values.iter().copied().fold(f64::NEG_INFINITY, f64::max),
        }))
    };
    let percent = |flight: &Value, meters: f64| -> Result<f64, String> {
        Ok(100.0 * meters / number(flight, "hpr_apogee_agl_m")?)
    };
    out.insert(
        "moves_on_its_own_normal_force".to_owned(),
        json!({
            "burnout_turn_deg":
                spread(&|flight| number(&flight[own]["moved"], "burnout_turn_deg"))?,
            "landing_percent_of_apogee": spread(&|flight| {
                let [east, north] = parts(&flight[own]["moved"], "landing_point")?;
                percent(flight, east.hypot(north))
            })?,
            "landing_m": spread(&|flight| {
                let [east, north] = parts(&flight[own]["moved"], "landing_point")?;
                Ok(east.hypot(north))
            })?,
            "apogee_percent": spread(&|flight| {
                percent(flight, parts(&flight[own]["moved"], "apogee_height")?[0])
            })?,
        }),
    );
    Ok(Value::Object(out))
}

/// The whole reading: each error's, whether every flight on RocketPy's normal force is inside every
/// bar, and whether every one that isn't is traced.
fn reading(flights: &[Value]) -> Result<Value, String> {
    let mut out = serde_json::Map::new();
    let (mut held, mut traced) = (!flights.is_empty(), !flights.is_empty());
    for error in BuildError::ALL {
        let of: Vec<&Value> = flights
            .iter()
            .filter(|flight| flight["error"] == error.key())
            .collect();
        if of.is_empty() {
            return Err(format!("no flight with {}", error.key()));
        }
        let part = reading_of(&of)?;
        let recorded = &part[FORCES[0].0];
        held &= recorded["inside_every_bar"] == recorded["flights"];
        traced &= list(recorded, "past")?
            .iter()
            .all(|miss| miss["traced"] == true);
        out.insert(error.key().to_owned(), part);
    }
    out.insert("held_on_the_recorded_normal_force".to_owned(), json!(held));
    out.insert(
        "every_miss_on_the_recorded_normal_force_traced".to_owned(),
        json!(traced),
    );
    Ok(Value::Object(out))
}

/// Flies every flight and builds the report. Needs only committed files.
pub fn generate(root: &Path) -> Result<Value, String> {
    let bytes = fs::read(root.join(REFERENCE)).map_err(|e| format!("{REFERENCE}: {e}"))?;
    let reference: Value =
        serde_json::from_slice(&bytes).map_err(|e| format!("{REFERENCE}: {e}"))?;
    let mut flights = Vec::new();
    let mut slopes = Vec::new();
    for case in list(&reference, "cases")? {
        let name = text(case, "name")?;
        let mut drawn = Vec::new();
        for (_, force) in FORCES {
            let flown = fly(root, &reference, case, None, (force, FinSlope::Own))
                .map_err(|e| e.to_string())?;
            drawn.push(Figures::ours(&flown));
        }
        for error in BuildError::ALL {
            // The record measures a canted fin from the fins flown one by one, all straight.
            let (rocketpy, apogee_m) = rocketpy_move(case, error.key())?;
            let mut flight = json!({
                "case": name,
                "error": error.key(),
                "rocketpy_apogee_agl_m": apogee_m,
                "hpr_apogee_agl_m": drawn[1].apogee_m,
                "rocketpy": rocketpy,
            });
            for ((key, force), drawn) in FORCES.into_iter().zip(&drawn) {
                flight[key] = hpr_row(
                    root,
                    (&reference, case),
                    (error, force, FinSlope::Own),
                    (drawn, &rocketpy, apogee_m),
                )?;
            }
            if let Some(key) = traced_against(error) {
                let (rocketpy, apogee_m) = rocketpy_move(case, key)?;
                flight["traced"] = hpr_row(
                    root,
                    (&reference, case),
                    (error, FORCES[0].1, FinSlope::Recorded),
                    (&drawn[0], &rocketpy, apogee_m),
                )?;
                flight["traced"]["rocketpy"] = rocketpy;
            }
            flights.push(flight);
        }
        slopes.push(json!({
            "case": name,
            "fins": incidence_slopes(root, case).map_err(|e| e.to_string())?,
        }));
    }
    let reading = reading(&flights)?;
    Ok(json!({
        "generator": "cargo xtask asymmetries",
        "evaluation": "what a small build error moves in HPR Sim against RocketPy: each rocket of \
                       the reference flown in HPR Sim as drawn and with one error at a time, on \
                       RocketPy's normal force as the reference records it and on HPR Sim's own; \
                       moved is the flight with the error less the one without, each code's own, \
                       and differences are HPR Sim's moves less RocketPy's, as vectors, each \
                       beside its bar; traced is the same with two known differences taken \
                       away, HPR Sim on RocketPy's force slope for a turned fin and RocketPy's \
                       spin damped by Barrowman's integral along the span and his factor for \
                       the body",
        "reference": {
            "file": REFERENCE,
            "sha256": sha256(&bytes),
            "oracle": text(&reference, "oracle")?,
            "sizes": reference["sizes"],
        },
        "bar": {
            "fraction_of_rocketpys_move": MOVE_FRACTION,
            "floor_percent_of_apogee": MOVE_FLOOR_PERCENT,
            "judged_on": FORCES[0].0,
        },
        "flights": flights,
        "one_fin_slope_over_rocketpys": slopes,
        "reading": reading,
    }))
}

/// `least to most` of a spread with its middle first.
fn range(spread: &Value, decimals: usize, unit: &str) -> Result<String, String> {
    let shown = |key: &str| number(spread, key).map(|value| fixed(value, decimals));
    Ok(format!(
        "{}{unit} ({} to {}{unit})",
        shown("median")?,
        shown("least")?,
        shown("most")?
    ))
}

/// What an error moves in HPR Sim on its own normal force, as the report and the guide's page show
/// it: the path's turn at burnout, the landing point's move as a share of the apogee and the
/// apogee's change.
fn moves(reading: &Value, error: BuildError) -> Result<[String; 3], String> {
    let moves = &reading[error.key()]["moves_on_its_own_normal_force"];
    Ok([
        range(&moves["burnout_turn_deg"], 2, "°")?,
        range(&moves["landing_percent_of_apogee"], 1, "%")?,
        range(&moves["apogee_percent"], 2, "%")?,
    ])
}

/// The landing's largest difference from RocketPy's on one normal force, percent of the move.
fn landing_share(part: &Value) -> Result<String, String> {
    let percent = number(part, "largest_landing_difference_percent_of_the_move")?;
    Ok(format!("{}%", fixed(percent, 1)))
}

/// The report as a page.
fn markdown(report: &Value) -> Result<String, String> {
    let mut page = String::new();
    let reading = &report["reading"];
    let flights = list(report, "flights")?;
    let push = |page: &mut String, line: &str| {
        page.push_str(line);
        page.push('\n');
    };
    push(&mut page, "# What a rocket built a little off flies\n");
    push(
        &mut page,
        "Written by `cargo xtask asymmetries`; do not edit. What it measures and how far to trust \
         it: [a rocket built a little off](../../docs/physics/asymmetries.md).\n",
    );
    let count = |force: &str| -> Result<(f64, f64), String> {
        let (mut inside, mut all) = (0.0, 0.0);
        for error in BuildError::ALL {
            let part = &reading[error.key()][force];
            inside += number(part, "inside_every_bar")?;
            all += number(part, "flights")?;
        }
        Ok((inside, all))
    };
    let (inside, all) = count(FORCES[0].0)?;
    let (own_inside, own_all) = count(FORCES[1].0)?;
    let _ = writeln!(
        page,
        "On RocketPy's normal force, {inside} of {all} flights are inside every bar. On HPR Sim's \
         own normal force, which is reported and not held, {own_inside} of {own_all} are.\n"
    );
    let _ = writeln!(
        page,
        "The bar on each move is {}% of RocketPy's move, or {}% of the apogee where that is \
         larger. It was set before HPR Sim flew any of these flights.\n",
        100.0 * MOVE_FRACTION,
        MOVE_FLOOR_PERCENT
    );
    push(&mut page, &misses(reading)?);
    push(&mut page, "## What each error moves\n");
    push(
        &mut page,
        "In HPR Sim, on its own normal force, over the thirteen rockets: the middle one, and the \
         least to the most.\n",
    );
    push(
        &mut page,
        "| error | turn of the path at burnout | landing point's move, share of the apogee | landing point's move | apogee's change |",
    );
    push(&mut page, "|---|---|---|---|---|");
    for error in BuildError::ALL {
        let [turn, share, apogee] = moves(reading, error)?;
        let landing = &reading[error.key()]["moves_on_its_own_normal_force"]["landing_m"];
        let landing = range(landing, 0, " m")?;
        let _ = writeln!(
            page,
            "| {} | {turn} | {share} | {landing} | {apogee} |",
            words(error)
        );
    }
    push(&mut page, "\n## Against RocketPy\n");
    push(
        &mut page,
        "The largest difference from RocketPy's move, as a share of its bar, over the thirteen \
         rockets. The last column is the landing's, as a share of the move and not of the bar.\n",
    );
    let _ = writeln!(
        page,
        "| error | normal force | flights inside every bar | {} | landing point, share of the move |",
        MOVES
            .map(|(_, words)| format!("{words}, share of its bar"))
            .join(" | ")
    );
    push(&mut page, "|---|---|---:|---:|---:|---:|---:|");
    for error in BuildError::ALL {
        for (key, _) in FORCES {
            let part = &reading[error.key()][key];
            let mut cells = String::new();
            for (name, _) in MOVES {
                let share = number(&part["largest_share_of_the_bar"], name)?;
                let shown = fixed(share, 2);
                let _ = write!(
                    cells,
                    " {} |",
                    if share > 1.0 {
                        format!("**{shown}**")
                    } else {
                        shown
                    }
                );
            }
            let _ = writeln!(
                page,
                "| {} | {} | {} of {} |{cells} {} |",
                words(error),
                if key == FORCES[0].0 {
                    "RocketPy's"
                } else {
                    "HPR Sim's own"
                },
                number(part, "inside_every_bar")?,
                number(part, "flights")?,
                landing_share(part)?
            );
        }
    }
    push(&mut page, "\n## What the bars can tell\n");
    let _ = writeln!(
        page,
        "Where {MOVE_FLOOR_PERCENT}% of the apogee sets the bar, it is looser than {}% of the move. \
         Where RocketPy's move is smaller than that share, leaving the error out would pass. Each \
         count is of the thirteen rockets.\n",
        100.0 * MOVE_FRACTION
    );
    let _ = writeln!(
        page,
        "| error | {} |",
        MOVES
            .map(|(_, words)| format!(
                "{words}: bars the apogee's share sets | {words}: moves smaller than it"
            ))
            .join(" | ")
    );
    push(&mut page, "|---|---:|---:|---:|---:|---:|---:|");
    for error in BuildError::ALL {
        let part = &reading[error.key()];
        let mut row = format!("| {} |", words(error));
        for (name, _) in MOVES {
            let _ = write!(
                row,
                " {} | {} |",
                number(&part["bars_the_apogees_share_sets"], name)?,
                number(&part["rocketpy_moves_below_the_apogees_share"], name)?
            );
        }
        push(&mut page, &row);
    }
    push(&mut page, "\n## Every flight\n");
    push(
        &mut page,
        "Each move is RocketPy's, then HPR Sim's on RocketPy's normal force, then HPR Sim's on its \
         own. A point's move is east, north. A move past its bar is in bold; only the middle \
         figure is held to it.\n",
    );
    for error in BuildError::ALL {
        let _ = writeln!(page, "### {}\n", capitalized(words(error)));
        push(
            &mut page,
            "| rocket | apogee height, m | apogee point, m | landing point, m | turn at burnout, ° | roll rate at burnout, rad/s |",
        );
        push(&mut page, "|---|---|---|---|---|---|");
        for flight in flights
            .iter()
            .filter(|flight| flight["error"] == error.key())
        {
            let mut row = format!("| {} |", text(flight, "case")?);
            for (name, _) in MOVES {
                let mut cells = Vec::new();
                for key in ["rocketpy", FORCES[0].0, FORCES[1].0] {
                    let theirs = key == "rocketpy";
                    let moved = if theirs {
                        &flight[key]
                    } else {
                        &flight[key]["moved"]
                    };
                    let [first, second] = parts(moved, name)?;
                    let shown = if moved[format!("{name}_m")].is_array() {
                        format!("{}, {}", signed(first, 1), signed(second, 1))
                    } else {
                        signed(first, 1)
                    };
                    let past = !theirs
                        && list(&flight[key]["differences"], "past")?
                            .iter()
                            .any(|past| past == name);
                    cells.push(if past { format!("**{shown}**") } else { shown });
                }
                let _ = write!(row, " {} |", cells.join("; "));
            }
            for (name, decimals) in [("burnout_turn_deg", 2), ("burnout_roll_rate_rad_s", 2)] {
                let shown = [
                    number(&flight["rocketpy"], name)?,
                    number(&flight[FORCES[0].0]["moved"], name)?,
                    number(&flight[FORCES[1].0]["moved"], name)?,
                ]
                .map(|value| fixed(value, decimals));
                let _ = write!(row, " {} |", shown.join("; "));
            }
            push(&mut page, &row);
        }
        page.push('\n');
    }
    push(&mut page, "## One fin's force\n");
    push(
        &mut page,
        "HPR Sim's force from a fin's own angle over RocketPy's, at the same Mach number: the least \
         and the most over each range.\n",
    );
    push(
        &mut page,
        "| rocket | up to Mach 0.8 (ratio) | Mach 0.8 to 1.2 (ratio) | Mach 1.2 to 3 (ratio) |",
    );
    push(&mut page, "|---|---|---|---|");
    for case in list(report, "one_fin_slope_over_rocketpys")? {
        let mut row = format!("| {} |", text(case, "case")?);
        for band in ["subsonic", "transonic", "supersonic"] {
            let band = &case["fins"][band];
            let _ = write!(
                row,
                " {} to {} |",
                fixed(number(band, "least")?, 3),
                fixed(number(band, "most")?, 3)
            );
        }
        push(&mut page, &row);
    }
    Ok(page)
}

/// The words on the moves past a bar on RocketPy's normal force, and what they are traced to.
fn misses(reading: &Value) -> Result<String, String> {
    let mut rows = String::new();
    let (mut all, mut traced) = (0, 0);
    for error in BuildError::ALL {
        for miss in list(&reading[error.key()][FORCES[0].0], "past")? {
            all += 1;
            let is_traced = miss["traced"] == true;
            traced += usize::from(is_traced);
            let name = text(miss, "move")?;
            let shown = MOVES
                .into_iter()
                .find(|(key, _)| *key == name)
                .map_or(name, |(_, words)| words);
            let _ = writeln!(
                rows,
                "| {} | {} | {} | {} |",
                text(miss, "case")?,
                words(error),
                shown,
                if is_traced { "yes" } else { "**no**" }
            );
        }
    }
    if all == 0 {
        return Ok("No move is past its bar.\n".to_owned());
    }
    let again = replays(reading)?;
    Ok(format!(
        "**Past a bar: {all} moves, {traced} of them traced.** A turned fin differs between the two \
         codes in two known ways:\n\n\
         - **Its push.** RocketPy's normal force is the drawn rocket's. A turned fin still pushes with \
         HPR Sim's own slope, which is not RocketPy's on a fin with an airfoil or near the speed of \
         sound ([one fin's force](#one-fins-force)).\n\
         - **Its spin.** RocketPy flies a rocket's fins one by one to turn one of them. Such a fin \
         damps a spin at one point, not along its span, and takes the body's factor for a cant's push, \
         not the larger one Barrowman gives a spin. So the rocket spins faster than Barrowman's damping \
         lets it, and the push is spread round sooner.\n\n\
         Each is flown again with both differences taken away: HPR Sim on RocketPy's slope for the \
         fin, against RocketPy with Barrowman's damping where one fin is turned. Fins turned all to \
         one side don't spin the rocket, so there RocketPy's flight is the same one. A miss is traced when that pair is inside \
         every bar. {again}\n\n\
         | rocket | error | move past its bar | traced |\n|---|---|---|---|\n{rows}"
    ))
}

/// How every pair with the known differences taken away fares, a miss's or not.
fn replays(reading: &Value) -> Result<String, String> {
    let (mut pairs, mut inside, mut largest) = (0.0, 0.0, 0.0_f64);
    let (mut least, mut most) = (f64::INFINITY, f64::NEG_INFINITY);
    for error in BuildError::ALL {
        let part = &reading[error.key()]["traced"];
        if part.is_null() {
            continue;
        }
        pairs += number(part, "flights")?;
        inside += number(part, "inside_every_bar")?;
        for (name, _) in MOVES {
            largest = largest.max(number(&part["largest_share_of_the_bar"], name)?);
        }
        let [low, high] = parts(part, "apogee_height_left")?;
        (least, most) = (least.min(low), most.max(high));
    }
    let side = if most < 0.0 {
        ", always lower in HPR Sim, and why isn't known"
    } else {
        ""
    };
    Ok(format!(
        "Of all {pairs} such pairs, a miss's or not, {inside} are inside every bar, and the largest \
         difference is {} of its bar. What is left isn't nothing. HPR Sim's change in the apogee's \
         height less RocketPy's is {} to {} m{side}.",
        fixed(largest, 2),
        fixed(least, 2),
        fixed(most, 2)
    ))
}

/// `text` with its first letter a capital.
fn capitalized(text: &str) -> String {
    let mut chars = text.chars();
    chars.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(chars).collect()
    })
}

pub fn run(args: &[String]) -> Result<(), String> {
    let check = match args {
        [] => false,
        [flag] if flag == "--check" => true,
        _ => return Err(format!("usage:\n{USAGE}")),
    };
    let root = crate::designs::root()?;
    let fresh = generate(&root)?;
    let (path, page_path) = (root.join(REPORT), root.join(REPORT_MD));
    if check {
        let committed = fs::read_to_string(&path).map_err(|e| format!("{REPORT}: {e}"))?;
        let committed: Value =
            serde_json::from_str(&committed).map_err(|e| format!("{REPORT}: {e}"))?;
        if let Some(difference) = differs(&committed, &fresh, "") {
            return Err(format!(
                "{REPORT} is not this run's: run `cargo xtask asymmetries` and commit it: \
                 {difference}"
            ));
        }
        let page = fs::read_to_string(&page_path).map_err(|e| format!("{REPORT_MD}: {e}"))?;
        if page != markdown(&committed)? {
            return Err(format!(
                "{REPORT_MD} is not {REPORT}'s page: run `cargo xtask asymmetries` and commit it"
            ));
        }
        // The verdict is read from the flights flown now, not from the committed words.
        let read = reading(list(&fresh, "flights")?)?;
        if read["every_miss_on_the_recorded_normal_force_traced"] != true {
            return Err(format!(
                "{REPORT}: a move on RocketPy's normal force is past its bar, and not traced"
            ));
        }
        println!(
            "{REPORT} is current; every move on RocketPy's normal force is inside its bar{}",
            if read["held_on_the_recorded_normal_force"] == true {
                ""
            } else {
                " or traced"
            }
        );
        return Ok(());
    }
    let text = serde_json::to_string_pretty(&fresh).map_err(|e| e.to_string())? + "\n";
    fs::write(&path, text).map_err(|e| format!("{REPORT}: {e}"))?;
    fs::write(&page_path, markdown(&fresh)?).map_err(|e| format!("{REPORT_MD}: {e}"))?;
    println!("wrote {REPORT} and {REPORT_MD}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(path: &str) -> String {
        let root = crate::designs::root().unwrap();
        // Git may check a file out with other line ends on Windows.
        fs::read_to_string(root.join(path))
            .unwrap()
            .replace("\r\n", "\n")
    }

    fn committed() -> Value {
        serde_json::from_str(&read(REPORT)).unwrap()
    }

    #[test]
    fn the_committed_page_is_the_reports() {
        assert_eq!(read(REPORT_MD), markdown(&committed()).unwrap());
    }

    /// The guide's page shows the report's own figures: its table of what each error moves, how many
    /// flights are inside every bar, with each error, and the misses.
    #[test]
    fn the_guides_page_is_the_reports() {
        let report = committed();
        let reading = &report["reading"];
        // Joined as a reader reads it, whatever line a sentence breaks on.
        let page = read("docs/physics/asymmetries.md")
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        let (mut inside, mut all, mut misses) = (0.0, 0.0, 0);
        for error in BuildError::ALL {
            let [turn, share, apogee] = moves(reading, error).unwrap();
            let row = format!("| {} | {turn} | {share} | {apogee} |", words(error))
                // The guide writes a true minus sign.
                .replace(" -", " −")
                .replace("(-", "(−");
            assert!(page.contains(&row), "the page hasn't the row {row}");
            let recorded = &reading[error.key()][FORCES[0].0];
            let (in_bar, of) = (
                number(recorded, "inside_every_bar").unwrap(),
                number(recorded, "flights").unwrap(),
            );
            let count = format!(
                "| {} | {in_bar} of {of} | {} | {} |",
                words(error),
                landing_share(recorded).unwrap(),
                landing_share(&reading[error.key()][FORCES[1].0]).unwrap()
            );
            assert!(page.contains(&count), "the page hasn't the count {count}");
            inside += in_bar;
            all += of;
            misses += list(recorded, "past").unwrap().len();
        }
        for said in [
            format!("{inside} of the {all} flights are inside every bar"),
            format!("The other {} flights are past {misses} bars", all - inside),
        ] {
            assert!(page.contains(&said), "the page doesn't say: {said}");
        }
    }

    /// The reference's bytes are what the flights were flown against: a regenerated reference
    /// with this report left as it was fails here, on every platform.
    #[test]
    fn the_committed_report_is_of_the_committed_reference() {
        assert_eq!(
            committed()["reference"]["sha256"],
            sha256(read(REFERENCE).as_bytes()),
            "{REPORT} is of another {REFERENCE}: run `cargo xtask asymmetries`"
        );
    }

    /// Nothing in the report's reading is its own word: RocketPy's moves come again from the
    /// record, each difference and what is past its bar from the two codes' moves, and the
    /// reading from the flights.
    #[test]
    fn every_difference_and_the_reading_follow_from_the_flights() {
        let report = committed();
        let reference: Value = serde_json::from_str(&read(REFERENCE)).unwrap();
        let cases = list(&reference, "cases").unwrap();
        let flights = list(&report, "flights").unwrap();
        assert_eq!(cases.len(), 13);
        assert_eq!(flights.len(), cases.len() * BuildError::ALL.len());
        for flight in flights {
            let (name, error) = (&flight["case"], text(flight, "error").unwrap());
            let case = cases.iter().find(|case| case["name"] == *name).unwrap();
            let mut pairs: Vec<_> = FORCES
                .iter()
                .map(|(key, _)| (error, &flight["rocketpy"], &flight[*key]))
                .collect();
            let which = BuildError::ALL.into_iter().find(|e| e.key() == error);
            let against = traced_against(which.unwrap());
            assert_eq!(flight["traced"].is_null(), against.is_none(), "{name}");
            if let Some(key) = against {
                pairs.push((key, &flight["traced"]["rocketpy"], &flight["traced"]));
            }
            for (key, said_theirs, row) in pairs {
                let (theirs, apogee_m) = rocketpy_move(case, key).unwrap();
                assert!(differs(said_theirs, &theirs, "").is_none(), "{name} {key}");
                let again = differences(&row["moved"], &theirs, apogee_m).unwrap();
                let said = &row["differences"];
                assert!(differs(said, &again, "").is_none(), "{name} {key}");
                assert_eq!(said["past"], again["past"], "{name} {key}");
            }
        }
        let again = reading(flights).unwrap();
        assert!(differs(&report["reading"], &again, "").is_none());
    }

    fn a_move(height: f64, point: [f64; 2]) -> Value {
        json!({
            "apogee_height_m": height,
            "apogee_point_m": point,
            "landing_point_m": [2.0 * point[0], 2.0 * point[1]],
        })
    }

    fn past(ours: &Value, theirs: &Value) -> Vec<String> {
        let differences = differences(ours, theirs, 1000.0).unwrap();
        list(&differences, "past")
            .unwrap()
            .iter()
            .map(|name| name.as_str().unwrap().to_owned())
            .collect()
    }

    /// The bar is 5% of RocketPy's move, or 0.1% of the apogee where that is larger, on the
    /// distance between the two moves: one of the right size the wrong way is past it, and so is
    /// a figure that isn't a number.
    #[test]
    fn the_bar_is_the_larger_of_a_share_of_the_move_and_of_the_apogee() {
        let theirs = a_move(-0.5, [30.0, 40.0]);
        assert!(past(&theirs, &theirs).is_empty());
        // 5% of 50 m is 2.5 m; of the landing's 100 m, 5 m; the height's floor is 1 m.
        assert!(past(&a_move(-1.49, [31.4, 41.9]), &theirs).is_empty());
        assert_eq!(
            past(&a_move(-1.51, [30.0, 40.0]), &theirs),
            ["apogee_height"]
        );
        assert_eq!(
            past(&a_move(-0.5, [31.6, 42.1]), &theirs),
            ["apogee_point", "landing_point"]
        );
        // As far, another way.
        assert_eq!(
            past(&a_move(-0.5, [40.0, 30.0]), &theirs),
            ["apogee_point", "landing_point"]
        );
        assert_eq!(
            past(&a_move(-0.5, [-30.0, -40.0]), &theirs),
            ["apogee_point", "landing_point"]
        );
        // Not flown at all: no move where RocketPy's has one.
        assert_eq!(
            past(&a_move(0.0, [0.0, 0.0]), &theirs),
            ["apogee_point", "landing_point"]
        );
        assert!(differences(&a_move(f64::NAN, [30.0, 40.0]), &theirs, 1000.0).is_err());
    }

    /// One flight past one bar, and the reading doesn't hold. The miss is traced only when the flight
    /// with the known differences taken away is inside every bar, and it is a miss still. A rocket's
    /// error left out is an error, not a smaller count.
    #[test]
    fn one_flight_past_its_bar_fails_the_reading() {
        let theirs = a_move(-0.5, [30.0, 40.0]);
        let flight = |error: BuildError, ours: &Value| {
            let mut ours = ours.clone();
            ours["burnout_turn_deg"] = json!(1.0);
            let row = json!({
                "moved": ours,
                "differences": differences(&ours, &theirs, 1000.0).unwrap(),
            });
            json!({
                "case": "a", "error": error.key(), "hpr_apogee_agl_m": 1000.0,
                "rocketpy_apogee_agl_m": 1000.0, "rocketpy": theirs,
                "recorded_normal_force": row, "own_normal_force": row,
            })
        };
        let mut flights: Vec<Value> = BuildError::ALL
            .into_iter()
            .map(|error| flight(error, &theirs))
            .collect();
        let held = |flights: &[Value]| {
            reading(flights).unwrap()["held_on_the_recorded_normal_force"].clone()
        };
        let traced = |flights: &[Value]| {
            reading(flights).unwrap()["every_miss_on_the_recorded_normal_force_traced"].clone()
        };
        assert_eq!(
            (held(&flights), traced(&flights)),
            (json!(true), json!(true))
        );
        let missed = a_move(-0.5, [0.0, 0.0]);
        flights.push(flight(BuildError::OneFin, &missed));
        assert_eq!(
            (held(&flights), traced(&flights)),
            (json!(false), json!(false))
        );
        let against = |theirs: &Value| {
            json!({
                "moved": missed, "rocketpy": theirs,
                "differences": differences(&missed, theirs, 1000.0).unwrap(),
            })
        };
        for (like_for_like, is_traced) in [(against(&missed), true), (against(&theirs), false)] {
            let mut again = flights.clone();
            again.last_mut().unwrap()["traced"] = like_for_like;
            assert_eq!(held(&again), false);
            assert_eq!(traced(&again), is_traced);
            let page = misses(&reading(&again).unwrap()).unwrap();
            assert_eq!(page.contains("**no**"), !is_traced, "{page}");
        }
        // Every flight flown again counts, not the misses' alone: here the miss is traced, and a
        // flight inside its bars is past them once the known differences are taken away.
        let mut again = flights.clone();
        again.last_mut().unwrap()["traced"] = against(&missed);
        let fin = again.iter_mut().find(|flight| flight["error"] == "one_fin");
        fin.unwrap()["traced"] = against(&theirs);
        assert_eq!(traced(&again), true);
        let read = reading(&again).unwrap();
        let pairs = &read["one_fin"]["traced"];
        assert_eq!(pairs["flights"], 2);
        assert_eq!(pairs["inside_every_bar"], 1);
        // The landing, 100 m off against 5 m; the apogee's point is 50 m off against 2.5 m.
        let share = &pairs["largest_share_of_the_bar"]["landing_point"];
        assert!((share.as_f64().unwrap() - 20.0).abs() < 1e-9, "{share}");
        let said = "Of all 2 such pairs, a miss's or not, 1 are inside every bar, and the largest \
                    difference is 20.00 of its bar. What is left isn't nothing. HPR Sim's change in \
                    the apogee's height less RocketPy's is 0.00 to 0.00 m.";
        assert_eq!(replays(&read).unwrap(), said);
        // Lower on both, it says so, and by how much.
        for (flight, height) in again.iter_mut().rev().take(2).zip([-0.75, -1.5]) {
            flight["traced"] = against(&theirs);
            flight["traced"]["moved"]["apogee_height_m"] = json!(height);
        }
        let said = replays(&reading(&again).unwrap()).unwrap();
        assert!(
            said.ends_with("is -1.00 to -0.25 m, always lower in HPR Sim, and why isn't known."),
            "{said}"
        );
        assert!(reading(&flights).unwrap()["one_fin"]["traced"].is_null());
        let read = reading(&flights).unwrap();
        // RocketPy's moves are 0.5 m, 50 m and 100 m, against 1 m of the 1000 m apogee.
        assert_eq!(
            read["one_fin"]["bars_the_apogees_share_sets"],
            json!({ "apogee_height": 2, "apogee_point": 0, "landing_point": 0 })
        );
        assert_eq!(
            read["one_fin"]["rocketpy_moves_below_the_apogees_share"],
            json!({ "apogee_height": 2, "apogee_point": 0, "landing_point": 0 })
        );
        let fin = &read["one_fin"]["recorded_normal_force"];
        assert_eq!(
            (&fin["flights"], &fin["inside_every_bar"]),
            (&json!(2), &json!(1))
        );
        assert_eq!(fin["past"][1]["move"], "landing_point");
        assert!(reading(&flights[1..]).is_err());
        assert!(reading(&[]).is_err());
    }
}
