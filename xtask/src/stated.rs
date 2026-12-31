//! Figures the pages state in prose, held to the output, report or constant each comes from.
//!
//! `cargo xtask guides` and `cargo xtask cli` hold the blocks they print and the pages they
//! list. A figure in a sentence elsewhere had nothing behind it, and several had gone stale. Each
//! test here reads one such figure from its source and asks the page for the sentence that
//! states it, so a change to either fails.

use std::fs;
use std::path::Path;

/// A tracked file's text.
fn text(path: &str) -> String {
    // xtask's manifest folder is the workspace root's child.
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .join(path);
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// A page's text on one line, so that a sentence is found wherever its lines wrap.
fn page(path: &str) -> String {
    text(path).split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Fails unless `path` states each of `said`.
fn states(path: &str, said: &[String]) {
    let page = page(path);
    for said in said {
        assert!(page.contains(said.as_str()), "{path} doesn't say `{said}`");
    }
}

/// What lies between the first `before` and the next `after`.
fn between<'a>(text: &'a str, before: &str, after: &str) -> &'a str {
    let (_, rest) = text
        .split_once(before)
        .unwrap_or_else(|| panic!("no `{before}`"));
    rest.split_once(after)
        .unwrap_or_else(|| panic!("no `{after}` after `{before}`"))
        .0
}

/// A small count in words, as the pages write one.
fn in_words(count: usize) -> &'static str {
    [
        "none", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine",
    ][count]
}

/// *Pick a motor* names the lower of the two margins its own example prints.
#[test]
fn the_margin_with_the_case_moved_aft_is_the_examples() {
    let example = text("docs/pick-a-motor.md");
    let margins = between(&example, "the static margin is ", " with the case");
    let (drawn, moved) = margins.split_once(" calibers as drawn, and ").unwrap();
    let calibers = |margin: &str| margin.parse::<f64>().unwrap();
    assert!(calibers(moved) < calibers(drawn), "{margins}");
    states(
        "docs/pick-a-motor.md",
        &[format!(
            "the second figure, {moved} calibers, is the lower one"
        )],
    );
}

/// The drag against RASAero II's one real export, in the fixture's own bands.
#[test]
fn the_drag_against_rasaero_is_the_fixtures() {
    let fixture: serde_json::Value =
        serde_json::from_str(&text("validation/fixtures/aero/rocketpy-drag-curves.json")).unwrap();
    let case = fixture["cases"]
        .as_array()
        .unwrap()
        .iter()
        .find(|case| case["id"] == "calisto-power-off")
        .unwrap();
    let band = |name: &str| {
        let band = case["sweep"]["bands"]
            .as_array()
            .unwrap()
            .iter()
            .find(|band| band["band"] == name)
            .unwrap();
        let percent = |key: &str| band[key].as_f64().unwrap() * 100.0;
        (percent("min_error"), percent("max_error"))
    };
    let (low, high) = band("transonic");
    assert!(low < 0.0 && high > 0.0, "{low} to {high}");
    let (most, least) = band("supersonic");
    assert!(most < least && least < 0.0, "{most} to {least}");
    states(
        "docs/how-a-flight-is-simulated.md",
        &[
            format!("the drag reads {:.1}% low to {high:.1}% high", -low),
            format!("it reads {:.1}% to {:.1}% low", -least, -most),
        ],
    );
}

/// How far RocketPy's Valetudo peaks below HPR Sim's: the gap over HPR Sim's apogee, not
/// RocketPy's, which the report's own column is over.
#[test]
fn rocketpys_valetudo_is_lower_by_the_reports_apogees() {
    let report = text("validation/reports/latest.md");
    let row = report
        .lines()
        .find(|line| line.starts_with("| predicted-valetudo | apogee_agl_m |"))
        .unwrap();
    let cells: Vec<f64> = row
        .split('|')
        .skip(3)
        .take(2)
        .map(|cell| cell.trim().parse().unwrap())
        .collect();
    let (hpr_m, rocketpy_m) = (cells[0], cells[1]);
    let lower = (1.0 - rocketpy_m / hpr_m) * 100.0;
    states(
        "docs/getting-started.md",
        &[format!(
            "RocketPy's flight peaks {lower:.0}% lower than HPR Sim's on its own drag"
        )],
    );
}

/// Where the READMEs say the drag starts to read high, and where it stops, are the warnings' own
/// Mach numbers.
#[test]
fn the_drag_reads_high_from_the_mach_the_warnings_start_at() {
    use hpr_sim::issues::{SUPERSONIC_DRAG_MACH, WHOLE_DRAG_HIGH_MACH};
    // Past Mach 1 the references disagree on the sign: NASA's tunnel puts it high, RASAero II low.
    let whole = format!(
        "From about Mach {WHOLE_DRAG_HIGH_MACH} to Mach {SUPERSONIC_DRAG_MACH} the drag reads high, \
         so a fast rocket's apogee can read low. Past Mach {SUPERSONIC_DRAG_MACH} the drag can \
         read high or low"
    );
    for readme in ["README.md", "crates/hpr-py/README.md"] {
        states(readme, std::slice::from_ref(&whole));
    }
}

