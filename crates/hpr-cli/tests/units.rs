//! US units in brackets after the SI (ADR-164 §6, ADR-210; issue #378): `hpr sim` and `hpr mc`
//! give feet, feet per second and miles per hour beside every height, distance, speed and wind
//! they print, their notes included, and inches beside the stations the static margin came from;
//! `hpr motors show` reads the designation as the product system's `data.md` (*Units for
//! rocketry*) asks. Each test pins the exact lines for the level 1 guide's rocket, run as a user
//! runs the binary, so a line printed in SI alone fails it; `--json` stays SI, its names carrying
//! the unit.

#![allow(
    clippy::disallowed_methods,
    clippy::disallowed_types,
    reason = "the tests run the binary and read its inputs; not the pure core"
)]
#![allow(
    clippy::unwrap_used,
    reason = "the helpers stop at the failure, as `#[test]` functions may (clippy.toml)"
)]

use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::bin;

/// The level 1 guide's rocket, which flies offline.
const LEVEL_1: &str = "validation/fixtures/ork/guides/level-1.ork";

/// The repository's root.
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// A file of the repository, by its path from the root.
fn repo_file(path: &str) -> String {
    root().join(path).to_string_lossy().into_owned()
}

/// `args` with `--no-spread` after `sim`, unless it is there. These tests aren't about the
/// apogee's ranges, and the 1,000 more flights behind them would take most of a run's time
/// (decision record ADR-387). The tests of the ranges themselves are `cli.rs`'s, which run
/// `hpr sim` whole.
fn no_spread<'a>(args: &[&'a str]) -> Vec<&'a str> {
    let mut args = args.to_vec();
    if let Some(sim) = args.iter().position(|arg| *arg == "sim")
        && !args.contains(&"--no-spread")
    {
        args.insert(sim + 1, "--no-spread");
    }
    args
}

/// Runs `hpr` with `args`, offline with an empty cache and no color, expects success, and
/// returns standard output.
fn out(args: &[&str]) -> String {
    let cache = tempfile::tempdir().unwrap();
    let mut command = bin::hpr_command();
    command
        .args(no_spread(args))
        .env("HPR_CACHE_DIR", cache.path())
        .env("HPR_OFFLINE", "1");
    for variable in ["NO_COLOR", "FORCE_COLOR", "CLICOLOR_FORCE"] {
        command.env_remove(variable);
    }
    let output = command.output().unwrap();
    assert_eq!(output.status.code(), Some(0), "{args:?}: {output:?}");
    String::from_utf8(output.stdout).unwrap()
}

/// Runs `hpr` as [`out`] does and returns standard error, where the notes and warnings go.
fn err(args: &[&str]) -> String {
    let cache = tempfile::tempdir().unwrap();
    let mut command = bin::hpr_command();
    command
        .args(no_spread(args))
        .env("HPR_CACHE_DIR", cache.path())
        .env("HPR_OFFLINE", "1");
    for variable in ["NO_COLOR", "FORCE_COLOR", "CLICOLOR_FORCE"] {
        command.env_remove(variable);
    }
    let output = command.output().unwrap();
    assert_eq!(output.status.code(), Some(0), "{args:?}: {output:?}");
    String::from_utf8(output.stderr).unwrap()
}

/// Asserts that `text` holds each of `lines` as a whole line.
fn holds_lines(text: &str, lines: &[&str]) {
    for line in lines {
        assert!(
            text.lines().any(|printed| printed == *line),
            "no line {line:?} in:\n{text}"
        );
    }
}

