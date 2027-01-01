//! What large angles of attack cost a flight in a crosswind, and how near HPR Sim's normal force
//! is to finned rockets measured there (M1.14e), written by `cargo xtask large-angles` to
//! `validation/reports/large-angles.json` and `.md`.
//!
//! - **The flights** are the tip-off reference's ([`crate::tip_off_model`]): thirteen example
//!   designs in still air and in a crosswind of 8.94 m/s, the 20 mph the safety codes stop at.
//!   Each is flown with its tip-off phase on HPR Sim's own normal force: with the fins' curve
//!   through their stall, with the small-angle slope times `sin α` it replaced, and with the
//!   body's lift at the least and the most that bodies alone measured in tunnels need.
//! - **The cost** of a change to the normal force is how far it moves the apogee and the landing
//!   point, as a vector, in percent of the apogee. The roadmap's bar is 1%: past it, a model.
//! - **The tunnel** scores both normal forces on seven models
//!   ([`hpr_validate::large_angles::TUNNEL`]).
//! - **The first second:** how long each flight meets the air above 5°, 10° and 15° after its
//!   last guide leaves, against the second the high-angle flag allows
//!   ([`hpr_sim::envelope::HIGH_ANGLE_GRACE_S`]).

use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use hpr_aero::{BodyLift, FinsAtAngle};
use hpr_sim::envelope::{HIGH_ANGLE_GRACE_S, HIGH_ANGLE_OF_ATTACK_RAD};
use hpr_validate::large_angles::{
    Band, MARGIN_CALIBERS, STEEP_DEG, TUNNEL, WATCHED_S, bands, fly, read_tunnel, tunnel,
};
use hpr_validate::tip_off::{Flown, OwnForce};
use serde_json::{Value, json};

use crate::tip_off::{at_most, fixed, list, number, signed, text};
use crate::tip_off_model::{differs, sha256};

pub const USAGE: &str = "\
  large-angles [--check]   Fly the thirteen designs of validation/reports/tip-off.json in still
                           air and in a 20 mph crosswind on HPR Sim's normal force at large
                           angles and on the small-angle rule it replaced, score both against
                           finned rockets in wind tunnels, and write
                           validation/reports/large-angles.json and .md. --check fails if the
                           committed report is not this run's instead of writing.";

const FLIGHTS: &str = "validation/reports/tip-off.json";
const REPORT: &str = "validation/reports/large-angles.json";
const REPORT_MD: &str = "validation/reports/large-angles.md";

/// A normal force that moves an apogee or a landing point by more than this, percent of the
/// apogee, is called for: the roadmap's bar for this milestone.
const BAR_PERCENT: f64 = 1.0;

/// The body-lift coefficients `K` the body alone is bracketed with: the least and the most that
/// bodies measured in wind tunnels at Mach 0.12 to 0.6 need past the angles a crosswind gives
/// (`docs/research/body-lift-below-critical-crossflow.md`).
const BODY_K: [f64; 2] = [0.25, 1.15];

/// The normal force before this model: the fins' small-angle slope times `sin α`.
const SLOPE: OwnForce = OwnForce {
    fins_at_angle: FinsAtAngle::SinAlpha,
    body_lift: BodyLift::JORGENSEN,
};