/// The tour and the trust guide each count, in one paragraph, the warnings their own example prints,
/// the flattering ones among them.
#[test]
fn two_pages_count_their_own_warnings() {
    for (path, example, by_part) in [
        // The tour's first example, up to its line on the issues' links; the guide's one example.
        ("docs/simulator-tour.md", "\nhelp: issues:", ", "),
        (
            "docs/trusting-a-simulation.md",
            "\nThe warnings name",
            " of the nominal flight and ",
        ),
    ] {
        let whole = text(path);
        let shown = whole.split_once(example).unwrap().0;
        let count = |holds: &dyn Fn(&str) -> bool| {
            shown
                .lines()
                .filter(|line| line.starts_with("warning: ") && holds(line))
                .count()
        };
        let part = |name: &str| format!("warning: {name}{by_part}");
        let drag = count(&|line| {
            line.starts_with(&part("drag"))
                && line.contains("the apogee, top speed and drift read low")
        });
        let margin =
            count(&|line| line.starts_with(&part("stability")) && line.contains("may read high"));
        let rail = count(&|line| line.contains("the rail-exit speed is an upper bound"));
        let shock = count(&|line| line.contains("the opening shock reads low"));
        assert_eq!(
            (rail, shock),
            (1, 1),
            "{path}: the rail exit's and the shock's"
        );
        let capital = |word: &str| word[..1].to_uppercase() + &word[1..];
        states(
            path,
            &[
                format!("Here {} say the drag may read high.", in_words(drag)),
                format!(
                    "{} say the static margin may read high, one that the rail-exit speed \
                     does, and one that the opening shock may read low. Each of those {} \
                     flatters the rocket.",
                    capital(in_words(margin)),
                    in_words(margin + rail + shock)
                ),
            ],
        );
    }
}

/// How many of the private library's flights the design checks find errors on, and the public
/// designs `hpr-format`'s tests take, against the report and the folder.
#[test]
fn the_format_pages_count_the_designs_the_report_and_the_folder_do() {
    let report = text("validation/reports/openrocket-library-flights.md");
    let table = between(&report, "| flight | findings |", "\n\n");
    let flights = table.lines().filter(|line| line.starts_with("| C")).count();
    assert!(flights > 0, "the report's table of findings moved");
    states(
        "docs/format/ork.md",
        &[format!("find errors on {flights} of the flights.")],
    );
    let folder = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .join("validation/fixtures/ork");
    let designs = count_ork(&folder);
    let taken = text("crates/hpr-format/src/tests.rs")
        .matches("include_bytes!(\"../../../validation/fixtures/ork/")
        .count();
    states(
        "docs/format/hpr.md",
        &[
            format!(
                "{taken} of the {designs} public `.ork` designs under `validation/fixtures/ork/`"
            ),
            format!("on {taken} public ones"),
            format!("Both readers read {taken} public designs' documents"),
            format!("each of those {taken} public designs"),
        ],
    );
}

/// The analyzer's readings page, against the two reports it sums up: how much of its bound the worst
/// apogee takes on a log cut after liftoff, and how many sample logs' tops are too disturbed.
#[test]
fn the_readings_page_gives_the_reports_shares_and_tops() {
    let report = text("validation/reports/synthetic-flights.md");
    let worst = |cut: &str| {
        let row = format!("| 20 Hz, altitude in 0.3048 m steps, from {cut} |");
        let line = report
            .lines()
            .find(|line| line.starts_with(&row))
            .unwrap_or_else(|| panic!("no row `{row}`"));
        // Liftoff first, then the apogee: how many logs give one, then the worst share.
        let apogee = line.split('|').nth(3).unwrap();
        apogee.split_once(',').unwrap().1.trim().to_owned()
    };
    let late = worst("0.1 s after liftoff");
    assert_eq!(late, worst("0.5 s after liftoff, its zero first"));
    let survey = text("validation/reports/log-import.md");
    let tops = between(&survey, "\n| `disturbed_top` | ", " |");
    states(
        "docs/physics/log-readings.md",
        &[
            // The page gives the two cuts' worst share once, as they are one figure.
            format!("at up to {late} of it"),
            format!("withheld as `disturbed_top` on {tops}."),
        ],
    );
}

/// The flight metrics page says the margin's limit holds for every validation design, so the test
/// behind it reads every one.
#[test]
fn the_margins_limit_is_tried_on_every_validation_design() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .join("validation/designs");
    let names: Vec<String> = fs::read_dir(folder)
        .unwrap()
        .filter_map(|entry| {
            let name = entry.unwrap().file_name().into_string().unwrap();
            name.strip_suffix(".json").map(str::to_owned)
        })
        .collect();
    let metrics = text("crates/hpr-sim/src/metrics.rs");
    let test = between(
        &metrics,
        "fn ordinary_rockets_keep_their_margin()",
        "\n    }\n",
    );
    for name in &names {
        assert!(test.contains(&format!("\"{name}\"")), "{name} isn't tried");
    }
    states(
        "docs/physics/metrics.md",
        &[
            format!("All {} designs in", names.len()),
            format!("All {} validation designs keep their margin", names.len()),
        ],
    );
}

/// The glossary counts its own terms, one to a heading.
#[test]
fn the_glossary_counts_its_terms() {
    let terms = text("docs/glossary.md")
        .lines()
        .filter(|line| line.starts_with("### "))
        .count();
    states("docs/glossary.md", &[format!("each of the {terms} terms")]);
}

/// The `.ork` files in a folder and the folders under it.
fn count_ork(folder: &Path) -> usize {
    fs::read_dir(folder)
        .unwrap_or_else(|e| panic!("{}: {e}", folder.display()))
        .map(|entry| {
            let path = entry.unwrap().path();
            if path.is_dir() {
                count_ork(&path)
            } else {
                usize::from(path.extension().is_some_and(|kind| kind == "ork"))
            }
        })
        .sum()
}