/// `hpr sim`'s summary, its launch line, its event table and its landing give feet, feet per
/// second and miles per hour in brackets after the SI, in a wind off a leaning rail.
#[test]
fn sim_gives_us_units_in_brackets() {
    let text = out(&[
        "sim",
        &repo_file(LEVEL_1),
        "--wind",
        "6",
        "--inclination",
        "84",
    ]);
    holds_lines(
        &text,
        &[
            "apogee                1033.4 m (3390 ft) above the site at 11.47 s",
            "rail exit speed       26.2 m/s (86 ft/s)",
            "vertical descent      4.5 m/s (15 ft/s) at landing under `Parachute`",
            "launched at 0.00000° N, 0.00000° E, 0 m (0 ft) above sea level, from 1.5 m (4.9 ft) of rail \
             above its aft end, 84° above the horizon, leaning toward 000° T, in a 6 m/s (13 mph) \
             wind from 000° T, the same at every height",
            "event                   time                 height                    speed",
            "liftoff               0.00 s      0.4 m      (1 ft)     0.0 m/s     (0 ft/s)",
            "rail exit             0.12 s      1.9 m      (6 ft)    26.2 m/s    (86 ft/s)",
            "burnout               2.14 s    398.6 m   (1308 ft)   239.5 m/s   (786 ft/s)",
            "apogee               11.47 s   1033.4 m   (3390 ft)     7.8 m/s    (25 ft/s)",
            "ground hit          239.11 s      0.0 m      (0 ft)     7.5 m/s    (25 ft/s)",
            // Rounded up, as a top speed that reads low flatters a flutter margin (#2041).
            "top speed             284.8 m/s (935 ft/s) at 1.73 s",
            "landing               1133.9 m (3720 ft) from the pad at 239.11 s, at 7.5 m/s (25 ft/s)",
        ],
    );
}

/// A design with two rail guides prints the speed with one of them left under the rail exit's,
/// each rounded down: the earlier, slower instant is the one IREC's minimum counts.
/// With tip-off off, the flight doesn't stop there, and the line is left out.
#[test]
fn sim_gives_the_speed_with_one_guide_left() {
    let design = repo_file("validation/designs/rocketpy-valetudo.json");
    let flown = ["sim", design.as_str(), "--rail-length", "3"];
    holds_lines(
        &out(&flown),
        &[
            "rail exit speed       16.2 m/s (53 ft/s)",
            "with one guide left   12.5 m/s (41 ft/s)",
        ],
    );
    let held = out(&[&flown[..], &["--no-tip-off"]].concat());
    assert!(!held.contains("with one guide left"), "{held}");
}

/// The static margin comes with the CG and CP stations it was taken from, in meters and inches,
/// the stations `--json` gives.
#[test]
fn sim_gives_the_cg_and_cp_of_its_static_margin() {
    let design = repo_file(LEVEL_1);
    let text = out(&["sim", &design]);
    holds_lines(
        &text,
        &[
            "static margin         1.63 calibers on the pad, 1.69 calibers off the rail; least in \
             flight 1.69 calibers, at 0.12 s, before apogee",
            "CG and CP             0.811 m (31.9 in) and 0.923 m (36.3 in) aft of the nose tip, \
             off the rail; the CG from the parts as the file draws them",
        ],
    );
    // The lines come straight after the margin's, before the apogee's.
    let lead: Vec<&str> = text
        .lines()
        .skip_while(|line| !line.starts_with("static margin"))
        .take(3)
        .collect();
    assert!(lead[1].starts_with("CG and CP "), "{lead:?}");
    assert!(lead[2].starts_with("apogee "), "{lead:?}");
    // The stations are the JSON's, which stays SI.
    let document: Value = serde_json::from_str(&out(&["sim", &design, "--json"])).unwrap();
    let stability = &document["summary"]["rail_exit_stability"];
    let cg_m = stability["cg_station_m"].as_f64().unwrap();
    let cp_m = stability["static_margin"]["cp_station_m"].as_f64().unwrap();
    assert_eq!(
        (format!("{cg_m:.3}"), format!("{cp_m:.3}")),
        ("0.811".to_owned(), "0.923".to_owned())
    );
    // On the pad, motor loaded, the center of gravity sits 4.4 mm further aft: the figures the
    // certification guide quotes (#1249).
    let pad_cg_m = document["summary"]["pad_stability"]["cg_station_m"]
        .as_f64()
        .unwrap();
    assert_eq!(
        (
            format!("{pad_cg_m:.3}"),
            format!("{:.1}", 1000.0 * (pad_cg_m - cg_m))
        ),
        ("0.815".to_owned(), "4.4".to_owned())
    );
    let json = document.to_string();
    assert!(!json.contains("_ft\"") && !json.contains("(ft"), "{json}");
}