/// The normal forces a flight is flown on besides the shipped one, by the report's key.
fn others() -> [(&'static str, OwnForce); 3] {
    let body = |k| OwnForce {
        body_lift: BodyLift::Galejs { k },
        ..OwnForce::SHIPPED
    };
    [
        ("fins_by_slope", SLOPE),
        ("least_body_lift", body(BODY_K[0])),
        ("most_body_lift", body(BODY_K[1])),
    ]
}

/// How far `to` is from `from`, in percent of the shipped flight's apogee.
fn moved(from: &Flown, to: &Flown, apogee_m: f64) -> Value {
    let percent = |m: f64| 100.0 * m / apogee_m;
    let (east, north) = (
        to.landing_east_m - from.landing_east_m,
        to.landing_north_m - from.landing_north_m,
    );
    json!({
        "apogee_percent": percent(to.apogee_agl_m - from.apogee_agl_m),
        "landing_percent": percent(east.hypot(north)),
        "landing_range_percent": percent(
            to.landing_east_m.hypot(to.landing_north_m)
                - from.landing_east_m.hypot(from.landing_north_m),
        ),
    })
}

/// One design and wind, on every normal force.
fn flight(root: &Path, case: &Value, wind: &Value, cd0: &Value) -> Result<Value, String> {
    let fly = |own| fly(root, case, wind, cd0, own).map_err(|e| e.to_string());
    let (shipped, steep) = fly(OwnForce::SHIPPED)?;
    let mut row = json!({
        "case": text(case, "name")?,
        "wind": text(wind, "wind")?,
        "apogee_agl_m": shipped.apogee_agl_m,
        "landing_east_m": shipped.landing_east_m,
        "landing_north_m": shipped.landing_north_m,
        "largest_angle_deg": steep.largest_deg,
        "last_above_s": steep.last_above_s,
    });
    for (key, own) in others() {
        let (flown, steep) = fly(own)?;
        // The model's cost runs from the old force to the new; a body's from the new to it.
        let change = if key == "fins_by_slope" {
            moved(&flown, &shipped, shipped.apogee_agl_m)
        } else {
            moved(&shipped, &flown, shipped.apogee_agl_m)
        };
        row[key] = json!({
            "moved": change,
            "largest_angle_deg": steep.largest_deg,
            "last_above_s": steep.last_above_s,
        });
    }
    Ok(row)
}

/// The tunnel models' errors by band of angle, on the old normal force, the shipped one and the
/// shipped one with the least body lift.
fn tunnel_rows(root: &Path) -> Result<Vec<Value>, String> {
    let reference = read_tunnel(root).map_err(|e| e.to_string())?;
    let mut rows = Vec::new();
    for model in &reference.models {
        let scored = |own| {
            tunnel(root, model, own)
                .map(|errors| bands(&errors))
                .map_err(|e| e.to_string())
        };
        let least = OwnForce {
            body_lift: BodyLift::Galejs { k: BODY_K[0] },
            ..OwnForce::SHIPPED
        };
        let forces = scored(SLOPE)?
            .into_iter()
            .zip(scored(OwnForce::SHIPPED)?)
            .zip(scored(least)?);
        for ((before, after), least) in forces {
            let figures = |band: &Band| {
                json!({
                    "c_n_percent": band.c_n_percent,
                    "cp_calibers": band.cp_calibers,
                    "cp_points_aft": band.cp_points_aft,
                    "cp_farthest_aft_calibers": band.cp_farthest_aft_calibers,
                    "moment_percent": band.moment_percent,
                })
            };
            rows.push(json!({
                "model": model.id,
                "from_deg": after.from_deg,
                "to_deg": after.to_deg,
                "points": after.points,
                "fins_by_slope": figures(&before),
                "shipped": figures(&after),
                "least_body_lift": figures(&least),
            }));
        }
    }
    Ok(rows)
}

/// Each crosswind flight's figure at `path`, with its design.
fn crosswind<'a>(flights: &'a [Value], path: &str) -> Result<Vec<(f64, &'a str)>, String> {
    flights
        .iter()
        .filter(|flight| flight["wind"] == "crosswind")
        .map(|flight| {
            let value = flight
                .pointer(path)
                .and_then(Value::as_f64)
                .ok_or_else(|| format!("no number at {path} in {flight}"))?;
            Ok((value, text(flight, "case")?))
        })
        .collect()
}

/// The figure farthest from zero, with its design.
fn largest(rows: &[(f64, &str)]) -> Result<Value, String> {
    let (value, case) = rows
        .iter()
        .max_by(|a, b| a.0.abs().total_cmp(&b.0.abs()))
        .ok_or("no crosswind flight")?;
    Ok(json!({ "value": value, "case": case }))
}