/// `hpr mc`'s spreads give each height and distance in meters and then, in brackets, in feet,
/// and the landing's center and ellipses give feet in brackets: exactly for flights all flown
/// nominal in a wind, and cell by cell for scattered ones.
#[test]
fn mc_gives_feet_beside_meters() {
    let design = repo_file(LEVEL_1);
    let text = out(&["mc", &design, "--wind", "6", "--runs", "20"]);
    holds_lines(
        &text,
        &[
            "                apogee  landing distance  opening shock  opening airspeed",
            "            m AGL (ft)            m (ft)       m/s² (g)        m/s (ft/s)",
            "nominal  1058.3 (3472)     1326.4 (4352)     17.9 (1.9)          6.4 (21)",
            "mean     1058.3 (3472)     1326.4 (4352)     17.9 (1.9)          6.4 (21)",
            "std dev     0.0    (0)        0.0    (0)      0.0 (0.0)          0.0  (0)",
            "5%       1058.3 (3472)     1326.4 (4352)     17.9 (1.9)          6.4 (21)",
            "median   1058.3 (3472)     1326.4 (4352)     17.9 (1.9)          6.4 (21)",
            "95%      1058.3 (3472)     1326.4 (4352)     17.9 (1.9)          6.4 (21)",
            "20 of 20 flights landed, centered 0.7 m (2 ft) west and 1326.4 m (4352 ft) south of \
             the pad",
            "landing ellipse                   semi-major            semi-minor  heading    flights inside",
            "50%                             0.0 m (0 ft)          0.0 m (0 ft)   090° T  100.0% (≥ 86.0%)",
        ],
    );
    // Scattered: each foot cell is its meter cell's, in feet, to the meter cell's rounding.
    let text = out(&[
        "mc",
        &design,
        "--wind",
        "6",
        "--wind-sd",
        "0.2",
        "--runs",
        "20",
    ]);
    // The table has a column to each quantity, and a row to each statistic with each cell `SI (US)`:
    // the SI figures and the brackets are each right-aligned, so a bracket can have spaces before
    // it. Each cell's two figures, by quantity, for the six statistics in order.
    let lines: Vec<&str> = text.lines().collect();
    let units = lines
        .iter()
        .position(|line| line.trim_start().starts_with("m AGL (ft)"))
        .unwrap_or_else(|| panic!("{text}"));
    // The columns' order, by their names and their units, is what pairs a column with its test.
    let heads = |line: &str| -> Vec<String> {
        line.split("  ")
            .map(str::trim)
            .filter(|cell| !cell.is_empty())
            .map(str::to_owned)
            .collect()
    };
    assert_eq!(
        heads(lines[units - 1]),
        [
            "apogee",
            "landing distance",
            "opening shock",
            "opening airspeed"
        ],
        "{text}"
    );
    assert_eq!(
        heads(lines[units]),
        ["m AGL (ft)", "m (ft)", "m/s² (g)", "m/s (ft/s)"],
        "{text}"
    );
    let mut cells: Vec<Vec<(f64, f64)>> = vec![Vec::new(); 4];
    for (row, name) in ["nominal", "mean", "std dev", "5%", "median", "95%"]
        .into_iter()
        .enumerate()
    {
        let line = lines[units + 1 + row];
        assert!(line.starts_with(&format!("{name} ")), "{name}: {text}");
        let mut figures = line[name.len()..].split_whitespace();
        for column in &mut cells {
            let si: f64 = figures.next().unwrap().parse().unwrap();
            let us = figures.next().unwrap();
            let us: f64 = us
                .strip_prefix('(')
                .unwrap()
                .strip_suffix(')')
                .unwrap()
                .parse()
                .unwrap();
            column.push((si, us));
        }
        assert_eq!(figures.next(), None, "{line}");
    }
    // Each bracket's figure is its SI cell's in its unit, to both cells' rounding: feet whole
    // from meters to a tenth, and gravities to a tenth from m/s² to a tenth. The apogee's and the
    // distance's are to the nearest, half a step each way. The opening's two are rounded up, each
    // from the figure itself, so a cell stands up to a whole step above it and never below.
    for (column, si, us, per_si, us_step, up) in [
        (
            0,
            "apogee (m AGL)",
            "apogee (ft AGL)",
            1.0 / 0.3048,
            1.0,
            false,
        ),
        (
            1,
            "landing distance (m)",
            "landing distance (ft)",
            1.0 / 0.3048,
            1.0,
            false,
        ),
        (
            3,
            "opening airspeed (m/s)",
            "opening airspeed (ft/s)",
            1.0 / 0.3048,
            1.0,
            true,
        ),
        (
            2,
            "opening shock (m/s²)",
            "opening shock (g)",
            1.0 / 9.80665,
            0.1,
            true,
        ),
    ] {
        let column = &cells[column];
        assert_eq!(column.len(), 6, "{text}");
        for (a, b) in column {
            let over = b - a * per_si;
            let (below, above) = if up {
                (0.1 * per_si, us_step)
            } else {
                let half = 0.5 * us_step + 0.05 * per_si;
                (half, half)
            };
            assert!(
                (-below - 1e-9..=above + 1e-9).contains(&over),
                "{a} {si}, {b} {us}"
            );
        }
        assert!(column[2].0 > 0.0, "{si}: no spread in\n{text}");
    }
    let ellipse = text
        .lines()
        .find(|line| line.starts_with("50% "))
        .unwrap_or_else(|| panic!("{text}"));
    assert!(
        ellipse.contains(" m (") && ellipse.contains(" ft) "),
        "{ellipse}"
    );
}