/// What the flights say: the largest moves, how many are past the bar, and the longest a flight
/// stays steep.
fn reading(flights: &[Value]) -> Result<Value, String> {
    let mut costs = serde_json::Map::new();
    for (key, _) in others() {
        let apogee = crosswind(flights, &format!("/{key}/moved/apogee_percent"))?;
        let landing = crosswind(flights, &format!("/{key}/moved/landing_percent"))?;
        let past = |rows: &[(f64, &str)]| rows.iter().filter(|r| r.0.abs() > BAR_PERCENT).count();
        costs.insert(
            key.to_owned(),
            json!({
                "largest_apogee_move": largest(&apogee)?,
                "apogees_past_the_bar": past(&apogee),
                "apogees_higher": apogee.iter().filter(|row| row.0 > 0.0).count(),
                "largest_landing_move": largest(&landing)?,
                "landings_past_the_bar": past(&landing),
            }),
        );
    }
    let mut steep = Vec::new();
    for (index, above_deg) in STEEP_DEG.iter().enumerate() {
        // Over the shipped force and then every other too: the flag's grace must hold on each.
        let mut rows = crosswind(flights, &format!("/last_above_s/{index}"))?;
        let shipped = largest(&rows)?;
        let steep_flights = rows.iter().filter(|row| row.0 > 0.0).count();
        for (key, _) in others() {
            rows.extend(crosswind(flights, &format!("/{key}/last_above_s/{index}"))?);
        }
        steep.push(json!({
            "above_deg": above_deg,
            "flights": steep_flights,
            "longest_s": shipped,
            "longest_on_any_force_s": largest(&rows)?,
        }));
    }
    Ok(json!({
        "crosswind_flights": crosswind(flights, "/apogee_agl_m")?.len(),
        "costs": costs,
        "steep": steep,
        "largest_angle_deg": largest(&crosswind(flights, "/largest_angle_deg")?)?,
    }))
}

fn generate(root: &Path) -> Result<Value, String> {
    // Git may check a file out with other line ends on Windows; the hash is of the committed
    // bytes.
    let reference = |file: &str| -> Result<(String, String), String> {
        let text = fs::read_to_string(root.join(file)).map_err(|e| format!("{file}: {e}"))?;
        let text = text.replace("\r\n", "\n");
        Ok((sha256(text.as_bytes()), text))
    };
    let (flights_sha256, flown) = reference(FLIGHTS)?;
    let flown: Value = serde_json::from_str(&flown).map_err(|e| format!("{FLIGHTS}: {e}"))?;
    let flown = &flown["flown"];
    let cd0 = &flown["drag"]["declared_cd0"];
    let mut flights = Vec::new();
    for case in list(flown, "cases")? {
        for wind in list(case, "winds")? {
            flights.push(flight(root, case, wind, cd0)?);
        }
    }
    Ok(json!({
        "command": "cargo xtask large-angles",
        "reference": {
            "flights": { "file": FLIGHTS, "sha256": flights_sha256 },
            "tunnel": { "file": TUNNEL, "sha256": reference(TUNNEL)?.0 },
        },
        "bar_percent": BAR_PERCENT,
        "grace_s": HIGH_ANGLE_GRACE_S,
        "reading": reading(&flights)?,
        "flights": flights,
        "tunnel": tunnel_rows(root)?,
    }))
}

/// A largest move as words: its size and its design.
fn largest_line(value: &Value, decimals: usize) -> Result<String, String> {
    Ok(format!(
        "{}% ({})",
        signed(number(value, "value")?, decimals),
        text(value, "case")?
    ))
}

fn cost_line(cost: &Value, flights: &Value) -> Result<String, String> {
    Ok(format!(
        "the most the apogee moves is {}, past 1% on {} of {flights} and higher on {}; the most the \
         landing point moves is {} of the apogee, past 1% on {}",
        largest_line(&cost["largest_apogee_move"], 2)?,
        cost["apogees_past_the_bar"],
        cost["apogees_higher"],
        largest_line(&cost["largest_landing_move"], 1)?,
        cost["landings_past_the_bar"],
    ))
}