/// `hpr mc`'s landing center and ellipses print their meters to a tenth, as everywhere else, so
/// the feet in brackets are never finer than the meters: a semi-minor axis of a fifth of a meter
/// reads `0.2 m (1 ft)`, not `0 m (1 ft)`.
#[test]
fn mc_landing_meters_carry_a_tenth() {
    let text = out(&[
        "mc",
        &repo_file(LEVEL_1),
        "--runs",
        "30",
        "--wind",
        "6",
        "--wind-sd",
        "0.3",
        "--mass-sd",
        "0.05",
        "--drag-sd",
        "0.1",
        "--impulse-sd",
        "0.05",
    ]);
    holds_lines(
        &text,
        &[
            "30 of 30 flights landed, centered 0.7 m (2 ft) west and 1357.1 m (4452 ft) south of \
             the pad",
            "landing ellipse                   semi-major            semi-minor  heading    flights inside",
            "50%                        510.9 m (1676 ft)          0.1 m (0 ft)   180° T   60.0% (≥ 30.8%)",
            "95%                       1062.1 m (3485 ft)          0.2 m (1 ft)   180° T   90.0% (≥ 76.1%)",
            "95%, the next flight      1160.3 m (3807 ft)          0.2 m (1 ft)   180° T   93.3% (≥ 76.1%)",
        ],
    );
}

/// `hpr sim`'s notes give feet in brackets too: a device set to open above the apogee says its
/// height in meters and feet.
#[test]
fn sim_notes_give_feet() {
    let folder = tempfile::tempdir().unwrap();
    let design = folder.path().join("high.ork");
    let text = std::fs::read_to_string(root().join(LEVEL_1)).unwrap();
    let ejection = "<deployevent>ejection</deployevent>";
    assert_eq!(text.matches(ejection).count(), 1);
    std::fs::write(
        &design,
        text.replace(
            ejection,
            "<deployevent>altitude</deployevent><deployaltitude>2000</deployaltitude>",
        ),
    )
    .unwrap();
    holds_lines(
        &err(&["sim", &design.to_string_lossy()]),
        &[
            "note: `Parachute` is set to open 2000 m (6562 ft) above the site, above the apogee, \
           so it opened at apogee. OpenRocket's flight of such a file never opens it. An Altus \
           Metrum altimeter fires its main 2 s after its apogee charge in that case, and a \
           Jolly Logic Chute Release lets go at once; other makers' manuals don't say",
        ],
    );
}