/// The report's page.
fn markdown(report: &Value) -> Result<String, String> {
    let reading = &report["reading"];
    let flights = list(report, "flights")?;
    let count = &reading["crosswind_flights"];
    let mut out = String::from("# Large angles of attack\n\n");
    let mut add = |text: String| {
        out.push_str(&text);
    };
    add(format!(
        "Written by `cargo xtask large-angles`; don't edit it by hand. A rocket leaving the rail \
         in a crosswind meets the air at a steep angle for a moment. This page says what HPR \
         Sim's normal force at such angles costs a flight, how near it is to finned rockets \
         measured in wind tunnels, and how long the angle lasts. The model: [the fins at large \
         angles](../../docs/physics/aero.md#fins-at-large-angles). No real flight checks it: \
         the flights compare HPR Sim with itself.\n\n\
         ## What it costs in a 20 mph crosswind\n\n\
         The {} example designs of [the tip-off report](tip-off.md) fly in a steady 8.94 m/s \
         crosswind, the 20 mph at which the safety codes stop launching, on HPR Sim's own normal \
         force with its tip-off phase. A move is given in percent of the apogee; {}% is the bar \
         past which this model was called for.\n\n",
        count,
        fixed(BAR_PERCENT, 0),
    ));
    let costs = &reading["costs"];
    add(format!(
        "- **The fins' curve through their stall,** in place of their small-angle slope times \
         sin α: {}.\n",
        cost_line(&costs["fins_by_slope"], count)?
    ));
    for (key, words, k) in [
        ("least_body_lift", "at the least measured", BODY_K[0]),
        ("most_body_lift", "at the most measured", BODY_K[1]),
    ] {
        add(format!(
            "- **The body's lift {words}** (K of {} in place of Jorgensen's): {}.\n",
            fixed(k, 2),
            cost_line(&costs[key], count)?
        ));
    }
    add(
        "\nThe body's rows are not a correction. Bodies alone in wind tunnels need anything \
         between them, and which a hobby rocket's needs is not known, so they are how far that \
         could move a flight.\n\n\
         | Rocket | Apogee | Apogee moved by the fins' curve | Landing point moved | of which \
         farther from the pad | Apogee moved, least body lift | most | Landing point moved, least \
         body lift | most |\n\
         |---|--:|--:|--:|--:|--:|--:|--:|--:|\n"
            .to_owned(),
    );
    let of_wind = |wind: &'static str| flights.iter().filter(move |flight| flight["wind"] == wind);
    for flight in of_wind("crosswind") {
        let percent = |key: &str, figure: &str, decimals: usize| -> Result<String, String> {
            let value = number(&flight[key]["moved"], figure)?;
            Ok(if figure == "landing_percent" {
                format!("{}%", fixed(value, decimals))
            } else {
                format!("{}%", signed(value, decimals))
            })
        };
        add(format!(
            "| {} | {} m | {} | {} | {} | {} | {} | {} | {} |\n",
            text(flight, "case")?,
            fixed(number(flight, "apogee_agl_m")?, 0),
            percent("fins_by_slope", "apogee_percent", 2)?,
            percent("fins_by_slope", "landing_percent", 1)?,
            percent("fins_by_slope", "landing_range_percent", 1)?,
            percent("least_body_lift", "apogee_percent", 2)?,
            percent("most_body_lift", "apogee_percent", 2)?,
            percent("least_body_lift", "landing_percent", 1)?,
            percent("most_body_lift", "landing_percent", 1)?,
        ));
    }
    let mut still = 0.0_f64;
    for flight in of_wind("still") {
        for key in ["apogee_percent", "landing_percent"] {
            still = still.max(number(&flight["fins_by_slope"]["moved"], key)?.abs());
        }
    }
    add(format!(
        "\nIn still air the fins' curve moves no apogee and no landing point by more than {}% of \
         the apogee.\n\n",
        at_most(still, 2)
    ));

    add(format!(
        "## How near it is to rockets in wind tunnels\n\n\
         Seven models from four tests, at Mach 0.12 to 0.8 \
         ([the points and their sources](../fixtures/aero/finned-rockets-at-angle.json)). Each \
         figure is HPR Sim less the measurement, the mean over the points in a band of angles, \
         with the small-angle slope and then with the curve. The center of pressure is in \
         calibers, positive aft, the side that reads a rocket more stable than it is. The \
         restoring moment, which turns the rocket into the wind, is about a center of mass {} \
         calibers ahead of HPR Sim's small-angle center of pressure, in percent of what the \
         small-angle slope gives there. The curve's charts are \
         DATCOM's, with nothing fitted to these models. The first six were used to choose it \
         among the published methods; the last, a winged body, was scored after.\n\n\
         | Model | Angles | Points | Normal force, slope | curve | Center of pressure, slope | \
         curve | Restoring moment, slope | curve |\n\
         |---|---|--:|--:|--:|--:|--:|--:|--:|\n",
        fixed(MARGIN_CALIBERS, 1),
    ));
    // A row's model and angles, and one force's three means there.
    let place = |row: &Value| -> Result<String, String> {
        Ok(format!(
            "{} | {}° to {}°",
            text(row, "model")?,
            fixed(number(row, "from_deg")?, 0),
            fixed(number(row, "to_deg")?, 0),
        ))
    };
    let band = |row: &Value, force: &str| -> Result<[String; 3], String> {
        let mean = |figure: &str| -> Result<f64, String> {
            row[force][figure][0]
                .as_f64()
                .ok_or_else(|| format!("no mean {figure} in {row}"))
        };
        Ok([
            format!("{}%", signed(mean("c_n_percent")?, 0)),
            signed(mean("cp_calibers")?, 2),
            format!("{}%", signed(mean("moment_percent")?, 0)),
        ])
    };
    for row in list(report, "tunnel")? {
        let (before, after) = (band(row, "fins_by_slope")?, band(row, "shipped")?);
        add(format!(
            "| {} | {} | {} | {} | {} | {} | {} | {} |\n",
            place(row)?,
            row["points"],
            before[0],
            after[0],
            before[1],
            after[1],
            before[2],
            after[2],
        ));
    }
    add(
        "\nA mean can hide which side its points are on. Point by point, where the center of \
         pressure is aft of the measured, the side that reads a rocket more stable than it is, and \
         how far at the most:\n\n\
         | Model | Points | Aft of the measured, slope | curve | Farthest aft, slope | curve |\n\
         |---|--:|--:|--:|--:|--:|\n"
            .to_owned(),
    );
    let tunnel = list(report, "tunnel")?;
    for rows in tunnel.chunk_by(|a, b| a["model"] == b["model"]) {
        let aft = |force: &str| -> Result<(u64, String), String> {
            let (mut count, mut farthest) = (0, f64::NEG_INFINITY);
            for row in rows {
                count += row[force]["cp_points_aft"]
                    .as_u64()
                    .ok_or_else(|| format!("no count of points aft in {row}"))?;
                farthest = farthest.max(number(&row[force], "cp_farthest_aft_calibers")?);
            }
            let farthest = if count == 0 {
                "never".to_owned()
            } else {
                signed(farthest, 2)
            };
            Ok((count, farthest))
        };
        let points: u64 = rows.iter().filter_map(|row| row["points"].as_u64()).sum();
        let (before, after) = (aft("fins_by_slope")?, aft("shipped")?);
        add(format!(
            "| {} | {points} | {} | {} | {} | {} |\n",
            text(&rows[0], "model")?,
            before.0,
            after.0,
            before.1,
            after.1,
        ));
    }
    add(format!(
        "\nWith the curve and the body's lift at the least measured, K of {}:\n\n\
         | Model | Angles | Normal force | Center of pressure | Restoring moment |\n\
         |---|---|--:|--:|--:|\n",
        fixed(BODY_K[0], 2),
    ));
    for row in list(report, "tunnel")? {
        let least = band(row, "least_body_lift")?;
        add(format!("| {} | {} |\n", place(row)?, least.join(" | ")));
    }

    add(format!(
        "\n## How long the angle lasts\n\n\
         The angle of attack from where the last guide leaves the rail to {} s after it. HPR \
         Sim's [high-angle flag](../../docs/VALIDATION.md#operating-envelope) skips the first {} \
         s and counts angles past {}° after it. The largest angle is {}° ({}).\n\n\
         | Above | Flights | Last above it, longest | longest on any of the four normal forces |\n\
         |--:|--:|--:|--:|\n",
        fixed(WATCHED_S, 0),
        fixed(HIGH_ANGLE_GRACE_S, 0),
        fixed(HIGH_ANGLE_OF_ATTACK_RAD.to_degrees(), 0),
        fixed(number(&reading["largest_angle_deg"], "value")?, 1),
        text(&reading["largest_angle_deg"], "case")?,
    ));
    for row in list(reading, "steep")? {
        let longest = |key: &str| -> Result<String, String> {
            Ok(format!(
                "{} s ({})",
                fixed(number(&row[key], "value")?, 2),
                text(&row[key], "case")?
            ))
        };
        add(format!(
            "| {}° | {} of {count} | {} | {} |\n",
            fixed(number(row, "above_deg")?, 0),
            row["flights"],
            longest("longest_s")?,
            longest("longest_on_any_force_s")?,
        ));
    }
    let mut line = String::new();
    write!(
        line,
        "\n| Rocket | Largest angle | Last above {}° | {}° | {}° |\n|---|--:|--:|--:|--:|\n",
        STEEP_DEG[0], STEEP_DEG[1], STEEP_DEG[2]
    )
    .map_err(|e| e.to_string())?;
    add(line);
    for flight in of_wind("crosswind") {
        let times = list(flight, "last_above_s")?
            .iter()
            .map(|time| match time.as_f64() {
                Some(0.0) => Ok("never".to_owned()),
                Some(time) => Ok(format!("{} s", fixed(time, 2))),
                None => Err(format!("no time in {flight}")),
            })
            .collect::<Result<Vec<_>, _>>()?;
        add(format!(
            "| {} | {}° | {} |\n",
            text(flight, "case")?,
            fixed(number(flight, "largest_angle_deg")?, 1),
            times.join(" | "),
        ));
    }
    Ok(out)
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
                "{REPORT} is not this run's: run `cargo xtask large-angles` and commit it: \
                 {difference}"
            ));
        }
        let page = fs::read_to_string(&page_path).map_err(|e| format!("{REPORT_MD}: {e}"))?;
        if page.replace("\r\n", "\n") != markdown(&committed)? {
            return Err(format!(
                "{REPORT_MD} is not {REPORT}'s page: run `cargo xtask large-angles` and commit it"
            ));
        }
        println!("{REPORT} and its page are current");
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
    use hpr_validate::large_angles::BANDS_DEG;

    use super::*;

    fn read(path: &str) -> String {
        let root = crate::designs::root().unwrap();
        fs::read_to_string(root.join(path)).unwrap()
    }

    fn committed() -> Value {
        serde_json::from_str(&read(REPORT)).unwrap()
    }

    #[test]
    fn the_committed_page_is_the_reports() {
        assert_eq!(
            read(REPORT_MD).replace("\r\n", "\n"),
            markdown(&committed()).unwrap()
        );
    }

    /// A reference regenerated with this report left as it was fails here, on every platform.
    #[test]
    fn the_committed_report_is_of_the_committed_references() {
        for (key, file) in [("flights", FLIGHTS), ("tunnel", TUNNEL)] {
            assert_eq!(
                committed()["reference"][key]["sha256"],
                sha256(read(file).replace("\r\n", "\n").as_bytes()),
                "{REPORT} was flown from another {file}: run `cargo xtask large-angles`"
            );
        }
    }

    #[test]
    fn the_committed_reading_is_of_its_own_flights() {
        let report = committed();
        let fresh = reading(list(&report, "flights").unwrap()).unwrap();
        assert_eq!(differs(&report["reading"], &fresh, ""), None);
        assert_eq!(report["reading"]["crosswind_flights"], 13);
    }

    /// Which way the curve moves the crosswind apogees: lower on most, the side that could wrongly
    /// clear a waiver's ceiling, by little more than 1%. A model that lowered them further, or on
    /// more of them, fails here and has the decision record's words to change.
    #[test]
    fn the_curve_lowers_most_crosswind_apogees_by_little_more_than_1_percent() {
        let cost = committed()["reading"]["costs"]["fins_by_slope"].clone();
        assert_eq!(cost["apogees_higher"], 3, "of 13: {cost}");
        let most = number(&cost["largest_apogee_move"], "value").unwrap();
        assert!(most < 0.0 && most > -1.2, "{cost}");
    }

    /// The bands the tunnel's table prints are the ones the points are gathered in.
    #[test]
    fn every_tunnel_point_is_in_a_band() {
        let root = crate::designs::root().unwrap();
        let points: usize = read_tunnel(&root)
            .unwrap()
            .models
            .iter()
            .flat_map(|model| &model.runs)
            .map(|run| run.points.len())
            .sum();
        let report = committed();
        let held: u64 = list(&report, "tunnel")
            .unwrap()
            .iter()
            .map(|row| row["points"].as_u64().unwrap())
            .sum();
        assert_eq!(held, points as u64);
        assert!(BANDS_DEG.windows(2).all(|pair| pair[0].1 == pair[1].0));
    }

    /// The first second off the rail holds the crosswind's steep moment on every normal force
    /// tried, so the high-angle flag's grace is long enough for a legal wind.
    #[test]
    fn the_grace_outlasts_the_steep_moment() {
        let report = committed();
        let steep = list(&report["reading"], "steep").unwrap();
        let flagged = steep
            .iter()
            .find(|row| {
                row["above_deg"].as_f64() == Some(HIGH_ANGLE_OF_ATTACK_RAD.to_degrees().round())
            })
            .unwrap();
        let longest = number(&flagged["longest_on_any_force_s"], "value").unwrap();
        assert!(longest > 0.0 && longest < HIGH_ANGLE_GRACE_S, "{flagged}");
    }
}