/// `hpr motors show` gives the class's range, the nominal thrust beside the measured where they
/// differ, the propellant its letter stands for, and masses and sizes in US units too.
#[test]
fn motors_show_reads_the_designation() {
    let text = out(&["motors", "show", "H170M"]);
    holds_lines(
        &text,
        &[
            "  impulse class    H (160.01–320 N·s)",
            "  total impulse    318.0 N·s",
            "  average thrust   165.4 N measured; 170 N nominal, as the designation names it",
            "  propellant       M, the maker's code for Metalstorm, as ThrustCurve.org names it",
            "  propellant mass  182.5 g (6.4 oz) of 330.0 g (11.6 oz) loaded",
            "  casing           38 mm (1.50 in) across, 191 mm (7.5 in) long",
        ],
    );
    // A motor file names no propellant: its code is shown as the maker's, with no meaning.
    let file = out(&[
        "motors",
        "show",
        &repo_file("crates/hpr-motor/data/thrustcurve/curves/5f4294d20002e90000000724.eng"),
    ]);
    holds_lines(
        &file,
        &[
            "  impulse class    G (80.01–160 N·s)",
            "  average thrust   84.2 N measured, as the designation names it",
            "  propellant       GR, the maker's code; the motor file doesn't name the propellant",
        ],
    );
}

/// `hpr sim --plot`'s panels each give their US unit over a right-hand scale.
#[test]
fn the_plot_gives_both_units() {
    let folder = tempfile::tempdir().unwrap();
    let svg = folder.path().join("level-1.svg");
    out(&["sim", &repo_file(LEVEL_1), "--plot", &svg.to_string_lossy()]);
    let figure = std::fs::read_to_string(&svg).unwrap();
    // The panels' titles, left and right, and the event table's heads, in meters and in feet.
    for (title, times) in [
        (">ALTITUDE · m AGL<", 2),
        (">ft AGL<", 1),
        (">SPEED · m/s<", 1),
        (">ft/s<", 1),
        (">ACCELERATION · m/s²<", 1),
        (">g<", 1),
        (">ALTITUDE · ft AGL<", 1),
    ] {
        assert_eq!(figure.matches(title).count(), times, "{title}");
    }
    assert!(
        figure.contains(
            "Apogee 1,065.1\u{a0}m (3,494\u{a0}ft) above the launch site at 11.62\u{a0}s; top \
                         speed 285.6\u{a0}m/s (937\u{a0}ft/s) at 1.73\u{a0}s."
        ),
        "{figure}"
    );
}

/// `hpr motors list` gives each motor's diameter and length in inches in brackets after the
/// millimeters, to the places `hpr motors show` gives them (issue #392, ADR-213), and its
/// columns line up on both parts.
#[test]
fn motors_list_gives_inches() {
    let text = out(&["motors", "list"]);
    holds_lines(
        &text,
        &[
            "designation    maker       class       diameter          length  impulse  average   burn  delays",
            "                                        mm (in)         mm (in)      N·s        N      s  s",
            "B4             Quest       B          18 (0.71)       80  (3.1)      4.9      4.4   1.11  4-6",
            "H170M          AeroTech    H          38 (1.50)      191  (7.5)    318.0    165.4   1.92  2,4,6,8,10,14",
            "K400C          AeroTech    K          54 (2.13)      359 (14.1)   1307.3    409.8   3.19  14",
        ],
    );
    let json = out(&["motors", "list", "--json"]);
    let document: Value = serde_json::from_str(&json).unwrap();
    let quest_b4 = document["motors"]
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["selector"] == "Quest B4")
        .unwrap();
    assert_eq!(quest_b4["diameter_mm"], 18.0);
}

/// `hpr motors search` gives each motor's diameter in inches in brackets after the millimeters.
#[test]
fn motors_search_gives_inches() {
    let from = repo_file("crates/hpr-net/tests/fixtures/replay/motor-finder-in-stock.json");
    let text = out(&[
        "motors",
        "search",
        "--in-stock",
        "--class",
        "L",
        "--max-price",
        "300",
        "--from",
        &from,
    ]);
    holds_lines(
        &text,
        &[
            "designation  maker     class   diameter  impulse  average  burn    each    pack  vendor",
            "                                mm (in)      N·s        N     s     USD  motors",
        ],
    );
    let rows: Vec<&str> = text.lines().filter(|l| l.contains(" L ")).collect();
    assert!(!rows.is_empty(), "{text}");
    for row in rows {
        assert!(row.contains("      75 (2.95)  "), "{row}");
    }
}
