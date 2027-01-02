//! The `hpr` binary run as a user runs it: exit codes, standard output and standard error, and
//! every `--json` document checked against its committed schema in `schema/cli/`.

#![allow(
    clippy::disallowed_methods,
    clippy::disallowed_types,
    reason = "the tests read the committed schemas and write motor files; not the pure core"
)]
#![allow(
    clippy::unwrap_used,
    reason = "the helpers stop at the failure, as `#[test]` functions may (clippy.toml)"
)]

use std::path::{Path, PathBuf};
use std::process::Output;

use clap::ValueEnum;
use clap_complete::Shell;
use hpr::hpr_flightdata::perfectflite::FOOT_M;
use hpr::hpr_motor::Catalog;
use hpr::hpr_motor::catalog::{CurveLicense, CurveSource};
use hpr_cli::motors::MotorFile;
use hpr_cli::registry::{self, Availability, PLANNED};
use serde_json::{Value, json};

use crate::{bin, dates};

/// The repository's root.
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// A bundled curve file, by its catalog path.
fn curve_file(name: &str) -> String {
    root()
        .join("crates/hpr-motor/data/thrustcurve")
        .join(name)
        .to_string_lossy()
        .into_owned()
}

/// Runs `hpr` with `args`, offline with an empty cache: no test reaches the network, and a motor
/// with no curve is never fetched.
fn hpr(args: &[&str]) -> Output {
    static EMPTY: std::sync::OnceLock<tempfile::TempDir> = std::sync::OnceLock::new();
    let empty = EMPTY.get_or_init(|| tempfile::tempdir().unwrap());
    hpr_cached(args, empty.path())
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

/// Runs `hpr` with `args`, offline, with `cache` as its cache, and none of the variables that
/// ask for color or turn it off, so that the shell running the tests doesn't change the text.
fn hpr_cached(args: &[&str], cache: &Path) -> Output {
    spawned(&no_spread(args), cache)
}

/// Runs `hpr sim` whole, as a user's first run is: with the apogee's ranges and the 1,000 more
/// flights behind them. Offline with an empty cache, as [`hpr`].
fn hpr_whole(args: &[&str]) -> Output {
    let cache = tempfile::tempdir().unwrap();
    spawned(args, cache.path())
}

/// Runs `hpr` with exactly `args`.
fn spawned(args: &[&str], cache: &Path) -> Output {
    bin::hpr_command()
        .args(args)
        .env("HPR_CACHE_DIR", cache)
        .env("HPR_OFFLINE", "1")
        .env_remove("NO_COLOR")
        .env_remove("FORCE_COLOR")
        .env_remove("CLICOLOR_FORCE")
        .output()
        .unwrap()
}

/// Runs `hpr` in this process, as [`json`] runs it in its own, offline with an empty cache: for a
/// loop over every catalog motor, which a process a run would make slow. The closure takes the
/// arguments, `--json` added, and the exit code expected, and returns the one document on
/// standard output, which the schema `schema` accepts; standard error stays empty.
fn in_process(schema: &str) -> impl Fn(&[&str], u8) -> Value {
    let path = root().join("schema/cli").join(schema);
    let schema: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    let validator = jsonschema::validator_for(&schema).unwrap();
    let cache = tempfile::tempdir().unwrap();
    move |args, code| {
        let mut line = vec!["hpr"];
        line.extend(no_spread(args));
        line.push("--json");
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let exit = hpr_cli::run_offline(&line, &mut out, &mut err, cache.path());
        assert_eq!(exit.code(), code, "{line:?}: {}", text(&out));
        assert!(err.is_empty(), "{line:?}: {}", text(&err));
        let document: Value = serde_json::from_slice(&out).unwrap();
        let errors: Vec<String> = validator
            .iter_errors(&document)
            .map(|error| format!("{} at {}", error, error.instance_path()))
            .collect();
        assert!(errors.is_empty(), "{line:?}: {errors:?}\n{document:#}");
        document
    }
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8(bytes.to_vec()).unwrap()
}

/// Checks `document` against the committed schema `name`.
fn validate(name: &str, document: &Value) {
    let path = root().join("schema/cli").join(name);
    let schema: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    let validator = jsonschema::validator_for(&schema).unwrap();
    let errors: Vec<String> = validator
        .iter_errors(document)
        .map(|error| format!("{} at {}", error, error.instance_path()))
        .collect();
    assert!(errors.is_empty(), "{name}: {errors:?}\n{document:#}");
}

/// Runs `hpr` with `--json` added, expects `code`, an empty standard error and one document on
/// standard output that the schema `name` accepts, and returns the document.
fn json(args: &[&str], code: i32, schema: &str) -> Value {
    json_of(args, code, schema, hpr)
}

/// As [`json`], offline with `cache` as the cache.
fn json_cached(args: &[&str], code: i32, schema: &str, cache: &Path) -> Value {
    json_of(args, code, schema, |args| hpr_cached(args, cache))
}

fn json_of(args: &[&str], code: i32, schema: &str, run: impl Fn(&[&str]) -> Output) -> Value {
    let mut args = args.to_vec();
    args.push("--json");
    let output = run(&args);
    assert_eq!(output.status.code(), Some(code), "{args:?}: {output:?}");
    assert!(
        output.stderr.is_empty(),
        "{args:?}: {}",
        text(&output.stderr)
    );
    let document: Value = serde_json::from_slice(&output.stdout).unwrap();
    validate(schema, &document);
    document
}

/// What `hpr analyze` writes to standard error after the readings' warnings: a `warning:` line
/// for each of the smoother's known issues the same run's JSON lists under `smoother.issues`, in
/// its order, each in the library's own words, then where the issues are (ADR-414, M10.2b10).
/// The issues are `numbers`, by number: which a log's track meets is pinned at each call, and
/// their conditions by `analyze_warns_of_the_smoothers_known_issues`.
fn smoother_warnings(args: &[&str], numbers: &[u64]) -> String {
    let document = json(args, 0, "analyze.schema.json");
    assert_eq!(
        listed_issues(&document, &["smoother", "issues"]),
        numbers,
        "{args:?}"
    );
    let warned: String = document["smoother"]["issues"]
        .as_array()
        .unwrap()
        .iter()
        .map(|issue| {
            format!(
                "warning: smoother, {}\n",
                issue["message"].as_str().unwrap()
            )
        })
        .collect();
    warned + "help: issues: https://github.com/nrdptel/fusionspace-eridanus/issues/<number>\n"
}

/// The known issues of a log's readings as `hpr analyze` warns of them on standard error: a
/// `warning:` line for each the same run's JSON lists under `reading_issues`, in its order.
/// Which issues a log meets is pinned by `analyze_warns_of_the_readings_known_issues`.
fn readings_warnings(args: &[&str]) -> String {
    let document = json(args, 0, "analyze.schema.json");
    document["reading_issues"]
        .as_array()
        .unwrap()
        .iter()
        .map(|issue| {
            format!(
                "warning: readings, {}\n",
                issue["message"].as_str().unwrap()
            )
        })
        .collect()
}

/// Runs `hpr analyze` without `--json` on such a log, expects success and, on standard error,
/// [`readings_warnings`] then [`smoother_warnings`] of `smoothed`, and nothing else, and returns
/// the text.
fn analyzed(args: &[&str], smoothed: &[u64]) -> String {
    let printed = streams(args);
    assert_eq!(
        printed.err,
        readings_warnings(args) + &smoother_warnings(args, smoothed),
        "{args:?}"
    );
    printed.out
}

/// Runs `hpr` without `--json`, expects success and nothing on standard error, and returns the
/// text.
fn text_ok(args: &[&str]) -> String {
    let output = hpr(args);
    assert_eq!(output.status.code(), Some(0), "{args:?}: {output:?}");
    assert!(
        output.stderr.is_empty(),
        "{args:?}: {}",
        text(&output.stderr)
    );
    text(&output.stdout)
}

/// What a run without `--json` printed: the result on standard output, and the `warning:`,
/// `note:` and `help:` lines beside it on standard error.
struct Printed {
    /// Standard output.
    out: String,
    /// Standard error.
    err: String,
}

impl Printed {
    /// Both streams, standard output first: for a test that some words appear on neither.
    fn both(&self) -> String {
        format!("{}{}", self.out, self.err)
    }
}

/// Whether `line` is a `warning:`, `note:` or `help:` line, its color codes aside.
fn is_diagnostic(line: &str) -> bool {
    let mut plain = String::new();
    let mut chars = line.chars();
    while let Some(c) = chars.next() {
        if c == '\u{1b}' {
            // An SGR sequence, `ESC [ … m`.
            for c in chars.by_ref() {
                if c == 'm' {
                    break;
                }
            }
        } else {
            plain.push(c);
        }
    }
    ["warning: ", "note: ", "help: "]
        .iter()
        .any(|prefix| plain.starts_with(prefix))
}

/// Runs `hpr` without `--json`, expects success, and returns what it printed, holding the
/// streams apart: standard output has no `warning:`, `note:` or `help:` line, and every line of
/// standard error is one.
fn streams(args: &[&str]) -> Printed {
    printed_of(args, hpr(args))
}

/// As [`streams`], offline with `cache` as the cache.
fn streams_cached(args: &[&str], cache: &Path) -> Printed {
    printed_of(args, hpr_cached(args, cache))
}

fn printed_of(args: &[&str], output: Output) -> Printed {
    assert_eq!(output.status.code(), Some(0), "{args:?}: {output:?}");
    let printed = Printed {
        out: text(&output.stdout),
        err: text(&output.stderr),
    };
    assert!(
        !printed.out.lines().any(is_diagnostic),
        "{args:?}: a diagnostic on standard output:\n{}",
        printed.out
    );
    assert!(
        printed.err.lines().all(is_diagnostic),
        "{args:?}: standard error has a line that isn't a diagnostic:\n{}",
        printed.err
    );
    printed
}

/// One cell of `hpr mc`'s spreads table: the SI figure as printed (or `-` or `unbounded`), and
/// the US figure from the bracket after it, which a cell with no figure doesn't have.
#[derive(Debug, PartialEq)]
struct SpreadsCell {
    si: String,
    us: Option<String>,
}

/// `hpr mc`'s spreads table, read back from its text: a column to each quantity and a row to each
/// statistic, a head of two lines (the quantities' names, then their units) and each cell `SI
/// (US)`. The SI figures are right-aligned with each other and so are the brackets, which end at
/// the head's right edge; a cell with no bracket (`-`, `unbounded`) ends with its SI figure.
/// Reading the table fails where a column isn't aligned so.
struct SpreadsTable {
    /// The quantities' names, in the columns' order.
    names: Vec<String>,
    /// The units line's cell under each name, as `m AGL (ft)`.
    units: Vec<String>,
    /// The rows in order: each label with a cell for each column.
    rows: Vec<(String, Vec<SpreadsCell>)>,
}

impl SpreadsTable {
    /// The table in `text`.
    fn of(text: &str) -> SpreadsTable {
        let lines: Vec<&str> = text.lines().collect();
        // The names line is the one that starts with spaces and then its first name.
        let head = lines
            .iter()
            .position(|line| line.starts_with(' ') && line.trim_start().starts_with("apogee"));
        assert!(head.is_some(), "no spreads head in\n{text}");
        let head = head.unwrap();
        // The cells of a head line, each with the column its text ends at: they are cut at two
        // spaces, which no name or unit holds.
        let cells = |line: &str| -> Vec<(String, usize)> {
            let chars: Vec<char> = line.chars().collect();
            let mut found = Vec::new();
            let mut at = 0;
            while at < chars.len() {
                if chars[at] == ' ' {
                    at += 1;
                    continue;
                }
                let from = at;
                // A cell runs to the first space that has a space or the line's end after it.
                while at < chars.len()
                    && !(chars[at] == ' ' && chars.get(at + 1).is_none_or(|c| *c == ' '))
                {
                    at += 1;
                }
                found.push((chars[from..at].iter().collect(), at));
            }
            found
        };
        let names = cells(lines[head]);
        let units = cells(lines[head + 1]);
        let edges: Vec<usize> = names.iter().map(|(_, end)| *end).collect();
        assert_eq!(
            units.iter().map(|(_, end)| *end).collect::<Vec<_>>(),
            edges,
            "the units sit under their names, right-aligned:\n{text}"
        );
        let mut rows = Vec::new();
        // Where each cell's SI figure ends, and its bracket if it has one, by row and column.
        let mut ends: Vec<Vec<(usize, Option<usize>)>> = Vec::new();
        for line in &lines[head + 2..] {
            let Some(label) = [
                "nominal",
                "mean",
                "std dev",
                "5%, at worst",
                "95%, at worst",
                "5%",
                "median",
                "95%",
            ]
            .into_iter()
            .find(|label| {
                line.strip_prefix(label)
                    .is_some_and(|rest| rest.starts_with("  "))
            }) else {
                break;
            };
            // The words after the label, each with the column it ends at: a figure, `-` or
            // `unbounded` begins a cell, and a bracket after it is the same cell's.
            let chars: Vec<char> = line.chars().collect();
            let mut row: Vec<SpreadsCell> = Vec::new();
            let mut row_ends: Vec<(usize, Option<usize>)> = Vec::new();
            let mut at = label.chars().count();
            while at < chars.len() {
                if chars[at] == ' ' {
                    at += 1;
                    continue;
                }
                let from = at;
                while at < chars.len() && chars[at] != ' ' {
                    at += 1;
                }
                let word: String = chars[from..at].iter().collect();
                match word.strip_prefix('(').and_then(|w| w.strip_suffix(')')) {
                    Some(figure) => {
                        let (cell, ends) = row.last_mut().zip(row_ends.last_mut()).unwrap();
                        assert_eq!(cell.us, None, "{line:?}");
                        cell.us = Some(figure.to_owned());
                        ends.1 = Some(at);
                    }
                    None => {
                        row.push(SpreadsCell { si: word, us: None });
                        row_ends.push((at, None));
                    }
                }
            }
            assert_eq!(row.len(), edges.len(), "{line:?}\n{text}");
            rows.push((label.to_owned(), row));
            ends.push(row_ends);
        }
        // The SI figures end together in each column, even where a cell has none and its SI part
        // is `-` or `unbounded`; every bracket ends at the head's edge.
        for (column, edge) in edges.iter().enumerate() {
            let si_ends: Vec<usize> = ends.iter().map(|row| row[column].0).collect();
            assert!(
                si_ends.iter().all(|end| *end == si_ends[0]),
                "column {column}'s SI figures aren't right-aligned: {si_ends:?}\n{text}"
            );
            for row in &ends {
                assert!(
                    row[column].1.is_none_or(|end| end == *edge),
                    "column {column}'s brackets don't end at its head's edge {edge}: {row:?}\n{text}"
                );
            }
        }
        SpreadsTable {
            names: names.into_iter().map(|(name, _)| name).collect(),
            units: units.into_iter().map(|(unit, _)| unit).collect(),
            rows,
        }
    }

    /// The labels of the rows, in order.
    fn labels(&self) -> Vec<&str> {
        self.rows.iter().map(|(label, _)| label.as_str()).collect()
    }

    /// The column of the quantity `name`, with its units line checked to be `units`.
    fn column(&self, name: &str, units: &str) -> usize {
        let at = self.names.iter().position(|candidate| candidate == name);
        assert!(at.is_some(), "no {name} column in {:?}", self.names);
        let at = at.unwrap();
        assert_eq!(self.units[at], units, "{name}");
        at
    }

    /// The cell in row `label` of column `at`.
    fn cell(&self, label: &str, at: usize) -> &SpreadsCell {
        let row = self.rows.iter().find(|(candidate, _)| candidate == label);
        assert!(row.is_some(), "no {label} row in {:?}", self.labels());
        &row.unwrap().1[at]
    }
}

/// An error document of `kind`, from a run with `--json`.
fn json_error(args: &[&str], code: i32, kind: &str) -> Value {
    let document = json(args, code, "error.schema.json");
    assert_eq!(document["error"]["kind"], kind, "{document:#}");
    document
}

/// An error document's message and its `help:` lines, as the text output writes them after
/// `error: `.
fn said(document: &Value) -> String {
    let error = &document["error"];
    let mut text = error["message"].as_str().unwrap().to_owned();
    for help in error["help"].as_array().unwrap() {
        text.push_str("\nhelp: ");
        text.push_str(help.as_str().unwrap());
    }
    text
}

/// Every command registered before its milestone refuses with status 3 and names that
/// milestone, whatever arguments it is given, as text on standard error or as a JSON document.
#[test]
fn every_planned_command_refuses_with_its_milestone() {
    let planned: Vec<_> = registry::commands()
        .into_iter()
        .filter(|c| matches!(c.availability, Some(Availability::Planned { .. })))
        .collect();
    assert_eq!(planned.len(), PLANNED.len());
    for (name, milestone) in PLANNED {
        let output = hpr(&[name, "design.ork", "--rail", "2"]);
        assert_eq!(output.status.code(), Some(3), "{name}: {output:?}");
        assert!(output.stdout.is_empty(), "{name}");
        let message = text(&output.stderr);
        assert!(
            message.starts_with(&format!("error: hpr {name} is not available yet"))
                && message.contains(milestone),
            "{message}"
        );
        let document = json_error(&[name, "design.ork", "--rail", "2"], 3, "not_available");
        assert_eq!(document["error"]["command"], name);
        assert_eq!(document["error"]["milestone"], milestone);
        // `--json` first, before the command, works the same.
        let first = hpr(&["--json", name]);
        assert_eq!(first.status.code(), Some(3));
        assert_eq!(
            serde_json::from_slice::<Value>(&first.stdout).unwrap(),
            document
        );
    }
}

/// `hpr motors list` lists the bundled catalog in its order, with the figures its curve files
/// give, and each filter narrows it.
#[test]
fn motors_list_is_the_catalog() {
    let catalog = Catalog::bundled().unwrap();
    let all = json(&["motors", "list"], 0, "motors-list.schema.json");
    let motors = all["motors"].as_array().unwrap();
    assert_eq!(motors.len(), catalog.motors.len());
    for (listed, motor) in motors.iter().zip(&catalog.motors) {
        assert_eq!(listed["designation"], motor.designation.as_str());
        assert_eq!(
            listed["impulse_class"],
            motor.designated_class().unwrap().label().as_str()
        );
        assert_eq!(listed["total_impulse_ns"], motor.total_impulse_ns);
        assert_eq!(listed["burn_time_s"], motor.burn_time_s);
        assert_eq!(listed["diameter_mm"], motor.diameter_mm);
    }
    assert_eq!(
        all["catalog"]["captured"],
        catalog.snapshot.captured.as_str()
    );

    let class_j = json(
        &["motors", "list", "--class", "j"],
        0,
        "motors-list.schema.json",
    );
    let class_j = class_j["motors"].as_array().unwrap();
    let expected = catalog
        .motors
        .iter()
        .filter(|m| m.designated_class().unwrap().label() == "J")
        .count();
    assert!(expected > 0);
    assert_eq!(class_j.len(), expected);
    assert!(class_j.iter().all(|m| m["impulse_class"] == "J"));

    let wide = json(
        &["motors", "list", "--diameter", "54"],
        0,
        "motors-list.schema.json",
    );
    let wide = wide["motors"].as_array().unwrap();
    assert!(!wide.is_empty());
    assert!(wide.iter().all(|m| m["diameter_mm"] == 54.0));

    let loki = json(
        &["motors", "list", "--manufacturer", "LOKI", "--class", "J"],
        0,
        "motors-list.schema.json",
    );
    let loki = loki["motors"].as_array().unwrap();
    // ThrustCurve.org lists 15 of Loki's J motors.
    assert_eq!(loki.len(), 15);
    assert!(
        loki.iter()
            .all(|m| m["manufacturer_abbrev"] == "Loki" && m["impulse_class"] == "J")
    );

    let none = json(
        &["motors", "list", "--class", "Z"],
        0,
        "motors-list.schema.json",
    );
    assert!(none["motors"].as_array().unwrap().is_empty());
    // As text, a filter that matches nothing says so, with the catalog's span, on standard error.
    let output = hpr(&["motors", "list", "--class", "Z"]);
    assert_eq!(output.status.code(), Some(0));
    let said = text(&output.stderr);
    assert!(
        said.starts_with(
            "note: no motor in the bundled catalog matches every filter given. Its \
             motors run from class "
        ) && said.contains(" mm across\nhelp: drop a filter or change it"),
        "{said}"
    );
    let listed = text_ok(&["motors", "list", "--class", "J"]);
    assert!(!listed.contains("matches every filter"), "{listed}");

    let table = text_ok(&["motors", "list", "--class", "J"]);
    assert!(table.starts_with(&format!("{expected} motors from ThrustCurve.org")));
    assert!(table.contains("designation"));
    // A row a motor, then a blank line and a note naming those with no curve file.
    let curveless = catalog
        .motors
        .iter()
        .filter(|m| m.impulse_class.label() == "J" && m.default_curve().is_none())
        .count();
    assert!(curveless > 0);
    assert!(
        table.contains(&format!(
            "\n\n{curveless} of these have no curve file bundled"
        )),
        "{table}"
    );
    // The title line and a blank one, the head's two lines (names, then units), a row a motor,
    // and the blank line and the note.
    assert_eq!(table.lines().count(), 4 + expected + 2);
}

/// Issue #1831: `motors list` lists and filters on the class a motor's designation gives, which
/// certification levels go by, and `motors show` says where the curve's impulse falls in another.
#[test]
fn a_motors_class_is_its_designations() {
    let names = |class: &str| -> Vec<String> {
        let listed = json(
            &["motors", "list", "--class", class],
            0,
            "motors-list.schema.json",
        );
        listed["motors"]
            .as_array()
            .unwrap()
            .iter()
            .map(|m| m["designation"].as_str().unwrap().to_owned())
            .collect()
    };
    let class_i = names("I");
    for designated_i in ["I218R", "I600R", "I350R", "I65W", "HP-I65W"] {
        assert!(class_i.iter().any(|d| d == designated_i), "{designated_i}");
    }
    // The J440, a Level 2 motor whose curve gives an I's impulse, and the HP-H45W, an H whose
    // curve gives an I's.
    assert!(!class_i.iter().any(|d| d == "BB-38-640" || d == "HP-H45W"));
    assert!(names("J").iter().any(|d| d == "BB-38-640"));
    assert!(names("H").iter().any(|d| d == "H155F"));
    assert!(!names("G").iter().any(|d| d == "H155F"));

    // Its curve file draws warnings of its own, on standard error.
    let shown = text(&hpr(&["motors", "show", "I218R"]).stdout);
    assert!(
        shown.contains("  impulse class    I (320.01–640 N·s)\n"),
        "{shown}"
    );
    assert!(
        shown.contains(
            "by its designation, which certification levels go by; this curve's total impulse \
             falls in class H (160.01–320 N·s) (issue #1831)"
        ),
        "{shown}"
    );
    let document = json(&["motors", "show", "I218R"], 0, "motors-show.schema.json");
    assert_eq!(document["motors"][0]["impulse_class"], "I");
    assert_eq!(document["motors"][0]["curve_impulse_class"], "H");
    // A motor whose curve agrees with its designation says nothing more.
    let agreeing = text_ok(&["motors", "show", "1266J760-19A"]);
    assert!(agreeing.contains("  impulse class    J ("), "{agreeing}");
    assert!(!agreeing.contains("#1831"), "{agreeing}");
}

/// A filter that can't mean anything is refused rather than matching nothing.
#[test]
fn a_bad_filter_is_an_input_error() {
    for args in [
        ["motors", "list", "--class", "JJ"],
        ["motors", "list", "--diameter", "-3"],
        ["motors", "list", "--diameter", "NaN"],
        ["motors", "list", "--manufacturer", "CTI"],
        ["motors", "list", "--manufacturer", "ces"],
    ] {
        let document = json_error(&args, 1, "input");
        assert_eq!(document["error"]["command"], "motors");
        let output = hpr(&args);
        assert_eq!(output.status.code(), Some(1));
        assert!(output.stdout.is_empty());
        assert!(text(&output.stderr).starts_with("error: --"));
    }
}

/// A maker is named as the catalog spells it, or by its full name, in any case: the guide's
/// examples.
#[test]
fn a_maker_is_named_by_abbreviation_or_full_name() {
    let listed = |maker: &str| {
        let document = json(
            &["motors", "list", "--manufacturer", maker],
            0,
            "motors-list.schema.json",
        );
        document["motors"].as_array().unwrap().clone()
    };
    let cesaroni = listed("cesaroni");
    assert!(!cesaroni.is_empty());
    assert!(
        cesaroni
            .iter()
            .all(|m| m["manufacturer_abbrev"] == "Cesaroni")
    );
    assert_eq!(listed("Cesaroni Technology"), cesaroni);
    assert_eq!(listed("AEROTECH").len(), listed("AeroTech").len());
    let refused = hpr(&["motors", "list", "--manufacturer", "CTI"]);
    let message = text(&refused.stderr);
    assert!(
        message.contains(
            "use one of AMW, AeroTech, Apogee, Cesaroni, Ellis, Estes, Gorilla, Jambol, KBA, \
             Klima, Kosdon, Loki, PML, Quest, RV, Roadrunner, SCR, TSP, Ultra, ZEVETA, or a \
             maker's full name"
        ),
        "{message}"
    );
}

/// After `--`, `--json` is an argument, such as a motor's name, and the output stays text.
#[test]
fn json_after_a_double_dash_is_an_argument() {
    let output = hpr(&["motors", "show", "--", "--json"]);
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    assert!(text(&output.stderr).contains("is called --json"));
}

/// `hpr motors show` reports the library's own figures for a catalog motor's bundled curve, and
/// names the public-domain file they come from, with its check.
#[test]
fn motors_show_reports_the_librarys_figures() {
    let catalog = Catalog::bundled().unwrap();
    let motor = catalog.find("1266J760-19A").next().unwrap();
    let solid = motor.bundled_motor().unwrap();
    let curve = solid.curve();
    for name in ["1266J760-19A", "j760", "J 760"] {
        let document = json(&["motors", "show", name], 0, "motors-show.schema.json");
        let shown = &document["motors"][0];
        assert_eq!(document["motors"].as_array().unwrap().len(), 1);
        assert_eq!(shown["name"], "1266J760-19A");
        assert_eq!(shown["source"]["kind"], "catalog");
        assert_eq!(shown["total_impulse_ns"], curve.total_impulse_ns());
        assert_eq!(shown["average_thrust_n"], curve.average_thrust_n());
        assert_eq!(shown["peak_thrust_n"], curve.peak_thrust_n());
        assert_eq!(shown["burn_time_s"], curve.burn_time_s());
        assert_eq!(shown["burn_start_s"], curve.burn_window_s().0);
        assert_eq!(shown["burn_end_s"], curve.burn_window_s().1);
        assert_eq!(shown["curve_end_s"], curve.end_time_s());
        assert_eq!(shown["impulse_class"], "J");
        assert_eq!(
            shown["propellant_mass_kg"],
            solid.propellant_initial_mass_kg()
        );
        assert_eq!(shown["diameter_m"], 0.054);
        assert_eq!(
            shown["source"]["files"][0]["page_url"],
            "https://www.thrustcurve.org/simfiles/5f4294d20002e9000000074a/"
        );
        assert_eq!(
            shown["delays"].as_array().unwrap().len(),
            motor.delays().delays.len()
        );
        // The delays are the curve file's header's, `8-10-12-14-16-18-19` (#295).
        assert_eq!(
            shown["delays"][0],
            serde_json::json!({"kind": "seconds", "value": 8.0})
        );
    }
    let lines = text_ok(&["motors", "show", "J760"]);
    assert!(lines.starts_with("1266J760-19A (Cesaroni Technology), from the bundled catalog\n"));
    assert!(lines.contains("  total impulse    1267.3 N·s\n"), "{lines}");
    assert!(
        lines.contains(
            "  curve file       https://www.thrustcurve.org/simfiles/5f4294d20002e9000000074a/ \
             (flown)\n                   RASP (.eng), from a certification test, public domain\n\
             \x20                  passes the 1% check: total impulse +0.13%, average thrust \
             +0.07%, burn time +0.08%\n"
        ),
        "{lines}"
    );
    assert!(!lines.contains("ThrustCurve.org  "), "{lines}");
}

/// `hpr motors show` gives a catalog motor's mass warnings, the ones `hpr sim --motor` gives for
/// flying its file (issue #1287): the Quest D8's file states a loaded mass about ten times its
/// record's, and so a propellant share outside the records' span.
#[test]
fn motors_show_gives_a_catalog_motors_mass_warnings() {
    let document = json(
        &["motors", "show", "Quest D8"],
        0,
        "motors-show.schema.json",
    );
    let messages: Vec<&str> = document["warnings"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|w| w["kind"] == "unusual")
        .map(|w| w["message"].as_str().unwrap())
        .collect();
    assert!(
        messages
            .iter()
            .any(|m| m.contains("a loaded mass of 454.0 g")
                && m.contains("+895.6% from ThrustCurve.org's record of 45.6 g")),
        "{messages:?}"
    );
    assert!(
        messages
            .iter()
            .any(|m| m.contains("a propellant share of 4.8%")),
        "{messages:?}"
    );
    // Without `--json`, the warnings go to standard error, as `hpr sim`'s do.
    let output = hpr(&["motors", "show", "Quest D8"]);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let err = text(&output.stderr);
    assert!(
        err.contains("warning: in D8, Quest D8 flies a loaded mass of 454.0 g"),
        "{err}"
    );
}

/// The figures `hpr motors list` gives for every catalog motor with a curve file are the ones
/// `hpr motors show` works out from its curve, bit for bit, each motor named by its selector: since issue #295 the bundled catalog works them out
/// from its public-domain curve files, and none is ThrustCurve.org's published figure. Those
/// appear only as the stated figures each file is checked against (ADR-298), which
/// `motors_show_lists_every_file_with_its_check_and_label` pins.
#[test]
fn the_catalogs_figures_are_what_show_works_out() {
    let list = json(&["motors", "list"], 0, "motors-list.schema.json");
    let listed = list["motors"].as_array().unwrap();
    assert_eq!(listed.len(), 1004);
    // A motor with no curve file lists its record's figures, and `show` has none to work out.
    let with_curves: Vec<&Value> = listed.iter().filter(|m| m["curve"] == true).collect();
    assert_eq!(with_curves.len(), 924);
    let show = in_process("motors-show.schema.json");
    for entry in with_curves {
        let designation = entry["designation"].as_str().unwrap();
        let selector = entry["selector"].as_str().unwrap();
        let document = show(&["motors", "show", selector], 0);
        let [shown] = &document["motors"].as_array().unwrap()[..] else {
            panic!("{selector} shows more than one motor");
        };
        assert_eq!(shown["name"], designation);
        assert!(shown.get("stated").is_none(), "{designation}");
        for key in ["total_impulse_ns", "average_thrust_n", "burn_time_s"] {
            assert_eq!(
                entry[key].as_f64().unwrap().to_bits(),
                shown[key].as_f64().unwrap().to_bits(),
                "{designation}: {key}"
            );
        }
        assert_eq!(
            entry["impulse_class"], shown["impulse_class"],
            "{designation}"
        );
        assert_eq!(
            entry["diameter_mm"].as_f64().unwrap() / 1000.0,
            shown["diameter_m"].as_f64().unwrap(),
            "{designation}"
        );
    }
}

/// ADR-298: `hpr motors show` lists every curve file of a catalog motor, named by its selector, in
/// the order its default is taken, each with its format, who measured it, its license and its
/// check against ThrustCurve.org's stated figures, the library's to the bit; the one flown is the
/// default. A motor with no curve file is refused.
#[test]
fn motors_show_lists_every_file_with_its_check_and_label() {
    let catalog = Catalog::bundled().unwrap();
    let mut seen = 0;
    let mut curveless = 0;
    let show = in_process("motors-show.schema.json");
    let refuse = in_process("error.schema.json");
    for motor in &catalog.motors {
        let selector = catalog.selector(motor);
        let name = selector.as_str();
        // A motor with no curve file has none to list: its name alone is refused.
        if motor.default_curve().is_none() {
            assert!(motor.curves.is_empty(), "{name}");
            let refused = refuse(&["motors", "show", name], 1);
            assert_eq!(refused["error"]["kind"], "input", "{name}");
            assert!(
                said(&refused).contains("no curve file of it is bundled"),
                "{name}"
            );
            curveless += 1;
            continue;
        }
        let document = show(&["motors", "show", name], 0);
        let [shown] = &document["motors"].as_array().unwrap()[..] else {
            panic!("{name} shows more than one motor");
        };
        assert_eq!(shown["name"], motor.designation.as_str(), "{name}");
        let source = &shown["source"];
        let files = source["files"].as_array().unwrap();
        let ranked = motor.ranked_curves();
        assert_eq!(files.len(), ranked.len(), "{name}");
        let default = motor.default_curve().unwrap();
        for (file, curve) in files.iter().zip(&ranked) {
            assert_eq!(file["simfile_id"], curve.simfile_id.as_str());
            assert_eq!(file["flown"], curve.simfile_id == default.simfile_id);
            let measured_by = match curve.source {
                CurveSource::Certification => "certification_test",
                CurveSource::Manufacturer => "manufacturer",
                _ => "user",
            };
            assert_eq!(file["measured_by"], measured_by, "{name}");
            let license = match curve.license {
                CurveLicense::PublicDomain => "public_domain",
                CurveLicense::Free => "free_usage",
                CurveLicense::Other => "restricted",
                _ => "not_stated",
            };
            assert_eq!(file["license"], license, "{name}");
            let check = &file["check"];
            assert_eq!(check["passes"], curve.check.passes, "{name}");
            let keys = ["total_impulse_ns", "average_thrust_n", "burn_time_s"];
            for (key, gap) in keys.into_iter().zip(curve.check.gaps(&motor.stated)) {
                assert_eq!(check[key]["file"], gap.file, "{name}: {key}");
                assert_eq!(check[key]["stated"], gap.stated, "{name}: {key}");
                assert_eq!(check[key].as_object().unwrap().len(), 2, "{name}: {key}");
            }
            seen += 1;
        }
        let flown: Vec<&serde_json::Value> =
            files.iter().filter(|file| file["flown"] == true).collect();
        assert_eq!(flown.len(), 1, "{name}");
        assert_eq!(source["format"], flown[0]["format"], "{name}");
    }
    // The catalog's 1,701 files, of its 924 motors with one; 80 have none.
    assert_eq!((seen, curveless), (1701, 80));
}

/// A name several catalog motors share shows each of them.
#[test]
fn a_shared_name_shows_every_match() {
    let catalog = Catalog::bundled().unwrap();
    let expected: Vec<&str> = catalog
        .find("I175")
        .map(|m| m.designation.as_str())
        .collect();
    assert_eq!(expected.len(), 2);
    let document = json(&["motors", "show", "I175"], 0, "motors-show.schema.json");
    let names: Vec<&str> = document["motors"]
        .as_array()
        .unwrap()
        .iter()
        .map(|m| m["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, expected);
}

/// Every motor file format the command table claims is read, from a bundled curve file, to the
/// figures the catalog's own reading of that file gives.
#[test]
fn every_motor_file_format_is_read() {
    let catalog = Catalog::bundled().unwrap();
    // The first file of the format that reads without a warning, so the text has none.
    let quiet = |format: MotorFile, file: &str| {
        let text = hpr::hpr_motor::catalog::bundled_curve_text(file).unwrap();
        match format {
            MotorFile::Eng => hpr::hpr_motor::eng::parse(text)
                .unwrap()
                .warnings
                .is_empty(),
            _ => hpr::hpr_motor::rse::parse(text)
                .unwrap()
                .warnings
                .is_empty(),
        }
    };
    for format in MotorFile::ALL {
        let (motor, file) = catalog
            .motors
            .iter()
            .find_map(|m| {
                m.curves
                    .iter()
                    .find(|c| c.file.ends_with(format.extension()) && quiet(format, &c.file))
                    .map(|c| (m, c))
            })
            .unwrap();
        let path = curve_file(&file.file);
        assert_eq!(MotorFile::of(&path), Some(format));
        let document = json(&["motors", "show", &path], 0, "motors-show.schema.json");
        let shown = &document["motors"][0];
        assert_eq!(shown["source"]["kind"], "file");
        assert_eq!(shown["source"]["path"], path.as_str());
        assert_eq!(shown["source"]["format"], &format.extension()[1..]);
        let text = hpr::hpr_motor::catalog::bundled_curve_text(&file.file).unwrap();
        let curve = motor.motor(file, text).unwrap();
        assert_eq!(shown["total_impulse_ns"], curve.curve().total_impulse_ns());
        assert_eq!(shown["burn_time_s"], curve.curve().burn_time_s());
        let lines = text_ok(&["motors", "show", &path]);
        assert!(lines.contains(&format!("from {path}\n")), "{lines}");
    }
}

/// A `.eng` file with two motors shows both, and a `0` delay is shown with its warning.
#[test]
fn a_file_with_two_motors_shows_both_with_warnings() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("two.ENG");
    // Invented motors: a triangle and a rectangle of thrust, with round numbers.
    std::fs::write(
        &path,
        "; two test motors\n\
         T10 24 70 0-4 0.01 0.03 Test\n\
         0.0 0.0\n0.5 20.0\n1.0 0.0\n;\n\
         T20 24 70 P 0.02 0.04 Test\n\
         0.0 20.0\n1.0 20.0\n1.0 0.0\n;\n",
    )
    .unwrap();
    let path = path.to_string_lossy().into_owned();
    let document = json(&["motors", "show", &path], 0, "motors-show.schema.json");
    let motors = document["motors"].as_array().unwrap();
    assert_eq!(motors.len(), 2);
    assert_eq!(motors[0]["name"], "T10");
    assert_eq!(motors[0]["total_impulse_ns"], 10.0);
    assert_eq!(motors[0]["peak_thrust_n"], 20.0);
    assert_eq!(
        motors[0]["delays"][0],
        serde_json::json!({"kind": "zero_or_plugged"})
    );
    assert_eq!(motors[1]["name"], "T20");
    assert_eq!(motors[1]["total_impulse_ns"], 20.0);
    assert_eq!(motors[1]["impulse_class"], "D");
    assert_eq!(
        motors[1]["delays"][0],
        serde_json::json!({"kind": "plugged"})
    );
    let warnings = document["warnings"].as_array().unwrap();
    assert!(
        warnings
            .iter()
            .any(|w| w["motor"] == "T10" && w["kind"] == "unusual"),
        "{warnings:?}"
    );
    let lines = streams(&["motors", "show", &path]);
    assert!(lines.out.contains("\nT20 (Test), from "));
    assert!(
        lines
            .err
            .lines()
            .any(|line| line.starts_with("warning: in T10, ")),
        "{}",
        lines.err
    );
}

/// A motor that can't be found or read is an input error, with nothing on standard output.
#[test]
fn a_missing_or_unreadable_motor_is_an_input_error() {
    let dir = tempfile::tempdir().unwrap();
    let broken = dir.path().join("broken.rse");
    std::fs::write(&broken, "<engine-database><engine-list>").unwrap();
    let not_text = dir.path().join("binary.eng");
    std::fs::write(&not_text, [0xff, 0xfe, 0x00]).unwrap();
    let missing = dir.path().join("missing.eng");
    for motor in [
        "Z99999",
        &broken.to_string_lossy(),
        &not_text.to_string_lossy(),
        &missing.to_string_lossy(),
    ] {
        let document = json_error(&["motors", "show", motor], 1, "input");
        assert_eq!(document["error"]["command"], "motors");
        let output = hpr(&["motors", "show", motor]);
        assert_eq!(output.status.code(), Some(1), "{motor}");
        assert!(output.stdout.is_empty(), "{motor}");
        assert!(text(&output.stderr).starts_with("error: "), "{motor}");
    }
}

/// `hpr completions` writes a script for every shell clap_complete knows, naming the commands.
#[test]
fn completions_for_every_shell() {
    for shell in Shell::value_variants() {
        let name = shell.to_string();
        let script = text_ok(&["completions", &name]);
        assert!(
            script.contains("motors") && script.contains("completions"),
            "{name}"
        );
        let document = json(&["completions", &name], 0, "completions.schema.json");
        assert_eq!(document["shell"], name.as_str());
        assert_eq!(document["script"], script.as_str());
        // A script is a file a shell reads, so color never reaches it: zsh needs `#compdef`
        // first.
        assert_eq!(
            text_ok(&["completions", &name, "--color", "always"]),
            script,
            "{name}"
        );
    }
}

/// A wrong command line exits with 2: clap's text on standard error, or an error document.
#[test]
fn usage_errors_exit_with_2() {
    for args in [
        vec!["motors", "shwo"],
        vec!["motors", "show"],
        vec!["motors", "list", "--diameter", "wide"],
        vec!["launch"],
        vec!["completions", "cmd.exe"],
        vec![],
    ] {
        let output = hpr(&args);
        assert_eq!(output.status.code(), Some(2), "{args:?}");
        assert!(output.stdout.is_empty(), "{args:?}");
        assert!(!output.stderr.is_empty(), "{args:?}");
        let document = json_error(&args, 2, "usage");
        assert!(document["error"]["command"].is_null());
    }
}

/// Help and version are answers, not errors: standard output, status 0, even with `--json`.
#[test]
fn help_and_version_print_text() {
    // clap's own `help` command takes command names only, not `--json`.
    assert!(!text_ok(&["help"]).is_empty());
    for args in [["--help"], ["--version"]] {
        let help = text_ok(&args);
        assert!(!help.is_empty());
        let with_json = hpr(&[args[0], "--json"]);
        assert_eq!(with_json.status.code(), Some(0));
        assert_eq!(text(&with_json.stdout), help);
    }
    let help = text_ok(&["--help"]);
    for command in registry::commands() {
        assert!(
            help.contains(&format!("  {} ", command.name)),
            "{}",
            command.name
        );
    }
    assert_eq!(
        text_ok(&["--version"]),
        format!(
            "FusionSpace HPR {} · FS-ACHERNAR · SW · TOOL 001\n",
            env!("CARGO_PKG_VERSION")
        )
    );
}

/// The committed schemas are the ones the output types generate, and no others.
#[test]
fn the_committed_schemas_are_generated() {
    let generated = hpr_cli::schemas();
    let mut committed: Vec<String> = std::fs::read_dir(root().join("schema/cli"))
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|name| name.ends_with(".schema.json"))
        .collect();
    committed.sort();
    let names: Vec<&str> = generated.iter().map(|(name, _)| *name).collect();
    assert_eq!(committed, names);
    for (name, text) in generated {
        let file = std::fs::read_to_string(root().join("schema/cli").join(name)).unwrap();
        assert_eq!(file, text, "{name} is stale: run `cargo xtask cli`");
    }
}

/// The repository's own pod probe with no pods: a single-stage `.ork`, public, with a 29 mm mount
/// and an AeroTech H128W, which the bundled catalog holds.
const PROBE: &str = "validation/fixtures/ork/pod-flights/pods-none.ork";

/// A repository file's path, as a string for the command line.
fn repo_file(path: &str) -> String {
    root().join(path).to_string_lossy().into_owned()
}

/// `a` and `b` hold the same keys and the same numbers, bit for bit (`float_roundtrip` reads the
/// printed numbers back exactly).
fn same_bits(a: &Value, b: &Value, at: &str) {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => {
            let (x, y) = (x.as_f64().unwrap(), y.as_f64().unwrap());
            assert_eq!(x.to_bits(), y.to_bits(), "{at}: {x} != {y}");
        }
        (Value::Object(x), Value::Object(y)) => {
            let keys = |o: &serde_json::Map<String, Value>| o.keys().cloned().collect::<Vec<_>>();
            assert_eq!(keys(x), keys(y), "{at}");
            for (key, value) in x {
                same_bits(value, &y[key], &format!("{at}.{key}"));
            }
        }
        (Value::Array(x), Value::Array(y)) => {
            assert_eq!(x.len(), y.len(), "{at}");
            for (i, (x, y)) in x.iter().zip(y).enumerate() {
                same_bits(x, y, &format!("{at}[{i}]"));
            }
        }
        _ => assert_eq!(a, b, "{at}"),
    }
}

/// `--temperature` flies the 1976 standard shifted to pass through the pad's air (#1199). At a
/// 1,400 m field the standard's air is 5.9 °C; on a 35 °C day, at the standard's pad pressure, it
/// is thinner, so the rocket climbs higher. `hpr sim` flies the library's flight
/// in `Ussa76::anchored` air, says so in its JSON, its text and its note, and `hpr mc`'s nominal
/// flight is the same, its scattered flights in the same air. A pressure alone flies the
/// standard's temperature through it, and both together fly both: each the library's flight.
#[test]
fn a_hot_field_flies_the_standard_shifted_to_its_air() {
    let path = repo_file("validation/designs/synthetic-54mm-three-fin.json");
    let args = |extra: &[&'static str]| {
        let mut args = vec!["sim", path.as_str(), "--elevation", "1400"];
        args.extend(extra);
        args
    };
    let standard = json(&args(&[]), 0, "sim.schema.json");
    let hot = json(&args(&["--temperature", "35"]), 0, "sim.schema.json");
    let apogee_m = |document: &Value| document["summary"]["apogee"]["gain_m"].as_f64().unwrap();
    let (cool_apogee_m, hot_apogee_m) = (apogee_m(&standard), apogee_m(&hot));
    assert!(
        hot_apogee_m > cool_apogee_m,
        "{hot_apogee_m} {cool_apogee_m}"
    );

    // The library's flight in the standard anchored at 308.15 K and the standard's pressure there.
    let standard_air = hpr::hpr_atmos::Ussa76::standard()
        .sample(1400.0)
        .unwrap()
        .air;
    let air = hpr::hpr_atmos::Ussa76::anchored(1400.0, 308.15, standard_air.pressure_pa).unwrap();
    let pad_air = air.sample(1400.0).unwrap().air;
    let environment = hpr::Environment::new(0.0, 0.0, 1400.0)
        .unwrap()
        .with_atmosphere(air);
    let design: hpr::hpr_design::Rocket =
        serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    let (flight, _) = library_flight(design, "i175", "", None, &environment, |b| b);
    same_flight(&hot, &flight);
    assert_eq!(standard["launch"]["atmosphere"], "standard");
    assert_eq!(standard["launch"]["pad_temperature_k"], Value::Null);
    assert_eq!(hot["launch"]["atmosphere"], "standard shifted");
    // Read back at the pad through the same air, so the same figures on every platform; and
    // within rounding of what was given.
    assert_eq!(
        hot["launch"]["pad_temperature_k"].as_f64(),
        Some(pad_air.temperature_k)
    );
    assert_eq!(
        hot["launch"]["pad_pressure_pa"].as_f64(),
        Some(pad_air.pressure_pa)
    );
    assert!((pad_air.temperature_k - 308.15).abs() < 1e-9, "{pad_air:?}");
    assert!(
        (pad_air.pressure_pa - standard_air.pressure_pa).abs() < 1e-6,
        "{pad_air:?}"
    );
    let trust = hot["trust"].as_str().unwrap();
    assert!(
        trust.contains("This flight was flown in the standard atmosphere shifted to the pad's air"),
        "{trust}"
    );
    assert!(!trust.contains("On a day warmer than it"), "{trust}");

    // A pressure alone shifts the standard through it at the standard's temperature, and the
    // note keeps the warm day's caveat.
    let low = json(&args(&["--pressure", "800"]), 0, "sim.schema.json");
    assert_eq!(low["launch"]["atmosphere"], "standard shifted");
    let low_temperature_k = low["launch"]["pad_temperature_k"].as_f64().unwrap();
    assert!(
        (low_temperature_k - standard_air.temperature_k).abs() < 1e-9,
        "{low_temperature_k}"
    );
    let low_pressure_pa = low["launch"]["pad_pressure_pa"].as_f64().unwrap();
    assert!(
        (low_pressure_pa - 80_000.0).abs() < 1e-6,
        "{low_pressure_pa}"
    );
    // The pressure reaches the flight, alone and beside a temperature: each run is the library's
    // flight in the standard anchored at the pad's air, and thinner air flies higher.
    let flown_in = |temperature_k: f64, pressure_pa: f64| {
        let air = hpr::hpr_atmos::Ussa76::anchored(1400.0, temperature_k, pressure_pa).unwrap();
        let environment = hpr::Environment::new(0.0, 0.0, 1400.0)
            .unwrap()
            .with_atmosphere(air);
        let design: hpr::hpr_design::Rocket =
            serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        library_flight(design, "i175", "", None, &environment, |b| b).0
    };
    same_flight(&low, &flown_in(standard_air.temperature_k, 80_000.0));
    assert!(apogee_m(&low) > cool_apogee_m, "{}", apogee_m(&low));
    let both = json(
        &args(&["--temperature", "35", "--pressure", "800"]),
        0,
        "sim.schema.json",
    );
    same_flight(&both, &flown_in(308.15, 80_000.0));
    assert!(apogee_m(&both) > hot_apogee_m, "{}", apogee_m(&both));
    assert!(apogee_m(&both) > apogee_m(&low), "{}", apogee_m(&both));
    let trust = low["trust"].as_str().unwrap();
    assert!(
        trust.contains(
            "This flight was flown at the standard atmosphere's temperature. On a day warmer than \
             it at the site, the rocket can climb higher than this apogee"
        ),
        "{trust}"
    );
    let text = streams(&args(&["--temperature", "35"]));
    assert!(
        text.out.contains(
            "in air of 35.0 °C (95 °F) and 856.0 hPa at the pad: the 1976 standard atmosphere \
             shifted to pass through them"
        ),
        "{}",
        text.out
    );

    // `hpr mc` flies the same air: its nominal flight is `hpr sim`'s.
    let mc = json(
        &[
            "mc",
            path.as_str(),
            "--elevation",
            "1400",
            "--temperature",
            "35",
            "--runs",
            "2",
        ],
        0,
        "mc.schema.json",
    );
    assert_eq!(
        mc["nominal"]["apogee_m"].as_f64(),
        hot["summary"]["apogee"]["height_above_ground_m"].as_f64()
    );
    assert_eq!(mc["launch"]["atmosphere"], "standard shifted");
    // Its scattered flights fly that air too: with one seed, the lowest of the hot day's lies
    // above the highest of the standard day's.
    let scattered = |extra: &[&'static str]| {
        let mut args = vec![
            "mc",
            path.as_str(),
            "--elevation",
            "1400",
            "--runs",
            "8",
            "--impulse-sd",
            "0.02",
            "--seed",
            "7",
        ];
        args.extend(extra);
        json(&args, 0, "mc.schema.json")
    };
    let (cool_runs, hot_runs) = (scattered(&[]), scattered(&["--temperature", "35"]));
    let lowest_hot_m = hot_runs["apogee_m"]["min"].as_f64().unwrap();
    let highest_cool_m = cool_runs["apogee_m"]["max"].as_f64().unwrap();
    assert!(
        cool_runs["apogee_m"]["max"].as_f64() > cool_runs["apogee_m"]["min"].as_f64(),
        "{cool_runs}"
    );
    assert!(
        lowest_hot_m > highest_cool_m,
        "{lowest_hot_m} {highest_cool_m}"
    );
}

/// The shift `--temperature` makes holds at every height, which a real day's warmth does not
/// (`docs/physics/atmosphere.md`, *Offsets and launch-site conditions*). Soundings back the
/// shifted air to 10 km above a hot field, 11 km above sea level at most
/// (`docs/research/hot-day-lapse-above-3km.md`); higher up it grows denser beside the
/// standard's, and a flight far above that reads lower with the warm pad's temperature than
/// without. If the air flown there is denser than the day's too, the apogee reads low: the side
/// that flatters a ceiling (ADR-188). Such a run's note says above what height nothing backs its
/// air, in `hpr sim` and `hpr mc`; a flight that stays below it, a cold pad's and a pressure's
/// alone don't.
#[test]
fn a_high_flight_in_a_warm_pads_air_says_how_high_its_air_was_checked() {
    let path = repo_file("validation/designs/synthetic-54mm-three-fin.json");
    // A motor far too large for the airframe, to climb 20 km: the air is what is under test.
    let high = |extra: &[&'static str]| {
        let mut args = vec![
            "sim",
            path.as_str(),
            "--elevation",
            "1400",
            "--motor",
            "M750W",
            "--accept-design-errors",
            "--no-spread",
        ];
        args.extend(extra);
        json(&args, 0, "sim.schema.json")
    };
    let top_m = |document: &Value| {
        1400.0
            + document["summary"]["apogee"]["height_above_ground_m"]
                .as_f64()
                .unwrap()
    };
    let trust = |document: &Value| document["trust"].as_str().unwrap().to_owned();
    let (standard, hot) = (high(&[]), high(&["--temperature", "35"]));
    // Which way the shift moves it: the hot pad's run reads below the standard's, 20 km up.
    assert!(top_m(&standard) > 20_000.0, "{}", top_m(&standard));
    assert!(top_m(&hot) > 20_000.0, "{}", top_m(&hot));
    assert!(
        top_m(&hot) < top_m(&standard),
        "{} {}",
        top_m(&hot),
        top_m(&standard)
    );
    // From a 1,400 m pad the height is 11 km above sea level, the lower of that and 10 km above
    // the pad.
    let said = "Above 11000 m (36089 ft) above sea level, which this flight reaches, no sounding \
                backs the shifted air: the shift holds all the way up, which a real day's warmth \
                does not, so the air flown there may be denser than the day's, and the rocket can \
                then climb higher than this apogee too. --weather flies the day's air.";
    assert!(trust(&hot).contains(said), "{}", trust(&hot));
    // The same with the pad's pressure given.
    let hot_low = high(&["--temperature", "35", "--pressure", "800"]);
    assert!(
        top_m(&hot_low) < top_m(&high(&["--pressure", "800"])),
        "{}",
        top_m(&hot_low)
    );
    assert!(trust(&hot_low).contains(said), "{}", trust(&hot_low));
    // The height is above sea level: from a 4,000 m pad, a flight that climbs less than 11 km
    // above the pad still passes it.
    let from_a_high_pad = json(
        &[
            "sim",
            path.as_str(),
            "--elevation",
            "4000",
            "--temperature",
            "20",
            "--motor",
            "L1150R",
            "--accept-design-errors",
            "--no-spread",
        ],
        0,
        "sim.schema.json",
    );
    let climbed_m = from_a_high_pad["summary"]["apogee"]["height_above_ground_m"]
        .as_f64()
        .unwrap();
    assert!(
        climbed_m < 11_000.0 && 4000.0 + climbed_m > 11_000.0,
        "{climbed_m}"
    );
    assert!(
        trust(&from_a_high_pad).contains(said),
        "{}",
        trust(&from_a_high_pad)
    );
    // `hpr mc` measures its flights' tops from sea level too.
    let runs_from_a_high_pad = json(
        &[
            "mc",
            path.as_str(),
            "--elevation",
            "4000",
            "--temperature",
            "20",
            "--motor",
            "L1150R",
            "--accept-design-errors",
            "--runs",
            "1",
        ],
        0,
        "mc.schema.json",
    );
    assert!(
        trust(&runs_from_a_high_pad).contains("which the highest of this run's flights reaches"),
        "{}",
        trust(&runs_from_a_high_pad)
    );
    // Not said of a cold pad, of a pressure alone, of standard air, nor of a hot pad's flight
    // that tops out below the height.
    let low_flight = json(
        &[
            "sim",
            path.as_str(),
            "--elevation",
            "1400",
            "--temperature",
            "35",
            "--no-spread",
        ],
        0,
        "sim.schema.json",
    );
    assert!(top_m(&low_flight) < 11_000.0, "{}", top_m(&low_flight));
    for quiet in [
        high(&["--temperature", "-20"]),
        high(&["--pressure", "800"]),
        standard,
        low_flight,
    ] {
        assert!(!trust(&quiet).contains("no sounding backs"), "{quiet}");
        assert!(!trust(&quiet).contains("denser"), "{quiet}");
    }
    // `hpr mc` says it of its highest flight, and prints it.
    let mc = [
        "mc",
        path.as_str(),
        "--elevation",
        "1400",
        "--motor",
        "M685W",
        "--accept-design-errors",
        "--temperature",
        "35",
        "--runs",
        "2",
    ];
    let said_of_runs = said.replace(
        "which this flight reaches",
        "which the highest of this run's flights reaches",
    );
    assert_ne!(said_of_runs, said);
    let document = json(&mc, 0, "mc.schema.json");
    assert!(trust(&document).contains(&said_of_runs), "{document}");
    // The text wraps its note: read it as one line.
    let one_line = |text: String| text.split_whitespace().collect::<Vec<_>>().join(" ");
    let text = one_line(streams(&mc).out);
    assert!(text.contains(&said_of_runs), "{text}");
    let text = one_line(
        streams(&[
            "sim",
            path.as_str(),
            "--elevation",
            "1400",
            "--motor",
            "M750W",
            "--accept-design-errors",
            "--no-spread",
            "--temperature",
            "35",
        ])
        .out,
    );
    assert!(text.contains(said), "{text}");
}

/// The library's flight of a design with `motor` put in the configuration `id`'s one mount, from
/// `builder`'s rail, recorded every 0.01 s as `hpr sim` records it.
fn library_flight(
    design: hpr::hpr_design::Rocket,
    id: &str,
    mount: &str,
    motor: Option<&hpr::Motor>,
    environment: &hpr::Environment,
    launch: impl Fn(hpr::FlightBuilder<'_>) -> hpr::FlightBuilder<'_>,
) -> (hpr::Flight, hpr::hpr_sim::Recorder) {
    library_flight_recovered(design, None, id, mount, motor, environment, launch)
}

/// As [`library_flight`], with the `.ork` file's `recovery` mapped by `hpr::ork::recovery` onto
/// the configuration flown, as a program would.
fn library_flight_recovered(
    design: hpr::hpr_design::Rocket,
    recovery: Option<&hpr::hpr_io::ork::Recovery>,
    id: &str,
    mount: &str,
    motor: Option<&hpr::Motor>,
    environment: &hpr::Environment,
    launch: impl Fn(hpr::FlightBuilder<'_>) -> hpr::FlightBuilder<'_>,
) -> (hpr::Flight, hpr::hpr_sim::Recorder) {
    library_flight_with(
        design,
        recovery,
        id,
        mount,
        motor,
        environment,
        launch,
        |_| None,
    )
}

/// [`library_flight_recovered`], with one more device flown after the file's where `more` gives
/// one from them.
#[expect(clippy::too_many_arguments, reason = "a test's flight, spelled out")]
fn library_flight_with(
    mut design: hpr::hpr_design::Rocket,
    recovery: Option<&hpr::hpr_io::ork::Recovery>,
    id: &str,
    mount: &str,
    motor: Option<&hpr::Motor>,
    environment: &hpr::Environment,
    launch: impl Fn(hpr::FlightBuilder<'_>) -> hpr::FlightBuilder<'_>,
    more: impl Fn(&[hpr::Device]) -> Option<hpr::Device>,
) -> (hpr::Flight, hpr::hpr_sim::Recorder) {
    use hpr::hpr_design::{Configuration, Ignition, MountedMotor};
    if let Some(motor) = motor {
        design.configurations.retain(|c| c.id != id);
        design.configurations.push(Configuration {
            id: id.to_owned(),
            name: String::new(),
            motors: vec![MountedMotor {
                mount: mount.to_owned(),
                designation: motor.designation().to_owned(),
                diameter_m: motor.diameter_m(),
                length_m: motor.length_m(),
                motor: motor.solid_motor().clone(),
                delay: motor.delay(),
                ignition: Ignition::Launch,
                failed_tubes: Vec::new(),
            }],
        });
    }
    let mut devices = recovery.map_or_else(Vec::new, |recovery| {
        let assembly = design.assemble(id).unwrap();
        hpr::ork::recovery(recovery, &design, &assembly)
            .unwrap()
            .devices
    });
    devices.extend(more(&devices));
    let mut rocket = hpr::Rocket::from_design(design, id).unwrap();
    for device in devices {
        rocket.add_parachute(device);
    }
    let mut recorder = hpr::hpr_sim::Recorder::new(
        hpr::hpr_sim::Channel::ALL.to_vec(),
        Some(hpr_cli::sim::DEFAULT_INTERVAL_S),
    )
    .unwrap();
    let flight = launch(hpr::Flight::builder(
        &rocket,
        environment,
        hpr_cli::sim::DEFAULT_RAIL_LENGTH_M,
    ))
    .fly_with(&mut recorder)
    .unwrap();
    (flight, recorder)
}

/// The probe read as the library reads it, with its default configuration's id and mount.
fn probe_design() -> (hpr::hpr_design::Rocket, String, String) {
    ork_design(&std::fs::read(repo_file(PROBE)).unwrap())
}

/// A `.ork` file's bytes read as the library reads them, with the default configuration's id and
/// mount.
fn ork_design(bytes: &[u8]) -> (hpr::hpr_design::Rocket, String, String) {
    let file = hpr::hpr_io::ork::read(bytes).unwrap().value;
    let design = hpr::hpr_io::ork::design(&file).value;
    let configuration = design.motors.default_configuration().unwrap();
    let id = configuration.id.clone();
    let mount = configuration.motors[0].mount.clone();
    (design.rocket, id, mount)
}

/// Checks `document`'s summary and events against the library's flight, bit for bit.
fn same_flight(document: &Value, flight: &hpr::Flight) {
    let mut summary = serde_json::to_value(flight.summary()).unwrap();
    // The library names its variants as Rust does; the command's schema, in snake case.
    summary["termination"] = "ground_hit".into();
    assert_eq!(
        flight.result().termination,
        hpr::hpr_sim::Termination::GroundHit
    );
    // Each peak's mark is the command's own: whether it came after apogee.
    let mut printed = document["summary"].clone();
    let apogee_s = summary["apogee"]["time_s"].as_f64().unwrap();
    let mut marked = 0;
    for (key, value) in printed.as_object_mut().unwrap() {
        if let Some(peak) = value.as_object_mut()
            && let Some(after) = peak.remove("after_apogee")
        {
            let time_s = peak["time_s"].as_f64().unwrap();
            assert_eq!(after, time_s > apogee_s, "{key}");
            marked += 1;
        }
    }
    assert!(marked >= 6, "{marked} peaks marked");
    same_bits(&printed, &summary, "summary");
    let events = document["events"].as_array().unwrap();
    assert_eq!(events.len(), flight.result().events.len());
    for (printed, event) in events.iter().zip(&flight.result().events) {
        let sample = &event.sample;
        for (key, value) in [
            ("time_s", sample.time_s),
            ("height_above_ground_m", sample.height_above_ground_m),
            ("speed_m_s", sample.cg_velocity_enu_m_s.length()),
        ] {
            assert_eq!(
                printed[key].as_f64().unwrap().to_bits(),
                value.to_bits(),
                "{key}"
            );
        }
    }
}

/// M4.2b's bullet: a public `.ork` flown by `hpr sim` gives the library's flight bit for bit,
/// and its JSON validates. The probe's own motor has no bundled curve, so the catalog's H54 flies
/// in its mount, as `--motor H54` asks; the library is called as a program would call it.
#[test]
fn sim_flies_a_public_ork_as_the_library_does() {
    let folder = tempfile::tempdir().unwrap();
    let csv = folder.path().join("flight.csv");
    let csv_arg = csv.to_string_lossy().into_owned();
    let design = repo_file(PROBE);
    let document = json(
        &["sim", &design, "--motor", "H54", "--export", &csv_arg],
        0,
        "sim.schema.json",
    );

    let (rocket, id, mount) = probe_design();
    let motor = hpr::Motor::from_catalog("H54").unwrap();
    let environment = hpr::Environment::new(0.0, 0.0, 0.0).unwrap();
    let (flight, recorder) = library_flight(rocket, &id, &mount, Some(&motor), &environment, |b| b);
    same_flight(&document, &flight);
    // The recording, every value printed to its last bit.
    let written = std::fs::read_to_string(&csv).unwrap();
    assert_eq!(written, hpr::hpr_sim::export::csv(&recorder).unwrap());
    assert_eq!(document["exports"][0]["rows"], recorder.rows().len());
    assert_eq!(document["exports"][0]["format"], "csv");

    assert_eq!(document["design"]["file"], "pods-none.ork");
    assert_eq!(document["design"]["format"], "ork");
    assert_eq!(document["design"]["configuration"], id.as_str());
    assert_eq!(document["motors"][0]["designation"], "168H54-10A");
    assert_eq!(document["motors"][0]["mount"], mount.as_str());
    assert_eq!(document["motors"][0]["source"]["kind"], "catalog");
    // The catalog's as-of date, as `hpr motors list` gives it: the day its files were downloaded.
    let as_of = &Catalog::bundled().unwrap().snapshot.captured;
    assert_eq!(document["motors"][0]["source"]["as_of"], as_of.as_str());
    assert_eq!(document["launch"]["rail_length_m"], 1.5);
    let notes = document["notes"].as_array().unwrap();
    assert!(
        notes[0].as_str().unwrap().contains("no recovery device"),
        "{notes:?}"
    );
    // The apogee is well above the rail, and the text says what the JSON says.
    let apogee = flight.apogee_m().unwrap();
    assert!(apogee > 100.0, "{apogee}");
    let text = streams(&["sim", &design, "--motor", "H54"]).out;
    assert!(
        text.contains(&format!(
            "\napogee                {apogee:.1} m ({:.0} ft) above the site",
            apogee / FOOT_M
        )),
        "{text}"
    );
    // The text writes the day in words, as a sentence does; the JSON keeps it as stored.
    assert!(
        text.contains(&format!(
            "168H54-10A (from the bundled catalog, as of {})",
            dates::in_words(as_of)
        )),
        "{text}"
    );
}

/// A stage whose overrides don't cover its parts flies (ADR-335, M2.3d4). The design is the
/// OpenRocket probe with a 2 kg mass override and a center of gravity override at 0.4 m, each
/// with its flag `false`, as `stage_added_mass.py` wrote it. `hpr sim` reads it with no warning,
/// lists its configuration as one that flies, and gives the library's flight bit for bit. The
/// library's design holds the 2 kg as the stage's added mass, at the override's station. Beside
/// the same airframe with no override, on the same motor, it leaves the rail slower and peaks
/// lower.
#[test]
fn sim_flies_a_ork_stage_whose_override_adds_to_its_parts() {
    let record: Value = serde_json::from_str(
        &std::fs::read_to_string(repo_file(
            "validation/fixtures/ork/openrocket-stage-added-mass.json",
        ))
        .unwrap(),
    )
    .unwrap();
    let folder = tempfile::tempdir().unwrap();
    let written = |name: &str, question: &str| {
        let path = folder.path().join(name);
        let document = record["probes"][question]["document"].as_str().unwrap();
        std::fs::write(&path, document).unwrap();
        path.to_string_lossy().into_owned()
    };
    let added = written("added.ork", "both overrides on the stage, not its parts");
    let bare = written("bare.ork", "no override");

    let document = json(&["sim", &added, "--motor", "H54"], 0, "sim.schema.json");
    assert_eq!(document["warnings"], serde_json::json!([]), "{document:#}");
    let configurations = document["design"]["configurations"].as_array().unwrap();
    assert_eq!(configurations.len(), 1);
    assert_eq!(configurations[0]["flies"], true);
    assert_eq!(configurations[0]["not_flown"], Value::Null);

    let (rocket, id, mount) = ork_design(&std::fs::read(&added).unwrap());
    assert_eq!(
        rocket.stages[0].added_mass,
        Some(hpr::hpr_design::AddedMass {
            mass_kg: 2.0,
            cg_aft_m: Some(0.4),
        })
    );
    assert_eq!(rocket.stages[0].overrides, Default::default());
    let motor = hpr::Motor::from_catalog("H54").unwrap();
    let environment = hpr::Environment::new(0.0, 0.0, 0.0).unwrap();
    let (flight, _) = library_flight(rocket, &id, &mount, Some(&motor), &environment, |b| b);
    same_flight(&document, &flight);

    let lighter = json(&["sim", &bare, "--motor", "H54"], 0, "sim.schema.json");
    let figure =
        |document: &Value, path: [&str; 2]| document["summary"][path[0]][path[1]].as_f64().unwrap();
    for path in [["rail_exit_speed_m_s", "value"], ["apogee", "gain_m"]] {
        let (heavy, light) = (figure(&document, path), figure(&lighter, path));
        assert!(
            heavy > 0.0 && heavy < 0.5 * light,
            "{path:?}: {heavy} {light}"
        );
    }
}

/// A stage whose overrides state its center beside the parts they cover warns of its inertia
/// (#1424, M10.2b27), and a parallel stage whose override covers its boosters warns of the
/// rocket's (#1432): each a `warning: flight, issue #N:` line, and an entry of kind `flight` in
/// the JSON naming the stage. The designs are OpenRocket's probes, `stage_added_mass.py`'s with a
/// 2 kg added mass beside a center at 0.4 m that covers the parts, and `added_mass_placement.py`'s
/// three boosters beside an airframe with an H128W, given a 2 kg mass override on the boosters'
/// stage whose flag says it covers them. The same airframes with no override warn of neither.
#[test]
fn sim_warns_of_the_inertia_beside_a_stage_override_that_covers_its_parts() {
    let record = |name: &str| -> Value {
        serde_json::from_str(
            &std::fs::read_to_string(repo_file(&format!("validation/fixtures/ork/{name}")))
                .unwrap(),
        )
        .unwrap()
    };
    let (stages, placements) = (
        record("openrocket-stage-added-mass.json"),
        record("openrocket-added-mass-placement.json"),
    );
    let folder = tempfile::tempdir().unwrap();
    let written = |name: &str, document: &str| {
        let path = folder.path().join(name);
        std::fs::write(&path, document).unwrap();
        path.to_string_lossy().into_owned()
    };
    let document_of = |record: &Value, question: &str| {
        record["probes"][question]["document"]
            .as_str()
            .unwrap()
            .to_owned()
    };
    let issues = |document: &Value| -> Vec<(u64, String, Vec<String>)> {
        document["issues"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|issue| matches!(issue["issue"].as_u64(), Some(1424 | 1432)))
            .map(|issue| {
                (
                    issue["issue"].as_u64().unwrap(),
                    issue["kind"].as_str().unwrap().to_owned(),
                    issue["parts"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|part| part.as_str().unwrap().to_owned())
                        .collect(),
                )
            })
            .collect()
    };
    let stage_id = "00000000-0000-4000-8000-000000000099";
    let centered = written(
        "centered.ork",
        &document_of(
            &stages,
            "a mass override on the stage, not its parts, and a center that covers them",
        ),
    );
    let document = json(&["sim", &centered, "--motor", "H54"], 0, "sim.schema.json");
    assert_eq!(
        issues(&document),
        [(1424, "flight".to_owned(), vec![stage_id.to_owned()])]
    );
    let text = streams(&["sim", &centered, "--motor", "H54", "--color", "never"]).both();
    assert!(
        text.contains("warning: flight, issue #1424: a stage states its mass or center of gravity"),
        "{text}"
    );
    let bare = written("bare.ork", &document_of(&stages, "no override"));
    let document = json(&["sim", &bare, "--motor", "H54"], 0, "sim.schema.json");
    assert_eq!(issues(&document), []);

    let boosters = document_of(
        &placements,
        "three boosters, a motor in the airframe and no override",
    );
    let opening =
        "<parallelstage><name>Boosters</name><id>00000000-0000-4000-8000-000000000020</id>";
    assert_eq!(boosters.matches(opening).count(), 1);
    let covered = written(
        "covered.ork",
        &boosters.replacen(
            opening,
            &format!(
                "{opening}<overridemass>2.0</overridemass>\
                 <overridesubcomponentsmass>true</overridesubcomponentsmass>"
            ),
            1,
        ),
    );
    let document = json(&["sim", &covered], 0, "sim.schema.json");
    assert_eq!(
        issues(&document),
        [(
            1432,
            "flight".to_owned(),
            vec!["00000000-0000-4000-8000-000000000020".to_owned()]
        )]
    );
    let text = streams(&["sim", &covered, "--color", "never"]).both();
    assert!(
        text.contains("warning: flight, issue #1432: a parallel stage states its mass"),
        "{text}"
    );
    let bare = written("bare-boosters.ork", &boosters);
    let document = json(&["sim", &bare], 0, "sim.schema.json");
    assert_eq!(issues(&document), []);
}

/// The roll damping's and the Earth's rate's warnings print where `hpr sim` flies (M10.2b34,
/// ADR-446). The 54 mm test design, its fins with no cant, warns of #1521 alone: the Earth turns
/// in its flight. With its fins canted 1°, it warns of #1033 too, naming the fin set, as a
/// `warning: flight, issue #1033:` line. It stays under Mach 1.5, so not of #1348.
#[test]
fn sim_warns_of_the_roll_damping_on_canted_fins_and_of_the_earths_rate() {
    let design: Value = serde_json::from_str(
        &std::fs::read_to_string(repo_file(
            "validation/designs/synthetic-54mm-three-fin.json",
        ))
        .unwrap(),
    )
    .unwrap();
    let folder = tempfile::tempdir().unwrap();
    let written = |name: &str, design: &Value| {
        let path = folder.path().join(name);
        std::fs::write(&path, serde_json::to_string(design).unwrap()).unwrap();
        path.to_string_lossy().into_owned()
    };
    let turning_issues = |document: &Value| -> Vec<(u64, String, Vec<String>)> {
        document["issues"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|issue| matches!(issue["issue"].as_u64(), Some(1033 | 1348 | 1521)))
            .map(|issue| {
                (
                    issue["issue"].as_u64().unwrap(),
                    issue["kind"].as_str().unwrap().to_owned(),
                    issue["parts"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|part| part.as_str().unwrap().to_owned())
                        .collect(),
                )
            })
            .collect()
    };
    // Every fin set's cant, wherever it sits in the tree; the ids of the sets set.
    fn cant(value: &mut Value, cant_rad: f64, ids: &mut Vec<String>) {
        match value {
            Value::Object(map) => {
                let id = map.get("id").and_then(Value::as_str).map(str::to_owned);
                if let Some(Value::Object(part)) = map.get_mut("part")
                    && let Some(Value::Object(fins)) = part.get_mut("fin_set")
                {
                    fins.insert("cant_rad".to_owned(), Value::from(cant_rad));
                    ids.extend(id);
                }
                for child in map.values_mut() {
                    cant(child, cant_rad, ids);
                }
            }
            Value::Array(items) => {
                for item in items {
                    cant(item, cant_rad, ids);
                }
            }
            _ => {}
        }
    }
    let drawn = written("drawn.json", &design);
    let document = json(&["sim", &drawn], 0, "sim.schema.json");
    assert_eq!(
        turning_issues(&document),
        [(1521, "flight".to_owned(), Vec::new())]
    );

    let mut canted = design;
    let mut fins = Vec::new();
    cant(&mut canted, 1.0_f64.to_radians(), &mut fins);
    assert!(!fins.is_empty());
    let path = written("canted.json", &canted);
    let document = json(&["sim", &path], 0, "sim.schema.json");
    assert_eq!(
        turning_issues(&document),
        [
            (1033, "flight".to_owned(), fins),
            (1521, "flight".to_owned(), Vec::new()),
        ]
    );
    let text = streams(&["sim", &path, "--color", "never"]).both();
    for line in [
        "warning: flight, issue #1033: canted fins spin the rocket",
        "warning: flight, issue #1521: the rotational equations take the launch frame",
    ] {
        assert!(text.contains(line), "{text}");
    }
}

/// A rail-exit speed that reads high warns where `hpr sim` prints it (M10.2b18, ADR-440): the
/// 54 mm test design, whose two rail buttons set its rail exit, doesn't warn as drawn, and with its
/// buttons taken off it warns of #1201, naming no part.
#[test]
fn sim_warns_where_its_rail_exit_speed_reads_high() {
    let design = three_fin_54mm();
    let folder = tempfile::tempdir().unwrap();
    let sim = |name: &str, design: &Value| {
        let path = folder.path().join(name);
        std::fs::write(&path, serde_json::to_string(design).unwrap()).unwrap();
        let path = path.to_string_lossy().into_owned();
        (json(&["sim", &path], 0, "sim.schema.json"), path)
    };
    let rail_issues = |document: &Value| -> Vec<(String, Value)> {
        document["issues"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|issue| issue["issue"] == 1201)
            .map(|issue| {
                let kind = issue["kind"].as_str().unwrap().to_owned();
                (kind, issue["parts"].clone())
            })
            .collect()
    };
    let (document, _) = sim("drawn.json", &design);
    assert_eq!(rail_issues(&document), []);

    let mut bare = design;
    bare["stages"][0]["components"][1]["children"]
        .as_array_mut()
        .unwrap()
        .retain(|child| child["part"].get("rail_button").is_none());
    let (document, path) = sim("bare.json", &bare);
    assert_eq!(
        rail_issues(&document),
        [("flight".to_owned(), serde_json::json!([]))]
    );
    let text = streams(&["sim", &path, "--color", "never"]).both();
    assert!(
        text.contains("warning: flight, issue #1201: the design has no rail button or launch lug"),
        "{text}"
    );
}

/// `hpr mc` counts each known issue over its flights (#1264). The 54 mm test design on an H170M
/// tops out at Mach 0.967. With its impulse scattered 5%, some of 24 flights pass Mach 1, and only
/// those meet the whole drag's issue faster than sound (#1513). The count is checked against the
/// export's own top Mach numbers, and the line names the first such flight. An issue every flight
/// meets, the skin friction's (#18), says so of the nominal flight and all 24.
#[test]
fn mc_counts_each_known_issue_over_its_flights() {
    let design = repo_file("validation/designs/synthetic-54mm-three-fin.json");
    let folder = tempfile::tempdir().unwrap();
    let csv = folder.path().join("runs.csv");
    let args = [
        "mc",
        &design,
        "--motor",
        "I200W",
        "--runs",
        "24",
        "--seed",
        "1",
        "--impulse-sd",
        "0.05",
        "--export",
        csv.to_str().unwrap(),
    ];
    let document = json(&args, 0, "mc.schema.json");
    let table = std::fs::read_to_string(&csv).unwrap();
    let mut rows = table.lines();
    let top_mach = rows
        .next()
        .unwrap()
        .split(',')
        .position(|column| column == "max mach")
        .unwrap();
    let supersonic: Vec<usize> = rows
        .enumerate()
        .filter(|(_, row)| {
            let mach: f64 = row.split(',').nth(top_mach).unwrap().parse().unwrap();
            mach > 1.0
        })
        .map(|(index, _)| index)
        .collect();
    assert!((1..24).contains(&supersonic.len()), "{supersonic:?}");
    assert_eq!(document["failed"]["count"], 0);

    let counts = document["issue_counts"].as_array().unwrap();
    let count = |issue: u64| {
        let of: Vec<&Value> = counts
            .iter()
            .filter(|count| count["warning"]["issue"] == issue)
            .collect();
        let [count] = of[..] else {
            panic!("#{issue}: {of:?}");
        };
        count
    };
    let whole_drag = count(1513);
    assert_eq!(whole_drag["nominal"], false);
    assert_eq!(whole_drag["flights"], supersonic.len());
    assert_eq!(whole_drag["first_flight"], supersonic[0]);
    assert_eq!(whole_drag["failed"], 0);
    // The figures are that flight's: its top Mach number, past 1.
    assert!(whole_drag["warning"]["max_mach"]["value"].as_f64().unwrap() > 1.0);
    let friction = count(18);
    assert_eq!(friction["nominal"], true);
    assert_eq!(friction["flights"], 24);
    assert_eq!(friction["up_to"], 1.0);
    // The nominal flight's issues are the counts' first, in the same order.
    let nominal: Vec<&Value> = counts
        .iter()
        .filter(|count| count["nominal"] == true)
        .map(|count| &count["warning"])
        .collect();
    let issues: Vec<&Value> = document["issues"].as_array().unwrap().iter().collect();
    assert_eq!(nominal, issues);

    let text = streams(&args).err;
    let up_to = whole_drag["up_to"].as_f64().unwrap();
    // The bound: P(X ≤ n) of 24 at it is 5%.
    let at_most = |p: f64| -> f64 {
        let mut term = (1.0 - p).powi(24);
        let mut sum = term;
        for k in 0..supersonic.len() {
            // Cast: counts of 24.
            term *= (24 - k) as f64 / (k + 1) as f64 * p / (1.0 - p);
            sum += term;
        }
        sum
    };
    assert!((at_most(up_to) - 0.05).abs() < 1e-9, "{up_to}");
    let line = format!(
        "warning: drag of {} of 24 scattered flights, not the nominal one, up to ",
        supersonic.len()
    );
    let first = format!(" at 95%, first in flight {}, issue #1513: ", supersonic[0]);
    assert!(
        text.lines()
            .any(|each| each.starts_with(&line) && each.contains(&first)),
        "{text}"
    );
    assert!(
        text.contains("warning: drag of the nominal flight and 24 of 24 scattered, issue #18: "),
        "{text}"
    );
}

/// `hpr mc` counts a streamer past its drag's fit apart from a motor's curve flown as measured,
/// though #1264 is both and `hpr sim` prints them as one line. The Level 1 guide's rocket falls on a
/// 9 cm by 1 m streamer in place of its parachute, past the 12 m/s OpenRocket's correlation was
/// fitted to.
#[test]
fn mc_counts_a_streamer_past_its_fit_apart_from_the_motors_curve() {
    let guide = repo_file("validation/fixtures/ork/guides/level-1.ork");
    let file = std::fs::read_to_string(guide).unwrap();
    let (before, rest) = file.split_once("<parachute>").unwrap();
    let (_, after) = rest.split_once("</parachute>").unwrap();
    let streamer = "<streamer><name>Streamer</name><id>6a1d0000-0000-4000-8000-000000000005</id>\
        <axialoffset method=\"top\">0.05</axialoffset><packedlength>0.10</packedlength>\
        <packedradius>0.03</packedradius><cd>auto</cd>\
        <material type=\"surface\" density=\"0.067\">Ripstop nylon</material>\
        <deployevent>ejection</deployevent><deploydelay>0.0</deploydelay>\
        <striplength>1.0</striplength><stripwidth>0.09</stripwidth></streamer>";
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("streamer.ork");
    std::fs::write(&path, format!("{before}{streamer}{after}")).unwrap();
    let path = path.to_str().unwrap();
    let document = json(&["sim", path], 0, "sim.schema.json");
    let past_a_fit = |issues: &Value| -> Vec<String> {
        issues
            .as_array()
            .unwrap()
            .iter()
            .filter(|issue| issue["issue"] == 1264)
            .map(|issue| issue["message"].as_str().unwrap().to_owned())
            .collect()
    };
    let [both] = &past_a_fit(&document["issues"])[..] else {
        panic!("{document}");
    };
    assert!(both.contains("the streamer `Streamer` flies"), "{both}");
    assert!(both.contains(" to 12.0 m/s it was fitted over"), "{both}");
    assert!(
        both.contains("motor's thrust is flown as its curve was measured"),
        "{both}"
    );

    let args = ["mc", path, "--runs", "4", "--drag-sd", "0.05"];
    let document = json(&args, 0, "mc.schema.json");
    let counts: Vec<&Value> = document["issue_counts"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|count| count["warning"]["issue"] == 1264)
        .collect();
    let [streamer, motor] = counts[..] else {
        panic!("{counts:?}");
    };
    for (count, says, not) in [
        (streamer, "the streamer `Streamer` flies", "motor's thrust"),
        (motor, "a motor's thrust is flown", "streamer"),
    ] {
        assert_eq!(
            (&count["nominal"], &count["flights"]),
            (&true.into(), &4.into())
        );
        let message = count["warning"]["message"].as_str().unwrap();
        assert!(
            message.contains(says) && !message.contains(not),
            "{message}"
        );
    }
    let text = streams(&args).err;
    let line = "warning: flight of the nominal flight and 4 of 4 scattered, issue #1264: ";
    assert_eq!(text.matches(line).count(), 2, "{text}");
}

/// A motor mount past its motor's nozzle shortens the rail's travel `hpr sim` prints a rail-exit
/// speed from (#1494): the rocket stands on it. The 54 mm test design's mount ends flush with the
/// tube, its motor 5 mm out. With the mount moved 15 mm past the tube, the travel is 10 mm shorter
/// and the rocket leaves the rail 0.09 m/s slower, at the same airspeed whether the motor is flush
/// with the mount or 10 mm inside it. Measured from the nozzle, the recessed motor's would read
/// that much higher. (Moved 20 mm, the mount would leave its forward centering ring, whose
/// automatic bore then closes and adds 5 g.)
///
/// The printed speed is the mass center's, which also moves along the body as propellant burns:
/// 0.61 mm/s less with the motor 10 mm further forward. That is δ·(ṁ/M)·(1 − m/M), for a burn rate
/// ṁ of 0.1036 kg/s, a motor m of 0.426 kg and a rocket M of 0.837 kg at the rail's end.
#[test]
fn sim_measures_the_rail_from_a_mount_past_the_nozzle() {
    let design = three_fin_54mm();
    let folder = tempfile::tempdir().unwrap();
    let rail_exit_m_s = |name: &str, design: &Value| {
        let path = folder.path().join(name);
        std::fs::write(&path, serde_json::to_string(design).unwrap()).unwrap();
        let document = json(&["sim", &path.to_string_lossy()], 0, "sim.schema.json");
        let events = document["events"].as_array().unwrap();
        let exit = events.iter().find(|e| e["kind"] == "rail_exit").unwrap();
        (
            document["summary"]["rail_exit_speed_m_s"]["value"]
                .as_f64()
                .unwrap(),
            exit["airspeed_m_s"].as_f64().unwrap(),
        )
    };
    let past_the_tube = |overhang_m: f64| {
        let mut design = design.clone();
        let mount = design["stages"][0]["components"][1]["children"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .find(|child| child["id"] == "sustainer-motor-mount")
            .unwrap();
        mount["position"]["aft_offset_m"] = 0.015.into();
        mount["motor_mount"]["overhang_m"] = overhang_m.into();
        design
    };
    let (drawn, _) = rail_exit_m_s("drawn.json", &design);
    let (flush, flush_air) = rail_exit_m_s("flush.json", &past_the_tube(0.0));
    let (recessed, recessed_air) = rail_exit_m_s("recessed.json", &past_the_tube(-0.01));
    assert!(
        (drawn - flush - 0.093).abs() < 1e-3,
        "{drawn} against {flush} m/s"
    );
    assert!(
        (recessed_air - flush_air).abs() < 1e-6,
        "airspeed {recessed_air} m/s with the motor inside the mount, {flush_air} flush with it"
    );
    assert!(
        (flush - recessed - 0.000_607).abs() < 5e-6,
        "{recessed} m/s with the motor inside the mount, {flush} flush with it"
    );
}

/// The 54 mm test design, as JSON.
fn three_fin_54mm() -> Value {
    let path = repo_file("validation/designs/synthetic-54mm-three-fin.json");
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

/// A parallel stage whose overrides don't cover its parts flies (ADR-341, M2.3d10). The designs
/// are OpenRocket probes of three boosters beside an airframe with an AeroTech H128W, dropped
/// half a second after launch, as `added_mass_placement.py` wrote them: one with a 2 kg mass
/// override on the parallel stage whose flag is `false`, one with a center of gravity override
/// at 0.1 m beside it whose flag is `false` too. `hpr sim` reads each with no warning but the
/// motor curve's, and lists its configuration as one that flies. The library's design holds
/// the 2 kg as the parallel stage's added mass. Beside the same rocket with no override, each
/// leaves the rail slower and peaks lower, and its boosters, which take the 2 kg with them, land
/// faster.
///
/// The stage the boosters hang on flies with such a mass at a station too. The same airframe
/// with the recorded probe's override tags on that stage (2 kg, 0.4 m, both flags `false`) is
/// read with no other warning, holds the 2 kg as that stage's added mass, leaves the rail slower
/// and peaks lower, and its boosters land within 10% of their speed with no override.
#[test]
fn sim_flies_a_ork_parallel_stage_whose_override_adds_to_its_parts() {
    let record: Value = serde_json::from_str(
        &std::fs::read_to_string(repo_file(
            "validation/fixtures/ork/openrocket-added-mass-placement.json",
        ))
        .unwrap(),
    )
    .unwrap();
    let folder = tempfile::tempdir().unwrap();
    let written = |name: &str, question: &str| {
        let path = folder.path().join(name);
        let question = format!("three boosters, a motor in the airframe and {question}");
        let document = record["probes"][&question]["document"].as_str().unwrap();
        std::fs::write(&path, document).unwrap();
        path.to_string_lossy().into_owned()
    };
    let figures = |document: &Value| {
        let summary = &document["summary"];
        let landings = summary["body_landings"].as_array().unwrap();
        assert_eq!(landings.len(), 1, "{document:#}");
        [
            summary["rail_exit_speed_m_s"]["value"].as_f64().unwrap(),
            summary["apogee"]["gain_m"].as_f64().unwrap(),
            landings[0]["ground_hit_speed_m_s"].as_f64().unwrap(),
        ]
    };
    let bare = written("bare.ork", "no override");
    let [light_rail, light_apogee, light_landing] =
        figures(&json(&["sim", &bare], 0, "sim.schema.json"));

    for (name, question, station) in [
        (
            "mass.ork",
            "a mass override on the parallel stage, not its parts",
            None,
        ),
        (
            "both.ork",
            "both overrides on the parallel stage, not its parts",
            Some(0.1),
        ),
    ] {
        let added = written(name, question);
        let document = json(&["sim", &added], 0, "sim.schema.json");
        let warnings = document["warnings"].as_array().unwrap();
        assert!(
            warnings.iter().all(|warning| warning["message"]
                .as_str()
                .unwrap()
                .starts_with("H128W's curve file")),
            "{warnings:#?}"
        );
        let configurations = document["design"]["configurations"].as_array().unwrap();
        assert_eq!(configurations.len(), 1);
        assert_eq!(configurations[0]["flies"], true);
        assert_eq!(configurations[0]["not_flown"], Value::Null);

        let (rocket, ..) = ork_design(&std::fs::read(&added).unwrap());
        assert_eq!(rocket.stages.len(), 2);
        assert!(rocket.stages[1].parallel.is_some());
        assert_eq!(
            rocket.stages[1].added_mass,
            Some(hpr::hpr_design::AddedMass {
                mass_kg: 2.0,
                cg_aft_m: station,
            })
        );
        assert_eq!(rocket.stages[1].overrides, Default::default());
        assert_eq!(rocket.stages[0].added_mass, None);

        let [rail, apogee, landing] = figures(&document);
        assert!(rail > 0.0 && rail < 0.5 * light_rail, "{rail} {light_rail}");
        assert!(
            apogee > 0.0 && apogee < 0.8 * light_apogee,
            "{apogee} {light_apogee}"
        );
        assert!(landing > 2.0 * light_landing, "{landing} {light_landing}");
    }

    // The stage the boosters hang on, with 2 kg at a station. The recorded probe of it has no
    // motor, so its override tags go on the motor's airframe, where the oracle script writes
    // them: after the stage's id.
    let stage_id = "<id>00000000-0000-4000-8000-000000000099</id>";
    let on_the_core = "three boosters and both overrides on the stage they hang on, not its parts";
    let recorded = record["probes"][on_the_core]["document"].as_str().unwrap();
    let from = recorded.find(stage_id).unwrap() + stage_id.len();
    let tags = &recorded[from..from + recorded[from..].find("<subcomponents>").unwrap()];
    for tag in [
        "<overridemass>2.0</overridemass>",
        "<overridecg>0.4</overridecg>",
        "<overridesubcomponentsmass>false</overridesubcomponentsmass>",
        "<overridesubcomponentscg>false</overridesubcomponentscg>",
    ] {
        assert!(tags.contains(tag), "{tags}");
    }
    let airframe = std::fs::read_to_string(&bare).unwrap();
    assert_eq!(airframe.matches(stage_id).count(), 1);
    let core = folder.path().join("core.ork");
    std::fs::write(
        &core,
        airframe.replace(stage_id, &format!("{stage_id}{tags}")),
    )
    .unwrap();
    let core = core.to_string_lossy().into_owned();
    let document = json(&["sim", &core], 0, "sim.schema.json");
    let warnings = document["warnings"].as_array().unwrap();
    assert!(
        warnings.iter().all(|warning| warning["message"]
            .as_str()
            .unwrap()
            .starts_with("H128W's curve file")),
        "{warnings:#?}"
    );
    assert_eq!(document["design"]["configurations"][0]["flies"], true);
    let (rocket, ..) = ork_design(&std::fs::read(&core).unwrap());
    assert_eq!(
        rocket.stages[0].added_mass,
        Some(hpr::hpr_design::AddedMass {
            mass_kg: 2.0,
            cg_aft_m: Some(0.4),
        })
    );
    assert_eq!(rocket.stages[0].overrides, Default::default());
    assert_eq!(rocket.stages[1].added_mass, None);
    let [rail, apogee, landing] = figures(&document);
    assert!(rail > 0.0 && rail < 0.5 * light_rail, "{rail} {light_rail}");
    assert!(
        apogee > 0.0 && apogee < 0.8 * light_apogee,
        "{apogee} {light_apogee}"
    );
    // The boosters drop as light as they were: the mass stays with the stage that carries it.
    assert!(
        landing > 0.9 * light_landing && landing < 1.1 * light_landing,
        "{landing} {light_landing}"
    );
}

/// The `.ork` text of the library's staging example, `ork_two_stage`: two stages, an Estes F15 in
/// each, the booster dropping away at its burnout.
fn two_stage_ork() -> String {
    let example =
        std::fs::read_to_string(root().join("crates/hpr/examples/ork_two_stage.rs")).unwrap();
    let start = example.find("r#\"").unwrap() + 3;
    let end = example[start..].find("\"#").unwrap() + start;
    example[start..end].to_owned()
}

/// A parachute's `.ork` text, opening at apogee.
fn apogee_parachute(name: &str, diameter_m: f64) -> String {
    format!(
        r#"<parachute><name>{name}</name><id>{name}</id><axialoffset method="top">0.05</axialoffset>
          <packedlength>0.03</packedlength><packedradius>0.012</packedradius><cd>auto</cd>
          <material type="surface" density="0.067">Ripstop nylon</material>
          <deployevent>apogee</deployevent><deploydelay>0.0</deploydelay>
          <diameter>{diameter_m}</diameter><linecount>6</linecount><linelength>0.3</linelength>
          <linematerial type="line" density="0.0025">Nylon</linematerial></parachute>"#
    )
}

/// The library's flight of the staged `.ork` at `path`, flown as a program would: its staging
/// through `hpr::ork::separations`, its devices through `hpr::ork::separated_recovery`, on the
/// facade's flight, recorded every 0.01 s as `hpr sim` records it.
fn library_staged_flight(path: &str) -> (hpr::Flight, Vec<hpr::Device>) {
    let bytes = std::fs::read(path).unwrap();
    let file = hpr::hpr_io::ork::read(&bytes).unwrap().value;
    let ork = hpr::hpr_io::ork::design(&file).value;
    let configuration = ork.motors.default_configuration().unwrap();
    assert!(configuration.staging.is_some());
    let assembly = ork.rocket.assemble(&configuration.id).unwrap();
    let separations = hpr::ork::separations(configuration.stagings(), &assembly).unwrap();
    let devices = hpr::ork::separated_recovery(&ork.recovery, &ork.rocket, &assembly, &separations)
        .unwrap()
        .devices;
    let mut rocket = hpr::Rocket::from_design(ork.rocket.clone(), &configuration.id).unwrap();
    for device in &devices {
        rocket.add_parachute(device.clone());
    }
    let environment = hpr::Environment::new(0.0, 0.0, 0.0).unwrap();
    let flight = hpr::Flight::builder(&rocket, &environment, hpr_cli::sim::DEFAULT_RAIL_LENGTH_M)
        .separations(separations)
        .fly()
        .unwrap();
    (flight, devices)
}

/// The two-stage example with a second F15 in the booster, in an inner tube lit `delay_s` after
/// launch, and the sustainer lit at the booster's `burnout`.
fn two_f15s_in_the_booster(delay_s: f64) -> String {
    let two = two_stage_ork();
    // The sustainer's mount is the file's first.
    let automatic = "<ignitionevent>automatic</ignitionevent>";
    let at = two.find(automatic).unwrap();
    let ork = format!(
        "{}<ignitionevent>burnout</ignitionevent>{}",
        &two[..at],
        &two[at + automatic.len()..]
    );
    let fins = "<subcomponents><trapezoidfinset><name>Booster fins</name>";
    assert_eq!(ork.matches(fins).count(), 1);
    let tube = format!(
        r#"<subcomponents><innertube><name>Late tube</name><id>late</id>
            <material type="bulk" density="680.0">Cardboard</material>
            <axialoffset method="top">0.0</axialoffset><length>0.12</length>
            <outerradius>0.0152</outerradius><thickness>0.0005</thickness>
            <motormount><ignitionevent>launch</ignitionevent>
              <ignitiondelay>{delay_s:.1}</ignitiondelay>
              <overhang>0.0</overhang>
              <motor configid="f15-f15"><type>single</type><manufacturer>Estes</manufacturer>
                <designation>F15</designation><diameter>0.029</diameter><length>0.114</length>
                <delay>0.0</delay></motor></motormount></innertube>
          <trapezoidfinset><name>Booster fins</name>"#
    );
    ork.replace(fins, &tube)
}

/// ADR-172: a second F15 in the booster lit 1 s after launch: the booster's first burnout is its
/// main tube's, where it separates, and `hpr sim` says the booster drops with the late F15 still
/// burning and how much of its impulse the booster's flight leaves out.
#[test]
fn a_booster_dropped_at_its_first_burnout_names_what_still_burns() {
    let ork = two_f15s_in_the_booster(1.0);
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("late.ork");
    std::fs::write(&path, &ork).unwrap();

    let file = hpr::hpr_io::ork::read(ork.as_bytes()).unwrap().value;
    let design = hpr::hpr_io::ork::design(&file).value;
    let configuration = design.motors.default_configuration().unwrap();
    let staging = configuration.staging.as_ref().expect("a separation");
    let assembly = design.rocket.assemble(&configuration.id).unwrap();
    let late = assembly
        .motors
        .iter()
        .find(|motor| motor.mount == "late")
        .unwrap();
    let main = assembly
        .motors
        .iter()
        .find(|motor| motor.mount == "booster")
        .unwrap();
    // The main tube's F15, lit at launch, burns out first, and the split comes then.
    assert_eq!(staging.time_s, main.mounted.motor.burnout_time_s());
    let curve = late.mounted.motor.curve();
    let left_n_s = curve.total_impulse_ns() - curve.impulse_ns(staging.time_s - 1.0);
    assert!(left_n_s > 0.0, "{left_n_s}");

    let text = streams(&["sim", path.to_str().unwrap()]);
    let note = format!(
        "note: part 1 drops at {:.3} s with `F15` still burning, as OpenRocket drops a stage's \
         other motors at its first burnout. Its flight as a point leaves out the {left_n_s:.3} N·s \
         they had left, of {:.3} N·s in all",
        staging.time_s,
        curve.total_impulse_ns()
    );
    assert!(text.err.contains(&note), "{note}\n{}", text.err);
    assert!(
        text.out
            .contains("lit 0 s after the motor in `Booster tube` burns out"),
        "{}",
        text.out
    );

    // The example as written drops nothing burning, and says nothing of it.
    let plain = folder.path().join("two-stage.ork");
    std::fs::write(&plain, two_stage_ork()).unwrap();
    let text = streams(&["sim", plain.to_str().unwrap()]).both();
    assert!(!text.contains("still burning"), "{text}");
}

/// The note on a split gives the time it is flown at, which comes from what the stage separates at,
/// and not the `time_s` a `.hpr` holds beside that, which the flight doesn't read: with one edited
/// to -1 s the note said the stack comes apart at -1.000 s.
#[test]
fn a_splits_note_gives_the_time_it_flies_at() {
    let folder = tempfile::tempdir().unwrap();
    let path = |name: String| folder.path().join(name).to_str().unwrap().to_owned();
    let told = |path: &str| -> String {
        let printed = streams(&["sim", path]).err;
        let note = printed.lines().find(|line| line.contains("comes apart"));
        note.unwrap_or_else(|| panic!("{printed}")).to_owned()
    };
    for (name, ork) in [("two", two_stage_ork()), ("three", three_stage_ork())] {
        let (from, whole, edited) = (
            path(format!("{name}.ork")),
            path(format!("{name}.hpr")),
            path(format!("{name}-edited.hpr")),
        );
        std::fs::write(&from, ork).unwrap();
        assert_eq!(hpr(&["convert", &from, &whole]).status.code(), Some(0));
        let mut document: Value =
            serde_json::from_str(&std::fs::read_to_string(&whole).unwrap()).unwrap();
        let configuration = &mut document["motors"]["configurations"][0];
        configuration["staging"]["time_s"] = Value::from(-1.0);
        // Looked up, not indexed, as indexing would write the two-stage design a null.
        if let Some(later) = configuration
            .get_mut("later_stagings")
            .and_then(Value::as_array_mut)
        {
            for staging in later {
                staging["time_s"] = Value::from(-1.0);
            }
        }
        std::fs::write(&edited, document.to_string()).unwrap();
        assert_eq!(told(&edited), told(&whole), "{name}");
        assert!(!told(&edited).contains("-1.000"), "{name}");
    }
}

/// Two F15s lit together in the booster burn out together by their curves, but a scattered flight
/// draws each mount's burn time on its own, and the booster drops at one mount's burnout. About
/// half the flights have the other's still burning there, which the split drops as it would in the
/// flight as designed (ADR-172); the flight refused them, and the run counted them as failed. So
/// too for a split at the sustainer's ignition, itself at the booster's first burnout.
#[test]
fn mc_flies_a_booster_of_two_mounts_in_every_sample() {
    let folder = tempfile::tempdir().unwrap();
    let twin = two_f15s_in_the_booster(0.0);
    let at_burnout = "<separationevent>burnout</separationevent>";
    assert_eq!(twin.matches(at_burnout).count(), 1);
    let upper = twin.replace(
        at_burnout,
        "<separationevent>upperignition</separationevent>",
    );
    for (name, ork) in [("twin.ork", &twin), ("upper.ork", &upper)] {
        let path = folder.path().join(name);
        std::fs::write(&path, ork).unwrap();
        let args = [
            "mc",
            path.to_str().unwrap(),
            "--runs",
            "24",
            "--burn-time-sd",
            "0.092",
        ];
        let run = json(&args, 0, "mc.schema.json");
        assert_eq!(run["runs"], 24, "{name}");
        assert_eq!(run["failed"]["count"], 0, "{name}: {}", run["failed"]);
        // It says that a flight may drop one still burning; with no burn time scattered none can,
        // and it says nothing.
        let noted = |run: &Value| run["notes"].to_string().contains(DROPS_A_BURNING_MOTOR);
        assert!(noted(&run), "{name}: {}", run["notes"]);
        let run = json(&args[..4], 0, "mc.schema.json");
        assert!(!noted(&run), "{name}: {}", run["notes"]);
    }
    // So does `hpr sim` beside its ranges, and nothing without them.
    let twin = folder.path().join("twin.ork");
    let sim = ["sim", twin.to_str().unwrap(), "--offline"];
    let ranged = json_of(&sim, 0, "sim.schema.json", hpr_whole);
    assert!(ranged["apogee_spread"]["ranges"][0].is_object());
    assert!(ranged["notes"].to_string().contains(DROPS_A_BURNING_MOTOR));
    let alone = json(&sim, 0, "sim.schema.json");
    assert!(!alone["notes"].to_string().contains(DROPS_A_BURNING_MOTOR));
}

/// Words of the note on scattered flights that drop a motor while it burns.
const DROPS_A_BURNING_MOTOR: &str =
    "a scattered flight may drop a motor of a stage while it still burns";

/// `hpr sim`'s ranges scatter each stage's mass and each mount's motor on its own, which spreads
/// the whole rocket by less than the figures they are scattered by. It says so of a rocket of
/// several, and nothing of a rocket of one.
#[test]
fn sim_says_when_its_ranges_scatter_stages_apart() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("two-stage.ork");
    std::fs::write(&path, two_stage_ork()).unwrap();
    let two = path.to_str().unwrap();
    let one = &repo_file("validation/fixtures/ork/guides/level-1.ork");
    let noted = |args: &[&str]| -> Vec<String> {
        json_of(args, 0, "sim.schema.json", hpr_whole)["notes"]
            .as_array()
            .unwrap()
            .iter()
            .map(|note| note.as_str().unwrap().to_owned())
            .filter(|note| note.contains("the apogee's ranges scatter"))
            .collect()
    };
    let [note] = &noted(&["sim", two, "--offline"])[..] else {
        panic!("one note of a rocket of two stages")
    };
    assert!(
        note.starts_with(
            "the apogee's ranges scatter each stage's mass and each mount's motor on its own."
        ) && note.ends_with("so these ranges may be too narrow"),
        "{note}"
    );
    // One stage and one mount; and no ranges, so nothing of them.
    assert_eq!(noted(&["sim", one, "--offline"]), Vec::<String>::new());
    assert_eq!(
        noted(&["sim", two, "--offline", "--no-spread"]),
        Vec::<String>::new()
    );
}

/// The two-stage example with a copy of its booster stage between the two as a middle stage,
/// separating at its own burnout as the booster does: three F15s, each lit at the burnout of the
/// one below.
fn three_stage_ork() -> String {
    let two = two_stage_ork();
    let start = two.find("<stage><name>Booster</name>").unwrap();
    let end = two[start..].find("</stage>").unwrap() + start + "</stage>".len();
    let middle = two[start..end]
        .replace("Booster", "Middle")
        .replace("booster", "middle");
    let mut three = two.clone();
    three.insert_str(start, &format!("{middle}\n      "));
    three.replace("Two-stage example", "Three-stage example")
}

/// The two-stage example made a payload rocket: the top stage holds no motor and a parachute that
/// opens at the lower stage's separation, and the booster, its motor's delay `delay_s`, drops away
/// at its ejection charge with its own parachute opening there.
fn payload_ork(delay_s: f64, payload_opens: &str) -> String {
    let two = two_stage_ork();
    let start = two.find("<motormount>").unwrap();
    let end = two[start..].find("</motormount>").unwrap() + start + "</motormount>".len();
    let mut ork = two.clone();
    ork.replace_range(start..end, "");
    let parachute = |name: &str, event: &str| {
        apogee_parachute(name, 0.4).replace(
            "<deployevent>apogee</deployevent>",
            &format!("<deployevent>{event}</deployevent>"),
        )
    };
    ork.replacen(
        "<subcomponents><trapezoidfinset><name>Sustainer fins</name>",
        &format!(
            "<subcomponents>{}<trapezoidfinset><name>Sustainer fins</name>",
            parachute("Payload chute", payload_opens)
        ),
        1,
    )
    .replacen(
        "<subcomponents><trapezoidfinset><name>Booster fins</name>",
        &format!(
            "<subcomponents>{}<trapezoidfinset><name>Booster fins</name>",
            parachute("Booster chute", "ejection")
        ),
        1,
    )
    .replacen(
        "<separationevent>burnout</separationevent>",
        "<separationevent>ejection</separationevent>",
        1,
    )
    .replacen(
        "<delay>0.0</delay>",
        &format!("<delay>{delay_s}</delay>"),
        1,
    )
}

/// How long before its burnout the burn of the catalog motor `name` ends, s, its thrust falling to
/// 5% of its peak: an ejection delay's clock starts there (#1813).
fn tail_s(name: &str) -> f64 {
    let [end_s, burnout_s] = burn_s(name);
    burnout_s - end_s
}

/// When the burn of the catalog's motor `name` ends, where its thrust falls to 5% of its peak, and
/// its thrust curve's last point, s after ignition.
fn burn_s(name: &str) -> [f64; 2] {
    let motor = Catalog::bundled()
        .unwrap()
        .find(name)
        .next()
        .unwrap()
        .bundled_motor()
        .unwrap();
    let curve = motor.curve();
    [curve.burn_window_s().1, curve.end_time_s()]
}

/// #1274: a motor's ejection charge that nothing fires with is noted with the motor, its delay
/// and when it fires: against the apogee, and that it can part the rocket only where it fires
/// before apogee, or after its stage was dropped. A charge a device or split fires with, or one
/// that lights a sustainer, is not noted; a split later than the charge, or a sustainer lit at the
/// booster's burnout, leaves it unheard.
#[test]
fn a_motor_charge_nothing_waits_on_is_noted() {
    let level_1 =
        std::fs::read_to_string(root().join("validation/fixtures/ork/guides/level-1.ork")).unwrap();
    let ejection = "<deployevent>ejection</deployevent>";
    assert_eq!(level_1.matches(ejection).count(), 1);
    let folder = tempfile::tempdir().unwrap();
    let fly = |name: &str, ork: &str| -> (String, Value) {
        let path = folder.path().join(name);
        std::fs::write(&path, ork).unwrap();
        let path = path.to_string_lossy().into_owned();
        let notes = streams(&["sim", &path, "--no-spread"]).err;
        let document = json(&["sim", &path, "--no-spread"], 0, "sim.schema.json");
        (notes, document)
    };
    let (heard, _) = fly("heard.ork", &level_1);
    assert!(!heard.contains("issue #1274"), "{heard}");
    let at_apogee = level_1.replace(ejection, "<deployevent>apogee</deployevent>");
    for (name, delay_s, ork) in [
        ("after.ork", 10.0, at_apogee.clone()),
        (
            "before.ork",
            6.0,
            at_apogee.replacen("<delay>10.0</delay>", "<delay>6.0</delay>", 1),
        ),
    ] {
        let (notes, document) = fly(name, &ork);
        let burnout_s = document["events"]
            .as_array()
            .unwrap()
            .iter()
            .find(|event| event["kind"] == "burnout")
            .unwrap()["time_s"]
            .as_f64()
            .unwrap();
        let apogee_s = document["summary"]["apogee"]["time_s"].as_f64().unwrap();
        let fires_s = burnout_s - tail_s("H170M") + delay_s;
        let against = if fires_s < apogee_s {
            format!("{:.2} s before apogee", apogee_s - fires_s)
        } else {
            format!("{:.2} s after apogee", fires_s - apogee_s)
        };
        let climb = if fires_s < apogee_s {
            ", and can part the rocket while it climbs"
        } else {
            ""
        };
        let note = format!(
            "note: `H170M`'s ejection charge fires {delay_s} s after its burn ends, at {fires_s:.2} \
             s, {against}, and nothing in the design fires with it, so this flight \
             leaves it out. A real one fires then unless it is taken out{climb} (issue #1274)\n"
        );
        assert!(notes.contains(&note), "{note}\n{notes}");
        assert_eq!(notes.matches("issue #1274").count(), 1, "{notes}");
    }
    // A delay shorter than the thrust's tail fires at burnout, and the note says so.
    let short = at_apogee.replacen("<delay>10.0</delay>", "<delay>0.1</delay>", 1);
    let (notes, _) = fly("short.ork", &short);
    let said = "`H170M`'s ejection charge fires at its burnout, as its 0.1 s delay is up before \
                the thrust ends, at ";
    assert!(tail_s("H170M") > 0.1 && notes.contains(said), "{notes}");
    // A split timed to the booster's charge fires with it: no note, though no device does.
    let payload = payload_ork(2.0, "lowerstageseparation").replace(
        "<deployevent>ejection</deployevent>",
        "<deployevent>apogee</deployevent>",
    );
    let (split, _) = fly("split.ork", &payload);
    assert!(!split.contains("issue #1274"), "{split}");
    // A split at the booster's burnout 3 s on comes a second after its 2 s charge, which then
    // fires with nothing set to it, the stack climbing.
    let late = payload
        .replacen(
            "<separationevent>ejection</separationevent>",
            "<separationevent>burnout</separationevent>",
            1,
        )
        .replacen(
            "<separationdelay>0.0</separationdelay>",
            "<separationdelay>3.0</separationdelay>",
            1,
        );
    let (notes, document) = fly("late.ork", &late);
    let time_of = |kind: &str| {
        document["events"]
            .as_array()
            .unwrap()
            .iter()
            .find(|event| event["kind"] == kind)
            .unwrap()["time_s"]
            .as_f64()
            .unwrap()
    };
    let fires_s = time_of("burnout") - tail_s("F15") + 2.0;
    assert!(
        (time_of("separation") - fires_s - 1.0).abs() < 0.01,
        "{document:#}"
    );
    let apogee_s = document["summary"]["apogee"]["time_s"].as_f64().unwrap();
    let note = format!(
        "note: `F15`'s ejection charge fires 2 s after its burn ends, at {fires_s:.2} s, {:.2} s \
         before apogee, and nothing in the design fires with it, so this flight leaves it \
         out. A real one fires then unless it is taken out, and can part the rocket while it \
         climbs (issue #1274)\n",
        apogee_s - fires_s
    );
    assert!(notes.contains(&note), "{note}\n{notes}");
    // A sustainer lit at the booster's burnout isn't lit by its 6 s charge, which fires in the
    // booster dropped there; lit at the charge (`automatic`), it is.
    let two = two_stage_ork().replacen("<delay>0.0</delay>", "<delay>6.0</delay>", 1);
    let (charged, _) = fly("charged.ork", &two);
    assert!(
        !charged.contains("`F15`'s ejection charge fires 6 s"),
        "{charged}"
    );
    let lit_at_burnout = two.replacen(
        "<ignitionevent>automatic</ignitionevent>",
        "<ignitionevent>burnout</ignitionevent>",
        1,
    );
    let (notes, document) = fly("burnout.ork", &lit_at_burnout);
    // The booster separates at its burnout, the sustainer lighting there.
    let separation_s = time_of_in(&document, "separation");
    assert_eq!(separation_s, time_of_in(&document, "ignition"));
    let fires_s = separation_s - tail_s("F15") + 6.0;
    let note = format!(
        "note: `F15`'s ejection charge fires 6 s after its burn ends, at {fires_s:.2} s, after its \
         stage was dropped at {separation_s:.2} s, and nothing in the design fires with \
         it, so this flight leaves it out. A real one fires then unless it is taken out (issue \
         #1274)\n"
    );
    assert!(notes.contains(&note), "{note}\n{notes}");
}

/// The time of the first event of `kind` in an `hpr sim` JSON document.
fn time_of_in(document: &Value, kind: &str) -> f64 {
    document["events"]
        .as_array()
        .unwrap()
        .iter()
        .find(|event| event["kind"] == kind)
        .unwrap()["time_s"]
        .as_f64()
        .unwrap()
}

/// #1274: a dropped part's device set to a height above that part's own highest point is noted
/// against that part's top, not the flight's apogee: a booster that tops out below the sustainer,
/// with its device set between the two, is noted; one whose dropped part tops out a little above
/// the payload, set between the two, is not; and a part dropped after apogee, falling from the
/// split, is checked against the split's height.
#[test]
fn a_parts_device_set_above_its_own_apogee_is_noted() {
    let folder = tempfile::tempdir().unwrap();
    let at = |height_m: f64| {
        format!("<deployevent>altitude</deployevent><deployaltitude>{height_m}</deployaltitude>")
    };
    // The booster's part, body 1, of the library's flight of `ork`: its top and whether it is
    // its apogee; then what `hpr sim` notes.
    let fly = |name: &str, ork: &str| {
        let path = folder.path().join(name);
        std::fs::write(&path, ork).unwrap();
        let path = path.to_string_lossy().into_owned();
        let (flight, _) = library_staged_flight(&path);
        let booster = flight
            .result()
            .bodies
            .iter()
            .find(|body| body.body == 1)
            .unwrap();
        let top = match booster.event(hpr::hpr_sim::EventKind::Apogee) {
            Some(apogee) => (apogee.sample.height_above_ground_m, "its apogee"),
            None => (
                booster.start_sample.height_above_ground_m,
                "the split, falling",
            ),
        };
        let notes = streams(&["sim", &path, "--no-spread"]).err;
        (flight.apogee_m().unwrap(), top, notes)
    };
    let note = |height_m: f64, (top_m, at): (f64, &str)| {
        format!(
            "note: `Booster chute` is set to open {height_m} m ({:.0} ft) above the site, above \
             the highest point of part 1, which carries it, {top_m:.1} m ({:.0} ft), so it opened \
             at {at}. An Altus Metrum altimeter fires its main 2 s after its apogee charge in \
             that case, and a Jolly Logic Chute Release lets go at once; other makers' manuals \
             don't say\n",
            height_m / FOOT_M,
            top_m / FOOT_M
        )
    };
    // The two-stage example, its booster under a chute: the sustainer climbs far higher.
    let chute = apogee_parachute("Booster chute", 0.4);
    let two = |height_m: f64| {
        two_stage_ork().replacen(
            "<subcomponents><trapezoidfinset><name>Booster fins</name>",
            &format!(
                "<subcomponents>{}<trapezoidfinset><name>Booster fins</name>",
                chute.replace("<deployevent>apogee</deployevent>", &at(height_m))
            ),
            1,
        )
    };
    let (apogee_m, (top_m, _), _) = fly("two-probe.ork", &two(10_000.0));
    assert!(apogee_m > top_m + 10.0, "{apogee_m} {top_m}");
    let between_m = ((apogee_m + top_m) / 2.0).round();
    let (_, top, notes) = fly("two.ork", &two(between_m));
    assert_eq!(top.1, "its apogee");
    assert!(notes.contains(&note(between_m, top)), "{notes}");
    assert!(!notes.contains("above the apogee, so"), "{notes}");
    // The payload rocket: its dropped booster tops out a little above the payload.
    let payload = |height_m: f64| {
        payload_ork(2.0, "lowerstageseparation").replacen(
            "<deployevent>ejection</deployevent>",
            &at(height_m),
            1,
        )
    };
    let (apogee_m, (top_m, _), _) = fly("payload-probe.ork", &payload(10_000.0));
    assert!(top_m > apogee_m + 0.1, "{apogee_m} {top_m}");
    let (_, _, notes) = fly("between.ork", &payload((apogee_m + top_m) / 2.0));
    assert!(!notes.contains("is set to open"), "{notes}");
    let above_m = (top_m + 1.0).round();
    let (_, top, notes) = fly("above.ork", &payload(above_m));
    assert!(notes.contains(&note(above_m, top)), "{notes}");
    // Dropped after apogee, the booster falls from the split.
    let late = payload_ork(9.0, "lowerstageseparation").replacen(
        "<deployevent>ejection</deployevent>",
        &at(2_000.0),
        1,
    );
    let (_, top, notes) = fly("late.ork", &late);
    assert_eq!(top.1, "the split, falling");
    assert!(notes.contains(&note(2_000.0, top)), "{notes}");
}

/// The drag's warnings say which way "the flutter margin" leans, and no command works one out. The
/// guides' Level 1 rocket reaches 281.1 m/s, 1.6 times the 174.8 m/s its own fins' reading gives
/// (`validation/reports/guide-rocket-flutter.json`), so the notes say the fins aren't checked.
/// Before, nothing did, and a run's silence read as a pass. `hpr mc` prints the same warnings, so it
/// says it too, once. A rocket with no fins has none to check.
#[test]
fn sim_says_the_fins_flutter_is_not_checked() {
    let design = repo_file("validation/fixtures/ork/guides/level-1.ork");
    let args = ["sim", design.as_str(), "--no-spread"];
    let document = json(&args, 0, "sim.schema.json");
    let top_m_s = document["summary"]["max_speed_m_s"]["value"]
        .as_f64()
        .unwrap();
    assert!((top_m_s - 281.1).abs() < 0.1, "{top_m_s}");
    let note = "the fins are not checked for flutter: no flutter margin is given";
    let said = |document: &Value| {
        let warned = document["issues"].to_string().contains("flutter margin");
        let notes = document["notes"].as_array().unwrap();
        let said = notes
            .iter()
            .filter(|written| written.as_str().unwrap().starts_with(note))
            .count();
        (warned, said)
    };
    assert_eq!(said(&document), (true, 1), "{:#}", document["notes"]);
    assert!(streams(&args).err.contains(&format!("note: {note}")));
    let scattered = json(&["mc", design.as_str(), "--runs", "2"], 0, "mc.schema.json");
    assert_eq!(said(&scattered), (true, 1), "{:#}", scattered["notes"]);
    // The same rocket with its one fin set taken off.
    let text = std::fs::read_to_string(&design).unwrap();
    let start = text.find("<trapezoidfinset>").unwrap();
    let close = "</trapezoidfinset>";
    let end = text.find(close).unwrap() + close.len();
    let finless = format!("{}{}", &text[..start], &text[end..]);
    assert!(!finless.contains("finset>"));
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("finless.ork");
    std::fs::write(&path, finless).unwrap();
    let path = path.to_string_lossy().into_owned();
    let bare = json(&["sim", &path, "--no-spread"], 0, "sim.schema.json");
    assert_eq!(said(&bare), (true, 0), "{:#}", bare["notes"]);
    // `hpr compare` and `hpr fit` print the same warnings of their own flights, so they say it too.
    let log = repo_file("validation/fixtures/logs/compare/level-1-flown.csv");
    let mapping = repo_file("validation/fixtures/logs/compare/level-1.mapping.json");
    for (command, schema) in [
        ("compare", "compare.schema.json"),
        ("fit", "fit.schema.json"),
    ] {
        let of = |design: &str| {
            let args = [command, &log, design, "--mapping", &mapping];
            said(&json(&args, 0, schema))
        };
        assert_eq!(of(&design), (true, 1), "{command}");
        // No flight of the finless rocket passes through the log, so there is no fit of it.
        if command == "compare" {
            assert_eq!(of(&path), (true, 0), "{command}");
        }
    }
}

/// A stage set to come away at apogee, or at a height on the way down, stays on in `hpr sim`, and
/// every device opens on the one stack. The same rocket parted by its ejection charge just after
/// apogee flies apart, and shows what the stack hides: its booster lands faster than the stack does,
/// and its payload drifts farther. So the notes, both landing lines and the JSON say it. Before, the
/// landing speed and the drift were printed with nothing on either.
#[test]
fn a_stage_left_on_past_apogee_says_which_way_the_landing_leans() {
    let folder = tempfile::tempdir().unwrap();
    let fly = |name: &str, ork: &str| -> (String, Value) {
        let path = folder.path().join(name);
        std::fs::write(&path, ork).unwrap();
        let path = path.to_string_lossy().into_owned();
        let args = ["sim", path.as_str(), "--no-spread", "--wind", "5"];
        (streams(&args).out, json(&args, 0, "sim.schema.json"))
    };
    let separation = |event: &str| format!("<separationevent>{event}</separationevent>");
    // The booster's parachute half as wide as the payload's.
    let rocket = |payload_opens: &str| {
        let ork = payload_ork(9.0, payload_opens);
        let (before, booster) = ork.split_once("<name>Booster chute</name>").unwrap();
        let wide = "<diameter>0.4</diameter>";
        assert!(booster.contains(wide));
        format!(
            "{before}<name>Booster chute</name>{}",
            booster.replacen(wide, "<diameter>0.2</diameter>", 1)
        )
    };
    let apart = rocket("lowerstageseparation");
    assert_eq!(apart.matches(&separation("ejection")).count(), 1);
    let (_, parted) = fly("apart.ork", &apart);
    assert_eq!(parted["separations_left_out"], serde_json::json!([]));
    let landings = parted["summary"]["body_landings"].as_array().unwrap();
    assert_eq!(landings.len(), 2, "{parted:#}");
    let most = |key: &str| {
        landings
            .iter()
            .map(|landing| landing[key].as_f64().unwrap())
            .fold(0.0, f64::max)
    };
    for event in ["apogee", "altitudedescending"] {
        let (text, whole) = fly(
            "whole.ork",
            &rocket("apogee").replace(&separation("ejection"), &separation(event)),
        );
        let landing = &whole["summary"]["landing"];
        let speed = landing["ground_hit_speed_m_s"].as_f64().unwrap();
        let drift = landing["distance_m"].as_f64().unwrap();
        assert!(1.05 * speed < most("ground_hit_speed_m_s"), "{speed}");
        assert!(1.05 * drift < most("distance_m"), "{drift}");
        assert_eq!(
            whole["separations_left_out"],
            serde_json::json!(["`Booster`"])
        );
        let notes = whole["notes"].as_array().unwrap();
        let said = |part: &str| {
            notes
                .iter()
                .any(|note| note.as_str().unwrap().contains(part))
        };
        assert!(
            said("`Booster` is set to come away at or after apogee, which hpr sim doesn't fly"),
            "{notes:#?}"
        );
        assert!(
            said("one can land faster than the stack does, and another can drift farther"),
            "{notes:#?}"
        );
        for line in ["vertical descent ", "landing "] {
            let line = text.lines().find(|l| l.starts_with(line)).unwrap();
            assert!(
                line.contains(": as one stack; apart, a part can land faster"),
                "{line}"
            );
        }
    }
    // A stage set never to come away really is one stack.
    let (text, never) = fly(
        "never.ork",
        &rocket("apogee").replace(&separation("ejection"), &separation("never")),
    );
    assert_eq!(never["separations_left_out"], serde_json::json!([]));
    assert!(!text.contains("apart, a part"), "{text}");
    // A payload's parachute that waits for the split, which the flight leaves out, refuses the
    // file's recovery. The stack then falls on its airframe, faster than the parts land under their
    // own, so nothing says that a part can land faster.
    let (text, refused) = fly(
        "refused.ork",
        &apart.replace(&separation("ejection"), &separation("apogee")),
    );
    assert_eq!(
        refused["separations_left_out"],
        serde_json::json!(["`Booster`"])
    );
    let speed = refused["summary"]["landing"]["ground_hit_speed_m_s"]
        .as_f64()
        .unwrap();
    assert!(speed > 2.0 * most("ground_hit_speed_m_s"), "{speed}");
    let notes = refused["notes"].to_string();
    for said in [
        "the file's recovery is not flown",
        "the stages come down as one stack, with no device open",
    ] {
        assert!(notes.contains(said), "{notes}");
    }
    assert!(!notes.contains("land faster"), "{notes}");
    assert!(!text.contains("land faster"), "{text}");
}

/// M4.5g3: a `.ork` payload that drops away from its spent booster at the booster's ejection
/// charge, before apogee, flies in `hpr sim` as the library flies it, bit for bit: the stack's
/// flight ends at the split, and the part that keeps the nose flies on as a point under the
/// parachute that opens there, its apogee and landing the flight's. A payload whose parachute
/// waits for apogee would coast from the split with no drag, and is refused by name (ADR-165).
#[test]
fn sim_flies_a_payload_dropped_with_nothing_left_to_burn_as_the_library_does() {
    let folder = tempfile::tempdir().unwrap();
    let ork = payload_ork(2.0, "lowerstageseparation");
    assert_eq!(ork.matches("<motor ").count(), 1);
    assert_eq!(ork.matches("<parachute>").count(), 2);
    let path = folder.path().join("payload.ork");
    std::fs::write(&path, ork).unwrap();
    let path = path.to_string_lossy().into_owned();
    let document = json(&["sim", &path], 0, "sim.schema.json");
    // Come apart with nothing left to burn, the flight didn't end on the ground as one vehicle:
    // no note on the airframe's drag (#1623).
    assert_eq!(document["summary"]["termination"], "separated");
    assert!(document["airframe_drag"].is_null(), "{document:#}");
    let (flight, devices) = library_staged_flight(&path);
    let result = flight.result();
    assert_eq!(result.termination, hpr::hpr_sim::Termination::Separated);
    // Before apogee: the stack has none, so the flight's is the payload's own.
    let split_s = result
        .event(hpr::hpr_sim::EventKind::Separation)
        .unwrap()
        .sample
        .time_s;
    assert!(result.event(hpr::hpr_sim::EventKind::Apogee).is_none());
    let nose = result.bodies.iter().find(|body| body.body == 0).unwrap();
    let apogee = nose.event(hpr::hpr_sim::EventKind::Apogee).unwrap();
    assert!(apogee.sample.time_s > split_s + 0.5, "{split_s}");
    let summary = flight.summary();
    assert_eq!(
        summary.apogee.unwrap().time_s.to_bits(),
        apogee.sample.time_s.to_bits()
    );
    let mut expected = serde_json::to_value(summary).unwrap();
    expected["termination"] = "separated".into();
    let mut printed = document["summary"].clone();
    for value in printed.as_object_mut().unwrap().values_mut() {
        if let Some(peak) = value.as_object_mut() {
            peak.remove("after_apogee");
        }
    }
    same_bits(&printed, &expected, "summary");
    // The stack's events, then the payload's own: its apogee and its landing.
    let flown: Vec<(f64, f64)> = result
        .events
        .iter()
        .map(|event| (event.sample.time_s, event.sample.height_above_ground_m))
        .chain(
            nose.events
                .iter()
                .map(|event| (event.sample.time_s, event.sample.height_above_ground_m)),
        )
        .collect();
    let events = document["events"].as_array().unwrap();
    assert_eq!(events.len(), flown.len());
    for (printed, (time_s, height_m)) in events.iter().zip(&flown) {
        assert_eq!(
            printed["time_s"].as_f64().unwrap().to_bits(),
            time_s.to_bits()
        );
        assert_eq!(
            printed["height_above_ground_m"].as_f64().unwrap().to_bits(),
            height_m.to_bits()
        );
    }
    let kinds: Vec<&str> = events
        .iter()
        .rev()
        .take(2)
        .map(|event| event["kind"].as_str().unwrap())
        .collect();
    assert_eq!(kinds, ["ground_hit", "apogee"]);
    // #1519: the payload's opening shock, under the parachute that opens at the split, is the
    // flight's, though the stack opened nothing before it; `hpr mc` gives it too.
    let shock = &document["summary"]["max_descent_acceleration_m_s2"];
    assert!(shock["time_s"].as_f64().unwrap() >= split_s, "{shock}");
    let shock_m_s2 = shock["value"].as_f64().unwrap();
    assert!(shock_m_s2 > 9.8, "{shock}");
    let mc = json(&["mc", &path, "--runs", "4"], 0, "mc.schema.json");
    assert_eq!(
        mc["nominal"]["opening_shock_m_s2"].as_f64().unwrap(),
        shock_m_s2
    );
    assert_eq!(
        mc["opening_shock_m_s2"]["count"], 4,
        "{}",
        mc["opening_shock_m_s2"]
    );
    let text = streams(&["mc", &path, "--runs", "4"]);
    // The booster's own opening isn't in the columns, so the text says whose they are.
    let whose = "\nopening figures: the stack's, or the part's that keeps the nose; a dropped \
                 part's are left out\n";
    assert!(text.out.contains(whose), "{}", text.out);
    let whole = repo_file("validation/fixtures/ork/guides/level-1.ork");
    let whole = streams(&["mc", &whole, "--runs", "4"]);
    assert!(whole.out.contains("opening shock"), "{}", whole.out);
    assert!(!whole.out.contains("opening figures"), "{}", whole.out);
    let spreads = SpreadsTable::of(&text.out);
    let column = spreads.column("opening shock", "m/s² (g)");
    // Rounded up: a shock printed below the flight's own flatters the harness.
    assert_eq!(
        spreads.cell("nominal", column).si,
        format!("{:.1}", (10.0 * shock_m_s2).ceil() / 10.0),
        "{}",
        text.out
    );

    // The payload's parachute opens at the split, on the part that keeps the nose; the booster's
    // at its own charge, the same instant; the booster's tumble, which it releases, is hpr's.
    let recovery = document["recovery"].as_array().unwrap();
    let described: Vec<(&str, &Value, &str, bool)> = recovery
        .iter()
        .map(|d| {
            (
                d["name"].as_str().unwrap(),
                &d["body"],
                d["opens_at"].as_str().unwrap(),
                d["added"].as_bool().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        described,
        [
            ("Payload chute", &Value::Null, "separation", false),
            ("Booster chute", &Value::from(1), "ejection", false),
            ("Booster, tumbling", &Value::from(1), "separation", true),
        ]
    );
    assert_eq!(devices[2].released_by, Some(1));
    // The booster's parachute opens as the stack parts, so at the stack's own airspeed at the
    // split, which the events give. No surface gave the speed a dropped part's parachute opens at.
    let stack_m_s = document["events"]
        .as_array()
        .unwrap()
        .iter()
        .find(|event| event["kind"] == "separation")
        .unwrap()["airspeed_m_s"]
        .as_f64()
        .unwrap();
    assert!(stack_m_s > 5.0, "{stack_m_s}");
    for device in &recovery[..2] {
        assert_eq!(
            device["opened_s"].as_f64().unwrap().to_bits(),
            split_s.to_bits()
        );
        let airspeed_m_s = device["opened_airspeed_m_s"].as_f64().unwrap();
        assert!(
            (airspeed_m_s - stack_m_s).abs() < 0.1,
            "{airspeed_m_s} against the stack's {stack_m_s}"
        );
    }
    let booster_m_s = recovery[1]["opened_airspeed_m_s"].as_f64().unwrap();

    let text = streams(&["sim", &path]);
    let optimum_s = document["held"]["optimum_delay_s"].as_f64().unwrap();
    assert!(optimum_s > 2.0 + 1.5, "{optimum_s}");
    let landing = summary
        .body_landings
        .iter()
        .find(|landing| landing.body == Some(0))
        .unwrap();
    let note = format!(
        "note: the stack comes apart at {split_s:.3} s with nothing left to burn: part 1, `Booster`, drops away"
    );
    assert!(text.err.contains(&note), "{note}\n{}", text.err);
    for line in [
        "recovery: `Payload chute` at the separation, ",
        "recovery: `Booster chute` on part 1 at the ejection charge",
        // Rounded up, as a load that reads low flatters the harness.
        &format!(
            "opened at {split_s:.2} s, airspeed {:.1} m/s ({:.0} ft/s)\n",
            (booster_m_s * 10.0).ceil() / 10.0,
            (booster_m_s / FOOT_M).ceil()
        ),
        // The payload's apogee, under its parachute from the split, is not a coast to tell; the
        // coast is the stack's with the charge held (#1257), so the line says the charge fires
        // while the rocket climbs, measured against that apogee. The band's long end comes after
        // the payload's parachute opens at the split, which the held flight leaves shut.
        &format!(
            "apogee {optimum_s:.2} s after the burn ends (thrust at 5% of its peak, where a delay \
             starts), with the charges held; the stack comes apart \
             {:.2} s after burnout, before apogee; the motor's delay is 2 s; its charge fires \
             {:.2} s before apogee; the delay may fire 1.5 s short or long by NFPA 1125's \
             tolerance for certification firings (some flown delays leave it, most of those early): climbing \
             at ",
            split_s - time_of_in(&document, "burnout"),
            optimum_s - 2.0
        ),
        &format!(
            " to past {split_s:.2} s, when `Payload chute` opens as flown (no speed, since the flight \
             with the charges held leaves it shut)\n"
        ),
        &format!(
            "vertical descent      {:.1} m/s ({:.0} ft/s) at landing under `Payload chute`",
            landing.descent_rate_m_s,
            landing.descent_rate_m_s / FOOT_M
        ),
        &format!(
            "landing, part 0       {:.1} m ({:.0} ft) from the pad at {:.2} s",
            landing.distance_m,
            landing.distance_m / FOOT_M,
            landing.time_s
        ),
    ] {
        assert!(text.out.contains(line), "{line}\n{}", text.out);
    }
    let all = text.both();
    assert!(!all.contains("under power"), "{all}");
    assert!(!all.contains("the flight ended"), "{all}");
    // When the charge fires is measured against the held apogee, not the payload's: once, above.
    assert_eq!(all.matches("its charge fires").count(), 1, "{all}");
    // The notes, on standard error.
    let text = text.err;
    // A dropped part that climbs above the payload's apogee is said; one that doesn't, not.
    let peak = |body: &hpr::hpr_sim::BodyFlight| {
        body.event(hpr::hpr_sim::EventKind::Apogee)
            .map(|event| event.sample)
    };
    for body in result.bodies.iter().filter(|body| body.body > 0) {
        let said = format!("note: part {} peaks at", body.body);
        match peak(body).filter(|p| p.height_above_ground_m > apogee.sample.height_above_ground_m) {
            Some(p) => assert!(
                text.contains(&format!(
                    "{said} {:.1} m ({:.0} ft) above the site at {:.2} s, above the flight's \
                     apogee",
                    p.height_above_ground_m,
                    p.height_above_ground_m / FOOT_M,
                    p.time_s
                )),
                "{text}"
            ),
            None => assert!(!text.contains(&said), "{text}"),
        }
    }
    // The figure follows the stack, which ends at the split, and says so; without one, no note.
    let ends =
        format!("note: the figure and the exported rows end at the split, at {split_s:.3} s");
    assert!(!text.contains(&ends), "{text}");
    let svg = folder.path().join("payload.svg");
    let svg = svg.to_string_lossy().into_owned();
    let plotted = streams(&["sim", &path, "--plot", &svg]).err;
    assert!(plotted.contains(&ends), "{plotted}");
    let csv = folder.path().join("payload.csv");
    let csv = csv.to_string_lossy().into_owned();
    let exported = streams(&["sim", &path, "--export", &csv]).err;
    assert!(exported.contains(&ends), "{exported}");

    // The payload's parachute set to apogee instead: from the split to its apogee it would coast
    // with no drag at all.
    let coasting = folder.path().join("coasting.ork");
    std::fs::write(&coasting, payload_ork(2.0, "apogee")).unwrap();
    let coasting = coasting.to_string_lossy().into_owned();
    let document = json_error(&["sim", &coasting], 1, "input");
    let message = document["error"]["message"].as_str().unwrap();
    assert!(
        message.contains(&format!(
            "`Sustainer`, the part that keeps the nose, would coast with no drag from the \
             separation at {split_s:.3} s"
        )),
        "{message}"
    );
    // Once, as the refusal it is, and with what to change.
    assert_eq!(message.matches("would coast").count(), 1, "{message}");
    assert!(!message.contains("recovery is not flown"), "{message}");
    assert!(
        message.ends_with(
            "Set one of them to open at the lower stage's separation, with no delay, for HPR Sim to \
             fly it"
        ),
        "{message}"
    );
}

/// M4.5g2: a `.ork` configuration that drops two stages under power, the booster and then the
/// middle stage, flies in `hpr sim` as the library flies it, bit for bit: each part under its own
/// devices, each dropped part tumbling from its own split, and each part's landing printed.
#[test]
fn sim_flies_two_powered_separations_as_the_library_does() {
    let folder = tempfile::tempdir().unwrap();
    // A parachute in the sustainer and one in the middle stage; the booster has none.
    let ork = three_stage_ork()
        .replacen(
            "<subcomponents><trapezoidfinset><name>Sustainer fins</name>",
            &format!(
                "<subcomponents>{}<trapezoidfinset><name>Sustainer fins</name>",
                apogee_parachute("Sustainer chute", 0.45)
            ),
            1,
        )
        .replacen(
            "<subcomponents><trapezoidfinset><name>Middle fins</name>",
            &format!(
                "<subcomponents>{}<trapezoidfinset><name>Middle fins</name>",
                apogee_parachute("Middle chute", 0.3)
            ),
            1,
        );
    assert_eq!(ork.matches("<parachute>").count(), 2);
    assert_eq!(ork.matches("<stage>").count(), 3);
    let path = folder.path().join("three-stage.ork");
    std::fs::write(&path, ork).unwrap();
    let path = path.to_string_lossy().into_owned();
    let document = json(&["sim", &path], 0, "sim.schema.json");
    let (flight, devices) = library_staged_flight(&path);
    same_flight(&document, &flight);
    let separations_s: Vec<f64> = flight
        .result()
        .events
        .iter()
        .filter(|event| event.kind == hpr::hpr_sim::EventKind::Separation)
        .map(|event| event.sample.time_s)
        .collect();
    assert_eq!(separations_s.len(), 2);
    assert!(separations_s[0] < separations_s[1], "{separations_s:?}");
    // Both dropped parts land, the booster as part 1 and the middle as part 2.
    let landings = &flight.summary().body_landings;
    assert_eq!(
        landings
            .iter()
            .map(|landing| landing.body)
            .collect::<Vec<_>>(),
        [Some(1), Some(2)]
    );
    assert_eq!(document["summary"]["body_landings"][1]["body"], 2);
    // #1532: each dropped part's own opening shock is in the JSON as the library has it. The
    // booster has no parachute: its figure is its tumble's drag over its mass.
    let shocks = &flight.summary().body_max_descent_acceleration_m_s2;
    assert_eq!(
        shocks.iter().map(|shock| shock.body).collect::<Vec<_>>(),
        [1, 2]
    );
    let printed = document["summary"]["body_max_descent_acceleration_m_s2"]
        .as_array()
        .unwrap();
    assert_eq!(printed.len(), shocks.len());
    for (printed, shock) in printed.iter().zip(shocks) {
        assert!(shock.value > 0.0, "{shock:?}");
        assert_eq!(printed["body"], shock.body);
        for (key, value) in [
            ("value", shock.value),
            ("time_s", shock.time_s),
            ("height_above_ground_m", shock.height_above_ground_m),
        ] {
            assert_eq!(printed[key].as_f64().unwrap().to_bits(), value.to_bits());
        }
        assert_eq!(printed.as_object().unwrap().len(), 4);
    }

    // Each device on its part; each dropped part tumbles from its own split, and the middle's
    // parachute releases its tumble.
    let recovery = document["recovery"].as_array().unwrap();
    let described: Vec<(&str, &Value, &str, bool)> = recovery
        .iter()
        .map(|d| {
            (
                d["name"].as_str().unwrap(),
                &d["body"],
                d["opens_at"].as_str().unwrap(),
                d["added"].as_bool().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        described,
        [
            ("Sustainer chute", &Value::Null, "apogee", false),
            ("Middle chute", &Value::from(2), "apogee", false),
            ("Booster, tumbling", &Value::from(1), "separation", true),
            ("Middle, tumbling", &Value::from(2), "separation", true),
        ]
    );
    assert_eq!(devices[3].released_by, Some(1));
    assert_eq!(devices[2].released_by, None);
    assert_eq!(recovery[2]["opened_s"], separations_s[0]);
    assert_eq!(recovery[3]["opened_s"], separations_s[1]);

    let text = streams(&["sim", &path]);
    for line in [
        "recovery: `Middle chute` on part 2 at apogee",
        "recovery: `Booster, tumbling` on part 1 at the separation",
        "recovery: `Middle, tumbling` on part 2 at the separation",
        "lit 0 s after the motor in `Middle tube` burns out",
        "lit 0 s after the motor in `Booster tube` burns out",
        &format!(
            "landing, part 2       {:.1} m ({:.0} ft) from the pad at {:.2} s",
            landings[1].distance_m,
            landings[1].distance_m / FOOT_M,
            landings[1].time_s
        ),
    ] {
        assert!(text.out.contains(line), "{line}\n{}", text.out);
    }
    for line in [
        "note: the stack comes apart under power 2 times: at ",
        "part 2, `Middle`, drops away",
    ] {
        assert!(text.err.contains(line), "{line}\n{}", text.err);
    }
}

/// M4.5g1: a `.ork` configuration that drops its booster under power flies in `hpr sim` as the
/// library flies it, bit for bit: each part under its own parachute, the booster tumbling from
/// the split until its parachute opens, and each part's landing printed. With no device on a
/// part, the booster tumbles to the ground and the sustainer tumbles from its apogee.
#[test]
fn sim_flies_a_powered_separation_as_the_library_does() {
    let folder = tempfile::tempdir().unwrap();
    // A parachute in each stage's tube.
    let ork = two_stage_ork()
        .replacen(
            "<subcomponents><trapezoidfinset><name>Sustainer fins</name>",
            &format!(
                "<subcomponents>{}<trapezoidfinset><name>Sustainer fins</name>",
                apogee_parachute("Sustainer chute", 0.45)
            ),
            1,
        )
        .replacen(
            "<subcomponents><trapezoidfinset><name>Booster fins</name>",
            &format!(
                "<subcomponents>{}<trapezoidfinset><name>Booster fins</name>",
                apogee_parachute("Booster chute", 0.3)
            ),
            1,
        );
    assert_eq!(ork.matches("<parachute>").count(), 2);
    let path = folder.path().join("two-stage-chutes.ork");
    std::fs::write(&path, ork).unwrap();
    let path = path.to_string_lossy().into_owned();
    let map = folder.path().join("chutes.geojson");
    let map_arg = map.to_string_lossy().into_owned();
    let document = json(&["sim", &path, "--export", &map_arg], 0, "sim.schema.json");
    let (flight, devices) = library_staged_flight(&path);
    same_flight(&document, &flight);
    // The booster's landing is among the summary's, which `same_flight` holds to the bit.
    let landings = &flight.summary().body_landings;
    assert_eq!(landings.len(), 1);
    assert_eq!(landings[0].body, Some(1));
    assert_eq!(document["summary"]["body_landings"][0]["body"], 1);

    // The devices: each parachute on its part, and the booster's tumble from the split, released
    // as its parachute opens.
    let recovery = document["recovery"].as_array().unwrap();
    let described: Vec<(&str, &Value, &str, bool)> = recovery
        .iter()
        .map(|d| {
            (
                d["name"].as_str().unwrap(),
                &d["body"],
                d["opens_at"].as_str().unwrap(),
                d["added"].as_bool().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        described,
        [
            ("Sustainer chute", &Value::Null, "apogee", false),
            ("Booster chute", &Value::from(1), "apogee", false),
            ("Booster, tumbling", &Value::from(1), "separation", true),
        ]
    );
    // The sustainer's landing is pinned on the map, under its parachute; the booster's, rough
    // whatever opened, is not.
    let pinned = std::fs::read_to_string(&map).unwrap();
    assert!(pinned.contains("\"landing\""), "{pinned}");
    assert!(!pinned.contains("body 1"), "{pinned}");
    assert_eq!(devices[2].released_by, Some(1));
    let separated_s = flight
        .result()
        .event(hpr::hpr_sim::EventKind::Separation)
        .unwrap()
        .sample
        .time_s;
    let booster = &flight.result().bodies[0];
    let opened = |index: usize| {
        booster
            .event(hpr::hpr_sim::EventKind::Deployment(index))
            .unwrap()
            .sample
            .time_s
    };
    assert_eq!(recovery[2]["opened_s"], separated_s);
    assert_eq!(recovery[1]["opened_s"], opened(1));
    // Its airspeed is its own flight's then, not the sustainer's.
    assert_eq!(
        recovery[1]["opened_airspeed_m_s"],
        booster
            .event(hpr::hpr_sim::EventKind::Deployment(1))
            .unwrap()
            .sample
            .airspeed_m_s
    );
    assert!(opened(1) > separated_s, "{} {separated_s}", opened(1));
    // The booster's parachute releases its tumble as it opens.
    assert_eq!(
        booster
            .event(hpr::hpr_sim::EventKind::Release(2))
            .map(|event| event.sample.time_s),
        Some(opened(1))
    );
    let apogee_s = flight.apogee_time_s().unwrap();
    assert_eq!(recovery[0]["opened_s"], apogee_s);

    // With a smaller parachute the sustainer's descent is long enough to get the note on the
    // airframe's drag (#1623), and the airframe is the sustainer that came down: its nose and
    // tube, 0.60 m long and 33 mm across, a side area of 0.0198 m², not the stack's 0.0297.
    let small = folder.path().join("two-stage-small-chute.ork");
    let file = std::fs::read_to_string(&path).unwrap();
    // The sustainer's chute is the file's only 0.45 m one, so the swap can't miss or hit another.
    assert_eq!(file.matches("<diameter>0.45</diameter>").count(), 1);
    std::fs::write(
        &small,
        file.replacen("<diameter>0.45</diameter>", "<diameter>0.3</diameter>", 1),
    )
    .unwrap();
    let small = small.to_string_lossy().into_owned();
    let small_document = json(&["sim", &small], 0, "sim.schema.json");
    let airframe = &small_document["airframe_drag"];
    assert_eq!(airframe["under"], "Sustainer chute", "{small_document:#}");
    let side_area_m2 = airframe["side_area_m2"].as_f64().unwrap();
    assert!((side_area_m2 - 0.60 * 0.033).abs() < 1e-9, "{side_area_m2}");
    assert!(airframe["descent_time_ratio"].as_f64().unwrap() >= 1.1);

    let text = streams(&["sim", &path]);
    assert!(
        text.err
            .contains("note: the stack comes apart under power at "),
        "{}",
        text.err
    );
    for line in [
        "recovery: `Booster chute` on part 1 at apogee",
        "recovery: `Booster, tumbling` on part 1 at the separation",
        "lit 0 s after the motor in `Booster tube` burns out",
        // The sustainer flies on: its coast from its own burnout to apogee is told.
        "delay                 apogee ",
        &format!(
            "landing, part 1       {:.1} m ({:.0} ft) from the pad at {:.2} s",
            landings[0].distance_m,
            landings[0].distance_m / FOOT_M,
            landings[0].time_s
        ),
    ] {
        assert!(text.out.contains(line), "{line}\n{}", text.out);
    }
    let text = text.both();
    // No delay is cut short by the split. The margins' own line goes on after its least, `before
    // apogee; read the low end` (#730), so it is the one line left out.
    for line in text
        .lines()
        .filter(|line| !line.starts_with("static margin "))
    {
        assert!(!line.contains("before apogee;"), "{line}");
    }
    assert!(!text.contains("fly as one stack"), "{text}");

    // The example as written, with no device: each part tumbles.
    let bare = folder.path().join("two-stage.ork");
    std::fs::write(&bare, two_stage_ork()).unwrap();
    let bare = bare.to_string_lossy().into_owned();
    let document = json(&["sim", &bare], 0, "sim.schema.json");
    let (flight, _) = library_staged_flight(&bare);
    same_flight(&document, &flight);
    let names: Vec<&str> = document["recovery"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| d["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["Sustainer, tumbling", "Booster, tumbling"]);
    // hpr's own tumble brakes no fall it predicts: the sustainer's landing keeps its caveat.
    let notes = document["notes"].as_array().unwrap();
    assert!(
        notes.iter().any(|note| note
            .as_str()
            .unwrap()
            .starts_with("the sustainer has no device of the file's that opens")),
        "{notes:?}"
    );
    let text = streams(&["sim", &bare]).out;
    let landing = text
        .lines()
        .find(|line| line.starts_with("landing   "))
        .unwrap();
    assert!(
        landing.ends_with(": with no recovery device opened soon after apogee, not a prediction"),
        "{text}"
    );

    // A separation edited to a boundary with no stage aft of it is refused, not flown.
    let converted = folder.path().join("two-stage.hpr");
    let converted = converted.to_string_lossy().into_owned();
    assert_eq!(hpr(&["convert", &bare, &converted]).status.code(), Some(0));
    let written = std::fs::read_to_string(&converted).unwrap();
    assert_eq!(
        written.matches("\"after_stage\": 0").count(),
        1,
        "{written}"
    );
    let edited = folder.path().join("edited.hpr");
    std::fs::write(
        &edited,
        written.replace("\"after_stage\": 0", "\"after_stage\": 5"),
    )
    .unwrap();
    let edited = edited.to_string_lossy().into_owned();
    let document = json_error(&["sim", &edited], 1, "input");
    let message = document["error"]["message"].as_str().unwrap();
    assert!(
        message.contains("no stage is aft of the boundary after stage 6"),
        "{message}"
    );
    // The converted design flies the same separation.
    let document = json(&["sim", &converted], 0, "sim.schema.json");
    same_flight(&document, &flight);
}

/// Issue #1240: a design holds its motors twice, and `hpr convert` to `.ork` writes from the list
/// `hpr sim` doesn't fly. A delay, or a thrust curve under the same name, edited in the flown list
/// alone is warned of when the `.ork` is written; the design converted unedited is not.
#[test]
fn convert_to_ork_warns_when_the_flown_motors_differ_from_the_written() {
    let ork = repo_file("validation/fixtures/ork/loft-demo/demo-multi-config.ork");
    let folder = tempfile::tempdir().unwrap();
    let path = |name: &str| folder.path().join(name).to_string_lossy().into_owned();
    let converted = path("multi.hpr");
    assert_eq!(hpr(&["convert", &ork, &converted]).status.code(), Some(0));
    // Every one of these warnings names the list the `.ork` is written from.
    let unedited = streams(&["convert", &converted, &path("unedited.ork")]).both();
    assert!(!unedited.contains("motors.configurations"), "{unedited}");
    let document: Value =
        serde_json::from_str(&std::fs::read_to_string(&converted).unwrap()).unwrap();
    let convert = |document: &Value, name: &str| {
        let edited = path(&format!("{name}.hpr"));
        std::fs::write(&edited, serde_json::to_string_pretty(document).unwrap()).unwrap();
        streams(&["convert", &edited, &path(&format!("{name}.ork"))]).both()
    };

    let mut delayed = document.clone();
    let delay = &mut delayed["rocket"]["configurations"][0]["motors"][0]["delay"];
    assert_eq!(delay["value"].as_f64(), Some(6.0), "{delay}");
    delay["value"] = serde_json::json!(8.0);
    let printed = convert(&delayed, "delayed");
    for wanted in [
        "`rocket.configurations`, which HPR Sim flies, has `H128W`, ejection delay 8 s",
        "`motors.configurations`, which the `.ork` is written from, has `H128W`, ejection delay 6 s",
        "They differ in its ejection delay.",
    ] {
        assert!(printed.contains(wanted), "{wanted}: {printed}");
    }

    // Another configuration's motor flown in the first's place, under the first's name: the
    // `.ork` would still say H128W, and nothing in the name shows it.
    let flown = &document["rocket"]["configurations"];
    let first = &flown[0]["motors"][0];
    let other = flown
        .as_array()
        .unwrap()
        .iter()
        .map(|c| &c["motors"][0])
        .find(|m| m["motor"] != first["motor"])
        .expect("a second curve")
        .clone();
    let mut recurved = document.clone();
    let motor = &mut recurved["rocket"]["configurations"][0]["motors"][0];
    for field in ["motor", "diameter_m", "length_m"] {
        motor[field] = other[field].clone();
    }
    let printed = convert(&recurved, "recurved");
    assert!(printed.contains("has `H128W`"), "{printed}");
    assert!(printed.contains("its thrust curve"), "{printed}");
}

/// Issue #1240: what a `.ork` kept of a part follows the part by its id when the converted
/// document is edited by hand. A mass inserted before the dual-deploy design's avionics doesn't
/// take the avionics' kept type, and the avionics taken out leaves its type out, warned of,
/// rather than putting it on the part now in its place.
#[test]
fn convert_to_ork_keeps_what_was_kept_of_a_part_on_that_part() {
    let ork = repo_file("validation/fixtures/ork/loft-demo/demo-dual-deploy.ork");
    let folder = tempfile::tempdir().unwrap();
    let path = |name: &str| folder.path().join(name).to_string_lossy().into_owned();
    let converted = path("dual.hpr");
    assert_eq!(hpr(&["convert", &ork, &converted]).status.code(), Some(0));
    let document: Value =
        serde_json::from_str(&std::fs::read_to_string(&converted).unwrap()).unwrap();
    // Each edit converted to `.ork`: what is printed, and the design the file reads back as.
    let convert = |document: &Value, name: &str| {
        let edited = path(&format!("{name}.hpr"));
        std::fs::write(&edited, serde_json::to_string_pretty(document).unwrap()).unwrap();
        let written = path(&format!("{name}.ork"));
        let printed = streams(&["convert", &edited, &written]).both();
        let bytes = std::fs::read(&written).unwrap();
        let read = hpr::hpr_io::ork::read(&bytes).unwrap().value;
        (printed, hpr::hpr_io::ork::design(&read).value)
    };
    // The ids of the parts a kept `<masscomponenttype>` lies on, which hpr doesn't read.
    let typed = |design: &hpr::hpr_io::ork::Design| -> Vec<String> {
        let kept = &design.extensions.x_openrocket;
        kept.tags
            .iter()
            .filter(|tag| tag.element.name == "masscomponenttype")
            .filter_map(|tag| {
                kept.owners
                    .iter()
                    .filter(|owner| tag.at.starts_with(&format!("{}/", owner.at)))
                    .max_by_key(|owner| owner.at.len())
                    .map(|owner| owner.id.clone())
            })
            .collect()
    };
    let bay = |document: &Value| -> Vec<Value> {
        document["rocket"]["stages"][0]["components"][1]["children"]
            .as_array()
            .unwrap()
            .clone()
    };
    let avionics = bay(&document)[0].clone();
    assert_eq!(avionics["name"], "Dual-deploy avionics", "{avionics}");
    let id = avionics["id"].as_str().unwrap().to_owned();
    let (printed, back) = convert(&document, "unedited");
    assert!(!printed.contains("kept from the file"), "{printed}");
    assert_eq!(typed(&back), std::slice::from_ref(&id));

    // A mass inserted before the avionics, the first part in its bay now: the type stays on the
    // avionics.
    let mut inserted = document.clone();
    let mut ballast = avionics.clone();
    ballast["id"] = json!("00000000-0000-4000-8000-0000000000aa");
    ballast["name"] = json!("Ballast");
    let mut parts = bay(&inserted);
    parts.insert(0, ballast);
    inserted["rocket"]["stages"][0]["components"][1]["children"] = Value::Array(parts);
    let (printed, back) = convert(&inserted, "inserted");
    assert!(!printed.contains("kept from the file"), "{printed}");
    assert_eq!(typed(&back), std::slice::from_ref(&id));

    // The avionics taken out: its type goes on no other part, and that is said.
    let mut removed = document.clone();
    let mut parts = bay(&removed);
    parts.remove(0);
    removed["rocket"]["stages"][0]["components"][1]["children"] = Value::Array(parts);
    let (printed, back) = convert(&removed, "removed");
    for wanted in [
        format!("no part of the design has the id `{id}`"),
        "(`<masscomponenttype>`) was left out rather than put on the part now in its place"
            .to_owned(),
    ] {
        assert!(printed.contains(&wanted), "{wanted}: {printed}");
    }
    assert_eq!(typed(&back), Vec::<String>::new());
}

/// Issue #1252: the descent leaves out the airframe's own drag, so under a small drogue the fall
/// reads fast and the wind's drift short, the side that flatters a field's size. `hpr sim`
/// says so under the landing line, with the same flight's landing when the airframe's drag,
/// hanging level, is flown beside the devices: later, and in this test's wind off a vertical rail farther
/// from the pad.
#[test]
fn sim_says_what_the_airframes_own_drag_could_do_to_the_landing() {
    let dual = repo_file("validation/fixtures/ork/loft-demo/demo-dual-deploy.ork");
    let args = ["sim", &dual, "--motor", "H54", "--wind", "6"];
    let document = json(&args, 0, "sim.schema.json");
    let airframe = &document["airframe_drag"];
    let number = |value: &Value| value.as_f64().unwrap_or_else(|| panic!("{document:#}"));

    // The airframe's side area from the design: its length times its diameter, a 56 mm tube
    // all the way down. The drag area taken is a long cylinder's 1.2 on it.
    let bytes = std::fs::read(&dual).unwrap();
    let read = hpr::hpr_io::ork::read(&bytes).unwrap().value;
    let ork = hpr::hpr_io::ork::design(&read).value;
    let configuration = ork.motors.default_configuration().unwrap();
    let (id, mount) = (
        configuration.id.clone(),
        configuration.motors[0].mount.clone(),
    );
    let layout = ork.rocket.assemble(&id).unwrap().layout;
    let side_m2 = layout.length_m * layout.reference_diameter_m;
    assert!((number(&airframe["side_area_m2"]) - side_m2).abs() < 1e-12);
    let drag_m2 = number(&airframe["drag_area_m2"]);
    assert_eq!(drag_m2, 1.2 * number(&airframe["side_area_m2"]));

    // The stretch with the least open is the drogue's, 0.46 m across at the file's C_D of 0.8,
    // and the steady descent's ratio is Knacke's with the load's drag kept: by hand,
    // √(1 + 0.1082/0.1330) = 1.347.
    assert_eq!(airframe["under"], "Drogue parachute");
    let open_m2 = number(&airframe["open_drag_area_m2"]);
    assert_eq!(open_m2, 0.8 * std::f64::consts::PI * 0.46 * 0.46 / 4.0);
    let ratio = number(&airframe["descent_time_ratio"]);
    assert_eq!(ratio, (1.0 + drag_m2 / open_m2).sqrt());
    assert!((ratio - 1.347).abs() < 5e-4, "{ratio}");
    assert!(ratio >= hpr_cli::sim::AIRFRAME_DRAG_FROM_RATIO);

    // Its landing is the library's flight with the airframe's stand-in beside the file's
    // devices, opening with the drogue: the distance, the time and the northing, bit for bit.
    let motor = hpr::Motor::from_catalog("H54").unwrap();
    let environment = hpr::Environment::new(0.0, 0.0, 0.0)
        .unwrap()
        .with_constant_wind(6.0, 0.0)
        .unwrap();
    let (flight, _) = library_flight_with(
        ork.rocket.clone(),
        Some(&ork.recovery),
        &id,
        &mount,
        Some(&motor),
        &environment,
        |b| b,
        |devices| {
            let drogue = devices
                .iter()
                .find(|device| device.name == "Drogue parachute")?;
            Some(drogue.airframe_beside(drag_m2))
        },
    );
    let with_airframe = flight.landing().unwrap();
    let said = &airframe["landing"];
    assert_eq!(number(&said["distance_m"]), with_airframe.distance_m);
    assert_eq!(number(&said["time_s"]), with_airframe.time_s);
    assert_eq!(number(&said["north_m"]), with_airframe.north_m);

    // Which way the printed landing errs in wind: it is nearer the pad and sooner than the one
    // with the airframe's drag, downwind of the pad both times (the wind is from the north).
    let printed = &document["summary"]["landing"];
    assert!(number(&printed["north_m"]) < 0.0 && with_airframe.north_m < 0.0);
    assert!(with_airframe.distance_m > number(&printed["distance_m"]) + 10.0);
    assert!(with_airframe.time_s > number(&printed["time_s"]) + 1.0);

    // The text says it right under the landing line.
    let flown = streams(&args).out;
    let note = format!(
        "(the descent leaves out the airframe's own drag, so the fall reads fast and a wind's \
         drift short. Hanging level under `Drogue parachute` it could add {drag_m2:.3} m² to the \
         {open_m2:.3} m² open, and a steady fall there would take {ratio:.2} times as long. \
         Flown with that drag added, the rocket lands {:.1} m ({:.0} ft) from the pad at {:.2} \
         s. That landing can be nearer the pad than the one above, or farther. That is \
         one model's high end for the body, not a bound, and no logged descent has \
         checked it: https://hpr.fusionspace.co/physics/recovery.html#airframe-drag)",
        with_airframe.distance_m,
        with_airframe.distance_m / FOOT_M,
        with_airframe.time_s,
    );
    let lines: Vec<&str> = flown.lines().collect();
    let at = lines
        .iter()
        .position(|line| line.starts_with("landing "))
        .unwrap_or_else(|| panic!("{flown}"));
    let under: Vec<&str> = lines[at + 1..]
        .iter()
        .copied()
        .take_while(|line| !line.is_empty())
        .collect();
    assert_eq!(under.join(" "), note, "{flown}");
    assert!(under.iter().all(|line| line.chars().count() <= 100));

    // In calm air off a rail leaning 10° the rocket lands downrange, and the same drag brings
    // the landing nearer the pad while the fall still takes longer: the note is there, and
    // neither landing bounds the other.
    let leaning = ["sim", &dual, "--motor", "H54", "--inclination", "80"];
    let document = json(&leaning, 0, "sim.schema.json");
    let (printed, said) = (
        &document["summary"]["landing"],
        &document["airframe_drag"]["landing"],
    );
    assert!(number(&said["distance_m"]) < number(&printed["distance_m"]) - 5.0);
    assert!(number(&said["time_s"]) > number(&printed["time_s"]) + 1.0);
    assert!(streams(&leaning).out.contains("a wind's drift short"));

    // No note where it would say little or nothing. The main alone from apogee has about ten
    // times the airframe's drag area open: a ratio of 1.05, below the line.
    let xml = hpr::hpr_io::ork::container::unpack(&bytes)
        .unwrap()
        .value
        .design;
    let folder = tempfile::tempdir().unwrap();
    let write = |name: &str, xml: String| {
        let path = folder.path().join(name);
        std::fs::write(&path, xml).unwrap();
        path.to_string_lossy().into_owned()
    };
    assert_eq!(xml.matches("<deployevent>apogee</deployevent>").count(), 1);
    assert_eq!(
        xml.matches("<deployevent>altitude</deployevent>").count(),
        1
    );
    let main_alone = write(
        "main-alone.ork",
        xml.replace(
            "<deployevent>apogee</deployevent>",
            "<deployevent>never</deployevent>",
        )
        .replace(
            "<deployevent>altitude</deployevent>",
            "<deployevent>apogee</deployevent>",
        ),
    );
    let args = ["sim", &main_alone, "--motor", "H54", "--wind", "6"];
    let document = json(&args, 0, "sim.schema.json");
    assert!(document["airframe_drag"].is_null(), "{document:#}");
    assert!(document["recovery"][0]["opened_s"].is_number());
    let flown = streams(&args).out;
    assert!(!flown.contains("the airframe's own drag"), "{flown}");
    assert!(!flown.contains("not a prediction"), "{flown}");

    // Nor where the landing is no prediction: the drogue 3 s late leaves the fall from apogee
    // unbraked, and the landing line says that instead.
    let apogee = xml.find("<deployevent>apogee</deployevent>").unwrap();
    let late = write(
        "late-drogue.ork",
        format!(
            "{}{}",
            &xml[..apogee],
            xml[apogee..].replacen(
                "<deploydelay>0.0</deploydelay>",
                "<deploydelay>3.0</deploydelay>",
                1
            )
        ),
    );
    let args = ["sim", &late, "--motor", "H54", "--wind", "6"];
    let document = json(&args, 0, "sim.schema.json");
    assert!(document["airframe_drag"].is_null(), "{document:#}");
    let flown = streams(&args).out;
    assert!(!flown.contains("the airframe's own drag"), "{flown}");
    assert!(
        flown.contains(": with no recovery device opened soon after apogee, not a prediction"),
        "{flown}"
    );
}

/// Issue #1252: where a device opens on the way up, the airframe's drag is added from the apogee,
/// not from that opening. A rocket still climbing nose first isn't hanging level, and its side's
/// drag from then would cut the climb short.
#[test]
fn sim_adds_the_airframes_drag_from_apogee_when_a_device_opens_on_the_way_up() {
    // The demo's drogue set to open 6 s after launch: after the H54's burnout, before apogee.
    let dual = repo_file("validation/fixtures/ork/loft-demo/demo-dual-deploy.ork");
    let bytes = std::fs::read(&dual).unwrap();
    let xml = hpr::hpr_io::ork::container::unpack(&bytes)
        .unwrap()
        .value
        .design;
    let at = xml.find("<deployevent>apogee</deployevent>").unwrap();
    let early_xml = format!(
        "{}{}",
        &xml[..at],
        xml[at..]
            .replacen(
                "<deployevent>apogee</deployevent>",
                "<deployevent>launch</deployevent>",
                1
            )
            .replacen(
                "<deploydelay>0.0</deploydelay>",
                "<deploydelay>6.0</deploydelay>",
                1
            )
    );
    let folder = tempfile::tempdir().unwrap();
    let early = folder.path().join("early-drogue.ork");
    std::fs::write(&early, &early_xml).unwrap();
    let early = early.to_string_lossy().into_owned();
    let document = json(
        &["sim", &early, "--motor", "H54", "--wind", "6"],
        0,
        "sim.schema.json",
    );
    let number = |value: &Value| value.as_f64().unwrap_or_else(|| panic!("{document:#}"));
    let opened_s = document["recovery"]
        .as_array()
        .unwrap()
        .iter()
        .find(|device| device["name"] == "Drogue parachute")
        .map(|device| number(&device["opened_s"]))
        .unwrap();
    let apogee_s = number(&document["summary"]["apogee"]["time_s"]);
    assert_eq!(opened_s, 6.0);
    assert!(opened_s < apogee_s - 1.0, "{document:#}");
    let airframe = &document["airframe_drag"];
    assert_eq!(airframe["under"], "Drogue parachute");
    let drag_m2 = number(&airframe["drag_area_m2"]);

    // The library's flight of the same file with the stand-in at apogee, and with it opening
    // with the drogue: the note's landing has the first's distance and time, bit for bit, and
    // not the second's time.
    let read = hpr::hpr_io::ork::read(early_xml.as_bytes()).unwrap().value;
    let ork = hpr::hpr_io::ork::design(&read).value;
    let configuration = ork.motors.default_configuration().unwrap();
    let (id, mount) = (
        configuration.id.clone(),
        configuration.motors[0].mount.clone(),
    );
    let motor = hpr::Motor::from_catalog("H54").unwrap();
    let environment = hpr::Environment::new(0.0, 0.0, 0.0)
        .unwrap()
        .with_constant_wind(6.0, 0.0)
        .unwrap();
    let flown = |from_apogee: bool| {
        let (flight, _) = library_flight_with(
            ork.rocket.clone(),
            Some(&ork.recovery),
            &id,
            &mount,
            Some(&motor),
            &environment,
            |b| b,
            |devices| {
                let drogue = devices
                    .iter()
                    .find(|device| device.name == "Drogue parachute")?;
                let mut airframe = drogue.airframe_beside(drag_m2);
                if from_apogee {
                    airframe.trigger = hpr::Trigger::Apogee;
                    airframe.lag_s = 0.0;
                }
                Some(airframe)
            },
        );
        (flight.apogee_m().unwrap(), *flight.landing().unwrap())
    };
    let (from_apogee_m, from_apogee) = flown(true);
    let (with_drogue_m, with_drogue) = flown(false);
    let said = &airframe["landing"];
    assert_eq!(number(&said["distance_m"]), from_apogee.distance_m);
    assert_eq!(number(&said["time_s"]), from_apogee.time_s);
    assert_ne!(number(&said["time_s"]), with_drogue.time_s);
    // The stand-in at apogee leaves the printed apogee where it is; with the drogue it would
    // cut it and end the fall sooner.
    let apogee_m = number(&document["summary"]["apogee"]["height_above_ground_m"]);
    assert_eq!(from_apogee_m, apogee_m);
    assert!(with_drogue_m < apogee_m - 1.0, "{with_drogue_m} {apogee_m}");
    assert!(from_apogee.time_s > with_drogue.time_s);
    assert!(from_apogee.time_s > number(&document["summary"]["landing"]["time_s"]) + 1.0);
}

/// M4.5a: a `.ork`'s parachutes fly in `hpr sim` as the library maps and flies them, bit for bit:
/// the Loft demo's drogue at apogee and its main at 150 m, on the catalog's H54. The landing is a
/// prediction once a device opened, so its caveat goes and the map keeps its landing.
#[test]
fn sim_flies_a_ork_s_recovery_as_the_library_does() {
    let file = "validation/fixtures/ork/loft-demo/demo-dual-deploy.ork";
    let folder = tempfile::tempdir().unwrap();
    let csv = folder.path().join("flight.csv");
    let geojson = folder.path().join("flight.geojson");
    let (csv_arg, geojson_arg) = (
        csv.to_string_lossy().into_owned(),
        geojson.to_string_lossy().into_owned(),
    );
    let design = repo_file(file);
    let document = json(
        &[
            "sim",
            &design,
            "--motor",
            "H54",
            "--export",
            &csv_arg,
            "--export",
            &geojson_arg,
        ],
        0,
        "sim.schema.json",
    );

    let bytes = std::fs::read(&design).unwrap();
    let read = hpr::hpr_io::ork::read(&bytes).unwrap().value;
    let ork = hpr::hpr_io::ork::design(&read).value;
    let configuration = ork.motors.default_configuration().unwrap();
    let (id, mount) = (
        configuration.id.clone(),
        configuration.motors[0].mount.clone(),
    );
    let motor = hpr::Motor::from_catalog("H54").unwrap();
    let environment = hpr::Environment::new(0.0, 0.0, 0.0).unwrap();
    let (flight, recorder) = library_flight_recovered(
        ork.rocket.clone(),
        Some(&ork.recovery),
        &id,
        &mount,
        Some(&motor),
        &environment,
        |b| b,
    );
    same_flight(&document, &flight);
    assert_eq!(
        std::fs::read_to_string(&csv).unwrap(),
        hpr::hpr_sim::export::csv(&recorder).unwrap()
    );

    // Both devices, in the file's order, each opened when the library's flight opened it.
    let recovery = document["recovery"].as_array().unwrap();
    let names: Vec<&str> = recovery
        .iter()
        .map(|d| d["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["Main parachute", "Drogue parachute"]);
    assert_eq!(recovery[0]["opens_at"], "altitude");
    assert_eq!(recovery[0]["height_above_ground_m"], 150.0);
    assert_eq!(recovery[1]["opens_at"], "apogee");
    for (index, device) in recovery.iter().enumerate() {
        let opened = flight
            .result()
            .events
            .iter()
            .find(|event| event.kind == hpr::hpr_sim::EventKind::Deployment(index))
            .map(|event| event.sample.time_s)
            .unwrap();
        assert_eq!(
            device["opened_s"].as_f64().unwrap().to_bits(),
            opened.to_bits()
        );
    }
    let drogue = recovery[1]["drag_area_m2"].as_f64().unwrap();
    assert_eq!(drogue, 0.8 * std::f64::consts::PI * 0.46 * 0.46 / 4.0);

    let notes = document["notes"].as_array().unwrap();
    assert!(
        notes.iter().any(|n| n
            .as_str()
            .unwrap()
            .starts_with("the file's 2 recovery devices fly as OpenRocket flies them")),
        "{notes:?}"
    );
    assert!(
        !notes
            .iter()
            .any(|n| n.as_str().unwrap().contains("not a prediction")),
        "{notes:?}"
    );
    // The map keeps the landing the flight predicts.
    let map = std::fs::read_to_string(&geojson).unwrap();
    assert!(map.contains("anding"), "{map}");
    let text = streams(&["sim", &design, "--motor", "H54"]);
    assert!(
        text.out
            .contains("\nrecovery: `Drogue parachute` at apogee, 0.133 m² of drag area, opened at"),
        "{}",
        text.out
    );
    let text = text.both();
    assert!(!text.contains("not a prediction"), "{text}");
}

/// A motor file flies as the library reads it: the F15's `.rse` and the H54's `.eng`, each in
/// the probe's mount, and every recording format is written.
#[test]
fn sim_flies_a_motor_file_as_the_library_does() {
    let (rocket, id, mount) = probe_design();
    let environment = hpr::Environment::new(0.0, 0.0, 0.0).unwrap();
    for (file, format) in [
        ("curves/5f923edb1bca5800041716ab.rse", "rse"),
        ("curves/5f4294d20002e90000000735.eng", "eng"),
    ] {
        let path = curve_file(file);
        let text = std::fs::read_to_string(&path).unwrap();
        let motor = match format {
            "rse" => hpr::Motor::from_rse(&text).unwrap(),
            _ => hpr::Motor::from_eng(&text).unwrap(),
        };
        let folder = tempfile::tempdir().unwrap();
        let exports: Vec<String> = ["f.csv", "f.json", "f.parquet", "f.geojson", "f.kml"]
            .iter()
            .map(|name| folder.path().join(name).to_string_lossy().into_owned())
            .collect();
        let design = repo_file(PROBE);
        let mut args = vec!["sim", design.as_str(), "--motor", path.as_str()];
        for export in &exports {
            args.extend(["--export", export.as_str()]);
        }
        let document = json(&args, 0, "sim.schema.json");
        let (flight, recorder) = library_flight(
            rocket.clone(),
            &id,
            &mount,
            Some(&motor),
            &environment,
            |b| b,
        );
        same_flight(&document, &flight);
        assert_eq!(document["motors"][0]["source"]["kind"], "file", "{file}");
        assert_eq!(document["motors"][0]["source"]["format"], format, "{file}");
        assert_eq!(document["motors"][0]["designation"], motor.designation());
        let written: Vec<&str> = document["exports"]
            .as_array()
            .unwrap()
            .iter()
            .map(|e| e["format"].as_str().unwrap())
            .collect();
        assert_eq!(written, ["csv", "json", "parquet", "geojson", "kml"]);
        // The Parquet file's rows are the library's, with the JSON recording's fields after the
        // program's pairs in its footer.
        let recording: Value =
            serde_json::from_str(&std::fs::read_to_string(&exports[1]).unwrap()).unwrap();
        let keys = ["design", "configuration", "catalog_as_of", "kind", "trust"];
        let about: Vec<(&str, &str)> = keys
            .iter()
            .map(|key| (*key, recording[key].as_str().unwrap()))
            .collect();
        assert_eq!(
            std::fs::read(&exports[2]).unwrap(),
            hpr::hpr_sim::export::parquet_with(&recorder, &about).unwrap()
        );
        // With no recovery device opened, the maps pin no landing: only the path.
        let map: Value =
            serde_json::from_str(&std::fs::read_to_string(&exports[3]).unwrap()).unwrap();
        let kinds: Vec<&str> = map["features"]
            .as_array()
            .unwrap()
            .iter()
            .map(|f| f["geometry"]["type"].as_str().unwrap())
            .collect();
        assert_eq!(kinds, ["LineString"], "{file}");
        let kml = std::fs::read_to_string(&exports[4]).unwrap();
        assert!(
            kml.contains("<LineString>") && !kml.contains("<Point>"),
            "{file}"
        );
        for export in &exports {
            assert!(!std::fs::read(export).unwrap().is_empty(), "{export}");
        }
    }
}

/// `hpr sim --weather` flies the profile `hpr weather` writes: a profile written from a saved
/// Open-Meteo answer flies through the command and through the library, with the same air and
/// winds, to the same numbers bit for bit (#265). The output names the profile and gives no single
/// wind; the profile's hot day flies higher than the standard atmosphere's from the same site.
#[test]
fn sim_flies_the_profile_hpr_weather_writes() {
    let scratch = tempfile::tempdir().unwrap();
    let written = scratch.path().join("profile.json");
    let written = written.to_str().unwrap();
    let recording = repo_file("crates/hpr-net/tests/fixtures/replay/open-meteo-historical.json");
    json(
        &[
            "weather",
            "open-meteo",
            "--time",
            "2025-06-21T15:30Z",
            "--from",
            &recording,
            "--output",
            written,
        ],
        0,
        "weather.schema.json",
    );
    let profile: hpr::hpr_atmos::SoundingProfile =
        serde_json::from_str(&std::fs::read_to_string(written).unwrap()).unwrap();
    // The site sits at the profile's lowest level, its ground.
    let ground_m = profile.levels()[0].height_msl_m;
    assert_eq!(ground_m, 1400.0);
    let elevation = ground_m.to_string();
    let path = repo_file("validation/designs/synthetic-54mm-three-fin.json");
    let site = [
        "--latitude",
        "32.99",
        "--longitude",
        "-106.97",
        "--elevation",
        &elevation,
    ];
    let mut args = vec!["sim", path.as_str()];
    args.extend(site);
    args.extend(["--weather", written]);
    let document = json(&args, 0, "sim.schema.json");

    let design: hpr::hpr_design::Rocket =
        serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    let wind = profile
        .wind()
        .expect("an Open-Meteo profile has winds")
        .clone();
    let environment = hpr::Environment::new(32.99, -106.97, ground_m)
        .unwrap()
        .with_atmosphere(profile.clone())
        .with_wind(wind);
    let (flight, _) = library_flight(design.clone(), "i175", "", None, &environment, |b| b);
    same_flight(&document, &flight);
    assert_eq!(document["launch"]["atmosphere"], "profile profile.json");
    assert_eq!(document["launch"]["wind_speed_m_s"], Value::Null);
    assert_eq!(document["launch"]["wind_from_deg"], Value::Null);

    // The profile mattered: the standard atmosphere's flight from the same site differs, and the
    // profile's 302.75 K ground air, thinner than the standard's 279.05 K at 1,400 m, flies higher.
    let standard = hpr::Environment::new(32.99, -106.97, ground_m).unwrap();
    let (calm, _) = library_flight(design, "i175", "", None, &standard, |b| b);
    let apogee = |flight: &hpr::Flight| flight.summary().apogee.unwrap().height_above_ground_m;
    assert!(
        apogee(&flight) > apogee(&calm) + 50.0,
        "{} {}",
        apogee(&flight),
        apogee(&calm)
    );
    let text = String::from_utf8(hpr(&args).stdout).unwrap();
    assert!(
        text.contains("in the air and winds of profile.json"),
        "{text}"
    );
    // The profile's time is unchecked (#1263): warned of at its file, in the JSON and on standard
    // error, and never without a profile.
    let unchecked = |document: &Value| {
        document["warnings"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|w| w["message"].as_str().unwrap().contains("issue #1263"))
            .map(|w| w["at"].as_str().unwrap().to_owned())
            .collect::<Vec<_>>()
    };
    assert_eq!(unchecked(&document), ["profile.json"]);
    let said = String::from_utf8(hpr(&args).stderr).unwrap();
    assert!(
        said.contains("the profile keeps no time of its own") && said.contains("issues/1263"),
        "{said}"
    );
    let mut without = vec!["sim", path.as_str()];
    without.extend(site);
    let plain = json(&without, 0, "sim.schema.json");
    assert!(unchecked(&plain).is_empty());

    // The weather's issues reach the flight (#595, #890). Open-Meteo's profile gives humidity and
    // a wind table, so #890 alone; the standard atmosphere with no wind, neither. The same profile
    // with its humidity taken out, as ERA5's has none, flies its air dry: both, in `hpr sim` and
    // in `hpr mc`'s nominal flight, beside one #1263 warning.
    let weathers = |document: &Value| -> Vec<u64> {
        document["issues"]
            .as_array()
            .unwrap()
            .iter()
            .map(|issue| issue["issue"].as_u64().unwrap())
            .filter(|number| [595, 890].contains(number))
            .collect()
    };
    assert_eq!(weathers(&document), [890]);
    assert_eq!(weathers(&plain), Vec::<u64>::new());
    let mut humidity_out: Value =
        serde_json::from_str(&std::fs::read_to_string(written).unwrap()).unwrap();
    for level in humidity_out["levels"].as_array_mut().unwrap() {
        assert!(
            level
                .as_object_mut()
                .unwrap()
                .remove("relative_humidity")
                .is_some()
        );
    }
    let no_humidity = scratch.path().join("no-humidity.json");
    std::fs::write(&no_humidity, humidity_out.to_string()).unwrap();
    let no_humidity = no_humidity.to_str().unwrap();
    let mut dry_sim = vec!["sim", path.as_str(), "--weather", no_humidity];
    dry_sim.extend(site);
    assert_eq!(weathers(&json(&dry_sim, 0, "sim.schema.json")), [595, 890]);
    let mut dry_mc = vec!["mc", path.as_str(), "--runs", "2", "--seed", "1"];
    dry_mc.extend(site);
    dry_mc.extend(["--weather", no_humidity]);
    let run = json(&dry_mc, 0, "mc.schema.json");
    assert_eq!(weathers(&run), [595, 890]);
    assert_eq!(unchecked(&run), ["no-humidity.json"]);
    // Flown in the profile's air, the trust note says what the report's flights flew in and
    // leaves out the standard-air caveat, in the JSON and the text, as `hpr mc` does (#1256).
    let mut runs = vec!["mc", path.as_str(), "--runs", "2", "--seed", "1"];
    runs.extend(site);
    runs.extend(["--weather", written]);
    let mc_text = String::from_utf8(hpr(&runs).stdout).unwrap();
    for note in [document["trust"].as_str().unwrap(), &text, &mc_text] {
        let note = note.split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(
            note.contains("HPR Sim flew each in its day's air from ERA5"),
            "{note}"
        );
        assert!(!note.contains("standard atmosphere"), "{note}");
        assert!(!note.contains("--weather flies"), "{note}");
    }

    // A site below the profile's lowest level is refused, its range shown rounded inward to
    // 0.1 m (the top level is 24,212.504 m).
    let mut below = vec!["sim", path.as_str(), "--weather", written];
    below.extend(["--elevation", "0"]);
    let refused = hpr(&below);
    assert_eq!(refused.status.code(), Some(1));
    let said = String::from_utf8(refused.stderr).unwrap();
    assert!(said.contains("1400 to 24212.5 m above sea level"), "{said}");
    assert!(said.contains("`--elevation 1400`"), "{said}");
    // A profile with no winds is refused, not flown in calm air under the profile's name.
    let mut dry: Value = serde_json::from_str(&std::fs::read_to_string(written).unwrap()).unwrap();
    for level in dry["levels"].as_array_mut().unwrap() {
        let level = level.as_object_mut().unwrap();
        level.remove("wind_speed_m_s");
        level.remove("wind_direction_from_rad");
    }
    let dry_path = scratch.path().join("dry.json");
    std::fs::write(&dry_path, dry.to_string()).unwrap();
    let mut no_winds = args.clone();
    let at = no_winds.iter().position(|arg| *arg == written).unwrap();
    no_winds[at] = dry_path.to_str().unwrap();
    let refused = hpr(&no_winds);
    assert_eq!(refused.status.code(), Some(1));
    let said = String::from_utf8(refused.stderr).unwrap();
    assert!(said.contains("the profile gives no winds"), "{said}");

    // A single wind beside the profile's is refused before anything flies.
    let mut beside = args.clone();
    beside.extend(["--wind", "3"]);
    let refused = hpr(&beside);
    assert_eq!(refused.status.code(), Some(2));
    let said = String::from_utf8(refused.stderr).unwrap();
    assert!(
        said.contains("'--weather <FILE>' cannot be used with '--wind <M_S>'"),
        "{said}"
    );
}

/// A `--weather` profile whose numbers no air on Earth has is warned of at the profile's file:
/// pressures in hPa and heights in feet, each unit named, a level too warm, one whose height is off
/// by a fifth, a wind of kilometers a second and directions in degrees. All pass
/// `SoundingProfile`'s own checks and would otherwise fly without a word. The profile as `hpr
/// weather` writes it gets none.
#[test]
fn sim_warns_of_a_profile_no_air_column_has() {
    let scratch = tempfile::tempdir().unwrap();
    let written = scratch.path().join("profile.json");
    let written = written.to_str().unwrap();
    let recording = repo_file("crates/hpr-net/tests/fixtures/replay/open-meteo-historical.json");
    let fetched = hpr(&[
        "weather",
        "open-meteo",
        "--time",
        "2025-06-21T15:30Z",
        "--from",
        &recording,
        "--output",
        written,
    ]);
    assert_eq!(fetched.status.code(), Some(0));
    let saved: Value = serde_json::from_str(&std::fs::read_to_string(written).unwrap()).unwrap();
    let path = repo_file("validation/designs/synthetic-54mm-three-fin.json");
    // The warnings about the profile's numbers, with `field` of every level (or the third alone)
    // multiplied by `factor`; the launch stands on the lowest level.
    let warned = |field: &str, third_alone: bool, factor: f64| -> Vec<String> {
        let mut profile = saved.clone();
        for (index, level) in profile["levels"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .enumerate()
        {
            if !third_alone || index == 2 {
                level[field] = (level[field].as_f64().unwrap() * factor).into();
            }
        }
        let base_m = profile["levels"][0]["height_msl_m"].as_f64().unwrap() + 1.0;
        let file = scratch.path().join("edited.json");
        std::fs::write(&file, profile.to_string()).unwrap();
        let output = hpr(&[
            "sim",
            &path,
            "--no-spread",
            "--weather",
            file.to_str().unwrap(),
            "--elevation",
            &base_m.to_string(),
            "--latitude",
            "32.99",
            "--longitude",
            "-106.97",
            "--json",
        ]);
        assert_eq!(output.status.code(), Some(0), "{output:?}");
        let document: Value = serde_json::from_slice(&output.stdout).unwrap();
        document["warnings"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|warning| warning["at"] == "edited.json")
            .map(|warning| warning["message"].as_str().unwrap().to_owned())
            .filter(|message| {
                message.contains("the Earth's air") || message.contains("more than a full turn")
            })
            .collect()
    };
    let one = |messages: Vec<String>, words: &str| {
        assert_eq!(messages.len(), 1, "{messages:?}");
        assert!(messages[0].contains(words), "{messages:?}");
    };
    assert_eq!(warned("pressure_pa", false, 1.0), Vec::<String>::new());
    one(
        warned("pressure_pa", false, 0.01),
        "look to be in hPa, read as Pa",
    );
    one(
        warned("height_msl_m", false, 1.0 / 0.3048),
        "look to be in feet, read as meters",
    );
    one(
        warned("temperature_k", true, 1.5),
        "one has a temperature of",
    );
    one(
        warned("height_msl_m", true, 1.2),
        "doesn't fit the levels around it",
    );
    one(warned("wind_speed_m_s", true, 1000.0), "one has a wind of");
    one(
        warned(
            "wind_direction_from_rad",
            false,
            180.0 / std::f64::consts::PI,
        ),
        "in radians, not degrees",
    );
}

/// Issue #1222: a flight that rises past its `--weather` profile's top level is warned, at the
/// profile's file, how far past and that the top's wind was held, by `hpr sim` and, counting its
/// flights, by `hpr mc`; inside the profile, nothing. `hpr weather` keeps the profile's longitude,
/// and a site more than 100 km from where the profile was measured is warned too, by latitude
/// alone for a file that keeps none.
#[test]
fn sim_warns_past_the_profiles_top_and_far_from_its_site() {
    let scratch = tempfile::tempdir().unwrap();
    let written = scratch.path().join("profile.json");
    let written = written.to_str().unwrap();
    let recording = repo_file("crates/hpr-net/tests/fixtures/replay/open-meteo-historical.json");
    let fetched = hpr(&[
        "weather",
        "open-meteo",
        "--time",
        "2025-06-21T15:30Z",
        "--from",
        &recording,
        "--output",
        written,
    ]);
    assert_eq!(fetched.status.code(), Some(0));
    let mut saved: Value =
        serde_json::from_str(&std::fs::read_to_string(written).unwrap()).unwrap();
    // The answer's grid point, kept beside its latitude.
    let longitude_deg = saved["longitude_rad"].as_f64().unwrap().to_degrees();
    assert!((longitude_deg + 106.97).abs() < 0.2, "{longitude_deg}");
    let path = repo_file("validation/designs/synthetic-54mm-three-fin.json");
    let site = |latitude: &'static str| {
        [
            "--latitude",
            latitude,
            "--longitude",
            "-106.97",
            "--elevation",
            "1400",
        ]
    };
    let sim = |profile: &str, latitude: &'static str| {
        let mut args = vec!["sim", path.as_str(), "--no-spread", "--weather", profile];
        args.extend(site(latitude));
        args.push("--json");
        let output = hpr(&args);
        assert_eq!(output.status.code(), Some(0), "{output:?}");
        serde_json::from_slice::<Value>(&output.stdout).unwrap()
    };
    // Every `--weather` flight warns that its profile's time is unchecked (#1263), once, at the
    // profile's file; the rest are this test's.
    let warnings = |document: &Value| -> Vec<(String, String)> {
        let all = document["warnings"].as_array().unwrap();
        let unchecked = |w: &&Value| w["message"].as_str().unwrap().contains("issue #1263");
        assert_eq!(all.iter().filter(unchecked).count(), 1, "{all:?}");
        all.iter()
            .filter(|w| !unchecked(w))
            .map(|w| {
                (
                    w["at"].as_str().unwrap().to_owned(),
                    w["message"].as_str().unwrap().to_owned(),
                )
            })
            .collect()
    };
    // The whole profile reaches 24 km and was fetched for this site: no warning.
    let whole = sim(written, "32.99");
    assert!(warnings(&whole).is_empty(), "{:?}", warnings(&whole));
    let apogee_m = whole["summary"]["apogee"]["height_above_ground_m"]
        .as_f64()
        .unwrap();
    // The same profile cut at its last level under half the apogee, above the site.
    let top_msl_m = 1400.0 + apogee_m / 2.0;
    let levels = saved["levels"].as_array_mut().unwrap();
    levels.retain(|level| level["height_msl_m"].as_f64().unwrap() <= top_msl_m);
    assert!(levels.len() >= 2, "{levels:?}");
    let cut_top_m = levels.last().unwrap()["height_msl_m"].as_f64().unwrap();
    let cut = scratch.path().join("cut.json");
    std::fs::write(&cut, saved.to_string()).unwrap();
    let cut = cut.to_str().unwrap();
    let document = sim(cut, "32.99");
    let [(at, message)] = &warnings(&document)[..] else {
        panic!("{:?}", warnings(&document))
    };
    assert_eq!(at, "cut.json");
    let past_m = document["summary"]["apogee"]["height_above_ground_m"]
        .as_f64()
        .unwrap()
        + 1400.0
        - cut_top_m;
    assert!(past_m > apogee_m / 3.0, "{past_m} {apogee_m}");
    // Whole meters as the message gives them; the apogee is the rocket's highest point here.
    let said = format!(
        "{past_m:.0} m above the weather profile's highest level at {cut_top_m:.0} m; above it, \
         the end level's wind is held and the air is the standard atmosphere's"
    );
    assert!(message.contains(&said), "{message}\n{said}");
    assert!(message.starts_with("the flight rose to "), "{message}");
    // The text gives it as a warning at the file.
    let mut text_args = vec!["sim", path.as_str(), "--no-spread", "--weather", cut];
    text_args.extend(site("32.99"));
    let text = String::from_utf8(hpr(&text_args).stderr).unwrap();
    assert!(text.contains("cut.json, the flight rose to"), "{text}");
    // `hpr mc` counts its flights past the top: the nominal one and both scattered ones.
    let mut runs = vec!["mc", path.as_str(), "--runs", "2", "--seed", "1"];
    runs.extend(["--weather", cut]);
    runs.extend(site("32.99"));
    runs.push("--json");
    let output = hpr(&runs);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let run: Value = serde_json::from_slice(&output.stdout).unwrap();
    let [(at, message)] = &warnings(&run)[..] else {
        panic!("{:?}", warnings(&run))
    };
    assert_eq!(at, "cut.json");
    assert!(
        message.starts_with("the highest of the run's flights rose to ")
            && message.ends_with(
                "; the nominal flight rose above it, and 2 of the 2 scattered flights with an \
                 apogee did"
            ),
        "{message}"
    );

    // A site about 2° north of the profile's grid point, 221 km, is warned of; the whole profile
    // is still flown, so that is the only warning.
    let far = sim(written, "34.99");
    let [(at, message)] = &warnings(&far)[..] else {
        panic!("{:?}", warnings(&far))
    };
    assert_eq!(at, "profile.json");
    assert!(
        message.contains("km from the site at 34.99°, -106.97°: more than 100 km away"),
        "{message}"
    );
    assert!(
        message.contains("° longitude, 221 km from the site"),
        "{message}"
    );
    // A file without a longitude, as older builds wrote, is compared by latitude alone.
    let mut older: Value =
        serde_json::from_str(&std::fs::read_to_string(written).unwrap()).unwrap();
    older
        .as_object_mut()
        .unwrap()
        .remove("longitude_rad")
        .unwrap();
    let older_path = scratch.path().join("older.json");
    std::fs::write(&older_path, older.to_string()).unwrap();
    let older = sim(older_path.to_str().unwrap(), "34.99");
    let [(_, message)] = &warnings(&older)[..] else {
        panic!("{:?}", warnings(&older))
    };
    assert!(
        message.contains("only the latitudes are compared"),
        "{message}"
    );
    // Half a degree north is inside 100 km: nothing.
    assert!(warnings(&sim(written, "33.49")).is_empty());
}

/// Issue #1727: `hpr sim`'s scattered flights, the 1,000 behind the apogee's ranges, are checked
/// against the `--weather` profile's top. With the top 4% of the apogee above the flight's own,
/// the flight stays under it and some scattered flights rise past: one warning at the profile's
/// file counts them, gives the highest, and says the flight stayed below.
#[test]
fn sim_counts_its_scattered_flights_past_the_profiles_top() {
    let scratch = tempfile::tempdir().unwrap();
    let written = scratch.path().join("profile.json");
    let written = written.to_str().unwrap();
    let recording = repo_file("crates/hpr-net/tests/fixtures/replay/open-meteo-historical.json");
    let fetched = hpr(&[
        "weather",
        "open-meteo",
        "--time",
        "2025-06-21T15:30Z",
        "--from",
        &recording,
        "--output",
        written,
    ]);
    assert_eq!(fetched.status.code(), Some(0));
    let path = repo_file("validation/designs/synthetic-54mm-three-fin.json");
    let site = [
        "--latitude",
        "32.99",
        "--longitude",
        "-106.97",
        "--elevation",
        "1400",
    ];
    let sim = |profile: &str| {
        let mut args = vec!["sim", path.as_str(), "--weather", profile];
        args.extend(site);
        args.push("--json");
        let output = hpr_whole(&args);
        assert_eq!(output.status.code(), Some(0), "{output:?}");
        serde_json::from_slice::<Value>(&output.stdout).unwrap()
    };
    let apogee = |document: &Value| {
        document["summary"]["apogee"]["height_above_ground_m"]
            .as_f64()
            .unwrap()
    };
    // Every `--weather` flight warns that its profile's time is unchecked (#1263), once, at the
    // profile's file; the rest are this test's.
    let warnings = |document: &Value| -> Vec<(String, String)> {
        let all = document["warnings"].as_array().unwrap();
        let unchecked = |w: &&Value| w["message"].as_str().unwrap().contains("issue #1263");
        assert_eq!(all.iter().filter(unchecked).count(), 1, "{all:?}");
        all.iter()
            .filter(|w| !unchecked(w))
            .map(|w| {
                (
                    w["at"].as_str().unwrap().to_owned(),
                    w["message"].as_str().unwrap().to_owned(),
                )
            })
            .collect()
    };
    // The whole profile reaches 24 km: no warning, from the flight or its scattered ones.
    let whole = sim(written);
    assert!(warnings(&whole).is_empty(), "{:?}", warnings(&whole));
    let apogee_m = apogee(&whole);
    // The profile cut at a top 4% of the apogee above the flight's, a level drawn between the
    // two that bracket it, each value straight between theirs.
    let top_msl_m = 1400.0 + 1.04 * apogee_m;
    let mut profile: Value =
        serde_json::from_str(&std::fs::read_to_string(written).unwrap()).unwrap();
    let levels = profile["levels"].as_array_mut().unwrap();
    let above = levels
        .iter()
        .position(|level| level["height_msl_m"].as_f64().unwrap() > top_msl_m)
        .unwrap();
    let (low, high) = (levels[above - 1].clone(), levels[above].clone());
    let height = |level: &Value| level["height_msl_m"].as_f64().unwrap();
    let fraction = (top_msl_m - height(&low)) / (height(&high) - height(&low));
    let mut top = low.clone();
    for (key, value) in top.as_object_mut().unwrap() {
        let (a, b) = (low[key.as_str()].as_f64(), high[key.as_str()].as_f64());
        if let (Some(a), Some(b)) = (a, b) {
            *value = serde_json::json!(a + fraction * (b - a));
        }
    }
    levels.truncate(above);
    levels.push(top);
    let cut = scratch.path().join("cut.json");
    std::fs::write(&cut, profile.to_string()).unwrap();
    let document = sim(cut.to_str().unwrap());
    // The flight stays under the top.
    assert!(
        1400.0 + apogee(&document) < top_msl_m,
        "{}",
        apogee(&document)
    );
    let [(at, message)] = &warnings(&document)[..] else {
        panic!("{:?}", warnings(&document))
    };
    assert_eq!(at, "cut.json");
    let (count, rest) = message.split_once(' ').unwrap();
    let count: usize = count.parse().unwrap();
    assert!((1..1000).contains(&count), "{message}");
    let said = format!(
        "of the 1000 scattered flights the apogee's ranges come from rose above the weather \
         profile's highest level at {top_msl_m:.0} m above sea level, the highest to "
    );
    assert!(rest.starts_with(&said), "{message}\n{said}");
    assert!(
        message.contains(
            "; the flight itself stayed below it. Above that level the top level's wind is held"
        ),
        "{message}"
    );
    // The ranges reach past the top: their upper ends are among those flights.
    let high_m = document["apogee_spread"]["ranges"][1]["high_m"]
        .as_f64()
        .unwrap();
    assert!(1400.0 + high_m > top_msl_m, "{high_m}");
    // The text gives it as a warning at the file.
    let mut text_args = vec!["sim", path.as_str(), "--weather", cut.to_str().unwrap()];
    text_args.extend(site);
    let text = String::from_utf8(hpr_whole(&text_args).stderr).unwrap();
    assert!(
        text.contains(&format!("cut.json, {count} of the 1000 scattered flights")),
        "{text}"
    );
}

/// Issues #1222 and #1236: a sustainer lit 0.5 s past the apogee climbs a second time, above it.
/// Where the `--weather` profile ends between the two heights, `hpr mc` says the nominal flight
/// rose past the profile's top. Read from the apogee alone it would say the flight stayed below,
/// so a drift worked out in a held wind would pass for one flown in the profile's. The heights are
/// `hpr sim`'s; the air is the recorded profile's with its wind taken out, so the stack falls back
/// upright and climbs again.
#[test]
fn mc_counts_a_second_climb_past_the_profiles_top() {
    let scratch = tempfile::tempdir().unwrap();
    let file = |name: &str| scratch.path().join(name).to_str().unwrap().to_owned();
    let written = file("profile.json");
    let recording = repo_file("crates/hpr-net/tests/fixtures/replay/open-meteo-historical.json");
    let fetched = hpr(&[
        "weather",
        "open-meteo",
        "--time",
        "2025-06-21T15:30Z",
        "--from",
        &recording,
        "--output",
        &written,
    ]);
    assert_eq!(fetched.status.code(), Some(0));
    let mut profile: Value =
        serde_json::from_str(&std::fs::read_to_string(&written).unwrap()).unwrap();
    for level in profile["levels"].as_array_mut().unwrap() {
        level["wind_speed_m_s"] = 0.0.into();
    }
    std::fs::write(&written, profile.to_string()).unwrap();
    let drawn: Value = serde_json::from_str(
        &std::fs::read_to_string(repo_file(
            "validation/designs/synthetic-two-stage-75mm-54mm.json",
        ))
        .unwrap(),
    )
    .unwrap();
    // The stack flown whole, its sustainer lit by `ignition`.
    let design = |name: &str, ignition: Value| {
        let mut design = drawn.clone();
        let motors = design["configurations"][0]["motors"].as_array_mut();
        let sustainer = motors
            .unwrap()
            .iter_mut()
            .find(|motor| motor["mount"] == "sustainer-motor-mount")
            .unwrap();
        sustainer["ignition"] = ignition;
        let path = file(name);
        std::fs::write(&path, design.to_string()).unwrap();
        path
    };
    let run = |command: &str, design: &str, profile: &str, more: &[&str]| -> Value {
        let mut args = vec![command, design, "--weather", profile];
        args.extend(["--latitude", "32.99", "--longitude", "-106.97"]);
        args.extend(["--elevation", "1400", "--json"]);
        args.extend(more);
        let output = hpr_whole(&args);
        assert_eq!(output.status.code(), Some(0), "{output:?}");
        serde_json::from_slice(&output.stdout).unwrap()
    };
    let unlit = run("sim", &design("unlit.json", "never".into()), &written, &[]);
    let lit_s = unlit["summary"]["apogee"]["time_s"].as_f64().unwrap() + 0.5;
    let late = design("late.json", serde_json::json!({"time": {"time_s": lit_s}}));
    let summary = run("sim", &late, &written, &[])["summary"].clone();
    let apogee_m = summary["apogee"]["height_above_ground_m"].as_f64().unwrap();
    let second_m = summary["max_height_after_late_ignition_m"]["value"]
        .as_f64()
        .unwrap();
    assert!(second_m > apogee_m + 200.0, "{second_m} over {apogee_m}");
    // The profile cut halfway between, on the line between the two levels that bracket it.
    let top_msl_m = 1400.0 + 0.5 * (apogee_m + second_m);
    let levels = profile["levels"].as_array_mut().unwrap();
    let height = |level: &Value| level["height_msl_m"].as_f64().unwrap();
    let above = levels
        .iter()
        .position(|level| height(level) > top_msl_m)
        .unwrap();
    let (low, high) = (levels[above - 1].clone(), levels[above].clone());
    let fraction = (top_msl_m - height(&low)) / (height(&high) - height(&low));
    let mut top = low.clone();
    for (key, value) in top.as_object_mut().unwrap() {
        if let (Some(a), Some(b)) = (low[key.as_str()].as_f64(), high[key.as_str()].as_f64()) {
            *value = serde_json::json!(a + fraction * (b - a));
        }
    }
    levels.truncate(above);
    levels.push(top);
    let cut = file("cut.json");
    std::fs::write(&cut, profile.to_string()).unwrap();
    let scattered = run("mc", &late, &cut, &["--runs", "2", "--seed", "1"]);
    let said: Vec<&str> = scattered["warnings"]
        .as_array()
        .unwrap()
        .iter()
        .map(|warning| warning["message"].as_str().unwrap())
        .filter(|message| message.starts_with("the highest of the run's flights rose to "))
        .collect();
    let [message] = said[..] else {
        panic!("{scattered}")
    };
    assert!(
        message.contains("; the nominal flight rose above it, and "),
        "{message}"
    );
}

/// An hpr design file flies with its own motor, from a site, a leaning rail and a wind given on
/// the command line, as the library flies it with the same.
#[test]
fn sim_flies_an_hpr_design_from_a_given_launch() {
    let path = repo_file("validation/designs/synthetic-54mm-three-fin.json");
    let document = json(
        &[
            "sim",
            &path,
            "--latitude",
            "32.99",
            "--longitude",
            "-106.97",
            "--elevation",
            "1400",
            "--rail-length",
            "1.5",
            "--inclination",
            "85",
            "--heading",
            "90",
            "--wind",
            "5",
            "--wind-from",
            "-90",
        ],
        0,
        "sim.schema.json",
    );
    let design: hpr::hpr_design::Rocket =
        serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    // A wind from -90°, which is 270°: a west wind.
    let environment = hpr::Environment::new(32.99, -106.97, 1400.0)
        .unwrap()
        .with_constant_wind(5.0, -90.0)
        .unwrap();
    let (flight, _) = library_flight(design.clone(), "i175", "", None, &environment, |b| {
        b.inclination_deg(85.0).heading_deg(90.0)
    });
    same_flight(&document, &flight);
    assert_eq!(document["design"]["format"], "hpr_json");
    assert_eq!(document["motors"][0]["source"]["kind"], "design");
    assert_eq!(document["motors"][0]["ignition"], "at launch");
    assert_eq!(document["motors"][0]["count"], 1);
    assert_eq!(document["launch"]["longitude_deg"], -106.97);
    assert_eq!(document["launch"]["wind_from_deg"], -90.0);
    // The rail leans east, downwind: the rocket climbs to apogee east of where the same rail
    // leaning west, into the wind, puts it. (Where it lands isn't asserted: with no recovery
    // device the descent isn't a prediction, #241.)
    let (upwind, _) = library_flight(design, "i175", "", None, &environment, |b| {
        b.inclination_deg(85.0).heading_deg(270.0)
    });
    let east_at_apogee = |flight: &hpr::Flight| {
        let mut events = flight.result().events.iter();
        let apogee = events
            .rfind(|e| e.kind == hpr::hpr_sim::EventKind::Apogee)
            .unwrap();
        apogee.sample.cg_enu_m.x
    };
    let (east, west) = (east_at_apogee(&flight), east_at_apogee(&upwind));
    assert!(east > west + 10.0, "{east} m, {west} m");
}

/// M1.14b15 (ADR-363, decision 1): `hpr sim`, `hpr mc` and `hpr compare` fly the tip-off phase
/// on a design with two rail guides unless `--no-tip-off` is given, and then they fly the
/// library's flight held straight to its last guide.
#[test]
fn no_tip_off_flies_held_straight_in_sim_mc_and_compare() {
    let path = repo_file("validation/designs/synthetic-54mm-three-fin.json");
    let launch = ["--rail-length", "1.5", "--inclination", "85"];
    fn with<'a>(command: &[&'a str], launch: [&'a str; 4], flag: bool) -> Vec<&'a str> {
        let mut args = command.to_vec();
        args.extend(launch);
        if flag {
            args.push("--no-tip-off");
        }
        args
    }
    let design: hpr::hpr_design::Rocket =
        serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    let environment = hpr::Environment::new(32.99, -106.97, 1400.0).unwrap();
    let library = |tip_off: Option<bool>| {
        library_flight(design.clone(), "i175", "", None, &environment, |b| {
            let b = b.inclination_deg(85.0);
            match tip_off {
                Some(tip_off) => b.tip_off(tip_off),
                None => b,
            }
        })
        .0
    };
    let site = [
        "--latitude",
        "32.99",
        "--longitude",
        "-106.97",
        "--elevation",
        "1400",
    ];
    let sim = |flag: bool| {
        let mut args = with(&["sim", &path], launch, flag);
        args.extend(site);
        json(&args, 0, "sim.schema.json")
    };
    // By default the command flies the library's default flight, which tips off.
    let (tipped, held) = (sim(false), sim(true));
    assert_eq!(tipped["launch"]["tip_off"], true);
    same_flight(&tipped, &library(None));
    // With the flag it flies the library's flight with the phase off, which is another flight.
    assert_eq!(held["launch"]["tip_off"], false);
    same_flight(&held, &library(Some(false)));
    let apogee = |document: &Value| {
        document["summary"]["apogee"]["height_above_ground_m"]
            .as_f64()
            .unwrap()
    };
    assert_ne!(apogee(&tipped), apogee(&held));
    // `hpr mc`: its nominal flight is `hpr sim`'s, each way.
    let mc = |flag: bool| {
        let mut args = with(&["mc", &path, "--runs", "2", "--seed", "1"], launch, flag);
        args.extend(site);
        json(&args, 0, "mc.schema.json")
    };
    for (flag, flown) in [(false, &tipped), (true, &held)] {
        let document = mc(flag);
        assert_eq!(document["launch"]["tip_off"], !flag);
        assert_eq!(
            document["nominal"]["apogee_m"].as_f64().unwrap(),
            apogee(flown),
            "--no-tip-off: {flag}"
        );
    }
    // `hpr compare`: the simulation a log is set against moves with the flag.
    let log = repo_file(SYNTHETIC_LOG);
    let simulated = |flag: bool| {
        let args = with(&["compare", &log, &path, "--json"], launch, flag);
        let output = hpr(&args);
        assert_eq!(output.status.code(), Some(0), "{output:?}");
        let document: Value = serde_json::from_slice(&output.stdout).unwrap();
        validate("compare.schema.json", &document);
        document["rows"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["what"] == "apogee_height")
            .unwrap()["simulated"]["value"]
            .as_f64()
            .unwrap()
    };
    let (tipped_m, held_m) = (simulated(false), simulated(true));
    assert_ne!(tipped_m, held_m);
    // Gravity turns the rocket nose-down about its last guide, so in still air the held flight
    // is the higher, in each command.
    assert!(held_m > tipped_m, "{held_m} m against {tipped_m} m");
    assert!(apogee(&held) > apogee(&tipped));
}

/// What `hpr sim` refuses, each with status 1 and an error document naming the reason.
#[test]
fn sim_refuses_what_it_cant_fly() {
    let folder = tempfile::tempdir().unwrap();
    let probe = repo_file(PROBE);
    let refused = |args: &[&str], reason: &str| {
        let document = json_error(args, 1, "input");
        let message = said(&document);
        assert!(message.contains(reason), "{args:?}: {message}");
        assert_eq!(document["error"]["command"], "sim");
        let output = hpr(args);
        assert_eq!(output.status.code(), Some(1));
        assert!(output.stdout.is_empty());
        assert!(text(&output.stderr).contains(reason));
    };
    // The file's own motor has no curve in the bundled catalog or the cache.
    let uncataloged = probe_with(
        folder.path(),
        "uncataloged.ork",
        PROBE_MOTOR,
        UNCATALOGED_MOTOR,
    );
    refused(&["sim", &uncataloged], "No thrust curve for Z9-INVENTED");
    refused(&["sim", &uncataloged], "give a motor with --motor");
    // #879: a stored simulation that flies on OpenRocket's drag table speaks for the whole
    // rocket, so neither the file's motor nor one given with `--motor` flies it, even where the
    // configuration was left out first for its motor's missing curve.
    let simulation = r#"</rocket><simulations><simulation status="outdated">
          <name>Simulation 1</name><simulator>RK4Simulator</simulator>
          <calculator>BarrowmanCalculator</calculator>
          <conditions><configid>00000000-0000-4000-8000-000000000097</configid>
            <launchrodlength>1.0</launchrodlength>
            <draglookup file="drag.csv"><row>Mach,CD</row><row>0.0,0.40</row></draglookup>
          </conditions></simulation></simulations>"#;
    let tables = probe_with(folder.path(), "tables.ork", "</rocket>", simulation);
    let uncataloged_tables = folder.path().join("uncataloged-tables.ork");
    std::fs::write(
        &uncataloged_tables,
        std::fs::read_to_string(&uncataloged)
            .unwrap()
            .replacen("</rocket>", simulation, 1),
    )
    .unwrap();
    let uncataloged_tables = uncataloged_tables.to_string_lossy().into_owned();
    let on_tables = "stored simulation `Simulation 1` flies on OpenRocket's drag table \
                     (`drag.csv`) in place of the aerodynamics of the rocket's parts";
    refused(&["sim", &tables], on_tables);
    refused(
        &["sim", &tables],
        "Nor can it fly with --motor, for that reason",
    );
    refused(&["sim", &tables, "--motor", "H54"], on_tables);
    refused(&["sim", &uncataloged_tables, "--motor", "H54"], on_tables);
    refused(
        &["sim", &probe, "--config", "nope"],
        "no motor configuration `nope`",
    );
    refused(
        &["sim", &probe, "--motor", "H54", "--mount", "nope"],
        "no motor mount `nope`",
    );
    refused(
        &["sim", &probe, "--motor", "Z9999"],
        "Z9999 is not in HPR Sim's cache of ThrustCurve.org, and the run is offline (HPR_OFFLINE is \
         set)\nhelp: with a network connection, `hpr motors fetch Z9999` fetches it into the cache",
    );
    refused(
        &["sim", &probe, "--motor", "I175"],
        "matches several motors",
    );
    let text_export = folder.path().join("f.txt");
    refused(
        &[
            "sim",
            &probe,
            "--motor",
            "H54",
            "--export",
            &text_export.to_string_lossy(),
        ],
        "--export writes",
    );
    assert!(!text_export.exists());
    refused(&["sim", "missing.ork"], "missing.ork");
    refused(
        &["sim", "design.rkt"],
        "reads an OpenRocket .ork file, an HPR design (.hpr or .hprz), or a rocket's JSON (.json)",
    );
    let not_json = folder.path().join("design.json");
    std::fs::write(&not_json, "{}").unwrap();
    refused(&["sim", &not_json.to_string_lossy()], "not a rocket's JSON");
    refused(
        &[
            "sim",
            &repo_file("validation/fixtures/ork/loft-demo/demo-multi-config.ork"),
            "--motor",
            "H54",
        ],
        "--accept-design-errors",
    );

    // The two-stage design with its sustainer lit by the separation, which never comes.
    let path = repo_file("validation/designs/synthetic-two-stage-75mm-54mm.json");
    let mut design: hpr::hpr_design::Rocket =
        serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    for motor in &mut design.configurations[0].motors {
        if motor.mount == "sustainer-motor-mount" {
            motor.ignition = hpr::hpr_design::Ignition::Separation { delay_s: 1.0 };
        }
    }
    let separated = folder.path().join("separated.json");
    std::fs::write(&separated, serde_json::to_string(&design).unwrap()).unwrap();
    refused(
        &["sim", &separated.to_string_lossy()],
        "at its stage's separation",
    );

    // The staging example's rocket: its booster drops away under power at a time its own
    // motors set, so another motor can't take their place.
    let staged = folder.path().join("two-stage.ork");
    std::fs::write(&staged, two_stage_ork()).unwrap();
    let staged = staged.to_string_lossy().into_owned();
    refused(
        &["sim", &staged, "--motor", "F15"],
        "stage 1 drops away at 3.450 s, a time set by the file's motors",
    );
    // A payload's split, with nothing left to burn, is refused the same way, not as one under
    // power.
    let payload = folder.path().join("payload.ork");
    std::fs::write(&payload, payload_ork(2.0, "lowerstageseparation")).unwrap();
    let payload = payload.to_string_lossy().into_owned();
    let document = json_error(&["sim", &payload, "--motor", "F15"], 1, "input");
    let message = document["error"]["message"].as_str().unwrap();
    assert!(
        message.contains("a time set by the file's motors"),
        "{message}"
    );
    assert!(!message.contains("under power"), "{message}");

    // The probe, its motor one with no curve, with a parallel stage hpr doesn't read, one with no
    // body component in it: its airframe isn't the file's, so no motor flies it, though its
    // configuration's first reason is the missing curve.
    let xml = std::fs::read_to_string(&uncataloged).unwrap();
    let at = xml.find("<bodytube>").unwrap();
    let inside = xml[at..].find("<subcomponents>").unwrap() + at + "<subcomponents>".len();
    let boosters = format!(
        "{}<parallelstage><name>Boosters</name><id>boosters</id>\
         <instancecount>2</instancecount></parallelstage>{}",
        &xml[..inside],
        &xml[inside..]
    );
    let reduced = folder.path().join("reduced.ork");
    std::fs::write(&reduced, boosters).unwrap();
    let reduced = reduced.to_string_lossy().into_owned();
    refused(&["sim", &reduced], "No thrust curve for Z9-INVENTED");
    refused(
        &["sim", &reduced, "--motor", "H54"],
        "not read exactly as written",
    );
    // The same from its .hpr and .hprz: the document keeps why, though the .ork written from it
    // need not say.
    for extension in ["hpr", "hprz"] {
        let converted = folder.path().join(format!("reduced.{extension}"));
        let converted = converted.to_string_lossy().into_owned();
        assert_eq!(
            hpr(&["convert", &reduced, &converted]).status.code(),
            Some(0)
        );
        refused(&["sim", &converted], "No thrust curve for Z9-INVENTED");
        refused(
            &["sim", &converted, "--motor", "H54"],
            "the airframe was not read exactly as written: a parallel stage with no nose cone, \
             body tube or transition in it",
        );
    }
    // As a 0.1 document, which didn't record why, nothing shows whether the airframe was read as
    // written, so no other motor flies it either.
    let converted = folder.path().join("reduced.hpr");
    let mut document: Value =
        serde_json::from_str(&std::fs::read_to_string(&converted).unwrap()).unwrap();
    let object = document.as_object_mut().unwrap();
    object.insert("version".to_owned(), Value::from("0.1"));
    let files = object.remove("source_files").unwrap();
    object.insert("attachments".to_owned(), files);
    let source = document["provenance"]["source"].as_object_mut().unwrap();
    source.remove("airframe_not_as_written").unwrap();
    let old = folder.path().join("reduced-0.1.hpr");
    std::fs::write(&old, document.to_string()).unwrap();
    refused(
        &["sim", &old.to_string_lossy(), "--motor", "H54"],
        "whether the airframe was read exactly as written is unknown: the document is from \
         version 0.1",
    );
    // A document whose provenance says nothing flies another motor, with a note on the parts it
    // keeps aside.
    document["version"] = Value::from("0.2");
    let object = document.as_object_mut().unwrap();
    let files = object.remove("attachments").unwrap();
    object.insert("source_files".to_owned(), files);
    let edited = folder.path().join("edited.hpr");
    std::fs::write(&edited, document.to_string()).unwrap();
    let flown = json(
        &["sim", &edited.to_string_lossy(), "--motor", "H54"],
        0,
        "sim.schema.json",
    );
    assert!(
        flown["notes"].as_array().unwrap().iter().any(|note| note
            == "the file has parts HPR Sim keeps aside instead of flying, such as a parallel stage: \
                the rocket flown is the rest of it"),
        "{flown:#}"
    );
}

/// `--delay` gives `--motor`'s motor its ejection delay: the charge fires that long after its burn
/// ends, so a parachute set to the charge opens; `P` plugs the motor, and without `--delay`
/// it fires no charge. The label names the delay; a delay without `--motor`, below zero or not a
/// number is refused.
#[test]
fn sim_delay_sets_the_motors_charge() {
    let path = repo_file("validation/fixtures/ork/guides/level-1.ork");
    let flown = |delay: &[&str]| {
        let mut args = vec!["sim", path.as_str(), "--motor", "H125-CT"];
        args.extend(delay);
        json(&args, 0, "sim.schema.json")
    };
    let burnout = |document: &Value| {
        document["events"]
            .as_array()
            .unwrap()
            .iter()
            .find(|event| event["kind"] == "burnout")
            .unwrap()["time_s"]
            .as_f64()
            .unwrap()
    };
    let opened = |document: &Value| document["recovery"][0]["opened_s"].as_f64();

    let ten = flown(&["--delay", "10"]);
    assert_eq!(
        ten["design"]["configuration_label"],
        "[H170M-10] with --motor H125-CT --delay 10"
    );
    assert_eq!(ten["motors"][0]["delay"]["kind"], "seconds");
    assert_eq!(ten["motors"][0]["delay"]["value"], 10.0);
    let after_burn = opened(&ten).unwrap() - (burnout(&ten) - tail_s("H125-CT"));
    assert!((after_burn - 10.0).abs() < 1e-6, "{after_burn} s");
    // A shorter delay opens it earlier, by the difference.
    let six = flown(&["--delay", "6"]);
    let earlier = opened(&ten).unwrap() - opened(&six).unwrap();
    assert!((earlier - 4.0).abs() < 1e-6, "{earlier} s");

    for (delay, label) in [(&["--delay", "p"][..], "P"), (&[][..], "")] {
        let unopened = flown(delay);
        assert_eq!(opened(&unopened), None, "{delay:?}");
        if label.is_empty() {
            assert!(unopened["motors"][0]["delay"].is_null(), "{delay:?}");
        } else {
            assert_eq!(unopened["motors"][0]["delay"]["kind"], "plugged");
        }
        assert_eq!(
            unopened["design"]["configuration_label"],
            if label.is_empty() {
                "[H170M-10] with --motor H125-CT".to_owned()
            } else {
                format!("[H170M-10] with --motor H125-CT --delay {label}")
            }
        );
    }

    for refused in [
        &["sim", path.as_str(), "--delay", "10"][..],
        &["sim", path.as_str(), "--motor", "H125-CT", "--delay", "nan"],
        &["sim", path.as_str(), "--motor", "H125-CT", "--delay", "-3"],
        &["sim", path.as_str(), "--motor", "H125-CT", "--delay", "ten"],
    ] {
        assert_eq!(hpr(refused).status.code(), Some(2), "{refused:?}");
    }
}

/// A design flown past its failed checks says so in its notes.
#[test]
fn sim_notes_accepted_design_errors() {
    let path = repo_file("validation/fixtures/ork/loft-demo/demo-multi-config.ork");
    let document = json(
        &["sim", &path, "--motor", "H54", "--accept-design-errors"],
        0,
        "sim.schema.json",
    );
    let notes: Vec<&str> = document["notes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|note| note.as_str().unwrap())
        .collect();
    assert!(
        notes.iter().any(|note| note.contains(
            "the motor in `Motor mount tube` is 29.0 mm wide, wider than the mount's 28.0 mm \
                 bore by more than a real case's slack (configuration [H128W-6] with --motor \
                 H54)"
        )),
        "{notes:?}"
    );
    assert!(
        notes
            .iter()
            .any(|note| note
                .starts_with("the file's 1 recovery device flies as OpenRocket flies it")),
        "{notes:?}"
    );
}

/// The table from a digest to the bundled file holding OpenRocket's curve.
const OPENROCKET_CURVES: &str = "crates/hpr-motor/data/openrocket-curves.json";

/// The probe's own motor, as written: an AeroTech H128W with OpenRocket's digest of its curve.
const PROBE_MOTOR: &str = "<manufacturer>AeroTech</manufacturer><designation>H128W</designation>\
                           <digest>501239de7374691072270406476cb243</digest>\
                           <diameter>0.029</diameter><length>0.194</length>";

/// An invented motor no catalog or cache holds, for the probe's motor: a configuration of it has
/// no curve, offline.
const UNCATALOGED_MOTOR: &str = "<manufacturer>Invented</manufacturer>\
                                  <designation>Z9-INVENTED</designation>\
                                  <diameter>0.029</diameter><length>0.194</length>";

/// The probe with `from` replaced by `to`, written to `folder` as `name`; its path.
fn probe_with(folder: &Path, name: &str, from: &str, to: &str) -> String {
    let xml = std::fs::read_to_string(repo_file(PROBE)).unwrap();
    assert_eq!(xml.matches(from).count(), 1, "{from}");
    let path = folder.join(name);
    std::fs::write(&path, xml.replacen(from, to, 1)).unwrap();
    path.to_string_lossy().into_owned()
}

/// ADR-464: a motor named with its delay is refused with the motors it means and the delay given
/// apart, not flown as the motor whose thrust the delay's digits spell (`H14-8` as the H148R), nor
/// looked for on ThrustCurve.org, whose search drops the delay. The command the help gives flies,
/// with that delay.
#[test]
fn a_motor_named_with_its_delay_is_refused_with_the_delay_apart() {
    let probe = repo_file(PROBE);
    let several = "give --motor one of those names, each of which names one motor alone";
    // The catalog lists the H14ST and both G12s as plugged.
    let unlisted = |seconds: u8, them: &str| {
        format!(
            "help: the catalog lists no {seconds} s delay for {them}: check the motor you have, as \
             `hpr sim` fires a charge after any delay you give"
        )
    };
    for (name, message, help) in [
        // The guide's own example.
        (
            "H128W-14",
            "no motor in the bundled catalog matches `H128W-14`; without its delay, `14`, it \
             matches H128W",
            "give the delay apart, `--motor H128W --delay 14`".to_owned(),
        ),
        (
            "H14-8",
            "no motor in the bundled catalog matches `H14-8`; without its delay, `8`, it matches \
             H14ST",
            format!(
                "give the delay apart, `--motor H14ST --delay 8`\n{}",
                unlisted(8, "it")
            ),
        ),
        (
            "AeroTech G12-5",
            "no motor in the bundled catalog matches `AeroTech G12-5`; without its delay, `5`, it \
             matches G12-RCT, G12ST",
            format!(
                "{several}, and the delay apart, such as `--motor G12-RCT --delay 5`\n{}",
                unlisted(5, "any of them")
            ),
        ),
        (
            "Estes B4-4",
            "no motor in the bundled catalog matches `Estes B4-4`; without its delay, `4`, it \
             matches Estes B4",
            "give the delay apart, `--motor \"Estes B4\" --delay 4`".to_owned(),
        ),
        (
            "K600F-L",
            "no motor in the bundled catalog matches `K600F-L`; without its delay, `L`, it matches \
             K600F",
            "give `--motor K600F`, and its delay in seconds with --delay".to_owned(),
        ),
        // Three makers' motors have the common name, and `L` says no seconds.
        (
            "K600-L",
            "no motor in the bundled catalog matches `K600-L`; without its delay, `L`, it matches \
             K600F, 2130K600-17A, WT-75-2500",
            format!("{several}, such as `--motor K600F`, and its delay in seconds with --delay"),
        ),
        // A number after the class letter is the motor's own: no delay is offered.
        (
            "D-12",
            "`D-12` matches several motors: Estes D12, TSP D12, Jambol D12, Ultra D12",
            format!("{several}, such as `--motor \"Estes D12\"`"),
        ),
        // Quest's designation, and two other makers' A8 with a 3 s delay.
        (
            "A8-3",
            "`A8-3` matches several motors: Quest A8-3, SCR-A8, Estes A8",
            format!("{several}, and the delay apart, such as `--motor \"Quest A8-3\" --delay 3`"),
        ),
    ] {
        let refused = said(&json_error(&["sim", &probe, "--motor", name], 1, "input"));
        assert_eq!(refused, format!("{message}\nhelp: {help}"), "{name}");
    }
    let refused = said(&json_error(
        &["sim", &probe, "--motor", "168H54-10"],
        1,
        "input",
    ));
    assert!(
        refused.contains("is not in HPR Sim's cache"),
        "168H54 is no motor, so the name is looked for as any other: {refused}"
    );
    let refused = said(&json_error(
        &["sim", &probe, "--motor", "H54-10"],
        1,
        "input",
    ));
    assert!(
        refused.ends_with("help: give the delay apart, `--motor 168H54-10A --delay 10`"),
        "{refused}"
    );
    let flown = json(
        &[
            "sim",
            &probe,
            "--no-spread",
            "--motor",
            "168H54-10A",
            "--delay",
            "10",
        ],
        0,
        "sim.schema.json",
    );
    let motor = &flown["motors"][0];
    assert_eq!(motor["designation"], "168H54-10A", "{motor:#}");
    assert_eq!(motor["delay"]["value"], 10.0, "{motor:#}");
    // `hpr motors show` and `hpr convert` name them too, and offer no fetch of the name.
    let refused = said(&json_error(&["motors", "show", "H14-8"], 1, "input"));
    assert_eq!(
        refused,
        "no motor in the bundled catalog is called H14-8\n\
         help: `hpr motors list` lists the catalog's motors, and a .eng or .rse file can be shown \
         by its path\n\
         help: without its delay, `8`, the name matches H14ST"
    );
    let refused = said(&json_error(
        &["convert", "AeroTech G12-5", "out.rse"],
        1,
        "input",
    ));
    assert_eq!(
        refused,
        "AeroTech G12-5 is neither a .eng or .rse file nor a motor in the bundled catalog\n\
         help: without its delay, `5`, the name matches G12-RCT and G12ST"
    );
}

/// `hpr motors fetch H14-8` gets the H14ST, as ThrustCurve.org's search drops the delay; the help
/// names what flies it, not the name `hpr sim --motor` refuses (ADR-464). The answers are invented:
/// the stand-in motor's, under the H14ST's names.
#[test]
fn fetching_a_name_with_its_delay_says_what_flies_it() {
    use hpr::hpr_net::on_demand::{self, Wanted};
    use hpr::hpr_net::{Cache, Client, Mode, Replay};
    let fixtures = root().join("crates/hpr-net/tests/fixtures/replay");
    let replay = tempfile::tempdir().unwrap();
    let answer = std::fs::read_to_string(fixtures.join("thrustcurve-standin-search-Z20.json"))
        .unwrap()
        .replace("Z20-INVENTED", "H14ST")
        .replace("\"Z20\"", "\"H14\"");
    std::fs::write(replay.path().join("h14.json"), answer).unwrap();
    for name in [
        "thrustcurve-standin-search-none.json",
        "thrustcurve-standin-download-Z20.json",
    ] {
        std::fs::copy(fixtures.join(name), replay.path().join(name)).unwrap();
    }
    let api = "https://www.thrustcurve.org/api/v1";
    let index = serde_json::json!({
        format!("{api}/search.json?designation=H14-8"): "thrustcurve-standin-search-none.json",
        format!("{api}/search.json?commonName=H14-8"): "h14.json",
        format!("{api}/search.json?designation=H14ST"): "h14.json",
        format!(
            "{api}/download.json?motorId=e000000000000000000000f4&format=RASP&data=file"
        ): "thrustcurve-standin-download-Z20.json",
    });
    std::fs::write(replay.path().join("index.json"), index.to_string()).unwrap();
    let cache = tempfile::tempdir().unwrap();
    let online = Client::new(
        Replay::open(replay.path()).unwrap(),
        Cache::new(cache.path()),
        Mode::Online,
    );
    let now_s = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    for name in ["H14-8", "H14ST"] {
        on_demand::find(&online, &Wanted::named(name), now_s).unwrap();
    }
    let fetched = streams_cached(&["motors", "fetch", "H14-8"], cache.path());
    assert!(
        fetched.err.contains(
            "help: the bundled catalog has H14ST too, and `hpr sim --motor` flies the catalog's \
             curve"
        ),
        "{}",
        fetched.err
    );
}

/// Issue #1261: `--motor` is measured against its mount. A common name another catalog motor
/// shares, which fits the mount better, is refused as ambiguous (ADR-302 §1): `J360` in a 54 mm
/// mount names both Cesaroni's 38 mm `J360` and its 54 mm `1016J360-15A`. A motor much narrower
/// than its mount gets a note that no adapter is flown. A case that runs past the mount's forward
/// end, or into an engine block, gets the margin with the case where it would stop.
#[test]
fn sim_measures_a_motor_against_its_mount() {
    let folder = tempfile::tempdir().unwrap();
    // The probe's 29 mm mount, widened to a 54 mm bore (0.0275 m outer radius, 0.5 mm wall).
    let wide = probe_with(
        folder.path(),
        "wide.ork",
        "<outerradius>0.015</outerradius>",
        "<outerradius>0.0275</outerradius>",
    );
    for name in ["J360", "Cesaroni J360"] {
        let said = said(&json_error(&["sim", &wide, "--motor", name], 1, "input"));
        assert!(
            said.contains(&format!(
                "in a mount of 54.0 mm bore, `{name}` matches several motors: J360 (38 mm), \
                 1016J360-15A (54 mm)"
            )),
            "{said}"
        );
        // The motor's name isn't put before the message with a colon, a second one in its
        // sentence (ADR-390 §3).
        assert!(!said.contains(&format!("{name}: in a mount")), "{said}");
        // The help offers only the name that flies there and isn't refused in turn.
        assert!(
            said.contains(
                "help: give `--motor 1016J360-15A` for the closest fit; a narrower one of them, \
                 flown in an adapter, can be given only by its .eng or .rse file"
            ),
            "{said}"
        );
    }
    // A mount drawn at 53.5 mm, which the design checks don't let a 54 mm case into: `J360` has
    // no rival there, and flies the 38 mm motor, with the adapter note.
    let tight = probe_with(
        folder.path(),
        "tight.ork",
        "<outerradius>0.015</outerradius>",
        "<outerradius>0.02725</outerradius>",
    );
    let document = json(&["sim", &tight, "--motor", "J360"], 0, "sim.schema.json");
    assert_eq!(document["motors"][0]["designation"], "J360", "{document:#}");
    // The 54 mm motor's own designation names it alone, and fills the bore: no note.
    let messages = |args: &[&str], key: &str| -> Vec<String> {
        let document = json(args, 0, "sim.schema.json");
        document[key]
            .as_array()
            .unwrap()
            .iter()
            .map(|item| {
                item.as_str()
                    .or(item["message"].as_str())
                    .unwrap()
                    .to_owned()
            })
            .collect()
    };
    let notes = messages(&["sim", &wide, "--motor", "1016J360-15A"], "notes");
    assert!(!notes.iter().any(|n| n.contains("adapter")), "{notes:?}");
    // In the probe's own 29 mm mount the 38 mm J360 can't fit, so `J360` names it alone: the
    // design checks refuse it as wider than the mount, not as ambiguous.
    let probe = repo_file(PROBE);
    let said = said(&json_error(&["sim", &probe, "--motor", "J360"], 1, "input"));
    assert!(!said.contains("matches several motors"), "{said}");
    assert!(said.contains("wider than the mount's"), "{said}");

    // A 38 mm motor in the 54 mm bore flies centered, with no adapter, and says so.
    let notes = messages(&["sim", &wide, "--motor", "J350W"], "notes");
    assert!(
        notes.iter().any(|n| n.contains(
            "the J350W is 38.0 mm across, 16.0 mm narrower than the 54.0 mm bore of `Motor \
             mount`, and flies centered there with no adapter. An adapter's mass isn't included"
        )),
        "{notes:?}"
    );

    // The probe's H128W, 194 mm long, in a mount cut to 100 mm: it reaches 94 mm past the
    // mount's forward end, and stopped there it sits 94 mm further aft, with less margin.
    let short = probe_with(
        folder.path(),
        "short.ork",
        "<length>0.2</length><outerradius>0.015</outerradius>",
        "<length>0.1</length><outerradius>0.015</outerradius>",
    );
    let margins = |warning: &str, excess: &str| -> (f64, f64) {
        let (_, tail) = warning
            .split_once(". At ignition the static margin is ")
            .unwrap_or_else(|| panic!("{warning}"));
        let (drawn, tail) = tail.split_once(" calibers as drawn, and ").unwrap();
        let (stopped, tail) = tail.split_once(" with the case ").unwrap();
        assert_eq!(tail, format!("{excess} mm further aft"), "{warning}");
        (drawn.parse().unwrap(), stopped.parse().unwrap())
    };
    let warnings = messages(&["sim", &short], "warnings");
    let past: Vec<&String> = warnings
        .iter()
        .filter(|w| w.contains("past the mount's forward end"))
        .collect();
    let [past] = past[..] else {
        panic!("{warnings:?}")
    };
    assert!(
        past.contains(
            "reaches 94.0 mm past the mount's forward end (configuration [H128W-0]). The mass, CG \
             and margin are for the motor as drawn"
        ),
        "{past}"
    );
    let (drawn, stopped) = margins(past, "94.0");
    assert!(stopped < drawn - 0.1, "{past}");
    // Each figure is the library's static margin at ignition: as drawn, and with the file's own
    // overhang set to the 94 mm the case moves aft.
    let library_margin = |path: &str| {
        let file = hpr::hpr_io::ork::read(&std::fs::read(path).unwrap())
            .unwrap()
            .value;
        let design = hpr::hpr_io::ork::design(&file).value;
        let id = design.motors.default_configuration().unwrap().id.clone();
        hpr::Rocket::from_design(design.rocket, &id)
            .unwrap()
            .margin(0.0, hpr::hpr_sim::metrics::STATIC_MARGIN_MACH)
            .unwrap()
            .margin_cal
            .unwrap()
    };
    let moved = std::fs::read_to_string(&short).unwrap().replacen(
        "<overhang>0.0</overhang>",
        "<overhang>0.094</overhang>",
        1,
    );
    let moved_path = folder.path().join("short-moved.ork");
    std::fs::write(&moved_path, moved).unwrap();
    let moved_path = moved_path.to_string_lossy().into_owned();
    // Each is rounded down, so neither prints above the model's (#1223).
    assert_eq!(drawn, hundredths_down(library_margin(&short)), "{past}");
    assert_eq!(
        stopped,
        hundredths_down(library_margin(&moved_path)),
        "{past}"
    );

    // An engine block 10 mm long at the top of the probe's own mount, of 21 mm bore: the
    // H128W, 6 mm short of the mount's top, runs 4 mm into it.
    let block = probe_with(
        folder.path(),
        "block.ork",
        "</motormount></innertube>",
        "</motormount><subcomponents><engineblock><name>Block</name>\
         <id>00000000-0000-4000-8000-000000000006</id>\
         <axialoffset method=\"top\">0.0</axialoffset><position type=\"top\">0.0</position>\
         <length>0.01</length><outerradius>auto</outerradius><thickness>0.004</thickness>\
         <material type=\"bulk\" density=\"1000.0\">Probe</material></engineblock>\
         </subcomponents></innertube>",
    );
    let warnings = messages(&["sim", &block], "warnings");
    let into: Vec<&String> = warnings.iter().filter(|w| w.contains("`Block`")).collect();
    let [into] = into[..] else {
        panic!("{warnings:?}")
    };
    assert!(
        into.contains(
            "the motor in `Motor mount` reaches 4.0 mm forward of the aft face of `Block`, whose \
             21.0 mm bore can't pass the 29.0 mm case"
        ),
        "{into}"
    );
    let (drawn, stopped) = margins(into, "4.0");
    assert!(stopped < drawn, "{into}");
    // Without the block, the same motor gets neither warning.
    let warnings = messages(&["sim", &probe], "warnings");
    assert!(
        !warnings.iter().any(|w| w.contains("as drawn")),
        "{warnings:?}"
    );
}

/// A `.ork` flies its own configuration as the library flies it, when its motor is one the
/// catalog holds: the probe with the H54 written in place of its H128W.
#[test]
fn sim_flies_a_orks_own_motor_as_the_library_does() {
    let folder = tempfile::tempdir().unwrap();
    let path = probe_with(
        folder.path(),
        "own.ork",
        PROBE_MOTOR,
        "<manufacturer>Cesaroni Technology</manufacturer><designation>168H54-10A</designation>\
         <diameter>0.029</diameter><length>0.187</length>",
    );
    let document = json(&["sim", &path], 0, "sim.schema.json");
    let file = hpr::hpr_io::ork::read(&std::fs::read(&path).unwrap())
        .unwrap()
        .value;
    let design = hpr::hpr_io::ork::design(&file).value;
    let id = design.motors.default_configuration().unwrap().id.clone();
    let environment = hpr::Environment::new(0.0, 0.0, 0.0).unwrap();
    let (flight, _) = library_flight(design.rocket, &id, "", None, &environment, |b| b);
    same_flight(&document, &flight);
    // The file holds no curve: the reader found it in the bundled catalog, which the source
    // dates (ADR-214) and names by ThrustCurve.org's motor and file ids.
    let (motor_id, simfile_id) = design
        .motors
        .configurations
        .iter()
        .flat_map(|c| &c.motors)
        .find_map(|motor| match &motor.curve {
            hpr::hpr_io::ork::Curve::Catalog {
                motor_id,
                simfile_id,
                ..
            } => Some((motor_id.clone(), simfile_id.clone())),
            _ => None,
        })
        .unwrap();
    assert_eq!(
        document["motors"][0]["source"],
        json!({
            "kind": "catalog",
            "as_of": Catalog::bundled().unwrap().snapshot.captured,
            "motor_id": motor_id,
            "simfile_id": simfile_id,
        })
    );
    assert_eq!(document["motors"][0]["designation"], "168H54-10A");
    assert_eq!(document["design"]["configurations"][0]["flies"], true);
}

/// Issue #1412: a `.ork` motor whose digest no bundled file is matched to flies the catalog's
/// default file and says so, as a `warning:` line and in JSON; one whose digest names a bundled
/// file flies that file without the warning, as one with no digest flies the default, and a motor
/// `--motor` replaces isn't warned of.
#[test]
fn a_ork_motor_whose_digest_matches_no_bundled_file_says_so() {
    let folder = tempfile::tempdir().unwrap();
    let catalog = Catalog::bundled().unwrap();
    let h54 = catalog.find("168H54-10A").next().unwrap();
    let default = &h54.default_curve().unwrap().simfile_id;
    let table: Value =
        serde_json::from_slice(&std::fs::read(repo_file(OPENROCKET_CURVES)).unwrap()).unwrap();
    let matched = table["files"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["motor"] == "Cesaroni Technology 168H54-10A")
        .unwrap();
    let ork = |name: &str, digest: &str| {
        probe_with(
            folder.path(),
            name,
            PROBE_MOTOR,
            &format!(
                "<manufacturer>Cesaroni Technology</manufacturer>\
                 <designation>168H54-10A</designation>{digest}<diameter>0.029</diameter>\
                 <length>0.187</length>"
            ),
        )
    };
    let tag = |digest: &str| format!("<digest>{digest}</digest>");
    let unknown = ork("unknown.ork", &tag("0123456789abcdef0123456789abcdef"));
    let said = format!(
        "no bundled curve file of Cesaroni 168H54-10A is matched to the curve the design's digest \
         names, so it flies file {default}, the catalog's own choice: its thrust and masses may not \
         be the ones OpenRocket flies"
    );
    let warned = |args: &[&str]| -> Vec<String> {
        json(args, 0, "sim.schema.json")["warnings"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|warning| warning["message"].as_str())
            .filter(|said| said.contains("is matched to the curve"))
            .map(str::to_owned)
            .collect()
    };
    assert_eq!(warned(&["sim", &unknown]), std::slice::from_ref(&said));
    assert!(streams(&["sim", &unknown]).err.contains(&said));
    let named = ork("named.ork", &tag(matched["digest"].as_str().unwrap()));
    let flown = json(&["sim", &named], 0, "sim.schema.json");
    assert_eq!(
        flown["motors"][0]["source"]["simfile_id"],
        matched["simfile_id"]
    );
    assert_eq!(warned(&["sim", &named]), Vec::<String>::new());
    assert_eq!(warned(&["sim", &ork("none.ork", "")]), Vec::<String>::new());
    assert_eq!(
        warned(&["sim", &unknown, "--motor", "168H54-10A"]),
        Vec::<String>::new()
    );
}

/// The replay of ThrustCurve.org's answers: recorded searches and downloads, and the invented test
/// shapes of `thrustcurve-standin-*`.
fn thrustcurve_replay() -> hpr::hpr_net::Replay {
    hpr::hpr_net::Replay::open(root().join("crates/hpr-net/tests/fixtures/replay")).unwrap()
}

/// A cache holding what ThrustCurve.org answers for `wanted`, as a fetch with a network
/// connection leaves it.
fn cache_with(wanted: &hpr::hpr_net::on_demand::Wanted) -> tempfile::TempDir {
    use hpr::hpr_net::{Cache, Client, Mode};
    let cache = tempfile::tempdir().unwrap();
    let online = Client::new(thrustcurve_replay(), Cache::new(cache.path()), Mode::Online);
    // Now, so the copy is fresh, as a fetch just made leaves it.
    let now_s = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    hpr::hpr_net::on_demand::find(&online, wanted, now_s).unwrap();
    cache
}

/// The invented Z20-INVENTED's one RASP file, as the replayed ThrustCurve.org serves it: the
/// motor a fetch flies. No motor of the bundled catalog has its name, so `hpr sim` fetches it.
fn z20() -> hpr::Motor {
    let answer: Value = serde_json::from_slice(
        &std::fs::read(
            root()
                .join("crates/hpr-net/tests/fixtures/replay/thrustcurve-standin-download-Z20.json"),
        )
        .unwrap(),
    )
    .unwrap();
    let file = hpr::hpr_net::thrustcurve::parse_download(answer.to_string().as_bytes()).unwrap();
    assert_eq!(
        hpr::hpr_motor::Catalog::bundled()
            .unwrap()
            .find("Z20-INVENTED")
            .count(),
        0
    );
    hpr::Motor::from_eng(&file.results[0].text().unwrap()).unwrap()
}

/// `--motor` with a name the bundled catalog lacks flies ThrustCurve.org's curve for it, from the
/// cache with no network, as the library flies that file; with an empty cache it is refused with
/// the command that fetches it.
#[test]
fn sim_flies_a_fetched_motor_the_catalog_lacks() {
    let cache = cache_with(&hpr::hpr_net::on_demand::Wanted::named("Z20-INVENTED"));
    let (rocket, id, mount) = probe_design();
    let probe = repo_file(PROBE);
    let document = json_cached(
        &["sim", &probe, "--motor", "Z20-INVENTED"],
        0,
        "sim.schema.json",
        cache.path(),
    );
    let motor = z20();
    let environment = hpr::Environment::new(0.0, 0.0, 0.0).unwrap();
    let (flight, _) = library_flight(rocket, &id, &mount, Some(&motor), &environment, |b| b);
    same_flight(&document, &flight);
    let source = &document["motors"][0]["source"];
    assert_eq!(source["kind"], "thrust_curve");
    assert_eq!(source["designation"], "Z20-INVENTED");
    assert_eq!(source["motor_id"], "e000000000000000000000f4");
    assert_eq!(source["format"], "eng");
    assert_eq!(
        (&source["measured_by"], &source["license"]),
        (&json!("user"), &json!("PD"))
    );
    assert_eq!(source["read_from"]["kind"], "cache");
    let notes = document["notes"].as_array().unwrap();
    assert!(
        notes
            .iter()
            .any(|n| n == hpr::hpr_net::thrustcurve::ATTRIBUTION),
        "{notes:?}"
    );

    let document = json_error(&["sim", &probe, "--motor", "Z20-INVENTED"], 1, "input");
    assert!(
        said(&document).ends_with(
            "\nhelp: with a network connection, `hpr motors fetch Z20-INVENTED` fetches it into \
             the cache"
        ),
        "{document:#}"
    );
}

/// A `.ork` motor with no curve in the file or the bundled catalog flies ThrustCurve.org's curve
/// found by its manufacturer and designation, supplied for its digest, as the library flies that
/// supply; the refusal with an empty cache names the command whose cache the flight reads.
#[test]
fn sim_fetches_a_orks_missing_motor_by_maker_and_designation() {
    use hpr::hpr_io::ork;
    let folder = tempfile::tempdir().unwrap();
    let digest = "0123456789abcdef0123456789abcdef";
    let path = probe_with(
        folder.path(),
        "z20.ork",
        PROBE_MOTOR,
        &format!(
            "<manufacturer>Invented</manufacturer><designation>Z20-INVENTED</designation>\
             <digest>{digest}</digest><diameter>0.029</diameter><length>0.124</length>"
        ),
    );
    let refused = json_error(&["sim", &path], 1, "input");
    let message = said(&refused);
    let command = "hpr motors fetch --manufacturer Invented Z20-INVENTED";
    assert!(message.contains(&format!("`{command}`")), "{message}");

    let cache = cache_with(&hpr::hpr_net::on_demand::Wanted::by(
        "Invented",
        "Z20-INVENTED",
    ));
    let document = json_cached(&["sim", &path], 0, "sim.schema.json", cache.path());
    let motor = z20();
    let mut supplied = ork::SuppliedCurves::new("ThrustCurve.org");
    let case = ork::CaseSize {
        diameter_m: motor.diameter_m(),
        length_m: motor.length_m(),
    };
    supplied
        .insert(digest, case, motor.solid_motor().clone())
        .unwrap();
    let file = ork::read(&std::fs::read(&path).unwrap()).unwrap().value;
    let design = ork::design_with(&file, &supplied).value;
    let id = design.motors.default_configuration().unwrap().id.clone();
    let environment = hpr::Environment::new(0.0, 0.0, 0.0).unwrap();
    let (flight, _) = library_flight(design.rocket, &id, "", None, &environment, |b| b);
    same_flight(&document, &flight);
    let source = &document["motors"][0]["source"];
    assert_eq!(source["kind"], "thrust_curve");
    assert_eq!(source["manufacturer"], "Invented Motors");
    assert_eq!(document["motors"][0]["designation"], "Z20-INVENTED");
    let notes = document["notes"].as_array().unwrap();
    assert!(
        notes.iter().any(|n| n.as_str().unwrap().starts_with(
            "`Z20-INVENTED` has no curve in the file or the bundled catalog, so it flies \
             ThrustCurve.org's Invented Motors Z20-INVENTED"
        )),
        "{notes:?}"
    );
}

/// `hpr motors fetch` reads a motor from the cache offline, and says how `hpr sim` flies it.
#[test]
fn motors_fetch_reads_a_cached_motor() {
    let cache = cache_with(&hpr::hpr_net::on_demand::Wanted::named("Z20-INVENTED"));
    let document = json_cached(
        &["motors", "fetch", "Z20-INVENTED", "--offline"],
        0,
        "motors-fetch.schema.json",
        cache.path(),
    );
    assert_eq!(document["motor"]["designation"], "Z20-INVENTED");
    assert_eq!(document["motor"]["read_from"]["kind"], "cache");
    assert_eq!(
        document["attribution"][0],
        hpr::hpr_net::thrustcurve::ATTRIBUTION
    );
    let fetched = streams_cached(&["motors", "fetch", "Z20-INVENTED"], cache.path());
    // The case in inches too, in brackets after the SI (issue #392).
    assert!(
        fetched
            .out
            .contains("\n  case             29 × 124 mm (1.14 × 4.9 in)\n"),
        "{}",
        fetched.out
    );
    assert!(
        fetched.err.contains(
            "help: kept in the cache: `hpr sim --motor Z20-INVENTED` flies it, offline too"
        ),
        "{}",
        fetched.err
    );
    let output = hpr(&["motors", "fetch", "Z20-INVENTED"]);
    assert_eq!(output.status.code(), Some(1));
    assert!(text(&output.stderr).contains("`hpr motors fetch Z20-INVENTED`"));
}

/// Of an invented motor's files, the certification file that reads but whose masses make no motor
/// hpr flies (an exhaust speed under 200 m/s) is passed over for the manufacturer's, next in rank:
/// the file taken is the first hpr can fly, not only read.
#[test]
fn motors_fetch_takes_the_first_file_hpr_can_fly() {
    let cache = cache_with(&hpr::hpr_net::on_demand::Wanted::named("Z10-INVENTED"));
    let document = json_cached(
        &["motors", "fetch", "Z10-INVENTED"],
        0,
        "motors-fetch.schema.json",
        cache.path(),
    );
    assert_eq!(document["motor"]["file_id"], "f000000000000000000000a3");
    assert_eq!(document["motor"]["measured_by"], "mfr");
}

/// Issues #578 and #994: a fetched file whose propellant mass is more than 5% below
/// ThrustCurve.org's record, or whose burnout mass is more than 5% from it, is flown with a
/// warning naming both masses, by `hpr motors fetch`, `hpr sim --motor` and `hpr sim` of a `.ork`
/// whose motor it fetches, in JSON and as a `warning:` line; one just inside both bounds flies
/// without. The invented motors' files say 100.0 g of propellant in 200 g. Z21's record says
/// 105.4 g (−5.12%, with the burnout mass +5.7%), Z20's 105.1 g (−4.85%, the burnout mass +5.4%);
/// Z24's and Z23's burnout masses are +5.04% and +4.93%, their propellant right.
#[test]
fn a_fetched_file_whose_masses_are_off_its_records_warns() {
    use hpr::hpr_net::on_demand::Wanted;
    let either_side = "Too heavy a burnout mass reads the apogee low on a heavy rocket and high on \
                       a light one; too heavy a propellant mass reads it low on either. Too light \
                       does the reverse, and reads the margin high";
    let light = format!(
        "Invented Motors Z21-INVENTED's curve file f000000000000000000000c2 gives 100.0 g of \
         propellant, -5.12% from ThrustCurve.org's record of 105.4 g, and a burnout mass +5.7% \
         from its 94.6 g. {either_side}"
    );
    let burnout = |name: &str, record: &str, gap: &str| {
        format!(
            "Invented Motors {name} flies a burnout mass, loaded less propellant, of 100.0 g where \
             ThrustCurve.org's record gives {record} g, {gap}, more than 5% apart. {either_side}"
        )
    };
    let probe = repo_file(PROBE);
    for (name, warnings) in [
        (
            "Z21-INVENTED",
            vec![light, burnout("Z21-INVENTED", "94.6", "+5.71%")],
        ),
        (
            "Z20-INVENTED",
            vec![burnout("Z20-INVENTED", "94.9", "+5.37%")],
        ),
        (
            "Z24-INVENTED",
            vec![burnout("Z24-INVENTED", "95.2", "+5.04%")],
        ),
        ("Z23-INVENTED", vec![]),
    ] {
        let cache = cache_with(&Wanted::named(name));
        let fetch = ["motors", "fetch", name];
        let document = json_cached(&fetch, 0, "motors-fetch.schema.json", cache.path());
        let sim = ["sim", probe.as_str(), "--motor", name];
        let flown = json_cached(&sim, 0, "sim.schema.json", cache.path());
        let expected: Value = warnings
            .iter()
            .map(|said| json!({"at": "ThrustCurve.org", "kind": "unusual", "message": said}))
            .collect();
        assert_eq!(document["warnings"], expected, "{name}");
        let from_thrustcurve: Vec<&Value> = flown["warnings"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|warning| warning["at"] == "ThrustCurve.org")
            .collect();
        assert_eq!(json!(from_thrustcurve), expected, "{name}");
        let folder = tempfile::tempdir().unwrap();
        let ork = probe_with(
            folder.path(),
            "invented.ork",
            PROBE_MOTOR,
            &format!(
                "<manufacturer>Invented</manufacturer><designation>{name}</designation>\
                 <digest>0123456789abcdef0123456789abcdef</digest><diameter>0.029</diameter>\
                 <length>0.124</length>"
            ),
        );
        let ork_cache = cache_with(&Wanted::by("Invented", name));
        let ork_sim = ["sim", ork.as_str()];
        let flown = json_cached(&ork_sim, 0, "sim.schema.json", ork_cache.path());
        assert_eq!(
            flown["motors"][0]["source"]["kind"], "thrust_curve",
            "{name}"
        );
        let from_thrustcurve: Vec<&Value> = flown["warnings"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|warning| warning["at"] == "ThrustCurve.org")
            .collect();
        assert_eq!(json!(from_thrustcurve), expected, "{name} in a .ork");
        for (args, cache) in [
            (&fetch[..], cache.path()),
            (&sim[..], cache.path()),
            (&ork_sim[..], ork_cache.path()),
        ] {
            let printed = streams_cached(args, cache);
            for said in &warnings {
                assert!(
                    printed
                        .err
                        .contains(&format!("warning: ThrustCurve.org, {said}")),
                    "{args:?}: {said}: {}",
                    printed.err
                );
            }
            assert_eq!(
                printed.err.matches("warning: ThrustCurve.org, ").count(),
                warnings.len(),
                "{args:?}: {}",
                printed.err
            );
        }
    }
}

/// A fetched file is flown with what its reader found odd in it, and with its gap to
/// ThrustCurve.org's record, by `hpr motors fetch` and by `hpr sim --motor`. The invented Z25's file
/// lost its last point, no thrust at 2.0 s: it ends at 40 N and holds 104.0 N·s, where the record
/// says 114.0 (-8.77%).
#[test]
fn a_fetched_file_whose_curve_is_cut_short_warns() {
    let cache = cache_with(&hpr::hpr_net::on_demand::Wanted::named("Z25-INVENTED"));
    let probe = repo_file(PROBE);
    let expected = [
        "curve file f000000000000000000000c6, line 3: Z25: the curve ends at 40 N, not zero",
        "Invented Motors Z25-INVENTED's curve file f000000000000000000000c6 is more than 1% from \
         ThrustCurve.org's figures for it: total impulse -8.77%",
    ];
    for (args, schema) in [
        (
            &["motors", "fetch", "Z25-INVENTED"][..],
            "motors-fetch.schema.json",
        ),
        (
            &["sim", &probe, "--motor", "Z25-INVENTED"][..],
            "sim.schema.json",
        ),
    ] {
        let document = json_cached(args, 0, schema, cache.path());
        let said: Vec<&str> = document["warnings"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|warning| warning["at"] == "ThrustCurve.org")
            .map(|warning| warning["message"].as_str().unwrap())
            .collect();
        assert_eq!(said, expected, "{args:?}");
        let printed = streams_cached(args, cache.path());
        for said in expected {
            assert!(
                printed
                    .err
                    .contains(&format!("warning: ThrustCurve.org, {said}")),
                "{args:?}: {}",
                printed.err
            );
        }
    }
}

/// A fetched file that holds a second motor which can't be read is passed over for the motor's next
/// file, by both commands that take one: the motor that does read may be the wrong one. The
/// invented Z26's certification file, ranked first, has lost its curve and holds the Z99's whole.
#[test]
fn a_fetched_file_holding_a_damaged_motor_is_passed_over() {
    let cache = cache_with(&hpr::hpr_net::on_demand::Wanted::named("Z26-INVENTED"));
    let probe = repo_file(PROBE);
    for (args, schema) in [
        (
            &["motors", "fetch", "Z26-INVENTED"][..],
            "motors-fetch.schema.json",
        ),
        (
            &["sim", &probe, "--motor", "Z26-INVENTED"][..],
            "sim.schema.json",
        ),
    ] {
        let document = json_cached(args, 0, schema, cache.path());
        let text = document.to_string();
        assert!(
            text.contains("f000000000000000000000d2"),
            "{args:?}: {text}"
        );
        assert!(
            !text.contains("f000000000000000000000d1"),
            "{args:?}: {text}"
        );
        assert!(!text.contains("Z99"), "{args:?}: {text}");
        let of_the_file = document["warnings"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|warning| warning["at"] == "ThrustCurve.org")
            .count();
        assert_eq!(of_the_file, 0, "{args:?}: {text}");
    }
}

/// `--file` takes the file named ahead of the usual order: the user's RASP file, ranked last, and
/// a RockSim file once the cache holds the motor's RockSim answer. With a cache holding only the
/// RASP answer, the RockSim file asked for is given up for the usual order's, and the output says
/// so; with an empty cache, the refusal's command carries `--file`.
#[test]
fn motors_fetch_takes_the_file_named_first() {
    use hpr::hpr_net::on_demand::Wanted;
    let cache = cache_with(&Wanted::named("Z10-INVENTED"));
    let args = [
        "motors",
        "fetch",
        "--file",
        "f000000000000000000000a1",
        "Z10-INVENTED",
    ];
    let document = json_cached(&args, 0, "motors-fetch.schema.json", cache.path());
    assert_eq!(document["motor"]["file_id"], "f000000000000000000000a1");
    assert_eq!(document["motor"]["measured_by"], "user");
    let rocksim = "f000000000000000000000b1";
    let args = ["motors", "fetch", "--file", rocksim, "Z10-INVENTED"];
    let fetched = streams_cached(&args, cache.path());
    assert!(
        fetched.out.contains("f000000000000000000000a3, RASP"),
        "{}",
        fetched.out
    );
    assert!(
        fetched
            .err
            .contains(&format!("note: file {rocksim} was not taken")),
        "{}",
        fetched.err
    );
    let output = hpr(&args);
    assert_eq!(output.status.code(), Some(1));
    assert!(
        text(&output.stderr).contains(&format!("`hpr motors fetch --file {rocksim} Z10-INVENTED`")),
        "{}",
        text(&output.stderr)
    );
    let cache = cache_with(&Wanted::named("Z10-INVENTED").preferring(rocksim));
    let document = json_cached(&args, 0, "motors-fetch.schema.json", cache.path());
    assert_eq!(document["motor"]["file_id"], rocksim);
    assert_eq!(document["motor"]["format"], "rse");
}

/// A `.ork` motor whose digest hpr's table of OpenRocket's curves holds asks ThrustCurve for that
/// file first (ADR-161). The invented motor's RockSim answer holds an invented file under the
/// table's id: with that answer cached, the motor flies it and the note says it is OpenRocket's
/// curve. With only the RASP answer cached, the preference is given up and the note says the curve
/// may not be OpenRocket's; with nothing cached, the refusal's command carries `--file`.
#[test]
fn a_digest_the_table_holds_asks_for_openrockets_file() {
    use hpr::hpr_net::on_demand::Wanted;
    let folder = tempfile::tempdir().unwrap();
    let openrocket = "5f4294d20002e900000004e3";
    let z10 = "<manufacturer>Invented</manufacturer><designation>Z10-INVENTED</designation>\
               <digest>22aec01287ea1e3b8c6f66b26fe5fea6</digest>\
               <diameter>0.029</diameter><length>0.1</length>";
    let xml = std::fs::read_to_string(repo_file(PROBE))
        .unwrap()
        .replacen(PROBE_MOTOR, z10, 1);
    let path = folder.path().join("table.ork");
    std::fs::write(&path, xml).unwrap();
    let path = path.to_string_lossy().into_owned();
    let wanted = Wanted::by("Invented", "Z10-INVENTED");
    let notes = |cache: &Path| {
        json_cached(&["sim", &path], 0, "sim.schema.json", cache)["notes"].to_string()
    };
    let notes_of_openrockets = notes(cache_with(&wanted.clone().preferring(openrocket)).path());
    assert!(
        notes_of_openrockets.contains(&format!("file {openrocket}"))
            && notes_of_openrockets.contains("the one OpenRocket flies for the curve digest"),
        "{notes_of_openrockets}"
    );
    let notes_of_rasp = notes(cache_with(&wanted).path());
    assert!(
        notes_of_rasp.contains("file f000000000000000000000a3")
            && notes_of_rasp.contains("so it may not be the curve OpenRocket flies"),
        "{notes_of_rasp}"
    );
    let output = hpr(&["sim", &path]);
    assert_eq!(output.status.code(), Some(1));
    let refusal = text(&output.stderr);
    assert!(
        refusal.contains(&format!(
            "`hpr motors fetch --manufacturer Invented --file {openrocket} Z10-INVENTED`"
        )),
        "{refusal}"
    );
}

/// Two motors of different designations whose `.ork` records the same digest both fly the curve
/// fetched for the first, and both are named as flying it.
#[test]
fn a_digest_two_motors_share_flies_and_names_one_fetched_curve() {
    let folder = tempfile::tempdir().unwrap();
    let digest = "0123456789abcdef0123456789abcdef";
    let xml = std::fs::read_to_string(repo_file(PROBE)).unwrap();
    let z20 = format!(
        "<manufacturer>Invented</manufacturer><designation>Z20-INVENTED</designation>\
         <digest>{digest}</digest><diameter>0.029</diameter><length>0.124</length>"
    );
    let xml = two_mounts(xml.replacen(PROBE_MOTOR, &z20, 1), str::to_owned);
    let second = xml
        .rfind("<designation>Z20-INVENTED</designation>")
        .unwrap();
    let xml = format!(
        "{}<designation>Z20X-INVENTED</designation>{}",
        &xml[..second],
        &xml[second + "<designation>Z20-INVENTED</designation>".len()..]
    );
    let path = folder.path().join("shared.ork");
    std::fs::write(&path, xml).unwrap();
    let path = path.to_string_lossy().into_owned();
    let cache = cache_with(&hpr::hpr_net::on_demand::Wanted::by(
        "Invented",
        "Z20-INVENTED",
    ));
    let document = json_cached(&["sim", &path], 0, "sim.schema.json", cache.path());
    let motors = document["motors"].as_array().unwrap();
    let designations: Vec<&str> = motors
        .iter()
        .map(|m| m["designation"].as_str().unwrap())
        .collect();
    assert_eq!(designations, ["Z20-INVENTED", "Z20X-INVENTED"]);
    for motor in motors {
        assert_eq!(motor["source"]["kind"], "thrust_curve", "{motor:#}");
        assert_eq!(motor["source"]["designation"], "Z20-INVENTED", "{motor:#}");
    }
    let notes = document["notes"].as_array().unwrap();
    assert!(
        notes.iter().any(|n| n.as_str().unwrap().starts_with(
            "`Z20X-INVENTED` has no curve in the file or the bundled catalog, so it flies \
             ThrustCurve.org's Invented Motors Z20-INVENTED"
        )),
        "{notes:?}"
    );
}

/// `--offline` alone, with no `HPR_OFFLINE`, keeps `hpr sim` off the network: with an empty cache
/// a name the catalog lacks is refused as not cached.
#[test]
fn sim_offline_flag_alone_reads_the_cache_only() {
    let cache = tempfile::tempdir().unwrap();
    let output = bin::hpr_command()
        .args([
            "sim",
            &repo_file(PROBE),
            "--motor",
            "Z20-INVENTED",
            "--offline",
        ])
        .env("HPR_CACHE_DIR", cache.path())
        .env_remove("HPR_OFFLINE")
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let stderr = text(&output.stderr);
    assert!(
        stderr.contains(
            "error: Z20-INVENTED is not in HPR Sim's cache of ThrustCurve.org, and the run is \
             offline\nhelp: with a network connection, `hpr motors fetch Z20-INVENTED` fetches \
             it into the cache\n"
        ),
        "{stderr}"
    );
}

/// A `.ork` with no motor configuration flies `--motor` in its only mount, in a configuration
/// named after the motor, as the library flies it there.
#[test]
fn sim_flies_a_motor_in_a_file_with_no_configuration() {
    let folder = tempfile::tempdir().unwrap();
    let xml = std::fs::read_to_string(repo_file(PROBE)).unwrap();
    let cut = |xml: &str, open: &str, close: &str| {
        let start = xml.find(open).unwrap();
        let end = xml[start..].find(close).unwrap() + start + close.len();
        format!("{}{}", &xml[..start], &xml[end..])
    };
    let bare = cut(&xml, "<motor configid", "</motor>");
    let bare = cut(&bare, "<motorconfiguration ", "</motorconfiguration>");
    let path = folder.path().join("bare.ork");
    std::fs::write(&path, bare).unwrap();
    let path = path.to_string_lossy().into_owned();
    let document = json_error(&["sim", &path], 1, "input");
    let message = said(&document);
    assert!(
        message.ends_with("no motor configuration\nhelp: give a motor with --motor"),
        "{message}"
    );

    let document = json(&["sim", &path, "--motor", "H54"], 0, "sim.schema.json");
    assert_eq!(document["design"]["configuration"], "168H54-10A");
    assert_eq!(document["design"]["configurations"], serde_json::json!([]));
    let (rocket, _, mount) = probe_design();
    let motor = hpr::Motor::from_catalog("H54").unwrap();
    let environment = hpr::Environment::new(0.0, 0.0, 0.0).unwrap();
    let (flight, _) = library_flight(
        rocket,
        "168H54-10A",
        &mount,
        Some(&motor),
        &environment,
        |b| b,
    );
    same_flight(&document, &flight);
}

/// What `--motor` refuses on top of the rest: a configuration that switches a stage off, a hybrid
/// motor, and a pod set's motors are counted, one per pod.
#[test]
fn sim_motor_refusals_and_counts() {
    let folder = tempfile::tempdir().unwrap();
    let off = probe_with(
        folder.path(),
        "off.ork",
        r#"<stage number="0" active="true"/>"#,
        r#"<stage number="0" active="false"/>"#,
    );
    let document = json_error(&["sim", &off, "--motor", "H54"], 1, "input");
    let message = document["error"]["message"].as_str().unwrap();
    assert!(message.contains("switches a stage off"), "{message}");
    let document = json_error(&["sim", &off], 1, "input");
    let message = document["error"]["message"].as_str().unwrap();
    assert!(message.contains("Nor can it fly with --motor"), "{message}");

    let rse = std::fs::read_to_string(curve_file("curves/5f923edb1bca5800041716ab.rse")).unwrap();
    let at = rse.find("Type=\"").unwrap() + "Type=\"".len();
    let end = rse[at..].find('"').unwrap() + at;
    let hybrid = folder.path().join("hybrid.rse");
    std::fs::write(&hybrid, format!("{}hybrid{}", &rse[..at], &rse[end..])).unwrap();
    let probe = repo_file(PROBE);
    let document = json_error(
        &["sim", &probe, "--motor", &hybrid.to_string_lossy()],
        1,
        "input",
    );
    let message = document["error"]["message"].as_str().unwrap();
    assert!(message.contains("hybrid"), "{message}");

    let pods = repo_file("validation/fixtures/ork/pod-flights/pods-motors-2.ork");
    let document = json(&["sim", &pods, "--motor", "H54"], 0, "sim.schema.json");
    assert_eq!(document["motors"][0]["count"], 2);
    assert_eq!(document["motors"][0]["unlit"], 0);
}

/// `sim::left_out` gives the reader's reason for a configuration `hpr sim` refuses as the file
/// has it, `None` for one it flies, and an error for a file or configuration it can't find: what
/// `cargo xtask ork-cli` counts refusals by (M4.5j). The guide's rocket flies motors of the
/// bundled catalog, so no cache is read.
#[test]
fn sim_left_out_names_the_readers_reason() {
    use hpr::hpr_io::ork::NotFlown;
    use hpr_cli::sim::left_out;
    let folder = tempfile::tempdir().unwrap();
    let design = repo_file("validation/fixtures/ork/guides/level-1.ork");
    let (first, second) = (
        "6a1d0000-0000-4000-8000-0000000000c1",
        "6a1d0000-0000-4000-8000-0000000000c2",
    );
    json(&["sim", &design, "--config", second], 0, "sim.schema.json");
    assert_eq!(left_out(&design, second), Ok(None));
    // The first configuration's stage switched off, and only that configuration's.
    let xml = std::fs::read_to_string(&design).unwrap();
    let on = r#"<stage number="0" active="true"/>"#;
    assert_eq!(xml.matches(on).count(), 2);
    let off = folder.path().join("off.ork");
    std::fs::write(
        &off,
        xml.replacen(on, r#"<stage number="0" active="false"/>"#, 1),
    )
    .unwrap();
    let off = off.to_string_lossy().into_owned();
    json_error(&["sim", &off, "--config", first], 1, "input");
    json(&["sim", &off, "--config", second], 0, "sim.schema.json");
    assert_eq!(left_out(&off, first), Ok(Some(NotFlown::InactiveStage)));
    assert_eq!(left_out(&off, second), Ok(None));
    assert!(left_out(&design, "no such configuration").is_err());
    assert!(left_out(&folder.path().join("missing.ork").to_string_lossy(), first).is_err());
}

/// The probe's motor element for its one configuration.
const PROBE_MOTOR_ELEMENT: (&str, &str) = (
    r#"<motor configid="00000000-0000-4000-8000-000000000097">"#,
    "</motor>",
);

/// The probe with `edit` applied to its text, written to `folder` as `name`; its path.
fn probe_edited(folder: &Path, name: &str, edit: impl Fn(String) -> String) -> String {
    let xml = std::fs::read_to_string(repo_file(PROBE)).unwrap();
    let path = folder.join(name);
    std::fs::write(&path, edit(xml)).unwrap();
    path.to_string_lossy().into_owned()
}

/// `text` without its one element from `open` to `close`.
fn without(text: &str, (open, close): (&str, &str)) -> String {
    assert_eq!(text.matches(open).count(), 1, "{open}");
    let at = text.find(open).unwrap();
    let end = text[at..].find(close).unwrap() + at + close.len();
    format!("{}{}", &text[..at], &text[end..])
}

/// The probe's motor-mount tube written twice, the copy with its own id, after `mount` edits it.
fn two_mounts(xml: String, mount: impl Fn(&str) -> String) -> String {
    let (open, close) = ("<innertube>", "</innertube>");
    let at = xml.find(open).unwrap();
    let end = xml[at..].find(close).unwrap() + at + close.len();
    let tube = mount(&xml[at..end]);
    let copy = tube.replacen(
        "<id>00000000-0000-4000-8000-000000000003</id>",
        "<id>00000000-0000-4000-8000-000000000006</id>",
        1,
    );
    assert_ne!(copy, tube);
    format!("{}{tube}{copy}{}", &xml[..at], &xml[end..])
}

/// Each refusal of a `.ork` that `--motor` can't fix, or that `--motor` needs told more, names
/// its reason; a refused configuration lists the file's configurations that fly as written.
#[test]
fn sim_refuses_a_motor_it_cant_place() {
    let folder = tempfile::tempdir().unwrap();
    let message = |args: &[&str]| -> String { said(&json_error(args, 1, "input")) };

    // More than one stage: the file's motors set when they separate, so nothing says when they
    // would with another. (Its own F50T flies it, so the configuration's separation says so.)
    let staged = repo_file("validation/fixtures/ork/loft-demo/demo-payload-separation.ork");
    let got = message(&["sim", &staged, "--motor", "H54"]);
    assert!(
        got.contains(
            "configuration [F50T-8] can't be flown with a motor of your own: stage 1 drops away \
             at 9.257 s, a time set by the file's motors, so hpr sim can't tell when it would \
             with your motor"
        ),
        "{got}"
    );

    // No configuration at all, and two stages: `--motor` can't fly it either.
    let booster = "<stage><name>Booster</name><id>00000000-0000-4000-8000-000000000019</id>\
                   <subcomponents><bodytube><name>Booster tube</name>\
                   <id>00000000-0000-4000-8000-000000000012</id><length>0.3</length>\
                   <thickness>0.001</thickness><radius>0.03</radius>\
                   <material type=\"bulk\" density=\"1000.0\">Probe</material>\
                   <finish>normal</finish></bodytube></subcomponents></stage>";
    let bare = probe_edited(folder.path(), "bare-two-stage.ork", |xml| {
        let xml = without(&xml, ("<motorconfiguration ", "</motorconfiguration>"));
        let xml = without(&xml, PROBE_MOTOR_ELEMENT);
        assert_eq!(xml.matches("</stage>").count(), 1);
        xml.replacen("</stage>", &format!("</stage>{booster}"), 1)
    });
    let got = message(&["sim", &bare]);
    assert!(
        got.contains(
            "no motor configuration, nor can it fly with --motor: the rocket has 2 stages"
        ),
        "{got}"
    );

    // No motor in the configuration: `--motor` fixes that, unless the stage is switched off,
    // which the left-out reason (the missing motor) doesn't say.
    let empty = probe_edited(folder.path(), "empty.ork", |xml| {
        without(&xml, PROBE_MOTOR_ELEMENT)
    });
    let got = message(&["sim", &empty]);
    assert!(got.contains("give a motor with --motor"), "{got}");
    let off = probe_edited(folder.path(), "empty-off.ork", |xml| {
        without(&xml, PROBE_MOTOR_ELEMENT).replacen(
            r#"<stage number="0" active="true"/>"#,
            r#"<stage number="0" active="false"/>"#,
            1,
        )
    });
    let got = message(&["sim", &off]);
    assert!(got.contains("Nor can it fly with --motor"), "{got}");
    assert!(got.contains("switches a stage off"), "{got}");
    let got = message(&["sim", &off, "--motor", "H54"]);
    assert!(got.contains("switches a stage off"), "{got}");

    // Two mounts and no motor: `--mount` says which.
    let open = probe_edited(folder.path(), "two-open.ork", |xml| {
        two_mounts(xml, |tube| without(tube, PROBE_MOTOR_ELEMENT))
    });
    let got = message(&["sim", &open, "--motor", "H54"]);
    assert!(
        got.contains("2 motor mounts\nhelp: say which with --mount: "),
        "{got}"
    );
    let got = message(&["sim", &open, "--motor", "H54", "--mount", "nowhere"]);
    assert!(got.contains("no motor mount `nowhere`"), "{got}");
    let second = "00000000-0000-4000-8000-000000000006";
    let document = json(
        &["sim", &open, "--motor", "H54", "--mount", second],
        0,
        "sim.schema.json",
    );
    assert_eq!(document["motors"][0]["mount"], second);

    // Two motors in the configuration: one `--motor` can't stand for both.
    let both = probe_edited(folder.path(), "two-motors.ork", |xml| {
        two_mounts(xml, str::to_owned)
    });
    let got = message(&["sim", &both, "--motor", "H54"]);
    assert!(got.contains("has 2 motors"), "{got}");

    // A second configuration that flies, named when the first, of a motor with no curve, is
    // refused.
    let flying = "00000000-0000-4000-8000-000000000096";
    let pair = probe_edited(folder.path(), "pair.ork", |xml| {
        assert_eq!(xml.matches(PROBE_MOTOR).count(), 1);
        let xml = xml.replacen(PROBE_MOTOR, UNCATALOGED_MOTOR, 1);
        let xml = xml.replacen(
            "</motorconfiguration>",
            &format!(
                r#"</motorconfiguration><motorconfiguration configid="{flying}"><stage number="0" active="true"/></motorconfiguration>"#
            ),
            1,
        );
        xml.replacen(
            "</motormount>",
            &format!(
                r#"<motor configid="{flying}"><type>single</type><manufacturer>Cesaroni Technology</manufacturer><designation>168H54-10A</designation><diameter>0.029</diameter><length>0.187</length><delay>0.0</delay></motor></motormount>"#
            ),
            1,
        )
    });
    let got = message(&["sim", &pair]);
    assert!(
        got.contains(
            "\nhelp: --config flies one of the file's configurations that fly as written: 2 \
             [168H54-10A]"
        ),
        "{got}"
    );
    assert!(!got.contains(flying), "{got}");
    // `--config` takes its id, its number or its name.
    for config in [flying, "2", "168H54-10A"] {
        let flown = json(&["sim", &pair, "--config", config], 0, "sim.schema.json");
        assert_eq!(flown["design"]["configuration"], flying, "{config}");
        assert_eq!(flown["design"]["configuration_label"], "[168H54-10A]");
    }
}

/// A motor file's reading caveats and the design's warnings come out as warnings, each saying
/// where it came from.
#[test]
fn sim_passes_on_what_the_readers_and_checks_found() {
    let folder = tempfile::tempdir().unwrap();
    let eng = std::fs::read_to_string(curve_file("curves/5f4294d20002e90000000735.eng")).unwrap();
    let skipped = folder.path().join("skipped.eng");
    std::fs::write(
        &skipped,
        format!("A1 18 70 3 0.003 0.016 X\n 0.1 1\n 0.2 5 1 2 3 4 5\n 0.3 0\n;\n{eng}"),
    )
    .unwrap();
    let probe = repo_file(PROBE);
    let document = json(
        &["sim", &probe, "--motor", &skipped.to_string_lossy()],
        0,
        "sim.schema.json",
    );
    let warnings = document["warnings"].as_array().unwrap();
    assert!(
        warnings
            .iter()
            .any(|w| w["at"] == "skipped.eng, line 3" && w["kind"] == "skipped"),
        "{warnings:?}"
    );

    let stepped = probe_with(
        folder.path(),
        "stepped.ork",
        "<aftradius>0.03</aftradius>",
        "<aftradius>0.029</aftradius>",
    );
    let document = json(&["sim", &stepped, "--motor", "H54"], 0, "sim.schema.json");
    let warnings = document["warnings"].as_array().unwrap();
    assert!(
        warnings.iter().any(|w| w["at"] == "design checks"),
        "{warnings:?}"
    );
}

/// Whether `text` holds an id in OpenRocket's form, a UUID: 8-4-4-4-12 hex digits.
fn holds_uuid(text: &str) -> bool {
    let bytes = text.as_bytes();
    let groups = [8, 4, 4, 4, 12];
    (0..bytes.len()).any(|start| {
        let mut at = start;
        groups.iter().enumerate().all(|(index, &len)| {
            let hex = bytes
                .get(at..at + len)
                .is_some_and(|run| run.iter().all(u8::is_ascii_hexdigit));
            at += len;
            let dash = index == groups.len() - 1 || bytes.get(at) == Some(&b'-');
            at += 1;
            hex && dash
        })
    })
}

/// The text form reads by name (M4.5d): the configuration by its motors, the mount and the
/// design checks' parts by their names, never a UUID, and the checks in sentences, not JSON; the
/// summary leads with margin, apogee, rail exit speed, delay and descent. `--json` keeps the ids.
#[test]
fn sim_text_reads_by_name() {
    assert!(holds_uuid("x 00000000-0000-4000-8000-000000000098 y"));
    assert!(!holds_uuid("00000000-0000-4000-8000-00000000009"));
    let folder = tempfile::tempdir().unwrap();
    // A radius step for the checks to find, between parts the file names by UUID.
    let stepped = probe_with(
        folder.path(),
        "stepped.ork",
        "<aftradius>0.03</aftradius>",
        "<aftradius>0.029</aftradius>",
    );
    let run = streams(&["sim", &stepped, "--motor", "H54"]);
    let all = run.both();
    assert!(!holds_uuid(&all), "{all}");
    assert!(!all.contains("{\""), "{all}");
    let warnings = &run.err;
    assert!(
        warnings.contains("warning: design checks, `")
            && warnings.contains("a step in the body's outline"),
        "{warnings}"
    );
    let text = run.out;
    assert!(
        text.contains("\nconfiguration 1 of 1: [H128W-0] with --motor H54\n"),
        "{text}"
    );
    assert!(text.contains(" in `Motor mount`, lit at launch"), "{text}");
    let lead: Vec<&str> = text
        .lines()
        .skip_while(|line| !line.is_empty())
        .skip(1)
        .take(7)
        .map(|line| line.split("  ").next().unwrap())
        .collect();
    assert_eq!(
        lead,
        [
            "static margin",
            "CG and CP",
            "apogee",
            // Left out by this file's helper (`no_spread`), and said so under the apogee.
            "apogee's ranges",
            "rail exit speed",
            "delay",
            "vertical descent"
        ],
        "{text}"
    );
    assert!(
        text.contains(
            "vertical descent      no recovery device opened, so the fall is not a prediction"
        ),
        "{text}"
    );
    let document = json(&["sim", &stepped, "--motor", "H54"], 0, "sim.schema.json");
    assert!(holds_uuid(&document["design"]["configuration"].to_string()));
    assert!(
        document["warnings"]
            .as_array()
            .unwrap()
            .iter()
            .all(|w| !holds_uuid(&w["message"].to_string())),
        "{document:#}"
    );

    // The file's own motor, a catalog one, with a 10 s delay: the delay against the coast.
    let delayed = probe_with(
        folder.path(),
        "delayed.ork",
        "<manufacturer>AeroTech</manufacturer><designation>H128W</designation>\
         <digest>501239de7374691072270406476cb243</digest><diameter>0.029</diameter>\
         <length>0.194</length><delay>0.0</delay>",
        "<manufacturer>Cesaroni Technology</manufacturer><designation>168H54-10A</designation>\
         <diameter>0.029</diameter><length>0.187</length><delay>10</delay>",
    );
    let flown = streams(&["sim", &delayed]).out;
    assert!(
        flown.contains("\nconfiguration 1 of 1: [168H54-10A]\n"),
        "{flown}"
    );
    // The delay to apogee is the flight's with the charges held. This probe opens nothing at the
    // charge, so that is the flight's own: its apogee less its motor's burn end, a little before
    // the burnout among its events.
    let document = json(&["sim", &delayed], 0, "sim.schema.json");
    let at = |kind: &str| {
        document["events"]
            .as_array()
            .unwrap()
            .iter()
            .find(|e| e["kind"] == kind)
            .unwrap_or_else(|| panic!("{kind}: {document:#}"))["time_s"]
            .as_f64()
            .unwrap()
    };
    let coast_s = at("apogee") - at("burnout");
    assert!((document["held"]["coast_s"].as_f64().unwrap() - coast_s).abs() < 1e-9);
    let optimum_s = coast_s + tail_s("168H54-10A");
    assert!(optimum_s > 3.0 && optimum_s < 10.0, "{optimum_s}");
    // Set 10 s, the charge fires after apogee; set 3 s, before. The sign is the check.
    let late = format!(
        "\ndelay                 apogee {optimum_s:.2} s after the burn ends (thrust at 5% of its \
         peak, where a delay starts), with the charges held; the \
         motor's delay is 10 s; its charge fires {:.2} s after apogee; the delay may fire 2.0 \
         s short or long by NFPA 1125's tolerance for \
         certification firings (some flown delays leave it, most of those early): ",
        10.0 - optimum_s
    );
    assert!(flown.contains(&late), "{late}: {flown}");
    let early = probe_with(
        folder.path(),
        "early.ork",
        "<manufacturer>AeroTech</manufacturer><designation>H128W</designation>\
         <digest>501239de7374691072270406476cb243</digest><diameter>0.029</diameter>\
         <length>0.194</length><delay>0.0</delay>",
        "<manufacturer>Cesaroni Technology</manufacturer><designation>168H54-10A</designation>\
         <diameter>0.029</diameter><length>0.187</length><delay>3</delay>",
    );
    let flown = streams(&["sim", &early]).out;
    let early = format!(
        "; the motor's delay is 3 s; its charge fires {:.2} s before apogee; the delay may \
         fire 1.5 s short or long by NFPA 1125's tolerance for \
         certification firings (some flown delays leave it, most of those early): climbing at ",
        optimum_s - 3.0
    );
    assert!(flown.contains(&early), "{early}: {flown}");

    // The descent under each set of parachutes, as the next opens and at landing: the
    // vertical speed down, from the flight's own events, the landing's the summary's.
    let dual = repo_file("validation/fixtures/ork/loft-demo/demo-dual-deploy.ork");
    let flown = streams(&["sim", &dual, "--motor", "H54"]).out;
    let document = json(&["sim", &dual, "--motor", "H54"], 0, "sim.schema.json");
    let events = document["events"].as_array().unwrap();
    let main_opens = events
        .iter()
        .filter(|e| e["kind"] == "deployment")
        .nth(1)
        .unwrap_or_else(|| panic!("{document:#}"));
    let ground = events.iter().find(|e| e["kind"] == "ground_hit").unwrap();
    let down = |event: &Value| -event["vertical_velocity_m_s"].as_f64().unwrap();
    let landing = document["summary"]["landing"]["descent_rate_m_s"]
        .as_f64()
        .unwrap();
    assert!(down(main_opens) > 5.0 && down(ground) > 2.0, "{document:#}");
    assert!((down(ground) - landing).abs() < 1e-9, "{document:#}");
    // Each rate rounded up (#1223), as `units::rounded_up` rounds: a part in 10⁹ let go.
    let up = |value: f64, decimals: i32| {
        let scale = 10_f64.powi(decimals);
        let scaled = value * scale;
        (scaled - scaled.abs() * 1e-9).ceil() / scale
    };
    let line = format!(
        "\nvertical descent      {:.1} m/s ({:.0} ft/s) at 150.0 m (492 ft) under `Drogue \
         parachute`; {:.1} m/s ({:.0} ft/s) at landing with `Main parachute` open too\n",
        up(down(main_opens), 1),
        up(down(main_opens) / FOOT_M, 0),
        up(landing, 1),
        up(landing / FOOT_M, 0)
    );
    assert!(flown.contains(&line), "{line}: {flown}");

    // The drogue set never to open: the main alone, late, carries the landing's caveat.
    let bytes = std::fs::read(&dual).unwrap();
    let xml = hpr::hpr_io::ork::container::unpack(&bytes)
        .unwrap()
        .value
        .design;
    assert_eq!(xml.matches("<deployevent>apogee</deployevent>").count(), 1);
    let late = folder.path().join("late.ork");
    std::fs::write(
        &late,
        xml.replace(
            "<deployevent>apogee</deployevent>",
            "<deployevent>never</deployevent>",
        ),
    )
    .unwrap();
    let flown = streams(&["sim", &late.to_string_lossy(), "--motor", "H54"]).out;
    let descent = flown
        .lines()
        .find(|line| line.starts_with("vertical descent "))
        .unwrap_or_else(|| panic!("{flown}"));
    assert!(
        descent.contains(
            " ft/s) at landing under `Main parachute`: with no recovery device opened \
             soon after apogee, not a prediction"
        ),
        "{flown}"
    );
}

/// A peak the fall from apogee sets is marked as no prediction, in the text and the JSON: the
/// dual-deploy demo with both its parachutes set never to open is fastest as it reaches the
/// ground.
#[test]
fn sim_marks_what_the_fall_sets() {
    let bytes = std::fs::read(repo_file(
        "validation/fixtures/ork/loft-demo/demo-dual-deploy.ork",
    ))
    .unwrap();
    let xml = hpr::hpr_io::ork::container::unpack(&bytes)
        .unwrap()
        .value
        .design;
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("unopened.ork");
    let never = xml
        .replace(
            "<deployevent>apogee</deployevent>",
            "<deployevent>never</deployevent>",
        )
        .replace(
            "<deployevent>altitude</deployevent>",
            "<deployevent>never</deployevent>",
        );
    assert_eq!(never.matches("<deployevent>never</deployevent>").count(), 2);
    std::fs::write(&path, never).unwrap();
    let design = path.to_string_lossy().into_owned();
    let document = json(&["sim", &design, "--motor", "H54"], 0, "sim.schema.json");
    assert!(document["recovery"].as_array().unwrap().is_empty());
    let notes = document["notes"].as_array().unwrap();
    for name in ["Main parachute", "Drogue parachute"] {
        let never = format!("`{name}` never opens: the file sets it to never");
        assert!(notes.iter().any(|n| n == never.as_str()), "{notes:?}");
    }
    assert!(
        notes.iter().any(|n| n.as_str().unwrap().starts_with(
            "no recovery device of the file opens in this configuration, so the rocket falls"
        )),
        "{notes:?}"
    );
    let summary = &document["summary"];
    let apogee_s = summary["apogee"]["time_s"].as_f64().unwrap();
    assert!(summary["max_speed_m_s"]["time_s"].as_f64().unwrap() > apogee_s);
    assert_eq!(summary["max_speed_m_s"]["after_apogee"], true);
    assert_eq!(summary["rail_exit_speed_m_s"]["after_apogee"], false);
    let svg = folder.path().join("fall.svg");
    let plotted = svg.to_string_lossy().into_owned();
    let shown = streams(&["sim", &design, "--motor", "H54", "--plot", &plotted]).out;
    let line = |start: &str| {
        shown
            .lines()
            .find(|line| line.starts_with(start))
            .unwrap_or_else(|| panic!("{shown}"))
            .to_owned()
    };
    assert!(line("top speed").ends_with("in the fall: not a prediction"));
    assert!(line("top Mach").ends_with("in the fall: not a prediction"));
    // The Mach number is the JSON's, rounded up to a thousandth, as the top speed is rounded up.
    let mach = (summary["max_mach"]["value"].as_f64().unwrap() * 1e3).ceil() / 1e3;
    let said = format!("top Mach number       {mach:.3}, in the fall");
    assert!(line("top Mach").starts_with(&said), "{said}: {shown}");
    // The figure marks its top speed as the text does.
    let figure = std::fs::read_to_string(&svg).unwrap();
    let desc = roxmltree::Document::parse(&figure)
        .unwrap()
        .descendants()
        .find(|node| node.has_tag_name("desc"))
        .and_then(|node| node.text().map(str::to_owned))
        .unwrap();
    assert!(
        desc.contains("top speed") && desc.contains("\u{a0}s, in the fall: not a prediction"),
        "{desc}"
    );
    assert!(!line("rail exit speed").contains("prediction"));
    assert!(line("landing").ends_with("not a prediction"));

    // The probe is fastest at burnout, before apogee: nothing to mark.
    let probe = streams(&["sim", &repo_file(PROBE), "--motor", "H54"]).out;
    let top = probe.lines().find(|l| l.starts_with("top speed")).unwrap();
    assert!(!top.contains("prediction"), "{top}");
}

/// A device that opens long after apogee leaves the fall before it unpredicted: the dual-deploy
/// demo with its drogue set never to open falls from apogee to its main's 150 m on aerodynamics
/// that hold only at small angles of attack, so the landing keeps its caveat, a note says how long
/// the fall was, and the map pins no landing.
#[test]
fn sim_keeps_the_caveat_until_a_late_device_opens() {
    let bytes = std::fs::read(repo_file(
        "validation/fixtures/ork/loft-demo/demo-dual-deploy.ork",
    ))
    .unwrap();
    let xml = hpr::hpr_io::ork::container::unpack(&bytes)
        .unwrap()
        .value
        .design;
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("main-only.ork");
    let main_only = xml.replace(
        "<deployevent>apogee</deployevent>",
        "<deployevent>never</deployevent>",
    );
    assert_eq!(
        main_only
            .matches("<deployevent>never</deployevent>")
            .count(),
        1
    );
    std::fs::write(&path, main_only).unwrap();
    let design = path.to_string_lossy().into_owned();
    let geojson = folder.path().join("flight.geojson");
    let geojson_arg = geojson.to_string_lossy().into_owned();
    let document = json(
        &["sim", &design, "--motor", "H54", "--export", &geojson_arg],
        0,
        "sim.schema.json",
    );
    let recovery = document["recovery"].as_array().unwrap();
    assert_eq!(recovery.len(), 1);
    assert_eq!(recovery[0]["name"], "Main parachute");
    let apogee_s = document["summary"]["apogee"]["time_s"].as_f64().unwrap();
    let opened_s = recovery[0]["opened_s"].as_f64().unwrap();
    assert!(opened_s > apogee_s + 1.0, "{opened_s} {apogee_s}");
    let notes = document["notes"].as_array().unwrap();
    let fell = format!(
        "the rocket fell {:.1} s from apogee before `Main parachute` opened",
        opened_s - apogee_s
    );
    assert!(
        notes.iter().any(|n| n.as_str().unwrap().starts_with(&fell)),
        "{notes:?}"
    );
    // `hpr mc` says the same of its nominal flight (M4.6a, found in review).
    let mc = json(
        &["mc", &design, "--motor", "H54", "--runs", "2"],
        0,
        "mc.schema.json",
    );
    let fell_note = notes
        .iter()
        .find(|n| n.as_str().unwrap().starts_with(&fell))
        .unwrap()
        .as_str()
        .unwrap();
    let mc_notes = mc["notes"].as_array().unwrap();
    assert!(
        mc_notes
            .iter()
            .any(|n| n.as_str().unwrap() == format!("the nominal flight: {fell_note}")),
        "{mc_notes:?}"
    );
    // The map draws the track alone, with no landing pinned.
    let map: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&geojson).unwrap()).unwrap();
    let kinds: Vec<&str> = map["features"]
        .as_array()
        .unwrap()
        .iter()
        .map(|feature| feature["geometry"]["type"].as_str().unwrap())
        .collect();
    assert_eq!(kinds, ["LineString"]);
    let shown = streams(&["sim", &design, "--motor", "H54"]).out;
    let line = |start: &str| {
        shown
            .lines()
            .find(|line| line.starts_with(start))
            .unwrap_or_else(|| panic!("{shown}"))
            .to_owned()
    };
    assert!(
        line("landing")
            .ends_with("with no recovery device opened soon after apogee, not a prediction"),
        "{shown}"
    );
    // A peak in the fall before the main opens keeps its mark; the climb's does not.
    let speed = &document["summary"]["max_speed_m_s"];
    let in_fall = speed["after_apogee"] == true && speed["time_s"].as_f64().unwrap() < opened_s;
    assert_eq!(
        line("top speed").ends_with("in the fall: not a prediction"),
        in_fall,
        "{shown}"
    );
}

/// `--export` never writes over a file the run reads, nor the same file twice, and a missing
/// folder or a bad interval is refused before the flight.
#[test]
fn sim_exports_are_checked_before_the_flight() {
    let folder = tempfile::tempdir().unwrap();
    let design = folder.path().join("design.json");
    std::fs::copy(
        repo_file("validation/designs/synthetic-54mm-three-fin.json"),
        &design,
    )
    .unwrap();
    let before = std::fs::read(&design).unwrap();
    let design = design.to_string_lossy().into_owned();
    let csv = folder.path().join("f.csv").to_string_lossy().into_owned();
    let lost = folder
        .path()
        .join("no/f.csv")
        .to_string_lossy()
        .into_owned();
    let f_svg = folder.path().join("f.svg").to_string_lossy().into_owned();
    let plot_csv = folder
        .path()
        .join("f.plot.csv")
        .to_string_lossy()
        .into_owned();
    let lost_svg = folder
        .path()
        .join("no/f.svg")
        .to_string_lossy()
        .into_owned();
    for (args, reason) in [
        (
            vec!["--export", design.as_str()],
            "this run reads that file",
        ),
        (
            vec!["--export", &csv, "--export", &csv],
            "names a file twice",
        ),
        (vec!["--export", &lost], "there is no folder"),
        (vec!["--plot", &csv], "--plot writes an .svg file"),
        (
            vec!["--export", &plot_csv, "--plot", &f_svg],
            "--plot writes its data",
        ),
        (vec!["--plot", &lost_svg], "there is no folder"),
        (vec!["--interval", "0"], "--interval"),
        (vec!["--interval", "0.0005"], "at least 0.001 s"),
    ] {
        let mut line = vec!["sim", design.as_str()];
        line.extend(args);
        let document = json_error(&line, 1, "input");
        let message = document["error"]["message"].as_str().unwrap();
        assert!(message.contains(reason), "{line:?}: {message}");
    }
    assert_eq!(std::fs::read(&design).unwrap(), before);
    assert!(!Path::new(&csv).exists());
    assert!(!Path::new(&f_svg).exists());
}

/// The six standard deviations of the run counted against logged flights, as the guide gives
/// them for `hpr mc` (decision record ADR-386).
const COUNTED_SPREADS: [&str; 12] = [
    "--mass-sd",
    "0.1075",
    "--drag-sd",
    "0.163",
    "--impulse-sd",
    "0.0356",
    "--burn-time-sd",
    "0.092",
    "--inclination-sd",
    "1",
    "--heading-sd",
    "5",
];

/// `hpr sim`, whole, gives the apogee's 50% and 90% ranges under the apogee, each with the count
/// of logged flights such a range held on its own line (decision record ADR-387; issue #401).
/// No sentence of the output names a level without a count. The JSON holds the same ranges, and
/// they are `hpr mc`'s on the six counted spreads: the 90% range's edges are its 5% and 95%
/// apogees, to the bit, and its median the same. The edges are printed outward.
#[test]
fn sim_gives_the_apogees_ranges_with_their_counts() {
    let design = repo_file("validation/fixtures/ork/loft-demo/demo-dual-deploy.ork");
    let args = ["sim", design.as_str(), "--motor", "H54"];
    let output = hpr_whole(&args);
    assert!(output.status.success(), "{output:?}");
    let out = text(&output.stdout);
    let lines: Vec<&str> = out.lines().collect();
    let apogee = lines
        .iter()
        .position(|line| line.starts_with("apogee  "))
        .unwrap();
    let half = lines[apogee + 1];
    let most = lines[apogee + 2];
    assert!(half.starts_with("apogee, 50% range     "), "{out}");
    assert!(most.starts_with("apogee, 90% range     "), "{out}");
    assert!(
        half.ends_with(" ft); such a range held the logged apogee on 23 of 60 flights"),
        "{out}"
    );
    assert!(
        most.ends_with(" ft); such a range held the logged apogee on 51 of 60 flights"),
        "{out}"
    );
    assert!(lines[apogee + 3].starts_with("rail exit speed"), "{out}");
    // Issues #1814, #1815 and #1878 warn beside the ranges, once each, with the line that says
    // where an issue's page is, once.
    let said = text(&output.stderr);
    for number in [1814, 1815, 1878] {
        let warning = format!("warning: apogee's ranges, issue #{number}: ");
        assert_eq!(said.matches(&warning).count(), 1, "{number}: {said}");
    }
    assert_eq!(
        said.matches(
            "help: issues: https://github.com/nrdptel/fusionspace-eridanus/issues/<number>"
        )
        .count(),
        1,
        "{said}"
    );
    // No flight failed, so no line counts any.
    assert!(
        !lines.iter().any(|line| line.starts_with("apogee's ranges")),
        "{out}"
    );
    // No level without its count: every sentence that names a range's level gives a count.
    for sentence in out.replace('\n', " ").split(". ") {
        if sentence.contains("% range") {
            assert!(
                sentence.contains("of 60 flights")
                    || (sentence.contains("on 51") && sentence.contains("on 23")),
                "{sentence}"
            );
        }
    }
    // The note says what the ranges are and that the 50% range held under half.
    let note = out[out.find("How far to trust it.").unwrap()..].replace('\n', " ");
    assert!(
        note.contains(
            "The apogee's ranges are from this flight flown many times more with the mass \
             without motors, the drag, the motors' impulse and burn time and the rail's angles \
             scattered, as for a rocket known only by its design file. On those 60 flights such \
             a 90% range held the logged apogee on 51 and such a 50% range on 23, under the \
             30 that are half; in most misses the logged apogee fell below its range."
        ),
        "{note}"
    );

    // The same run as one JSON document, which the committed schema accepts.
    let mut json_args = args.to_vec();
    json_args.push("--json");
    let output = hpr_whole(&json_args);
    assert!(output.status.success(), "{output:?}");
    assert!(output.stderr.is_empty(), "{}", text(&output.stderr));
    let document: Value = serde_json::from_slice(&output.stdout).unwrap();
    validate("sim.schema.json", &document);
    assert_eq!(document["apogee_spread_not_given"], Value::Null);
    let spread = &document["apogee_spread"];
    assert_eq!(spread["runs"], 1000);
    assert_eq!(spread["seed"], 0);
    assert_eq!(spread["without_apogee"], 0);
    assert_eq!(
        spread["dispersion"],
        serde_json::json!({
            "mass_sd_fraction": 0.1075,
            "cg_sd_m": 0.0,
            "drag_sd_fraction": 0.163,
            "impulse_sd_fraction": 0.0356,
            "burn_time_sd_fraction": 0.092,
            "delay_sd_s": 0.0,
            "wind_sd_fraction": 0.0,
            "wind_from_sd_deg": 0.0,
            "inclination_sd_deg": 1.0,
            "heading_sd_deg": 5.0,
            "deployment_lag_sd_s": 0.0,
            "thrust_tilt_sd_deg": 0.0,
            "thrust_offset_sd_m": 0.0,
            "cg_lateral_sd_m": 0.0,
            "fin_angle_sd_deg": 0.0,
        })
    );
    let ranges = spread["ranges"].as_array().unwrap();
    assert_eq!(ranges.len(), 2);
    let numbers: Vec<&Value> = spread["issues"]
        .as_array()
        .unwrap()
        .iter()
        .map(|issue| &issue["issue"])
        .collect();
    assert_eq!(numbers, [1814, 1815, 1878]);
    let edge = |range: &Value, name: &str| range[name].as_f64().unwrap();
    for (range, (level, held)) in ranges.iter().zip([(0.5, 23), (0.9, 51)]) {
        assert_eq!(range["level"], level);
        assert_eq!(range["logs_held"], held);
        assert_eq!(range["logs"], 60);
    }
    // The 50% range inside the 90% range, the median inside both, and this flight's own apogee
    // inside the wider.
    let median = spread["median_m"].as_f64().unwrap();
    let nominal = document["summary"]["apogee"]["height_above_ground_m"]
        .as_f64()
        .unwrap();
    let (half_json, most_json) = (&ranges[0], &ranges[1]);
    assert!(edge(most_json, "low_m") < edge(half_json, "low_m"));
    assert!(edge(half_json, "low_m") < median && median < edge(half_json, "high_m"));
    assert!(edge(half_json, "high_m") < edge(most_json, "high_m"));
    assert!(edge(most_json, "low_m") < nominal && nominal < edge(most_json, "high_m"));
    assert!(
        document["trust"]
            .as_str()
            .unwrap()
            .contains("such a 90% range held the logged apogee on 51")
    );
    // The text's edges are the document's, each rounded outward: the low edge down, the high
    // edge up, to a tenth of a meter and to a whole foot.
    for (line, range) in [(half, half_json), (most, most_json)] {
        let (low_m, high_m) = (edge(range, "low_m"), edge(range, "high_m"));
        let printed = format!(
            "{:.1} to {:.1} m ({:.0} to {:.0} ft); ",
            (low_m * 10.0).floor() / 10.0,
            (high_m * 10.0).ceil() / 10.0,
            (low_m / FOOT_M).floor(),
            (high_m / FOOT_M).ceil(),
        );
        assert!(line.contains(&printed), "{line}: {printed}");
    }

    // `hpr mc` on the six counted spreads flies the same 1,000 flights: its 5% and 95% apogees
    // are the 90% range's edges to twelve digits, and its median the spread's. Not to the bit:
    // the range's 5% point is 0.5 × (1 − 0.9), a hair under `hpr mc`'s 0.05, and on some
    // machines the two interpolate one unit in the last place apart.
    let mut mc_args = vec!["mc", design.as_str(), "--motor", "H54", "--runs", "1000"];
    mc_args.extend(COUNTED_SPREADS);
    let run = json(&mc_args, 0, "mc.schema.json");
    assert_eq!(run["seed"], 0);
    assert_eq!(run["failed"]["count"], 0);
    assert_eq!(run["dispersion"], spread["dispersion"]);
    for (point, edge) in [("p05", "low_m"), ("p95", "high_m")] {
        let (mc, sim) = (
            run["apogee_m"][point].as_f64().unwrap(),
            most_json[edge].as_f64().unwrap(),
        );
        assert!((sim - mc).abs() <= 1e-12 * mc.abs(), "{edge}: {sim} {mc}");
    }
    assert_eq!(run["apogee_m"]["p50"], spread["median_m"]);
}

/// `--plot` on a whole run draws the apogee's ranges as a band on the altitude panel and words
/// it with each range's count, in the figure's text and its caption; the figure's note says
/// what the ranges were checked against. The data file's sidecar, which holds no ranges, keeps
/// the note without that sentence (decision record ADR-387).
#[test]
fn sim_plots_the_apogees_ranges_as_a_band() {
    let folder = tempfile::tempdir().unwrap();
    let svg = folder.path().join("f.svg").to_string_lossy().into_owned();
    let design = repo_file("validation/fixtures/ork/loft-demo/demo-dual-deploy.ork");
    let output = hpr_whole(&[
        "sim",
        design.as_str(),
        "--motor",
        "H54",
        "--plot",
        svg.as_str(),
        "--json",
    ]);
    assert!(output.status.success(), "{output:?}");
    let document: Value = serde_json::from_slice(&output.stdout).unwrap();
    validate("sim.schema.json", &document);
    let figure = std::fs::read_to_string(&svg).unwrap();
    let parsed = roxmltree::Document::parse(&figure).unwrap();
    let rect = |id: &str| {
        parsed
            .descendants()
            .find(|node| node.attribute("id") == Some(id))
            .unwrap_or_else(|| panic!("{id}"))
    };
    let number = |node: roxmltree::Node<'_, '_>, name: &str| -> f64 {
        node.attribute(name).unwrap().parse().unwrap()
    };
    let (most, half) = (rect("apogee-range-90"), rect("apogee-range-50"));
    assert_eq!(most.parent().unwrap().attribute("id"), Some("altitude"));
    assert_eq!(half.parent().unwrap().attribute("id"), Some("altitude"));
    // The 50% range's band lies inside the 90% range's, and both have some height.
    assert!(number(half, "y") > number(most, "y"));
    assert!(
        number(half, "y") + number(half, "height") < number(most, "y") + number(most, "height")
    );
    assert!(number(half, "height") > 1.0);
    let desc = parsed
        .descendants()
        .find(|node| node.has_tag_name("desc"))
        .and_then(|node| node.text())
        .unwrap();
    assert!(
        desc.contains(
            "Band: the apogee over 1,000 more flights with the mass without motors, the drag, \
             the motors' impulse and burn time and the rail's angles scattered."
        ),
        "{desc}"
    );
    assert!(
        desc.contains(
            "is their 90% range; such a range held the logged apogee on 51 of 60 flights."
        ),
        "{desc}"
    );
    assert!(
        desc.contains("is their 50% range, which held it on 23 of 60."),
        "{desc}"
    );
    // The band's heights are the document's ranges, printed outward to a tenth of a meter.
    let most_json = &document["apogee_spread"]["ranges"][1];
    assert!(
        desc.contains(&format!(
            "The whole band, {:.1} to {:.1}\u{a0}m (",
            (most_json["low_m"].as_f64().unwrap() * 10.0).floor() / 10.0,
            (most_json["high_m"].as_f64().unwrap() * 10.0).ceil() / 10.0
        )),
        "{desc}"
    );
    let words: Vec<&str> = parsed
        .descendants()
        .filter(|node| node.has_tag_name("text"))
        .filter_map(|node| node.text())
        .collect();
    assert!(
        words
            .join(" ")
            .contains("On those 60 flights such a 90% range held the logged apogee on 51"),
        "{figure}"
    );
    let meta: Value = serde_json::from_str(
        &std::fs::read_to_string(document["plot_data"]["meta"].as_str().unwrap()).unwrap(),
    )
    .unwrap();
    assert!(!names_a_range(meta["trust"].as_str().unwrap()), "{meta}");
}

/// Without the scattered flights the readout says so in place of the two lines, with the
/// reason, and names no level: `--no-spread` flies none of them. A rocket that never leaves the
/// pad has no apogee and so no line; its JSON says why. The figure draws no band and says so
/// (`sim_plots_the_flight`).
#[test]
fn sim_says_why_the_apogee_has_no_ranges() {
    let design = repo_file("validation/fixtures/ork/loft-demo/demo-dual-deploy.ork");
    let args = ["sim", design.as_str(), "--motor", "H54", "--no-spread"];
    let output = hpr_whole(&args);
    assert!(output.status.success(), "{output:?}");
    let out = text(&output.stdout);
    assert!(
        out.contains(
            "\napogee's ranges       not given: --no-spread left out the scattered flights they \
             come from\nrail exit speed"
        ),
        "{out}"
    );
    assert!(!out.contains("% range"), "{out}");
    assert!(!out.contains("of 60 flights"), "{out}");
    assert!(!out.contains("The apogee's ranges are from"), "{out}");
    // No range, so none of the ranges' known issues (#1814, #1815, #1878).
    let said = text(&output.stderr);
    assert!(!said.contains("apogee's ranges, issue #"), "{said}");
    let document = json(&args, 0, "sim.schema.json");
    assert_eq!(document["apogee_spread"], Value::Null);
    assert_eq!(
        document["apogee_spread_not_given"],
        "--no-spread left out the scattered flights they come from"
    );
    assert!(!names_a_range(document["trust"].as_str().unwrap()));

    // Valetudo at 60 kg on its K400C never lifts off: no apogee, no line, and the reason in JSON.
    let stock = repo_file("validation/designs/rocketpy-valetudo.json");
    let mut rocket: Value =
        serde_json::from_str(&std::fs::read_to_string(&stock).unwrap()).unwrap();
    assert_eq!(rocket["stages"][0]["overrides"]["mass_kg"], 8.257);
    rocket["stages"][0]["overrides"]["mass_kg"] = 60.0.into();
    let folder = tempfile::tempdir().unwrap();
    let grounded = folder.path().join("grounded.json");
    std::fs::write(&grounded, serde_json::to_string(&rocket).unwrap()).unwrap();
    let path = grounded.to_string_lossy().into_owned();
    let output = hpr_whole(&["sim", &path, "--offline", "--json"]);
    assert!(output.status.success(), "{output:?}");
    let document: Value = serde_json::from_slice(&output.stdout).unwrap();
    validate("sim.schema.json", &document);
    assert_eq!(document["summary"]["apogee"], Value::Null);
    assert_eq!(document["apogee_spread"], Value::Null);
    assert_eq!(
        document["apogee_spread_not_given"],
        "the flight reached no apogee"
    );
    let output = hpr_whole(&["sim", &path, "--offline"]);
    let out = text(&output.stdout);
    assert!(!out.contains("apogee's ranges"), "{out}");
    assert!(!out.contains("% range"), "{out}");
    assert!(!out.contains("\napogee  "), "{out}");
}

/// Valetudo with its mass without motors set to `mass_kg`, in `folder`: heavy enough for its
/// K400C, some of the scattered flights never leave the pad and reach no apogee.
fn heavy_valetudo(folder: &std::path::Path, mass_kg: f64) -> String {
    let stock = repo_file("validation/designs/rocketpy-valetudo.json");
    let mut rocket: Value =
        serde_json::from_str(&std::fs::read_to_string(&stock).unwrap()).unwrap();
    assert_eq!(rocket["stages"][0]["overrides"]["mass_kg"], 8.257);
    rocket["stages"][0]["overrides"]["mass_kg"] = mass_kg.into();
    let heavy = folder.join("heavy.json");
    std::fs::write(&heavy, serde_json::to_string(&rocket).unwrap()).unwrap();
    heavy.to_string_lossy().into_owned()
}

/// A hostile design: Valetudo made 36 kg, so heavy for its K400C that a few in a hundred of the
/// scattered flights never leave the pad. The readout counts them under the ranges and says
/// how they are counted; it never prints the ranges as if all 1,000 flew. The ranges are
/// widened for those flights at each end: around the plain 5% to 95% range of the flights that
/// flew, and the same numbers `hpr mc` gives for the same run as its 5% and 95% "at worst",
/// each flight without an apogee placed past that end.
#[test]
fn sim_counts_the_scattered_flights_that_reached_no_apogee() {
    let folder = tempfile::tempdir().unwrap();
    let path = heavy_valetudo(folder.path(), 36.0);
    let output = hpr_whole(&["sim", &path, "--offline", "--json"]);
    assert!(output.status.success(), "{output:?}");
    let document: Value = serde_json::from_slice(&output.stdout).unwrap();
    validate("sim.schema.json", &document);
    let spread = &document["apogee_spread"];
    let without = spread["without_apogee"].as_u64().unwrap();
    // 27 on the machine this was written on: a few in a hundred, far from none and under the
    // 50 that would leave the 90% range's low edge on a flight with no apogee.
    assert!((5..=45).contains(&without), "{spread:#}");
    assert_eq!(document["apogee_spread_not_given"], Value::Null);
    let most = &spread["ranges"][1];
    let mut mc_args = vec!["mc", path.as_str(), "--offline", "--runs", "1000"];
    mc_args.extend(COUNTED_SPREADS);
    let run = json(&mc_args, 0, "mc.schema.json");
    let apogees = &run["apogee_m"];
    assert_eq!(apogees["count"].as_u64().unwrap(), 1000 - without);
    // Wider than the flown flights' own range at both ends, since some reached no apogee.
    assert!(most["low_m"].as_f64().unwrap() < apogees["p05"].as_f64().unwrap());
    assert!(most["high_m"].as_f64().unwrap() > apogees["p95"].as_f64().unwrap());
    // And `hpr mc`'s own worst case, to twelve digits: the range's 5% point is 0.5 × (1 − 0.9),
    // a hair under `hpr mc`'s 0.05, so the two interpolate a hair apart.
    for (edge, worst) in [
        ("low_m", "p05_counting_missing"),
        ("high_m", "p95_counting_missing"),
    ] {
        let (sim, mc) = (
            most[edge].as_f64().unwrap(),
            apogees[worst]["value"].as_f64().unwrap(),
        );
        assert!((sim - mc).abs() <= 1e-12 * mc.abs(), "{edge}: {sim} {mc}");
    }

    let output = hpr_whole(&["sim", &path, "--offline"]);
    let out = text(&output.stdout);
    let lines: Vec<&str> = out.lines().collect();
    let at = lines
        .iter()
        .position(|line| line.starts_with("apogee, 90% range"))
        .unwrap();
    assert_eq!(
        lines[at + 1],
        format!(
            "apogee's ranges       {without} of the 1000 scattered flights failed or reached no apogee; \
             each is counted beyond both ends of a range, so each end is as far out as those \
             flights could have put it"
        ),
        "{out}"
    );
}

/// Heavier still, 40 kg: about one scattered flight in ten never leaves the pad, more than the
/// 1 in 20 a 90% range can place past its low edge. Neither range is printed, and one line
/// says why with the count; the JSON keeps the run and its count, with no ranges; the figure
/// draws no band and says why, its digits grouped.
#[test]
fn sim_gives_no_ranges_when_too_many_scattered_flights_reach_no_apogee() {
    let folder = tempfile::tempdir().unwrap();
    let path = heavy_valetudo(folder.path(), 40.0);
    let svg = folder.path().join("f.svg").to_string_lossy().into_owned();
    let output = hpr_whole(&["sim", &path, "--offline", "--json", "--plot", &svg]);
    assert!(output.status.success(), "{output:?}");
    let document: Value = serde_json::from_slice(&output.stdout).unwrap();
    validate("sim.schema.json", &document);
    let spread = &document["apogee_spread"];
    let without = spread["without_apogee"].as_u64().unwrap();
    // 99 on the machine this was written on: over 50, far under all.
    assert!((60..=400).contains(&without), "{spread:#}");
    assert_eq!(spread["ranges"], json!([]));
    // No range, so none of the ranges' known issues (#1814, #1815, #1878).
    assert_eq!(spread["issues"], json!([]));
    assert_eq!(spread["runs"], 1000);
    let why = format!(
        "{without} of the 1000 scattered flights failed or reached no apogee, too many to bound both ranges"
    );
    assert_eq!(document["apogee_spread_not_given"], why.as_str());
    assert!(!names_a_range(document["trust"].as_str().unwrap()));
    let figure = std::fs::read_to_string(&svg).unwrap();
    assert!(!figure.contains("apogee-range-"), "{figure}");
    assert!(
        figure.contains(&format!(
            "ranges: {without} of the 1,000 scattered flights failed or reached no apogee, too many to \
             bound both ranges."
        )),
        "{figure}"
    );

    let output = hpr_whole(&["sim", &path, "--offline"]);
    let out = text(&output.stdout);
    assert!(
        out.contains(&format!("\napogee's ranges       not given: {why}\n")),
        "{out}"
    );
    assert!(!out.contains("% range"), "{out}");
    assert!(!out.contains("of 60 flights"), "{out}");
    let said = text(&output.stderr);
    assert!(!said.contains("apogee's ranges, issue #"), "{said}");
}

/// A copy of a design file of the repository in `folder`, changed by `change`, and its path.
fn changed_design(folder: &Path, name: &str, change: impl FnOnce(&mut Value)) -> String {
    let mut rocket: Value =
        serde_json::from_str(&std::fs::read_to_string(repo_file(name)).unwrap()).unwrap();
    change(&mut rocket);
    let path = folder.join("changed.json");
    std::fs::write(&path, serde_json::to_string(&rocket).unwrap()).unwrap();
    path.to_string_lossy().into_owned()
}

/// Every `span_m` in `value` times `scale`: a rocket with shorter fins.
fn scale_spans(value: &mut Value, scale: f64) {
    match value {
        Value::Object(fields) => {
            for (name, field) in fields {
                match field.as_f64() {
                    Some(span_m) if name == "span_m" => *field = (scale * span_m).into(),
                    _ => scale_spans(field, scale),
                }
            }
        }
        Value::Array(items) => items.iter_mut().for_each(|item| scale_spans(item, scale)),
        _ => {}
    }
}

/// A scattered flight that is unstable under power has no apogee to rank, as the flight itself
/// has none when it is: `hpr sim` marks that apogee "not a prediction" and gives it no ranges.
/// The repository's 54 mm rocket with its fins cut to 0.8 of their span is stable as drawn, by a
/// little; the scattered mass makes a few of its 1,000 flights unstable. They are counted beyond
/// both ends of each range and said under them. Cut to 0.74, hundreds are, and no range is given.
/// The counts are those of `hpr mc`'s `unstable_under_power` flag on the same flights.
#[test]
fn sim_ranks_no_scattered_flight_unstable_under_power() {
    let folder = tempfile::tempdir().unwrap();
    for (scale, given) in [(0.8, true), (0.74, false)] {
        let path = changed_design(
            folder.path(),
            "validation/designs/synthetic-54mm-three-fin.json",
            |rocket| scale_spans(rocket, scale),
        );
        let document = json_of(
            &["sim", &path, "--offline"],
            0,
            "sim.schema.json",
            hpr_whole,
        );
        // The flight itself is stable, so nothing about it says its ranges aren't to be had.
        let raised = document["flags"].to_string();
        assert!(!raised.contains("unstable"), "{raised}");
        let spread = &document["apogee_spread"];
        let unstable = spread["unstable"].as_u64().unwrap();
        assert_eq!(spread["without_apogee"], 0);
        assert_eq!(spread["motor_lit_after_apogee"], 0);

        let csv = folder
            .path()
            .join("runs.csv")
            .to_string_lossy()
            .into_owned();
        let mut mc_args = vec!["mc", path.as_str(), "--offline", "--runs", "1000"];
        mc_args.extend(["--export", &csv]);
        mc_args.extend(COUNTED_SPREADS);
        json(&mc_args, 0, "mc.schema.json");
        let table = std::fs::read_to_string(&csv).unwrap();
        let flagged = table
            .lines()
            .filter(|row| row.contains("unstable_under_power"));
        // Cast: a count of flights.
        assert_eq!(unstable, flagged.count() as u64, "{scale}");

        let args = ["sim", &path, "--offline", "--color", "never"];
        let shown = printed_of(&args, hpr_whole(&args)).out;
        if given {
            assert!((1..50).contains(&unstable), "{unstable}");
            assert_eq!(spread["ranges"].as_array().unwrap().len(), 2);
            assert!(
                shown.contains(&format!(
                    "apogee's ranges       {unstable} of the 1000 scattered flights were unstable \
                     under power, so their apogees are not a prediction; each is counted beyond \
                     both ends of a range"
                )),
                "{shown}"
            );
        } else {
            assert!(unstable >= 50, "{unstable}");
            assert_eq!(spread["ranges"], json!([]));
            let why = format!(
                "{unstable} of the 1000 scattered flights were unstable under power, so their \
                 apogees are not a prediction, too many to bound both ranges"
            );
            assert_eq!(document["apogee_spread_not_given"], why.as_str());
            assert!(!shown.contains("% range"), "{shown}");
        }
    }
}

/// An apogee is the first peak, and a motor lit after it can take the rocket higher (#1236). A
/// range of such peaks would leave out the climb after, so those scattered flights are counted
/// beyond both ends too. The repository's two-stage rocket, unparted, its upper motor lit by the
/// clock: at 16 s the flight itself lights it before its apogee, and hundreds of the scattered
/// ones after; at 17.5 s the flight itself lights it after, and no scattered flight is flown.
#[test]
fn sim_ranks_no_apogee_a_motor_lit_after() {
    let folder = tempfile::tempdir().unwrap();
    let lit_at = |time_s: f64| {
        changed_design(
            folder.path(),
            "validation/designs/synthetic-two-stage-75mm-54mm.json",
            |rocket| {
                rocket["configurations"][0]["motors"][1]["ignition"] =
                    json!({"time": {"time_s": time_s}});
            },
        )
    };
    let path = lit_at(16.0);
    let document = json_of(
        &["sim", &path, "--offline"],
        0,
        "sim.schema.json",
        hpr_whole,
    );
    assert_eq!(document["summary"]["late_ignitions"], json!([]));
    let spread = &document["apogee_spread"];
    let late = spread["motor_lit_after_apogee"].as_u64().unwrap();
    assert!((50..950).contains(&late), "{late}");
    assert_eq!(spread["ranges"], json!([]));
    let why = document["apogee_spread_not_given"].as_str().unwrap();
    assert!(
        why.contains("lit a motor after their apogees")
            && why.ends_with("too many to bound both ranges"),
        "{why}"
    );

    let path = lit_at(17.5);
    let document = json_of(
        &["sim", &path, "--offline"],
        0,
        "sim.schema.json",
        hpr_whole,
    );
    assert_eq!(
        document["summary"]["late_ignitions"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    assert_eq!(document["apogee_spread"], Value::Null);
    assert_eq!(
        document["apogee_spread_not_given"],
        "a motor lit after the apogee, so the apogee is the first peak and a range of it would \
         leave out the climb after"
    );
}

/// `--plot` draws the flight: three panels, a numbered marker for each instant with events, each
/// event a row of the table with its time; a `<desc>` giving the summary's apogee, its time and
/// top speed; a fall with no recovery device open is hatched "not a prediction", and a braked one
/// isn't. The JSON names the file and the text says it was written.
#[test]
fn sim_plots_the_flight() {
    let folder = tempfile::tempdir().unwrap();
    let svg = folder.path().join("f.svg").to_string_lossy().into_owned();
    let design = repo_file("validation/fixtures/ork/loft-demo/demo-dual-deploy.ork");
    let args = [
        "sim",
        design.as_str(),
        "--motor",
        "H54",
        "--plot",
        svg.as_str(),
    ];
    let document = json(&args, 0, "sim.schema.json");
    assert_eq!(document["plot"], svg.as_str());
    // The figure's data beside it, a CSV of the points it draws, with its sidecar (#382).
    let data = folder
        .path()
        .join("f.plot.csv")
        .to_string_lossy()
        .into_owned();
    let meta = folder
        .path()
        .join("f.plot.meta.json")
        .to_string_lossy()
        .into_owned();
    assert_eq!(document["plot_data"]["path"], data.as_str());
    assert_eq!(document["plot_data"]["meta"], meta.as_str());
    let text = std::fs::read_to_string(&data).unwrap();
    let mut lines = text.split("\r\n");
    assert_eq!(
        lines.next(),
        Some(
            "time [s],altitude [m AGL],speed [m/s],vertical speed [m/s],acceleration [m/s^2],\
             vertical acceleration [m/s^2]"
        )
    );
    let rows: Vec<Vec<f64>> = lines
        .filter(|line| !line.is_empty())
        .map(|line| line.split(',').map(|cell| cell.parse().unwrap()).collect())
        .collect();
    assert_eq!(
        rows.len() as u64,
        document["plot_data"]["rows"].as_u64().unwrap()
    );
    assert!(rows.iter().all(|row| row.len() == 6));
    assert!(rows.windows(2).all(|pair| pair[0][0] <= pair[1][0]));
    // Its highest altitude is the summary's apogee.
    let highest = rows.iter().map(|row| row[1]).fold(f64::MIN, f64::max);
    assert_eq!(
        highest,
        document["summary"]["apogee"]["height_above_ground_m"]
            .as_f64()
            .unwrap()
    );
    let sidecar: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&meta).unwrap()).unwrap();
    assert_eq!(sidecar["file"], "f.plot.csv");
    assert_eq!(sidecar["kind"], "simulated");
    assert_eq!(sidecar["rows"], document["plot_data"]["rows"]);
    let figure = std::fs::read_to_string(&svg).unwrap();
    let parsed = roxmltree::Document::parse(&figure).unwrap();
    let ids: Vec<&str> = parsed
        .descendants()
        .filter_map(|node| node.attribute("id"))
        .collect();
    for id in ["altitude", "speed", "acceleration"] {
        assert!(ids.contains(&id), "{id}: {ids:?}");
    }
    // One marker for each instant with events.
    let mut instants: Vec<f64> = document["events"]
        .as_array()
        .unwrap()
        .iter()
        .map(|event| event["time_s"].as_f64().unwrap())
        .collect();
    instants.dedup();
    let markers = ids.iter().filter(|id| id.starts_with("event-")).count();
    assert_eq!(markers, instants.len(), "{ids:?}");
    assert_eq!(markers, 6);
    // The table's rows, one per event, each a line of five cells: number, time, altitude in
    // meters and in feet, name.
    let table = parsed
        .descendants()
        .find(|node| node.attribute("id") == Some("events"))
        .unwrap();
    let mut rows: Vec<(String, Vec<&str>)> = Vec::new();
    for cell in table.children().filter(|node| node.has_tag_name("text")) {
        let y = cell.attribute("y").unwrap().to_owned();
        let text = cell.text().unwrap_or_default();
        match rows.last_mut() {
            Some((last, cells)) if *last == y => cells.push(text),
            _ => rows.push((y, vec![text])),
        }
    }
    let rows: Vec<Vec<&str>> = rows
        .into_iter()
        .map(|(_, cells)| cells)
        .filter(|cells| cells.len() == 5 && cells[0] != "NUMBER")
        .collect();
    assert_eq!(rows.len(), document["events"].as_array().unwrap().len());
    for named in [
        "apogee",
        "charge for `Drogue parachute`",
        "`Drogue parachute` opens",
    ] {
        assert!(
            rows.contains(&vec!["4", "9.07", "320.8", "1,052", named]),
            "{named}: {rows:?}"
        );
    }
    // The summary, as the JSON's figures give it.
    let summary = &document["summary"];
    let desc = parsed
        .descendants()
        .find(|node| node.has_tag_name("desc"))
        .and_then(|node| node.text())
        .unwrap();
    // Whole feet, grouped in threes from four digits as the figure's numbers are.
    let grouped = |value: f64| {
        let digits = format!("{value:.0}");
        match digits.len() {
            4..=6 => format!(
                "{},{}",
                &digits[..digits.len() - 3],
                &digits[digits.len() - 3..]
            ),
            _ => digits,
        }
    };
    let apogee_m = summary["apogee"]["height_above_ground_m"].as_f64().unwrap();
    let top_m_s = summary["max_speed_m_s"]["value"].as_f64().unwrap();
    // The figure rounds a top speed up: one that reads low flatters a fin's flutter margin.
    assert_eq!(
        desc,
        format!(
            "Apogee {apogee_m:.1}\u{a0}m ({}\u{a0}ft) above the launch site at {:.2}\u{a0}s; top \
             speed {:.1}\u{a0}m/s ({}\u{a0}ft/s) at {:.2}\u{a0}s. No band for the apogee's \
             ranges: --no-spread left out the scattered flights they come from.",
            grouped(apogee_m / FOOT_M),
            summary["apogee"]["time_s"].as_f64().unwrap(),
            (top_m_s * 10.0).ceil() / 10.0,
            grouped((top_m_s / FOOT_M).ceil()),
            summary["max_speed_m_s"]["time_s"].as_f64().unwrap(),
        )
    );
    assert!(!figure.contains("not a prediction"));
    let output = hpr(&args);
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains(&format!(
        "wrote {svg} (altitude, speed and acceleration against time)\nwrote {data} (the \
         figure's data, {} rows)\nwrote {meta} (the program that wrote {data})\n",
        document["plot_data"]["rows"]
    )));

    // With --export too, both files are written, and the recording keeps the rows it keeps
    // alone: the figure's observer adds none to it.
    let csv = folder.path().join("f.csv").to_string_lossy().into_owned();
    let alone = json(
        &[
            "sim",
            design.as_str(),
            "--motor",
            "H54",
            "--export",
            csv.as_str(),
        ],
        0,
        "sim.schema.json",
    );
    std::fs::remove_file(&svg).unwrap();
    let both = json(
        &[
            "sim",
            design.as_str(),
            "--motor",
            "H54",
            "--export",
            csv.as_str(),
            "--plot",
            svg.as_str(),
        ],
        0,
        "sim.schema.json",
    );
    assert_eq!(both["exports"][0]["rows"], alone["exports"][0]["rows"]);
    assert_eq!(both["summary"], alone["summary"]);
    assert_eq!(std::fs::read_to_string(&svg).unwrap(), figure);

    // With no recovery device, the fall from apogee is shaded.
    let probe = repo_file(PROBE);
    json(
        &[
            "sim",
            probe.as_str(),
            "--motor",
            "H54",
            "--plot",
            svg.as_str(),
        ],
        0,
        "sim.schema.json",
    );
    let figure = std::fs::read_to_string(&svg).unwrap();
    assert_eq!(figure.matches(">not a prediction<").count(), 1, "{figure}");
    assert!(
        figure.contains("Hatched, 11.03\u{a0}s to 29.24\u{a0}s:"),
        "{figure}"
    );
}

/// The guide's launch section says the example rocket climbs about 8% higher from a 1,400 m site
/// than from sea level, and that 45° N moves its apogee by less than 0.2%.
#[test]
fn the_guides_launch_figures_hold() {
    let probe = repo_file(PROBE);
    let apogee = |extra: &[&str]| {
        let mut args = vec!["sim", probe.as_str(), "--motor", "H54"];
        args.extend(extra);
        json(&args, 0, "sim.schema.json")["summary"]["apogee"]["height_above_ground_m"]
            .as_f64()
            .unwrap()
    };
    let sea = apogee(&[]);
    let high = apogee(&["--elevation", "1400"]) / sea - 1.0;
    assert!((0.075..0.085).contains(&high), "{high}");
    let north = apogee(&["--latitude", "45"]) / sea - 1.0;
    assert!(north.abs() < 0.002, "{north}");

    // The second example, from Spaceport America on a leaning rail in a wind, climbs about 4%
    // higher, the wind costing more than the lean.
    let site = [
        "--latitude",
        "32.99",
        "--longitude",
        "-106.97",
        "--elevation",
        "1400",
        "--rail-length",
        "3",
    ];
    let lean = ["--inclination", "85", "--heading", "270"];
    let wind = ["--wind", "5", "--wind-from", "270"];
    let spaceport = apogee(&[&site[..], &lean, &wind].concat()) / sea - 1.0;
    assert!((0.035..0.045).contains(&spaceport), "{spaceport}");
    let calm = apogee(&[&site[..], &lean].concat());
    let upright = apogee(&[&site[..], &wind].concat());
    let vertical = apogee(&site);
    assert!(
        vertical - upright > vertical - calm,
        "{vertical} {upright} {calm}"
    );
}

/// A bundled `.rse` curve and a `.eng` one.
const RSE_CURVE: &str = "curves/5f923edb1bca5800041716ab.rse";
/// A bundled `.rse` curve whose maker is one word, which a `.eng` header keeps as it is.
const RSE_ONE_WORD_MAKER: &str = "curves/5f4294d20002e90000000719.rse";
const ENG_CURVE: &str = "curves/5f4294d20002e90000000724.eng";

/// `hpr convert` round-trips a `.eng` file through `.rse`, and a `.rse` file through `.eng`: the
/// motors come back as they were, and the second file of each trip is the first's, byte for byte.
#[test]
fn convert_round_trips_eng_and_rse() {
    use hpr::hpr_motor::{eng, rse};
    let dir = tempfile::tempdir().unwrap();
    let path = |name: &str| dir.path().join(name).to_string_lossy().into_owned();
    let read = |name: &str| std::fs::read_to_string(dir.path().join(name)).unwrap();

    // .eng → .rse → .eng: every value of every entry, bit for bit.
    let original = eng::parse(&std::fs::read_to_string(curve_file(ENG_CURVE)).unwrap())
        .unwrap()
        .value;
    let there = json(
        &["convert", &curve_file(ENG_CURVE), &path("a.rse")],
        0,
        "convert.schema.json",
    );
    assert_eq!(there["output"]["format"], "rse");
    assert_eq!(there["motors"], serde_json::json!(["131-G84-GR-10A"]));
    assert_eq!(there["warnings"], Value::Array(Vec::new()));
    let back = json(
        &["convert", &path("a.rse"), &path("b.eng")],
        0,
        "convert.schema.json",
    );
    assert_eq!(eng::parse(&read("b.eng")).unwrap().value, original);
    // What `.eng` has no place for is said, and only that.
    let [warning] = &back["warnings"].as_array().unwrap()[..] else {
        panic!("{back:#}");
    };
    assert_eq!(warning["kind"], "dropped");
    assert!(
        warning["message"]
            .as_str()
            .unwrap()
            .starts_with("Type, auto-calc-mass, auto-calc-cg, avgThrust, peakThrust, Itot, burn-time, massFrac, Isp, m, cg were left out:"),
        "{warning:#}"
    );
    // Converted again, the file is the same, byte for byte.
    streams(&["convert", &path("b.eng"), &path("c.rse")]);
    assert_eq!(read("c.rse"), read("a.rse"));

    // .rse → .eng → .rse: the code, maker, casing, masses, delays and points.
    let original = rse::parse(&std::fs::read_to_string(curve_file(RSE_ONE_WORD_MAKER)).unwrap())
        .unwrap()
        .value;
    streams(&["convert", &curve_file(RSE_ONE_WORD_MAKER), &path("d.eng")]);
    streams(&["convert", &path("d.eng"), &path("e.rse")]);
    let back = rse::parse(&read("e.rse")).unwrap().value;
    assert_eq!(back.engines.len(), original.engines.len());
    for (a, b) in original.engines.iter().zip(&back.engines) {
        assert_eq!(
            (&a.code, &a.manufacturer, &a.delays),
            (&b.code, &b.manufacturer, &b.delays)
        );
        for (x, y) in [
            (a.diameter_mm, b.diameter_mm),
            (a.length_mm, b.length_mm),
            (a.initial_mass_g, b.initial_mass_g),
            (a.propellant_mass_g, b.propellant_mass_g),
        ] {
            assert_eq!(x.to_bits(), y.to_bits());
        }
        let points = |e: &hpr::hpr_motor::rse::RseEngine| -> Vec<(u64, u64)> {
            e.points
                .iter()
                .map(|p| (p.time_s.to_bits(), p.thrust_n.to_bits()))
                .collect()
        };
        assert_eq!(points(a), points(b));
    }
    streams(&["convert", &path("e.rse"), &path("f.eng")]);
    assert_eq!(read("f.eng"), read("d.eng"));
}

/// No bundled motor's size or masses disagree with its own default curve file's header (#295), so
/// writing any of them with a curve file, by its selector, as either format warns of none: a header's kilograms that differ from the
/// catalog's grams only by the conversion's last bits are the same figure.
#[test]
fn convert_warns_of_no_disagreement_for_any_bundled_motor() {
    let dir = tempfile::tempdir().unwrap();
    let catalog = hpr::hpr_motor::catalog::Catalog::bundled().unwrap();
    assert_eq!(catalog.motors.len(), 1004);
    // Every motor with a curve file; one with none has nothing to write.
    let convert = in_process("convert.schema.json");
    let mut written = 0;
    for motor in catalog
        .motors
        .iter()
        .filter(|m| m.default_curve().is_some())
    {
        let selector = catalog.selector(motor);
        for extension in ["eng", "rse"] {
            let out = dir.path().join(format!("m.{extension}"));
            let document = convert(&["convert", &selector, &out.to_string_lossy()], 0);
            let disagreements: Vec<_> = document["warnings"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|warning| warning.to_string().contains("its curve file gives"))
                .collect();
            assert!(
                disagreements.is_empty(),
                "{selector} as .{extension}: {disagreements:?}",
            );
        }
        written += 1;
    }
    assert_eq!(written, 924);
}

/// A catalog motor is written from its bundled curve, and the same format in and out rewrites the
/// file in hpr's layout.
#[test]
fn convert_writes_a_catalog_motor_and_rewrites_a_file() {
    let dir = tempfile::tempdir().unwrap();
    let path = |name: &str| dir.path().join(name).to_string_lossy().into_owned();
    let document = json(
        &["convert", "H170M", &path("h.eng")],
        0,
        "convert.schema.json",
    );
    assert_eq!(document["input"]["kind"], "catalog");
    assert_eq!(document["input"]["format"], "rse");
    assert_eq!(document["motors"], serde_json::json!(["H170M"]));
    let flown =
        hpr::Motor::from_eng(&std::fs::read_to_string(dir.path().join("h.eng")).unwrap()).unwrap();
    let catalog = hpr::Motor::from_catalog("H170M").unwrap();
    // The curve the catalog flies, point for point, and its size and masses, which the catalog
    // gives in grams and the file in kilograms, to the last bit or so.
    assert_eq!(flown.solid_motor().curve(), catalog.solid_motor().curve());
    assert_eq!(
        (flown.diameter_m(), flown.length_m()),
        (catalog.diameter_m(), catalog.length_m())
    );
    let close = |a: f64, b: f64| (a - b).abs() <= 4.0 * f64::EPSILON * b.abs();
    let (a, b) = (flown.solid_motor(), catalog.solid_motor());
    assert!(close(
        a.propellant_initial_mass_kg(),
        b.propellant_initial_mass_kg()
    ));
    assert!(close(a.dry().mass_kg, b.dry().mass_kg));
    // Since issue #295 the bundled catalog's size and masses are its curve files' headers', so no
    // catalog motor's header disagrees with it any more: the 26E31-15A, whose header's 0.0169 kg
    // of propellant ThrustCurve.org's record gave as 0.0111 kg, is written as its file gives it,
    // with no warning. (`convert.rs`'s unit tests hold what is written when they differ.)
    let document = json(
        &["convert", "26E31-15A", &path("e.eng")],
        0,
        "convert.schema.json",
    );
    assert_eq!(document["warnings"], serde_json::json!([]));
    let written =
        hpr::Motor::from_eng(&std::fs::read_to_string(dir.path().join("e.eng")).unwrap()).unwrap();
    let catalog = hpr::Motor::from_catalog("26E31-15A").unwrap();
    assert!(close(
        written.solid_motor().propellant_initial_mass_kg(),
        catalog.solid_motor().propellant_initial_mass_kg()
    ));
    assert!(close(
        written.solid_motor().propellant_initial_mass_kg(),
        0.0169
    ));
    // A header that is already the mass hpr flies (`g × 1e-3`) keeps its digits, with no warning.
    let document = json(
        &["convert", "411I175-14A", &path("i.eng")],
        0,
        "convert.schema.json",
    );
    assert_eq!(document["warnings"], serde_json::json!([]));
    let header = std::fs::read_to_string(dir.path().join("i.eng")).unwrap();
    assert!(
        header
            .lines()
            .any(|line| line.split_whitespace().nth(4) == Some("0.22890000000000002")),
        "{header}"
    );
    assert_eq!(0.228_900_000_000_000_02, 228.9 * 1e-3);
    // A catalog motor whose default file is a `.rse` keeps its file's masses and the figures its
    // header gives (#295): the G53FJ's RockSim file gives 147 g loaded and a mass fraction of
    // 40.82%, which working it out again from the masses (60 g / 147 g) would not give.
    let catalog = Catalog::bundled().unwrap();
    let [g53] = &catalog.find("G53FJ").collect::<Vec<_>>()[..] else {
        panic!("one G53FJ");
    };
    assert!(g53.default_curve().unwrap().file.ends_with(".rse"));
    let document = json(
        &["convert", "G53FJ", &path("g.rse")],
        0,
        "convert.schema.json",
    );
    assert_eq!(document["input"]["format"], "rse");
    assert_eq!(document["warnings"], serde_json::json!([]));
    let written =
        hpr::hpr_motor::rse::parse(&std::fs::read_to_string(dir.path().join("g.rse")).unwrap())
            .unwrap()
            .value;
    let engine = &written.engines[0];
    assert_eq!(engine.initial_mass_g, 147.0);
    assert_eq!(engine.mass_fraction_pct, Some(40.82));
    assert_ne!(60.0 / 147.0 * 100.0, 40.82);
    let text = text_ok(&["convert", &curve_file(ENG_CURVE), &path("same.eng")]);
    assert_eq!(
        text,
        "read   5f4294d20002e90000000724.eng\nwrote  same.eng: 131-G84-GR-10A\n"
    );
}

/// What `hpr convert` changes and what it leaves: `--delays` fills only the engines without
/// delays, a hybrid is refused as a hybrid, and a `.eng` maker of several words is joined.
#[test]
fn convert_fills_only_what_a_file_lacks() {
    let dir = tempfile::tempdir().unwrap();
    let path = |name: &str| dir.path().join(name).to_string_lossy().into_owned();
    let engine = |code: &str, extra: &str| {
        format!(
            "<engine mfg=\"M\" code=\"{code}\" dia=\"29\" len=\"100\" initWt=\"80\" \
             propWt=\"40\"{extra}><data><eng-data t=\"0\" f=\"0\"/><eng-data t=\"0.5\" \
             f=\"20\"/><eng-data t=\"1\" f=\"0\"/></data></engine>"
        )
    };
    let file = |engines: &[String]| {
        format!(
            "<engine-database><engine-list>{}</engine-list></engine-database>\n",
            engines.concat()
        )
    };
    std::fs::write(
        dir.path().join("two.rse"),
        file(&[engine("X1", " delays=\"4,6\""), engine("X1", "")]),
    )
    .unwrap();
    text_ok(&[
        "convert",
        &path("two.rse"),
        &path("two.eng"),
        "--delays",
        "P",
    ]);
    let delays: Vec<String> = std::fs::read_to_string(dir.path().join("two.eng"))
        .unwrap()
        .lines()
        .filter(|line| line.starts_with("X1 "))
        .map(|line| line.split_whitespace().nth(3).unwrap().to_owned())
        .collect();
    assert_eq!(delays, ["4-6", "P"]);
    std::fs::write(
        dir.path().join("hybrid.rse"),
        file(&[engine("X2", " Type=\"hybrid\"")]),
    )
    .unwrap();
    let document = json_error(
        &["convert", &path("hybrid.rse"), &path("hybrid.eng")],
        1,
        "input",
    );
    let message = document["error"]["message"].as_str().unwrap();
    assert!(message.contains("X2 is a hybrid"), "{message}");
    std::fs::write(
        dir.path().join("maker.eng"),
        "X3 29 100 P 0.04 0.08 Some Maker\n 0.5 20\n 1 0\n",
    )
    .unwrap();
    let document = json(
        &["convert", &path("maker.eng"), &path("joined.eng")],
        0,
        "convert.schema.json",
    );
    let said: Vec<&str> = document["warnings"]
        .as_array()
        .unwrap()
        .iter()
        .map(|warning| warning["message"].as_str().unwrap())
        .collect();
    assert!(
        said.contains(&"a .eng maker is one word, so \"Some Maker\" is written \"Some_Maker\""),
        "{said:?}"
    );
    let header = std::fs::read_to_string(dir.path().join("joined.eng")).unwrap();
    assert!(
        header.starts_with(&format!(
            "; {}\nX3 29 100 P 0.04 0.08 Some_Maker\n",
            hpr::hpr_core::tool::stamp()
        )),
        "{header}"
    );
}

/// What `hpr convert` refuses: an output that isn't a motor file, the input itself, a missing
/// folder, a name that isn't a file or a catalog motor, `--delays` where it can't be used, and a
/// `.rse` motor without delays written as `.eng` until `--delays` gives them.
#[test]
fn convert_refuses_what_it_cant_write() {
    let dir = tempfile::tempdir().unwrap();
    let path = |name: &str| dir.path().join(name).to_string_lossy().into_owned();
    let refused = |args: &[&str], says: &str| {
        let message = said(&json_error(args, 1, "input"));
        assert!(message.contains(says), "{args:?}: {message}");
    };
    // A copy: were the check to fail, the bundled curve would be written over.
    let eng = path("in.eng");
    std::fs::copy(curve_file(ENG_CURVE), &eng).unwrap();
    refused(
        &["convert", &eng, &path("out.txt")],
        "writes a .eng or .rse file for motors",
    );
    refused(
        &["convert", &eng, &eng],
        "that is the file hpr convert reads",
    );
    refused(
        &["convert", "I175", &path("out.rse")],
        "I175 names 2 catalog motors: ",
    );
    for delays in ["abc", "6 10", "6-x", ""] {
        refused(
            &["convert", &eng, &path("out.rse"), "--delays", delays],
            "not a list of delays",
        );
    }
    std::fs::write(
        dir.path().join("latin1.eng"),
        b"; caf\xe9\nX 1 2 P 0.1 0.2 M\n 1 1\n",
    )
    .unwrap();
    refused(
        &["convert", &path("latin1.eng"), &path("out.rse")],
        "not a text file in UTF-8",
    );
    refused(
        &["convert", &eng, &path("missing/out.rse")],
        "there is no folder",
    );
    refused(
        &["convert", "no-such-motor", &path("out.rse")],
        "neither a .eng or .rse file nor a motor in the bundled catalog",
    );
    refused(
        &["convert", &eng, &path("out.rse"), "--delays", "P"],
        "no motor this conversion writes needs them",
    );
    let rse = std::fs::read_to_string(curve_file(RSE_CURVE)).unwrap();
    let start = rse.find(" delays=\"").unwrap();
    let end = start + 1 + rse[start + 1..].find('"').unwrap();
    let end = end + 1 + rse[end + 1..].find('"').unwrap();
    let undelayed = format!("{}{}", &rse[..start], &rse[end + 1..]);
    std::fs::write(dir.path().join("undelayed.rse"), undelayed).unwrap();
    refused(
        &["convert", &path("undelayed.rse"), &path("out.eng")],
        "F15 give(s) no delays, and a .eng header must\nhelp: give them with --delays",
    );
    json(
        &[
            "convert",
            &path("undelayed.rse"),
            &path("out.eng"),
            "--delays",
            "P",
        ],
        0,
        "convert.schema.json",
    );
    assert!(
        std::fs::read_to_string(dir.path().join("out.eng"))
            .unwrap()
            .lines()
            .any(|line| line.starts_with("F15 ") && line.split_whitespace().nth(3) == Some("P"))
    );
    // An existing file is replaced.
    std::fs::write(dir.path().join("old.rse"), "not a motor").unwrap();
    text_ok(&["convert", &eng, &path("old.rse")]);
    let replaced = std::fs::read_to_string(dir.path().join("old.rse")).unwrap();
    assert!(
        replaced.contains("<engine-database>") && !replaced.contains("not a motor"),
        "{replaced}"
    );
}

/// The invented log `hpr_flightdata`'s tests write, in PerfectFlite's `.pf2`.
const SYNTHETIC_LOG: &str = "validation/fixtures/logs/synthetic-pnut.pf2";

/// `hpr analyze --temperature` corrects the apogee height, the top speed and the mean descent
/// rate for the day's air as the library does, each with its own interval (#1055, #1061): on a
/// warm day above the log's readings, the flattering side they leave. A log with no pressure or
/// altitude above sea level needs `--pressure`; `--pressure` alone is a usage error; without
/// `--temperature` nothing is added.
#[test]
fn analyze_corrects_the_readings_for_the_days_air_given() {
    use hpr::hpr_flightdata::{perfectflite, readings};

    let log =
        perfectflite::read(&std::fs::read_to_string(root().join(SYNTHETIC_LOG)).unwrap()).unwrap();
    let read = readings::read(&log);
    let air = readings::known_air(
        &read,
        readings::GivenAir {
            pad_temperature_k: 27.0 + 273.15,
            pad_pressure_pa: Some(98_000.0),
        },
    )
    .unwrap();
    let log_path = root().join(SYNTHETIC_LOG);
    let path = log_path.to_str().unwrap();
    let args = ["analyze", path, "--temperature", "27", "--pressure", "980"];
    let document = json(&args, 0, "analyze.schema.json");
    let known = &document["known_air"];
    assert_eq!(known["pad_altitude_from"], "given_pressure");
    assert_eq!(known["factor"], air.factor);
    assert_eq!(known["offset_k"], air.offset_k);
    let apogee = read.apogee.value().unwrap();
    let speed = read.max_speed.value().unwrap();
    let landing = read.landing.value().unwrap();
    for (key, corrected, reading) in [
        ("apogee_height_m", air.apogee_height_m, apogee.height_m),
        ("top_speed_m_s", air.top_speed_m_s, speed.speed_m_s),
        (
            "descent_rate_m_s",
            air.descent_rate_m_s,
            landing.mean_descent_rate_m_s,
        ),
    ] {
        let (value, interval) = corrected.value_and_interval().unwrap();
        assert_eq!(known[key]["status"], "read", "{key}");
        assert_eq!(known[key]["value"], value, "{key}");
        assert_eq!(known[key]["interval"]["low"], interval.low, "{key}");
        assert_eq!(known[key]["interval"]["high"], interval.high, "{key}");
        assert!(value > reading, "{key}: {value} from {reading}");
    }
    let printed = streams(&args);
    let shown = &printed.out;
    assert!(
        shown.contains("with the day's air: the pad at 27.0 °C"),
        "{shown}"
    );
    assert!(!shown.contains("less sure than 90%"), "{shown}");
    // The corrected readings' known issues (ADR-414, M10.2b9), each a warning naming it and
    // held in the JSON as the library gives them: a warm day's four, not the cold day's #1888.
    let issues = |document: &serde_json::Value| -> Vec<u64> {
        document["known_air"]["issues"]
            .as_array()
            .unwrap()
            .iter()
            .map(|issue| issue["issue"].as_u64().unwrap())
            .collect()
    };
    let wanted: Vec<u64> = air.issues().iter().map(|i| u64::from(i.number())).collect();
    assert_eq!(issues(&document), [1782, 1788, 1790, 1805]);
    assert_eq!(issues(&document), wanted);
    for issue in air.issues() {
        let entry = &document["known_air"]["issues"]
            .as_array()
            .unwrap()
            .iter()
            .find(|entry| entry["issue"] == issue.number())
            .unwrap();
        assert_eq!(entry["message"], issue.message());
        assert_eq!(entry["url"], issue.url());
        assert!(
            printed
                .err
                .contains(&format!("warning: day's air, {}", issue.message())),
            "{}",
            printed.err
        );
    }
    assert!(!printed.err.contains("#1888"), "{}", printed.err);
    assert!(
        printed.err.ends_with(
            "help: issues: https://github.com/nrdptel/fusionspace-eridanus/issues/<number>\n"
        ),
        "{}",
        printed.err
    );
    // A day 13 K under standard may be one colder than the 15 K the intervals are fitted on,
    // the thermometer being off by up to 2.1 K: #1888 joins them.
    let cold_args = ["analyze", path, "--temperature", "0", "--pressure", "980"];
    let cold = json(&cold_args, 0, "analyze.schema.json");
    let offset = cold["known_air"]["offset_k"].as_f64().unwrap();
    assert!((-15.0..-12.9).contains(&offset), "{offset}");
    assert_eq!(issues(&cold), [1782, 1788, 1790, 1805, 1888]);
    assert!(
        streams(&cold_args)
            .err
            .contains("warning: day's air, issue #1888: "),
        "cold day"
    );
    // A day 11 K under standard is in the cold band and inside the days fitted: its interval
    // takes the band's 95/95 low share, and no cold-day issue warns (#1786, ADR-416).
    let fitted_args = ["analyze", path, "--temperature", "2", "--pressure", "980"];
    let fitted = json(&fitted_args, 0, "analyze.schema.json");
    let offset = fitted["known_air"]["offset_k"].as_f64().unwrap();
    assert!((-12.9..-10.0).contains(&offset), "{offset}");
    assert_eq!(issues(&fitted), [1782, 1788, 1790, 1805]);
    assert!(!streams(&fitted_args).err.contains("#1888"), "fitted day");
    // 45 °C is past the 15 K the intervals were fitted on.
    // Past 15 K the note is on standard output, so `streams` can't take it: the exit is held here.
    let ran_ok = |args: &[&str]| -> (String, String) {
        let output = hpr(args);
        assert_eq!(output.status.code(), Some(0), "{args:?}: {output:?}");
        (text(&output.stdout), text(&output.stderr))
    };
    let (hot, _) = ran_ok(&["analyze", path, "--temperature", "45", "--pressure", "980"]);
    assert!(hot.contains("less sure than 90%"), "{hot}");

    let plain = json(&["analyze", path], 0, "analyze.schema.json");
    assert!(plain["known_air"].is_null());
    // Without the day's air, nothing is corrected and no day's-air issue warns: the error
    // stream holds the smoother's alone.
    assert!(!analyzed(&["analyze", path], &[725, 958, 981, 1041]).contains("issue #"));
    let refused = json_error(&["analyze", path, "--temperature", "32"], 1, "input");
    assert!(said(&refused).contains("--pressure"), "{}", said(&refused));
    json_error(&["analyze", path, "--pressure", "980"], 2, "usage");
    // The range's own ends are taken: −100 °C isn't refused for rounding under 173.15 K.
    let (coldest, coldest_err) = ran_ok(&[
        "analyze",
        path,
        "--temperature",
        "-100",
        "--pressure",
        "980",
    ]);
    assert!(
        coldest.contains("with the day's air: the pad at -100.0 °C"),
        "{coldest}"
    );
    assert!(
        coldest_err.contains("warning: day's air, issue #1888: "),
        "{coldest_err}"
    );
    // A value out of range is refused in the units it was typed in, and a hostile one prints short.
    for (temperature, pressure, echoed) in [
        ("1e300", "980", "--temperature 1.000e300 °C"),
        ("-300", "980", "--temperature -300 °C"),
        ("20", "NaN", "--pressure NaN hPa"),
        ("20", "1e300", "--pressure 1.000e300 hPa"),
    ] {
        let refused = json_error(
            &[
                "analyze",
                path,
                "--temperature",
                temperature,
                "--pressure",
                pressure,
            ],
            1,
            "input",
        );
        let message = said(&refused);
        assert!(message.contains(echoed), "{message}");
        assert!(message.len() < 200, "{message}");
    }
}

/// A main withheld in the log for landing faster than its mean is the log's alone: `hpr compare` gives the
/// simulation its own words, where one line for both would say its canopy may have failed too.
#[test]
fn compare_keeps_a_logs_failed_canopy_off_the_simulation() {
    let log = repo_file("validation/fixtures/logs/readings/lands-faster.csv");
    let design = repo_file("validation/fixtures/ork/guides/level-1.ork");
    let printed = streams(&["compare", &log, &design]).out;
    let said: Vec<&str> = printed
        .lines()
        .filter(|line| line.contains("A canopy may have failed"))
        .collect();
    assert!(!said.is_empty(), "{printed}");
    for line in said {
        assert!(line.trim_start().starts_with("logged "), "{line}");
    }
}

/// A hot day's air widens what the readings' bounds allow, wherever the readings are printed: on
/// two logs side by side, in `hpr compare` and in `hpr fit`, as in `hpr analyze` on one. The
/// invented log at 97 °F (309.26 K) on a field 3,900 ft (1,188.7 m) up is 28.9 K over the standard
/// atmosphere's 280.42 K there. Over the 277.9 K at its apogee, 390 m up, that is 10.4% (the
/// hypsometric equation), where the bounds hold 6.9%. Before, only one log's readings said so, and
/// the rest printed the same bound with nothing beside it.
#[test]
fn the_days_air_is_said_wherever_a_logs_readings_are() {
    let folder = tempfile::tempdir().unwrap();
    let mild = std::fs::read_to_string(root().join(SYNTHETIC_LOG)).unwrap();
    let hot = mild
        .replace("Ground Elevation: 600' MSL", "Ground Elevation: 3900' MSL")
        .replace(", 70.00, 4.20", ", 97.00, 4.20");
    assert!(hot.contains("3900' MSL") && !hot.contains(" 70.00,"));
    let write = |name: &str, log: &str| {
        let path = folder.path().join(name);
        std::fs::write(&path, log).unwrap();
        path.to_str().unwrap().to_owned()
    };
    let (hot, again, mild) = (
        write("hot.pf2", &hot),
        write("again.pf2", &hot),
        write("mild.pf2", &mild),
    );
    let (hot, again, mild) = (hot.as_str(), again.as_str(), mild.as_str());
    let design = repo_file("validation/fixtures/ork/guides/level-1.ork");
    let design = design.as_str();
    let said = "column reads 309.3 K at the pad, 28.9 K over standard at 1188.7 m (3900 ft)";
    let reach = "the true heights, speeds and descent rates up to 10.4% above the barometer's \
                 readings, where their bounds allow 6.9%";
    // Once for each log it holds for, whichever command prints the readings.
    for (args, times) in [
        (vec!["analyze", hot, again], 2),
        (vec!["analyze", hot, mild], 1),
        (vec!["compare", hot, design], 1),
        (vec!["fit", hot, design], 1),
        (vec!["analyze", mild, mild], 0),
        (vec!["compare", mild, design], 0),
    ] {
        let printed = streams(&args);
        let both = format!("{}{}", printed.out, printed.err);
        assert_eq!(both.matches(said).count(), times, "{args:?}: {both}");
        assert_eq!(both.matches(reach).count(), times, "{args:?}: {both}");
    }
    // One log alone says it above its readings, and sizes it beside each.
    let alone = streams(&["analyze", hot]).out;
    assert_eq!(alone.matches(said).count(), 1, "{alone}");
    assert!(
        alone.contains("10.4%, where the bound allows 6.9%"),
        "{alone}"
    );
}

/// `hpr analyze --pressure` refuses a pressure reduced to sea level given for a log that states
/// a ground elevation of 1,200 m, saying why and what to give; it doesn't warn and go on. The
/// station's own pressure at that field is taken, with no warning of the pressure (#1787).
#[test]
fn analyze_refuses_a_sea_level_pressure_given_for_a_high_field() {
    let folder = tempfile::tempdir().unwrap();
    let high_field = std::fs::read_to_string(root().join(SYNTHETIC_LOG))
        .unwrap()
        .replace("Ground Elevation: 600' MSL", "Ground Elevation: 3937' MSL");
    assert!(high_field.contains("3937' MSL"));
    let log_path = folder.path().join("high-field.pf2");
    std::fs::write(&log_path, high_field).unwrap();
    let path = log_path.to_str().unwrap();
    let with = |pressure: &'static str| {
        [
            "analyze",
            path,
            "--temperature",
            "20",
            "--pressure",
            pressure,
        ]
    };
    // 1,013.25 hPa is sea level's standard; 877.2 hPa is the standard's 1,200 m above it.
    for sea_level in ["1013.25", "1030", "990"] {
        let refused = json_error(&with(sea_level), 1, "input");
        let message = said(&refused);
        for part in [
            "can't correct the readings for the day's air",
            "ground elevation of 1200.0 m (3937 ft)",
            "more than 500.0 m (1640 ft) away",
            "help: give the station's own pressure",
            "reduced to sea level",
        ] {
            assert!(message.contains(part), "{part}: {message}");
        }
        // A pressure over the standard's sea-level one is the standard's below sea level.
        let side = if sea_level == "1030" {
            "138.5 m (454 ft) below sea level"
        } else {
            "above sea level"
        };
        assert!(message.contains(side), "{side}: {message}");
    }
    // The other side, a pressure far too low for the stated ground: refused too, without the
    // line about sea level. The committed log states 600 ft; 700 hPa is the standard's 3,012 m.
    let committed = root().join(SYNTHETIC_LOG);
    let too_low = json_error(
        &[
            "analyze",
            committed.to_str().unwrap(),
            "--temperature",
            "20",
            "--pressure",
            "700",
        ],
        1,
        "input",
    );
    let message = said(&too_low);
    assert!(
        message.contains("more than 500.0 m (1640 ft) away"),
        "{message}"
    );
    assert!(message.contains("help: check the pressure"), "{message}");
    assert!(!message.contains("reduced to sea level"), "{message}");
    for station in ["877.2", "850", "900"] {
        let document = json(&with(station), 0, "analyze.schema.json");
        assert_eq!(document["known_air"]["pad_altitude_from"], "given_pressure");
        assert_eq!(document["known_air"]["apogee_height_m"]["status"], "read");
        // The error stream holds the readings' known issues, the smoother's, then the corrected
        // readings', and nothing else (ADR-414): no warning of the pressure.
        let printed = streams(&with(station));
        let shown = printed.out;
        assert!(!shown.contains("warning"), "{shown}");
        let lines: Vec<&str> = printed.err.lines().collect();
        let readings = readings_warnings(&with(station));
        let readings: Vec<&str> = readings.lines().collect();
        let smoothers: Vec<String> = smoother_warnings(&with(station), &[725, 958, 981, 1041])
            .lines()
            .map(str::to_owned)
            .collect();
        // The smoother's warnings, then its one help line after the day's air's.
        let after = readings.len();
        let warned = smoothers.len() - 1;
        assert!(
            !readings.is_empty()
                && warned > 1
                && lines.len() > after + warned + 1
                && lines[..after] == readings[..]
                && lines[after..after + warned] == smoothers[..warned]
                && lines[after + warned..lines.len() - 1]
                    .iter()
                    .all(|line| line.starts_with("warning: day's air, issue #"))
                && lines[lines.len() - 1] == smoothers[warned],
            "{}",
            printed.err
        );
        assert!(
            shown.contains("with the day's air: the pad at 20.0 °C"),
            "{shown}"
        );
    }
}

/// M4.2d's done-when: `hpr analyze` reads a log in a folder that holds nothing else, so no design
/// file is present, and its JSON validates. Every reading is the library's.
#[test]
fn analyze_reads_a_log_with_no_design_file_present() {
    use hpr::hpr_flightdata::{perfectflite, readings};

    let folder = tempfile::tempdir().unwrap();
    std::fs::copy(root().join(SYNTHETIC_LOG), folder.path().join("flight.pf2")).unwrap();
    let files: Vec<_> = std::fs::read_dir(folder.path())
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect();
    assert_eq!(files, ["flight.pf2"]);
    let run = |json: bool| {
        let mut command = bin::hpr_command();
        command
            .current_dir(folder.path())
            .args(["analyze", "flight.pf2"]);
        if json {
            command.arg("--json");
        }
        let output = command.output().unwrap();
        assert_eq!(output.status.code(), Some(0), "{output:?}");
        // The text ends with the readings' and the smoother's known issues; the JSON holds them,
        // and warns of none.
        let warned = if json {
            String::new()
        } else {
            readings_warnings(&["analyze", &repo_file(SYNTHETIC_LOG)])
                + &smoother_warnings(
                    &["analyze", &repo_file(SYNTHETIC_LOG)],
                    &[725, 958, 981, 1041],
                )
        };
        assert_eq!(text(&output.stderr), warned);
        text(&output.stdout)
    };
    let document: Value = serde_json::from_str(&run(true)).unwrap();
    validate("analyze.schema.json", &document);

    let log =
        perfectflite::read(&std::fs::read_to_string(root().join(SYNTHETIC_LOG)).unwrap()).unwrap();
    let read = readings::read(&log);
    assert_eq!(document["log"]["path"], "flight.pf2");
    assert_eq!(document["log"]["format"], "perfect_flite_pf2");
    assert_eq!(document["log"]["logger"], "PerfectFlite Pnut");
    assert_eq!(document["log"]["samples"], log.time_s.len());
    assert_eq!(document["stated"]["apogee_m"], log.stated.apogee_m.unwrap());
    assert_eq!(document["method"]["source"], "barometer");
    assert_eq!(document["method"]["step_m"], read.step_m.unwrap());
    let apogee = read.apogee.value().unwrap();
    assert_eq!(document["apogee"]["status"], "read");
    assert_eq!(document["apogee"]["height_m"], apogee.height_m);
    assert_eq!(document["apogee"]["bound_m"], apogee.bound_m);
    assert_eq!(document["apogee"]["altitude_m"], apogee.altitude_m);
    assert_eq!(document["apogee"]["time_s"], apogee.time_s);
    assert_eq!(document["apogee"]["time_bound_s"], apogee.time_bound_s);
    assert_eq!(document["apogee"]["source"], "barometer");
    assert_eq!(document["apogee"]["provenance"], "measured");
    assert_eq!(document["apogee"]["method"], "highest_filtered");
    assert_eq!(
        document["apogee"]["highest_sample"]["altitude_m"],
        apogee.highest_sample.altitude_m
    );
    let liftoff = read.liftoff.value().unwrap();
    assert_eq!(document["liftoff"]["time_s"], liftoff.time_s);
    assert_eq!(document["liftoff"]["bound_s"], liftoff.bound_s);
    assert_eq!(document["liftoff"]["method"], "last_on_the_pad");
    let speed = read.max_speed.value().unwrap();
    assert_eq!(document["max_speed"]["speed_m_s"], speed.speed_m_s);
    assert_eq!(document["max_speed"]["bound_m_s"], speed.bound_m_s);
    assert_eq!(document["max_speed"]["source"], "barometer");
    assert_eq!(document["max_speed"]["provenance"], "derived");
    assert_eq!(document["max_speed"]["method"], "steepest_slope");
    assert_eq!(document["max_acceleration"]["status"], "withheld");
    assert_eq!(document["max_acceleration"]["reason"], "no_accelerometer");
    let landing = read.landing.value().unwrap();
    assert_eq!(document["landing"]["time_s"], landing.time_s);
    assert_eq!(document["landing"]["bound_s"], landing.bound_s);
    let flight = read.flight_time.value().unwrap();
    assert_eq!(document["flight_time"]["time_s"], flight.time_s);
    assert_eq!(document["flight_time"]["bound_s"], flight.bound_s);
    assert_eq!(document["flight_time"]["method"], "liftoff_to_landing");
    let burnout = read.burnout.value().unwrap();
    assert_eq!(document["burnout"]["time_s"], burnout.time_s);
    assert_eq!(document["burnout"]["is_floor"], true);
    assert_eq!(document["burnout"]["method"], "speed_peak");
    assert!(document["method"]["accelerometer"].is_null());
    let main = read.main_descent.value().unwrap();
    let opening = main.opening.unwrap();
    assert_eq!(document["main_descent"]["rate_m_s"], main.rate_m_s);
    assert_eq!(
        document["main_descent"]["opening"]["time_s"],
        opening.time_s
    );
    assert_eq!(
        document["main_descent"]["opening"]["bound_s"],
        opening.bound_s
    );
    assert_eq!(document["main_descent"]["method"], "leg_chord");
    let drogue = read.drogue_descent.value().unwrap();
    assert_eq!(document["drogue_descent"]["rate_m_s"], drogue.rate_m_s);
    assert_eq!(document["drogue_descent"]["to_s"], opening.time_s);
    assert!(document["drogue_descent"]["opening"].is_null());
    assert_eq!(
        document["landing"]["mean_descent_rate_m_s"],
        landing.mean_descent_rate_m_s
    );
    assert_eq!(
        document["landing"]["mean_descent_rate_bound_m_s"],
        landing.mean_descent_rate_bound_m_s
    );
    assert_eq!(document["landing"]["method"], "back_on_the_pad");

    // The text says the same, in meters and feet, each reading with its bound rounded up.
    let printed = run(false);
    for expected in [
        "flight.pf2: PerfectFlite Pnut, serial 0, flight 1",
        "the logger states: apogee 390.4 m (1281 ft)",
        "readings from the logger's barometric altitude, sampled every 0.050 s in steps of \
         0.305 m, after a 0.30 s running median",
        "liftoff           0.80 s, within 0.96 s, 90% interval 0.41 to 0.64 s",
        "apogee            390.1 m (1280 ft) above the pad, within 31.9 m (105 ft), 90% interval \
         370.4 to 410.1 m (1215 to 1346 ft); at 10.28 s, within 0.88 s, 90% interval 10.08 to \
         10.62 s, 9.47 s after liftoff",
        "set aside by the median",
        // The top speed rounds down and each descent rate up (#1223).
        "top speed         78.3 m/s (256 ft/s), within 20.6 m/s (68 ft/s), 90% interval 72.7 to \
         82.8 m/s (238 to 272 ft/s), at 2.20 s",
        "top acceleration  withheld: the log has no accelerometer",
        "flight time       45.00 s, within 3.06 s, 90% interval 45.17 to 46.07 s",
        "landing           45.80 s, within 2.11 s, 90% interval 45.42 to 46.44 s; 35.52 s from \
         apogee, at 11.0 m/s (36 ft/s) on average, within 2.1 m/s (7 ft/s), 90% interval 9.9 to \
         11.9 m/s (32 to 40 ft/s)",
        "drogue descent    21.8 m/s (72 ft/s), within 2.2 m/s (8 ft/s), 90% interval 20.4 to \
         23.1 m/s (67 to 76 ft/s), from apogee at 10.28 s to the main's opening at 21.40 s",
        "main descent      6.0 m/s (20 ft/s), within 0.8 m/s (3 ft/s), 90% interval 5.5 to \
         6.5 m/s (18 to 22 ft/s), from the main's opening at 21.40 s, within 1.06 s, 90% interval \
         20.84 to 21.27 s, to landing at 45.80 s",
        "burnout           no sooner than 0.88 s: the top speed's time, 2.20 s (1.40 s after \
         liftoff), less its bound, 1.32 s. Derived from the heights, burnout may have come \
         later by any amount; 95% lower end 2.25 s",
        "smoothed apogee   390.3 m (1281 ft), 90% interval 369.9 to 410.7 m (1213 to 1348 ft), at \
         10.25 s",
        "health card       pad assumed: too little of it in the log",
        "barometer: 984 samples, 982 fused, 0 rejected, 2 not weighed",
        "pass back: every step smoothed",
    ] {
        assert!(printed.contains(expected), "{expected:?} in\n{printed}");
    }
}

/// The invented log with an axial accelerometer (M7.2c): `hpr analyze` reads its top acceleration
/// and burnout from the accelerometer, the library's readings, in JSON and in text.
#[test]
fn analyze_reads_an_axial_accelerometer() {
    use hpr::hpr_flightdata::{import, readings};

    const AXIAL_LOG: &str = "validation/fixtures/logs/accelerometer/axial.csv";
    let run = |json: bool| {
        let mut command = bin::hpr_command();
        command.current_dir(root()).args(["analyze", AXIAL_LOG]);
        if json {
            command.arg("--json");
        }
        let output = command.output().unwrap();
        assert_eq!(output.status.code(), Some(0), "{output:?}");
        // The text ends with the readings' and the smoother's known issues; the JSON holds them,
        // and warns of none.
        let warned = if json {
            String::new()
        } else {
            readings_warnings(&["analyze", &repo_file(AXIAL_LOG)])
                + &smoother_warnings(
                    &["analyze", &repo_file(AXIAL_LOG)],
                    &[725, 958, 981, 1041, 1950],
                )
        };
        assert_eq!(text(&output.stderr), warned);
        text(&output.stdout)
    };
    let document: Value = serde_json::from_str(&run(true)).unwrap();
    validate("analyze.schema.json", &document);

    let log = import::read(&std::fs::read(root().join(AXIAL_LOG)).unwrap()).unwrap();
    let read = readings::read(&log);
    let accelerometer = &document["method"]["accelerometer"];
    assert_eq!(accelerometer["column"], "Axial accel (g)");
    assert_eq!(accelerometer["gravity"], "in");
    assert_eq!(accelerometer["turned_over"], false);
    let top = read.max_acceleration.value().unwrap();
    assert_eq!(document["max_acceleration"]["status"], "read");
    assert_eq!(
        document["max_acceleration"]["acceleration_m_s2"],
        top.acceleration_m_s2
    );
    assert_eq!(document["max_acceleration"]["bound_m_s2"], top.bound_m_s2);
    assert_eq!(document["max_acceleration"]["time_s"], top.time_s);
    assert_eq!(document["max_acceleration"]["is_floor"], false);
    assert_eq!(document["max_acceleration"]["source"], "accelerometer");
    assert_eq!(document["max_acceleration"]["provenance"], "measured");
    assert_eq!(document["max_acceleration"]["method"], "highest_reading");
    let burnout = read.burnout.value().unwrap();
    assert_eq!(document["burnout"]["status"], "read");
    assert_eq!(document["burnout"]["time_s"], burnout.time_s);
    assert_eq!(document["burnout"]["bound_s"], burnout.bound_s);
    assert_eq!(document["burnout"]["is_floor"], false);
    assert_eq!(document["burnout"]["source"], "accelerometer");
    assert_eq!(document["burnout"]["provenance"], "measured");
    assert_eq!(document["burnout"]["method"], "least_after_thrust");
    // The accelerometer's known issues (M10.2b12, ADR-418): burnout read off it warns of its
    // averaged noise (#787), and the top's and burnout's intervals of their lean by logger
    // (#1070). Its trace rises past 2 g once, so no burn is told from a shock (#789).
    assert_eq!(read.accelerometer.as_ref().unwrap().spans, 1);
    let bears_on = |number: u64| {
        document["reading_issues"]
            .as_array()
            .unwrap()
            .iter()
            .find(|issue| issue["issue"] == number)
            .map_or(Value::Null, |issue| issue["bears_on"].clone())
    };
    assert_eq!(bears_on(787), json!(["burnout", "burnout_interval"]));
    assert_eq!(bears_on(789), Value::Null);
    assert_eq!(
        bears_on(1070),
        json!(["top_acceleration_interval", "burnout_interval"])
    );

    // The invented motor's thrust ends 3.45 s into the log, and its specific force tops out near
    // 6.7 g, gravity in (`make.py` beside the log).
    let printed = run(false);
    for expected in [
        "top acceleration  65.4 m/s² (6.7 g), within 7.1 m/s², 90% interval 61.4 to 69.1 m/s², at \
         2.59 s",
        "burnout           3.45 s, within 0.07 s, 90% interval 3.45 to 3.48 s, 1.15 s after \
         liftoff: from the accelerometer",
    ] {
        assert!(printed.contains(expected), "{expected:?} in\n{printed}");
    }
}

/// A top acceleration that is a floor says why (M7.2c): clipped at the part's range, held flat
/// at its top below it, or cut off where the accelerometer ends in the thrust, so that it shows
/// no end to it. Each an invented
/// Fluctus export, whose family states a ±200 g part: a pad to 3 s, a thrust peaking at 3.5 s and
/// burning out at 4.1 s, a coast to apogee, 98 m, at 8 s, and a descent at 10 m/s.
#[test]
fn analyze_says_why_a_top_acceleration_is_a_floor() {
    const G: f64 = 9.806_65;
    let height = |t: f64| {
        let c = t - 3.0;
        if c <= 0.0 {
            0.0
        } else if c < 1.0 {
            2.0 * G * c * c
        } else if c < 5.0 {
            let d = c - 1.0;
            2.0 * G + 4.0 * G * d - 0.5 * G * d * d
        } else {
            (10.0 * G - 10.0 * (c - 5.0)).max(0.0)
        }
    };
    let force = |t: f64| {
        if t < 3.0 {
            G
        } else if t < 4.0 {
            5.0 * G + G * (std::f64::consts::PI * (t - 3.0)).sin()
        } else if t < 4.1 {
            5.0 * G - 5.6 * G * (t - 4.0) / 0.1
        } else if t < 8.0 {
            -0.6 * G * (8.0 - t) / 3.9
        } else {
            G
        }
    };
    // Uniform noise in ±0.15 m/s², the same on every run.
    let jitter = |k: u32| {
        let x = (f64::from(k) * 12.9898).sin() * 43_758.545_3;
        0.3 * (x - x.floor() - 0.5)
    };
    let folder = tempfile::tempdir().unwrap();
    let write = |name: &str, end_s: f64, accel: &dyn Fn(u32, f64) -> f64| {
        let mut file =
            "sep=;\ntime (ms);deltaTime (ms);baro-altitude (m);vert-accel (m/s2)\n".to_owned();
        for k in (0..).take_while(|k| f64::from(*k) * 0.02 <= end_s + 1e-9) {
            let t = f64::from(k) * 0.02;
            file.push_str(&format!(
                "{};20;{};{:.4}\n",
                k * 20,
                height(t).round(),
                accel(k, t)
            ));
        }
        let path = folder.path().join(name);
        std::fs::write(&path, file).unwrap();
        path.to_str().unwrap().to_owned()
    };
    // Scaled to peak at 240 g, read as 200 g.
    let at_range = write("range.csv", 30.0, &|_, t| {
        if t < 3.0 {
            G
        } else {
            (40.0 * (force(t) - G) + G).min(200.0 * G)
        }
    });
    // Held at 5.5 g, far below the part's range.
    let flat = write("flat.csv", 30.0, &|k, t| {
        (force(t) + jitter(k)).min(5.5 * G)
    });
    // The accelerometer ends at 3.7 s, its thrust still rising.
    let cut = write("cut.csv", 3.7, &|k, t| {
        if t < 3.0 {
            G + jitter(k)
        } else {
            3.0 * G + 3.0 * G * (t - 3.0) + jitter(k)
        }
    });
    // Whole, its thrust with no flat top, but only 50 samples a second.
    let slow = write("slow.csv", 30.0, &|k, t| force(t) + jitter(k));
    for (path, clip, said) in [
        (
            &at_range,
            "range",
            "; clipped at the part's range of 200.0 g, so the top may have been higher",
        ),
        (
            &flat,
            "flat",
            "; held flat at its top, so it may have been clipped, and the top may have been \
             higher",
        ),
        (
            &cut,
            "",
            "; the accelerometer holds the thrust only in part, with no start to it, no end or a \
             gap in it, so the top may have been higher. It was also sampled as seldom as every \
             0.020 s in the burn, too seldom to be sure of the motor's peak",
        ),
        (
            &slow,
            "",
            "; sampled as seldom as every 0.020 s in the burn, too seldom to be sure of the motor's \
             peak, so the top may have been higher",
        ),
    ] {
        let printed = analyzed(&["analyze", path], &[725, 958, 981, 1041]);
        let line = printed
            .lines()
            .find(|line| line.starts_with("top acceleration"))
            .unwrap_or_default();
        // A clipped top goes on to state its lower end; one that isn't clipped states none.
        assert!(line.contains(said), "{path}: {said:?} in\n{printed}");
        assert_eq!(
            line.contains("; 95% lower end "),
            !clip.is_empty(),
            "{path}: {line}"
        );
        let document = json(&["analyze", path], 0, "analyze.schema.json");
        let top = &document["max_acceleration"];
        assert_eq!(top["status"], "read", "{path}: {top}");
        assert_eq!(top["is_floor"], true, "{path}: {top}");
        if clip.is_empty() {
            assert!(top["clip"].is_null(), "{path}: {top}");
            assert_eq!(
                top["thrust_in_part"],
                said.contains("in part"),
                "{path}: {top}"
            );
            let every_s = top["burn_interval_s"].as_f64().unwrap();
            assert!((every_s - 0.02).abs() < 1e-6, "{path}: {top}");
            assert_eq!(top["provenance"], "measured", "{path}: {top}");
        } else {
            assert_eq!(top["clip"], clip, "{path}: {top}");
            assert_eq!(top["provenance"], "clipped", "{path}: {top}");
        }
    }
}

/// Every 90% interval and lower end the JSON states, walking the document; the smoother's own
/// apogee is counted apart.
fn stated_intervals(value: &Value, intervals: &mut usize, lower_ends: &mut usize) {
    match value {
        Value::Object(map) => {
            for (key, inner) in map {
                if key == "smoother" {
                    continue;
                }
                if key.contains("interval") && inner.get("low").is_some() {
                    *intervals += 1;
                } else if key.starts_with("lower_end") && inner.is_number() {
                    *lower_ends += 1;
                } else {
                    stated_intervals(inner, intervals, lower_ends);
                }
            }
        }
        Value::Array(items) => items
            .iter()
            .for_each(|item| stated_intervals(item, intervals, lower_ends)),
        _ => {}
    }
}

/// M7.2e4: each log's text states every interval and lower end its JSON does, and the smoother's
/// health card beside them; a log written from launch is smoothed on an assumed pad, and its card
/// says so, where one that holds its pad says nothing of the kind.
#[test]
fn analyze_states_every_interval_and_the_health_card() {
    fn logs(folder: &Path, found: &mut Vec<PathBuf>) {
        for entry in std::fs::read_dir(folder).unwrap().flatten() {
            let path = entry.path();
            if path.is_dir() {
                logs(&path, found);
            } else {
                found.push(path);
            }
        }
    }
    let fixtures = root().join("validation/fixtures/logs");
    let mut files = Vec::new();
    logs(&fixtures, &mut files);
    files.sort();
    let (mut read, mut with_interval, mut assumed, mut held_pad) = (0, 0, 0, 0);
    for file in &files {
        let path = file.to_str().unwrap();
        let output = hpr(&["analyze", path, "--json"]);
        if !output.status.success() {
            continue;
        }
        let document: Value = serde_json::from_slice(&output.stdout).unwrap();
        validate("analyze.schema.json", &document);
        read += 1;
        let printed = text(&hpr(&["analyze", path]).stdout);
        let (mut intervals, mut lower_ends) = (0, 0);
        stated_intervals(&document, &mut intervals, &mut lower_ends);
        with_interval += intervals;
        let smoothed = document["smoother"]["status"] == "read";
        assert_eq!(
            printed.matches("90% interval").count(),
            intervals + usize::from(smoothed),
            "{path}\n{printed}"
        );
        assert_eq!(
            printed.matches("95% lower end").count(),
            lower_ends,
            "{path}\n{printed}"
        );
        if smoothed {
            let card = document["smoother"]["card"].as_array().unwrap();
            assert!(!card.is_empty(), "{path}");
            for line in card {
                assert!(printed.contains(line.as_str().unwrap()), "{path}: {line}");
            }
            let pad = document["smoother"]["health"]["assumed_pad"]
                .as_bool()
                .unwrap();
            assert_eq!(printed.contains("pad assumed: "), pad, "{path}");
            if pad {
                assumed += 1;
            } else {
                held_pad += 1;
            }
        }
    }
    assert!(
        read >= 3 && with_interval > 12,
        "{read} logs, {with_interval} intervals"
    );
    assert!(
        assumed >= 1 && held_pad >= 1,
        "{assumed} assumed, {held_pad} held"
    );

    // The invented Pnut log starts at launch: smoothed, not withheld, its heights near the reading.
    let pnut = root().join(SYNTHETIC_LOG);
    let document = json(
        &["analyze", pnut.to_str().unwrap()],
        0,
        "analyze.schema.json",
    );
    let smoother = &document["smoother"];
    assert_eq!(smoother["status"], "read");
    assert_eq!(smoother["health"]["assumed_pad"], true);
    let gap = smoother["apogee_height_m"].as_f64().unwrap()
        - document["apogee"]["height_m"].as_f64().unwrap();
    assert!(
        gap.abs() < document["apogee"]["bound_m"].as_f64().unwrap(),
        "{gap}"
    );
    let interval = &smoother["apogee_height_interval_m"];
    let half = 1.645 * smoother["apogee_height_sd_m"].as_f64().unwrap();
    assert!(
        (interval["high"].as_f64().unwrap() - interval["low"].as_f64().unwrap() - 2.0 * half).abs()
            < 0.1
    );
}

/// What `hpr analyze` can't read is an input error that says why: a missing file, a file in no
/// format HPR Sim reads, a zip archive, and a `.pf2` that goes wrong at a line.
/// Two invented boards of one flight, their clocks 53.5 s apart.
const FIRST_BOARD: &str = "validation/fixtures/logs/two-logs/first-board.csv";
const SECOND_BOARD: &str = "validation/fixtures/logs/two-logs/second-board.csv";

/// A log cut on the climb: the first half of the samples up to the peak (#1089). Its top speed and
/// smoothed apogee state no interval and say why, as its apogee does.
#[test]
fn analyze_gives_a_log_cut_on_the_climb_floors_with_no_interval() {
    let csv = std::fs::read_to_string(repo_file(FIRST_BOARD)).unwrap();
    let rows: Vec<&str> = csv.lines().collect();
    let height = |row: &str| -> f64 { row.split(',').nth(1).unwrap().parse().unwrap() };
    let peak = (1..rows.len())
        .max_by(|a, b| height(rows[*a]).total_cmp(&height(rows[*b])))
        .unwrap();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("cut.csv");
    std::fs::write(&path, rows[..peak / 2].join("\n") + "\n").unwrap();
    let path = path.to_str().unwrap();

    let document = json(&["analyze", path], 0, "analyze.schema.json");
    assert_eq!(
        document["apogee"]["is_floor"], true,
        "{}",
        document["apogee"]
    );
    let top = &document["max_speed"];
    assert_eq!(top["status"], "read", "{top}");
    assert_eq!(top["is_floor"], true, "{top}");
    assert!(top["interval_m_s"].is_null(), "{top}");
    let smoother = &document["smoother"];
    assert_eq!(smoother["status"], "read", "{smoother}");
    assert_eq!(smoother["apogee_is_floor"], true, "{smoother}");
    assert!(smoother["apogee_height_interval_m"].is_null(), "{smoother}");

    let printed = analyzed(&["analyze", path], &[725, 958, 981, 1041, 1950]);
    for (row, said) in [
        ("top speed", "may have gone faster"),
        ("smoothed apogee", "may have gone higher"),
    ] {
        let line = printed
            .lines()
            .find(|line| line.starts_with(row))
            .unwrap_or_default();
        assert!(line.contains(said), "{row}: {said:?} in\n{printed}");
        assert!(!line.contains("90% interval"), "{row}: {line}");
    }

    // A dip in the climb withholds the reading's apogee; the log still ends on the climb.
    let end = peak * 3 / 4;
    let dipped: Vec<String> = rows[..end]
        .iter()
        .enumerate()
        .map(|(k, row)| {
            if (end - 60..end - 40).contains(&k) {
                let (t, h) = row.split_once(',').unwrap();
                format!("{t},{}", h.parse::<f64>().unwrap() - 150.0)
            } else {
                (*row).to_owned()
            }
        })
        .collect();
    let path = dir.path().join("dipped.csv");
    std::fs::write(&path, dipped.join("\n") + "\n").unwrap();
    let path = path.to_str().unwrap();
    let document = json(&["analyze", path], 0, "analyze.schema.json");
    assert_eq!(
        document["apogee"]["status"], "withheld",
        "{}",
        document["apogee"]
    );
    let smoother = &document["smoother"];
    assert_eq!(smoother["apogee_is_floor"], true, "{smoother}");
    assert!(smoother["apogee_height_interval_m"].is_null(), "{smoother}");
}

#[test]
fn analyze_reads_two_logs_side_by_side_on_one_timeline() {
    let (first, second) = (repo_file(FIRST_BOARD), repo_file(SECOND_BOARD));
    let output = hpr(&["analyze", &first, &second, "--json"]);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let document: Value = serde_json::from_str(&text(&output.stdout)).unwrap();
    validate("analyze-together.schema.json", &document);
    assert_eq!(document["method"], "shared liftoff");
    assert_eq!(document["flew"], "one_airframe");
    assert_eq!(document["logs"].as_array().unwrap().len(), 2);
    // The second board's clock is 53.5 s behind the first's.
    let offset = &document["offsets"][0];
    let (value, bound) = (
        offset["offset_s"].as_f64().unwrap(),
        offset["bound_s"].as_f64().unwrap(),
    );
    assert!((value + 53.5).abs() <= bound, "{offset}");
    // Each log's own reading stays in its cell; the spread is the largest less the least.
    let rows = document["rows"].as_array().unwrap();
    let apogee = rows.iter().find(|r| r["what"] == "apogee_height").unwrap();
    let height = |index: usize| {
        let cell = apogee["cells"][index]["value"].as_f64().unwrap();
        let own = document["logs"][index]["apogee"]["height_m"]
            .as_f64()
            .unwrap();
        assert_eq!(cell, own);
        cell
    };
    let (a, b) = (height(0), height(1));
    assert_ne!(a, b);
    assert_eq!(apogee["spread"].as_f64().unwrap(), (a - b).abs());
    // No mean among the rows, in any key.
    let rows_json = document["rows"].to_string();
    assert!(!rows_json.contains("mean") && !rows_json.contains("average"));

    let output = hpr(&["analyze", &first, &second]);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let out = text(&output.stdout);
    assert!(
        out.contains("by a shared liftoff: read side by side, never averaged"),
        "{out}"
    );
    assert!(out.contains("log 2's clock less log 1's: -53."), "{out}");
    assert!(out.contains("  spread "), "{out}");
    assert!(
        out.contains("never averaged. A spread says how far apart"),
        "{out}"
    );
}

#[test]
fn analyze_lays_stages_out_with_no_spread() {
    let (first, second) = (repo_file(FIRST_BOARD), repo_file(SECOND_BOARD));
    let output = hpr(&["analyze", &first, &second, "--stages", "--json"]);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let document: Value = serde_json::from_str(&text(&output.stdout)).unwrap();
    validate("analyze-together.schema.json", &document);
    assert_eq!(document["flew"], "stages");
    assert!(document["offsets"][0]["offset_s"].is_f64());
    assert!(
        document["rows"]
            .as_array()
            .unwrap()
            .iter()
            .all(|r| r["spread"].is_null())
    );
    let output = hpr(&["analyze", &first, &second, "--stages"]);
    let out = text(&output.stdout);
    assert!(
        out.contains("their readings are of different bodies, so no spread"),
        "{out}"
    );
    assert!(!out.contains("  spread "), "{out}");
}

#[test]
fn analyze_says_why_a_log_sits_on_no_timeline_once() {
    // A height that doesn't say which sensor measured it reads nothing, and says so once.
    let folder = tempfile::tempdir().unwrap();
    let unstated = folder.path().join("unstated.csv");
    let board = std::fs::read_to_string(repo_file(FIRST_BOARD)).unwrap();
    std::fs::write(&unstated, board.replace("Barometric altitude", "Altitude")).unwrap();
    let first = repo_file(FIRST_BOARD);
    let output = hpr(&["analyze", &first, &unstated.to_string_lossy(), "--json"]);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let document: Value = serde_json::from_str(&text(&output.stdout)).unwrap();
    validate("analyze-together.schema.json", &document);
    assert_eq!(document["offsets"][0]["status"], "withheld");
    assert_eq!(document["offsets"][0]["reason"], "unstated_sensor");
    let output = hpr(&["analyze", &first, &unstated.to_string_lossy()]);
    let out = text(&output.stdout);
    assert!(out.contains("on no timeline, liftoff withheld:"), "{out}");
    assert!(out.contains("withheld, as above"), "{out}");
}

#[test]
fn analyze_refuses_what_a_second_log_cannot_go_with() {
    let (first, second) = (repo_file(FIRST_BOARD), repo_file(SECOND_BOARD));
    for options in [
        vec!["--mapping", "logger.json"],
        vec!["--layout", "logger.json"],
        vec!["--sheet", "0"],
        vec!["--recording", "0"],
        vec!["--fip-header", "header.json"],
        vec!["--print-mapping"],
        vec!["--record"],
    ] {
        let mut args = vec!["analyze", first.as_str(), second.as_str()];
        args.extend(&options);
        let output = hpr(&args);
        assert_eq!(output.status.code(), Some(2), "{options:?}: {output:?}");
    }
    // Stages need more than one log, and a log that can't be read fails the whole.
    let output = hpr(&["analyze", &first, "--stages"]);
    assert_eq!(output.status.code(), Some(2), "{output:?}");
    let output = hpr(&["analyze", &first, "no-such-log.csv"]);
    assert_ne!(output.status.code(), Some(0), "{output:?}");
    assert!(
        text(&output.stderr).contains("no-such-log.csv"),
        "{output:?}"
    );
}

/// RocketPy's Prometheus flight, its two boards' logs ([`rocketpy_rockets`]): read side by side,
/// and the offset held to the one their GPS time gives. Each row's time and its receiver's UTC
/// second, taken where the second ticks, say what the log's zero is in UTC; the two zeros differ
/// by the true offset, to about the logging step.
#[test]
fn analyze_reads_rocketpys_two_logger_flight_side_by_side() {
    let Some(rockets) = rocketpy_rockets() else {
        return;
    };
    let folder = rockets.join("prometheus");
    let telemetrum = folder.join("2022-06-24-serial-5115-flight-0001-TeleMetrum.csv");
    let telemega = folder.join("2022-06-24-serial-6583-flight-0003-TeleMega.csv");
    let (telemetrum, telemega) = (
        telemetrum.to_string_lossy().into_owned(),
        telemega.to_string_lossy().into_owned(),
    );
    let output = hpr(&["analyze", &telemetrum, &telemega, "--json"]);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let document: Value = serde_json::from_str(&text(&output.stdout)).unwrap();
    validate("analyze-together.schema.json", &document);
    // Each UTC second where it ticks: (the UTC second, the log's clock there, the row's gap).
    let utc_ticks = |path: &str| -> Vec<(f64, f64, f64)> {
        let table = std::fs::read_to_string(path).unwrap();
        let mut lines = table.lines();
        let head: Vec<&str> = lines.next().unwrap().split(',').map(str::trim).collect();
        let column = |name: &str| head.iter().position(|c| c.ends_with(name)).unwrap();
        let (time, year, hour, minute, second) = (
            column("time"),
            column("year"),
            column("hour"),
            column("minute"),
            column("second"),
        );
        let state = head.iter().position(|c| *c == "state_name").unwrap();
        let mut ticks = Vec::new();
        let (mut last, mut before) = (None, f64::NAN);
        for (index, line) in lines.enumerate() {
            let cell: Vec<&str> = line.split(',').map(str::trim).collect();
            let number = |k: usize| cell[k].parse::<f64>().unwrap_or(f64::NAN);
            // The page's "both logs start at the boost": the weak check's reason.
            if index == 0 {
                assert_eq!(cell[state], "boost", "{path}");
                assert!(number(time).abs() < 1.0, "{path}");
            }
            let utc = number(hour) * 3_600.0 + number(minute) * 60.0 + number(second);
            if number(year) >= 2_000.0 && !utc.is_nan() {
                if last.is_some_and(|l| l != utc) {
                    ticks.push((utc, number(time), number(time) - before));
                }
                last = Some(utc);
            }
            before = number(time);
        }
        ticks
    };
    let median_zero = |ticks: &[(f64, f64, f64)]| {
        let mut zeros: Vec<f64> = ticks.iter().map(|&(utc, t, _)| utc - t).collect();
        zeros.sort_by(f64::total_cmp);
        zeros[zeros.len() / 2]
    };
    let (ticks_a, ticks_b) = (utc_ticks(&telemetrum), utc_ticks(&telemega));
    let by_utc = median_zero(&ticks_a) - median_zero(&ticks_b);
    // The figures the guide quotes for this reference, to their printed digits.
    let range = |of: &[f64]| {
        let least = of.iter().copied().fold(f64::INFINITY, f64::min);
        (least, of.iter().copied().fold(f64::NEG_INFINITY, f64::max))
    };
    let paired = |fast_only: bool| -> Vec<f64> {
        ticks_a
            .iter()
            .filter_map(|&(utc, t_a, gap_a)| {
                let &(_, t_b, gap_b) = ticks_b.iter().find(|tick| tick.0 == utc)?;
                (!fast_only || (gap_a < 0.02 && gap_b < 0.02)).then_some(t_b - t_a)
            })
            .collect()
    };
    let (all, fast) = (paired(false), paired(true));
    assert_eq!((all.len(), fast.len()), (238, 72));
    let ((least, most), (fast_least, fast_most)) = (range(&all), range(&fast));
    for (figure, printed) in [
        (least, -0.24),
        (most, -0.03),
        (fast_least, -0.15),
        (fast_most, -0.11),
        (by_utc, -0.13),
    ] {
        assert!(
            (figure - printed).abs() < 0.0051,
            "{figure} against {printed}"
        );
    }
    let offset = &document["offsets"][0];
    let (value, bound) = (
        offset["offset_s"].as_f64().unwrap(),
        offset["bound_s"].as_f64().unwrap(),
    );
    assert!((value - by_utc).abs() <= bound, "{value} against {by_utc}");
    // Measured: the figures the guide's worked example quotes, to their printed digits.
    let interval = &offset["interval_s"];
    let (low, high) = (
        interval["low"].as_f64().unwrap(),
        interval["high"].as_f64().unwrap(),
    );
    for (figure, printed, digit) in [
        ((value - by_utc).abs(), 0.05, 0.0051),
        (value, -0.08, 0.0051),
        (bound, 1.64, 0.0051),
        (low, -0.22, 0.0051),
        (high, 0.06, 0.0051),
        (
            document["logs"][0]["liftoff"]["time_s"].as_f64().unwrap(),
            0.23,
            0.0051,
        ),
        (
            document["logs"][1]["liftoff"]["time_s"].as_f64().unwrap(),
            0.15,
            0.0051,
        ),
    ] {
        assert!(
            (figure - printed).abs() < digit,
            "{figure} against {printed}"
        );
    }
    let rows = document["rows"].as_array().unwrap();
    let cell = |what: &str, index: usize| {
        rows.iter().find(|r| r["what"] == what).unwrap()["cells"][index]["value"]
            .as_f64()
            .unwrap()
    };
    // Each log's apogee is its own, about 3.9 km, and the two aren't averaged.
    let (a, b) = (cell("apogee_height", 0), cell("apogee_height", 1));
    assert!(
        (3_800.0..4_000.0).contains(&a) && (3_800.0..4_000.0).contains(&b),
        "{a} {b}"
    );
    assert_ne!(a, b);
}

#[test]
fn analyze_writes_a_ghost_file_in_each_format_and_changes_nothing_else() {
    let folder = tempfile::tempdir().unwrap();
    let file = |name: &str| folder.path().join(name).to_string_lossy().into_owned();
    let (json, czml, gltf) = (file("g.json"), file("g.czml"), file("g.GLTF"));
    let tracked = repo_file("validation/fixtures/logs/ghost/invented-tracked.csv");
    let second = repo_file("validation/fixtures/logs/two-logs/second-board.csv");
    let plain = hpr(&["analyze", &tracked, &second, "--json"]);
    let output = hpr(&[
        "analyze", &tracked, &second, "--json", "--ghost", &json, "--ghost", &czml, "--ghost",
        &gltf,
    ]);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    // The readings on standard output are the same with a ghost file as without.
    assert_eq!(output.stdout, plain.stdout);
    // Without --json, standard error names what was written.
    let told = hpr(&[
        "analyze", &tracked, &second, "--ghost", &czml, "--ghost", &gltf,
    ]);
    let notes = text(&told.stderr);
    assert!(notes.contains("a CZML ghost file"), "{notes}");
    assert!(notes.contains("a glTF ghost file"), "{notes}");

    let document: Value = serde_json::from_str(&std::fs::read_to_string(&json).unwrap()).unwrap();
    validate("ghost.schema.json", &document);
    assert_eq!(document["format"], "hpr-ghost");
    assert_eq!(document["pad"]["from"], "fixes_before_liftoff");
    assert_eq!(document["pad"]["latitude_deg"], 39.39);
    assert_eq!(document["pad"]["longitude_deg"], -8.29);
    let tracks = document["tracks"].as_array().unwrap();
    assert_eq!(tracks.len(), 2);
    let (first, other) = (&tracks[0], &tracks[1]);
    // Each counts from its own liftoff, though their clocks stand 53.5 s apart.
    assert_eq!(first["liftoff_s"], 41.2);
    assert_eq!(other["liftoff_s"], -12.3);
    assert_eq!(first["synced"], true);
    assert_eq!(other["synced"], true);
    // The fixture's bad fixes each fall to their own screen.
    assert_eq!(first["fixes"]["out_of_reach"], 1);
    assert!(first["fixes"]["not_a_place"].as_u64().unwrap() > 1_000);
    assert!(
        other["east_m"]
            .as_array()
            .unwrap()
            .iter()
            .all(Value::is_null)
    );
    // At 8.8 s the fixture is 2e-5°/s × 8.8 s east and 1e-5°/s × 8.8 s north of the pad: by the
    // radii of curvature at 39.39°N (6,386,751.8 m and 6,361,145.5 m), 15.16 m and 9.77 m.
    let i = first["time_s"]
        .as_array()
        .unwrap()
        .iter()
        .position(|t| (t.as_f64().unwrap() - 8.8).abs() < 1e-9)
        .unwrap();
    let (east, north) = (
        first["east_m"][i].as_f64().unwrap(),
        first["north_m"][i].as_f64().unwrap(),
    );
    assert!((east - 15.16).abs() < 0.01, "{east}");
    assert!((north - 9.77).abs() < 0.01, "{north}");

    let scene: Value = serde_json::from_str(&std::fs::read_to_string(&czml).unwrap()).unwrap();
    assert_eq!(scene.as_array().unwrap().len(), 3);
    assert_eq!(scene[1]["name"], "invented-tracked.csv");
    let model: Value = serde_json::from_str(&std::fs::read_to_string(&gltf).unwrap()).unwrap();
    assert_eq!(model["asset"]["version"], "2.0");
    assert_eq!(
        model["animations"][0]["channels"].as_array().unwrap().len(),
        2
    );
}

/// The invented Level 1 flight's log and the launch it was made from
/// (`validation/fixtures/logs/ghost/make_simulated.py`).
const LEVEL_1_LAUNCH: [&str; 6] = [
    "--design",
    concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../validation/fixtures/ork/guides/level-1.ork"
    ),
    "--wind",
    "3",
    "--wind-from",
    "250",
];

fn level_1_log(name: &str) -> String {
    repo_file(&format!(
        "validation/fixtures/logs/ghost/level-1-{name}.csv"
    ))
}

/// What a ghost file says of a simulated flight whose field's height no one gave.
const NO_HEIGHT: &str = "No height was given for the field, so the simulated flight is launched from \
                         sea level. From a high field its apogee then reads low, unless the pad's own \
                         pressure was given.";

/// `log`'s ghost file as JSON with the Level 1 flight beside it, and what standard error said.
fn beside_level_1(log: &str, more: &[&str]) -> (Value, String) {
    let folder = tempfile::tempdir().unwrap();
    let out = folder.path().join("g.json").to_string_lossy().into_owned();
    let mut args = vec!["analyze", log, "--ghost", &out];
    args.extend(LEVEL_1_LAUNCH);
    args.extend(more);
    let output = hpr(&args);
    assert_eq!(output.status.code(), Some(0), "{args:?}: {output:?}");
    let document: Value = serde_json::from_str(&std::fs::read_to_string(&out).unwrap()).unwrap();
    validate("ghost.schema.json", &document);
    (document, text(&output.stderr))
}

/// A track's column as numbers, `NaN` for a null.
fn column(track: &Value, name: &str) -> Vec<f64> {
    let values = track[name].as_array().unwrap();
    values
        .iter()
        .map(|v| v.as_f64().unwrap_or(f64::NAN))
        .collect()
}

/// #1091: `--design` lays the design's simulated flight beside the log in each format, marked as
/// simulated; the readings on standard output don't change; and on a log made from that same
/// flight the two tracks lie together within the log's noise.
#[test]
fn analyze_lays_a_simulated_flight_beside_its_log() {
    let folder = tempfile::tempdir().unwrap();
    let file = |name: &str| folder.path().join(name).to_string_lossy().into_owned();
    let (json, czml, gltf) = (file("g.json"), file("g.czml"), file("g.gltf"));
    let log = level_1_log("tracked");
    let plain = hpr(&["analyze", &log, "--json"]);
    let mut args = vec!["analyze", &log, "--json"];
    args.extend(["--ghost", &json, "--ghost", &czml, "--ghost", &gltf]);
    args.extend(LEVEL_1_LAUNCH);
    let output = hpr(&args);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert_eq!(output.stdout, plain.stdout);

    let document: Value = serde_json::from_str(&std::fs::read_to_string(&json).unwrap()).unwrap();
    validate("ghost.schema.json", &document);
    let tracks = document["tracks"].as_array().unwrap();
    assert_eq!(tracks.len(), 2);
    let (own, flown) = (&tracks[0], &tracks[1]);
    assert_eq!(own["simulated"], Value::Null);
    assert_eq!(own["attitude_wxyz"], Value::Null);
    assert_eq!(flown["name"], "level-1.ork (simulated)");
    let simulated = &flown["simulated"];
    assert_eq!(simulated["beside"], "level-1-tracked.csv");
    assert_eq!(simulated["clock_from"], "liftoff");
    let assumed = simulated["assumed"].as_array().unwrap();
    assert_eq!(*assumed, [NO_HEIGHT]);
    let flown_in = simulated["flown_in"].as_str().unwrap();
    // It launches from the pad the log's fixes give, in the wind asked for.
    assert!(flown_in.contains("39.39"), "{flown_in}");
    assert!(flown_in.contains("250°"), "{flown_in}");
    assert_eq!(flown["up_from"], "simulated_barometer");

    // The log's launch is at 5 s on its clock, so its row at t is the flight's at t − 5 s. With
    // the clocks set by that truth, what is left is the noise the log was given: 0.4 m up, and
    // 1.5 m east and north about a pad that is itself the middle of 20 noisy fixes.
    let (time, flown_time) = (column(own, "time_s"), column(flown, "time_s"));
    let liftoff_s = own["liftoff_s"].as_f64().unwrap();
    let bound_s = simulated["clock_bound_s"].as_f64().unwrap();
    // The ghost page gives it, rounded.
    assert_eq!(format!("{bound_s:.1}"), "2.0", "docs/format/ghost-files.md");
    let clock_off_s = flown_time[0] - (5.0 - liftoff_s);
    assert!(clock_off_s.abs() < bound_s, "{clock_off_s} of {bound_s}");
    // The bound is loose. The two liftoffs, read alike, are within half a row of each other. Never
    // lined up, the clocks would be a whole row apart: the simulated liftoff is read 0.1 s in.
    assert!(clock_off_s.abs() < 0.05, "{clock_off_s}");
    let end_s = flown_time[flown_time.len() - 1] - 0.5;
    for (axis, noise_m, zero_m) in [
        ("up_m", 0.4, 0.1),
        ("east_m", 1.5, 1.7),
        ("north_m", 1.5, 1.7),
    ] {
        let (log_values, flown_values) = (column(own, axis), column(flown, axis));
        let off: Vec<f64> = time
            .iter()
            .zip(&log_values)
            .filter(|(t, _)| (0.5..end_s).contains(*t))
            .map(|(t, value)| {
                let t = t + clock_off_s;
                let after = flown_time.partition_point(|&time| time < t);
                let (a, b) = (flown_time[after - 1], flown_time[after]);
                let (x, y) = (flown_values[after - 1], flown_values[after]);
                value - (x + (y - x) * (t - a) / (b - a))
            })
            .collect();
        let n = off.len() as f64;
        let mean = off.iter().sum::<f64>() / n;
        let sd = (off.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / n).sqrt();
        println!("{axis}: {n} rows, mean {mean:.3} m, sd {sd:.3} m; clock {clock_off_s:.3} s");
        assert!(n > 1_000.0, "{axis}: {n}");
        // Between fixes the log's line joins two, so its scatter there is under the noise.
        assert!(sd < 1.1 * noise_m, "{axis}: {sd}");
        assert!(mean.abs() < zero_m, "{axis}: {mean}");
    }

    // Marked in the two drawings as well, and turned.
    let scene: Value = serde_json::from_str(&std::fs::read_to_string(&czml).unwrap()).unwrap();
    assert_eq!(scene[1]["properties"]["simulated"], false);
    assert_eq!(scene[2]["properties"]["simulated"], true);
    assert!(scene[2]["orientation"]["unitQuaternion"].is_array());
    let words = scene[2]["description"].as_str().unwrap();
    assert!(words.contains("a flight simulated by HPR Sim, not a measured one"));
    let model: Value = serde_json::from_str(&std::fs::read_to_string(&gltf).unwrap()).unwrap();
    assert_eq!(model["nodes"][2]["extras"]["simulated"], true);
    assert_eq!(model["nodes"][0]["extras"]["simulated"], false);
}

/// #1091's last clause: a log with no liftoff and no position still gives a file, and each thing
/// assumed for it is said in the file, in the drawings and on standard error.
#[test]
fn analyze_says_what_a_simulated_track_assumed() {
    let log = level_1_log("late");
    let (document, told) = beside_level_1(&log, &["--latitude=39.39", "--longitude=-8.29"]);
    let simulated = &document["tracks"][1]["simulated"];
    assert_eq!(simulated["clock_from"], "climb");
    assert_eq!(simulated["clock_bound_s"], Value::Null);
    assert_eq!(document["tracks"][1]["synced"], false);
    assert_eq!(document["pad"]["from"], "launch_site");
    // The site is given and its height isn't: sea level is where the flight was flown from, and isn't
    // said to be the pad's height.
    assert_eq!(document["pad"]["height_m"], Value::Null);
    let assumed: Vec<&str> = simulated["assumed"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect();
    assert_eq!(assumed.len(), 3, "{assumed:?}");
    assert!(assumed[0].contains("has no liftoff to read"), "{assumed:?}");
    assert_eq!(assumed[2], NO_HEIGHT);
    assert!(assumed[0].contains("the two climbs are assumed to pass"));
    assert!(
        assumed[1].contains("No log holds a position"),
        "{assumed:?}"
    );
    assert!(assumed[1].contains("its own launch site"), "{assumed:?}");
    for words in &assumed {
        assert!(told.contains(&format!("note: ghost: {words}")), "{told}");
    }
    assert!(told.contains("HPR Sim's model of the flight, not a measurement"));
    let as_a_barometers = "a column you mapped, is taken as a barometer's. Give --height-reads";
    assert!(told.contains(as_a_barometers), "{told}");
    // The log was started 0.6 s after launch: the guess puts them within half a second.
    let launch_s = column(&document["tracks"][1], "time_s")[0];
    assert!((launch_s + 0.6).abs() < 0.5, "{launch_s}");

    // A pad stated is the launch site too, its height with it unless --elevation gives another;
    // none at all is drawn at 0N 0E and says so.
    let (document, told) = beside_level_1(&log, &["--pad=-33.5,-70.5,1400"]);
    let simulated = &document["tracks"][1]["simulated"];
    let flown_in = simulated["flown_in"].as_str().unwrap();
    let from = "from 33.50000° S, 70.50000° W, 1400 m above sea level";
    assert!(flown_in.contains(from), "{flown_in}");
    assert!(
        told.contains("is launched from 1400 m, the pad's height as --pad states it"),
        "{told}"
    );
    let assumed = simulated["assumed"].as_array().unwrap();
    assert_eq!(assumed.len(), 2, "{assumed:?}");
    assert!(!assumed.contains(&Value::from(NO_HEIGHT)), "{assumed:?}");
    // A site and its height are the pad's.
    let site = [
        "--latitude=39.74",
        "--longitude=-104.99",
        "--elevation=1600",
    ];
    let (high, _) = beside_level_1(&log, &site);
    assert_eq!(high["pad"]["height_m"], 1600.0);
    let (document, _) = beside_level_1(&log, &["--pad=-33.5,-70.5,1400", "--elevation", "0"]);
    let simulated = &document["tracks"][1]["simulated"];
    let flown_in = simulated["flown_in"].as_str().unwrap();
    assert!(flown_in.contains(" 0 m above sea level"), "{flown_in}");
    let another = simulated["assumed"][2].as_str().unwrap();
    assert!(another.contains("stated as 1400 m. So the air it flew in"));
    assert!(
        simulated["assumed"][1]
            .as_str()
            .unwrap()
            .contains("the pad as stated")
    );

    // No height a log gives is taken for the pad's. A tracker's log has no liftoff, so its first may
    // be in flight: the note gives it, to be typed in.
    let folder = tempfile::tempdir().unwrap();
    let tracker = |from_s: f64| {
        let mut rows = String::from("Time (s),GPS altitude (m),Latitude (deg),Longitude (deg)\n");
        let tracked = std::fs::read_to_string(level_1_log("tracked")).unwrap();
        for line in tracked.lines().skip(1) {
            let cells: Vec<&str> = line.split(',').collect();
            let time_s: f64 = cells[0].parse().unwrap();
            if !cells[2].is_empty() && time_s >= from_s {
                let height_m = 1400.0 + cells[1].parse::<f64>().unwrap();
                rows += &format!("{time_s},{height_m},{},{}\n", cells[2], cells[3]);
            }
        }
        let path = folder.path().join(format!("from-{from_s}.csv"));
        std::fs::write(&path, rows).unwrap();
        path.to_string_lossy().into_owned()
    };
    for (from_s, first_m) in [(0.0, "1400"), (8.0, "")] {
        let (document, told) = beside_level_1(&tracker(from_s), &[]);
        assert!(!told.contains(as_a_barometers), "{told}");
        let simulated = &document["tracks"][1]["simulated"];
        let flown_in = simulated["flown_in"].as_str().unwrap();
        assert!(flown_in.contains(" 0 m above sea level"), "{flown_in}");
        let note = "give the field's height with --elevation. The receiver's first height is ";
        let given = told.split(note).nth(1).unwrap_or_else(|| panic!("{told}"));
        assert!(given.starts_with(first_m), "{given}");
        // What the note says to type is what it read, and flies from there.
        let option = given.split("give ").nth(1).unwrap().lines().next().unwrap();
        let said = simulated["assumed"].to_string();
        assert!(said.contains("The receiver's first height is "), "{said}");
        assert!(said.contains(NO_HEIGHT), "{said}");
        let (document, told) = beside_level_1(&tracker(from_s), &[option]);
        let simulated = &document["tracks"][1]["simulated"];
        let flown_in = simulated["flown_in"].as_str().unwrap();
        let height_m = option.strip_prefix("--elevation=").unwrap();
        assert!(
            flown_in.contains(&format!(" {height_m} m above sea level")),
            "{flown_in}"
        );
        assert!(!told.contains("launched from sea level"), "{told}");
        let said = simulated["assumed"].to_string();
        assert!(!said.contains("The receiver's "), "{said}");
    }
    let (document, _) = beside_level_1(&tracker(0.0), &[]);
    assert_eq!(document["tracks"][1]["simulated"]["clock_from"], "climb");

    // Nor is one from before a liftoff that is read, with a place given for the site or not.
    let both = {
        let tracked = std::fs::read_to_string(level_1_log("tracked")).unwrap();
        let mut rows = String::new();
        for (row, line) in tracked.lines().enumerate() {
            let cells: Vec<&str> = line.split(',').collect();
            let height = match cells[1].parse::<f64>() {
                Err(_) if row == 0 => "GPS altitude (m)".to_owned(),
                Ok(up_m) if !cells[2].is_empty() => format!("{}", 1400.0 + up_m),
                _ => String::new(),
            };
            rows += &format!("{line},{height}\n");
        }
        let path = folder.path().join("both.csv");
        std::fs::write(&path, rows).unwrap();
        path.to_string_lossy().into_owned()
    };
    for site in [&[][..], &["--latitude=39.39", "--longitude=-8.29"][..]] {
        let (document, told) = beside_level_1(&both, site);
        let simulated = &document["tracks"][1]["simulated"];
        assert_eq!(simulated["clock_from"], "liftoff");
        let flown_in = simulated["flown_in"].as_str().unwrap();
        assert!(flown_in.contains(" 0 m above sea level"), "{flown_in}");
        let offered = "The receiver's first height is 1400 m. If the rocket stood on the pad there, \
                       give --elevation=1400";
        assert!(told.contains(offered), "{told}");
    }

    // A logger that restarted in the climb, its receiver still running, and set its zero there, after
    // six samples at one height (three alone may be bad ones, and show no pad): the zero reads as a
    // liftoff, so the height is offered as the receiver's first and no more.
    let restarted = {
        let tracked = std::fs::read_to_string(level_1_log("tracked")).unwrap();
        let mut rows = String::from(
            "Time (s),Barometric altitude AGL (m),Latitude (deg),Longitude (deg),GPS altitude (m)\n",
        );
        let mut since: Vec<f64> = Vec::new();
        for line in tracked.lines().skip(1) {
            let cells: Vec<&str> = line.split(',').collect();
            let (time_s, up_m) = (
                cells[0].parse::<f64>().unwrap(),
                cells[1].parse::<f64>().unwrap(),
            );
            if time_s < 8.1 {
                continue;
            }
            let mut above = String::new();
            if time_s >= 9.6 {
                since.push(up_m);
                let up_m = if since.len() <= 6 {
                    0.0
                } else {
                    up_m - since[5]
                };
                above = format!("{up_m:.2}");
            }
            let height = if cells[2].is_empty() {
                String::new()
            } else {
                format!("{:.2}", 1400.0 + up_m)
            };
            rows += &format!("{time_s},{above},{},{},{height}\n", cells[2], cells[3]);
        }
        let path = folder.path().join("restarted.csv");
        std::fs::write(&path, rows).unwrap();
        path.to_string_lossy().into_owned()
    };
    let (document, told) = beside_level_1(&restarted, &[]);
    let simulated = &document["tracks"][1]["simulated"];
    assert_eq!(simulated["clock_from"], "liftoff");
    let flown_in = simulated["flown_in"].as_str().unwrap();
    assert!(flown_in.contains(" 0 m above sea level"), "{flown_in}");
    assert!(
        told.contains("The receiver's first height is 1999 m"),
        "{told}"
    );

    // Nor a barometer's own above sea level, as an altimeter's `altitude_msl` column.
    let above_sea = {
        let tracked = std::fs::read_to_string(level_1_log("tracked")).unwrap();
        let mut rows = String::from("Time (s),Baro altitude MSL (m)\n");
        for line in tracked.lines().skip(1) {
            let cells: Vec<&str> = line.split(',').collect();
            let height_m = 1500.0 + cells[1].parse::<f64>().unwrap();
            rows += &format!("{},{height_m}\n", cells[0]);
        }
        let path = folder.path().join("above-sea.csv");
        std::fs::write(&path, rows).unwrap();
        path.to_string_lossy().into_owned()
    };
    let options = ["--accept-design-errors", "--no-tip-off"];
    let (document, told) = beside_level_1(&above_sea, &options);
    let simulated = &document["tracks"][1]["simulated"];
    let flown_in = simulated["flown_in"].as_str().unwrap();
    assert!(flown_in.contains(" 0 m above sea level"), "{flown_in}");
    let give = "note: ghost: give the field's height with --elevation\n";
    assert!(told.contains(give), "{told}");
    // The file says what the launch was let off.
    let design = simulated["design"].as_str().unwrap();
    let let_off = ", flown with --accept-design-errors and --no-tip-off";
    assert!(design.ends_with(let_off), "{design}");

    let (document, told) = beside_level_1(&log, &[]);
    assert!(told.contains(give), "{told}");
    assert!(told.contains(NO_HEIGHT), "{told}");
    assert_eq!(document["pad"]["from"], "unknown");
    let place = document["tracks"][1]["simulated"]["assumed"][1].clone();
    assert!(
        place
            .as_str()
            .unwrap()
            .contains("a pad whose place isn't known, flown as if at latitude 0° and longitude 0°")
    );
}

/// The day's air and the kind of height reach the simulated flight: `--temperature` flies it in
/// that air, and `--height-reads height-climbed` gives the height climbed, not the barometer's
/// reading of it, which on a day 20 °C over the standard's is about 7% less.
#[test]
fn analyze_flies_a_ghost_in_the_days_air() {
    let log = level_1_log("tracked");
    let top = |document: &Value| {
        column(&document["tracks"][1], "up_m")
            .into_iter()
            .fold(f64::NAN, f64::max)
    };
    let (standard, _) = beside_level_1(&log, &[]);
    // The log states no height above sea level, so the day's air takes the pad's pressure too.
    let hot = ["--temperature", "35", "--pressure", "1013.25"];
    let climbed = [&hot[..], &["--height-reads", "height-climbed"]].concat();
    let (hot, told) = beside_level_1(&log, &hot);
    // With the pad's own pressure the air is nearly right, whatever the field's height.
    assert!(told.contains("unless the pad's own pressure was given."));
    let (climbed, _) = beside_level_1(&log, &climbed);
    // Nothing checks that a column a person maps is a barometer's, and the file says so. The header of this
    // one names a barometer, and --height-reads would say what a mapping can't.
    let folder = tempfile::tempdir().unwrap();
    let mapping = folder.path().join("m.json");
    let columns = r#"{"header_line": 1, "separator": ",", "decimal_comma": false,
        "clock": 0, "primary": 1, "columns": [
        {"name": "Time (s)", "quantity": null, "unit": "s"},
        {"name": "Barometric altitude AGL (m)", "quantity": "altitude_above_ground", "unit": "m"},
        {"name": "Latitude (deg)", "quantity": null, "unit": null},
        {"name": "Longitude (deg)", "quantity": null, "unit": null}
    ]}"#;
    std::fs::write(&mapping, columns).unwrap();
    let mapping = ["--mapping", mapping.to_str().unwrap()];
    let unstated = "Nothing checks what measured level-1-tracked.csv's height: it is taken as a \
                    barometer's.";
    let said = |more: &[&str]| {
        let (document, _) = beside_level_1(&log, &[&mapping[..], more].concat());
        document["tracks"][1]["simulated"]["assumed"].to_string()
    };
    assert!(said(&[]).contains(unstated));
    assert!(!said(&["--height-reads", "height-climbed"]).contains("what measured"));
    assert_eq!(climbed["tracks"][1]["up_from"], "simulated_height");
    let flown_in = hot["tracks"][1]["simulated"]["flown_in"].as_str().unwrap();
    assert!(flown_in.contains("35"), "{flown_in}");
    // Thinner air drags less, so it climbs higher ...
    assert!(top(&climbed) > top(&standard) + 5.0);
    // ... and the barometer reads each height in the ratio of the two temperatures at the pad,
    // 288.15 K to 308.15 K, as both columns fall 6.5 °C a kilometer.
    let ratio = top(&hot) / top(&climbed);
    assert!((ratio - 288.15 / 308.15).abs() < 1e-3, "{ratio}");
    // So the track's top on a warm day is under the apogee `hpr sim` gives: the ghost page's two, which it rounds.
    let day = [
        "--temperature",
        "35",
        "--pressure",
        "850",
        "--elevation",
        "1400",
    ];
    let (beside, _) = beside_level_1(&log, &day);
    assert_eq!(format!("{:.0}", top(&beside)), "1099");
    // Its options are the design's own, after --design.
    let flown = hpr(&[&["sim"], &LEVEL_1_LAUNCH[1..], &day].concat());
    let said = text(&flown.stdout);
    assert!(said.contains("1217.4 m (3994 ft) above the site"), "{said}");
}

/// A simulated track warns of each known issue its flight meets, as `hpr sim` of the same launch
/// does and in its order.
#[test]
fn analyze_warns_of_a_simulated_tracks_known_issues() {
    let (_, told) = beside_level_1(&level_1_log("tracked"), &[]);
    let warned: Vec<u64> = told
        .lines()
        .filter(|line| line.starts_with("warning: ghost, simulated flight, "))
        .map(|line| {
            let number = line.split("issue #").nth(1).unwrap();
            number.split(':').next().unwrap().parse().unwrap()
        })
        .collect();
    let mut sim = vec!["sim", LEVEL_1_LAUNCH[1], "--offline"];
    sim.extend(&LEVEL_1_LAUNCH[2..]);
    sim.extend(["--latitude=39.39", "--longitude=-8.29"]);
    let flown = json(&sim, 0, "sim.schema.json");
    let met: Vec<u64> = flown["issues"]
        .as_array()
        .unwrap()
        .iter()
        .map(|issue| issue["issue"].as_u64().unwrap())
        .collect();
    assert!(met.contains(&172), "{met:?}");
    assert_eq!(warned, met);
}

/// One simulated flight goes beside several logs, last, lined up with the first; and `--weather`
/// flies it through a profile, which `--temperature` can't do for several logs.
#[test]
fn analyze_lays_one_simulated_flight_beside_several_logs_in_a_profiles_air() {
    let folder = tempfile::tempdir().unwrap();
    let profile = folder.path().join("profile.json");
    let profile = profile.to_str().unwrap();
    let recording = repo_file("crates/hpr-net/tests/fixtures/replay/open-meteo-historical.json");
    let mut weather = vec!["weather", "open-meteo", "--time", "2025-06-21T15:30Z"];
    weather.extend(["--from", &recording, "--output", profile]);
    json(&weather, 0, "weather.schema.json");
    let log = level_1_log("tracked");
    let out = folder.path().join("g.json").to_string_lossy().into_owned();
    // The profile's own wind, so not `--wind`; its ground is at 1,400 m, which has to be given.
    let mut args = vec!["analyze", &log, &log, "--ghost", &out];
    args.extend(&LEVEL_1_LAUNCH[..2]);
    args.extend(["--weather", profile]);
    let output = hpr(&args);
    assert_ne!(output.status.code(), Some(0));
    let said = text(&output.stderr);
    assert!(
        said.contains("--weather: sea level lies outside the heights of ")
            && said.contains("and the field's height isn't given")
            && said.contains("help: give the field's height above sea level in meters with --elev"),
        "{said}"
    );
    args.extend(["--elevation", "1400"]);
    let output = hpr(&args);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let document: Value = serde_json::from_str(&std::fs::read_to_string(&out).unwrap()).unwrap();
    validate("ghost.schema.json", &document);
    let tracks = document["tracks"].as_array().unwrap();
    assert_eq!(tracks.len(), 3);
    assert_eq!(tracks[0]["simulated"], Value::Null);
    assert_eq!(tracks[1]["simulated"], Value::Null);
    let simulated = &tracks[2]["simulated"];
    assert_eq!(simulated["clock_from"], "liftoff");
    let flown_in = simulated["flown_in"].as_str().unwrap();
    assert!(
        flown_in.contains("the weather profile profile.json")
            && flown_in.contains(" 1400 m above sea level"),
        "{flown_in}"
    );
}

/// The simulated flight's options need `--design`, and `--design` a ghost file; what can't be read
/// or drawn is refused before anything is written, the design itself included.
#[test]
fn analyze_refuses_a_simulated_flight_it_cannot_lay() {
    let folder = tempfile::tempdir().unwrap();
    let out = folder.path().join("g.json").to_string_lossy().into_owned();
    let log = level_1_log("tracked");
    let design = LEVEL_1_LAUNCH[1];
    let refused = |args: &[&str], why: &str| {
        let output = hpr(args);
        assert_ne!(output.status.code(), Some(0), "{args:?}");
        let said = text(&output.stderr);
        assert!(said.contains(why), "{args:?}: {said}");
        assert!(output.stdout.is_empty(), "{args:?}");
        assert!(!folder.path().join("g.json").exists(), "{args:?}");
    };
    refused(&["analyze", &log, "--design", design], "--ghost");
    refused(
        &["analyze", &log, "--ghost", &out, "--wind", "3"],
        "--design",
    );
    refused(
        &[
            "analyze",
            &log,
            "--ghost",
            &out,
            "--height-reads",
            "barometer",
        ],
        "--design",
    );
    let beside = ["analyze", &log, "--ghost", &out, "--design", design];
    let with = |more: &[&'static str]| [&beside[..], more].concat();
    refused(
        &with(&["--pad", "39.39,-8.29", "--latitude", "39.39"]),
        "cannot be used with",
    );
    refused(&with(&["--stages"]), "cannot be used with");
    // Half a place would leave the other half at 0, thousands of kilometers off.
    refused(&with(&["--latitude", "39.39"]), "--longitude");
    refused(&with(&["--longitude=-8.29"]), "--latitude");
    // A high field's own pressure needs the field's height, which this log doesn't give.
    let of_a_high_field = ["--temperature", "30", "--pressure", "850"];
    refused(
        &with(&of_a_high_field),
        "--pressure 850: the field's height isn't given",
    );
    refused(&with(&of_a_high_field), "with --elevation");
    let (document, _) = beside_level_1(
        &log,
        &[&of_a_high_field[..], &["--elevation=1450"]].concat(),
    );
    let flown_in = document["tracks"][1]["simulated"]["flown_in"].clone();
    assert!(flown_in.as_str().unwrap().contains("850.0 hPa (entered)"));
    refused(
        &["analyze", &log, "--ghost", &out, "--design", "none.ork"],
        "there is no such file",
    );
    // A design is a file it reads, so it never writes over one.
    let copy = folder.path().join("design.json");
    std::fs::copy(design, &copy).unwrap();
    let copied = copy.to_string_lossy().into_owned();
    refused(
        &["analyze", &log, "--ghost", &copied, "--design", &copied],
        "write over it",
    );
    assert_eq!(
        std::fs::read(&copy).unwrap(),
        std::fs::read(design).unwrap()
    );
}

/// #1817: a ghost file of a log whose first position may not be the rocket's warns so, on
/// standard error after the readings' warnings, with the issues' help line; a log with one
/// position doesn't, nor the same log without a ghost file. (Beside another log the warning
/// would name its log, but a GNSS-only log like these has no liftoff to share a timeline by.)
#[test]
fn analyze_warns_when_a_ghosts_first_position_may_not_be_the_rockets() {
    let folder = tempfile::tempdir().unwrap();
    let ghost = folder.path().join("g.json").to_string_lossy().into_owned();
    let station = repo_file("crates/hpr-flightdata/tests/samples/fwgps-ground-station-lora.csv");
    let tracked = repo_file("validation/fixtures/logs/ghost/invented-tracked.csv");
    let warning = "warning: ghost, issue #1817: ";
    let run = |args: &[&str]| {
        let output = hpr(args);
        assert_eq!(output.status.code(), Some(0), "{args:?}: {output:?}");
        text(&output.stderr)
    };
    let warned = run(&["analyze", &station, "--ghost", &ghost]);
    assert_eq!(warned.matches(warning).count(), 1, "{warned}");
    assert!(
        warned.ends_with(
            "help: issues: https://github.com/nrdptel/fusionspace-eridanus/issues/<number>\n"
        ),
        "{warned}"
    );
    // Without a ghost file, no ghost's warning.
    assert!(!run(&["analyze", &station]).contains("#1817"));
    // One position: none.
    assert!(!run(&["analyze", &tracked, "--ghost", &ghost]).contains("#1817"));
}

/// Every real flight log in RocketPy's repository with an altitude or a GNSS track
/// ([`rocketpy_rockets`]), by the command a person would type; `cargo xtask ghost --check` reads
/// their files back with outside readers.
#[test]
fn analyze_writes_a_ghost_of_each_of_rocketpys_logs() {
    let Some(rockets) = rocketpy_rockets() else {
        return;
    };
    let mappings = root().join("validation/fixtures/logs/rocketpy-mappings");
    let folder = tempfile::tempdir().unwrap();
    let out = folder.path().join("g.json").to_string_lossy().into_owned();
    let own = [
        "NDRT_2020/ndrt_2020_flight_data.csv",
        "andromeda/flight_data.csv",
        "juno3/cots_altimeter.csv",
        "prometheus/2022-06-24-serial-5115-flight-0001-TeleMetrum.csv",
        "prometheus/2022-06-24-serial-6583-flight-0003-TeleMega.csv",
    ];
    let mapped = [
        "EPFL_Bella_Lui/bella_lui_flight_data_filtered.csv",
        "astg/altimeter_halcyon.csv",
        "astg/gnss_halcyon.csv",
        "astra/flight_data.csv",
        "camoes/flight_data.csv",
        "camoes/gnss_flight.csv",
        "erebus11/flight_data_filtered.csv",
        "genesis/flight_data_faraday.csv",
        "genesis/gnss_faraday.csv",
        "hedy/cats_tust/filteredDataInfo.csv",
        "hedy/cats_tust/flightInfo.csv",
        "hedy/cats_tust/gnssInfo.csv",
        "juno3/cots_GNSS.csv",
        "juno3/srad_telemetry.csv",
        "lince/main_data.csv",
        "polito/altimeter_cavour.csv",
        "valkyrie/flightInfo_merged.csv",
    ];
    assert_eq!(own.len() + mapped.len(), 22);
    for path in own.iter().chain(&mapped) {
        let log = rockets.join(path).to_string_lossy().into_owned();
        let mut args = vec!["analyze", log.as_str(), "--json", "--ghost", out.as_str()];
        let stem = path.trim_end_matches(".csv").replace('/', "-");
        let mapping = mappings
            .join(format!("{stem}.json"))
            .to_string_lossy()
            .into_owned();
        if mapped.contains(path) {
            args.extend(["--mapping", mapping.as_str()]);
        }
        let output = hpr(&args);
        assert_eq!(output.status.code(), Some(0), "{path}: {output:?}");
        let document: Value =
            serde_json::from_str(&std::fs::read_to_string(&out).unwrap()).unwrap();
        validate("ghost.schema.json", &document);
        let track = &document["tracks"][0];
        let has = |key: &str| {
            track[key]
                .as_array()
                .unwrap()
                .iter()
                .any(|value| !value.is_null())
        };
        assert!(has("up_m") || has("east_m"), "{path} holds no track");
    }
}

#[test]
fn analyze_refuses_a_ghost_it_cannot_write_before_reading_anything() {
    let log = repo_file("validation/fixtures/logs/two-logs/first-board.csv");
    let folder = tempfile::tempdir().unwrap();
    let out = folder.path().join("g.json").to_string_lossy().into_owned();
    // The extension picks the format; a log that isn't there isn't reached.
    let output = hpr(&["analyze", "no-such-file.csv", "--ghost", "g.kml"]);
    assert_eq!(output.status.code(), Some(1));
    assert!(
        text(&output.stderr).contains("extension picks its format"),
        "{output:?}"
    );
    for (pad, why) in [
        ("100,0", "not a place"),
        ("40", "not a place"),
        ("forty,0", "not a place"),
        ("40,0,1,2", "not a place"),
        ("40,0,inf", "not a place"),
        ("40,0,1e300", "not a place"),
        ("nan,0", "not a place"),
        ("", "not a place"),
    ] {
        let output = hpr(&["analyze", &log, "--ghost", &out, "--pad", pad]);
        assert_eq!(output.status.code(), Some(1), "{pad}");
        assert!(text(&output.stderr).contains(why), "{pad}: {output:?}");
        assert!(!folder.path().join("g.json").exists(), "{pad}");
    }
    // A pad is for a ghost file.
    let output = hpr(&["analyze", &log, "--pad", "40,0"]);
    assert_ne!(output.status.code(), Some(0));
    // A southern, western pad, stated, is taken; no fixes, so nothing else says where it is.
    let output = hpr(&["analyze", &log, "--ghost", &out, "--pad", "-33.5,-70.5,500"]);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let document: Value = serde_json::from_str(&std::fs::read_to_string(&out).unwrap()).unwrap();
    assert_eq!(document["pad"]["from"], "stated");
    assert_eq!(document["pad"]["latitude_deg"], -33.5);
    assert_eq!(document["pad"]["height_m"], 500.0);
    // A folder that isn't there says so, and the log's readings aren't printed for nothing.
    let missing = folder
        .path()
        .join("no/g.czml")
        .to_string_lossy()
        .into_owned();
    let output = hpr(&["analyze", &log, "--ghost", &missing]);
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
}

#[test]
fn analyze_refuses_what_it_cannot_read() {
    let folder = tempfile::tempdir().unwrap();
    let missing = folder.path().join("none.pf2");
    let document = json_error(&["analyze", missing.to_str().unwrap()], 1, "input");
    // In words, with what to do, the same on all three systems.
    assert!(
        said(&document).starts_with(&format!(
            "{}: there is no such file\nhelp: check the name",
            missing.to_str().unwrap()
        )),
        "{document:#}"
    );

    // A design given as the log is named as one before any reader tries it.
    let design = repo_file("validation/fixtures/ork/pod-flights/pods-none.ork");
    let document = json_error(&["analyze", &design], 1, "input");
    assert!(
        said(&document).contains("this is a design file, not a flight log")
            && said(&document).contains("hpr analyze takes one only as --design"),
        "{document:#}"
    );

    let archive = folder.path().join("logs.zip");
    std::fs::write(&archive, b"PK\x03\x04 not a whole archive").unwrap();
    let document = json_error(&["analyze", archive.to_str().unwrap()], 1, "input");
    assert!(
        said(&document).contains("zip archive")
            && said(&document).contains("help: unpack the archive and give the log inside it"),
        "{document:#}"
    );

    let broken = folder.path().join("broken.pf2");
    std::fs::write(&broken, "PerfectFlite Pnut\n0.00, 0, 0\n0.00, 1, 0\n").unwrap();
    let output = hpr(&["analyze", broken.to_str().unwrap()]);
    assert_eq!(output.status.code(), Some(1));
    let message = text(&output.stderr);
    assert!(
        message.contains(".pf2 line 3: the time 0 s doesn't come after"),
        "{message}"
    );

    // A comment in another encoding than UTF-8 doesn't refuse the flight.
    let latin = folder.path().join("latin.pf2");
    let mut bytes = std::fs::read(root().join(SYNTHETIC_LOG)).unwrap();
    let at = bytes.windows(9).position(|w| w == b"Comments:").unwrap() + 10;
    bytes.splice(at..at, *b"caf\xe9 ");
    std::fs::write(&latin, bytes).unwrap();
    let document = json(
        &["analyze", latin.to_str().unwrap()],
        0,
        "analyze.schema.json",
    );
    assert_eq!(document["apogee"]["status"], "read");

    // A PerfectFlite log named otherwise is read by its first line.
    let renamed = folder.path().join("flight.txt");
    std::fs::copy(root().join(SYNTHETIC_LOG), &renamed).unwrap();
    let document = json(
        &["analyze", renamed.to_str().unwrap()],
        0,
        "analyze.schema.json",
    );
    assert_eq!(document["apogee"]["status"], "read");
}

/// The invented logger's files beside each other (M7.1d2): its table, binary records and console
/// capture, and a GPS tracker's table, each with the mapping or layout that reads it.
const OWN_LOGGER: &str = "validation/fixtures/logs/own-logger";

/// Each invented log, with `--mapping` or `--layout` and the file that reads it.
const OWN_LOGS: [(&str, &str, &str); 4] = [
    ("flight.csv", "--mapping", "flight.mapping.json"),
    ("gps-track.csv", "--mapping", "gps-track.mapping.json"),
    ("flight.bin", "--layout", "flight.layout.json"),
    (
        "flight-capture.txt",
        "--layout",
        "flight-capture.layout.json",
    ),
];

/// The library's record of an invented log, read as `hpr analyze` reads it.
fn own_record(log: &str, how: &str, file: &str) -> hpr::hpr_flightdata::log::FlightLog {
    use hpr::hpr_flightdata::custom;
    let folder = root().join(OWN_LOGGER);
    let bytes = std::fs::read(folder.join(log)).unwrap();
    let text = std::fs::read_to_string(folder.join(file)).unwrap();
    match how {
        "--mapping" => {
            custom::read_by_mapping(&bytes, &custom::mapping_from_json(&text).unwrap(), None)
        }
        _ => custom::read_by_layout(&bytes, &custom::layout_from_json(&text).unwrap()),
    }
    .unwrap()
}

/// Holds a record `hpr analyze --record` printed to the library's, channel by channel, then
/// whole: the same file read by the same mapping or layout is the same record on both surfaces.
fn same_record(printed: &Value, library: &hpr::hpr_flightdata::log::FlightLog, what: &str) {
    let mut printed = printed.clone();
    let tool = printed.as_object_mut().unwrap().remove("tool");
    assert!(
        tool.is_some(),
        "{what}: the record is stamped as every JSON output is"
    );
    let library = serde_json::to_value(library).unwrap();
    let channels = printed["channels"].as_array().unwrap();
    let expected = library["channels"].as_array().unwrap();
    assert_eq!(channels.len(), expected.len(), "{what}: the channels");
    for (channel, expected) in channels.iter().zip(expected) {
        assert_eq!(
            channel, expected,
            "{what}: the channel {}",
            expected["column"]
        );
    }
    assert_eq!(printed, library, "{what}");
}

/// The invented logger's table, records and capture, and the GPS tracker's table, read by the
/// command with their mapping or layout, are the library's records channel by channel; the
/// table's mapping marks its primary track, which the readings are taken from, and the GPS
/// table's marks none.
#[test]
fn analyze_reads_an_own_loggers_files_by_their_mapping_or_layout() {
    for (log, how, file) in OWN_LOGS {
        let path = repo_file(&format!("{OWN_LOGGER}/{log}"));
        let description = repo_file(&format!("{OWN_LOGGER}/{file}"));
        let output = hpr(&["analyze", &path, how, &description, "--record"]);
        assert_eq!(output.status.code(), Some(0), "{log}: {output:?}");
        assert!(output.stderr.is_empty(), "{log}: {}", text(&output.stderr));
        let printed: Value = serde_json::from_slice(&output.stdout).unwrap();
        validate("analyze-record.schema.json", &printed);
        let library = own_record(log, how, file);
        same_record(&printed, &library, log);
        // `--json` changes nothing: the record is JSON either way.
        let output = hpr(&["analyze", &path, how, &description, "--record", "--json"]);
        assert_eq!(
            serde_json::from_slice::<Value>(&output.stdout).unwrap(),
            printed
        );

        let document = json(
            &["analyze", &path, how, &description],
            0,
            "analyze.schema.json",
        );
        let read_by = if how == "--mapping" {
            "mapping"
        } else {
            "layout"
        };
        assert_eq!(
            document["log"][read_by],
            description.as_str(),
            "{document:#}"
        );
        assert_eq!(document["log"]["samples"], library.time_s.len());
        let names: Vec<&str> = library.channels.iter().map(|c| c.column.as_str()).collect();
        let listed: Vec<&str> = document["log"]["channels"]
            .as_array()
            .unwrap()
            .iter()
            .map(|c| c["column"].as_str().unwrap())
            .collect();
        assert_eq!(listed, names, "{log}");
        // The readings are the library's, from the barometer's altitude or the pressure, and none
        // from a GPS tracker's: its receiver's altitude lags a climb.
        let read = hpr::hpr_flightdata::readings::read(&library);
        for (name, reading) in [
            ("liftoff", serde_json::to_value(&read.liftoff)),
            ("apogee", serde_json::to_value(&read.apogee)),
            ("max_speed", serde_json::to_value(&read.max_speed)),
            ("landing", serde_json::to_value(&read.landing)),
        ] {
            for (key, value) in reading.unwrap().as_object().unwrap() {
                assert_eq!(&document[name][key], value, "{log} {name} {key}");
            }
        }
        let (source, apogee) = match log {
            "flight.csv" => ("barometer", "read"),
            "gps-track.csv" => ("gnss", "withheld"),
            _ => ("pressure", "read"),
        };
        assert_eq!(document["method"]["source"], source, "{log}");
        assert_eq!(document["apogee"]["status"], apogee, "{log}");
        if apogee == "withheld" {
            assert_eq!(document["apogee"]["reason"], "receiver_lag", "{log}");
        }
        // The same file as Windows PowerShell 5.1 writes `>` output, UTF-16 with its mark, and
        // as UTF-8 with a mark, reads the same record.
        let folder = tempfile::tempdir().unwrap();
        let written = std::fs::read_to_string(root().join(OWN_LOGGER).join(file)).unwrap();
        let utf16: Vec<u8> = [0xFF, 0xFE]
            .into_iter()
            .chain(written.encode_utf16().flat_map(u16::to_le_bytes))
            .collect();
        let marked = [&[0xEF, 0xBB, 0xBF][..], written.as_bytes()].concat();
        for (name, bytes) in [("utf16.json", utf16), ("marked.json", marked)] {
            let copy = folder.path().join(name);
            std::fs::write(&copy, bytes).unwrap();
            let output = hpr(&["analyze", &path, how, copy.to_str().unwrap(), "--record"]);
            assert_eq!(output.status.code(), Some(0), "{log}, {name}: {output:?}");
            same_record(
                &serde_json::from_slice(&output.stdout).unwrap(),
                &library,
                name,
            );
        }
    }
    let flight = own_record("flight.csv", "--mapping", "flight.mapping.json");
    assert_eq!(flight.time_s.len(), 251);
    // The invented flight's apogee, 1,345.2 ft, is the primary track's highest sample.
    let top = flight.altitude_m.iter().copied().fold(f64::MIN, f64::max);
    assert!((top - 1345.2 * 0.3048).abs() < 1e-9, "{top}");
    let gps = own_record("gps-track.csv", "--mapping", "gps-track.mapping.json");
    assert!(gps.time_s.is_empty() && gps.altitude_m.is_empty());
    let text = text_ok(&[
        "analyze",
        &repo_file(&format!("{OWN_LOGGER}/gps-track.csv")),
        "--mapping",
        &repo_file(&format!("{OWN_LOGGER}/gps-track.mapping.json")),
    ]);
    assert!(
        text.contains(
            "no primary track: each channel on its own clock\n4 channels: Lat \
             (latitude), Lon (longitude), GPS Alt (m) (GNSS altitude), Sats (number)\n"
        ),
        "{text}"
    );
}

/// `--print-mapping` prints what a table's header states as a mapping that reads back as the
/// library's, unstamped, and the notes and what to do next on standard error; with `--json`,
/// standard error stays empty.
#[test]
fn analyze_prints_a_tables_header_as_a_mapping_to_edit() {
    use hpr::hpr_flightdata::custom;
    let path = repo_file(&format!("{OWN_LOGGER}/flight.csv"));
    // The guide shows the table's first lines as the file holds them.
    let table = std::fs::read_to_string(&path).unwrap();
    let first: String = table
        .lines()
        .take(3)
        .map(|line| format!("{line}\n"))
        .collect();
    let guide = std::fs::read_to_string(root().join("docs/your-own-logger.md")).unwrap();
    assert!(guide.contains(&format!("```text\n{first}```\n")), "{first}");
    let printed = streams(&["analyze", &path, "--print-mapping"]);
    let mapping = custom::mapping_from_json(&printed.out).unwrap();
    let (expected, notes) = custom::header_mapping(&std::fs::read(&path).unwrap(), None).unwrap();
    assert_eq!(mapping, expected);
    assert_eq!(mapping.primary, None);
    assert_eq!(notes.len(), 1, "{notes:?}");
    assert!(
        printed.err.contains(&format!("note: {}", notes[0])),
        "{}",
        printed.err
    );
    assert!(
        printed.err.contains("Set \"primary\" to the column"),
        "{}",
        printed.err
    );
    let value: Value = serde_json::from_str(&printed.out).unwrap();
    assert!(value.get("tool").is_none(), "{value:#}");
    validate("analyze-mapping.schema.json", &value);
    let output = hpr(&["analyze", &path, "--print-mapping", "--json"]);
    assert_eq!(output.status.code(), Some(0));
    assert!(output.stderr.is_empty(), "{}", text(&output.stderr));
    assert_eq!(text(&output.stdout), printed.out);
    // The edited mapping the folder holds reads the same file.
    let edited =
        std::fs::read_to_string(root().join(OWN_LOGGER).join("flight.mapping.json")).unwrap();
    let edited = custom::mapping_from_json(&edited).unwrap();
    assert_eq!(edited.columns.len(), mapping.columns.len());
    assert_eq!(edited.header_line, mapping.header_line);
    assert_eq!(edited.primary, Some(1));
    validate(
        "analyze-layout.schema.json",
        &serde_json::from_str(
            &std::fs::read_to_string(root().join(OWN_LOGGER).join("flight-capture.layout.json"))
                .unwrap(),
        )
        .unwrap(),
    );
}

/// A control character from a file, such as an escape in a column's name or a mapping's value,
/// reaches the terminal as `?`: in the text output and in every message line.
#[test]
fn analyze_shows_a_files_control_characters_as_question_marks() {
    let folder = tempfile::tempdir().unwrap();
    let name = "\u{1b}[31mAlt\u{7} (ft)";
    let table = folder.path().join("escape.csv");
    std::fs::write(&table, format!("Time (ms),{name}\n0,0\n200,10\n400,20\n")).unwrap();
    let mapping = |quantity: &str| {
        serde_json::json!({
            "header_line": 1,
            "separator": ",",
            "decimal_comma": false,
            "clock": 0,
            "primary": 1,
            "columns": [
                {"name": "Time (ms)", "quantity": null, "unit": "ms"},
                {"name": name, "quantity": quantity, "unit": "ft"},
            ],
        })
        .to_string()
    };
    let read = |quantity: &str| {
        let file = folder.path().join("escape.json");
        std::fs::write(&file, mapping(quantity)).unwrap();
        let output = hpr(&[
            "analyze",
            table.to_str().unwrap(),
            "--mapping",
            file.to_str().unwrap(),
        ]);
        (
            output.status.code(),
            text(&output.stdout),
            text(&output.stderr),
        )
    };
    let (status, out, err) = read("altitude_above_ground");
    assert_eq!(status, Some(0), "{err}");
    assert!(
        out.contains("1 channel: ?[31mAlt? (ft) (altitude above ground)"),
        "{out}"
    );
    let (status, out, err) = read("\u{1b}]0;title\u{7}");
    assert_eq!(status, Some(1), "{err}");
    assert!(out.is_empty(), "{out}");
    assert!(err.contains("unknown variant `?]0;title?`"), "{err}");
    for printed in [&out, &err] {
        assert!(!printed.contains(['\u{1b}', '\u{7}']), "{printed:?}");
    }
}

/// A mapping or a layout that fails is refused naming the field, its path in the JSON, and the
/// options that need each other or exclude each other are refused before anything is read.
#[test]
fn analyze_refuses_a_mapping_or_layout_naming_the_field() {
    let folder = tempfile::tempdir().unwrap();
    let path = repo_file(&format!("{OWN_LOGGER}/flight.csv"));
    let mapping =
        std::fs::read_to_string(root().join(OWN_LOGGER).join("flight.mapping.json")).unwrap();
    let refused = |name: &str, text: &str, how: &str, log: &str| {
        let file = folder.path().join(name);
        std::fs::write(&file, text).unwrap();
        let document = json_error(&["analyze", log, how, file.to_str().unwrap()], 1, "input");
        said(&document)
    };
    let said = refused(
        "unit.json",
        &mapping.replace("\"ft\"", "3"),
        "--mapping",
        &path,
    );
    // The words the guide quotes (docs/your-own-logger.md), line and column included.
    assert!(
        said.contains(
            "unit.json: column mapping: `columns[1].unit`: invalid type: integer `3`, expected a \
             string at line 16 column 15"
        ),
        "{said}"
    );
    assert!(
        said.contains("schema/cli/analyze-mapping.schema.json lists every field"),
        "{said}"
    );
    let said = refused(
        "key.json",
        &mapping.replace("\"primary\"", "\"primry\""),
        "--mapping",
        &path,
    );
    assert!(
        said.contains("column mapping: unknown field `primry`"),
        "{said}"
    );
    let said = refused(
        "clock.json",
        &mapping.replace("\"primary\": 1", "\"primary\": 0"),
        "--mapping",
        &path,
    );
    assert!(
        said.contains(
            "flight.csv: column mapping: the primary track, \"Time (ms)\", is the clock's column"
        ),
        "{said}"
    );
    let layout =
        std::fs::read_to_string(root().join(OWN_LOGGER).join("flight.layout.json")).unwrap();
    let records = repo_file(&format!("{OWN_LOGGER}/flight.bin"));
    let said = refused(
        "kind.json",
        &layout.replace("\"f32\"", "\"float\""),
        "--layout",
        &records,
    );
    assert!(
        said.contains("kind.json: record layout: `fields[1].kind`: unknown variant `float`"),
        "{said}"
    );
    let capture = repo_file(&format!("{OWN_LOGGER}/flight-capture.txt"));
    let said = refused("block.json", &layout, "--layout", &capture);
    assert!(
        said.contains("its blocks \"flight\". The layout must name the block"),
        "{said}"
    );

    let document = json_error(&["analyze", &path, "--sheet", "0"], 1, "input");
    assert!(
        said_of(&document).contains("the file holds one record, not a workbook's sheets"),
        "{document:#}"
    );
    let document = json_error(
        &[
            "analyze",
            &path,
            "--mapping",
            &repo_file(&format!("{OWN_LOGGER}/flight.mapping.json")),
            "--sheet",
            "0",
        ],
        1,
        "input",
    );
    assert!(
        said_of(&document).contains("a sheet is named, and the file isn't an `.xlsx` or `.xls`")
    );
    for conflict in [
        vec!["--print-mapping", "--record"],
        vec!["--mapping", "a.json", "--layout", "b.json"],
        vec!["--print-mapping", "--mapping", "a.json"],
        vec!["--recording", "0", "--sheet", "0"],
        vec!["--recording", "0", "--mapping", "a.json"],
        vec!["--fip-header", "a.json", "--mapping", "b.json"],
        vec!["--fip-header", "a.json", "--layout", "b.json"],
        vec!["--sheet", "0", "--layout", "b.json"],
    ] {
        let mut args = vec!["analyze", path.as_str()];
        args.extend(conflict.iter().copied());
        assert_eq!(hpr(&args).status.code(), Some(2), "{args:?}");
    }
}

/// Files of several records, each built and pinned by `fusionspace-hpr-flightdata`'s tests: a
/// workbook of two flights and a sheet of notes, an Entacore AIM dump of two recordings, and a
/// Raven FIP export pasted into a workbook below no header, with the header stated for it.
const SEVERAL: &str = "validation/fixtures/logs/several";

/// A workbook's sheet and a dump's recording are read as chosen, and refused with no choice,
/// naming what to choose; a choice the file doesn't hold is refused the same way.
#[test]
fn analyze_reads_the_sheet_or_recording_chosen() {
    let book = repo_file(&format!("{SEVERAL}/two-flights.xlsx"));
    let said_of_book = said(&json_error(&["analyze", &book], 1, "input"));
    assert!(
        said_of_book
            .contains("2 of the workbook's 3 sheets read as logs, sheets 0 (First), 2 (Second)")
            && said_of_book.contains("help: choose a workbook's sheet with --sheet N"),
        "{said_of_book}"
    );
    // Each sheet's own flight: a coast to 273.5 m on the first, 548.0 m on the second.
    for (sheet, top_m) in [(0, 273.5), (2, 548.0)] {
        let document = json(
            &["analyze", &book, "--sheet", &sheet.to_string()],
            0,
            "analyze.schema.json",
        );
        assert_eq!(document["log"]["sheet"], sheet);
        assert_eq!(document["apogee"]["status"], "read");
        let height_m = document["apogee"]["height_m"].as_f64().unwrap();
        let bound_m = document["apogee"]["bound_m"].as_f64().unwrap();
        assert!((height_m - top_m).abs() <= bound_m, "{document:#}");
    }
    let past = said(&json_error(&["analyze", &book, "--sheet", "3"], 1, "input"));
    assert!(past.contains("has no sheet 3"), "{past}");
    let notes = said(&json_error(&["analyze", &book, "--sheet", "1"], 1, "input"));
    assert!(!notes.contains("choose a workbook's sheet"), "{notes}");

    let dump = repo_file(&format!("{SEVERAL}/two-recordings.dump"));
    let said_of_dump = said(&json_error(&["analyze", &dump], 1, "input"));
    assert!(
        said_of_dump.contains("the dump holds 2 recordings: choose one")
            && said_of_dump.contains("a dump's recording with --recording N"),
        "{said_of_dump}"
    );
    for recording in [0, 1] {
        let document = json(
            &[
                "analyze",
                &dump,
                "--recording",
                &recording.to_string(),
                "--record",
            ],
            0,
            "analyze-record.schema.json",
        );
        assert_eq!(document["format"], "entacore_dump", "{document:#}");
        let note = document["notes"][0].as_str().unwrap();
        assert!(
            note.starts_with(&format!("recording {} of the dump's 2", recording + 1)),
            "{note}"
        );
    }
    let past = said(&json_error(
        &["analyze", &dump, "--recording", "2"],
        1,
        "input",
    ));
    assert!(past.contains("has no recording 2"), "{past}");
    let sheet = said(&json_error(&["analyze", &dump, "--sheet", "0"], 1, "input"));
    assert!(sheet.contains("holds recordings, not sheets"), "{sheet}");
}

/// A FIP export below no header is read under the header stated for it, its altitude in the
/// feet the header names; without it, the workbook holds no sheet any reader takes.
#[test]
fn analyze_reads_a_fip_export_under_its_stated_header() {
    let sheet = repo_file(&format!("{SEVERAL}/fip-below-no-header.xlsx"));
    let header = repo_file(&format!("{SEVERAL}/fip-below-no-header.header.json"));
    let document = json(
        &["analyze", &sheet, "--fip-header", &header],
        0,
        "analyze.schema.json",
    );
    assert_eq!(document["log"]["fip_header"], header.as_str());
    assert_eq!(document["log"]["format"], "raven_fip_csv");
    assert_eq!(document["apogee"]["status"], "read");
    let height_m = document["apogee"]["height_m"].as_f64().unwrap();
    let bound_m = document["apogee"]["bound_m"].as_f64().unwrap();
    assert!((height_m - 273.5).abs() <= bound_m, "{document:#}");

    let unread = said(&json_error(&["analyze", &sheet], 1, "input"));
    assert!(
        unread.contains("none of the layouts") && unread.contains("--fip-header"),
        "{unread}"
    );
    let past = said(&json_error(
        &["analyze", &sheet, "--fip-header", &header, "--sheet", "1"],
        1,
        "input",
    ));
    assert!(
        past.contains("has no sheet 1")
            && past.contains("help: --sheet N, from 0, chooses the sheet"),
        "{past}"
    );
    let folder = tempfile::tempdir().unwrap();
    let typo = folder.path().join("typo.json");
    std::fs::write(&typo, r#"{"header": "a", "pastd": [1]}"#).unwrap();
    let said_of_typo = said(&json_error(
        &["analyze", &sheet, "--fip-header", typo.to_str().unwrap()],
        1,
        "input",
    ));
    assert!(said_of_typo.contains("pastd"), "{said_of_typo}");
}

/// [`said`], for a test whose closure shadows it.
fn said_of(document: &Value) -> String {
    said(document)
}

/// The public Pnut log Debrief ships, where `refs/` has it (`cargo xtask refs fetch`): hpr reads
/// the apogee the logger states to a foot, and sets aside the ejection pulse a Hampel filter keeps.
/// The guide quotes these numbers. The file's upstream terms are unclear, so it is not committed
/// and CI doesn't have it.
#[test]
fn analyze_reads_the_public_pnut_log_as_it_states() {
    use hpr::hpr_flightdata::filter;
    use hpr::hpr_flightdata::perfectflite::{self, FOOT_M};

    let path =
        root().join("refs/fusionspace-debrief/lib/parsers/__fixtures__/perfectflite-pnut.pf2");
    if !path.is_file() {
        eprintln!("skipped: {} isn't fetched", path.display());
        return;
    }
    let document = json(
        &["analyze", path.to_str().unwrap()],
        0,
        "analyze.schema.json",
    );
    let feet = |value: &Value| (value.as_f64().unwrap() / FOOT_M).round();
    assert_eq!(feet(&document["stated"]["apogee_m"]), 1009.0);
    assert_eq!(feet(&document["apogee"]["altitude_m"]), 1010.0);
    assert_eq!(
        feet(&document["apogee"]["highest_sample"]["altitude_m"]),
        1028.0
    );
    assert_eq!(document["liftoff"]["time_s"], 0.4);
    assert_eq!(feet(&document["max_speed"]["speed_m_s"]), 264.0);
    assert_eq!(document["landing"]["status"], "read");
    // The bounds the readings page quotes, rounded up as the text prints them, and the pad at the
    // altimeter's zero, as the log's 0.4 s of it can't place it.
    let up = |value: &Value, places: i32| {
        let scale = 10_f64.powi(places);
        (value.as_f64().unwrap() * scale * (1.0 - 1e-9)).ceil() / scale
    };
    assert_eq!(up(&document["apogee"]["bound_m"], 1), 26.0);
    assert_eq!(up(&document["max_speed"]["bound_m_s"], 1), 29.7);
    assert_eq!(up(&document["liftoff"]["bound_s"], 2), 0.94);
    assert_eq!(document["landing"]["time_s"], 72.75);
    assert_eq!(up(&document["landing"]["bound_s"], 2), 2.84);
    assert_eq!(feet(&document["method"]["pad_altitude_m"]), 0.0);

    // Debrief's Hampel filter, 0.3 s at threshold 4, keeps the pulse: its highest is the pulse's.
    let log = perfectflite::read(&std::fs::read_to_string(&path).unwrap()).unwrap();
    let highest = |trace: &[f64]| trace.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    assert_eq!(
        (highest(&filter::hampel(&log.altitude_m, 3, 4.0)) / FOOT_M).round(),
        1028.0
    );
}

/// A public design taken `.ork` → `.hpr` → `.hprz` (with a file attached) → `.ork`: each file is
/// the library's, byte for byte, and the JSON says what was read and written.
#[test]
fn convert_takes_a_design_through_every_format() {
    use hpr::hpr_format::{self, DesignFile, container};
    let dir = tempfile::tempdir().unwrap();
    let path = |name: &str| dir.path().join(name).to_string_lossy().into_owned();
    let source = root().join("validation/fixtures/ork/loft-demo/demo-multi-config.ork");
    let source = source.to_string_lossy().into_owned();
    let expected = DesignFile::from_ork(&std::fs::read(&source).unwrap())
        .unwrap()
        .value;

    let hpr_file = path("demo.hpr");
    let document = json(&["convert", &source, &hpr_file], 0, "convert.schema.json");
    assert_eq!(document["input"]["format"], "ork");
    assert_eq!(document["output"]["format"], "hpr");
    assert_eq!(document["rocket"], expected.rocket.name.as_str());
    assert_eq!(document["configurations"], 2);
    assert_eq!(document["migrated_from"], Value::Null);
    let written = std::fs::read_to_string(&hpr_file).unwrap();
    assert_eq!(written, hpr_format::to_json(&expected).unwrap());

    let log = path("flight-1.csv");
    std::fs::write(&log, "time_s,altitude_m\n0,0\n").unwrap();
    let hprz_file = path("demo.hprz");
    let document = json(
        &["convert", &hpr_file, &hprz_file, "--attach", &log],
        0,
        "convert.schema.json",
    );
    assert_eq!(document["attachments"], serde_json::json!(["flight-1.csv"]));
    let read = container::read(&std::fs::read(&hprz_file).unwrap()).unwrap();
    assert_eq!(read.value.design, expected);
    assert_eq!(read.value.attachments.len(), 1);
    assert_eq!(read.value.attachments[0].name, "flight-1.csv");
    assert_eq!(read.value.attachments[0].bytes, b"time_s,altitude_m\n0,0\n");

    // A .hprz to a .hprz keeps its attachments; to a .ork, each is named as left out.
    let again = path("again.hprz");
    let document = json(&["convert", &hprz_file, &again], 0, "convert.schema.json");
    assert_eq!(document["attachments"], serde_json::json!(["flight-1.csv"]));
    assert_eq!(
        std::fs::read(&again).unwrap(),
        std::fs::read(&hprz_file).unwrap()
    );
    let ork_file = path("demo.ork");
    let document = json(
        &["convert", &hprz_file, &ork_file],
        0,
        "convert.schema.json",
    );
    assert_eq!(document["warnings"][0]["at"], "flight-1.csv");
    assert_eq!(document["warnings"][0]["kind"], "dropped");
    assert_eq!(
        std::fs::read(&ork_file).unwrap(),
        expected.to_ork().unwrap().value
    );

    // The text says the same.
    let shown = streams(&["convert", &hprz_file, &path("text.hpr")]);
    assert!(
        shown.out.starts_with("read   demo.hprz\nwrote  text.hpr: "),
        "{}",
        shown.out
    );
    assert!(
        shown
            .out
            .contains("2 motor configurations, HPR design format 0.2"),
        "{}",
        shown.out
    );
    assert!(
        shown
            .err
            .starts_with("warning: in flight-1.csv, the .hpr file has no place"),
        "{}",
        shown.err
    );
}

/// A document of the format's older version is migrated, and the JSON says from which; the file
/// written names this program as the one that wrote it, and keeps where the design came from.
#[test]
fn convert_migrates_an_older_design() {
    use hpr::hpr_format;
    let dir = tempfile::tempdir().unwrap();
    let old = root().join("crates/hpr-format/fixtures/embedded-curve-0.1.hpr");
    let old = old.to_string_lossy().into_owned();
    let out = dir.path().join("new.hpr").to_string_lossy().into_owned();
    let document = json(&["convert", &old, &out], 0, "convert.schema.json");
    assert_eq!(document["migrated_from"], "0.1");
    let migrated = hpr_format::from_json(&std::fs::read_to_string(&old).unwrap()).unwrap();
    assert_eq!(
        std::fs::read_to_string(&out).unwrap(),
        hpr_format::to_json(&migrated.stamped()).unwrap()
    );
    let output = hpr(&["convert", &old, &out]);
    assert!(
        text(&output.stdout)
            .starts_with("read   embedded-curve-0.1.hpr, migrated from version 0.1\n"),
        "{output:?}"
    );
}

/// A design that holds more than a design file is written with reads and flies, and every refusal to
/// convert it says so and what to do, not that it is a bug or that another format would take it.
#[test]
fn convert_says_what_to_do_with_a_design_too_large_to_write() {
    let dir = tempfile::tempdir().unwrap();
    let path = |name: &str| dir.path().join(name).to_string_lossy().into_owned();
    let ork = path("kept.ork");
    let text = format!(
        "<openrocket version='1.8' creator='a test'><rocket><name>Kept</name>{}<subcomponents>\
         <stage><name>Stage</name></stage></subcomponents></rocket></openrocket>",
        "<unread/>".repeat(50_001)
    );
    std::fs::write(&ork, text).unwrap();
    for output in ["out.ork", "out.hpr", "out.hprz"] {
        let document = json_error(&["convert", &ork, &path(output)], 1, "input");
        let message = document["error"]["message"].as_str().unwrap();
        assert!(
            message.contains("past the limit of 50000"),
            "{output}: {message}"
        );
        let help = document["error"]["help"].to_string();
        assert!(
            help.contains("still flies as it is"),
            "{output}: {document}"
        );
        assert!(!help.contains("bug in HPR Sim"), "{output}: {document}");
        assert!(!help.contains("write it as"), "{output}: {document}");
    }

    // One stored flight of more values than a `.hpr` holds: few kept items, but as large.
    let long = path("long.ork");
    let row = format!("<datapoint>0{}</datapoint>", ",0".repeat(199));
    let text = format!(
        "<openrocket version='1.8' creator='a test'><rocket><name>Long</name><subcomponents>\
         <stage><name>Stage</name></stage></subcomponents></rocket><simulations><simulation>\
         <name>One</name><flightdata><databranch name='Stage' types='Time{}'>{}</databranch>\
         </flightdata></simulation></simulations></openrocket>",
        (1..200).map(|n| format!(",c{n}")).collect::<String>(),
        row.repeat(61_000)
    );
    std::fs::write(&long, text).unwrap();
    for output in ["long.hpr", "long.hprz"] {
        let document = json_error(&["convert", &long, &path(output)], 1, "input");
        let message = document["error"]["message"].as_str().unwrap();
        assert!(message.contains("12000000 values"), "{output}: {message}");
        let help = document["error"]["help"].to_string();
        assert!(
            help.contains("still flies as it is"),
            "{output}: {document}"
        );
        assert!(!help.contains("bug in HPR Sim"), "{output}: {document}");
    }
}

#[test]
fn convert_refuses_a_design_it_cant_write() {
    let dir = tempfile::tempdir().unwrap();
    let path = |name: &str| dir.path().join(name).to_string_lossy().into_owned();
    let refused = |args: &[&str], says: &str| {
        let document = json_error(args, 1, "input");
        let message = document["error"]["message"].as_str().unwrap().to_owned();
        assert!(message.contains(says), "{args:?}: {message}");
    };
    let ork = path("in.ork");
    std::fs::copy(
        root().join("validation/fixtures/ork/loft-demo/demo-stable.ork"),
        &ork,
    )
    .unwrap();
    let from_motors = "writes a design (.ork, .hpr or .hprz) from a design";
    refused(&["convert", &ork, &path("out.eng")], from_motors);
    refused(
        &["convert", &curve_file(ENG_CURVE), &path("out.hpr")],
        from_motors,
    );
    refused(&["convert", "H170M", &path("out.hprz")], from_motors);
    refused(
        &["convert", &ork, &ork],
        "that is the file hpr convert reads",
    );
    refused(
        &["convert", &ork, &path("missing/out.hpr")],
        "there is no folder",
    );
    refused(
        &["convert", &ork, &path("out.hpr"), "--delays", "6"],
        "hpr convert is writing a design",
    );
    refused(
        &["convert", &ork, &path("out.hpr"), "--attach", &ork],
        "--attach adds files to a .hprz, and this is not one",
    );
    refused(
        &[
            "convert",
            &curve_file(ENG_CURVE),
            &path("out.rse"),
            "--attach",
            &ork,
        ],
        "--attach adds files to a .hprz design",
    );
    refused(
        &[
            "convert",
            &ork,
            &path("out.hprz"),
            "--attach",
            &path("absent.csv"),
        ],
        "absent.csv",
    );
    refused(
        &[
            "convert",
            &ork,
            &path("out.hprz"),
            "--attach",
            &ork,
            "--attach",
            &ork,
        ],
        "two attachments are named \"in.ork\"",
    );
    let design = path("design.hpr");
    std::fs::write(&design, "{}").unwrap();
    refused(
        &["convert", &ork, &path("out.hprz"), "--attach", &design],
        "which is the design's entry",
    );
    refused(&["convert", &design, &path("out.ork")], "not an HPR design");
    std::fs::write(path("bad.hprz"), b"PK\x03\x04 and no more").unwrap();
    refused(
        &["convert", &path("bad.hprz"), &path("out.hpr")],
        "not a valid .hprz",
    );
    std::fs::write(path("latin1.hpr"), b"{\"caf\xe9\": 1}").unwrap();
    refused(
        &["convert", &path("latin1.hpr"), &path("out.ork")],
        "UTF-8 text",
    );
    assert!(!dir.path().join("out.hpr").exists() && !dir.path().join("out.hprz").exists());
}

/// A design flies the same from its `.ork`, its `.hpr` and its `.hprz`: only the file named and
/// the container's note differ.
#[test]
fn sim_flies_an_hpr_design_as_its_ork() {
    let dir = tempfile::tempdir().unwrap();
    let path = |name: &str| dir.path().join(name).to_string_lossy().into_owned();
    let ork = root().join("validation/fixtures/ork/pod-flights/pods-none.ork");
    let ork = ork.to_string_lossy().into_owned();
    assert_eq!(
        hpr(&["convert", &ork, &path("pods.hpr")]).status.code(),
        Some(0)
    );
    let log = path("log.csv");
    std::fs::write(&log, "t\n").unwrap();
    let written = hpr(&["convert", &ork, &path("pods.hprz"), "--attach", &log]);
    assert_eq!(written.status.code(), Some(0));
    let fly = |file: &str| json(&["sim", file, "--motor", "H54"], 0, "sim.schema.json");
    let from_ork = fly(&ork);
    for (file, format) in [(path("pods.hpr"), "hpr"), (path("pods.hprz"), "hprz")] {
        let mut flown = fly(&file);
        assert_eq!(flown["design"]["format"], format);
        flown["design"]["file"] = from_ork["design"]["file"].clone();
        flown["design"]["format"] = from_ork["design"]["format"].clone();
        if format == "hprz" {
            let notes = flown["notes"].as_array_mut().unwrap();
            let at = notes
                .iter()
                .position(|note| note == "the container's 1 attachment is not read")
                .unwrap();
            notes.remove(at);
        }
        assert_eq!(flown, from_ork, "{file}");
    }
    // An older document flies too, with a note that it was migrated.
    let old = root().join("crates/hpr-format/fixtures/embedded-curve-0.1.hpr");
    let flown = json(&["sim", &old.to_string_lossy()], 0, "sim.schema.json");
    assert_eq!(
        flown["notes"][0],
        "the design is version 0.1 of the HPR design format, read as version 0.2"
    );
    assert_eq!(flown["motors"][0]["designation"], "H128W");
}

#[test]
fn sim_flags_a_rocket_unstable_under_power() {
    // Valetudo with its fins taken off: its nose alone carries the normal force, ahead of the
    // center of mass, so its static margin is below zero while the motor burns. Stock, the margin
    // stays above zero and nothing is raised.
    let stock = repo_file("validation/designs/rocketpy-valetudo.json");
    let document = json(&["sim", &stock, "--offline"], 0, "sim.schema.json");
    let least = &document["summary"]["min_powered_static_margin_cal"];
    assert!(least["value"].as_f64().unwrap() > 0.0, "{least}");
    assert_eq!(document["flags"], serde_json::json!([]));
    let mut rocket: Value =
        serde_json::from_str(&std::fs::read_to_string(&stock).unwrap()).unwrap();
    let children = rocket["stages"][0]["components"][1]["children"]
        .as_array_mut()
        .unwrap();
    let before = children.len();
    children.retain(|child| child["id"] != "fins-1");
    assert_eq!(children.len(), before - 1);
    let folder = tempfile::tempdir().unwrap();
    let finless = folder.path().join("finless.json");
    std::fs::write(&finless, serde_json::to_string(&rocket).unwrap()).unwrap();
    let path = finless.to_string_lossy().into_owned();
    let document = json(&["sim", &path, "--offline"], 0, "sim.schema.json");
    let least = &document["summary"]["min_powered_static_margin_cal"];
    assert!(least["value"].as_f64().unwrap() < 0.0, "{least}");
    let flags = document["flags"].as_array().unwrap();
    assert_eq!(flags[0]["flag"], "unstable_under_power", "{flags:?}");
    // The flag has the margin's low end beside the peak, not in it.
    let mut peak = least.clone();
    let low_end = peak.as_object_mut().unwrap().remove("low_end").unwrap();
    assert_eq!(flags[0]["peak"], peak);
    assert_eq!(flags[0]["low_end"], low_end);
    let message = flags[0]["message"].as_str().unwrap();
    assert!(
        message.starts_with(&format!(
            "the static margin falls to {:.2} calibers",
            hundredths_down(least["value"].as_f64().unwrap())
        )),
        "{message}"
    );
    assert!(
        message.ends_with("its apogee is not a prediction"),
        "{message}"
    );
    let shown = streams(&["sim", &path, "--offline", "--color", "never"]);
    let err = &shown.err;
    assert!(
        err.contains(&format!("warning: unstable: {message}\n")),
        "{err}"
    );
    assert!(
        err.contains(
            "help: unstable under power: \
             https://hpr.fusionspace.co/physics/metrics.html#unstable-under-power\n"
        ),
        "{err}"
    );
    let out = &shown.out;
    assert!(
        out.contains(", not a prediction: unstable under power\n"),
        "{out}"
    );
    // Its apogee is no prediction, so no ranges are flown for it, and the readout says why
    // (decision record ADR-387).
    let whole = text(&hpr_whole(&["sim", &path, "--offline"]).stdout);
    assert!(
        whole.contains(
            ", not a prediction: unstable under power\napogee's ranges       not given: the \
             apogee is not a prediction, so a range of it would be none either\n"
        ),
        "{whole}"
    );
    assert!(!whole.contains("% range"), "{whole}");
    // `hpr mc` marks what a flier would hold to a waiver's ceiling and a field's edge the same way.
    // Before, only its warnings said that the rocket was unstable, and the bound read as a promise.
    let mc = |path: &str| {
        let out = streams(&["mc", path, "--offline", "--runs", "60", "--mass-sd", "0.01"]).out;
        out.split_whitespace().collect::<Vec<_>>().join(" ")
    };
    let out = mc(&path);
    let mark = "not a prediction, as 60 of 60 flights are unstable under power";
    let (bounds, rest) = out
        .split_once("95/95 upper bounds")
        .unwrap()
        .1
        .split_once(mark)
        .unwrap();
    assert!(
        bounds.contains(" ft); landing distance ") && !bounds.contains("static margin"),
        "{out}"
    );
    assert!(rest.contains(&format!("the ellipses are {mark}")), "{out}");
    // The stable rocket's bounds stand but where it lands: neither carries a parachute.
    let steady = mc(&stock);
    assert!(steady.contains("95/95 upper bounds"), "{steady}");
    assert!(!steady.contains("; not a prediction, as"), "{steady}");
    assert!(!steady.contains("unstable under power in"), "{steady}");
    let fell = "60 of 60 flights had no recovery device open soon after apogee";
    let mark = format!("the landing distance is not a prediction, as {fell}");
    assert!(steady.contains(&mark), "{steady}");
}

#[test]
fn sim_flags_a_rocket_unstable_where_it_has_no_margin() {
    // Valetudo with its fins taken off and a conical tail that narrows from the body's 40.45 mm
    // radius to 22 mm over 0.08 m: the tail's negative normal force leaves a net slope too small
    // against the parts' sum for a margin to mean anything, so hpr gives none, yet the pitching
    // moment still turns the rocket away from its path. With the tail ending at 30 mm the margin
    // is defined, below zero, and the margin's flag fires instead: one unstable flag a flight.
    // The tail's wall is 0.3 mm, so the 22 mm end leaves the exhaust its 21.6 mm exit radius: a
    // 2 mm wall would close over the nozzle, a design error (#1273).
    let stock = repo_file("validation/designs/rocketpy-valetudo.json");
    let folder = tempfile::tempdir().unwrap();
    let design = |aft_radius_m: f64, name: &str| {
        let mut rocket: Value =
            serde_json::from_str(&std::fs::read_to_string(&stock).unwrap()).unwrap();
        let components = rocket["stages"][0]["components"].as_array_mut().unwrap();
        let children = components[1]["children"].as_array_mut().unwrap();
        let before = children.len();
        children.retain(|child| child["id"] != "fins-1");
        assert_eq!(children.len(), before - 1);
        assert_eq!(
            components[1]["part"]["body_tube"]["outer_radius_m"],
            0.04045
        );
        components.push(serde_json::json!({
            "id": "tail-1",
            "name": "",
            "part": {"transition": {
                "shape": {"kind": "conical"},
                "clipped": false,
                "length_m": 0.08,
                "fore_radius_m": 0.04045,
                "aft_radius_m": aft_radius_m,
                "wall": {"kind": "shell", "thickness_m": 0.0003},
                "fore_shoulder": null,
                "aft_shoulder": null,
                "material": {
                    "name": "Fiberglass laminate (G10/FR-4)",
                    "density": {"kind": "bulk", "kg_m3": 1800.0}
                }
            }}
        }));
        let path = folder.path().join(name);
        std::fs::write(&path, serde_json::to_string(&rocket).unwrap()).unwrap();
        path.to_string_lossy().into_owned()
    };
    let path = design(0.022, "narrow-tail.json");
    let document = json(&["sim", &path, "--offline"], 0, "sim.schema.json");
    let summary = &document["summary"];
    assert_eq!(summary["min_powered_static_margin_cal"], Value::Null);
    let rail = &summary["rail_exit_stability"]["static_margin"];
    assert_eq!(rail["margin_cal"], Value::Null, "{rail}");
    let slope = &summary["max_powered_moment_slope_per_rad"];
    assert!(slope["value"].as_f64().unwrap() > 1.0, "{slope}");
    let flags = document["flags"].as_array().unwrap();
    assert_eq!(flags.len(), 1, "{flags:?}");
    assert_eq!(flags[0]["flag"], "unstable_without_margin");
    assert_eq!(&flags[0]["peak"], slope);
    // The page prints this flight, to within 1%: it tumbles, so its last digits are a platform's.
    let page = std::fs::read_to_string(repo_file("docs/physics/metrics.md")).unwrap();
    let printed = |before: &str, after: &str| -> f64 {
        let (_, rest) = page.split_once(before).unwrap();
        rest.split_once(after).unwrap().0.trim().parse().unwrap()
    };
    let near = |printed: f64, flown: &Value| {
        let flown = flown.as_f64().unwrap();
        assert!(
            (printed / flown - 1.0).abs() < 0.01,
            "metrics.md prints {printed}, flown {flown}"
        );
    };
    let apogee = &summary["apogee"]["height_above_ground_m"];
    near(printed("```text\napogee  ", " m ("), apogee);
    near(
        printed("path (C_mα +", " per radian at 0.25 s"),
        &slope["value"],
    );
    let message = flags[0]["message"].as_str().unwrap();
    assert!(
        message.starts_with(&format!(
            "while a motor burns, the pitching moment turns the rocket away from its path (C_mα \
             {:+.1} per radian at",
            slope["value"].as_f64().unwrap()
        )),
        "{message}"
    );
    assert!(
        message.ends_with("its apogee is not a prediction"),
        "{message}"
    );
    let shown = streams(&["sim", &path, "--offline", "--color", "never"]);
    let err = &shown.err;
    assert!(
        err.contains(&format!("warning: unstable: {message}\n")),
        "{err}"
    );
    assert!(
        err.contains(
            "help: unstable under power: \
             https://hpr.fusionspace.co/physics/metrics.html#unstable-under-power\n"
        ),
        "{err}"
    );
    let out = &shown.out;
    assert!(
        out.contains(", not a prediction: unstable under power\n"),
        "{out}"
    );
    // A wider tail: the margin is defined, below zero, and only its flag is raised.
    let path = design(0.030, "wider-tail.json");
    let document = json(&["sim", &path, "--offline"], 0, "sim.schema.json");
    let least = &document["summary"]["min_powered_static_margin_cal"];
    assert!(least["value"].as_f64().unwrap() < 0.0, "{least}");
    let flags: Vec<&Value> = document["flags"].as_array().unwrap().iter().collect();
    assert_eq!(flags.len(), 1, "{flags:?}");
    assert_eq!(flags[0]["flag"], "unstable_under_power");
}

/// The public two-stage guide rocket made longer, on 54 mm motors of invented thrust: an invented
/// design, whose sustainer lights as the booster burns out. `booster` and `sustainer` are each
/// motor's impulse, N·s, and thrust, N, the booster's burning for 2 s. Each holds a column of
/// propellant, half a kilogram to the kN·s. `span_m` is the sustainer's fins' span. Written in
/// `folder` as `name`; its path.
fn fast_two_stage(
    folder: &Path,
    name: &str,
    span_m: f64,
    booster: [f64; 2],
    sustainer: [f64; 2],
) -> String {
    let source = repo_file("validation/fixtures/ork/guides/two-stage.hpr");
    let mut design: Value =
        serde_json::from_str(&std::fs::read_to_string(source).unwrap()).unwrap();
    let radius_m = 0.027;
    // The stage from the nose: the airframe's place in it, its length, the motor's tube's length and
    // the fins' span.
    for (stage, airframe, body_m, tube_m, span_m) in [
        (0_usize, 1_usize, 1.15, 0.52, span_m),
        (1, 0, 0.62, 0.55, 0.08),
    ] {
        let body = &mut design["rocket"]["stages"][stage]["components"][airframe];
        body["part"]["body_tube"]["length_m"] = json!(body_m);
        for child in body["children"].as_array_mut().unwrap() {
            let part = &mut child["part"];
            if let Some(tube) = part.get_mut("inner_tube") {
                tube["outer_radius_m"] = json!(0.0285);
                tube["length_m"] = json!(tube_m);
            } else if let Some(ring) = part.get_mut("centering_ring") {
                ring["inner_radius_m"] = json!(0.0285);
            } else if let Some(fins) = part.get_mut("fin_set") {
                fins["planform"]["span_m"] = json!(span_m);
                fins["planform"]["sweep_m"] = json!(0.09);
                fins["thickness_m"] = json!(0.004);
            }
        }
    }
    let motor = |[impulse_n_s, thrust_n]: [f64; 2]| {
        let (burn_s, dry_kg) = (impulse_n_s / thrust_n, 0.7);
        json!({
            "curve": {
                "times_s": [0.0, 0.03, burn_s - 0.05, burn_s],
                "thrusts_n": [0.0, thrust_n, thrust_n, 0.0]
            },
            "propellant": {
                "model": "column", "mass_kg": impulse_n_s / 2000.0, "center_m": 0.25,
                "outer_radius_m": radius_m, "inner_radius_m": 0.0, "length_m": 0.5
            },
            "dry": {
                "mass_kg": dry_kg, "cg_m": 0.25,
                "axial_inertia_kg_m2": 0.5 * dry_kg * radius_m * radius_m,
                "transverse_inertia_kg_m2":
                    dry_kg * (0.5 * 0.5 / 12.0 + radius_m * radius_m / 4.0)
            },
            "nozzle": null
        })
    };
    let (sustainer, booster) = (motor(sustainer), motor(booster));
    // The file holds each motor twice: in the design's configuration and in the motors' own.
    for at in [
        "/rocket/configurations/0/motors",
        "/motors/configurations/0/motors",
    ] {
        for held in design.pointer_mut(at).unwrap().as_array_mut().unwrap() {
            let lit_by_the_other = held["mount"] == "6a1d0000-0000-4000-8000-000000000007";
            let flown = if lit_by_the_other {
                &sustainer
            } else {
                &booster
            };
            held["designation"] = json!(if lit_by_the_other {
                "invented sustainer motor"
            } else {
                "invented booster motor"
            });
            held["diameter_m"] = json!(0.054);
            held["length_m"] = json!(0.5);
            let slot = if held.get("curve").is_some() {
                &mut held["curve"]["motor"]
            } else {
                &mut held["motor"]
            };
            assert!(slot.is_object(), "{at}");
            *slot = flown.clone();
        }
    }
    design["motors"]["configurations"][0]["staging"]["time_s"] = json!(2.0);
    let path = folder.join(name);
    std::fs::write(&path, design.to_string()).unwrap();
    path.to_string_lossy().into_owned()
}

/// [`fast_two_stage`] with short fins on its strongest motors, the sustainer lit at about 600 m/s.
fn unstable_at_speed(folder: &Path) -> String {
    fast_two_stage(
        folder,
        "short-fins.hpr",
        0.07,
        [3300.0, 1650.0],
        [2500.0, 2000.0],
    )
}

/// A sustainer lit at 600 m/s that its own model has unstable at that speed: past Mach 2 the center
/// of pressure sits forward of where it is at Mach 0, and the propellant still aboard holds the
/// center of gravity aft. Before, `hpr sim` printed a least margin of 0.21 calibers, Mach 0's, and
/// said nothing of the stability of a rocket that turned end over end with its motor burning. What
/// says it is unstable here is the flight's own path, not the margin: 180° of angle of attack
/// before the burnout.
#[test]
fn sim_flags_a_sustainer_unstable_at_its_own_mach_number() {
    let folder = tempfile::tempdir().unwrap();
    let peak = |document: &Value, key: &str| {
        let peak = &document["summary"][key];
        let field = |name: &str| {
            peak[name]
                .as_f64()
                .unwrap_or_else(|| panic!("{key}: {peak}"))
        };
        (field("value"), field("time_s"))
    };
    let burnout_s = |document: &Value| {
        let events = document["events"].as_array().unwrap();
        let burnt = events.iter().rfind(|event| event["kind"] == "burnout");
        burnt.unwrap()["time_s"].as_f64().unwrap()
    };
    let path = unstable_at_speed(folder.path());
    let args = ["sim", path.as_str(), "--offline"];
    let document = json(&args, 0, "sim.schema.json");
    // It turns over under power.
    let (angle_rad, turned_s) = peak(&document, "max_angle_of_attack_rad");
    assert!(
        angle_rad > 3.0 && turned_s < burnout_s(&document),
        "{angle_rad} at {turned_s} s"
    );
    // The static margin, at Mach 0, says nothing of it; the one at its own speed does, first.
    let (at_rest, at_rest_s) = peak(&document, "min_static_margin_cal");
    assert!(at_rest > 0.2, "{at_rest}");
    let (at_speed, at_speed_s) = peak(&document, "min_flight_margin_cal");
    assert!(
        at_speed < -1.0 && at_speed_s <= turned_s,
        "{at_speed} at {at_speed_s} s"
    );
    // Under power the stack's low end, with the booster's fins behind the sustainer's, is the least of
    // the climb (#730). The sustainer alone has no fin set behind another, and no low end.
    let summary = &document["summary"];
    let least = &summary["min_flight_margin_cal"];
    assert_eq!(&summary["min_powered_flight_margin_cal"], least);
    let without_low_end = |margin: &Value| {
        let mut margin = margin.clone();
        let low_end = margin.as_object_mut().unwrap().remove("low_end").unwrap();
        (margin, low_end)
    };
    let (figure, low_end) = without_low_end(least);
    assert_eq!(
        without_low_end(&summary["min_sustainer_flight_margin_cal"]),
        (figure.clone(), Value::Null)
    );
    let low = |margin: &Value| {
        let field = |name: &str| margin["low_end"][name].as_f64().unwrap();
        (field("value"), field("time_s"))
    };
    let (low_at_rest, low_at_rest_s) = low(&summary["min_static_margin_cal"]);
    let (low_at_speed, low_at_speed_s) = low(least);
    assert!(low_at_rest < at_rest && low_at_speed < at_speed);
    let flag = &document["flags"][0];
    assert_eq!(flag["flag"], "unstable_under_power", "{flag}");
    assert_eq!(flag["peak"], figure);
    assert_eq!(flag["low_end"], low_end);
    let falls = format!(
        "margin at the flight's own Mach number falls to {:.2} calibers at its low end, at \
         {low_at_speed_s:.2} s, and to {:.2} at most, at {at_speed_s:.2} s while a motor burns",
        hundredths_down(low_at_speed),
        hundredths_down(at_speed)
    );
    assert!(
        flag["message"]
            .as_str()
            .unwrap()
            .starts_with(&format!("the {falls}")),
        "{flag}"
    );
    assert!(listed_issues(&document, &["issues"]).contains(&670));
    let shown = streams(&args);
    let margins = format!(
        "; least in flight {:.2} calibers, at {low_at_rest_s:.2} s, to {:.2}, at {at_rest_s:.2} s, \
         before apogee; read the low end, given first: the second figure counts each fin set as if \
         alone, and reads high (#730)\n\
         flight margin         least in flight {:.2} calibers, at {low_at_speed_s:.2} s, to {:.2}, \
         at {at_speed_s:.2} s: at the flight's own Mach number, not Mach 0\n",
        hundredths_down(low_at_rest),
        hundredths_down(at_rest),
        hundredths_down(low_at_speed),
        hundredths_down(at_speed)
    );
    assert!(shown.out.contains(&margins), "{margins}\n{}", shown.out);
    assert!(
        shown
            .out
            .contains(", not a prediction: unstable under power\n"),
        "{}",
        shown.out
    );
    assert!(
        shown
            .err
            .contains(&format!("warning: unstable: the {falls}")),
        "{}",
        shown.err
    );
    assert!(
        shown.err.contains(&format!(
            "issue #670: the sustainer's margin at the flight's own Mach number falls to {:.2} \
                 calibers at {at_speed_s:.2} s, after the stages part",
            hundredths_down(at_speed)
        )),
        "{}",
        shown.err
    );

    // With longer fins on weaker motors it stays pointed along its path: no flag. Its least at
    // its own speed is still below the static one, so the readout gives it.
    let path = fast_two_stage(
        folder.path(),
        "longer-fins.hpr",
        0.075,
        [2300.0, 1150.0],
        [1900.0, 700.0],
    );
    let args = ["sim", path.as_str(), "--offline"];
    let document = json(&args, 0, "sim.schema.json");
    assert!(peak(&document, "max_angle_of_attack_rad").0 < 0.1);
    let (at_rest, at_speed) = (
        peak(&document, "min_static_margin_cal").0,
        peak(&document, "min_flight_margin_cal").0,
    );
    assert!(
        at_speed > 0.0 && at_speed < at_rest - 0.1,
        "{at_speed} {at_rest}"
    );
    let flags = document["flags"].as_array().unwrap();
    assert!(
        flags
            .iter()
            .all(|flag| flag["flag"] != "unstable_under_power"),
        "{flags:?}"
    );
    assert!(!listed_issues(&document, &["issues"]).contains(&670));
    let shown = streams(&args);
    let (low_at_speed, low_at_speed_s) = low(&document["summary"]["min_flight_margin_cal"]);
    assert!(low_at_speed < at_speed);
    assert!(
        shown.out.contains(&format!(
            "\nflight margin         least in flight {:.2} calibers, at {low_at_speed_s:.2} s, to \
             {:.2}, at ",
            hundredths_down(low_at_speed),
            hundredths_down(at_speed)
        )),
        "{}",
        shown.out
    );
    assert!(
        !shown.out.contains("not a prediction: unstable"),
        "{}",
        shown.out
    );

    // The guides' single-stage rocket, whose margin at Mach 0 is the least at any speed it
    // reaches, Mach 0.84: its readout is as it was.
    let level_1 = repo_file("validation/fixtures/ork/guides/level-1.ork");
    let args = ["sim", level_1.as_str(), "--offline"];
    let document = json(&args, 0, "sim.schema.json");
    assert_eq!(document["flags"], json!([]));
    assert!(!streams(&args).out.contains("flight margin"));
}

/// `hpr mc` gives the least margin at each flight's own Mach number beside the static margins where
/// it reads lower, and counts the flights unstable at it; a flight it doesn't lower gets no column.
#[test]
fn mc_gives_the_margin_at_the_flights_own_mach_number_where_it_is_lower() {
    let folder = tempfile::tempdir().unwrap();
    let path = unstable_at_speed(folder.path());
    let args = [
        "mc",
        path.as_str(),
        "--offline",
        "--runs",
        "59",
        "--mass-sd",
        "0.01",
    ];
    let document = json(&args, 0, "mc.schema.json");
    let nominal = document["nominal"]["min_flight_margin_cal"]
        .as_f64()
        .unwrap();
    assert!(nominal < -1.0, "{nominal}");
    // The spread is that margin's, not the static one's, in every row and in the bound.
    let spread = &document["min_flight_margin_cal"];
    let median = spread["p50"].as_f64().unwrap();
    for value in [&spread["p05"], &spread["p95"], &spread["lower_95_95"]] {
        let value = value.as_f64().or(value["value"].as_f64()).unwrap();
        assert!((value - nominal).abs() < 0.2, "{spread:#}");
    }
    assert!(document["min_margin_cal"]["p50"].as_f64().unwrap() > 0.1);
    assert!(document["nominal"]["min_margin_cal"].as_f64().unwrap() > 0.2);
    assert_eq!(document["flags"][0]["flag"], "unstable_under_power");
    assert_eq!(document["flags"][0]["flights"], 59);
    // The booster's fins are behind the sustainer's, so each of these margins has a low end, below
    // it in every row (#730).
    let low_nominal = document["nominal"]["min_flight_margin_low_end_cal"]
        .as_f64()
        .unwrap();
    let low_spread = &document["min_flight_margin_low_end_cal"];
    assert_eq!(low_spread["count"], spread["count"]);
    assert!(low_nominal < nominal, "{low_nominal}");
    for key in ["mean", "p05", "p50", "p95"] {
        let value = |spread: &Value| spread[key].as_f64().unwrap();
        assert!(value(low_spread) < value(spread), "{key}: {low_spread:#}");
    }
    let low_median = low_spread["p50"].as_f64().unwrap();
    // Two tables, the low ends' first, each with the flight margin as its last column.
    let shown = streams(&args);
    let (before, high_table) = shown
        .out
        .split_once("\nstatic margin with each fin set counted as if alone, which reads high")
        .unwrap();
    let (_, low_table) = before
        .split_once("\nstatic margin at its low end, ")
        .unwrap();
    for (margins, nominal, median) in [
        (low_table, low_nominal, low_median),
        (high_table, nominal, median),
    ] {
        let rows: Vec<&str> = margins.lines().collect();
        assert!(
            rows[1].ends_with("least in flight  flight margin"),
            "{margins}"
        );
        assert_eq!(
            rows[2].split_whitespace().collect::<Vec<_>>(),
            ["calibers"; 4]
        );
        assert_eq!(
            rows[3].split_whitespace().last().unwrap(),
            format!("{:.2}", hundredths_down(nominal))
        );
        assert!(rows[7].starts_with("median"), "{margins}");
        assert_eq!(
            rows[7].split_whitespace().last().unwrap(),
            format!("{:.2}", hundredths_down(median))
        );
        assert_eq!(
            rows[9],
            "flight margin: the least at each flight's own Mach number; the others are at Mach 0"
        );
        // The bound a careful reader takes, under each table.
        assert!(
            rows[10..13].join(" ").contains("; flight margin "),
            "{margins}"
        );
        assert!(rows[10].starts_with("95/95 lower bounds"), "{margins}");
    }
    assert!(
        shown
            .err
            .contains("unstable: a margin below zero under power in 59 of 59 flights"),
        "{}",
        shown.err
    );
    let level_1 = repo_file("validation/fixtures/ork/guides/level-1.ork");
    let calm = streams(&[
        "mc",
        &level_1,
        "--offline",
        "--runs",
        "5",
        "--mass-sd",
        "0.01",
    ]);
    assert!(calm.out.contains("\nstatic margin; "), "{}", calm.out);
    assert!(!calm.out.contains("flight margin"), "{}", calm.out);
}

/// When an unstable rocket turns over depends on what first tips it, as #670's warning says. A rocket
/// with two fins is unstable in one plane. Off a vertical rail on the equator in calm air, `hpr sim`'s
/// defaults, turning that rail a quarter turn moves the turn by most of a second, and the apogee with it.
#[test]
fn sim_turns_an_unstable_rocket_over_by_what_first_tips_it() {
    let stock = repo_file("validation/designs/synthetic-54mm-three-fin.json");
    let mut rocket: Value = serde_json::from_str(&std::fs::read_to_string(stock).unwrap()).unwrap();
    let children = rocket["stages"][0]["components"][1]["children"]
        .as_array_mut()
        .unwrap();
    // The buttons go too: their weight, off the axis, tips it on its own.
    let before = children.len();
    children.retain(|child| child["id"] != "sustainer-rail-buttons");
    assert_eq!(children.len(), before - 1);
    let fins = children
        .iter_mut()
        .find(|child| child["id"] == "sustainer-fins")
        .unwrap();
    fins["part"]["fin_set"]["count"] = 2.into();
    let folder = tempfile::tempdir().unwrap();
    let path = |name: &str| folder.path().join(name).to_string_lossy().into_owned();
    let design = path("two-fins.json");
    std::fs::write(&design, serde_json::to_string(&rocket).unwrap()).unwrap();
    // When the angle of attack passes 90°, s, and the apogee, s and m.
    let flown = |heading: &str| -> (f64, f64, f64) {
        let export = path(&format!("heading-{heading}.csv"));
        let args = [
            "sim",
            &design,
            "--offline",
            "--heading",
            heading,
            "--export",
            &export,
        ];
        let document = json(&args, 0, "sim.schema.json");
        let recording = std::fs::read_to_string(&export).unwrap();
        let mut rows = recording.lines().filter(|line| !line.starts_with('#'));
        let column = rows
            .next()
            .unwrap()
            .split(',')
            .position(|name| name == "angle of attack [rad]")
            .unwrap();
        let turned_s = rows
            .find_map(|row| {
                let cells: Vec<&str> = row.split(',').collect();
                let angle_rad: f64 = cells[column].parse().ok()?;
                (angle_rad > std::f64::consts::FRAC_PI_2).then(|| cells[0].parse().unwrap())
            })
            .unwrap();
        let apogee = &document["summary"]["apogee"];
        (
            turned_s,
            apogee["time_s"].as_f64().unwrap(),
            apogee["height_above_ground_m"].as_f64().unwrap(),
        )
    };
    let (first, second) = (flown("0"), flown("90"));
    for (turned_s, apogee_s, _) in [first, second] {
        assert!(
            turned_s < apogee_s,
            "{turned_s} s, its apogee at {apogee_s} s"
        );
    }
    assert!(
        (first.0 - second.0).abs() > 0.4 && (first.2 - second.2).abs() > 100.0,
        "{first:?} and {second:?}"
    );
}

#[test]
fn sim_flags_a_flight_past_the_validated_range() {
    // The synthetic two-stage rocket flies as one stack to Mach 1.61, past the fastest public
    // flight compared with an independent reference (Mach 1.147) but inside the core band.
    let path = repo_file("validation/designs/synthetic-two-stage-75mm-54mm.json");
    let document = json(&["sim", &path, "--offline"], 0, "sim.schema.json");
    let flags = document["flags"].as_array().unwrap();
    assert_eq!(flags.len(), 1, "{flags:?}");
    assert_eq!(flags[0]["flag"], "beyond_validated_range");
    let mach = flags[0]["peak"]["value"].as_f64().unwrap();
    assert!(mach > 1.147 && mach < 2.5, "{mach}");
    assert_eq!(flags[0]["peak"], document["summary"]["max_mach"]);
    let message = flags[0]["message"].as_str().unwrap();
    assert!(
        message.contains(&format!(
            "reaches Mach {:.3} at ",
            (mach * 1e3).ceil() / 1e3
        )),
        "{message}"
    );
    let err = streams(&["sim", &path, "--offline", "--color", "never"]).err;
    assert!(
        err.contains(&format!("warning: envelope: {message}\n")),
        "{err}"
    );
    assert!(err.contains("help: the operating envelope: "), "{err}");
    // A subsonic flight raises none, and says nothing of the envelope.
    let path = repo_file("validation/designs/rocketpy-calisto-tests-motor-at-minus-1.373.json");
    let document = json(&["sim", &path, "--offline"], 0, "sim.schema.json");
    assert_eq!(document["flags"], serde_json::json!([]));
    assert!(
        document["summary"]["max_angle_of_attack_rad"]["value"]
            .as_f64()
            .unwrap()
            < 0.26
    );
    let out = streams(&["sim", &path, "--offline", "--color", "never"]).both();
    assert!(!out.contains("envelope"), "{out}");
}

#[test]
fn sim_warns_of_the_drag_issues_a_flight_meets_by_number() {
    // The synthetic two-stage rocket, past Mach 1: #67 (its tangent-ogive nose and its conical
    // interstage, a shoulder, transonic), #68 (base drag, every rocket), #70 (its fins, of any
    // section, which may be sharp or beveled, #1826), #858 and #69 (its two fin sets' edges and
    // junction, at any speed), #1513 (the whole drag faster than sound, every rocket), #18 (fully turbulent friction, every flight on hpr's drag),
    // #667 (the base while a motor burns, every flight on hpr's drag), #1264 (its motors' curves flown as measured
    // at every air pressure, with no nozzle given) and the stability issues #730, its
    // booster's fins behind its sustainer's, #1020, its sustainer's fins ahead of the stack's
    // center of pressure, #172, which every flight with a margin raises
    // (ADR-181), #1290, the center of pressure from Mach 0.6, #1198, the fins' transonic join past
    // Mach 0.8, and #680, its conical interstage, a flare the supersonic method marches, past the
    // body's join, and #2139, the march's center of pressure past Mach 1.4, naming the nose, and
    // #2140, its nose's tip near the angle a cone's flow turns sonic at, as the join starts; then
    // two of the flight's path, whose signs depend on the case (ADR-201): #219, its rail buttons
    // putting its center of gravity off the axis, then #1777, its interstage's fore shoulder
    // through the sustainer's aft centering ring, #2134, a built rocket's center of gravity off
    // its axis, which every flight off the rail raises, and #106, past the body's supersonic
    // join's start; then #2137, the pitch damping past Mach 0.4, and #1521, the Earth's rate,
    // which every flight where the Earth turns raises; last, #1019, the top Mach number's, which
    // every flight raises.
    let path = repo_file("validation/designs/synthetic-two-stage-75mm-54mm.json");
    let document = json(&["sim", &path, "--offline"], 0, "sim.schema.json");
    let issues = document["issues"].as_array().unwrap();
    let numbers: Vec<u64> = issues
        .iter()
        .map(|i| i["issue"].as_u64().unwrap())
        .collect();
    assert_eq!(
        numbers,
        [
            67, 68, 70, 858, 69, 1513, 18, 667, 1264, 730, 1020, 172, 1290, 1198, 680, 2139, 2140,
            219, 1777, 2134, 106, 2137, 1521, 1019
        ]
    );
    let kinds: Vec<&str> = issues.iter().map(|i| i["kind"].as_str().unwrap()).collect();
    assert_eq!(
        kinds,
        [
            "drag",
            "drag",
            "drag",
            "drag",
            "drag",
            "drag",
            "drag",
            "drag",
            "flight",
            "stability",
            "stability",
            "stability",
            "stability",
            "stability",
            "stability",
            "stability",
            "stability",
            "flight",
            "stability",
            "flight",
            "flight",
            "flight",
            "flight",
            "flight"
        ]
    );
    for empty in [5, 7, 8, 11, 12, 13, 17, 19, 21, 22, 23] {
        assert_eq!(issues[empty]["parts"], serde_json::json!([]), "{empty}");
    }
    assert_eq!(issues[14]["parts"], serde_json::json!(["interstage"]));
    assert_eq!(issues[15]["parts"], serde_json::json!(["nose"]));
    assert_eq!(issues[16]["parts"], serde_json::json!(["nose"]));
    assert_eq!(issues[18]["parts"], serde_json::json!(["interstage"]));
    assert_eq!(issues[10]["parts"], serde_json::json!(["sustainer-fins"]));
    assert_eq!(
        issues[20]["parts"],
        serde_json::json!(["nose", "sustainer-airframe", "interstage"])
    );
    for fins in [2, 3, 4, 9] {
        assert_eq!(
            issues[fins]["parts"],
            serde_json::json!(["sustainer-fins", "booster-fins"])
        );
    }
    assert_eq!(
        issues[0]["parts"],
        serde_json::json!(["nose", "interstage"])
    );
    assert_eq!(issues[1]["parts"], serde_json::json!([]));
    assert_eq!(issues[6]["parts"], serde_json::json!([]));
    let out = streams(&["sim", &path, "--offline", "--color", "never"]).err;
    for issue in issues {
        assert_eq!(issue["max_mach"], document["summary"]["max_mach"]);
        let message = issue["message"].as_str().unwrap();
        assert!(
            message.contains(&format!("issue #{}", issue["issue"])),
            "{message}"
        );
        // The text line leaves the address to one help line after the issues.
        let url = issue["url"].as_str().unwrap();
        let text = message.strip_suffix(&format!(" ({url})")).unwrap();
        assert!(
            out.contains(&format!(
                "warning: {}, {text}\n",
                issue["kind"].as_str().unwrap()
            )),
            "{out}"
        );
        assert!(!out.contains(url), "{out}");
    }
    assert_eq!(
        out.matches(
            "help: issues: \
             https://github.com/nrdptel/fusionspace-eridanus/issues/<number>\n"
        )
        .count(),
        1,
        "{out}"
    );
    // Calisto tops out at Mach 0.73, short of every Mach edge but #1290's and #68's 0.6 (#1812;
    // the next, 0.7, is a cone-like nose's, which it lacks): it raises #68, #73 for its 18.4°
    // boattail, which needs no speed (ADR-189), its fins' #858 and
    // #69, #18, #667, #1572 for the base behind that boattail, #1264 for its motor's curve flown
    // as measured at every air pressure, #172, #1290 and #1019.
    let path = repo_file("validation/designs/rocketpy-calisto-tests-motor-at-minus-1.373.json");
    let document = json(&["sim", &path, "--offline"], 0, "sim.schema.json");
    let numbers: Vec<u64> = document["issues"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| i["issue"].as_u64().unwrap())
        .collect();
    assert_eq!(
        numbers,
        [
            68, 73, 858, 69, 18, 667, 1572, 1264, 172, 1290, 2134, 2137, 1521, 1019
        ]
    );
    let out = streams(&["sim", &path, "--offline", "--color", "never"]).both();
    let drag: Vec<&str> = out
        .lines()
        .filter(|line| line.starts_with("warning: drag, "))
        .collect();
    assert_eq!(drag.len(), 7, "{out}");
    for (line, number) in drag.iter().zip([68, 73, 858, 69, 18, 667, 1572]) {
        assert!(
            line.starts_with(&format!("warning: drag, issue #{number}: ")),
            "{out}"
        );
    }
}

/// The CSV `hpr mc --export` wrote at `csv`, checked against the library's `run`: the same
/// text, so every number is the run's to the bit (the table's own test reads each back), and a
/// sidecar naming the run.
fn same_runs(csv: &Path, run: &hpr::hpr_analysis::montecarlo::Run, document: &Value) {
    let table = hpr::hpr_analysis::table::RunTable::new(run);
    assert_eq!(std::fs::read_to_string(csv).unwrap(), table.csv().unwrap());
    let meta: Value =
        serde_json::from_str(&std::fs::read_to_string(csv.with_extension("meta.json")).unwrap())
            .unwrap();
    validate("mc-export-meta.schema.json", &meta);
    assert_eq!(meta["seed"], run.seed);
    assert_eq!(meta["runs"], run.samples.len());
    assert_eq!(document["export"]["rows"], run.samples.len());
    // The spreads, to the bit.
    let failed = run.failed().count();
    assert_eq!(document["failed"]["count"], failed);
    assert_eq!(document["flown"], run.samples.len() - failed);
    let apogee = serde_json::to_value(run.apogee().unwrap().summary()).unwrap();
    same_bits(&document["apogee_m"], &apogee, "apogee_m");
    let distance = run
        .distribution(|flight| flight.nose_landing().map(|landing| landing.distance_m))
        .unwrap();
    let distance = serde_json::to_value(distance.summary()).unwrap();
    same_bits(
        &document["landing_distance_m"],
        &distance,
        "landing_distance_m",
    );
    let landing = run.landing().unwrap();
    let ellipse = landing.ellipse(0.95).unwrap().unwrap();
    let printed = &document["landing"]["ellipses"][1];
    assert_eq!(printed["kind"], "scatter");
    for (key, value) in [
        ("semi_major_m", ellipse.semi_major_m),
        ("semi_minor_m", ellipse.semi_minor_m),
        ("center_east_m", ellipse.center_east_m),
    ] {
        assert_eq!(
            printed[key].as_f64().unwrap().to_bits(),
            value.to_bits(),
            "{key}"
        );
    }
    let share = landing.share_inside_own(&ellipse).unwrap();
    assert_eq!(
        printed["inside"].as_f64().unwrap().to_bits(),
        share.low.to_bits()
    );
    assert_eq!(
        printed["inside_at_least"].as_f64().unwrap().to_bits(),
        share.low_bound.to_bits()
    );
}

/// #1251: the launch line of `hpr sim` and `hpr mc` says a `--wind` blows the same at every
/// height, and a note says what a ground reading flown so does to the drift, pointing to
/// `--weather`. Where a `.ork`'s stored simulation sets another site, rod or wind than the one
/// flown, a note names both; flown as stored, there is none.
#[test]
fn sim_and_mc_say_the_wind_profile_and_the_stored_launch_not_flown() {
    // The tilted-rod probe stores OpenRocket's 1 m rod, 10° from the vertical toward 225° T, in
    // calm air at sea level.
    let design = repo_file("validation/fixtures/ork/rod-flights/rod-10-southwest.ork");
    let launch = ["--wind", "4", "--wind-from", "270", "--elevation", "1400"];
    let stored = "note: the design's stored OpenRocket simulation of this configuration sets a \
                  launch HPR Sim doesn't fly. Its site is 0 m (0 ft) above sea level; this \
                  flight's is 1400 m (4593 ft). Its rod is 1 m (3.3 ft) long; this flight's rail \
                  is 1.5 m (4.9 ft). Its rod stands 80° above the horizon, leaning toward 225° T; \
                  this flight's rail stands vertical. It flies calm air; this flight flies a 4 \
                  m/s (9 mph) wind from 270° T. --elevation, --rail-length, --inclination, \
                  --heading, --wind and --wind-from set them\n";
    let one_height = "note: the wind is flown at one speed at every height, but by day it blows \
                      harder aloft than at the field.";
    let profile = "in a 4 m/s (9 mph) wind from 270° T, the same at every height\n";
    for command in [
        vec!["sim", design.as_str()],
        vec!["mc", design.as_str(), "--runs", "2", "--seed", "1"],
    ] {
        let mut args = command.clone();
        args.extend(launch);
        let output = hpr(&args);
        assert!(output.status.success(), "{command:?}: {output:?}");
        // The launch line is the flight's, on stdout; the notes are diagnostics, on stderr.
        let text = String::from_utf8(output.stdout).unwrap();
        let said = String::from_utf8(output.stderr).unwrap();
        assert!(text.contains(profile), "{command:?}: {text}");
        assert!(said.contains(stored), "{command:?}: {said}");
        assert!(said.contains(one_height), "{command:?}: {said}");
        assert!(said.contains("--weather flies a forecast's or a sounding's winds by height"));
        // In the JSON's notes too.
        args.push("--json");
        let document: Value = serde_json::from_slice(&hpr(&args).stdout).unwrap();
        let notes: Vec<&str> = document["notes"]
            .as_array()
            .unwrap()
            .iter()
            .map(|note| note.as_str().unwrap())
            .collect();
        assert!(
            notes.contains(&stored.trim_start_matches("note: ").trim_end()),
            "{command:?}: {notes:?}"
        );
        assert!(
            notes
                .iter()
                .any(|note| note.starts_with(one_height.trim_start_matches("note: "))),
            "{command:?}: {notes:?}"
        );
    }
    // Flown as the file stores it: no note on the stored launch, and in calm air none on the
    // wind's profile.
    let output = hpr(&[
        "sim",
        &design,
        "--rail-length",
        "1",
        "--inclination",
        "80",
        "--heading",
        "225",
    ]);
    assert!(output.status.success(), "{output:?}");
    let said = String::from_utf8(output.stderr).unwrap();
    assert!(!said.contains("stored OpenRocket simulation"), "{said}");
    assert!(!said.contains("one speed at every height"), "{said}");
    let text = String::from_utf8(output.stdout).unwrap();
    assert!(text.contains("in calm air\n"), "{text}");
}

/// M4.6a's bullet: `hpr mc` on a public `.ork`, with every scatter given, flies the runs the
/// Rust API's `MonteCarlo::run` flies for the same seed, bit for bit: the CLI spreads its flights
/// over threads, the library here flies them one after another. Its JSON validates, and the
/// nominal flight is `hpr sim`'s.
#[test]
fn mc_flies_a_public_ork_as_the_library_does() {
    use hpr::hpr_analysis::montecarlo::{Dispersion, MonteCarlo};
    let folder = tempfile::tempdir().unwrap();
    let csv = folder.path().join("runs.csv");
    let csv_arg = csv.to_string_lossy().into_owned();
    let design = repo_file(PROBE);
    let launch = [
        "--motor",
        "H54",
        "--wind",
        "4",
        "--wind-from",
        "270",
        "--inclination",
        "85",
        "--heading",
        "270",
    ];
    let scatter = [
        "--mass-sd",
        "0.02",
        "--cg-sd",
        "0.005",
        "--drag-sd",
        "0.05",
        "--impulse-sd",
        "0.03",
        "--burn-time-sd",
        "0.02",
        "--delay-sd",
        "0.5",
        "--wind-sd",
        "0.25",
        "--wind-from-sd",
        "15",
        "--inclination-sd",
        "1",
        "--heading-sd",
        "2",
        "--deployment-lag-sd",
        "0.3",
        "--cg-lateral-sd",
        "0.0005",
        "--thrust-tilt-sd",
        "0.1",
        "--thrust-offset-sd",
        "0.0004",
        "--fin-angle-sd",
        "0.25",
    ];
    let mut args = vec!["mc", &design, "--runs", "24", "--seed", "2026"];
    args.extend(launch);
    args.extend(scatter);
    args.extend(["--export", &csv_arg]);
    let document = json(&args, 0, "mc.schema.json");

    let (rocket, id, mount) = probe_design();
    let motor = hpr::Motor::from_catalog("H54").unwrap();
    let environment = hpr::Environment::new(0.0, 0.0, 0.0)
        .unwrap()
        .with_constant_wind(4.0, 270.0)
        .unwrap();
    let (nominal, _) = library_flight(
        rocket.clone(),
        &id,
        &mount,
        Some(&motor),
        &environment,
        |b| b.inclination_deg(85.0).heading_deg(270.0),
    );
    let mut design_rocket = rocket;
    design_rocket.configurations.retain(|c| c.id != id);
    design_rocket
        .configurations
        .push(hpr::hpr_design::Configuration {
            id: id.clone(),
            name: String::new(),
            motors: vec![hpr::hpr_design::MountedMotor {
                mount: mount.clone(),
                designation: motor.designation().to_owned(),
                diameter_m: motor.diameter_m(),
                length_m: motor.length_m(),
                motor: motor.solid_motor().clone(),
                delay: motor.delay(),
                ignition: hpr::hpr_design::Ignition::Launch,
                failed_tubes: Vec::new(),
            }],
        });
    let rocket = hpr::Rocket::from_design(design_rocket, &id).unwrap();
    let inputs = hpr::Flight::builder(&rocket, &environment, hpr_cli::sim::DEFAULT_RAIL_LENGTH_M)
        .inclination_deg(85.0)
        .heading_deg(270.0)
        .inputs()
        .unwrap();
    let dispersion = Dispersion {
        dry_mass_sd_fraction: 0.02,
        cg_sd_m: 0.005,
        drag_sd_fraction: 0.05,
        impulse_sd_fraction: 0.03,
        burn_time_sd_fraction: 0.02,
        ejection_delay_sd_s: 0.5,
        wind_speed_sd_fraction: 0.25,
        wind_heading_sd_rad: 15_f64.to_radians(),
        rail_elevation_sd_rad: 1_f64.to_radians(),
        rail_azimuth_sd_rad: 2_f64.to_radians(),
        deployment_lag_sd_s: 0.3,
        cg_lateral_sd_m: 0.0005,
        thrust_tilt_sd_rad: 0.1_f64.to_radians(),
        thrust_offset_sd_m: 0.0004,
        fin_incidence_sd_rad: 0.25_f64.to_radians(),
    };
    let run = MonteCarlo::new(inputs, dispersion).unwrap().run(2026, 24);
    assert_eq!(run.failed().count(), 0);
    same_runs(&csv, &run, &document);
    // Every input moved: no column of the draw holds one value.
    let table = hpr::hpr_analysis::table::RunTable::new(&run);
    for name in [
        "drag_scale",
        "wind_speed_scale",
        "wind_turn_rad",
        "rail_elevation_offset_rad",
        "rail_azimuth_offset_rad",
        "stage_1_dry_mass_scale",
        "stage_1_cg_shift_m",
        "motor_1_impulse_scale",
        "motor_1_burn_time_scale",
        "motor_1_ejection_delay_offset_s",
        "stage_1_cg_x_shift_m",
        "stage_1_cg_y_shift_m",
        "placed_motor_1_thrust_tilt_x_offset_rad",
        "placed_motor_1_thrust_tilt_y_offset_rad",
        "placed_motor_1_thrust_offset_x_shift_m",
        "placed_motor_1_thrust_offset_y_shift_m",
        "fin_set_1_fin_1_incidence_offset_rad",
    ] {
        let hpr::hpr_analysis::table::Values::Numbers(values) = &table.column(name).unwrap().values
        else {
            panic!("{name} isn't numbers");
        };
        assert!(values.iter().any(|v| *v != values[0]), "{name}");
    }
    // The nominal flight is `hpr sim`'s.
    let summary = nominal.summary();
    assert_eq!(
        document["nominal"]["apogee_m"].as_f64().unwrap().to_bits(),
        summary.apogee.unwrap().height_above_ground_m.to_bits()
    );
    assert_eq!(
        document["nominal"]["landing_distance_m"]
            .as_f64()
            .unwrap()
            .to_bits(),
        summary.landing.unwrap().distance_m.to_bits()
    );
    assert_eq!(document["dispersion"]["wind_from_sd_deg"], 15.0);
    assert_eq!(document["seed"], 2026);
    assert_eq!(document["runs"], 24);
    assert_eq!(document["failed"]["reasons"], json!([]));
    assert_eq!(document["landing"]["ellipses"].as_array().unwrap().len(), 3);
    // The text says what the JSON says.
    let mut args = vec!["mc", &design, "--runs", "24", "--seed", "2026"];
    args.extend(launch);
    args.extend(scatter);
    let text = streams(&args).out;
    let apogee = run.apogee().unwrap().summary();
    // The apogee's nominal, mean and standard deviation, in meters to a tenth and in whole feet.
    let spreads = SpreadsTable::of(&text);
    let column = spreads.column("apogee", "m AGL (ft)");
    for (row, value) in [
        ("nominal", summary.apogee.unwrap().height_above_ground_m),
        ("mean", apogee.mean.unwrap()),
        ("std dev", apogee.standard_deviation.unwrap()),
    ] {
        assert_eq!(
            spreads.cell(row, column),
            &SpreadsCell {
                si: format!("{value:.1}"),
                us: Some(format!("{:.0}", value / FOOT_M)),
            },
            "{row}\n{text}"
        );
    }
    assert!(
        text.contains("24 simulated flights, seed 2026: 0 failed"),
        "{text}"
    );
    assert!(text.contains("--wind-from-sd 15"), "{text}");
}

/// M4.6a's bullet: a staged `.ork`, its booster dropping under power with a parachute on each
/// part, is scattered with its separation, and `hpr mc` flies the library's runs bit for bit:
/// the booster's landing in its own columns, both parachutes' lags drawn.
#[test]
fn mc_flies_a_staged_ork_as_the_library_does() {
    use hpr::hpr_analysis::montecarlo::{Dispersion, MonteCarlo};
    let ork = two_stage_ork()
        .replacen(
            "<subcomponents><trapezoidfinset><name>Sustainer fins</name>",
            &format!(
                "<subcomponents>{}<trapezoidfinset><name>Sustainer fins</name>",
                apogee_parachute("Sustainer chute", 0.45)
            ),
            1,
        )
        .replacen(
            "<subcomponents><trapezoidfinset><name>Booster fins</name>",
            &format!(
                "<subcomponents>{}<trapezoidfinset><name>Booster fins</name>",
                apogee_parachute("Booster chute", 0.3)
            ),
            1,
        );
    assert_eq!(ork.matches("<parachute>").count(), 2);
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("two-stage.ork");
    std::fs::write(&path, &ork).unwrap();
    let path = path.to_string_lossy().into_owned();
    let csv = folder.path().join("runs.csv");
    let csv_arg = csv.to_string_lossy().into_owned();
    let document = json(
        &[
            "mc",
            &path,
            "--runs",
            "12",
            "--seed",
            "5",
            "--wind",
            "3",
            "--wind-sd",
            "0.2",
            "--mass-sd",
            "0.02",
            "--impulse-sd",
            "0.03",
            "--burn-time-sd",
            "0.02",
            "--deployment-lag-sd",
            "0.5",
            "--export",
            &csv_arg,
        ],
        0,
        "mc.schema.json",
    );

    let (inputs, tumbles) = staged_inputs(&ork, 3.0);
    // The two parachutes, and the booster's tumble from the split until its own opens.
    assert_eq!(tumbles, [false, false, true]);
    let dispersion = Dispersion {
        dry_mass_sd_fraction: 0.02,
        impulse_sd_fraction: 0.03,
        burn_time_sd_fraction: 0.02,
        wind_speed_sd_fraction: 0.2,
        deployment_lag_sd_s: 0.5,
        ..Dispersion::default()
    };
    let run = MonteCarlo::new(inputs, dispersion).unwrap().run(5, 12);
    assert_eq!(run.failed().count(), 0);
    same_runs(&csv, &run, &document);
    let table = hpr::hpr_analysis::table::RunTable::new(&run);
    let names: Vec<&str> = table.columns().iter().map(|c| c.name.as_str()).collect();
    for name in [
        "stage_2_dry_mass_scale",
        "motor_2_impulse_scale",
        "device_2_deployment_lag_offset_s",
        "part_1_landing_east_m",
    ] {
        assert!(names.contains(&name), "{name}: {names:?}");
    }
    for sample in &run.samples {
        let summary = sample.summary().unwrap();
        assert_eq!(summary.body_landings.len(), 1);
        // Each parachute's lag is drawn; the tumble, triggered at the split, has none.
        let lags = &sample.draw.deployment_lag_offset_s;
        assert!(
            lags[0] != 0.0 && lags[1] != 0.0 && lags[2] == 0.0,
            "{lags:?}"
        );
    }
}

/// The library's inputs for a staged `.ork`, as `hpr sim` flies it in a constant wind from the
/// east (m/s), and which of its devices are hpr's tumbles.
fn staged_inputs(
    ork: &str,
    wind_m_s: f64,
) -> (hpr::hpr_analysis::montecarlo::FlightInputs, Vec<bool>) {
    let file = hpr::hpr_io::ork::read(ork.as_bytes()).unwrap().value;
    let design = hpr::hpr_io::ork::design(&file).value;
    let configuration = design.motors.default_configuration().unwrap();
    let assembly = design.rocket.assemble(&configuration.id).unwrap();
    let separations = hpr::ork::separations(configuration.stagings(), &assembly).unwrap();
    let devices =
        hpr::ork::separated_recovery(&design.recovery, &design.rocket, &assembly, &separations)
            .unwrap()
            .devices;
    let tumbles = devices
        .iter()
        .map(|device| matches!(device.drag, hpr::DeviceDrag::Tumble { .. }))
        .collect();
    let mut rocket = hpr::Rocket::from_design(design.rocket.clone(), &configuration.id).unwrap();
    for device in devices {
        rocket.add_parachute(device);
    }
    let environment = hpr::Environment::new(0.0, 0.0, 0.0)
        .unwrap()
        .with_constant_wind(wind_m_s, 0.0)
        .unwrap();
    let inputs = hpr::Flight::builder(&rocket, &environment, hpr_cli::sim::DEFAULT_RAIL_LENGTH_M)
        .separations(separations)
        .inputs()
        .unwrap();
    (inputs, tumbles)
}

/// M4.6a, found in review: a payload dropped from its spent booster before apogee ends the
/// stack's flight at the split, so its landing is the part's that keeps the nose. `hpr mc`
/// counts that landing in its spreads, ellipses, CSV and nominal flight, as the library's run
/// has it. A drawn lag on the payload's parachute, which fires at the split, would leave it
/// climbing with no drag: those flights fail by name and are counted.
#[test]
fn mc_lands_a_payload_dropped_before_apogee() {
    use hpr::hpr_analysis::montecarlo::{Dispersion, MonteCarlo};
    let folder = tempfile::tempdir().unwrap();
    let ork = payload_ork(2.0, "lowerstageseparation");
    let path = folder.path().join("payload.ork");
    std::fs::write(&path, &ork).unwrap();
    let path = path.to_string_lossy().into_owned();
    let csv = folder.path().join("runs.csv");
    let csv_arg = csv.to_string_lossy().into_owned();
    let document = json(
        &[
            "mc",
            &path,
            "--runs",
            "10",
            "--seed",
            "3",
            "--wind",
            "3",
            "--wind-sd",
            "0.2",
            "--impulse-sd",
            "0.03",
            "--export",
            &csv_arg,
        ],
        0,
        "mc.schema.json",
    );
    let (inputs, _) = staged_inputs(&ork, 3.0);
    let dispersion = Dispersion {
        impulse_sd_fraction: 0.03,
        wind_speed_sd_fraction: 0.2,
        ..Dispersion::default()
    };
    let run = MonteCarlo::new(inputs.clone(), dispersion)
        .unwrap()
        .run(3, 10);
    assert_eq!(run.failed().count(), 0);
    for sample in &run.samples {
        let summary = sample.summary().unwrap();
        assert!(summary.landing.is_none());
        assert!(summary.nose_landing().is_some());
    }
    same_runs(&csv, &run, &document);
    assert_eq!(document["landing_distance_m"]["count"], 10);
    assert!(document["nominal"]["landing_distance_m"].as_f64().unwrap() > 0.0);
    let table = std::fs::read_to_string(&csv).unwrap();
    let header: Vec<&str> = table.lines().next().unwrap().split(',').collect();
    let column = header
        .iter()
        .position(|name| *name == "landing distance [m]")
        .unwrap();
    for line in table.lines().skip(1) {
        assert!(!line.split(',').nth(column).unwrap().is_empty(), "{line}");
    }

    // With the parachute's lag scattered, the flights whose drawn lag is positive fail by name.
    let document = json(
        &[
            "mc",
            &path,
            "--runs",
            "12",
            "--seed",
            "3",
            "--deployment-lag-sd",
            "0.5",
        ],
        0,
        "mc.schema.json",
    );
    let dispersion = Dispersion {
        deployment_lag_sd_s: 0.5,
        ..Dispersion::default()
    };
    let run = MonteCarlo::new(inputs, dispersion).unwrap().run(3, 12);
    let failed = run.failed().count();
    assert!(0 < failed && failed < 12, "{failed}");
    assert_eq!(document["failed"]["count"], failed);
    let reasons = document["failed"]["reasons"].to_string();
    assert!(
        reasons.contains("time of a split with nothing left to burn, before apogee"),
        "{reasons}"
    );
}

/// `hpr sim` marks the landing of a rocket that falls on its airframe, and `hpr mc` marks the landing distance's bound and the ellipses, with how many flights fell so. The guides'
/// Level 1 rocket has landed before a 40 s delay's charge fires; a 10 s delay's fires half a second
/// after apogee, and with a spread of 0.5 s some flights' fire past the second the rule allows.
#[test]
fn mc_marks_the_landings_of_flights_that_fell_with_nothing_open() {
    let design = repo_file("validation/fixtures/ork/guides/level-1.ork");
    let mc = |delay: &str, more: &[&str]| {
        let args = [
            &["mc", design.as_str(), "--offline", "--motor", "H170M"][..],
            &["--delay", delay, "--runs", "60", "--wind", "5"][..],
            &["--mass-sd", "0.02"][..],
            more,
        ]
        .concat();
        let fell = json(&args, 0, "mc.schema.json")["landing"]["unbraked"]
            .as_u64()
            .unwrap();
        let out = streams(&args).out;
        (fell, out.split_whitespace().collect::<Vec<_>>().join(" "))
    };
    let marks = |fell: u64| {
        let why = format!(
            "not a prediction, as {fell} of 60 flights had no recovery device open soon after \
             apogee"
        );
        [
            format!("; the landing distance is {why}"),
            format!("the ellipses are {why}"),
        ]
    };
    let (fell, out) = mc("40", &[]);
    assert_eq!(fell, 60);
    for mark in marks(60) {
        assert!(out.contains(&mark), "{out}");
    }
    // The apogee's bound stands: nothing about the fall moves it.
    assert!(!out.contains("; not a prediction"), "{out}");
    let (fell, out) = mc("10", &["--delay-sd", "0.5"]);
    assert!(0 < fell && fell < 60, "{fell}");
    for mark in marks(fell) {
        assert!(out.contains(&mark), "{out}");
    }
    let (fell, out) = mc("10", &[]);
    assert_eq!(fell, 0);
    assert!(!out.contains("not a prediction, as"), "{out}");
}

/// M4.6a's bullet: failed flights are counted, never dropped: each reason printed with how many
/// failed so, the spreads counting them as tried, and their rows in the CSV marked failed.
#[test]
fn mc_counts_and_prints_its_failed_flights() {
    let folder = tempfile::tempdir().unwrap();
    let csv = folder.path().join("runs.csv");
    let csv_arg = csv.to_string_lossy().into_owned();
    let design = repo_file(PROBE);
    // A 60% scatter in the mass draws a negative mass now and then.
    let args = [
        "mc",
        &design,
        "--motor",
        "H54",
        "--runs",
        "20",
        "--mass-sd",
        "0.6",
        "--export",
        &csv_arg,
    ];
    let document = json(&args, 0, "mc.schema.json");
    let failed = document["failed"]["count"].as_u64().unwrap();
    assert!(failed > 0 && failed < 20, "{failed}");
    assert_eq!(document["flown"].as_u64().unwrap() + failed, 20);
    assert_eq!(document["apogee_m"]["attempted"], 20);
    assert_eq!(document["apogee_m"]["count"].as_u64().unwrap(), 20 - failed);
    let reasons = document["failed"]["reasons"].as_array().unwrap();
    let counted: u64 = reasons.iter().map(|r| r["count"].as_u64().unwrap()).sum();
    assert_eq!(counted, failed);
    let rows = std::fs::read_to_string(&csv).unwrap();
    assert_eq!(
        rows.lines()
            .filter(|line| line.contains(",failed,"))
            .count() as u64,
        failed
    );
    let first = reasons[0]["first_index"].as_u64().unwrap();
    assert!(
        rows.lines()
            .nth(first as usize + 1)
            .unwrap()
            .starts_with(&format!("{first},failed,flight,")),
        "{rows}"
    );
    let text = streams(&args[..args.len() - 2]);
    assert!(
        text.out
            .contains(&format!("20 simulated flights, seed 0: {failed} failed")),
        "{}",
        text.out
    );
    // The failed flights' reasons, on standard error.
    assert!(text.err.contains("warning: "), "{}", text.err);
    assert!(text.err.contains("mass"), "{}", text.err);
    // One failure in 20 is already too many to bound the tails: the 95th percentile of 20
    // (h = 18.05) leans on the 20th flight, and the 5th on the first (#1200).
    for spread in ["apogee_m", "landing_distance_m"] {
        for tail in ["p05_counting_missing", "p95_counting_missing"] {
            assert_eq!(document[spread][tail], "unbounded", "{spread} {tail}");
        }
    }
    assert!(
        text.out
            .contains("the rows from mean to 95% count only the flights with a value"),
        "{}",
        text.out
    );
    // The apogee's two cells at worst, the 5% and the 95%, are `unbounded` with no bracket, and no
    // other apogee cell is; so are the landing distance's.
    let spreads = SpreadsTable::of(&text.out);
    for (name, units) in [("apogee", "m AGL (ft)"), ("landing distance", "m (ft)")] {
        let column = spreads.column(name, units);
        let unbounded: Vec<&str> = spreads
            .rows
            .iter()
            .filter(|(_, row)| row[column].si == "unbounded")
            .map(|(label, _)| label.as_str())
            .collect();
        assert_eq!(unbounded, ["5%, at worst", "95%, at worst"], "{name}");
        for label in unbounded {
            assert_eq!(spreads.cell(label, column).us, None, "{name} {label}");
        }
    }
}

/// #1200: with a few flights failed, the 5% and 95% of every flight tried place each failed
/// flight past that end. The JSON's values are recomputed here from the exported apogees and
/// landing distances, the failed flights as infinities, and each lies outside the column taken
/// over the flown flights alone: the 95% higher, the 5% lower.
#[test]
fn mc_places_its_failed_flights_past_each_tail() {
    let folder = tempfile::tempdir().unwrap();
    let csv = folder.path().join("runs.csv");
    let csv_arg = csv.to_string_lossy().into_owned();
    let design = repo_file(PROBE);
    // A 45% scatter in the mass fails about one flight in a hundred, too few to unbound the
    // tails of 100 (that takes 5).
    let args = [
        "mc",
        &design,
        "--motor",
        "H54",
        "--runs",
        "100",
        "--mass-sd",
        "0.45",
        "--export",
        &csv_arg,
    ];
    let document = json(&args, 0, "mc.schema.json");
    let failed = document["failed"]["count"].as_u64().unwrap();
    assert!((1..=4).contains(&failed), "{failed}");
    let rows = std::fs::read_to_string(&csv).unwrap();
    let header: Vec<&str> = rows.lines().next().unwrap().split(',').collect();
    // Definition 7 over all 100 flights, a failed one as +∞ above or −∞ below.
    let worst = |column: &str, p: f64, above: bool| -> Option<f64> {
        let at = header.iter().position(|name| *name == column).unwrap();
        let mut values: Vec<f64> = rows
            .lines()
            .skip(1)
            .filter(|row| row.contains(",flown,"))
            .map(|row| row.split(',').nth(at).unwrap().parse::<f64>().unwrap())
            .collect();
        let missing = 100 - values.len();
        let pad = if above {
            f64::INFINITY
        } else {
            f64::NEG_INFINITY
        };
        values.extend(std::iter::repeat_n(pad, missing));
        values.sort_by(f64::total_cmp);
        let h = 99.0 * p;
        let i = h.floor() as usize;
        let f = h - h.floor();
        let q = if f == 0.0 {
            values[i]
        } else {
            values[i] + f * (values[i + 1] - values[i])
        };
        q.is_finite().then_some(q)
    };
    for (spread, column) in [
        ("apogee_m", "apogee [m]"),
        ("landing_distance_m", "landing distance [m]"),
    ] {
        let figure = &document[spread];
        let high = figure["p95_counting_missing"]["value"].as_f64().unwrap();
        let low = figure["p05_counting_missing"]["value"].as_f64().unwrap();
        let expected_high = worst(column, 0.95, true).unwrap();
        let expected_low = worst(column, 0.05, false).unwrap();
        assert!(
            (high - expected_high).abs() <= 1e-9 * expected_high.abs(),
            "{spread}"
        );
        assert!(
            (low - expected_low).abs() <= 1e-9 * expected_low.abs(),
            "{spread}"
        );
        // The direction: each failed flight can only push its tail outward.
        assert!(high > figure["p95"].as_f64().unwrap(), "{spread}: {figure}");
        assert!(low < figure["p05"].as_f64().unwrap(), "{spread}: {figure}");
    }
    let text = streams(&args[..args.len() - 2]);
    assert!(
        text.out.contains(&format!(
            "the rows from mean to 95% count only the flights with a value, of 100: {} with an \
             apogee",
            100 - failed
        )),
        "{}",
        text.out
    );
    // The two rows at worst, under the table's others: the low tail under `5%, at worst` and the
    // high under `95%, at worst`, each in meters to a tenth and in whole feet, where the table's
    // columns put them.
    let spreads = SpreadsTable::of(&text.out);
    assert_eq!(
        spreads.labels(),
        [
            "nominal",
            "mean",
            "std dev",
            "5%",
            "median",
            "95%",
            "5%, at worst",
            "95%, at worst"
        ],
        "{}",
        text.out
    );
    for (name, units, spread) in [
        ("apogee", "m AGL (ft)", "apogee_m"),
        ("landing distance", "m (ft)", "landing_distance_m"),
    ] {
        let column = spreads.column(name, units);
        for (label, tail) in [
            ("5%, at worst", "p05_counting_missing"),
            ("95%, at worst", "p95_counting_missing"),
        ] {
            let value = document[spread][tail]["value"].as_f64().unwrap();
            assert_eq!(
                spreads.cell(label, column),
                &SpreadsCell {
                    si: format!("{value:.1}"),
                    us: Some(format!("{:.0}", value / 0.3048)),
                },
                "{name} {label}\n{}",
                text.out
            );
        }
    }
    // The margin table counts them too (#1249): each margin's low tail, a failed flight placed
    // below the least, sits under its 5% and prints rounded down under `5%, at worst` (#1223).
    let margin_keys = ["pad_margin_cal", "rail_exit_margin_cal", "min_margin_cal"];
    let at_worst = |key: &str| {
        document[key]["p05_counting_missing"]["value"]
            .as_f64()
            .unwrap()
    };
    for key in margin_keys {
        assert!(
            at_worst(key) < document[key]["p05"].as_f64().unwrap(),
            "{key}"
        );
    }
    let (_, margins) = text.out.split_once("\nstatic margin; ").unwrap();
    let worst_row: Vec<&str> = margins
        .lines()
        .find_map(|line| line.strip_prefix("5%, at worst"))
        .unwrap_or_else(|| panic!("{}", text.out))
        .split_whitespace()
        .collect();
    let expected = margin_keys.map(|key| format!("{:.2}", hundredths_down(at_worst(key))));
    assert_eq!(worst_row, expected, "{}", text.out);
    // With nothing failed, nothing is added.
    let calm = streams(&[
        "mc",
        &design,
        "--motor",
        "H54",
        "--runs",
        "20",
        "--mass-sd",
        "0.02",
    ]);
    assert!(calm.out.contains("seed 0: 0 failed"), "{}", calm.out);
    assert!(
        !calm.out.contains("count only the flights with a value"),
        "{}",
        calm.out
    );
    assert!(!calm.out.contains("at worst"), "{}", calm.out);
    // No device opens on this design, so the table has no opening rows.
    assert!(!text.out.contains("opening shock"), "{}", text.out);
    assert!(!text.out.contains("opening airspeed"), "{}", text.out);
}

/// `value` rounded down to a hundredth, as `hpr`'s text rounds a margin (#1223), a part in 10⁹
/// let go.
fn hundredths_down(value: f64) -> f64 {
    let scaled = 100.0 * value;
    (scaled + scaled.abs() * 1e-9).floor() / 100.0
}

/// Issues #1249 and #1354: `hpr sim` gives the static margin on the pad, every motor loaded, beside
/// the rail exit's and the least in flight, each rounded down (#1223); names a caliber that isn't
/// the widest body's diameter; and says whose center of gravity the margins are counted from, in
/// its text and its JSON.
#[test]
fn sim_gives_the_pad_margin_its_caliber_and_its_cg_source() {
    let path = repo_file("validation/designs/synthetic-54mm-three-fin.json");
    let flight = |path: &str| {
        let args = ["sim", path, "--offline", "--no-spread"];
        (json(&args, 0, "sim.schema.json"), streams(&args).out)
    };
    let (document, out) = flight(&path);
    let summary = &document["summary"];
    let margin = |document: &Value, key: &str| {
        document["summary"][key]["static_margin"]["margin_cal"]
            .as_f64()
            .unwrap_or_else(|| panic!("{key}: {document:#}"))
    };
    let (pad, rail) = (
        margin(&document, "pad_stability"),
        margin(&document, "rail_exit_stability"),
    );
    assert_eq!(summary["pad_stability"]["time_s"], 0.0);
    // The burn moves the center of gravity forward, so the pad's margin is the smaller.
    assert!(pad < rail, "{pad} {rail}");
    let least = &summary["min_static_margin_cal"];
    let line = format!(
        "\nstatic margin         {:.2} calibers on the pad, {:.2} calibers off the rail; least in \
         flight {:.2} calibers, at {:.2} s, before apogee\n",
        hundredths_down(pad),
        hundredths_down(rail),
        hundredths_down(least["value"].as_f64().unwrap()),
        least["time_s"].as_f64().unwrap()
    );
    assert!(out.contains(&line), "{line}: {out}");
    assert_eq!(
        document["design"]["reference"],
        json!({"kind": "widest_body", "diameter_m": 0.0563, "widest_body_diameter_m": 0.0563})
    );
    assert_eq!(
        document["design"]["center_of_gravity"],
        json!({"stated": [], "drawn": ["sustainer"], "parts_stated": 0})
    );
    assert!(
        out.contains(
            "aft of the nose tip, off the rail; the CG from the parts as the file draws them\n"
        ),
        "{out}"
    );
    assert!(!out.contains("a caliber here"), "{out}");

    // A reference diameter of the file's own, smaller than the widest body's, and the stage's
    // center of gravity stated.
    let folder = tempfile::tempdir().unwrap();
    let mut design: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    design["reference_diameter"] = json!({"kind": "custom", "diameter_m": 0.05});
    design["stages"][0]["overrides"] = json!({"cg_aft_m": 0.6});
    let stated = folder.path().join("stated.json");
    std::fs::write(&stated, design.to_string()).unwrap();
    let (document, out) = flight(&stated.to_string_lossy());
    assert_eq!(
        document["design"]["reference"],
        json!({"kind": "custom", "diameter_m": 0.05, "widest_body_diameter_m": 0.0563})
    );
    assert!(
        out.contains(
            " before apogee; a caliber here is the diameter the file gives, 50.0 mm (1.97 in), \
             not the widest body's, 56.3 mm (2.22 in)\n"
        ),
        "{out}"
    );
    assert_eq!(
        document["design"]["center_of_gravity"],
        json!({"stated": ["sustainer"], "drawn": [], "parts_stated": 0})
    );
    assert!(
        out.contains("off the rail; the CG the file states for the rocket, the motor's added\n"),
        "{out}"
    );
    // The stated center of gravity, 0.6 m aft of the stage's forward end, is the CG on the pad
    // with the motor's added: aft of it, as the motor sits aft.
    let cg_m = document["summary"]["pad_stability"]["cg_station_m"]
        .as_f64()
        .unwrap();
    assert!(cg_m > 0.6, "{cg_m}");
}

/// Each margin in `value` that stands without a low end, by its path, and how many margins there
/// are: an object with a `margin_cal`, or a least margin of the summary.
fn margins_without_a_low_end(value: &Value, path: &str, seen: &mut usize) -> Vec<String> {
    let children: Vec<(String, &Value)> = match value {
        Value::Object(map) => map
            .iter()
            .map(|(key, child)| (format!("{path}/{key}"), child))
            .collect(),
        Value::Array(items) => items.iter().map(|child| (path.to_owned(), child)).collect(),
        _ => return Vec::new(),
    };
    let mut alone = Vec::new();
    let margin = value.get("margin_cal").is_some() || path.ends_with("_margin_cal");
    if value.is_object() && margin && !path.ends_with("/low_end") {
        *seen += 1;
        if value["low_end"].is_null() {
            alone.push(path.to_owned());
        }
    }
    for (path, child) in children {
        alone.extend(margins_without_a_low_end(child, &path, seen));
    }
    alone
}

/// Issue #730: on a rocket with one fin set behind another the margin reads high, so `hpr sim`
/// never gives it alone. In the JSON each margin holds its low end, ahead of the figure it stands
/// beside; in the text each prints from its low end up.
#[test]
fn sim_never_gives_the_high_margin_of_fins_in_line_alone() {
    let path = repo_file("validation/designs/synthetic-two-stage-75mm-54mm.json");
    let args = ["sim", &path, "--offline", "--no-spread"];
    let document = json(&args, 0, "sim.schema.json");
    let mut seen = 0;
    let alone = margins_without_a_low_end(&document["summary"], "summary", &mut seen);
    assert!(alone.is_empty(), "{alone:?}");
    // The pad's two, the rail exit's two, and the least static and flight margins, over the climb and
    // while a motor burns.
    assert_eq!(seen, 8);

    let out = streams(&args).out;
    // The written document gives the low end first too.
    let mut with_json = args.to_vec();
    with_json.push("--json");
    let written = streams(&with_json).out;
    let summary = &written[written.find("\"min_static_margin_cal\"").unwrap()..];
    let (low_at, high_at) = (summary.find("\"low_end\""), summary.find("\"value\""));
    assert!(low_at.unwrap() < high_at.unwrap(), "{summary}");

    let summary = &document["summary"];
    let ends = |margin: &Value, high: &str| {
        let low = margin["low_end"].get(high).unwrap().as_f64().unwrap();
        let high = margin[high].as_f64().unwrap();
        assert!(low < high, "{margin}");
        format!(
            "{:.2} to {:.2}",
            hundredths_down(low),
            hundredths_down(high)
        )
    };
    let pad = ends(&summary["pad_stability"]["static_margin"], "margin_cal");
    let rail = ends(
        &summary["rail_exit_stability"]["static_margin"],
        "margin_cal",
    );
    let line = out
        .lines()
        .find(|line| line.starts_with("static margin"))
        .unwrap();
    assert!(
        line.contains(&format!(
            "{pad} calibers on the pad, {rail} calibers off the rail; least in flight "
        )),
        "{line}"
    );
    assert!(
        line.contains(
            "; read the low end, given first: the second figure counts each fin set as if alone, \
             and reads high (#730)"
        ),
        "{line}"
    );
    // The low end is below zero, and no flag says that the rocket may be unstable: the line does.
    let on_the_pad = &summary["pad_stability"]["static_margin"]["low_end"]["margin_cal"];
    assert!(on_the_pad.as_f64().unwrap() < 0.0, "{on_the_pad}");
    assert!(
        !document["flags"].to_string().contains("unstable"),
        "{}",
        document["flags"]
    );
    assert!(
        line.contains(
            ". The low end is below zero: the rocket may be unstable, and its apogee is then not \
             a prediction"
        ),
        "{line}"
    );
    // The least in flight: its low end, then the figure that reads high.
    let least = &summary["min_static_margin_cal"];
    let (low, high) = (&least["low_end"]["value"], &least["value"]);
    let at = |value: &Value| format!("{:.2}", hundredths_down(value.as_f64().unwrap()));
    let tail = &line[line.find("least in flight").unwrap()..];
    let (low_at, high_at) = (tail.find(&at(low)), tail.find(&at(high)));
    assert!(low_at.unwrap() < high_at.unwrap(), "{tail}");
    // The center of pressure runs from the low end's too.
    let rail = &summary["rail_exit_stability"]["static_margin"];
    let (low_m, high_m) = (
        rail["low_end"]["cp_station_m"].as_f64().unwrap(),
        rail["cp_station_m"].as_f64().unwrap(),
    );
    assert!(low_m < high_m);
    assert!(
        out.contains(&format!("{low_m:.3} m")) && out.contains(&format!(" to {high_m:.3} m")),
        "{out}"
    );

    // A rocket with one fin set has no low end, and its text says nothing of one.
    let single = repo_file("validation/designs/synthetic-54mm-three-fin.json");
    let args = ["sim", &single, "--offline", "--no-spread"];
    let document = json(&args, 0, "sim.schema.json");
    let mut seen = 0;
    let alone = margins_without_a_low_end(&document["summary"], "summary", &mut seen);
    assert_eq!((alone.len(), seen), (8, 8));
    let out = streams(&args).out;
    assert!(!out.contains("low end") && !out.contains("#730"), "{out}");
}

/// Issue #730 in `hpr mc`: the low ends' spreads and their table come before the margins that read
/// high, and the export has a column for each least low end ahead of the high one's.
#[test]
fn mc_never_gives_the_high_margin_of_fins_in_line_alone() {
    let folder = tempfile::tempdir().unwrap();
    let csv = folder.path().join("runs.csv");
    let csv_arg = csv.to_string_lossy().into_owned();
    let path = repo_file("validation/designs/synthetic-two-stage-75mm-54mm.json");
    let args = [
        "mc",
        &path,
        "--offline",
        "--runs",
        "10",
        "--cg-sd",
        "0.01",
        "--seed",
        "3",
        "--export",
        &csv_arg,
    ];
    let document = json(&args, 0, "mc.schema.json");
    for (low, high) in [
        ("pad_margin_low_end_cal", "pad_margin_cal"),
        ("rail_exit_margin_low_end_cal", "rail_exit_margin_cal"),
        ("min_margin_low_end_cal", "min_margin_cal"),
    ] {
        assert_eq!(document[low]["count"], document[high]["count"], "{low}");
        for key in ["mean", "p05", "p50", "p95"] {
            let figure = |name: &str| document[name][key].as_f64().unwrap();
            assert!(figure(low) < figure(high), "{low} {key}");
        }
        let nominal = |name: &str| document["nominal"][name].as_f64().unwrap();
        assert!(nominal(low) < nominal(high), "{low}");
    }
    let out = streams(&args[..args.len() - 2]).out;
    let low_table = out.find("static margin at its low end, ").unwrap();
    let high_table = out
        .find("static margin with each fin set counted as if alone, which reads high")
        .unwrap();
    assert!(low_table < high_table, "{out}");
    let cell = |key: &str| {
        let value = document["nominal"][key].as_f64().unwrap();
        format!("{:.2}", hundredths_down(value))
    };
    assert!(out[low_table..high_table].contains(&cell("pad_margin_low_end_cal")));
    assert!(out[high_table..].contains(&cell("pad_margin_cal")));

    // Every flight's low end is below zero off the rail, where the motor burns, and no flight raises
    // the flag, which reads the high margin: the count at the low end is all ten.
    let off_the_rail = &document["rail_exit_margin_low_end_cal"]["max"];
    assert!(off_the_rail.as_f64().unwrap() < 0.0, "{off_the_rail}");
    assert!(!document["flags"].to_string().contains("unstable"));
    let low = &document["unstable_at_low_end"];
    assert_eq!((&low["flights"], &low["failed"]), (&10.into(), &0.into()));
    assert_eq!(low["up_to"], 1.0);
    let words: Vec<&str> = out.split_whitespace().collect();
    assert!(
        words.join(" ").contains(
            "the flags read the high margin; at its low end 10 of 10 flights have a margin \
             below zero under power, or none to give; up to 100"
        ),
        "{out}"
    );

    let rows = std::fs::read_to_string(&csv).unwrap();
    let header = rows.lines().next().unwrap();
    for kind in ["static", "flight"] {
        let at = |name: String| {
            header
                .find(&name)
                .unwrap_or_else(|| panic!("{name}: {header}"))
        };
        let low = at(format!("min {kind} margin low end [cal]"));
        assert!(low < at(format!("min {kind} margin [cal]")), "{header}");
    }

    // A rocket with one fin set: no low end in the JSON, one table in the text.
    let single = repo_file("validation/designs/synthetic-54mm-three-fin.json");
    let args = ["mc", &single, "--offline", "--runs", "5", "--cg-sd", "0.01"];
    let document = json(&args, 0, "mc.schema.json");
    assert_eq!(document["pad_margin_low_end_cal"], Value::Null);
    assert_eq!(document["nominal"]["pad_margin_low_end_cal"], Value::Null);
    assert_eq!(document["unstable_at_low_end"], Value::Null);
    let out = streams(&args).out;
    assert!(
        !out.contains("low end") && !out.contains("as if alone"),
        "{out}"
    );
}

/// Issue #1249: `hpr mc` spreads the static margin on the pad, off the rail and the least in
/// flight, in a table of its own under the apogee's: the nominal flight's, then the scattered
/// flights' statistics, each rounded down and the standard deviation up (#1223). Its JSON keeps
/// them whole.
#[test]
fn mc_spreads_the_static_margin() {
    let path = repo_file("validation/designs/synthetic-54mm-three-fin.json");
    let args = [
        "mc",
        &path,
        "--offline",
        "--runs",
        "20",
        "--cg-sd",
        "0.01",
        "--seed",
        "3",
    ];
    let document = json(&args, 0, "mc.schema.json");
    let out = streams(&args).out;
    let spread = |key: &str| &document[key];
    for key in ["pad_margin_cal", "rail_exit_margin_cal", "min_margin_cal"] {
        let figure = spread(key);
        assert_eq!(figure["count"], 20, "{key}");
        let (p05, p50, p95) = (
            figure["p05"].as_f64().unwrap(),
            figure["p50"].as_f64().unwrap(),
            figure["p95"].as_f64().unwrap(),
        );
        assert!(p05 < p50 && p50 < p95, "{key}: {figure}");
    }
    let nominal = &document["nominal"];
    let pad = nominal["pad_margin_cal"].as_f64().unwrap();
    let rail = nominal["rail_exit_margin_cal"].as_f64().unwrap();
    assert!(pad < rail, "{pad} {rail}");
    let row = |label: &str, values: [f64; 3]| {
        format!(
            "\n{label:<7}  {:>10.2}  {:>12.2}  {:>15.2}\n",
            values[0], values[1], values[2]
        )
    };
    let cells = |statistic: &str, round: fn(f64) -> f64| {
        ["pad_margin_cal", "rail_exit_margin_cal", "min_margin_cal"]
            .map(|key| round(spread(key)[statistic].as_f64().unwrap()))
    };
    assert!(
        out.contains(
            "\nstatic margin; the CG from the parts as the file draws them\n         on the pad  \
             off the rail  least in flight\n           calibers      calibers         calibers\n"
        ),
        "{out}"
    );
    let least = nominal["min_margin_cal"].as_f64().unwrap();
    for (label, values) in [
        ("nominal", [pad, rail, least].map(hundredths_down)),
        ("mean", cells("mean", hundredths_down)),
        ("5%", cells("p05", hundredths_down)),
        ("median", cells("p50", hundredths_down)),
        ("95%", cells("p95", hundredths_down)),
        (
            "std dev",
            cells("standard_deviation", |value| {
                let scaled = 100.0 * value;
                (scaled - scaled.abs() * 1e-9).ceil() / 100.0
            }),
        ),
    ] {
        let line = row(label, values);
        assert!(out.contains(&line), "{line}: {out}");
    }
    // The low side is a margin's unsafe one, so it has a bound of its own under the table, as the
    // apogee's high side has: none under 59 flights, and at 59 the least of them, as 0.95^59 is
    // under 5%. Before, only the high side had one.
    assert!(
        out.replace('\n', " ").contains(
            "on the pad none, it takes 59 flights; off the rail none, it takes 59 flights; least \
             in flight none, it takes 59 flights"
        ),
        "{out}"
    );
    let args = [
        "mc",
        &path,
        "--offline",
        "--runs",
        "59",
        "--cg-sd",
        "0.01",
        "--seed",
        "3",
    ];
    let document = json(&args, 0, "mc.schema.json");
    let bounds = ["pad_margin_cal", "rail_exit_margin_cal", "min_margin_cal"].map(|key| {
        let least = document[key]["min"].as_f64().unwrap();
        assert_eq!(
            document[key]["lower_95_95"],
            json!({"value": least}),
            "{key}"
        );
        format!("{:.2}", hundredths_down(least))
    });
    let said = format!(
        "a flight without one counted below): on the pad {}; off the rail {}; least in flight {} ",
        bounds[0], bounds[1], bounds[2]
    );
    let out = streams(&args).out.replace('\n', " ");
    assert!(out.contains(&said), "{said}: {out}");
}

/// With nothing scattered every flight of `hpr mc` is `hpr sim`'s, so each margin's row, the
/// nominal flight's and every percentile, is the margin `hpr sim` gives under the same name. The
/// two-stage example tells the three apart: 2.47 calibers on the pad, 2.61 off the rail, and 1.43
/// where the sustainer flies on alone, its least. A row that held another's margin would read
/// a whole caliber high there. In a wind from the south it lands to the north, and the landing
/// distance is that drift.
#[test]
fn mc_with_nothing_scattered_gives_sims_margins_and_landing() {
    let ork = two_stage_ork()
        .replacen(
            "<subcomponents><trapezoidfinset><name>Sustainer fins</name>",
            &format!(
                "<subcomponents>{}<trapezoidfinset><name>Sustainer fins</name>",
                apogee_parachute("Sustainer chute", 0.45)
            ),
            1,
        )
        .replacen(
            "<subcomponents><trapezoidfinset><name>Booster fins</name>",
            &format!(
                "<subcomponents>{}<trapezoidfinset><name>Booster fins</name>",
                apogee_parachute("Booster chute", 0.3)
            ),
            1,
        );
    assert_eq!(ork.matches("<parachute>").count(), 2);
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("two-stage.ork");
    std::fs::write(&path, ork).unwrap();
    let path = path.to_string_lossy().into_owned();
    let wind = ["--wind", "4", "--wind-from", "180"];
    let sim = json(
        &[&["sim", path.as_str(), "--no-spread"][..], &wind].concat(),
        0,
        "sim.schema.json",
    );
    let mc = json(
        &[&["mc", path.as_str(), "--runs", "3"][..], &wind].concat(),
        0,
        "mc.schema.json",
    );
    let summary = &sim["summary"];
    let number = |value: &Value| {
        value
            .as_f64()
            .unwrap_or_else(|| panic!("a number: {value}"))
    };
    let pad = number(&summary["pad_stability"]["static_margin"]["margin_cal"]);
    let rail = number(&summary["rail_exit_stability"]["static_margin"]["margin_cal"]);
    let least = number(&summary["min_static_margin_cal"]["value"]);
    assert!(
        least + 1.0 < pad && pad + 0.1 < rail,
        "{pad} {rail} {least}"
    );
    let landing = &summary["landing"];
    let distance_m = number(&landing["distance_m"]);
    assert!(
        number(&landing["north_m"]) > 0.99 * distance_m && distance_m > 500.0,
        "{landing}"
    );
    for (key, want) in [
        ("pad_margin_cal", pad),
        ("rail_exit_margin_cal", rail),
        ("min_margin_cal", least),
        ("landing_distance_m", distance_m),
    ] {
        assert_eq!(
            number(&mc["nominal"][key]).to_bits(),
            want.to_bits(),
            "{key}"
        );
        let spread = &mc[key];
        assert_eq!(spread["count"], 3, "{key}");
        for statistic in ["min", "p05", "p50", "p95", "max"] {
            let value = number(&spread[statistic]);
            assert!(
                (value - want).abs() <= 1e-12 * want,
                "{key} {statistic}: {value} against {want}"
            );
        }
    }
}

/// A canopy in a steady wind drifts with the air, so a part lands at `√(v_d² + w²)` over the
/// ground, for its descent rate `v_d` and the wind `w`, and falls through the air at `v_d` alone.
/// Two parts come apart with nothing left to burn, each under its own parachute, in a 6 m/s wind:
/// each landing's line gives that speed, rounded up, not the slower descent rate. The part that
/// keeps the nose has its landing's airspeed in the events.
#[test]
fn a_separated_parts_landing_speed_holds_the_wind() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("payload.ork");
    std::fs::write(&path, payload_ork(2.0, "lowerstageseparation")).unwrap();
    let path = path.to_string_lossy().into_owned();
    let args = ["sim", path.as_str(), "--wind", "6", "--no-spread"];
    let document = json(&args, 0, "sim.schema.json");
    let text = streams(&args).out;
    let up = |value: f64, scale: f64| {
        let scaled = value * scale;
        (scaled - scaled.abs() * 1e-9).ceil() / scale
    };
    let landings = document["summary"]["body_landings"].as_array().unwrap();
    assert_eq!(landings.len(), 2);
    for landing in landings {
        let descent_m_s = landing["descent_rate_m_s"].as_f64().unwrap();
        let by_hand_m_s = descent_m_s.hypot(6.0);
        let ground_m_s = landing["ground_hit_speed_m_s"].as_f64().unwrap();
        assert!(
            (ground_m_s - by_hand_m_s).abs() < 1e-3,
            "{ground_m_s} against {by_hand_m_s}"
        );
        let name = format!("landing, part {}", landing["body"]);
        let line = text
            .lines()
            .find(|line| line.starts_with(&name))
            .unwrap_or_else(|| panic!("{name}: {text}"));
        let said = format!(
            " s, at {:.1} m/s ({:.0} ft/s): rough",
            up(ground_m_s, 10.0),
            up(ground_m_s / FOOT_M, 1.0)
        );
        assert!(line.contains(&said), "{said}: {line}");
    }
    let hit = document["events"].as_array().unwrap().last().unwrap();
    assert_eq!(hit["kind"], "ground_hit");
    let speed = |key: &str| hit[key].as_f64().unwrap();
    let descent_m_s = -speed("vertical_velocity_m_s");
    assert!((speed("airspeed_m_s") - descent_m_s).abs() < 1e-3, "{hit}");
    assert!((speed("speed_m_s") - descent_m_s.hypot(6.0)).abs() < 1e-3);
}

/// Issue #1249: margins counted in the nose base's diameter, where that is narrower than the
/// widest body, read high by the ratio of the two, and `hpr sim` and `hpr mc` both name the
/// caliber. Here a 54.3 mm nose base sits on a 56.3 mm tube, 3.7% high.
#[test]
fn a_caliber_of_the_nose_bases_is_named_in_sim_and_mc() {
    let path = repo_file("validation/designs/synthetic-54mm-three-fin.json");
    let mut design: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    design["reference_diameter"] = json!({"kind": "nose_base"});
    let nose = &mut design["stages"][0]["components"][0];
    nose["part"]["nose_cone"]["base_radius_m"] = json!(0.02715);
    nose["auto"] = json!(["shoulder_radius"]);
    let folder = tempfile::tempdir().unwrap();
    let narrow = folder.path().join("narrow.json");
    std::fs::write(&narrow, design.to_string()).unwrap();
    let narrow = narrow.to_string_lossy().into_owned();
    let named = "; a caliber here is the nose base's diameter, 54.3 mm (2.14 in), not the widest \
                 body's, 56.3 mm (2.22 in)";
    for args in [
        &["sim", narrow.as_str(), "--offline", "--no-spread"][..],
        &["mc", narrow.as_str(), "--offline", "--runs", "2"],
    ] {
        let out = streams(args).out;
        assert!(out.contains(named), "{}: {out}", args[0]);
    }
}

/// #1258: `hpr mc` gives the spread of the opening shock and of the airspeed a device opened at,
/// with the flights that opened none counted past each end as #1200 counts failed ones; the
/// nominal values are `hpr sim`'s, and the export has a column for each.
#[test]
fn mc_spreads_the_opening_shock_and_airspeed() {
    let folder = tempfile::tempdir().unwrap();
    let csv = folder.path().join("runs.csv");
    let csv_arg = csv.to_string_lossy().into_owned();
    let design = repo_file("validation/fixtures/ork/guides/level-1.ork");
    let args = [
        "mc",
        &design,
        "--runs",
        "100",
        "--mass-sd",
        "0.45",
        "--delay-sd",
        "1",
        "--wind",
        "4",
        "--export",
        &csv_arg,
    ];
    let document = json(&args, 0, "mc.schema.json");
    let sim = json(&["sim", &design, "--wind", "4"], 0, "sim.schema.json");
    let summary = &sim["summary"];
    assert_eq!(
        document["nominal"]["opening_shock_m_s2"],
        summary["max_descent_acceleration_m_s2"]["value"]
    );
    assert_eq!(
        document["nominal"]["deployment_airspeed_m_s"],
        summary["max_deployment_airspeed_m_s"]["value"]
    );
    let rows = std::fs::read_to_string(&csv).unwrap();
    let header = rows.lines().next().unwrap();
    for column in [
        "max descent acceleration [m/s^2]",
        "max deployment airspeed [m/s]",
    ] {
        assert!(header.contains(column), "{header}");
    }
    for spread in ["opening_shock_m_s2", "deployment_airspeed_m_s"] {
        let figure = &document[spread];
        assert_eq!(figure["attempted"], 100);
        let count = figure["count"].as_u64().unwrap();
        assert!(0 < count && count < 100, "{spread}: {figure}");
        let p95 = figure["p95"].as_f64().unwrap();
        // Counted past the top, a flight with no opening can only raise the 95%.
        match &figure["p95_counting_missing"] {
            serde_json::Value::String(word) => assert_eq!(word, "unbounded"),
            tail => assert!(tail["value"].as_f64().unwrap() >= p95, "{spread}: {figure}"),
        }
    }
    let text = streams(&args[..args.len() - 2]);
    // Each quantity is a column with its units under its name, and a cell in each of the table's
    // rows: the six of the spread, each with its bracket, and the two counted past each end, a
    // figure with its bracket or `unbounded`.
    let spreads = SpreadsTable::of(&text.out);
    assert_eq!(
        spreads.labels(),
        [
            "nominal",
            "mean",
            "std dev",
            "5%",
            "median",
            "95%",
            "5%, at worst",
            "95%, at worst"
        ],
        "{}",
        text.out
    );
    for (name, units) in [
        ("opening shock", "m/s² (g)"),
        ("opening airspeed", "m/s (ft/s)"),
    ] {
        let column = spreads.column(name, units);
        for (label, row) in &spreads.rows {
            let cell = &row[column];
            if label.ends_with("at worst") && cell.si == "unbounded" {
                assert_eq!(cell.us, None, "{name} {label}\n{}", text.out);
            } else {
                assert!(
                    cell.si.parse::<f64>().is_ok() && cell.us.is_some(),
                    "{name} {label}: {cell:?}\n{}",
                    text.out
                );
            }
        }
        // A load or an opening speed that reads low flatters the harness, so each rounds up, as
        // `hpr sim` rounds the airspeed (#2041): never under the JSON's value, by less than a digit.
        let key = if name == "opening shock" {
            "opening_shock_m_s2"
        } else {
            "deployment_airspeed_m_s"
        };
        for (label, statistic) in [
            ("mean", "mean"),
            ("std dev", "standard_deviation"),
            ("5%", "p05"),
            ("median", "p50"),
            ("95%", "p95"),
        ] {
            let (_, row) = spreads.rows.iter().find(|(l, _)| l == label).unwrap();
            let shown: f64 = row[column].si.parse().unwrap();
            let exact = document[key][statistic].as_f64().unwrap();
            assert!(
                (-1e-6..0.1).contains(&(shown - exact)),
                "{name} {label}: {shown} for {exact}"
            );
        }
    }
}

/// #1258: a deployment's row gives the airspeed the device opened at, which sets its load, as
/// well as the speed over the ground; the JSON gives every event's, and the summary the top one.
#[test]
fn sim_gives_each_deployment_its_airspeed() {
    let design = repo_file("validation/fixtures/ork/guides/level-1.ork");
    let args = ["sim", &design, "--wind", "6"];
    let flight = json(&args, 0, "sim.schema.json");
    let deployments: Vec<&serde_json::Value> = flight["events"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|event| event["kind"] == "deployment")
        .collect();
    assert!(!deployments.is_empty());
    let top = deployments
        .iter()
        .map(|event| event["airspeed_m_s"].as_f64().unwrap())
        .fold(f64::NEG_INFINITY, f64::max);
    assert_eq!(
        flight["summary"]["max_deployment_airspeed_m_s"]["value"].as_f64(),
        Some(top)
    );
    // In a 6 m/s wind the air blows across a rocket that has barely drifted at apogee, so its
    // airspeed and its speed over the ground differ.
    let first = deployments[0];
    let ground = first["speed_m_s"].as_f64().unwrap();
    let air = first["airspeed_m_s"].as_f64().unwrap();
    assert!(
        (air - ground).abs() > 0.5,
        "{ground} over the ground, {air} through the air"
    );
    let text = streams(&args);
    let row = text
        .out
        .lines()
        .find(|line| line.starts_with("deployment"))
        .unwrap();
    // Rounded up, as a deployment's speeds are (#2041), a part in 10⁹ let go as
    // `units::rounded_up` lets it go.
    let up = |value: f64, scale: f64| {
        let scaled = value * scale;
        (scaled - scaled.abs() * 1e-9).ceil() / scale
    };
    assert!(
        row.ends_with(&format!(
            ", airspeed {:.1} m/s ({:.0} ft/s)",
            up(air, 10.0),
            up(air / 0.3048, 1.0)
        )),
        "{row}"
    );
}

/// #1258: the summary's top deployment airspeed is the largest of the flight's openings, not the
/// first: a small drogue opening slowly at the ejection and the main opening later and faster at
/// 150 m, on the stack; and, when the stack comes apart with nothing left to burn, the part that
/// keeps the nose opening its main later and faster in its own flight.
#[test]
fn the_top_deployment_airspeed_is_the_fastest_opening() {
    let folder = tempfile::tempdir().unwrap();
    let level_1 =
        std::fs::read_to_string(repo_file("validation/fixtures/ork/guides/level-1.ork")).unwrap();
    let main = "<deployevent>altitude</deployevent><deployaltitude>150</deployaltitude>";
    let dual = level_1
        .replacen("<deployevent>ejection</deployevent>", main, 1)
        .replacen(
            "<subcomponents>\n              <parachute>",
            &format!(
                "<subcomponents>{}\n              <parachute>",
                apogee_parachute("Drogue", 0.3).replace(
                    "<deployevent>apogee</deployevent>",
                    "<deployevent>ejection</deployevent>"
                )
            ),
            1,
        );
    assert_eq!(dual.matches("<parachute>").count(), 2);
    let payload = payload_ork(7.0, "lowerstageseparation").replacen(
        "<parachute><name>Payload chute</name>",
        &format!(
            "{}<parachute><name>Payload chute</name>",
            apogee_parachute("Payload main", 1.2)
                .replace("<deployevent>apogee</deployevent>", main)
        ),
        1,
    );
    assert_eq!(payload.matches("<parachute>").count(), 3);
    for (name, ork, separated) in [("dual.ork", dual, false), ("payload.ork", payload, true)] {
        let path = folder.path().join(name);
        std::fs::write(&path, ork).unwrap();
        let flight = json(&["sim", &path.to_string_lossy()], 0, "sim.schema.json");
        assert_eq!(
            flight["summary"]["termination"] == "separated",
            separated,
            "{name}"
        );
        let airspeeds: Vec<f64> = flight["events"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|event| event["kind"] == "deployment")
            .map(|event| event["airspeed_m_s"].as_f64().unwrap())
            .collect();
        assert_eq!(airspeeds.len(), 2, "{name}: {airspeeds:?}");
        // The later opening is the faster, so a top that kept the first would read low.
        assert!(airspeeds[1] > 2.0 * airspeeds[0], "{name}: {airspeeds:?}");
        assert_eq!(
            flight["summary"]["max_deployment_airspeed_m_s"]["value"].as_f64(),
            Some(airspeeds[1]),
            "{name}"
        );
    }
}

/// What `hpr mc` refuses before it flies, each by its option: a run of no flights or too many, a
/// negative or non-finite standard deviation, an export that isn't a CSV, in a missing folder or
/// over the design; and a run with nothing scattered says so.
#[test]
fn mc_refuses_bad_options_by_name() {
    let design = repo_file(PROBE);
    let refused = |extra: &[&str], words: &str| {
        let mut args = vec!["mc", design.as_str(), "--motor", "H54"];
        args.extend(extra);
        let document = json_error(&args, 1, "input");
        let message = document["error"]["message"].as_str().unwrap();
        assert!(message.contains(words), "{extra:?}: {message}");
    };
    refused(
        &["--runs", "0"],
        "--runs 0: a run flies 1 to 100000 flights",
    );
    refused(&["--runs", "100001"], "--runs 100001");
    refused(&["--mass-sd=-0.1"], "--mass-sd -0.1: a standard deviation");
    refused(&["--heading-sd", "NaN"], "--heading-sd NaN");
    refused(&["--export", "runs.txt"], "writes a .csv file");
    refused(
        &["--export", "no/such/folder/runs.csv"],
        "there is no folder",
    );
    let folder = tempfile::tempdir().unwrap();
    let copy = folder.path().join("probe.csv");
    std::fs::copy(repo_file(PROBE), &copy).unwrap();
    let copy = copy.to_string_lossy().into_owned();
    let made = folder.path().join("made.csv");
    std::fs::create_dir(&made).unwrap();
    refused(
        &["--export", &made.to_string_lossy()],
        "a folder, so hpr mc --export",
    );
    let document = json_error(&["mc", &copy, "--export", &copy], 1, "input");
    assert!(
        document["error"]["message"]
            .as_str()
            .unwrap()
            .contains("this run reads that file"),
        "{document:#}"
    );
    let document = json(
        &["mc", &design, "--motor", "H54", "--runs", "2"],
        0,
        "mc.schema.json",
    );
    let notes = document["notes"].as_array().unwrap();
    assert!(
        notes
            .iter()
            .any(|note| note.as_str().unwrap().starts_with("no input is scattered")),
        "{notes:?}"
    );
    // With nothing scattered, every flight is the nominal one.
    assert_eq!(
        document["apogee_m"]["min"], document["apogee_m"]["max"],
        "{document:#}"
    );
    assert_eq!(document["apogee_m"]["min"], document["nominal"]["apogee_m"]);
}

/// #242: a rocket off a rail 10° above the horizon records its apogee once. The apogee watch
/// stays armed after the apogee and found the same root again about 5e-13 s later.
#[test]
fn sim_records_one_apogee_off_a_near_horizontal_rail() {
    let design = repo_file(PROBE);
    let document = json(
        &["sim", &design, "--motor", "H54", "--inclination", "10"],
        0,
        "sim.schema.json",
    );
    let apogees = document["events"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|event| event["kind"] == "apogee")
        .count();
    assert_eq!(apogees, 1, "{}", document["events"]);
}

/// Every numeric option reads a number as a person types it (the product system's `data.md`,
/// *Copying and typing numbers*): spaces trimmed, a comma read as a thousands separator, and any
/// other comma refused with a question. Walks the whole command tree, so an option added with
/// clap's own number parser, which refuses ` 1,280 `, fails here.
#[test]
fn every_numeric_option_reads_typed_numbers() {
    use std::any::TypeId;
    fn walk(command: &clap::Command, checked: &mut Vec<String>) {
        for arg in command.get_arguments() {
            let parser = arg.get_value_parser();
            let id = parser.type_id();
            let numeric = [
                TypeId::of::<f64>(),
                TypeId::of::<u64>(),
                TypeId::of::<u32>(),
                TypeId::of::<usize>(),
            ]
            .iter()
            .any(|t| id == *t);
            if !numeric {
                continue;
            }
            let name = format!("{} --{}", command.get_name(), arg.get_id());
            // Clap takes `-1,280` for an option unless the option takes hyphen values, as
            // `allow_negative_numbers` reads only a plain number as one.
            assert!(!arg.is_allow_negative_numbers_set(), "{name}");
            // Each has a value name the note's unit is read from, or one that has none.
            let value_name = arg
                .get_value_names()
                .and_then(|names| names.first())
                .map(|name| name.as_str().to_owned());
            assert!(
                value_name.as_deref().is_some_and(|value_name| [
                    "M", "MM", "DEG", "S", "M_S", "HOUR", "C", "HPA", "N", "FRACTION"
                ]
                .contains(&value_name)),
                "{name}: {value_name:?}"
            );
            let one = clap::Command::new("t").arg(
                clap::Arg::new("x")
                    .long("x")
                    .allow_hyphen_values(arg.is_allow_hyphen_values_set())
                    .value_parser(parser.clone()),
            );
            if arg.is_allow_hyphen_values_set() {
                let matches = one
                    .clone()
                    .try_get_matches_from(["t", "--x", "-1,280"])
                    .unwrap_or_else(|e| panic!("{name}: `-1,280` refused: {e}"));
                assert_eq!(matches.get_one::<f64>("x"), Some(&-1280.0), "{name}");
                let refused = one
                    .clone()
                    .try_get_matches_from(["t", "--x", "-3,9"])
                    .expect_err(&name)
                    .to_string();
                assert!(
                    refused.contains("is -3,9 meant as -3.9?"),
                    "{name}: {refused}"
                );
            }
            let matches = one
                .clone()
                .try_get_matches_from(["t", "--x", " 1,280 "])
                .unwrap_or_else(|e| panic!("{name}: ` 1,280 ` refused: {e}"));
            let read = if id == TypeId::of::<f64>() {
                *matches.get_one::<f64>("x").unwrap()
            } else if id == TypeId::of::<u64>() {
                *matches.get_one::<u64>("x").unwrap() as f64
            } else if id == TypeId::of::<u32>() {
                f64::from(*matches.get_one::<u32>("x").unwrap())
            } else {
                *matches.get_one::<usize>("x").unwrap() as f64
            };
            assert_eq!(read, 1280.0, "{name}");
            let refused = one
                .try_get_matches_from(["t", "--x", "3,9"])
                .expect_err(&name)
                .to_string();
            assert!(
                refused.contains("is 3,9 meant as 3.9?"),
                "{name}: {refused}"
            );
            checked.push(name);
        }
        for sub in command.get_subcommands() {
            walk(sub, checked);
        }
    }
    let mut checked = Vec::new();
    walk(&hpr_cli::command(), &mut checked);
    // sim's 9 launch and recording options, mc's 8 launch options, 2 counts and 11 scatters,
    // the 2 diameters, the weather's 8 site options and 2 hours: 42. A count that drops means
    // the walk stopped seeing options.
    assert!(checked.len() >= 42, "{}: {checked:?}", checked.len());
    for expected in [
        "sim --elevation",
        "mc --runs",
        "list --diameter",
        "gfs --hour",
    ] {
        assert!(
            checked.iter().any(|c| c == expected),
            "{expected}: {checked:?}"
        );
    }
}

/// `hpr sim` reads ` 2.0 ` as 2 and `1,280` as 1280, saying the second as read with its unit
/// before anything else; `3,9` is refused with a question about the comma (#381).
#[test]
fn typed_numbers_reach_the_flight() {
    let probe = repo_file(PROBE);
    let launch = |elevation: &str| {
        json(
            &["sim", &probe, "--motor", "H54", "--elevation", elevation],
            0,
            "sim.schema.json",
        )["launch"]["elevation_m"]
            .clone()
    };
    assert_eq!(launch(" 2.0 "), json!(2.0));
    assert_eq!(launch("1,280"), json!(1280.0));
    assert_eq!(launch("-1,280"), json!(-1280.0));
    // With `--json` the document carries the value, and standard error stays empty.
    let output = hpr(&[
        "sim",
        &probe,
        "--motor",
        "H54",
        "--elevation",
        "1,280",
        "--json",
    ]);
    assert!(output.stderr.is_empty(), "{}", text(&output.stderr));
    // A southern latitude with a decimal comma is asked about too, not taken for an option.
    let output = hpr(&["sim", &probe, "--motor", "H54", "--latitude", "-3,9"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(
        text(&output.stderr).contains("is -3,9 meant as -3.9?"),
        "{output:?}"
    );
    // `--delay` reads its seconds the same way.
    let output = hpr(&["sim", &probe, "--motor", "H54", "--delay", "3,9"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(
        text(&output.stderr).contains("help: a comma is read only between groups of three digits, as in 1,280: is 3,9 meant as 3.9?"),
        "{output:?}"
    );
    let printed = streams(&["sim", &probe, "--motor", "H54", "--delay", " 1,000 "]);
    assert!(
        printed.err.contains("note: --delay 1,000 read as 1000 s"),
        "{}",
        printed.err
    );
    // An option that takes text gets no note.
    let output = hpr(&["sim", &probe, "--motor", "H54", "--config", "1,000"]);
    assert!(!text(&output.stderr).contains("read as"), "{output:?}");
    let printed = streams(&["sim", &probe, "--motor", "H54", "--elevation", "1,280"]);
    assert_eq!(
        printed.err.lines().next(),
        Some("note: --elevation 1,280 read as 1280 m"),
        "{}",
        printed.err
    );
    // No note without a separator.
    let plain = streams(&["sim", &probe, "--motor", "H54", "--elevation", " 1280 "]);
    assert!(!plain.err.contains("read as"), "{}", plain.err);

    let output = hpr(&["sim", &probe, "--motor", "H54", "--elevation", "3,9"]);
    assert_eq!(output.status.code(), Some(2));
    let err = text(&output.stderr);
    assert!(
        err.starts_with("error: invalid value '3,9' for '--elevation <M>'"),
        "{err}"
    );
    assert!(
        err.contains("help: a comma is read only between groups of three digits, as in 1,280: is 3,9 meant as 3.9?"),
        "{err}"
    );
    let output = hpr(&["sim", &probe, "--motor", "H54", "--elevation", "abc"]);
    assert!(
        text(&output.stderr).contains("help: give a number in digits"),
        "{output:?}"
    );
    let output = hpr(&["mc", &probe, "--motor", "H54", "--runs", "1.5"]);
    assert!(
        text(&output.stderr).contains("help: give a whole number in digits"),
        "{output:?}"
    );
    // `--max-price` reads its dollars the same way.
    let refused = said(&json_error(
        &[
            "motors",
            "search",
            "--max-price",
            "1,50",
            "--from",
            "nope.json",
        ],
        1,
        "input",
    ));
    assert!(refused.contains("is 1,50 meant as 1.50?"), "{refused}");
}

/// A launch option the library would refuse in its own terms (a latitude in radians among them)
/// is refused naming the option, the value as given and its unit, with an example (#381); the
/// edges the library flies are flown.
#[test]
fn launch_options_are_refused_by_name_and_unit() {
    let probe = repo_file(PROBE);
    for (flag, value, says) in [
        ("--latitude", "95", "from -90 to 90"),
        ("--latitude", "nan", "from -90 to 90"),
        ("--longitude", "inf", "from -180 to 180"),
        ("--longitude", "180.5", "from -180 to 180"),
        ("--elevation", "nan", "a number, in meters"),
        ("--rail-length", "0", "greater than 0"),
        ("--rail-length", "-1", "greater than 0"),
        ("--inclination", "0", "more than 0 and at most 90"),
        ("--inclination", "90.5", "more than 0 and at most 90"),
        ("--heading", "inf", "clockwise from true north"),
        ("--wind", "inf", "at least 0"),
        ("--wind", "-3", "at least 0"),
        ("--wind-from", "nan", "clockwise from north"),
    ] {
        let mut args = vec!["sim", probe.as_str(), "--motor", "H54", flag, value];
        if flag == "--wind-from" {
            args.extend(["--wind", "3"]);
        }
        let document = json_error(&args, 1, "input");
        let message = document["error"]["message"].as_str().unwrap();
        let as_read = value.parse::<f64>().unwrap();
        assert!(
            message.starts_with(&format!("{flag} {as_read}: ")) && message.contains(says),
            "{flag} {value}: {message}"
        );
        assert!(!message.contains("rad"), "{message}");
        let help = document["error"]["help"].as_array().unwrap();
        assert_eq!(
            help.last()
                .and_then(Value::as_str)
                .map(|h| h.starts_with(&format!("for example `{flag} "))),
            Some(true),
            "{help:?}"
        );
    }
    // A decimal comma read as thousands lands past 180° and is refused, not flown.
    let document = json_error(
        &["sim", &probe, "--motor", "H54", "--longitude", "-106,970"],
        1,
        "input",
    );
    assert!(
        said(&document).starts_with("--longitude -106970: "),
        "{document:#}"
    );
    // `hpr mc` checks the same options.
    let document = json_error(
        &["mc", &probe, "--motor", "H54", "--latitude", "-91"],
        1,
        "input",
    );
    assert!(
        said(&document).starts_with("--latitude -91: "),
        "{document:#}"
    );
    for (flag, value) in [
        ("--latitude", "90"),
        ("--latitude", "-90"),
        ("--longitude", "-180"),
        ("--longitude", "180"),
        ("--inclination", "90"),
    ] {
        json(
            &["sim", &probe, "--motor", "H54", flag, value],
            0,
            "sim.schema.json",
        );
    }
}

/// A file that isn't there says what to do: the closest name in its folder, a missing folder, or
/// to check the name; a folder given for a file is called one (#381). Every command reads its
/// files the same way.
#[test]
fn a_missing_file_says_what_to_do() {
    let folder = tempfile::tempdir().unwrap();
    std::fs::write(folder.path().join("vega.ork"), b"not a design").unwrap();
    let path = |name: &str| folder.path().join(name).to_str().unwrap().to_owned();

    let refused = said(&json_error(&["sim", &path("vgea.ork")], 1, "input"));
    assert_eq!(
        refused,
        format!(
            "{}: there is no such file\nhelp: is it {}? It is the closest name in that folder",
            path("vgea.ork"),
            path("vega.ork")
        )
    );
    // Nothing close: check the name.
    let refused = said(&json_error(&["analyze", &path("none.pf2")], 1, "input"));
    assert!(
        refused.starts_with(&format!(
            "{}: there is no such file\nhelp: check the name",
            path("none.pf2")
        )),
        "{refused}"
    );
    let gone = folder.path().join("gone").join("x.eng");
    let refused = said(&json_error(
        &["motors", "show", gone.to_str().unwrap()],
        1,
        "input",
    ));
    assert!(refused.contains("help: there is no folder"), "{refused}");
    std::fs::create_dir(folder.path().join("box.eng")).unwrap();
    let refused = said(&json_error(
        &["convert", &path("box.eng"), &path("out.rse")],
        1,
        "input",
    ));
    assert!(
        refused.starts_with(&format!(
            "{} is a folder, not a file\nhelp: give the path of a file inside it",
            path("box.eng")
        )),
        "{refused}"
    );
}

/// `hpr motors show` with a name the bundled catalog lacks names the catalog's motors the name
/// begins, the command that fetches it, and, from the cache, the motors ThrustCurve.org answers
/// it with, the most useful last (#381).
#[test]
fn motors_show_suggests_what_answers_the_name() {
    let refused = said(&json_error(&["motors", "show", "H5"], 1, "input"));
    assert_eq!(
        refused,
        "no motor in the bundled catalog is called H5\n\
         help: `hpr motors list` lists the catalog's motors, and a .eng or .rse file can be shown \
         by its path\n\
         help: with a network connection, `hpr motors fetch H5` fetches it from ThrustCurve.org, \
         and `hpr sim --motor` flies it\n\
         help: the catalog has H55W, 168H54-10A, 234H53-12A, H50 and HP-H550ST"
    );

    use hpr::hpr_net::on_demand::{self, FindError, Wanted};
    use hpr::hpr_net::{Cache, Client, Mode};
    let cache = tempfile::tempdir().unwrap();
    let online = Client::new(thrustcurve_replay(), Cache::new(cache.path()), Mode::Online);
    let now_s = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    // The search answers two motors; the cache keeps that answer.
    let answer = on_demand::find(&online, &Wanted::named("G41"), now_s);
    assert!(
        matches!(answer, Err(FindError::Ambiguous { .. })),
        "{answer:?}"
    );
    let document = json_cached(
        &["motors", "show", "G41"],
        1,
        "error.schema.json",
        cache.path(),
    );
    let help = document["error"]["help"].as_array().unwrap();
    let last = help.last().and_then(Value::as_str).unwrap();
    assert_eq!(
        last,
        "ThrustCurve.org answers G41 with 2 motors, as HPR Sim's cache holds it: AeroTech \
         G41-INVENTED, Invented G41-OTHER; `hpr sim --motor` flies one named in full",
        "{help:?}"
    );
    // One motor answers: it is named, with the command that flies it.
    let cache = cache_with(&Wanted::named("Z20-INVENTED"));
    let document = json_cached(
        &["motors", "show", "Z20-INVENTED"],
        1,
        "error.schema.json",
        cache.path(),
    );
    let help = document["error"]["help"].as_array().unwrap();
    assert_eq!(
        help.last().and_then(Value::as_str),
        Some(
            "ThrustCurve.org's Invented Motors Z20-INVENTED is in HPR Sim's cache: `hpr sim \
             --motor Z20-INVENTED` flies it"
        ),
        "{help:?}"
    );
}

/// `--help` and `-h`, of `hpr` and of its commands, follow the product system's `cli.md` (*Help*):
/// what it does, `Usage:`, the options, two or three examples, then the guide's page as the last
/// line; the guide's link nowhere before the examples.
#[test]
fn help_ends_with_examples_then_the_guide() {
    for (args, guide) in [
        (&["--help"][..], "https://hpr.fusionspace.co/cli.html"),
        (&["-h"], "https://hpr.fusionspace.co/cli.html"),
        (
            &["sim", "--help"],
            "https://hpr.fusionspace.co/cli.html#hpr-sim",
        ),
        (
            &["sim", "-h"],
            "https://hpr.fusionspace.co/cli.html#hpr-sim",
        ),
        (
            &["mc", "--help"],
            "https://hpr.fusionspace.co/cli.html#hpr-mc",
        ),
        (
            &["motors", "list", "-h"],
            "https://hpr.fusionspace.co/cli.html#listing-the-catalog",
        ),
        (
            &["weather", "--help"],
            "https://hpr.fusionspace.co/cli.html#hpr-weather",
        ),
    ] {
        let help = text_ok(args);
        let lines: Vec<&str> = help.lines().collect();
        let at = |title: &str| {
            lines
                .iter()
                .position(|line| *line == title)
                .unwrap_or_else(|| panic!("{args:?}: no {title}\n{help}"))
        };
        let usage = lines
            .iter()
            .position(|line| line.starts_with("Usage: hpr"))
            .unwrap_or_else(|| panic!("{args:?}\n{help}"));
        let (options, examples) = (at("Options:"), at("Examples:"));
        assert!(
            !lines[0].is_empty() && 0 < usage && usage < options && options < examples,
            "{args:?}\n{help}"
        );
        let shown = lines[examples + 1..]
            .iter()
            .filter(|line| line.trim_start().starts_with("hpr "))
            .count();
        assert!(
            (2..=3).contains(&shown),
            "{args:?}: {shown} examples\n{help}"
        );
        assert_eq!(
            lines.last(),
            Some(&format!("Guide: {guide}").as_str()),
            "{args:?}"
        );
        assert!(
            !lines[..examples]
                .iter()
                .any(|line| line.contains("https://")),
            "{args:?}: a link before the examples\n{help}"
        );
    }
}

/// With color, a result's first line and its tables' head lines take the Heading role (bold),
/// as the product system's `cli.md` asks (*Color*), the second of a head of two (the names, then
/// the units) as the first; the rows under them don't; piped, nothing is styled.
#[test]
fn results_and_table_headers_take_the_heading_role() {
    let design = repo_file("validation/fixtures/ork/guides/level-1.ork");
    let bold = |line: &str| line.starts_with("\u{1b}[1m") && line.ends_with("\u{1b}[0m");
    // Each table's head: a text its first line holds, and how many lines the head has.
    for (args, headers) in [
        (vec!["motors", "list"], &[("designation", 2)][..]),
        (vec!["sim", design.as_str()], &[("event", 1)]),
        (
            vec![
                "mc",
                design.as_str(),
                "--runs",
                "5",
                "--wind",
                "3",
                "--wind-sd",
                "0.2",
            ],
            &[("apogee  landing distance", 2), ("landing ellipse", 1)],
        ),
    ] {
        let mut colored = args.clone();
        colored.extend(["--color", "always"]);
        let output = hpr(&colored);
        assert_eq!(output.status.code(), Some(0), "{args:?}: {output:?}");
        let text = text(&output.stdout);
        let lines: Vec<&str> = text.lines().collect();
        assert!(bold(lines[0]), "{args:?}: {text:?}");
        for (header, head) in headers {
            let at = lines
                .iter()
                .position(|line| line.contains(header))
                .unwrap_or_else(|| panic!("{args:?}: no {header}: {text}"));
            for line in &lines[at..at + head] {
                assert!(bold(line), "{args:?}: {line:?}");
            }
            assert!(
                !lines[at + head].contains('\u{1b}'),
                "{args:?}: {:?}",
                lines[at + head]
            );
        }
        let piped = hpr(&args);
        assert!(!piped.stdout.contains(&0x1b), "{args:?}");
    }
}

/// A refusal raised while the rocket flies says it of the flight, rounds the library's number,
/// and ends with a `help:` line naming the options that shaped the flight (issue #405), in
/// `hpr sim` and in `hpr mc`'s nominal flight, in text and in JSON.
#[test]
fn a_refusal_in_flight_names_what_led_to_it() {
    let probe = repo_file(PROBE);
    for command in ["sim", "mc"] {
        let args = [
            command,
            probe.as_str(),
            "--motor",
            "H54",
            "--elevation",
            "1e9",
        ];
        let output = hpr(&args);
        assert_eq!(output.status.code(), Some(1), "{output:?}");
        let stderr = text(&output.stderr);
        let lines: Vec<&str> = stderr.lines().collect();
        assert_eq!(lines.len(), 2, "{stderr}");
        let mach = lines[0]
            .strip_prefix("error: the flight stopped: it reached Mach ")
            .and_then(|rest| {
                rest.strip_suffix("; the aerodynamics stop at Mach 5 (the normal force's range)")
            })
            .unwrap_or_else(|| panic!("{stderr}"));
        // Rounded to four significant digits, and past the range.
        assert!(
            mach.len() <= 5 && mach.parse::<f64>().unwrap() >= 5.0,
            "{mach}"
        );
        assert_eq!(
            lines[1],
            "help: the flight came from pods-none.ork with `--motor H54 --elevation 1e9`: \
             check those values, or fly it without them"
        );
        let document = json_error(&args, 1, "input");
        assert_eq!(
            document["error"]["message"],
            lines[0].trim_start_matches("error: ")
        );
        assert_eq!(
            document["error"]["help"][0],
            lines[1].trim_start_matches("help: ")
        );
    }
}

/// A hostile option value comes back in the `help:` line as it was typed, in exponent form, not
/// as hundreds of digits (issue #1630), in `hpr sim` and in `hpr mc`'s nominal flight.
#[test]
fn a_refusal_writes_a_hostile_value_back_short() {
    let probe = repo_file(PROBE);
    for command in ["sim", "mc"] {
        for (option, value) in [("--wind", "1e300"), ("--elevation", "1e300")] {
            let args = [command, probe.as_str(), "--motor", "H54", option, value];
            let output = hpr(&args);
            assert_eq!(output.status.code(), Some(1), "{output:?}");
            let stderr = text(&output.stderr);
            let lines: Vec<&str> = stderr.lines().collect();
            assert_eq!(lines.len(), 2, "{stderr}");
            assert!(
                lines[0].starts_with("error: the simulator refused the flight: "),
                "{stderr}"
            );
            assert_eq!(
                lines[1],
                format!(
                    "help: the flight came from pods-none.ork with `--motor H54 {option} {value}`: \
                     check those values, or fly it without them"
                )
            );
            let document = json_error(&args, 1, "input");
            assert_eq!(
                document["error"]["help"][0],
                lines[1].trim_start_matches("help: ")
            );
        }
    }
}

/// The committed designs `hpr sim` refuses with any motor of one's own (a staged rocket, an
/// airframe not read as written), so [`sim_warns_in_sentences_of_40_words_or_fewer`] reads them
/// only as written, where their motors have no curve offline.
const REFUSED_WITH_ANY_MOTOR: [&str; 2] = ["demo-payload-separation.ork", "demo-quirks.ork"];

/// The motors [`sim_warns_in_sentences_of_40_words_or_fewer`] flies a committed design on, the
/// first that takes it off the rail: its own (`None`), whose curve only `level-1.ork` has
/// offline; a 38 mm I; a 29 mm G, which fits the rest.
const MOTORS_TO_TRY: [Option<&str>; 3] = [None, Some("I377-CT"), Some("131G84-10A")];

/// The least speed off the rail, m/s, at which a flight of
/// [`sim_warns_in_sentences_of_40_words_or_fewer`] counts as flown: a motor too weak to lift the
/// design leaves it on the rail, or crawling off it, and it raises little.
const FLOWN_RAIL_EXIT_M_S: f64 = 15.0;

/// Each sentence of `text` over 40 words: it splits after a period, question mark or
/// exclamation mark that a space follows, so a decimal point stays inside its sentence.
fn sentences_over_40_words(text: &str) -> Vec<String> {
    let mut long = Vec::new();
    let mut sentence = String::new();
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        sentence.push(c);
        let ends = matches!(c, '.' | '?' | '!') && chars.peek().is_none_or(|c| c.is_whitespace());
        if ends || chars.peek().is_none() {
            let words = sentence.split_whitespace().count();
            if words > 40 {
                long.push(format!("{words} words: {}", sentence.trim()));
            }
            sentence.clear();
        }
    }
    long
}

/// The notes, reader warnings and issue warnings of `hpr sim --json`'s `document`, each sentence
/// over 40 words, with where it came from.
fn long_warning_sentences(document: &Value, from: &str) -> Vec<String> {
    let texts = |key: &str, field: Option<&str>| -> Vec<String> {
        assert!(document[key].is_array(), "{from}: no `{key}`");
        document[key]
            .as_array()
            .unwrap()
            .iter()
            .map(|item| field.map_or(item, |field| &item[field]))
            .map(|text| text.as_str().unwrap().to_owned())
            .collect()
    };
    let mut all = texts("notes", None);
    all.extend(texts("warnings", Some("message")));
    all.extend(texts("flags", Some("message")));
    all.extend(texts("issues", Some("message")));
    all.iter()
        .flat_map(|text| sentences_over_40_words(text))
        .map(|long| format!("{from}: {long}"))
        .collect()
}

#[test]
fn sentences_over_40_words_are_the_long_ones() {
    assert_eq!(
        sentences_over_40_words(&"word ".repeat(40)),
        Vec::<String>::new()
    );
    assert_eq!(sentences_over_40_words(&"word ".repeat(41)).len(), 1);
    // A decimal point doesn't end a sentence; a stop and a space do.
    let long = format!("{}Mach 0.85 {}", "word ".repeat(20), "word ".repeat(20));
    assert_eq!(sentences_over_40_words(&long).len(), 1);
    let two = format!("{}stop. {}", "word ".repeat(20), "word ".repeat(30));
    assert_eq!(sentences_over_40_words(&two), Vec::<String>::new());
}

/// `writing.md`'s *Voice* (#476, ADR-295 §5): every sentence of what `hpr sim` warns with, its
/// notes, its readers' warnings, its envelope's flags and its known issues, holds at most 40
/// words. Each committed design under `validation/fixtures/ork/` but [`REFUSED_WITH_ANY_MOTOR`]
/// flies on the first of [`MOTORS_TO_TRY`] that takes it off the rail; `level-1.ork` also flies
/// past Mach 1, where the supersonic issues are raised; and the probe flies a motor fetched from
/// ThrustCurve.org, whose note names the file.
#[test]
fn sim_warns_in_sentences_of_40_words_or_fewer() {
    fn designs(dir: &Path, found: &mut Vec<PathBuf>) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                designs(&path, found);
            } else if path.extension().is_some_and(|extension| extension == "ork") {
                found.push(path);
            }
        }
    }
    let mut found = Vec::new();
    designs(&root().join("validation/fixtures/ork"), &mut found);
    found.sort();
    assert!(found.len() >= 18, "{found:?}");

    // The flight `hpr sim` writes for `args`, if it ran and left the rail climbing at
    // `FLOWN_RAIL_EXIT_M_S` or more.
    let flown = |args: &[&str]| -> Option<Value> {
        let output = hpr(args);
        if !output.status.success() {
            return None;
        }
        let document: Value = serde_json::from_slice(&output.stdout).unwrap();
        let rail = &document["summary"]["rail_exit_speed_m_s"];
        let off = rail["value"]
            .as_f64()
            .is_some_and(|speed| speed >= FLOWN_RAIL_EXIT_M_S)
            && rail["after_apogee"] == json!(false);
        off.then_some(document)
    };

    let mut long = Vec::new();
    let mut flights = 0;
    for design in &found {
        let path = design.to_str().unwrap();
        let name = design.file_name().unwrap().to_str().unwrap();
        let document = MOTORS_TO_TRY.iter().find_map(|motor| {
            let mut args = vec!["sim", path, "--json"];
            args.extend(motor.iter().flat_map(|motor| ["--motor", *motor]));
            flown(&args)
        });
        let Some(document) = document else {
            assert!(REFUSED_WITH_ANY_MOTOR.contains(&name), "{path} didn't fly");
            continue;
        };
        assert!(!REFUSED_WITH_ANY_MOTOR.contains(&name), "{path} flies now");
        flights += 1;
        long.extend(long_warning_sentences(&document, name));
    }
    assert_eq!(flights, found.len() - REFUSED_WITH_ANY_MOTOR.len());

    // Faster than sound, where the supersonic drag issues are raised.
    let level_1 = root().join("validation/fixtures/ork/guides/level-1.ork");
    let fast = flown(&[
        "sim",
        level_1.to_str().unwrap(),
        "--motor",
        "I377-CT",
        "--json",
    ])
    .unwrap();
    assert!(fast["summary"]["max_mach"]["value"].as_f64().unwrap() > 1.0);
    assert!(!fast["issues"].as_array().unwrap().is_empty());
    long.extend(long_warning_sentences(&fast, "level-1.ork on an I377-CT"));

    // A motor with no curve in the file or the catalog flies one fetched from ThrustCurve.org.
    let folder = tempfile::tempdir().unwrap();
    let path = probe_with(
        folder.path(),
        "z20.ork",
        PROBE_MOTOR,
        "<manufacturer>Invented</manufacturer><designation>Z20-INVENTED</designation>\
         <digest>0123456789abcdef0123456789abcdef</digest><diameter>0.029</diameter>\
         <length>0.124</length>",
    );
    let cache = cache_with(&hpr::hpr_net::on_demand::Wanted::by(
        "Invented",
        "Z20-INVENTED",
    ));
    let document = json_cached(&["sim", &path], 0, "sim.schema.json", cache.path());
    let notes = document["notes"].as_array().unwrap();
    assert!(
        notes.iter().any(|note| note
            .as_str()
            .unwrap()
            .contains("ThrustCurve.org's Invented Motors Z20-INVENTED")),
        "{notes:?}"
    );
    long.extend(long_warning_sentences(&document, "z20.ork"));

    assert!(long.is_empty(), "{}", long.join("\n"));
}

#[test]
fn analyze_refuses_a_ghost_over_a_file_it_reads() {
    let folder = tempfile::tempdir().unwrap();
    let log = folder.path().join("flight.json");
    let log_text = "Time (s),Barometric altitude AGL (m)\n0,0\n1,10\n";
    std::fs::write(&log, log_text).unwrap();
    let log = log.to_string_lossy().into_owned();
    let output = hpr(&["analyze", &log, "--ghost", &log]);
    assert_eq!(output.status.code(), Some(1));
    assert!(text(&output.stderr).contains("write over it"), "{output:?}");
    assert_eq!(std::fs::read_to_string(&log).unwrap(), log_text);

    let mapping = folder.path().join("map.json");
    std::fs::write(&mapping, "{}").unwrap();
    let mapping = mapping.to_string_lossy().into_owned();
    let output = hpr(&[
        "analyze",
        "no.csv",
        "--mapping",
        &mapping,
        "--ghost",
        &mapping,
    ]);
    assert!(text(&output.stderr).contains("write over it"), "{output:?}");
    assert_eq!(std::fs::read_to_string(&mapping).unwrap(), "{}");
}

/// A log of the simulation's own flight, by way of `hpr sim --export` and a column mapping.
fn compare_log(folder: &Path, design: &str) -> (String, String) {
    compare_log_in(folder, design, &[], 1.0)
}

/// [`compare_log`]'s log of a flight given `options` too, each height written `gain` times itself.
fn compare_log_in(folder: &Path, design: &str, options: &[&str], gain: f64) -> (String, String) {
    let export = folder.join("flown.csv").to_string_lossy().into_owned();
    let mut args = vec!["sim", design, "--export", export.as_str()];
    args.extend(["--interval", "0.05"]);
    args.extend(options);
    let output = hpr(&args);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let text = std::fs::read_to_string(&export).unwrap();
    let mut lines = text.lines();
    let header: Vec<&str> = lines.next().unwrap().split(',').collect();
    let at = |name: &str| header.iter().position(|column| *column == name).unwrap();
    let (time, height) = (at("time [s]"), at("height above ground [m]"));
    let rows: Vec<(f64, f64)> = lines
        .map(|line| {
            let cells: Vec<&str> = line.split(',').collect();
            let height_m: f64 = cells[height].parse().unwrap();
            (cells[time].parse().unwrap(), gain * height_m)
        })
        .collect();
    // On the pad for 10 s first and on the ground for 10 s after, as a logger is.
    let (pad_s, first, last) = (10.0, rows[0].1, rows[rows.len() - 1]);
    let mut log = String::from("Time,Altitude\n");
    for step in 0..200 {
        log.push_str(&format!("{},{first}\n", f64::from(step) * 0.05));
    }
    for (t, h) in &rows {
        log.push_str(&format!("{},{h}\n", t + pad_s));
    }
    for step in 1..=200 {
        let t = last.0 + pad_s + f64::from(step) * 0.05;
        log.push_str(&format!("{t},{}\n", last.1));
    }
    let log_path = folder.join("log.csv").to_string_lossy().into_owned();
    std::fs::write(&log_path, log).unwrap();
    let mapping = json!({
        "header_line": 1,
        "separator": ",",
        "decimal_comma": false,
        "clock": 0,
        "columns": [
            {"name": "Time", "quantity": null, "unit": "s"},
            {"name": "Altitude", "quantity": "altitude_above_ground", "unit": "m"},
        ],
    });
    let mapping_path = folder.join("mapping.json").to_string_lossy().into_owned();
    std::fs::write(&mapping_path, mapping.to_string()).unwrap();
    (log_path, mapping_path)
}

/// `hpr compare` and `hpr fit` show the log's apogee, so each gives the note of an altimeter
/// whose own temperature moved past the research note's lines (#871), once, as `hpr analyze`
/// words it, and none on the same log without the temperature.
#[test]
fn compare_and_fit_note_an_altimeter_whose_temperature_moved() {
    let folder = tempfile::tempdir().unwrap();
    let design = repo_file("validation/designs/synthetic-54mm-three-fin.json");
    let (log, mapping) = compare_log(folder.path(), &design);
    // The same log with a temperature that is 4 K over its pad value 8 s after liftoff at 10 s.
    let rows = std::fs::read_to_string(&log).unwrap();
    let mut warmed = String::from("Time,Altitude,Temp\n");
    for row in rows.lines().skip(1) {
        let t: f64 = row.split(',').next().unwrap().parse().unwrap();
        let kelvin = 300.0 + (0.5 * (t - 10.0).max(0.0)).min(4.0);
        warmed.push_str(&format!("{row},{kelvin}\n"));
    }
    let warm_log = folder
        .path()
        .join("warm.csv")
        .to_string_lossy()
        .into_owned();
    std::fs::write(&warm_log, warmed).unwrap();
    let mut described: Value =
        serde_json::from_str(&std::fs::read_to_string(&mapping).unwrap()).unwrap();
    described["columns"]
        .as_array_mut()
        .unwrap()
        .push(json!({"name": "Temp", "quantity": "temperature", "unit": "K"}));
    let warm_mapping = folder
        .path()
        .join("warm.mapping.json")
        .to_string_lossy()
        .into_owned();
    std::fs::write(&warm_mapping, described.to_string()).unwrap();

    let analyzed = json(
        &[
            "analyze",
            warm_log.as_str(),
            "--mapping",
            warm_mapping.as_str(),
        ],
        0,
        "analyze.schema.json",
    );
    let note = analyzed["sensor_temperature"]["note"].as_str().unwrap();
    assert!(note.contains("moved +4.00 K from its pad value"), "{note}");
    for (command, schema) in [
        ("compare", "compare.schema.json"),
        ("fit", "fit.schema.json"),
    ] {
        let with = [
            command,
            warm_log.as_str(),
            design.as_str(),
            "--mapping",
            warm_mapping.as_str(),
        ];
        let document = json(&with, 0, schema);
        let notes = document["notes"].as_array().unwrap();
        assert_eq!(notes.iter().filter(|said| *said == note).count(), 1);
        let printed = streams(&with).err;
        let line = format!("note: {note}\n");
        assert_eq!(printed.matches(&line).count(), 1, "{command}: {printed}");

        let without = [
            command,
            log.as_str(),
            design.as_str(),
            "--mapping",
            mapping.as_str(),
        ];
        let plain = json(&without, 0, schema);
        let said = |notes: &Value| {
            notes.as_array().unwrap().iter().any(|note| {
                note.as_str()
                    .unwrap()
                    .contains("altimeter's own temperature")
            })
        };
        assert!(!said(&plain["notes"]), "{command}: {plain}");
        assert!(
            !streams(&without)
                .err
                .contains("altimeter's own temperature")
        );
        // The temperature changes no reading and no warning.
        assert_eq!(document["reading_issues"], plain["reading_issues"]);
    }
}

/// A log of the simulation's own flight compares as almost nothing, each reading keeps its
/// provenance, and the document is what its schema says.
#[test]
fn compare_sets_a_log_against_its_own_simulation() {
    let folder = tempfile::tempdir().unwrap();
    let design = root()
        .join("validation/designs/synthetic-54mm-three-fin.json")
        .to_string_lossy()
        .into_owned();
    let (log, mapping) = compare_log(folder.path(), &design);
    let args = [
        "compare",
        log.as_str(),
        design.as_str(),
        "--mapping",
        mapping.as_str(),
    ];
    let output = hpr(&[&args[..], &["--json"]].concat());
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let document: Value = serde_json::from_slice(&output.stdout).unwrap();
    validate("compare.schema.json", &document);
    assert_eq!(document["kind"], "compared");
    assert_eq!(document["height_read_as"], "barometer");
    let phases = document["height_m"]["phases"].as_array().unwrap();
    assert!(phases.len() >= 2, "{phases:?}");
    for phase in phases {
        // The export's own height against the barometer's reading of it, the standard atmosphere's
        // geopotential height: measured at 0.3 m, on a flight of 1,500 m.
        assert!(phase["rms"].as_f64().unwrap() < 1.0, "{phase}");
    }
    let row = |what: &str| {
        document["rows"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["what"] == what)
            .unwrap_or_else(|| panic!("no {what}"))
    };
    let apogee = row("apogee_height");
    assert!(
        apogee["logged_minus_simulated"].as_f64().unwrap().abs() < 1.0,
        "{apogee}"
    );
    assert_eq!(apogee["logged"]["provenance"], "measured");
    assert_eq!(apogee["simulated"]["provenance"], Value::Null);
    let text = hpr(&args);
    assert_eq!(text.status.code(), Some(0), "{text:?}");
    let text = String::from_utf8_lossy(&text.stdout).into_owned();
    assert!(text.contains("logged less simulated"), "{text}");
    assert!(text.contains("How far to trust it."), "{text}");
    // The JSON keeps the caveats the text's notes give.
    let notes = document["notes"].to_string();
    assert!(notes.contains("your mapping or layout"), "{notes}");
    assert!(notes.contains("--height-reads"), "{notes}");
    // A height stated as climbed is compared as one, and the note about taking it goes.
    let stated = hpr(&[&args[..], &["--height-reads", "height-climbed", "--json"]].concat());
    assert_eq!(stated.status.code(), Some(0), "{stated:?}");
    let stated: Value = serde_json::from_slice(&stated.stdout).unwrap();
    assert_eq!(stated["height_read_as"], "height_climbed");
    assert!(!stated["notes"].to_string().contains("--height-reads"));
}

/// A residual is logged less simulated: a log that read a tenth high reads positive.
#[test]
fn compare_residuals_are_logged_less_simulated() {
    let folder = tempfile::tempdir().unwrap();
    let design = root()
        .join("validation/designs/synthetic-54mm-three-fin.json")
        .to_string_lossy()
        .into_owned();
    let (log, mapping) = compare_log(folder.path(), &design);
    let text = std::fs::read_to_string(&log).unwrap();
    let mut high = String::from("Time,Altitude\n");
    for line in text.lines().skip(1) {
        let (time, height) = line.split_once(',').unwrap();
        let height: f64 = height.parse().unwrap();
        high.push_str(&format!("{time},{}\n", 1.1 * height));
    }
    std::fs::write(&log, high).unwrap();
    let output = hpr(&[
        "compare",
        log.as_str(),
        design.as_str(),
        "--mapping",
        mapping.as_str(),
        "--json",
    ]);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let document: Value = serde_json::from_slice(&output.stdout).unwrap();
    let apogee = document["rows"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["what"] == "apogee_height")
        .unwrap();
    let difference = apogee["logged_minus_simulated"].as_f64().unwrap();
    assert!((100.0..200.0).contains(&difference), "{apogee}");
}

/// A log with no flight in it is refused, saying why.
#[test]
fn compare_refuses_a_log_it_cant_line_up() {
    let folder = tempfile::tempdir().unwrap();
    let design = root()
        .join("validation/designs/synthetic-54mm-three-fin.json")
        .to_string_lossy()
        .into_owned();
    let (log, mapping) = compare_log(folder.path(), &design);
    let mut flat = String::from("Time,Altitude\n");
    for step in 0..400 {
        flat.push_str(&format!("{},0\n", f64::from(step) * 0.05));
    }
    std::fs::write(&log, flat).unwrap();
    let output = hpr(&[
        "compare",
        log.as_str(),
        design.as_str(),
        "--mapping",
        mapping.as_str(),
    ]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let error = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(error.contains("liftoff can't be read"), "{error}");
}

/// NDRT 2020's Featherweight Raven log, from RocketPy's data: the file `HPR_NDRT_2020_LOG`
/// names, which must then be a file, under the name RocketPy gives it (the commands' output
/// shows the name); else RocketPy's checkout under `refs/`. `None`, and a line saying so, where
/// neither holds it.
///
/// CI's Linux jobs fetch the log with `scripts/fetch-rocketpy-logs.py` and name it in the
/// variable. So on one of GitHub's Linux runners a run without the variable fails: the workflow
/// has lost its fetch, and the tests would pass over the flight unseen ([issue #1648]).
///
/// [issue #1648]: https://github.com/nrdptel/fusionspace-eridanus/issues/1648
#[allow(
    clippy::print_stderr,
    reason = "a test that passes over the flight says so in its output"
)]
fn ndrt_2020_log() -> Option<String> {
    if let Some(named) = std::env::var_os("HPR_NDRT_2020_LOG") {
        let named = PathBuf::from(named);
        assert!(
            named.is_file(),
            "HPR_NDRT_2020_LOG names {}, which isn't a file",
            named.display()
        );
        return Some(named.to_string_lossy().into_owned());
    }
    let on_a_linux_runner = std::env::var_os("GITHUB_ACTIONS").is_some()
        && std::env::var("RUNNER_OS").is_ok_and(|os| os == "Linux");
    assert!(
        !on_a_linux_runner,
        "HPR_NDRT_2020_LOG isn't set on a Linux runner: CI's Linux jobs fetch NDRT 2020's log \
         with scripts/fetch-rocketpy-logs.py and name it there"
    );
    let log = root().join("refs/rocketpy/data/rockets/NDRT_2020/ndrt_2020_flight_data.csv");
    if !log.exists() {
        eprintln!("skipped: {} isn't fetched", log.display());
        return None;
    }
    Some(log.to_string_lossy().into_owned())
}

/// RocketPy's `data/rockets` folder of real flight logs: the folder `HPR_ROCKETPY_ROCKETS` names,
/// which must then be a folder; else RocketPy's checkout under `refs/`. `None`, and a line saying
/// so, where neither holds it.
///
/// CI's Linux test jobs fetch the logs these tests read with `scripts/fetch-rocketpy-logs.py`, at
/// the pinned commit with each file's SHA-256 checked, and name the folder in the variable. So on one
/// of GitHub's Linux runners a run without the variable fails: the workflow has lost its fetch,
/// and the tests would pass over the logs unseen ([issue #1657]).
///
/// [issue #1657]: https://github.com/nrdptel/fusionspace-eridanus/issues/1657
#[allow(
    clippy::print_stderr,
    reason = "a test that passes over the logs says so in its output"
)]
fn rocketpy_rockets() -> Option<PathBuf> {
    if let Some(named) = std::env::var_os("HPR_ROCKETPY_ROCKETS") {
        let named = PathBuf::from(named);
        assert!(
            named.is_dir(),
            "HPR_ROCKETPY_ROCKETS names {}, which isn't a folder",
            named.display()
        );
        return Some(named);
    }
    let on_a_linux_runner = std::env::var_os("GITHUB_ACTIONS").is_some()
        && std::env::var("RUNNER_OS").is_ok_and(|os| os == "Linux");
    assert!(
        !on_a_linux_runner,
        "HPR_ROCKETPY_ROCKETS isn't set on a Linux runner: CI's Linux jobs fetch RocketPy's logs \
         with scripts/fetch-rocketpy-logs.py and name the folder there"
    );
    let rockets = root().join("refs/rocketpy/data/rockets");
    if !rockets.is_dir() {
        eprintln!("skipped: {} isn't fetched", rockets.display());
        return None;
    }
    Some(rockets)
}

/// A real flight, by the command a person would type: NDRT 2020's log ([`ndrt_2020_log`]).
#[test]
fn compare_reports_residuals_for_a_real_flight() {
    let Some(log) = ndrt_2020_log() else {
        return;
    };
    let design = root()
        .join("validation/designs/rocketpy-ndrt-2020-nose-to-tail.json")
        .to_string_lossy()
        .into_owned();
    let output = hpr(&[
        "compare",
        log.as_str(),
        design.as_str(),
        "--config",
        "example",
        "--latitude",
        "41.7",
        "--longitude",
        "-86.2",
        "--elevation",
        "230",
        "--rail-length",
        "3.6",
        "--json",
    ]);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let document: Value = serde_json::from_slice(&output.stdout).unwrap();
    validate("compare.schema.json", &document);
    let phases = document["height_m"]["phases"].as_array().unwrap();
    assert_eq!(phases[0]["phase"], "ascent");
    assert!(phases[0]["samples"].as_u64().unwrap() > 300, "{phases:?}");
    assert!(
        document["speed_m_s"]["status"] == "read",
        "{}",
        document["speed_m_s"]
    );
}

/// A cache holding Open-Meteo's recorded answers for these `(latitude, longitude, time)`
/// requests to its historical-forecast API, as fetching them online leaves it.
fn open_meteo_cache(requests: &[(f64, f64, i64)]) -> tempfile::TempDir {
    use hpr::hpr_net::open_meteo::{self, OpenMeteoApi, OpenMeteoRequest};
    use hpr::hpr_net::{Cache, Client, Mode, Replay};
    let dir = tempfile::tempdir().unwrap();
    let replay = Replay::open(root().join("crates/hpr-net/tests/fixtures/replay")).unwrap();
    let client = Client::new(&replay, Cache::new(dir.path()), Mode::Online);
    let now_s = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    for &(latitude, longitude, time_s) in requests {
        let request = OpenMeteoRequest::new(
            latitude,
            longitude,
            time_s,
            OpenMeteoApi::HistoricalForecast,
        );
        open_meteo::fetch(&client, &request, now_s).unwrap();
    }
    dir
}

/// A path's stroke: its color, whether it is dashed, and its width.
type Stroke = (String, bool, String);

/// What a comparison's figure draws: in each panel, the paths by stroke, dash and width; and its
/// texts. Every text's box, at 7.2 px a character (two for one from U+1100), lies on the figure
/// at least 8 px from its sides: nothing is cut off.
fn compare_figure(path: &str) -> (Vec<Vec<Stroke>>, String) {
    let svg = std::fs::read_to_string(path).unwrap();
    let document = roxmltree::Document::parse(&svg).unwrap();
    let width: f64 = document
        .root_element()
        .attribute("width")
        .unwrap()
        .parse()
        .unwrap();
    let mut texts = String::new();
    for node in document
        .descendants()
        .filter(|node| node.has_tag_name("text"))
    {
        let content: String = node
            .descendants()
            .filter(roxmltree::Node::is_text)
            .filter_map(|n| n.text())
            .collect();
        let x: f64 = node.attribute("x").unwrap().parse().unwrap();
        let size: f64 = node
            .attribute("font-size")
            .map_or(12.0, |size| size.parse().unwrap());
        let advance: f64 = content
            .chars()
            .map(|c| if c >= '\u{1100}' { 2.0 } else { 1.0 })
            .sum::<f64>()
            * 0.6
            * size;
        let (x0, x1) = match node.attribute("text-anchor") {
            Some("end") => (x - advance, x),
            Some("middle") => (x - advance / 2.0, x + advance / 2.0),
            _ => (x, x + advance),
        };
        assert!(x0 >= 8.0 && x1 <= width - 8.0, "{content:?}: {x0} to {x1}");
        texts.push_str(&content);
        texts.push('\n');
    }
    let panels = ["altitude", "speed"]
        .iter()
        .map(|id| {
            let group = document
                .descendants()
                .find(|node| node.attribute("id") == Some(id))
                .unwrap();
            group
                .children()
                .filter(|node| node.has_tag_name("path"))
                .map(|path| {
                    (
                        path.attribute("stroke").unwrap().to_owned(),
                        path.attribute("stroke-dasharray").is_some(),
                        path.attribute("stroke-width").unwrap().to_owned(),
                    )
                })
                .collect()
        })
        .collect();
    (panels, texts)
}

/// The log, ink and solid, 2 px; the simulation as designed, dashed in the predicted color, 1 px;
/// on the launch day, the same at 2 px.
fn logged_line() -> Stroke {
    ("#0B0F1C".to_owned(), false, "2".to_owned())
}
fn designed_line() -> Stroke {
    ("#A22488".to_owned(), true, "1".to_owned())
}
fn launch_day_line() -> Stroke {
    ("#A22488".to_owned(), true, "2".to_owned())
}

/// The highest altitude a line of a comparison's data reaches, m.
fn line_peak(data: &str, line: &str) -> f64 {
    data.lines()
        .skip(1)
        .filter_map(|row| {
            let cells: Vec<&str> = row.split(',').collect();
            (cells[0] == line).then(|| cells[2].parse::<f64>().ok())?
        })
        .fold(f64::NEG_INFINITY, f64::max)
}

/// M7.3e: `hpr compare --plot` draws the log beside its simulation as designed and under the
/// launch day's conditions, here values entered, so it works offline; the readings keep their
/// provenance on the figure, and the document says where the conditions came from.
#[test]
fn compare_draws_a_log_beside_its_simulation_as_designed_and_on_the_launch_day() {
    let folder = tempfile::tempdir().unwrap();
    let design = root()
        .join("validation/designs/synthetic-54mm-three-fin.json")
        .to_string_lossy()
        .into_owned();
    let (log, mapping) = compare_log(folder.path(), &design);
    let plot = folder
        .path()
        .join("flight.svg")
        .to_string_lossy()
        .into_owned();
    let entered = [
        "--wind",
        "6",
        "--wind-from",
        "270",
        "--temperature",
        "35",
        "--pressure",
        "1000",
    ];
    let args = [
        "compare",
        log.as_str(),
        design.as_str(),
        "--mapping",
        mapping.as_str(),
        "--plot",
        plot.as_str(),
    ];
    let output = hpr(&[&args[..], &entered, &["--json"]].concat());
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let document: Value = serde_json::from_slice(&output.stdout).unwrap();
    validate("compare.schema.json", &document);
    assert_eq!(document["flown_in"]["conditions"], "launch_day");
    let detail = document["flown_in"]["detail"].as_str().unwrap();
    for said in [
        "a wind entered of 6.0 m/s from 270°",
        "air of 35.0 °C (entered) and 1000.0 hPa (entered) at the pad",
    ] {
        assert!(detail.contains(said), "{detail}");
    }
    assert_eq!(document["site"]["from"], "default");
    let files = &document["plot"];
    assert_eq!(files["path"], plot.as_str());
    let data = std::fs::read_to_string(files["data"].as_str().unwrap()).unwrap();
    assert!(data.starts_with("line,time after liftoff [s],altitude [m],vertical speed [m/s]\r\n"));
    assert_eq!(
        data.lines().count(),
        1 + files["rows"].as_u64().unwrap() as usize
    );
    for line in ["\nlogged,", "\nas designed,", "\nlaunch day,"] {
        assert!(data.contains(line), "{line}");
    }
    // The launch day's flight flies the day's air and wind. Hot air at the pad makes a barometer
    // read low, as the pressure falls more slowly with height than the standard's, and a
    // crosswind turns the rocket into it; the thinner air lifts it, but here the apogee as the
    // log's barometer reads it comes out 1.8% lower than as designed (1,520 m against 1,548 m).
    let (designed, day) = (
        line_peak(&data, "as designed"),
        line_peak(&data, "launch day"),
    );
    assert!(designed - day > 0.01 * designed, "{designed} {day}");
    // The residuals are against the launch day's flight.
    let apogee = &document["rows"][0];
    assert_eq!(apogee["what"], "apogee_height");
    let simulated = apogee["simulated"]["value"].as_f64().unwrap();
    assert!((simulated - day).abs() < 1.0, "{simulated} {day}");
    let meta: Value =
        serde_json::from_str(&std::fs::read_to_string(files["meta"].as_str().unwrap()).unwrap())
            .unwrap();
    assert_eq!(meta["kind"], "compared");
    let (panels, texts) = compare_figure(&plot);
    for panel in &panels {
        assert_eq!(
            panel,
            &vec![designed_line(), launch_day_line(), logged_line()],
            "{panels:?}"
        );
    }
    // Each reading's provenance, and the conditions each simulation flew in.
    for said in [
        "measured, from the",
        "derived, from the",
        "AS DESIGNED",
        "LAUNCH DAY",
        "As designed: the 1976 standard atmosphere and no wind, at the site.",
        "Launch day: a wind entered of 6.0 m/s from 270°",
        "HOW FAR TO TRUST IT",
    ] {
        assert!(texts.contains(said), "{said}\n{texts}");
    }
    // The text says what it wrote, and where its residuals' simulation flew.
    let text = hpr(&[&args[..], &entered].concat());
    assert_eq!(text.status.code(), Some(0), "{text:?}");
    let text = String::from_utf8_lossy(&text.stdout).into_owned();
    assert!(
        text.contains("  on the launch day: a wind entered"),
        "{text}"
    );
    assert!(text.contains(&format!("wrote {plot} (the log beside its simulation")));

    // With no launch day given, only the flight as designed is drawn, and the figure says why.
    let output = hpr(&[&args[..], &["--json"]].concat());
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let document: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(document["flown_in"]["conditions"], "as_designed");
    let (panels, texts) = compare_figure(&plot);
    for panel in &panels {
        assert_eq!(panel, &vec![designed_line(), logged_line()], "{panels:?}");
    }
    assert!(texts.contains("Launch day: no conditions given"), "{texts}");
    assert!(!texts.contains("LAUNCH DAY"));
}

/// M7.3e: `--launch-time` flies the weather source's air and wind at the site and time, from the
/// cache offline, credited, and the residuals are against that flight; the same answer written as
/// a profile flies the same through `--weather`; with nothing cached offline it is refused.
#[test]
fn compare_flies_the_weather_sources_launch_day() {
    let folder = tempfile::tempdir().unwrap();
    let design = root()
        .join("validation/designs/synthetic-54mm-three-fin.json")
        .to_string_lossy()
        .into_owned();
    let (log, mapping) = compare_log(folder.path(), &design);
    let plot = folder
        .path()
        .join("flight.svg")
        .to_string_lossy()
        .into_owned();
    let args = [
        "compare",
        log.as_str(),
        design.as_str(),
        "--mapping",
        mapping.as_str(),
        "--latitude",
        "32.99",
        "--longitude",
        "-106.97",
        "--elevation",
        "1400",
        "--launch-time",
        "2025-06-21T15:30Z",
        "--plot",
        plot.as_str(),
        "--json",
    ];
    let cache = open_meteo_cache(&[(32.99, -106.97, 1_750_519_800)]);
    let output = hpr_cached(&args, cache.path());
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let document: Value = serde_json::from_slice(&output.stdout).unwrap();
    validate("compare.schema.json", &document);
    assert_eq!(document["flown_in"]["conditions"], "launch_day");
    assert_eq!(document["site"]["from"], "given");
    let detail = document["flown_in"]["detail"].as_str().unwrap();
    for said in [
        "Open-Meteo's archive of past forecasts for 2025-06-21T15:30:00Z (the time given)",
        "near the site given; from the cache, fetched ",
        "Weather data by Open-Meteo.com (CC BY 4.0)",
    ] {
        assert!(detail.contains(said), "{detail}");
    }
    let (panels, texts) = compare_figure(&plot);
    assert_eq!(
        panels[0],
        vec![designed_line(), launch_day_line(), logged_line()]
    );
    assert!(texts.contains("Open-Meteo.com (CC BY 4.0)"), "{texts}");
    let data = std::fs::read_to_string(document["plot"]["data"].as_str().unwrap()).unwrap();
    let (designed, day) = (
        line_peak(&data, "as designed"),
        line_peak(&data, "launch day"),
    );
    // The day's air and wind are flown: the recorded answer's air at the ground is 28.0 to
    // 31.2 °C, where the standard's at 1,400 m is 5.9 °C, so the barometer's apogee reads lower
    // (1,644 m against 1,673 m), and the residuals are against that flight.
    assert!(designed - day > 0.01 * designed, "{designed} {day}");
    let simulated = document["rows"][0]["simulated"]["value"].as_f64().unwrap();
    assert!((simulated - day).abs() < 1.0, "{simulated} {day}");
    // The same answer written as a profile by `hpr weather` and flown by --weather is the same
    // launch day.
    let profile = folder.path().join("profile.json");
    let profile = profile.to_str().unwrap();
    let recording = repo_file("crates/hpr-net/tests/fixtures/replay/open-meteo-historical.json");
    let written = hpr(&[
        "weather",
        "open-meteo",
        "--time",
        "2025-06-21T15:30Z",
        "--from",
        &recording,
        "--output",
        profile,
    ]);
    assert_eq!(written.status.code(), Some(0), "{written:?}");
    let mut by_profile: Vec<&str> = args[..args.len() - 5].to_vec();
    by_profile.extend(["--weather", profile, "--plot", plot.as_str(), "--json"]);
    let output = hpr(&by_profile);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let flown: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(flown["flown_in"]["conditions"], "launch_day");
    let data = std::fs::read_to_string(flown["plot"]["data"].as_str().unwrap()).unwrap();
    assert!(
        flown["flown_in"]["detail"]
            .as_str()
            .unwrap()
            .contains("the weather profile profile.json"),
        "{flown:#}"
    );
    assert_eq!(line_peak(&data, "launch day"), day);
    // Offline with nothing cached: refused, naming the source.
    let empty = tempfile::tempdir().unwrap();
    let refused = hpr_cached(&args[..args.len() - 1], empty.path());
    assert_eq!(refused.status.code(), Some(1), "{refused:?}");
    assert!(text(&refused.stderr).contains("Open-Meteo"), "{refused:?}");
}

/// M7.3e's refusals: a launch time the log can't give, a site no one gives, air past the records (a
/// pressure reduced to sea level among it), and a figure's file that isn't one or that the run
/// reads.
#[test]
fn compare_refuses_launch_days_and_figures_it_cant_use() {
    let folder = tempfile::tempdir().unwrap();
    let design = root()
        .join("validation/designs/synthetic-54mm-three-fin.json")
        .to_string_lossy()
        .into_owned();
    let (log, mapping) = compare_log(folder.path(), &design);
    let base = [
        "compare",
        log.as_str(),
        design.as_str(),
        "--mapping",
        mapping.as_str(),
    ];
    let refused = |rest: &[&str], said: &str| {
        let output = hpr(&[&base[..], rest].concat());
        assert_eq!(output.status.code(), Some(1), "{rest:?}: {output:?}");
        let error = text(&output.stderr);
        assert!(error.contains(said), "{rest:?}: {error}");
    };
    refused(
        &["--latitude", "32.99", "--launch-time", "log"],
        "the log gives no time of its own at liftoff",
    );
    refused(
        &["--launch-time", "2025-06-21T15:30Z"],
        "no GNSS fix to place the site by",
    );
    refused(
        &["--elevation", "1400", "--pressure", "1013"],
        "lies within 15% of the standard atmosphere's 856.",
    );
    refused(
        &["--temperature", "95"],
        "air at a pad lies between -90 and 60 °C",
    );
    let png = folder
        .path()
        .join("flight.png")
        .to_string_lossy()
        .into_owned();
    refused(&["--plot", png.as_str()], "--plot writes an .svg file");
    refused(&["--plot", ""], "an empty name: --plot writes an .svg file");
    let over = folder.path().join("log.svg").to_string_lossy().into_owned();
    std::fs::copy(&log, &over).unwrap();
    let output = hpr(&[
        "compare",
        over.as_str(),
        design.as_str(),
        "--mapping",
        mapping.as_str(),
        "--plot",
        over.as_str(),
    ]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(
        text(&output.stderr).contains("this run reads that file"),
        "{output:?}"
    );
    // One source of the launch day's air at a time.
    let output = hpr(&[
        &base[..],
        &["--launch-time", "2025-06-21T15:30Z", "--wind", "3"],
    ]
    .concat());
    assert_eq!(output.status.code(), Some(2), "{output:?}");
}

/// M7.3e on a public flight, by the command a person would type: Prometheus's TeleMetrum log
/// places the site by its GNSS fixes and dates the launch by its GPS time, and Open-Meteo's
/// recorded answer for them gives the day's air and wind. The log is RocketPy's
/// ([`rocketpy_rockets`]).
#[test]
fn compare_plots_a_public_flight_on_its_logs_own_site_and_day() {
    let Some(rockets) = rocketpy_rockets() else {
        return;
    };
    let log = rockets
        .join("prometheus/2022-06-24-serial-5115-flight-0001-TeleMetrum.csv")
        .to_string_lossy()
        .into_owned();
    let design = root()
        .join("validation/designs/rocketpy-prometheus-2022-generic-motor.json")
        .to_string_lossy()
        .into_owned();
    let folder = tempfile::tempdir().unwrap();
    let plot = folder
        .path()
        .join("prometheus.svg")
        .to_string_lossy()
        .into_owned();
    // 2022-06-24T15:17:16Z, the log's GPS time at liftoff, at its fixes' median.
    let cache = open_meteo_cache(&[(32.9395, -106.91145, 1_656_083_836)]);
    let output = hpr_cached(
        &[
            "compare",
            log.as_str(),
            design.as_str(),
            "--config",
            "example",
            "--elevation",
            "1401",
            "--rail-length",
            "5.18",
            "--inclination",
            "80",
            "--heading",
            "75",
            "--launch-time",
            "log",
            "--plot",
            plot.as_str(),
            "--json",
        ],
        cache.path(),
    );
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let document: Value = serde_json::from_slice(&output.stdout).unwrap();
    validate("compare.schema.json", &document);
    assert_eq!(document["site"]["from"], "log_fixes_before_liftoff");
    assert!((document["site"]["latitude_deg"].as_f64().unwrap() - 32.9395).abs() < 1e-3);
    assert!((document["site"]["longitude_deg"].as_f64().unwrap() + 106.9114).abs() < 1e-3);
    let detail = document["flown_in"]["detail"].as_str().unwrap();
    assert!(
        detail.contains("for 2022-06-24T15:17:16Z (the log's GPS time at liftoff)"),
        "{detail}"
    );
    assert!(
        detail.contains("near the log's GNSS fixes before liftoff"),
        "{detail}"
    );
    let data = std::fs::read_to_string(document["plot"]["data"].as_str().unwrap()).unwrap();
    // The apogees the page quotes: the log's reading, each simulation's line read as the log's
    // barometer reads it, and the residual, logged less the launch day's.
    let apogee = &document["rows"][0];
    assert_eq!(apogee["what"], "apogee_height");
    let near = |value: f64, quoted: f64| (value - quoted).abs() < 0.05;
    assert!(
        near(apogee["logged"]["value"].as_f64().unwrap(), 3892.1),
        "{apogee}"
    );
    assert!(near(line_peak(&data, "as designed"), 3925.7), "{data:.200}");
    assert!(near(line_peak(&data, "launch day"), 3844.1), "{data:.200}");
    assert!(
        near(apogee["logged_minus_simulated"].as_f64().unwrap(), 48.05),
        "{apogee}"
    );
    let (panels, texts) = compare_figure(&plot);
    for panel in &panels {
        assert_eq!(
            panel,
            &vec![designed_line(), launch_day_line(), logged_line()],
            "{panels:?}"
        );
    }
    for said in [
        "from the log's GNSS fixes before liftoff",
        "measured, from the",
        "logger's barometric",
        "accelerometer",
        "Weather data by Open-Meteo.com",
    ] {
        assert!(texts.contains(said), "{said}\n{texts}");
    }
}

/// In a cluster of unlike motors the last to burn out need not be the last whose burn ends. The
/// delay to apogee runs from the last burn's end, whichever motor's that is, and the coast from the
/// last burnout (#1813). Here AeroTech's G64W burns out last, and Estes's G40 has the last burn's end.
#[test]
fn the_delay_line_counts_a_clusters_delay_from_its_last_burn_to_end() {
    let ([g64_end_s, g64_burnout_s], [g40_end_s, g40_burnout_s]) =
        (burn_s("AeroTech G64W"), burn_s("Estes G40"));
    assert!(g64_burnout_s > g40_burnout_s + 0.1, "{g64_burnout_s}");
    assert!(g40_end_s > g64_end_s + 0.2, "{g40_end_s}");
    let folder = tempfile::tempdir().unwrap();
    let motor = |manufacturer: &str, designation: &str| {
        format!(
            "<manufacturer>{manufacturer}</manufacturer><designation>{designation}</designation>\
             <diameter>0.029</diameter><length>0.124</length>"
        )
    };
    let (g64, g40) = (motor("AeroTech", "G64W"), motor("Estes", "G40"));
    // Either mount may hold either motor: the order must not matter.
    for (first, second) in [(&g64, &g40), (&g40, &g64)] {
        let design = probe_edited(folder.path(), "cluster.ork", |xml| {
            let xml = two_mounts(xml, str::to_owned);
            assert_eq!(xml.matches(PROBE_MOTOR).count(), 2);
            xml.replacen(PROBE_MOTOR, first, 1)
                .replacen(PROBE_MOTOR, second, 1)
        });
        let document = json(&["sim", &design], 0, "sim.schema.json");
        assert_eq!(document["motors"].as_array().map(Vec::len), Some(2));
        let held = |key: &str| document["held"][key].as_f64().expect("a number");
        assert!((held("coast_s") - (held("apogee_s") - g64_burnout_s)).abs() < 1e-9);
        let delay_s = held("optimum_delay_s");
        assert!((delay_s - (held("apogee_s") - g40_end_s)).abs() < 1e-9);
        let printed = streams(&["sim", &design]).out;
        let line = printed.lines().find(|line| line.starts_with("delay "));
        assert!(
            line.is_some_and(|line| line.contains(&format!("apogee {delay_s:.2} s after"))),
            "{line:?}"
        );
    }
}

/// Issue #1257: a delay too short fires the charge while the rocket climbs, so the flown apogee
/// comes early and the flown coast is cut short. The `delay` line's time to apogee is the flight's with
/// the charge held (Loft lesson L94), and "fires N s before apogee" is measured against that
/// apogee. With no delay given no charge fires, so that flight is the held one. The delay's
/// tolerance band reads the held flight's vertical speed, which a flight whose delay is the
/// band's short end meets at its charge.
#[test]
fn the_delay_lines_coast_is_the_flights_with_the_charges_held() {
    let design = repo_file("validation/fixtures/ork/guides/level-1.ork");
    let fly = |delay: Option<&str>| {
        let mut args = vec!["sim", design.as_str(), "--motor", "H125-CT"];
        if let Some(delay) = delay {
            args.extend(["--delay", delay]);
        }
        json(&args, 0, "sim.schema.json")
    };
    let number = |value: &Value| value.as_f64().expect("a number");
    let held = fly(None);
    let held_apogee_s = number(&held["summary"]["apogee"]["time_s"]);
    assert_eq!(number(&held["held"]["apogee_s"]), held_apogee_s);
    let short = fly(Some("6"));
    assert_eq!(number(&short["held"]["apogee_s"]), held_apogee_s);
    let coast_s = number(&short["held"]["coast_s"]);
    assert_eq!(coast_s, number(&held["held"]["coast_s"]));
    // The delay to apogee runs from the burn's end, before the burnout the coast runs from.
    let optimum_s = number(&short["held"]["optimum_delay_s"]);
    assert!(tail_s("H125-CT") > 0.01, "{}", tail_s("H125-CT"));
    assert!((optimum_s - coast_s - tail_s("H125-CT")).abs() < 1e-9);
    // The parachute opened at the charge, climbing, well before the held apogee.
    let flown_apogee_s = number(&short["summary"]["apogee"]["time_s"]);
    assert!(flown_apogee_s < held_apogee_s - 2.0, "{flown_apogee_s}");
    let printed = streams(&["sim", &design, "--motor", "H125-CT", "--delay", "6"]);
    let line = printed
        .out
        .lines()
        .find(|line| line.starts_with("delay "))
        .expect("a delay line");
    for words in [
        format!(
            "apogee {optimum_s:.2} s after the burn ends (thrust at 5% of its peak, where a delay \
             starts), with the charges held"
        ),
        format!("its charge fires {:.2} s before apogee", optimum_s - 6.0),
        "the delay may fire 1.5 s short or long by NFPA 1125's tolerance for \
         certification firings (some flown delays leave it, most of those early): climbing at "
            .to_owned(),
    ] {
        assert!(line.contains(&words), "{words:?} not in {line}");
    }
    let band = &short["held"]["delay_band"];
    assert_eq!(number(&band["tolerance_s"]), 1.5);
    let shortest = number(&band["shortest_vertical_speed_m_s"]);
    let longest = number(&band["longest_vertical_speed_m_s"]);
    assert!(shortest > longest && longest > 0.0, "{shortest} {longest}");
    // Each end is what a flight whose delay is that end meets at its charge, both before the
    // held apogee, so both are predicted. The held flight samples a time inside one of its steps
    // from the step's interpolant, where the flown one ends a step at its charge: at 7.5 s they
    // part by 1.4e-4 m/s, against 16.5 m/s for a long end taken at the set delay.
    assert!(number(&band["speeds_until_s"]) > number(&band["longest_s"]));
    for (delay, end, speed, within) in [
        ("4.5", "shortest_s", shortest, 1e-6),
        ("7.5", "longest_s", longest, 1e-3),
    ] {
        let flown = fly(Some(delay));
        let charge = flown["events"]
            .as_array()
            .expect("events")
            .iter()
            .find(|event| event["kind"] == "trigger")
            .expect("a charge");
        let at_charge = number(&charge["vertical_velocity_m_s"]);
        assert!(
            (at_charge - speed).abs() < within,
            "{delay} s: {at_charge} {speed}"
        );
        let when_s = number(&charge["time_s"]);
        assert!(
            (when_s - number(&band[end])).abs() < 1e-6,
            "{delay} s: {when_s}"
        );
    }
}

/// A parachute opens at the airspeed, and a flight that leans keeps most of its speed sideways
/// through its apogee, so the band's vertical speeds alone read low against a canopy's or a harness's
/// rating, the flattering side. Off a rail 5 degrees from vertical in a 5 m/s wind, each end of the band
/// gives the airspeed too: the one a flight whose delay is that end meets at its charge, over
/// 1.1 times the vertical speed, printed beside it and rounded up.
#[test]
fn the_delay_band_gives_the_airspeed_a_canopy_opens_at() {
    let design = repo_file("validation/fixtures/ork/guides/level-1.ork");
    let args = |delay: &'static str| {
        [
            "sim",
            design.as_str(),
            "--motor",
            "H125-CT",
            "--inclination",
            "85",
            "--wind",
            "5",
            "--delay",
            delay,
        ]
        .map(str::to_owned)
    };
    let fly = |delay: &'static str| {
        let args = args(delay);
        json(&args.each_ref().map(String::as_str), 0, "sim.schema.json")
    };
    let number = |value: &Value| value.as_f64().expect("a number");
    let band = fly("6")["held"]["delay_band"].clone();
    let line = streams(&args("6").each_ref().map(String::as_str))
        .out
        .lines()
        .find(|line| line.starts_with("delay "))
        .expect("a delay line")
        .to_owned();
    for (delay, airspeed, vertical) in [
        (
            "4.5",
            "shortest_airspeed_m_s",
            "shortest_vertical_speed_m_s",
        ),
        ("7.5", "longest_airspeed_m_s", "longest_vertical_speed_m_s"),
    ] {
        let flown = fly(delay);
        let charge = flown["events"]
            .as_array()
            .expect("events")
            .iter()
            .find(|event| event["kind"] == "trigger")
            .expect("a charge")
            .clone();
        let met = number(&charge["airspeed_m_s"]);
        let given = number(&band[airspeed]);
        assert!((met - given).abs() < 1e-3, "{delay} s: {met} {given}");
        // The part the vertical speed leaves out: over 10 m/s sideways, from the rail and the wind.
        let sideways = (given.powi(2) - number(&band[vertical]).powi(2)).sqrt();
        assert!(sideways > 10.0, "{delay} s: {sideways} {band}");
        let printed = format!(
            "with an airspeed of {:.1} m/s ({:.0} ft/s)",
            (given * 10.0).ceil() / 10.0,
            (given / 0.3048).ceil()
        );
        assert!(line.contains(&printed), "{printed:?} not in {line}");
    }
}

/// Issue #1223: a margin that prints higher than it is flatters the rocket, so each prints rounded
/// down. The Level 1 guide's rocket on an H180W has 2.2275 calibers on the pad and 2.2981 off the
/// rail, which are 2.23 and 2.30 to nearest.
#[test]
fn both_static_margins_print_rounded_down() {
    let design = repo_file("validation/fixtures/ork/guides/level-1.ork");
    let args = ["sim", design.as_str(), "--motor", "H180W"];
    let summary = json(&args, 0, "sim.schema.json")["summary"].clone();
    let margin = |at: &str| {
        summary[at]["static_margin"]["margin_cal"]
            .as_f64()
            .expect("a margin")
    };
    let down = |margin_cal: f64| {
        let hundredths = margin_cal * 100.0;
        assert!(hundredths.fract() > 0.5, "{margin_cal} rounds down anyway");
        format!("{:.2}", hundredths.floor() / 100.0)
    };
    let line = format!(
        "\nstatic margin         {} calibers on the pad, {} calibers off the rail",
        down(margin("pad_stability")),
        down(margin("rail_exit_stability"))
    );
    let printed = streams(&args).out;
    assert!(printed.contains(&line), "{line:?} not in {printed}");
}

/// Issue #2041: the delay line rounds its band to the cautious side. A half-width that reads narrow
/// flatters the delay, and a speed that reads low flatters the harness and the canopy, so each
/// rounds up. An 8.1 s delay's band is 1.62 s either way, 1.6 to nearest: its short end climbs at
/// 28.92 m/s, 28.9 to nearest, and its long end falls at 4.02 m/s, 4.0 to nearest.
#[test]
fn the_delay_line_rounds_its_band_up() {
    let design = repo_file("validation/fixtures/ork/guides/level-1.ork");
    let args = [
        "sim",
        design.as_str(),
        "--motor",
        "H125-CT",
        "--delay",
        "8.1",
    ];
    let number = |value: &Value| value.as_f64().expect("a number");
    let band = json(&args, 0, "sim.schema.json")["held"]["delay_band"].clone();
    // Each figure lies nearer the lower tenth, or the rounding would not show.
    let below = |value: f64| (value * 10.0).fract() < 0.5;
    let (tolerance_s, climbing, falling) = (
        number(&band["tolerance_s"]),
        number(&band["shortest_vertical_speed_m_s"]),
        -number(&band["longest_vertical_speed_m_s"]),
    );
    assert!((tolerance_s - 1.62).abs() < 1e-9, "{band}");
    assert!(climbing > 0.0 && below(climbing), "{band}");
    assert!(falling > 0.0 && below(falling), "{band}");
    let up = |speed: f64| {
        format!(
            "{:.1} m/s ({:.0} ft/s)",
            (speed * 10.0).ceil() / 10.0,
            (speed / 0.3048).ceil()
        )
    };
    let printed = streams(&args).out;
    let line = printed
        .lines()
        .find(|line| line.starts_with("delay "))
        .expect("a delay line");
    for words in [
        "the delay may fire 1.7 s short or long".to_owned(),
        format!(": climbing at {} with an airspeed of ", up(climbing)),
        format!(" to falling at {} with an airspeed of ", up(falling)),
    ] {
        assert!(line.contains(&words), "{words:?} not in {line}");
    }
}

/// A delay's clock starts before burnout (#1813), and no charge fires while the thrust curve still
/// has thrust: a delay, or its band's short end, that would come up inside the curve's last
/// moments waits for burnout. The line says so, and gives the speeds and times from there.
#[test]
fn a_delay_inside_the_curves_tail_fires_at_burnout() {
    let design = repo_file("validation/fixtures/ork/guides/level-1.ork");
    let tail = tail_s("H54");
    assert!(tail > 0.3 && tail < 0.45, "{tail}");
    let number = |value: &Value| value.as_f64().expect("a number");
    let line = |delay: &str| {
        let printed = streams(&["sim", &design, "--motor", "H54", "--delay", delay]);
        let line = printed.out.lines().find(|line| line.starts_with("delay "));
        line.expect("a delay line").to_owned()
    };
    let fly = |delay: &str| {
        let args = ["sim", design.as_str(), "--motor", "H54", "--delay", delay];
        json(&args, 0, "sim.schema.json")
    };
    // 1.6 s less its 1.5 s tolerance is 0.1 s, inside the tail; 3 s less it is past the tail.
    for (delay, clamped) in [("1.6", true), ("3", false)] {
        let flown = fly(delay);
        let held = &flown["held"];
        let burnout_s = number(&held["apogee_s"]) - number(&held["coast_s"]);
        let shortest_s = number(&held["delay_band"]["shortest_s"]);
        let said = line(delay).contains(", but no sooner than burnout");
        assert_eq!(said, clamped, "{}", line(delay));
        if clamped {
            assert!((shortest_s - burnout_s).abs() < 1e-9, "{shortest_s}");
        } else {
            assert!((shortest_s - burnout_s - (1.5 - tail)).abs() < 1e-9);
        }
    }
    // A 0.2 s delay is all inside the tail: the charge fires at burnout, a whole coast early.
    let flown = fly("0.2");
    let coast_s = number(&flown["held"]["coast_s"]);
    let said = format!("its charge fires {coast_s:.2} s before apogee");
    assert!(
        line("0.2").contains(&said),
        "{said:?} not in {}",
        line("0.2")
    );
}

/// Issue #1257: past the held apogee the held flight falls tail first with nothing open, which
/// the aerodynamics don't hold for more than `BRAKED_WITHIN_S` (1 s) after apogee, and once
/// another device opens it isn't the flight a charge meets at all. The band then gives no speed
/// and says why: a speed there would be a guess, and could read gentler than the real one.
#[test]
fn the_delay_band_gives_no_speed_the_held_flight_doesnt_predict() {
    let number = |value: &Value| value.as_f64().expect("a number");
    let level_1 = repo_file("validation/fixtures/ork/guides/level-1.ork");
    let long = [
        "sim",
        level_1.as_str(),
        "--motor",
        "H125-CT",
        "--delay",
        "10",
    ];
    let flight = json(&long, 0, "sim.schema.json");
    let band = &flight["held"]["delay_band"];
    let apogee_s = number(&flight["held"]["apogee_s"]);
    assert_eq!(number(&band["speeds_until_s"]), apogee_s + 1.0);
    assert!(band["until_opens"].is_null());
    // The short end climbs, before the held apogee; the long end is 2.53 s past it.
    assert!(number(&band["shortest_vertical_speed_m_s"]) > 0.0);
    assert!(number(&band["longest_s"]) > apogee_s + 1.0);
    assert!(band["longest_vertical_speed_m_s"].is_null(), "{band}");
    assert!(band["longest_airspeed_m_s"].is_null(), "{band}");
    let line = streams(&long)
        .out
        .lines()
        .find(|line| line.starts_with("delay "))
        .expect("a delay line")
        .to_owned();
    assert!(
        line.contains("the delay may fire 2.0 s short or long by NFPA 1125's tolerance for \
                       certification firings (some flown delays leave it, most of those early): climbing at "),
        "{line}"
    );
    let past = format!(
        "to {:.2} s after apogee (no speed for a fall with nothing open, which HPR Sim \
         doesn't predict)",
        number(&band["longest_s"]) - apogee_s
    );
    assert!(line.ends_with(&past), "{line}");
    // A drogue at apogee: the flown flight's drogue opens before either end of a 8 s delay.
    let dual = repo_file("validation/fixtures/ork/loft-demo/demo-dual-deploy.ork");
    let args = ["sim", dual.as_str(), "--motor", "H54", "--delay", "8"];
    let flight = json(&args, 0, "sim.schema.json");
    let band = &flight["held"]["delay_band"];
    assert_eq!(band["until_opens"], "Drogue parachute");
    let drogue = flight["recovery"]
        .as_array()
        .expect("recovery")
        .iter()
        .find(|device| device["name"] == "Drogue parachute")
        .expect("a drogue");
    assert_eq!(band["speeds_until_s"], drogue["opened_s"]);
    assert!(number(&band["shortest_s"]) > number(&drogue["opened_s"]));
    assert!(band["shortest_vertical_speed_m_s"].is_null(), "{band}");
    assert!(band["longest_vertical_speed_m_s"].is_null(), "{band}");
    let printed = streams(&args).out;
    assert!(
        printed.contains(&format!(
            "the delay may fire 1.6 s short or long by NFPA 1125's tolerance for \
             certification firings (some flown delays leave it, most of those early): past {:.2} s, when `Drogue \
                 parachute` opens as flown (no speed, since the flight with the charges held leaves \
                 it shut) at either end",
            number(&drogue["opened_s"])
        )),
        "{printed}"
    );
}

#[test]
fn mc_bounds_its_flags_and_shares() {
    // Issue 1260: the synthetic two-stage rocket passes the validated range on every flight. Four
    // of four raise it, so its share is at most 100% at 95%; the five flags none raised are
    // each at most 1 − 0.05^(1/4) = 52.71% (the one-sided Clopper–Pearson bound on none of
    // four), not zero, and a run this short has no 95/95 bound: it takes 59 flights.
    let path = repo_file("validation/designs/synthetic-two-stage-75mm-54mm.json");
    let args = [
        "mc",
        path.as_str(),
        "--offline",
        "--runs",
        "4",
        "--seed",
        "1",
    ];
    let document = json(&args, 0, "mc.schema.json");
    let flags = document["flags"].as_array().unwrap();
    assert_eq!(flags.len(), 1, "{flags:?}");
    assert_eq!(flags[0]["flag"], "beyond_validated_range");
    assert_eq!(
        (flags[0]["flights"].as_u64(), flags[0]["failed"].as_u64()),
        (Some(4), Some(0))
    );
    assert_eq!(flags[0]["up_to"].as_f64(), Some(1.0));
    let unraised = document["unraised_flags"].as_array().unwrap();
    assert_eq!(unraised.len(), 5, "{unraised:?}");
    for flag in unraised {
        assert_eq!(flag["flights"].as_u64(), Some(0), "{flag}");
        let up_to = flag["up_to"].as_f64().unwrap();
        assert!((up_to - 0.527_129_195_498_412_1).abs() < 1e-12, "{flag}");
    }
    assert_eq!(document["apogee_m"]["upper_95_95"], Value::Null);
    // No failure in four flights still allows failures in up to 52.71% of them.
    let failures_up_to = document["failed"]["up_to"].as_f64().unwrap();
    assert!(
        (failures_up_to - 0.527_129_195_498_412_1).abs() < 1e-12,
        "{failures_up_to}"
    );
    let shown = streams(&[&args[..], &["--color", "never"]].concat());
    assert!(
        shown
            .out
            .contains("4 simulated flights, seed 1: 0 failed, up to 52.8% of flights at 95%\n"),
        "{}",
        shown.out
    );
    assert!(
        shown
            .err
            .contains("in 4 of 4 flights; up to 100.0% at 95%\n"),
        "{}",
        shown.err
    );
    let out = shown.out.replace('\n', " ");
    assert!(
        out.contains(
            "no flight raised these flags; each could still be up to 52.8% of flights at 95%:"
        ),
        "{out}"
    );
    assert!(out.contains("apogee none, it takes 59 flights"), "{out}");

    // Two of 100 flights fail on a mass scattered below zero. Every flag's bound counts them as
    // raising it: none raised and two failed is at most 6.1619%, the bound on two of 100. The
    // 95/95 bound is the second largest of the 100, so with two flights above every value it is
    // unbounded.
    let pods = repo_file("validation/fixtures/ork/pod-flights/pods-none.ork");
    let args = [
        "mc",
        pods.as_str(),
        "--motor",
        "H54",
        "--runs",
        "100",
        "--mass-sd",
        "0.45",
    ];
    let document = json(&args, 0, "mc.schema.json");
    assert_eq!(document["failed"]["count"].as_u64(), Some(2));
    let failures_up_to = document["failed"]["up_to"].as_f64().unwrap();
    assert!(
        (failures_up_to - 0.061_619_200_396_040_71).abs() < 1e-12,
        "{failures_up_to}"
    );
    // Every flight that ran left the rail, but a failed one might not have: their bounds are one.
    let stayed = &document["never_left_the_rail"];
    assert_eq!(stayed["flights"], 0, "{stayed}");
    assert_eq!(stayed["failed"], document["failed"]["count"]);
    assert_eq!(stayed["up_to"], document["failed"]["up_to"]);
    let unraised = document["unraised_flags"].as_array().unwrap();
    assert_eq!(unraised.len(), 6, "{unraised:?}");
    let up_to = unraised[0]["up_to"].as_f64().unwrap();
    assert!((up_to - 0.061_619_200_396_040_71).abs() < 1e-12, "{up_to}");
    assert_eq!(unraised[0]["failed"].as_u64(), Some(2));
    assert_eq!(document["apogee_m"]["upper_95_95"], "unbounded");
    let ellipse = &document["landing"]["ellipses"][1];
    let (inside, at_least) = (
        ellipse["inside"].as_f64().unwrap(),
        ellipse["inside_at_least"].as_f64().unwrap(),
    );
    assert!(at_least < inside, "{ellipse}");
    // Each count carries its bound, the one-sided Clopper–Pearson upper bound: the two flights
    // without a value or a landing are bounded as 2 of 100 (6.1619%). So is the failures' cause:
    // each failed on a mass below zero, and its error states the mass it drew, but the two are of
    // one cause, and not two each bounded as 1 of 100 (4.6560%).
    for spread in ["apogee_m", "landing_distance_m"] {
        let missing = document[spread]["missing_up_to"].as_f64().unwrap();
        assert!(
            (missing - 0.061_619_200_396_040_71).abs() < 1e-12,
            "{missing}"
        );
    }
    let not_landed = document["landing"]["not_landed_up_to"].as_f64().unwrap();
    assert!(
        (not_landed - 0.061_619_200_396_040_71).abs() < 1e-12,
        "{not_landed}"
    );
    let reasons = document["failed"]["reasons"].as_array().unwrap();
    assert_eq!(reasons.len(), 1, "{reasons:?}");
    assert_eq!(reasons[0]["count"], 2, "{reasons:?}");
    let up_to = reasons[0]["up_to"].as_f64().unwrap();
    assert!(
        (up_to - 0.061_619_200_396_040_71).abs() < 1e-12,
        "{reasons:?}"
    );
    let shown = streams(&[&args[..], &["--color", "never"]].concat());
    assert!(
        shown.err.contains(
            "warning: 2 flights failed, the first flight 9, up to 6.2% of flights at 95%; "
        ),
        "{}",
        shown.err
    );
    let out = shown.out.replace('\n', " ");
    for said in [
        "each could still be up to 6.2% of flights at 95%, counting the 2 that failed",
        "apogee unbounded, too many flights gave no value;",
        "on the pad unbounded, too many without one;",
        "98 with an apogee (the rest up to 6.2% of flights at 95%)",
        "2 didn't land, up to 6.2% of flights at 95%",
    ] {
        assert!(out.contains(said), "{said}: {out}");
    }

    // A raised flag counts the failed flights as ones that may have raised it: 15 of 20 raise
    // it and 4 fail, so its bound is the one on 19 of 20, 0.95^(1/20) = 99.744% (on 15 alone it
    // would be 89.6%).
    let design = repo_file("validation/designs/synthetic-two-stage-75mm-54mm.json");
    let args = [
        "mc",
        design.as_str(),
        "--offline",
        "--runs",
        "20",
        "--seed",
        "1",
        "--mass-sd",
        "1.0",
    ];
    let document = json(&args, 0, "mc.schema.json");
    let flag = document["flags"]
        .as_array()
        .unwrap()
        .iter()
        .find(|flag| flag["flag"] == "beyond_validated_range")
        .unwrap();
    assert_eq!(
        (flag["flights"].as_u64(), flag["failed"].as_u64()),
        (Some(15), Some(4)),
        "{flag}"
    );
    let up_to = flag["up_to"].as_f64().unwrap();
    assert!((up_to - 0.95_f64.powf(1.0 / 20.0)).abs() < 1e-12, "{up_to}");
    let shown = streams(&[&args[..], &["--color", "never"]].concat());
    assert!(
        shown.err.contains(
            "in 15 of 20 flights, or 19 counting the 4 that failed; up to 99.8% at 95%\n"
        ),
        "{}",
        shown.err
    );
}

/// A light motor under a scattered mass and impulse: about half the flights burn out on the rail.
/// Each ran without an error, so "0 failed" alone would read as if every one had flown. A warning
/// says how many never left the rail and how many more could have, and the JSON holds the count.
#[test]
fn mc_says_how_many_flights_never_left_the_rail() {
    let design = repo_file("validation/fixtures/ork/guides/level-1.ork");
    let args = [
        "mc",
        design.as_str(),
        "--motor",
        "Estes C6",
        "--runs",
        "60",
        "--mass-sd",
        "0.1",
        "--impulse-sd",
        "0.05",
    ];
    let document = json(&args, 0, "mc.schema.json");
    assert_eq!(document["failed"]["count"], 0);
    let stayed = &document["never_left_the_rail"];
    let flights = stayed["flights"].as_u64().unwrap();
    assert!((20..=45).contains(&flights), "{stayed}");
    assert_eq!(stayed["failed"], 0);
    assert_eq!(stayed["nominal"], true);
    // They are the flights with no apogee.
    assert_eq!(
        document["apogee_m"]["count"].as_u64(),
        Some(60 - flights),
        "{document}"
    );
    let up_to = stayed["up_to"].as_f64().unwrap();
    // Cast: a count of 60 at most.
    assert!(up_to > flights as f64 / 60.0 && up_to < 1.0, "{stayed}");
    let shown = streams(&[&args[..], &["--color", "never"]].concat());
    assert!(
        shown.err.contains(&format!(
            "warning: {flights} of 60 flights never left the rail, up to "
        )),
        "{}",
        shown.err
    );
    // A mass spread that draws some masses below 0 fails those flights. Each might have been
    // another that stays, so the bound counts them in: it is the apogee's own bound on the
    // flights with none, as every flight without one stayed or failed.
    let mut wide = args;
    wide[7] = "1";
    let document = json(&wide, 0, "mc.schema.json");
    let stayed = &document["never_left_the_rail"];
    let [flights, failed] = ["flights", "failed"].map(|key| stayed[key].as_u64().unwrap());
    assert!(flights > 0 && failed > 0, "{stayed}");
    assert_eq!(document["failed"]["count"], failed);
    assert_eq!(
        document["apogee_m"]["count"].as_u64(),
        Some(60 - flights - failed)
    );
    assert_eq!(stayed["up_to"], document["apogee_m"]["missing_up_to"]);
    let shown = streams(&[&wide[..], &["--color", "never"]].concat());
    assert!(
        shown.err.contains(&format!(
            "warning: {flights} of 60 flights never left the rail, or {} counting the {failed} \
             that failed, up to ",
            flights + failed
        )),
        "{}",
        shown.err
    );
    // A rocket every flight of which leaves it says nothing.
    let shown = streams(&["mc", design.as_str(), "--runs", "4", "--mass-sd", "0.01"]);
    assert!(!shown.err.contains("never left the rail"), "{}", shown.err);
}

/// One of `hpr fit`'s parameters, by name.
fn fit_parameter<'a>(document: &'a Value, name: &str) -> &'a Value {
    document["parameters"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["parameter"] == name)
        .unwrap()
}

/// Whether a fitted parameter's 90% interval holds `value`.
fn fit_holds(document: &Value, name: &str, value: f64) -> bool {
    let interval = &fit_parameter(document, name)["interval_90"];
    interval["low"].as_f64().unwrap() <= value && value <= interval["high"].as_f64().unwrap()
}

/// Issue #1253: from fewer than 50 landings, `hpr mc` says under its ellipses how much of the next
/// flight the plain ones hold, were the landings normal, and points to the next flight's row; the
/// JSON gives each plain ellipse's share. From 10 landings the 95% ellipse holds 84.9% of it,
/// `1 − (1 + 2 ln 20 · 10/99)^(−4)`, the 50% 40.7%. From 50 or more there is no note.
#[test]
fn mc_says_how_much_of_the_next_flight_few_landings_ellipses_hold() {
    let design = repo_file("validation/fixtures/ork/guides/level-1.ork");
    let run = |runs: &'static str| {
        [
            "mc",
            design.as_str(),
            "--runs",
            runs,
            "--drag-sd",
            "0.1",
            "--wind",
            "5",
            "--wind-sd",
            "0.2",
        ]
    };
    let document = json(&run("10"), 0, "mc.schema.json");
    assert_eq!(document["landing"]["count"].as_u64(), Some(10));
    let ellipses = document["landing"]["ellipses"].as_array().unwrap();
    let shares: Vec<(String, f64, Option<f64>)> = ellipses
        .iter()
        .map(|ellipse| {
            (
                ellipse["kind"].as_str().unwrap().to_owned(),
                ellipse["level"].as_f64().unwrap(),
                ellipse["next_flight_share"].as_f64(),
            )
        })
        .collect();
    let by_hand = |level: f64| {
        let k2 = -2.0 * (-level).ln_1p();
        1.0 - (1.0 + k2 * 10.0 / 99.0).powi(-4)
    };
    let [
        (plain_half, half, Some(half_share)),
        (plain_most, most, Some(most_share)),
        (next, _, None),
    ] = &shares[..]
    else {
        panic!("{shares:?}")
    };
    assert_eq!(
        (plain_half.as_str(), plain_most.as_str()),
        ("scatter", "scatter")
    );
    assert_eq!(next, "next_flight");
    assert!((half_share - by_hand(*half)).abs() < 1e-12, "{half_share}");
    assert!((most_share - by_hand(*most)).abs() < 1e-12, "{most_share}");
    assert!((most_share - 0.849_379).abs() < 1e-6, "{most_share}");
    // All ten landings lie inside the 95% ellipse and nine inside the ellipse of the others, so
    // the bound beside it is Clopper and Pearson's on 9 of 10 (SciPy's `beta.ppf`), not 74.1%.
    assert_eq!(ellipses[1]["inside"].as_f64(), Some(1.0), "{document}");
    let bound = ellipses[1]["inside_at_least"].as_f64().unwrap();
    assert!((bound - 0.605_8).abs() < 5e-5, "{bound}");
    let shown = streams(&[&run("10")[..], &["--color", "never"]].concat());
    let out = shown.out.replace('\n', " ");
    assert!(
        out.contains(
            "from 10 landings, fewer than 50, the plain ellipses hold less of the next flight \
             than their levels, were the landings normal: the 50% holds 40.7% and the 95% holds \
             84.9%; for where the next flight lands, use `95%, the next flight`"
        ),
        "{out}"
    );
    // From 50 landings, none; the JSON still gives the shares.
    let shown = streams(&[&run("50")[..], &["--color", "never"]].concat());
    assert!(
        shown.out.contains("50 of 50 flights landed"),
        "{}",
        shown.out
    );
    assert!(!shown.out.contains("fewer than 50"), "{}", shown.out);
    let document = json(&run("50"), 0, "mc.schema.json");
    let most = document["landing"]["ellipses"][1]["next_flight_share"]
        .as_f64()
        .unwrap();
    assert!((most - 0.933_944).abs() < 1e-6, "{most}");
}

/// M7.3f: `hpr fit` fits a design's simulation to its log. A log of the simulation's own flight
/// fits to scales of 1; each parameter prints with its least-squares 90% interval or why it has
/// none; each thing read from the log says where it came from; the drag scale's interval carries
/// ADR-368's caveat beside it; and the document is what its schema says.
#[test]
fn fit_prints_each_parameter_its_interval_and_each_readings_provenance() {
    let folder = tempfile::tempdir().unwrap();
    let design = root()
        .join("validation/designs/synthetic-54mm-three-fin.json")
        .to_string_lossy()
        .into_owned();
    let (log, mapping) = compare_log(folder.path(), &design);
    let args = [
        "fit",
        log.as_str(),
        design.as_str(),
        "--mapping",
        mapping.as_str(),
    ];
    let document = json(&args, 0, "fit.schema.json");
    assert_eq!(document["kind"], "fitted");
    assert_eq!(document["height_read_as"], "barometer");
    assert_eq!(document["flown_in"]["conditions"], "as_designed");
    assert_eq!(document["converged"], true);
    let names: Vec<&str> = document["parameters"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| row["parameter"].as_str().unwrap())
        .collect();
    assert_eq!(
        names,
        [
            "drag_scale",
            "impulse_scale",
            "burn_time_scale",
            "wind_east_m_s",
            "wind_north_m_s",
            "mass_scale"
        ]
    );
    // Its own flight: each scale's interval holds 1, and is narrower than what was stated.
    for name in ["drag_scale", "impulse_scale", "mass_scale"] {
        let row = fit_parameter(&document, name);
        assert!(fit_holds(&document, name, 1.0), "{row}");
        assert!((row["value"].as_f64().unwrap() - 1.0).abs() < 0.05, "{row}");
        assert_eq!(row["no_interval"], Value::Null);
        assert_eq!(row["stated_mean"], 1.0);
    }
    let drag = fit_parameter(&document, "drag_scale");
    let width = drag["interval_90"]["high"].as_f64().unwrap()
        - drag["interval_90"]["low"].as_f64().unwrap();
    assert!(width < 3.29 * drag["stated_sd"].as_f64().unwrap(), "{drag}");
    // The burn time's scale isn't asked of the fit; a log of height alone can't tell the wind.
    let burn = fit_parameter(&document, "burn_time_scale");
    assert_eq!(
        (&burn["interval_90"], &burn["no_interval"]),
        (&Value::Null, &json!("not_asked"))
    );
    for wind in ["wind_east_m_s", "wind_north_m_s"] {
        let wind = fit_parameter(&document, wind);
        assert_eq!(
            (&wind["interval_90"], &wind["no_interval"], &wind["caveat"]),
            (&Value::Null, &json!("height_alone"), &Value::Null)
        );
    }
    // No wind was given, and a log of height alone is told the wind its intervals were sized
    // in: 20 mph over √3, toward the east.
    let told = fit_parameter(&document, "wind_east_m_s")["stated_mean"]
        .as_f64()
        .unwrap();
    assert!(
        (told - 20.0 * 0.447_04 / 3.0_f64.sqrt()).abs() < 1e-12,
        "{told}"
    );
    assert_eq!(
        fit_parameter(&document, "wind_north_m_s")["stated_mean"],
        0.0
    );
    // Each value lies inside the range the intervals were tested over, so none is marked.
    for row in document["parameters"].as_array().unwrap() {
        assert_eq!(row["outside_tested_range"], false, "{row}");
    }
    assert_eq!(drag["tested_range"], json!({"low": 0.8, "high": 1.2}));
    assert_eq!(
        fit_parameter(&document, "impulse_scale")["tested_range"],
        json!({"low": 0.94, "high": 1.06})
    );
    assert_eq!(
        burn["tested_range"],
        json!({"low": 0.9, "high": 1.1}),
        "{burn}"
    );
    // The trust note is one run of prose: no line break and no run of spaces.
    let trust = document["trust"].as_str().unwrap();
    assert!(!trust.contains("  ") && !trust.contains('\n'), "{trust:?}");
    // ADR-368's caveat: on the drag scale's interval, and on no other.
    let caveat = &drag["caveat"];
    assert_eq!(
        (&caveat["below"], &caveat["flights"], &caveat["meant"]),
        (&json!(75), &json!(1000), &json!(50))
    );
    let message = caveat["message"].as_str().unwrap();
    assert!(
        message.contains(
            "75 truths lay below the interval, where a 90% interval leaves 50. So its lower end \
             can read too high: take the fitted drag scale as reading high, and a flight \
             predicted with it as reading low."
        ),
        "{message}"
    );
    assert!(
        message.ends_with("https://github.com/nrdptel/fusionspace-eridanus/issues/1108"),
        "{message}"
    );
    for name in ["impulse_scale", "burn_time_scale", "mass_scale"] {
        assert_eq!(fit_parameter(&document, name)["caveat"], Value::Null);
    }
    // What was read, and where from.
    let read = &document["readings"];
    for reading in ["liftoff", "apogee", "height_track"] {
        assert_eq!(
            (&read[reading]["source"], &read[reading]["provenance"]),
            (&json!("altitude_channel"), &json!("measured")),
            "{reading}: {read}"
        );
    }
    assert_eq!(read["horizontal_track"], Value::Null);
    assert!(read["height_track"]["bins"].as_u64().unwrap() > 40);
    assert!(
        read["height_track"]["bins_read"].as_u64().unwrap()
            <= read["height_track"]["bins"].as_u64().unwrap()
    );
    // The fitted flight is the log's: the residual is small, and its apogee the log's.
    assert!(document["rms_m"].as_f64().unwrap() < 2.0, "{document}");
    let fitted_apogee = document["fitted_apogee_m"].as_f64().unwrap();
    let stated_apogee = document["stated_apogee_m"].as_f64().unwrap();
    assert!((fitted_apogee - stated_apogee).abs() < 15.0);

    // The text prints the same: each parameter's line, each reading's provenance under it, the
    // caveat beside the intervals on standard output, the trust note, and the warnings.
    let printed = streams(&[&args[..], &["--color", "never"]].concat());
    let out = &printed.out;
    for said in [
        "Read from the log\n  liftoff  ",
        "           measured, from the barometric altitude channel\n  apogee   ",
        "  drift    none: no latitude and longitude from before liftoff\n",
        // The head is two lines, the names and the unit under each, before the first row.
        "\n\nFitted by least squares\n                         fitted     90% interval      told \
         before the log\n                         factor     factor            factor\n  drag \
         scale             ",
        " *  1.000 ± 0.109\n  impulse scale          ",
        "    1.000 ± 0.033\n  burn time scale        ",
        "  none              1.000 ± 0.055\n  wind toward the east   ",
        // A wind takes two rows: meters per second, and feet per second under them.
        "  none              5.2 ± 3.9 m/s\n                         (",
        "  (17 ± 13 ft/s)\n  wind toward the north  ",
        "  none              0.0 ± 3.9 m/s\n                         (",
        "  (0 ± 13 ft/s)\n  structure mass scale   ",
        "    1.000 ± 0.011\n  * This interval fails its test: the caveat below.\n  The burn time \
         scale states no interval: not asked of the fit.\n  The wind states no interval: a log \
         of height alone can't tell the wind.\n  So the fit is told a wind of at least 5.16 m/s \
         (16.9 ft/s), the wind its intervals were sized in.\n  The structure mass scale mostly \
         repeats what the fit was told: a climb can't weigh a rocket.\n  Caveat. The drag \
         scale's 90% interval fails its test.",
        " quarter-second bins from 1 s before liftoff to apogee\n",
        "The fitted flight\n  heights' residual  ",
        "How far to trust it. Fitted: ",
        "More: https://hpr.fusionspace.co/fitting-a-flight.html\n",
    ] {
        assert!(out.contains(said), "{said:?} in\n{out}");
    }
    // One interval is marked, the drag scale's.
    let marked: Vec<&str> = out.lines().filter(|line| line.contains(" *  ")).collect();
    assert_eq!(marked.len(), 1, "{out}");
    assert!(marked[0].starts_with("  drag scale  "), "{out}");
    // Three provenance lines: the liftoff's, the apogee's and the heights'.
    assert_eq!(
        out.matches("           measured, from the barometric altitude channel\n")
            .count(),
        3,
        "{out}"
    );
    for line in out.lines() {
        assert!(line.chars().count() <= 100, "{line:?}");
    }
    assert!(!out.contains('†'), "{out}");
    // With color, both lines of the table's head take the Heading role (bold), and the row under
    // them doesn't.
    let colored = streams(&[&args[..], &["--color", "always"]].concat());
    let lines: Vec<&str> = colored.out.lines().collect();
    let at = lines
        .iter()
        .position(|line| line.contains("90% interval"))
        .unwrap_or_else(|| panic!("{}", colored.out));
    for line in &lines[at..at + 2] {
        assert!(
            line.starts_with("\u{1b}[1m") && line.ends_with("\u{1b}[0m"),
            "{line:?}"
        );
    }
    assert!(lines[at + 1].contains("factor"), "{:?}", lines[at + 1]);
    assert!(!lines[at + 2].contains('\u{1b}'), "{:?}", lines[at + 2]);
    // A printed interval never claims less than the number holds: each end is rounded outward,
    // by less than the last digit printed.
    for (name, starts) in [
        ("drag_scale", "  drag scale  "),
        ("impulse_scale", "  impulse scale  "),
        ("mass_scale", "  structure mass scale  "),
    ] {
        let line = out.lines().find(|line| line.starts_with(starts)).unwrap();
        let cells: Vec<&str> = line.split_whitespace().collect();
        let to = cells.iter().position(|cell| *cell == "to").unwrap();
        let (low, high): (f64, f64) = (
            cells[to - 1].parse().unwrap(),
            cells[to + 1].parse().unwrap(),
        );
        let interval = &fit_parameter(&document, name)["interval_90"];
        let (held_low, held_high) = (
            interval["low"].as_f64().unwrap(),
            interval["high"].as_f64().unwrap(),
        );
        assert!(low <= held_low && held_low - low < 0.001, "{line}");
        assert!(high >= held_high && high - held_high < 0.001, "{line}");
    }
    // The apogee's bound too, to a tenth of a meter.
    let bound = read["apogee"]["bound_m"].as_f64().unwrap();
    let apogee = out
        .lines()
        .find(|line| line.starts_with("  apogee   "))
        .unwrap();
    let said: f64 = apogee
        .split_once(", within ")
        .unwrap()
        .1
        .split_once(" m ")
        .unwrap()
        .0
        .parse()
        .unwrap();
    assert!(said >= bound && said - bound < 0.1, "{apogee}");
    assert!(
        printed.err.contains("warning: stability, issue #172: "),
        "{}",
        printed.err
    );
    // A height stated as climbed is fitted as one.
    let stated = json(
        &[&args[..], &["--height-reads", "height-climbed"]].concat(),
        0,
        "fit.schema.json",
    );
    assert_eq!(stated["height_read_as"], "height_climbed");
    assert!(!stated["notes"].to_string().contains("--height-reads"));
    assert!(document["notes"].to_string().contains("--height-reads"));
}

/// M10.2b1: a comparison carries the warning of each known issue the flight its residuals are
/// against meets (ADR-163 §4), as `hpr sim` of the same flight raises them, in the JSON and as
/// warnings in the text. The synthetic two-stage rocket, flown as one stack past Mach 1.5, meets
/// the drag issues of a transonic and supersonic flight. RocketPy's Valetudo, which stays under
/// Mach 0.4, meets friction's #18 and the margin's #172, and none whose condition is a speed it
/// never reached. Under a launch day's conditions the warnings are that day's flight's, not the
/// flight as designed's.
#[test]
fn compare_carries_the_warnings_its_flight_meets() {
    let numbers = |document: &Value| -> Vec<u64> {
        document["issues"]
            .as_array()
            .unwrap()
            .iter()
            .map(|issue| issue["issue"].as_u64().unwrap())
            .collect()
    };
    let folder = tempfile::tempdir().unwrap();
    let fast = repo_file("validation/designs/synthetic-two-stage-75mm-54mm.json");
    let (log, mapping) = compare_log(folder.path(), &fast);
    let args = ["compare", &log, &fast, "--mapping", &mapping];
    let compared = json(&args, 0, "compare.schema.json");
    let flown = json(&["sim", &fast, "--offline"], 0, "sim.schema.json");
    assert!(flown["summary"]["max_mach"]["value"].as_f64().unwrap() > 1.5);
    let met = numbers(&compared);
    assert_eq!(met, numbers(&flown));
    for number in [67, 68, 1513, 172] {
        assert!(met.contains(&number), "#{number} in {met:?}");
    }
    // Each is the flight's own, peak and message, and prints as a warning.
    assert_eq!(compared["issues"], flown["issues"]);
    let err = streams(&[&args[..], &["--color", "never"]].concat()).err;
    for issue in compared["issues"].as_array().unwrap() {
        let number = issue["issue"].as_u64().unwrap();
        let message = issue["message"].as_str().unwrap();
        assert!(
            message.starts_with(&format!("issue #{number}: ")),
            "{message}"
        );
        assert_eq!(
            issue["url"],
            format!("https://github.com/nrdptel/fusionspace-eridanus/issues/{number}")
        );
        let kind = issue["kind"].as_str().unwrap();
        assert!(
            err.contains(&format!("warning: {kind}, issue #{number}: ")),
            "#{number} in {err}"
        );
    }
    assert!(
        err.contains(
            "help: issues: https://github.com/nrdptel/fusionspace-eridanus/issues/<number>"
        ),
        "{err}"
    );

    // The other side: a flight that never nears Mach 0.6.
    let slow_folder = tempfile::tempdir().unwrap();
    let slow = repo_file("validation/designs/rocketpy-valetudo.json");
    let (log, mapping) = compare_log(slow_folder.path(), &slow);
    let args = ["compare", &log, &slow, "--mapping", &mapping];
    let compared = json(&args, 0, "compare.schema.json");
    let flown = json(&["sim", &slow, "--offline"], 0, "sim.schema.json");
    assert!(flown["summary"]["max_mach"]["value"].as_f64().unwrap() < 0.4);
    assert_eq!(
        numbers(&compared),
        [858, 69, 18, 667, 1264, 172, 2134, 1521, 1019]
    );
    assert_eq!(compared["issues"], flown["issues"]);
    let err = streams(&[&args[..], &["--color", "never"]].concat()).err;
    for number in [67, 68, 70, 72, 1513, 87, 120, 121] {
        assert!(
            !err.contains(&format!("issue #{number}: ")),
            "#{number} in {err}"
        );
    }
    assert!(err.contains("warning: drag, issue #18: "), "{err}");
    assert!(err.contains("warning: stability, issue #172: "), "{err}");

    // Under a launch day's conditions the residuals are against that day's flight, and so are
    // the warnings: on a 45 °C day the Level 1 guide rocket's top Mach number is lower than as
    // designed, and each warning's peak is the hot day's, as `hpr sim` gives it for that day.
    let level_1 = repo_file("validation/fixtures/ork/guides/level-1.ork");
    let log = repo_file("validation/fixtures/logs/compare/level-1-flown.csv");
    let mapping = repo_file("validation/fixtures/logs/compare/level-1.mapping.json");
    let args = ["compare", &log, &level_1, "--mapping", &mapping];
    let hot = ["--temperature", "45"];
    let on_the_day = json(&[&args[..], &hot[..]].concat(), 0, "compare.schema.json");
    let flown_hot = json(
        &[&["sim", level_1.as_str(), "--offline"][..], &hot[..]].concat(),
        0,
        "sim.schema.json",
    );
    let flown_designed = json(&["sim", &level_1, "--offline"], 0, "sim.schema.json");
    assert_eq!(on_the_day["flown_in"]["conditions"], "launch_day");
    assert_eq!(on_the_day["issues"], flown_hot["issues"]);
    assert_ne!(on_the_day["issues"], flown_designed["issues"]);
    let top = |document: &Value| document["summary"]["max_mach"]["value"].as_f64().unwrap();
    assert!(top(&flown_hot) < top(&flown_designed));
    let as_designed = json(&args, 0, "compare.schema.json");
    assert_eq!(as_designed["issues"], flown_designed["issues"]);
}

/// M7.3f: a fit carries the warning of each known issue its flight meets (ADR-163 §4), as
/// `hpr sim` of the same flight raises them. The synthetic two-stage rocket, flown as one stack
/// past Mach 1.6, meets the drag issues of a transonic and supersonic flight; the 54 mm rocket,
/// which only just passes Mach 1, meets its own and none that wait for a higher speed.
#[test]
fn fit_carries_the_warnings_its_flight_meets() {
    let numbers = |document: &Value| -> Vec<u64> {
        document["issues"]
            .as_array()
            .unwrap()
            .iter()
            .map(|issue| issue["issue"].as_u64().unwrap())
            .collect()
    };
    let folder = tempfile::tempdir().unwrap();
    let fast = repo_file("validation/designs/synthetic-two-stage-75mm-54mm.json");
    let (log, mapping) = compare_log(folder.path(), &fast);
    let args = ["fit", &log, &fast, "--mapping", &mapping];
    let fitted = json(&args, 0, "fit.schema.json");
    assert!(fitted["fitted_max_mach"].as_f64().unwrap() > 1.5);
    assert!(
        fitted["notes"].as_array().unwrap().iter().any(|note| note
            .as_str()
            .unwrap()
            .contains("aren't shown to hold there")),
        "{}",
        fitted["notes"]
    );
    let flown = json(&["sim", &fast, "--offline"], 0, "sim.schema.json");
    let met = numbers(&fitted);
    // The same but #1538: on a log of height alone the fit holds the wind to at least the one
    // its intervals were fitted in, which turns the fitted flight off the rail; flown calm,
    // `hpr sim`'s leaves it straight.
    let mut plain = met.clone();
    plain.retain(|number| *number != 1538);
    assert_ne!(plain, met);
    assert_eq!(plain, numbers(&flown));
    for number in [67, 68, 1513, 172] {
        assert!(met.contains(&number), "#{number} in {met:?}");
    }
    // Each is the flight's own message, and prints as a warning.
    let err = streams(&[&args[..], &["--color", "never"]].concat()).err;
    for issue in fitted["issues"].as_array().unwrap() {
        let number = issue["issue"].as_u64().unwrap();
        let message = issue["message"].as_str().unwrap();
        assert!(
            message.starts_with(&format!("issue #{number}: ")),
            "{message}"
        );
        assert_eq!(
            issue["url"],
            format!("https://github.com/nrdptel/fusionspace-eridanus/issues/{number}")
        );
        let kind = issue["kind"].as_str().unwrap();
        assert!(
            err.contains(&format!("warning: {kind}, issue #{number}: ")),
            "#{number} in {err}"
        );
    }
    assert!(
        err.contains(
            "help: issues: https://github.com/nrdptel/fusionspace-eridanus/issues/<number>"
        ),
        "{err}"
    );
    // A flight that only just passes Mach 1 meets what `hpr sim` of it meets, and none of the
    // issues that wait for a higher speed or a shape it doesn't have.
    let slow = repo_file("validation/designs/synthetic-54mm-three-fin.json");
    let (log, mapping) = compare_log(folder.path(), &slow);
    let fitted = json(
        &["fit", &log, &slow, "--mapping", &mapping],
        0,
        "fit.schema.json",
    );
    assert!(fitted["fitted_max_mach"].as_f64().unwrap() < 1.1);
    let met = numbers(&fitted);
    let flown = json(&["sim", &slow, "--offline"], 0, "sim.schema.json");
    let mut plain = met.clone();
    plain.retain(|number| *number != 1538);
    assert_eq!(plain, numbers(&flown));
    // #70 waits for no shape: its fins, of any section, may be sharp or beveled (#1826).
    assert!(met.contains(&172) && met.contains(&70), "{met:?}");
    for number in [72, 87, 120, 121] {
        assert!(!met.contains(&number), "#{number} in {met:?}");
    }
}

/// M7.3f on the guide's invented log, which CI holds: flown in a 6 m/s wind and read 4% low, it
/// fits with less impulse and more drag than stated, and the launch day's wind, given, is what
/// the fit is told.
#[test]
fn fit_reads_the_guides_log_and_takes_the_wind_given() {
    let log = repo_file("validation/fixtures/logs/compare/level-1-flown.csv");
    let design = repo_file("validation/fixtures/ork/guides/level-1.ork");
    let mapping = repo_file("validation/fixtures/logs/compare/level-1.mapping.json");
    let args = ["fit", &log, &design, "--mapping", &mapping];
    let calm = json(&args, 0, "fit.schema.json");
    // Heights read 4% low: the fit finds a lower flight than the one stated.
    let fitted_apogee = calm["fitted_apogee_m"].as_f64().unwrap();
    let logged_apogee = calm["readings"]["apogee"]["height_m"].as_f64().unwrap();
    assert!(fitted_apogee < calm["stated_apogee_m"].as_f64().unwrap() - 30.0);
    assert!((fitted_apogee - logged_apogee).abs() < 10.0);
    assert!(
        fit_parameter(&calm, "impulse_scale")["value"]
            .as_f64()
            .unwrap()
            < 1.0
    );
    assert!(!fit_holds(&calm, "impulse_scale", 1.0));
    assert!(
        fit_parameter(&calm, "drag_scale")["value"]
            .as_f64()
            .unwrap()
            > 1.0
    );
    // No wind given: a log of height alone is told the wind its intervals were sized in.
    let told = fit_parameter(&calm, "wind_east_m_s")["stated_mean"]
        .as_f64()
        .unwrap();
    assert!((told - 5.162).abs() < 0.001, "{told}");
    // Told a stronger wind, the fit takes it: 6 m/s from the west blows toward the east.
    let windy = json(
        &[&args[..], &["--wind", "6", "--wind-from", "270"]].concat(),
        0,
        "fit.schema.json",
    );
    assert_eq!(windy["flown_in"]["conditions"], "launch_day");
    let east = fit_parameter(&windy, "wind_east_m_s")["stated_mean"]
        .as_f64()
        .unwrap();
    assert!((east - 6.0).abs() < 1e-9, "{east}");
    assert!(
        fit_parameter(&windy, "wind_north_m_s")["stated_mean"]
            .as_f64()
            .unwrap()
            .abs()
            < 1e-9
    );
}

/// A log with latitude and longitude beside its heights, of `design`'s own flight in a wind of
/// `wind_m_s` from `from_deg`, flown with `more` of `hpr sim`'s options: `hpr sim --export`'s
/// position turned into fixes about (32.99°, −106.97°).
fn track_log(
    folder: &Path,
    design: &str,
    wind_m_s: &str,
    from_deg: &str,
    more: &[&str],
) -> (String, String) {
    let export = folder.join("flown.csv").to_string_lossy().into_owned();
    let output = hpr(&[
        &[
            "sim",
            design,
            "--wind",
            wind_m_s,
            "--wind-from",
            from_deg,
            "--export",
            export.as_str(),
            "--interval",
            "0.05",
        ],
        more,
    ]
    .concat());
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let text = std::fs::read_to_string(&export).unwrap();
    let mut lines = text.lines();
    let header: Vec<&str> = lines.next().unwrap().split(',').collect();
    let at = |name: &str| header.iter().position(|column| *column == name).unwrap();
    let columns = [
        at("time [s]"),
        at("height above ground [m]"),
        at("position east [m]"),
        at("position north [m]"),
    ];
    let rows: Vec<[f64; 4]> = lines
        .map(|line| {
            let cells: Vec<&str> = line.split(',').collect();
            columns.map(|column| cells[column].parse().unwrap())
        })
        .collect();
    // The mean radius of the Earth (IUGG R₁), as the fit turns a fix's angles into meters.
    let (radius_m, latitude_deg, longitude_deg) = (6_371_008.8_f64, 32.99_f64, -106.97_f64);
    let (first, last) = (rows[0], rows[rows.len() - 1]);
    let line = |time_s: f64, row: &[f64; 4]| {
        let north_deg = ((row[3] - first[3]) / radius_m).to_degrees();
        let east_deg =
            ((row[2] - first[2]) / (radius_m * latitude_deg.to_radians().cos())).to_degrees();
        format!(
            "{time_s},{},{},{}\n",
            row[1],
            latitude_deg + north_deg,
            longitude_deg + east_deg
        )
    };
    let pad_s = 10.0;
    let mut log = String::from("Time,Altitude,Lat,Lon\n");
    for step in 0..200 {
        log.push_str(&line(f64::from(step) * 0.05, &first));
    }
    for row in &rows {
        log.push_str(&line(row[0] + pad_s, row));
    }
    for step in 1..=200 {
        log.push_str(&line(last[0] + pad_s + f64::from(step) * 0.05, &last));
    }
    let log_path = folder.join("track.csv").to_string_lossy().into_owned();
    std::fs::write(&log_path, log).unwrap();
    let mapping = json!({
        "header_line": 1,
        "separator": ",",
        "decimal_comma": false,
        "clock": 0,
        "columns": [
            {"name": "Time", "quantity": null, "unit": "s"},
            {"name": "Altitude", "quantity": "altitude_above_ground", "unit": "m"},
            {"name": "Lat", "quantity": "latitude", "unit": "deg"},
            {"name": "Lon", "quantity": "longitude", "unit": "deg"},
        ],
    });
    let mapping_path = folder
        .join("track.mapping.json")
        .to_string_lossy()
        .into_owned();
    std::fs::write(&mapping_path, mapping.to_string()).unwrap();
    (log_path, mapping_path)
}

/// M7.3f on a log with a GNSS track: the wind states its interval, the fit is told the wind
/// given (none here) and not the wind of a log of height alone, and the widest table the
/// command prints, a wind's interval in both units, still fits 100 columns.
#[test]
fn fit_of_a_log_with_a_track_states_the_wind_within_100_columns() {
    let folder = tempfile::tempdir().unwrap();
    let design = repo_file("validation/designs/synthetic-54mm-three-fin.json");
    let (log, mapping) = track_log(folder.path(), &design, "9", "70", &[]);
    let args = ["fit", &log, &design, "--mapping", &mapping];
    let document = json(&args, 0, "fit.schema.json");
    let track = &document["readings"]["horizontal_track"];
    assert_eq!(
        (&track["source"], &track["provenance"]),
        (&json!("gnss"), &json!("measured")),
        "{track}"
    );
    // Flown in 9 m/s from 70°: 8.46 m/s toward the west and 3.08 toward the south, so the widest
    // interval has two minus signs and two digits before the point.
    let (east, north) = (
        -9.0 * 20.0_f64.to_radians().cos(),
        -9.0 * 20.0_f64.to_radians().sin(),
    );
    assert!(fit_holds(&document, "wind_east_m_s", east), "{document}");
    assert!(fit_holds(&document, "wind_north_m_s", north), "{document}");
    for wind in ["wind_east_m_s", "wind_north_m_s"] {
        let wind = fit_parameter(&document, wind);
        assert_eq!(wind["no_interval"], Value::Null, "{wind}");
        // No wind was given, and with a track that is what the fit is told.
        assert_eq!(wind["stated_mean"], 0.0, "{wind}");
        assert_eq!(wind["outside_tested_range"], false, "{wind}");
        let fastest = wind["tested_range"]["high"].as_f64().unwrap();
        assert!((fastest - 20.0 * 0.447_04).abs() < 1e-12, "{wind}");
    }
    let out = streams(&[&args[..], &["--color", "never"]].concat()).out;
    for said in [
        "  drift    ",
        " quarter-second bins east and north of the pad\n           measured, from the GNSS fixes\n",
        " m/s *  0.0 ± 3.9 m/s\n                         (",
        " ft/s)    (0 ± 13 ft/s)\n  wind toward the north  ",
        " ft/s)     (0 ± 13 ft/s)\n  structure mass scale   ",
    ] {
        assert!(out.contains(said), "{said:?} in\n{out}");
    }
    assert!(!out.contains("can't tell the wind"), "{out}");
    assert!(!out.contains("So the fit is told"), "{out}");
    // The wind toward the east carries ADR-495's caveat, and the wind toward the north none.
    let caveat = &fit_parameter(&document, "wind_east_m_s")["caveat"];
    assert_eq!(
        (&caveat["below"], &caveat["flights"], &caveat["meant"]),
        (&json!(106), &json!(1500), &json!(75))
    );
    let message = caveat["message"].as_str().unwrap();
    assert!(
        message.contains("the wind flown in can be further toward the west than the interval says")
            && message.ends_with("/issues/2297"),
        "{message}"
    );
    assert_eq!(
        fit_parameter(&document, "wind_north_m_s")["caveat"],
        Value::Null
    );
    let one_line = out.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(one_line.contains(&format!("Caveat. {message}")), "{out}");
    for line in out.lines() {
        assert!(line.chars().count() <= 100, "{line:?}");
    }
    // A wind's printed interval is rounded outward too.
    let line = out
        .lines()
        .find(|line| line.starts_with("  wind toward the east  "))
        .unwrap();
    let cells: Vec<&str> = line.split_whitespace().collect();
    let to = cells.iter().position(|cell| *cell == "to").unwrap();
    let (low, high): (f64, f64) = (
        cells[to - 1].parse().unwrap(),
        cells[to + 1].parse().unwrap(),
    );
    let interval = &fit_parameter(&document, "wind_east_m_s")["interval_90"];
    let (held_low, held_high) = (
        interval["low"].as_f64().unwrap(),
        interval["high"].as_f64().unwrap(),
    );
    assert!(low <= held_low && held_low - low < 0.1, "{line}");
    assert!(high >= held_high && high - held_high < 0.1, "{line}");
}

/// [Issue #1646]: on a log with a track the misfit can hold a second minimum in the wind, far
/// from the flight's, as the drift isn't monotonic in the wind: the 54 mm design flown in 12 m/s
/// toward the east is 104 m west at its apogee, in 5 m/s 102 m. A search from calm air once settled
/// at a wind the other way with a narrow interval (the issue has the numbers). So the fit
/// starts its search again from the lows of a scan of the wind. Each of the issue's flights,
/// fitted from calm air or from a wrong wind, now states an interval that holds the wind it was
/// flown in, and no caveat on the wind is printed.
///
/// [Issue #1646]: https://github.com/nrdptel/fusionspace-eridanus/issues/1646
#[test]
fn fit_finds_the_wind_a_track_was_flown_in_from_calm_air() {
    let design = repo_file("validation/designs/synthetic-54mm-three-fin.json");
    // The wind flown toward the east, m/s, the wind the fit is told, and the rail, m. The last two
    // are told the wind they were flown in: the scan mustn't pull a fit told rightly to a wrong low.
    for (flown, told, rail) in [
        ("2", "0", "1.5"),
        ("4", "0", "1.5"),
        ("6", "0", "1.5"),
        ("9", "0", "1.5"),
        ("12", "0", "1.5"),
        ("9", "0", "3"),
        ("9", "3", "1.5"),
        ("6", "6", "1.5"),
        ("9", "9", "1.5"),
    ] {
        let folder = tempfile::tempdir().unwrap();
        let (log, mapping) = track_log(
            folder.path(),
            &design,
            flown,
            "270",
            &["--rail-length", rail],
        );
        let args = [
            "fit",
            &log,
            &design,
            "--mapping",
            &mapping,
            "--rail-length",
            rail,
            "--wind",
            told,
            "--wind-from",
            "270",
        ];
        let document = json(&args, 0, "fit.schema.json");
        let case = format!("flown {flown} m/s, told {told} m/s, rail {rail} m");
        let truth: f64 = flown.parse().unwrap();
        assert_eq!(document["converged"], true, "{case}: {document}");
        assert!(
            fit_holds(&document, "wind_east_m_s", truth),
            "{case}: {}",
            fit_parameter(&document, "wind_east_m_s")
        );
        assert!(
            fit_holds(&document, "wind_north_m_s", 0.0),
            "{case}: {}",
            fit_parameter(&document, "wind_north_m_s")
        );
        assert!(document.get("wind_caveat").is_none(), "{case}: {document}");
        // Within the scan's reach no better answer is left past it, so none is said.
        assert_eq!(
            document["wind_past_scan"],
            Value::Null,
            "{case}: {document}"
        );
        // The fit's own known issues (ADR-414, M10.2b10). Every fit of a track carries the
        // track's wind (#1651) beside the impulse's interval (#1221). Flown in 12 m/s and told
        // calm air, the first pass favors a wrong low and the last pass keeps the other, so its
        // noise and bins are another answer's (#1654); the slower winds' fits, and a flight told
        // its wind, keep the answer the first pass favored.
        let own = listed_issues(&document, &["fit_issues"]);
        assert!(
            own.contains(&1221) && own.contains(&1651),
            "{case}: {own:?}"
        );
        if rail == "1.5" && matches!((flown, told), ("2" | "4" | "6" | "12", "0") | ("6", "6")) {
            assert_eq!(own.contains(&1654), flown == "12", "{case}: {own:?}");
        }
        // Within 0.5 m/s of the flight's wind. Off the short rail in 9 m/s the drift is greatest, so
        // a track tells that wind least (told calm air, its interval is about 6 m/s either side), and
        // the fit reads 8.53 m/s. From 10.5 to 11.5 m/s it is pulled to a slower wind
        // (`fit_from_calm_air_reads_a_wind_past_the_farthest_drift_slow`).
        let east = fit_parameter(&document, "wind_east_m_s")["value"]
            .as_f64()
            .unwrap();
        assert!((east - truth).abs() < 0.5, "{case}: {east}");
        if flown == "9" && told == "0" && rail == "1.5" {
            let out = streams(&[&args[..], &["--color", "never"]].concat()).out;
            assert!(!out.contains("Caveat. The fitted wind"), "{out}");
            assert!(!out.contains("issues/1646"), "{out}");
        }
    }
}

/// A known gap of that scan (ADR-494): the 54 mm design drifts farthest in about 9 m/s, so a wind
/// past it and one short of it give much the same drift. Flown in 11.5 m/s toward the east, within
/// the scan's reach and past the 8.9 m/s the intervals were tested to, and fitted from calm air, the
/// fit settles on a wind under two thirds of the flight's, with an interval that misses it and no
/// word of a second answer. Told a wind near the flight's, it finds the flight's. A change that
/// closes the gap fails here, and takes this test's place.
#[test]
fn fit_from_calm_air_reads_a_wind_past_the_farthest_drift_slow() {
    let design = repo_file("validation/designs/synthetic-54mm-three-fin.json");
    let folder = tempfile::tempdir().unwrap();
    let rail = ["--rail-length", "1.5"];
    let (log, mapping) = track_log(folder.path(), &design, "11.5", "270", &rail);
    for (told, found) in [("0", false), ("11.5", true)] {
        let args = [
            "fit",
            &log,
            &design,
            "--mapping",
            &mapping,
            "--rail-length",
            "1.5",
            "--wind",
            told,
            "--wind-from",
            "270",
        ];
        let document = json(&args, 0, "fit.schema.json");
        assert_eq!(document["converged"], true, "told {told} m/s: {document}");
        assert_eq!(document["wind_past_scan"], Value::Null, "{document}");
        let row = fit_parameter(&document, "wind_east_m_s");
        let east = row["value"].as_f64().unwrap();
        assert_eq!(fit_holds(&document, "wind_east_m_s", 11.5), found, "{row}");
        if found {
            assert!((east - 11.5).abs() < 0.5, "{row}");
        } else {
            assert!(east < 11.5 * 2.0 / 3.0, "{row}");
        }
    }
}

/// [Issue #1646], past the scan's reach. The 54 mm design flown in 12.5 or 13 m/s toward the
/// east and fitted from calm air: the search from calm air ends at less than half the flight's
/// wind, and the search from a low of the scan ends near that wind, past the 12 m/s the scan
/// reaches, where the fit doesn't take it ([ADR-382] §3).
///
/// **Which way it errs.** The fitted wind's interval doesn't hold the flight's wind. So the fit
/// says the answer it left ([ADR-382] §7): where it ended, that it fits the log better, and how
/// to fit again from it. Fitted again as the notice says, the fit ends within 0.5 m/s of the
/// flight's wind, marks it as past the winds its intervals were tested in, and has no second
/// answer left to say. The flights within the scan's reach say none either
/// ([`fit_finds_the_wind_a_track_was_flown_in_from_calm_air`]).
///
/// [Issue #1646]: https://github.com/nrdptel/fusionspace-eridanus/issues/1646
/// [ADR-382]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0382-the-fits-wind-scan-on-a-log-with-a-track.md
#[test]
fn fit_says_the_second_answer_it_leaves_past_the_wind_scans_reach() {
    let design = repo_file("validation/designs/synthetic-54mm-three-fin.json");
    // The wind flown toward the east, m/s; the speed the notice tells the fit to start from,
    // where the left search ended, rounded up to a tenth; and the two misfits, the left answer's
    // and the standing one's. The first flight is fitted again as its notice says.
    for (flown, said, misfits, again) in [
        ("12.5", "12.2", (20.3, 46.5), true),
        ("13", "12.7", (21.4, 59.5), false),
    ] {
        let folder = tempfile::tempdir().unwrap();
        let (log, mapping) = track_log(
            folder.path(),
            &design,
            flown,
            "270",
            &["--rail-length", "1.5"],
        );
        let fit = ["fit", &log, &design, "--mapping", &mapping];
        let args = [&fit[..], &["--rail-length", "1.5"]].concat();
        let document = json(&args, 0, "fit.schema.json");
        let truth: f64 = flown.parse().unwrap();
        let value = |of: &Value, key: &str| of[key].as_f64().unwrap();
        // The wrong answer stands: a wind of less than half the flight's, whose interval misses it.
        let east = fit_parameter(&document, "wind_east_m_s");
        assert!(value(east, "value") < 0.5 * truth, "{flown}: {east}");
        assert!(
            !fit_holds(&document, "wind_east_m_s", truth),
            "{flown}: {east}"
        );
        // And the fit says the answer it left, which is the flight's.
        let past = &document["wind_past_scan"];
        assert!(past.is_object(), "{flown}: {document}");
        assert!(
            (value(past, "wind_east_m_s") - truth).abs() < 0.5,
            "{flown}: {past}"
        );
        assert!(value(past, "wind_north_m_s").abs() < 0.5, "{flown}: {past}");
        let speed = value(past, "speed_m_s");
        assert!(speed > 12.0 && speed < truth, "{flown}: {past}");
        assert!(
            (value(past, "from_deg") - 270.0).abs() < 1.0,
            "{flown}: {past}"
        );
        // It fits better: less than half the standing answer's misfit.
        let (chi2, standing_chi2) = (value(past, "chi2"), value(past, "standing_chi2"));
        assert!((chi2 - misfits.0).abs() < 1.0, "{flown}: {past}");
        assert!((standing_chi2 - misfits.1).abs() < 2.0, "{flown}: {past}");
        assert!(chi2 < 0.5 * standing_chi2, "{flown}: {past}");
        let message = past["message"].as_str().unwrap();
        let on_the_command_line = format!("`--wind {said} --wind-from 270`");
        for sentence in [
            "The wind has a second answer, which the fit didn't take.",
            &format!("A search ended at a wind of {said} m/s ("),
            " mph) from 270°, past the 12 m/s (26.8 mph) the fit's scan of the wind reaches.",
            "fit again with that wind given.",
            "take the fitted wind, and the scales fitted with it, as unsettled.",
            &on_the_command_line,
        ] {
            assert!(message.contains(sentence), "{sentence:?} in {message}");
        }
        if !again {
            continue;
        }
        let out = streams(&[&args[..], &["--color", "never"]].concat()).out;
        // The notice is printed whole, as a caveat under the table, within 100 columns.
        let one_line = out.split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(
            one_line.contains(&format!("Caveat. {message}")),
            "{message:?} in\n{out}"
        );
        for line in out.lines() {
            assert!(line.chars().count() <= 100, "{line:?}");
        }
        // The guide quotes this run's caveat: to the digit on macOS on Apple silicon, where its
        // outputs were written, and elsewhere, an Intel Mac too, with any number standing for a
        // number (`xtask`'s `WRITING_PLATFORM` is the same rule).
        let guide = std::fs::read_to_string(repo_file("docs/fitting-a-flight.md")).unwrap();
        let quoted = format!("```text,wrap\nCaveat. {message}\n```\n");
        let numbers_masked = |text: &str| {
            let chars: Vec<char> = text.chars().collect();
            let digit = |k: usize| chars.get(k).is_some_and(char::is_ascii_digit);
            let mut masked = String::new();
            for (k, c) in chars.iter().enumerate() {
                let in_number = digit(k) || (*c == '.' && k > 0 && digit(k - 1) && digit(k + 1));
                if !in_number {
                    masked.push(*c);
                } else if !masked.ends_with('#') {
                    masked.push('#');
                }
            }
            masked
        };
        if cfg!(all(target_os = "macos", target_arch = "aarch64")) {
            assert!(guide.contains(&quoted), "the guide lacks\n{quoted}");
        } else {
            assert!(
                numbers_masked(&guide).contains(&numbers_masked(&quoted)),
                "the guide lacks, numbers aside,\n{quoted}"
            );
        }
        assert_eq!(
            numbers_masked("12.2 m/s (27.3 mph), 270°."),
            "# m/s (# mph), #°."
        );
        // Fitted again as the notice says.
        let told = [&args[..], &["--wind", said, "--wind-from", "270"]].concat();
        let document = json(&told, 0, "fit.schema.json");
        let east = fit_parameter(&document, "wind_east_m_s");
        assert!((value(east, "value") - truth).abs() < 0.5, "{east}");
        assert_eq!(east["outside_tested_range"], true, "{east}");
        assert_eq!(document["wind_past_scan"], Value::Null, "{document}");
        assert_eq!(document["converged"], true, "{document}");
    }
}

/// A fit bends its scales as far as it must to pass a log, so a log of another rocket's flight
/// can still be fitted: the 54 mm design passes the log of a dual-deploy rocket on a J350W with
/// half the drag and 60% of the impulse it states. No threshold calls that fit bad. Each value that
/// lies outside the range the intervals were tested over is marked, with the range. (This was the
/// level 1 rocket's log until ADR-494, whose force leaves that fit unsettled: its misfit has two
/// lows nearly as deep, at two winds.)
#[test]
fn fit_marks_a_value_outside_the_range_its_intervals_were_tested_over() {
    let folder = tempfile::tempdir().unwrap();
    let flown = repo_file("validation/fixtures/ork/loft-demo/demo-dual-deploy.ork");
    let (log, mapping) = compare_log_in(folder.path(), &flown, &["--motor", "J350W"], 1.0);
    let other = repo_file("validation/designs/synthetic-54mm-three-fin.json");
    let args = ["fit", &log, &other, "--mapping", &mapping];
    let document = json(&args, 0, "fit.schema.json");
    // It passes through the log, to about 2.1 m, though the design isn't the log's.
    assert!(document["rms_m"].as_f64().unwrap() < 2.5, "{document}");
    let drag = fit_parameter(&document, "drag_scale");
    let impulse = fit_parameter(&document, "impulse_scale");
    assert!(drag["value"].as_f64().unwrap() < 0.6, "{drag}");
    assert!(impulse["value"].as_f64().unwrap() < 0.7, "{impulse}");
    assert_eq!(drag["outside_tested_range"], true);
    assert_eq!(impulse["outside_tested_range"], true);
    let printed = |args: &[&str], said: &[&str]| {
        let out = streams(&[args, &["--color", "never"]].concat()).out;
        for said in said {
            assert!(out.contains(said), "{said:?} in\n{out}");
        }
        for line in out.lines() {
            assert!(line.chars().count() <= 100, "{line:?}");
        }
        // The rows a mark stands in, after the fitted value.
        out.lines()
            .filter(|line| line.contains(" †  "))
            .map(|line| line.trim_start().split("  ").next().unwrap().to_owned())
            .collect::<Vec<_>>()
    };
    let drag_said = "  † The drag scale lies outside 0.800 to 1.200, the range the intervals were \
                     tested over.\n";
    let impulse_said = "  † The impulse scale lies outside 0.940 to 1.060, the range the intervals \
                        were tested over.\n";
    let wind_said = "  † The wind is faster than 8.9 m/s (29 ft/s), the fastest the intervals were \
                     tested in.\n";
    let marked = printed(&args, &[drag_said, impulse_said, wind_said]);
    assert_eq!(
        marked,
        [
            "drag scale",
            "impulse scale",
            "burn time scale",
            "wind toward the east",
            "wind toward the north"
        ]
    );
    // The log's own rocket, told a motor of 1.5 times the impulse. The mark stands after each
    // fitted value it speaks of, and after no other.
    let bigger = [
        "fit",
        &log,
        &flown,
        "--motor",
        "J570W",
        "--mapping",
        &mapping,
    ];
    let document = json(&bigger, 0, "fit.schema.json");
    for (parameter, outside) in [
        ("drag_scale", false),
        ("impulse_scale", true),
        ("burn_time_scale", false),
        ("wind_east_m_s", true),
        ("wind_north_m_s", true),
        ("mass_scale", false),
    ] {
        let row = fit_parameter(&document, parameter);
        assert_eq!(row["outside_tested_range"], outside, "{row}");
    }
    let marked = printed(&bigger, &[impulse_said, wind_said]);
    assert_eq!(
        marked,
        [
            "impulse scale",
            "wind toward the east",
            "wind toward the north"
        ]
    );
    let log = repo_file("validation/fixtures/logs/compare/level-1-flown.csv");
    let mapping = repo_file("validation/fixtures/logs/compare/level-1.mapping.json");
    // The guide's own design on its own log: its impulse scale lies inside its range, and its
    // drag scale too, so nothing is marked.
    let own = repo_file("validation/fixtures/ork/guides/level-1.ork");
    let document = json(
        &["fit", &log, &own, "--mapping", &mapping],
        0,
        "fit.schema.json",
    );
    for row in document["parameters"].as_array().unwrap() {
        assert_eq!(row["outside_tested_range"], false, "{row}");
    }
}

/// What can't be fitted is refused with its reason and where to look: a log with no flight in
/// it, and a log no flight of the design passes through.
#[test]
fn fit_refuses_a_log_it_cant_fit() {
    let folder = tempfile::tempdir().unwrap();
    let design = repo_file("validation/designs/synthetic-54mm-three-fin.json");
    let (log, mapping) = compare_log(folder.path(), &design);
    // The rocket's own heights on a clock running at half speed: no drag, impulse or mass takes
    // twice as long to reach the same height.
    let slowed: String = std::fs::read_to_string(&log)
        .unwrap()
        .lines()
        .map(|line| match line.split_once(',') {
            Some((time, height)) if time != "Time" => {
                format!("{},{height}\n", 2.0 * time.parse::<f64>().unwrap())
            }
            _ => format!("{line}\n"),
        })
        .collect();
    let slow_log = folder
        .path()
        .join("slowed.csv")
        .to_string_lossy()
        .into_owned();
    std::fs::write(&slow_log, slowed).unwrap();
    let output = hpr(&["fit", &slow_log, &design, "--mapping", &mapping]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let error = text(&output.stderr);
    assert!(
        error.contains(
            "no flight of this design passes through the log: the best misses its heights by "
        ),
        "{error}"
    );
    assert!(
        error.contains("`hpr compare` with the same options"),
        "{error}"
    );
    assert!(output.stdout.is_empty(), "{output:?}");
    // A log that never leaves the pad.
    let mut flat = String::from("Time,Altitude\n");
    for step in 0..400 {
        flat.push_str(&format!("{},0\n", f64::from(step) * 0.05));
    }
    std::fs::write(&log, flat).unwrap();
    let output = hpr(&["fit", &log, &design, "--mapping", &mapping]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let error = text(&output.stderr);
    assert!(
        error.contains("the log can't be fitted: its apogee is withheld: "),
        "{error}"
    );
    assert!(error.contains("`hpr analyze` on the log"), "{error}");
}

/// M7.3f on a public flight, by the command a person would type: NDRT 2020's Featherweight Raven
/// log fitted by RocketPy's example of the rocket ([`ndrt_2020_log`]).
#[test]
fn fit_fits_a_public_flight() {
    let Some(log) = ndrt_2020_log() else {
        return;
    };
    let design = repo_file("validation/designs/rocketpy-ndrt-2020-nose-to-tail.json");
    let args = [
        "fit",
        log.as_str(),
        design.as_str(),
        "--config",
        "example",
        "--latitude",
        "41.7",
        "--longitude",
        "-86.2",
        "--elevation",
        "230",
        "--rail-length",
        "3.6",
    ];
    let document = json(&args, 0, "fit.schema.json");
    assert_eq!(document["logger"], "Featherweight Raven");
    assert_eq!(document["converged"], true);
    // Each of the three scales states an interval about its value, inside 0.4 to 1.6.
    for name in ["drag_scale", "impulse_scale", "mass_scale"] {
        let row = fit_parameter(&document, name);
        let value = row["value"].as_f64().unwrap();
        assert!(fit_holds(&document, name, value), "{row}");
        assert!((0.4..1.6).contains(&value), "{row}");
        assert!(row["standard_error"].as_f64().unwrap() > 0.0, "{row}");
    }
    // The drag this flight points to is below the design's: the same lean the committed report
    // of the public flights' fits holds for it in ERA5's air (`from-boost.json`: 0.71).
    let drag = fit_parameter(&document, "drag_scale");
    assert!(!fit_holds(&document, "drag_scale", 1.0), "{drag}");
    assert!(
        (drag["value"].as_f64().unwrap() - 0.71).abs() < 0.1,
        "{drag}"
    );
    assert_eq!(drag["caveat"]["below"], 75);
    // It lies below the 0.8 the intervals were tested down to, and is marked so. The wind and
    // the mass lie inside their ranges.
    assert_eq!(drag["outside_tested_range"], true, "{drag}");
    for name in ["wind_east_m_s", "wind_north_m_s", "mass_scale"] {
        let row = fit_parameter(&document, name);
        assert_eq!(row["outside_tested_range"], false, "{row}");
    }
    // The log's readings, each with where it came from.
    let read = &document["readings"];
    assert_eq!(read["apogee"]["source"], "barometer");
    assert_eq!(read["apogee"]["provenance"], "measured");
    assert_eq!(read["liftoff"]["provenance"], "measured");
    assert!((read["apogee"]["height_m"].as_f64().unwrap() - 1320.0).abs() < 5.0);
    // The fitted flight passes through the log, to about 1% of its heights' spread.
    assert!(
        document["misfit_share"].as_f64().unwrap() < 0.03,
        "{document}"
    );
    let fitted_apogee = document["fitted_apogee_m"].as_f64().unwrap();
    assert!((fitted_apogee - 1320.0).abs() < 15.0, "{fitted_apogee}");
    // The warnings of the flight it meets: the steep boattail's rule, the fins' edges and
    // junction, friction, the base rule, the motor's curve, the margin, the fitted wind's angle
    // off the rail and the top Mach number.
    let met: Vec<u64> = document["issues"]
        .as_array()
        .unwrap()
        .iter()
        .map(|issue| issue["issue"].as_u64().unwrap())
        .collect();
    assert_eq!(
        met,
        [
            73, 858, 69, 18, 667, 1264, 172, 1538, 2134, 2137, 1521, 1019
        ]
    );
    let out = streams(&[&args[..], &["--color", "never"]].concat()).out;
    assert!(
        out.contains(
            "ndrt_2020_flight_data.csv (Featherweight Raven), its simulation fitted to it"
        ),
        "{out}"
    );
    assert!(out.contains("  Caveat. The drag scale's 90% interval fails its test."));
    assert!(
        out.contains(
            "  † The drag scale lies outside 0.800 to 1.200, the range the intervals were tested \
             over.\n"
        ),
        "{out}"
    );
}

/// The numbers of the known issues a document lists under `at`, in its order.
fn listed_issues(document: &Value, at: &[&str]) -> Vec<u64> {
    let list = at.iter().fold(document, |value, key| &value[*key]);
    assert!(list.is_array(), "no list at {at:?}: {document}");
    list.as_array()
        .unwrap()
        .iter()
        .map(|issue| issue["issue"].as_u64().unwrap())
        .collect()
}

/// A copy of a two-column `Time,Altitude` log beside it, each altitude through `altitude`.
fn altered_log(log: &str, name: &str, altitude: impl Fn(f64) -> f64) -> String {
    let text = std::fs::read_to_string(log).unwrap();
    let mut lines = text.lines();
    let mut out = format!("{}\n", lines.next().unwrap());
    for line in lines {
        let (time, height) = line.split_once(',').unwrap();
        let height: f64 = height.parse().unwrap();
        out.push_str(&format!("{time},{}\n", altitude(height)));
    }
    let path = Path::new(log).with_file_name(name);
    std::fs::write(&path, out).unwrap();
    path.to_string_lossy().into_owned()
}

/// M10.2b10 (ADR-414, ADR-415): `hpr analyze` warns of the smoother's known issues its
/// smoothed apogee meets, each by number, in the text and in the JSON as the library gives
/// them. #725 and #981 are on every smoothed log, #958 on one whose barometer it fuses, and
/// #1041 on one whose air rests on its prior. #1752 joins them past its line of 4,600 m and
/// not under it. The speed's #1760 isn't the apogee's. A log not smoothed warns of none, and
/// two logs warn each under its own place.
#[test]
fn analyze_warns_of_the_smoothers_known_issues() {
    use hpr::hpr_flightdata::smoother::{GAIN_ISSUE_HEIGHT_M, SmootherIssue};

    let path = &repo_file(SYNTHETIC_LOG);
    let document = json(&["analyze", path], 0, "analyze.schema.json");
    assert_eq!(
        listed_issues(&document, &["smoother", "issues"]),
        [725, 958, 981, 1041]
    );
    let entries = document["smoother"]["issues"].as_array().unwrap();
    let met = [
        SmootherIssue::SyntheticNoise,
        SmootherIssue::BarometerNoiseShape,
        SmootherIssue::NoRealFlight,
        SmootherIssue::DaysAirPrior,
    ];
    assert_eq!(entries.len(), met.len());
    for (entry, issue) in entries.iter().zip(met) {
        assert_eq!(entry["issue"], issue.number());
        assert_eq!(entry["message"], issue.message());
        assert_eq!(entry["url"], issue.url());
    }
    // The text's error stream is those four and where the issues are, and nothing else.
    let shown = analyzed(&["analyze", path], &[725, 958, 981, 1041]);
    assert!(shown.contains("smoothed apogee"), "{shown}");
    assert!(!smoother_warnings(&["analyze", path], &[725, 958, 981, 1041]).contains("#1760"));

    // A flight's own log, its heights scaled to top out under the line and past it.
    let folder = tempfile::tempdir().unwrap();
    let design = repo_file("validation/designs/synthetic-54mm-three-fin.json");
    let (log, mapping) = compare_log(folder.path(), &design);
    for (factor, numbers) in [
        (2.9, &[725, 958, 981, 1041, 1950][..]),
        (3.1, &[725, 958, 981, 1041, 1752, 1950][..]),
    ] {
        let scaled = altered_log(&log, "scaled.csv", |height| factor * height);
        let args = ["analyze", scaled.as_str(), "--mapping", mapping.as_str()];
        let document = json(&args, 0, "analyze.schema.json");
        let top = document["smoother"]["apogee_height_m"].as_f64().unwrap();
        assert_eq!(top > GAIN_ISSUE_HEIGHT_M, factor > 3.0, "{factor}: {top}");
        assert_eq!(
            listed_issues(&document, &["smoother", "issues"]),
            numbers,
            "{factor}: {top}"
        );
        let warned = streams(&args).err;
        assert_eq!(
            warned.contains(&format!(
                "warning: smoother, {}\n",
                SmootherIssue::GainHigherUp.message()
            )),
            factor > 3.0,
            "{factor}: {warned}"
        );
    }

    // A log with no barometer isn't smoothed: no issue of the smoother's, and nothing warned.
    let unsmoothed = &repo_file("validation/fixtures/logs/ghost/invented-unix-clock.csv");
    let document = json(&["analyze", unsmoothed], 0, "analyze.schema.json");
    assert_eq!(document["smoother"]["status"], "withheld", "{document}");
    assert!(document["smoother"].get("issues").is_none(), "{document}");
    let printed = streams(&["analyze", unsmoothed]);
    assert!(!printed.err.contains("warning: "), "{}", printed.err);
    assert!(!printed.err.contains("help: issues: "), "{}", printed.err);

    // Two logs of one flight: each log's warnings under its own place, one line of help.
    let first = &repo_file(FIRST_BOARD);
    let second = &repo_file("validation/fixtures/logs/two-logs/second-board.csv");
    let together = json(
        &["analyze", first, second],
        0,
        "analyze-together.schema.json",
    );
    for log in together["logs"].as_array().unwrap() {
        // Tables read by their headers, which can't show their logger, with a charge the
        // barometer was de-weighted for (#1950).
        assert_eq!(
            listed_issues(log, &["smoother", "issues"]),
            [725, 958, 981, 1041, 1950]
        );
    }
    let warned = streams(&["analyze", first, second]).err;
    for place in ["log 1", "log 2"] {
        for issue in [
            SmootherIssue::SyntheticNoise,
            SmootherIssue::BarometerNoiseShape,
            SmootherIssue::NoRealFlight,
            SmootherIssue::DaysAirPrior,
            SmootherIssue::BlueRavenCharge,
        ] {
            let line = format!("warning: {place}, smoother, {}\n", issue.message());
            assert_eq!(warned.matches(&line).count(), 1, "{line}\n{warned}");
        }
    }
    assert_eq!(warned.matches("help: issues: ").count(), 1, "{warned}");
    assert!(warned.ends_with("issues/<number>\n"), "{warned}");
}

/// M10.2b10: `hpr compare` warns of issue #1262's two parts where each holds, and of the
/// smoother's issues that bear on the speeds its residuals take. A height read as a
/// barometer's carries the day's-air part, and a height climbed doesn't. A log in 3 m steps has
/// its liftoff read more loosely than the simulation's and carries the liftoffs' part, and a
/// noise-free log without steps doesn't.
#[test]
fn compare_warns_of_what_makes_it_look_closer() {
    use hpr::hpr_flightdata::smoother::SmootherIssue;
    use hpr::hpr_forensics::residuals::ComparisonIssue;

    let folder = tempfile::tempdir().unwrap();
    let design = repo_file("validation/designs/synthetic-54mm-three-fin.json");
    let (log, mapping) = compare_log(folder.path(), &design);
    let args = |log: &'_ str| -> Vec<String> {
        [
            "compare",
            log,
            design.as_str(),
            "--mapping",
            mapping.as_str(),
        ]
        .map(str::to_owned)
        .to_vec()
    };
    let run = |log: &str, more: &[&str]| {
        let args = args(log);
        let mut args: Vec<&str> = args.iter().map(String::as_str).collect();
        args.extend(more);
        json(&args, 0, "compare.schema.json")
    };
    let messages = |document: &Value| -> Vec<String> {
        document["comparison_issues"]
            .as_array()
            .unwrap()
            .iter()
            .map(|issue| {
                assert_eq!(issue["issue"], 1262);
                assert_eq!(issue["url"], ComparisonIssue::DaysAir.url());
                issue["message"].as_str().unwrap().to_owned()
            })
            .collect()
    };
    // The export's own heights, read as a barometer's: the day's-air part alone.
    let clean = run(&log, &[]);
    assert_eq!(messages(&clean), [ComparisonIssue::DaysAir.message()]);
    // The speeds are the smoother's, of a barometer alone: its tuning's synthetic noise, the
    // barometer's noise shape, its intervals' issue, the day's air on its prior, its speed's own,
    // and a charge's window on a table that can't show its logger (#1950).
    assert_eq!(
        listed_issues(&clean, &["speed_issues"]),
        [725, 958, 981, 1041, 1760, 1950]
    );
    // Read as a height climbed, neither part holds.
    let climbed = run(&log, &["--height-reads", "height-climbed"]);
    assert!(messages(&climbed).is_empty(), "{climbed}");
    assert_eq!(
        listed_issues(&climbed, &["speed_issues"]),
        [725, 958, 981, 1041, 1760, 1950]
    );
    // In 3 m steps the log's liftoff is read more loosely: the liftoffs' part, first.
    let stepped = altered_log(&log, "stepped.csv", |height| (height / 3.0).round() * 3.0);
    assert_eq!(
        messages(&run(&stepped, &[])),
        [
            ComparisonIssue::Liftoffs.message(),
            ComparisonIssue::DaysAir.message()
        ]
    );
    assert_eq!(
        messages(&run(&stepped, &["--height-reads", "height-climbed"])),
        [ComparisonIssue::Liftoffs.message()]
    );

    // The text gives each as a warning, what it is about first, before the simulated flight's.
    let stepped_args = args(&stepped);
    let stepped_args: Vec<&str> = stepped_args.iter().map(String::as_str).collect();
    let warned = streams(&stepped_args).err;
    // The log's readings' first, as the document lists them (pinned in
    // `compare_and_fit_warn_of_the_readings_they_print`).
    let of_readings: String = run(&stepped, &[])["reading_issues"]
        .as_array()
        .unwrap()
        .iter()
        .map(|issue| {
            format!(
                "warning: readings, {}\n",
                issue["message"].as_str().unwrap()
            )
        })
        .collect();
    assert!(!of_readings.is_empty());
    let wanted = [
        of_readings,
        format!(
            "warning: comparison, {}\n",
            ComparisonIssue::Liftoffs.message()
        ),
        format!(
            "warning: comparison, {}\n",
            ComparisonIssue::DaysAir.message()
        ),
        format!(
            "warning: smoother, {}\n",
            SmootherIssue::SyntheticNoise.message()
        ),
        format!(
            "warning: smoother, {}\n",
            SmootherIssue::BarometerNoiseShape.message()
        ),
        format!(
            "warning: smoother, {}\n",
            SmootherIssue::NoRealFlight.message()
        ),
        format!(
            "warning: smoother, {}\n",
            SmootherIssue::DaysAirPrior.message()
        ),
        format!(
            "warning: smoother, {}\n",
            SmootherIssue::SpeedAtApogee.message()
        ),
    ];
    assert!(warned.starts_with(&wanted.concat()), "{warned}");
    assert!(warned.contains("\nwarning: drag, issue #"), "{warned}");
    assert_eq!(warned.matches("help: issues: ").count(), 1, "{warned}");
}

/// M10.2b10: `hpr fit` warns of the fit's own known issues, each by number, in the text and in
/// the JSON as the library gives them. A log of height alone that states its impulse scale's
/// interval carries #1221 and not the track's #1651. Every fit carries #725, one whose height
/// is a barometer's #958, and one that misses the log's heights by 1 m RMS or more #1108 (M10.2b19).
#[test]
fn fit_warns_of_its_own_known_issues() {
    use hpr::fit::FitIssue;

    let folder = tempfile::tempdir().unwrap();
    let design = repo_file("validation/designs/synthetic-54mm-three-fin.json");
    let (log, mapping) = compare_log(folder.path(), &design);
    let args = [
        "fit",
        log.as_str(),
        design.as_str(),
        "--mapping",
        mapping.as_str(),
    ];
    let document = json(&args, 0, "fit.schema.json");
    assert_eq!(document["converged"], true, "{document}");
    assert!(
        !fit_parameter(&document, "impulse_scale")["interval_90"].is_null(),
        "{document}"
    );
    assert_eq!(
        listed_issues(&document, &["fit_issues"]),
        [725, 958, 1108, 1221]
    );
    let met = [
        FitIssue::SyntheticNoise,
        FitIssue::BarometerNoiseShape,
        FitIssue::LooseHeights,
        FitIssue::ImpulseInterval,
    ];
    for (entry, issue) in document["fit_issues"].as_array().unwrap().iter().zip(met) {
        assert_eq!(entry["message"], issue.message());
        assert_eq!(entry["url"], issue.url());
    }
    // The text gives them as warnings after the log's readings' and before the fitted flight's,
    // with one line of help.
    let warned = streams(&args).err;
    let of_readings: String = document["reading_issues"]
        .as_array()
        .unwrap()
        .iter()
        .map(|issue| {
            format!(
                "warning: readings, {}\n",
                issue["message"].as_str().unwrap()
            )
        })
        .collect();
    assert!(!of_readings.is_empty());
    let of_fit: String = met
        .iter()
        .map(|issue| format!("warning: fit, {}\n", issue.message()))
        .collect();
    assert!(
        warned.starts_with(&format!("{of_readings}{of_fit}warning: ")),
        "{warned}"
    );
    assert!(!warned.contains("#1651"), "{warned}");
    assert!(!warned.contains("#1817"), "{warned}");
    assert_eq!(warned.matches("help: issues: ").count(), 1, "{warned}");
}

/// `hpr compare` and `hpr fit` say that the flight their numbers are against is unstable under power, as
/// `hpr sim` does. They gave its apogee with nothing beside it, as if it were a prediction. The fins
/// of RocketPy's Valetudo cut to 0.65 of their span leave its least margin under power below zero, and
/// to 0.7, above. Each log is the design's own flight, so the fit goes through.
#[test]
fn compare_and_fit_say_their_flight_is_unstable_under_power() {
    let stock = std::fs::read_to_string(repo_file("validation/designs/rocketpy-valetudo.json"));
    let stock: Value = serde_json::from_str(&stock.unwrap()).unwrap();
    for (share, unstable) in [(0.65, true), (0.7, false)] {
        let folder = tempfile::tempdir().unwrap();
        let mut rocket = stock.clone();
        let parts = rocket["stages"][0]["components"][1]["children"].as_array_mut();
        let fins = parts
            .unwrap()
            .iter_mut()
            .find(|part| part["id"] == "fins-1")
            .unwrap();
        let span = &mut fins["part"]["fin_set"]["planform"]["span_m"];
        *span = json!(span.as_f64().unwrap() * share);
        let design = folder.path().join("cut-fins.json");
        std::fs::write(&design, rocket.to_string()).unwrap();
        let design = design.to_string_lossy().into_owned();
        let flown = json(&["sim", &design, "--offline"], 0, "sim.schema.json");
        let least = &flown["summary"]["min_powered_static_margin_cal"]["value"];
        assert_eq!(least.as_f64().unwrap() < 0.0, unstable, "{share}: {least}");
        let (log, mapping) = compare_log(folder.path(), &design);
        for (command, named) in [
            ("compare", "the simulated flight"),
            ("fit", "the fitted flight"),
        ] {
            let args: [&str; 5] = [command, &log, &design, "--mapping", &mapping];
            let schema = format!("{command}.schema.json");
            let document = json(&args, 0, &schema);
            let said: Vec<&Value> = document["warnings"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|warning| warning["at"] == named)
                .collect();
            assert_eq!(said.len(), usize::from(unstable), "{command}: {said:?}");
            let shown = streams(&args).err;
            assert_eq!(
                shown.contains(&format!("warning: {named}, the static margin falls to -0.")),
                unstable,
                "{command}: {shown}"
            );
            if let [warning] = said[..] {
                let message = warning["message"].as_str().unwrap();
                assert!(
                    message.ends_with("its apogee is not a prediction"),
                    "{message}"
                );
            }
        }
    }
}

/// `hpr fit`'s 90% intervals were tested on fits told the day's air. Given no temperature, it
/// flies the standard atmosphere's and says that the drag and impulse then lean; told one, it says
/// nothing of it. A pressure alone tells it no temperature.
#[test]
fn fit_says_when_no_temperature_was_given() {
    let folder = tempfile::tempdir().unwrap();
    let design = repo_file("validation/designs/synthetic-54mm-three-fin.json");
    let (log, mapping) = compare_log(folder.path(), &design);
    let noted = |more: &[&str]| {
        let mut args = vec!["fit", &log, &design, "--mapping", &mapping];
        args.extend(more);
        let document = json(&args, 0, "fit.schema.json");
        document["notes"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|note| note.as_str().unwrap().contains("no temperature was given"))
            .count()
    };
    assert_eq!(noted(&[]), 1);
    assert_eq!(noted(&["--pressure", "1000"]), 1);
    assert_eq!(noted(&["--wind", "6"]), 1);
    assert_eq!(noted(&["--temperature", "15"]), 0);
    // A launch time brings the archive's air with it, from the cache offline.
    let site = "--latitude 32.99 --longitude -106.97 --elevation 1400";
    let mut args = vec!["fit", &log, &design, "--mapping", &mapping, "--json"];
    args.extend(site.split(' '));
    args.extend(["--launch-time", "2025-06-21T15:30Z"]);
    let cache = open_meteo_cache(&[(32.99, -106.97, 1_750_519_800)]);
    let output = hpr_cached(&args, cache.path());
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let told = text(&output.stdout);
    assert!(!told.contains("no temperature was given"), "{told}");
}

/// The directions `NO_TEMPERATURE` gives (#2240): a log flown on a warm or a cold day and fitted
/// with no temperature reads the impulse low on the warm day and high on the cold one from a
/// barometer's heights, and the drag so from the heights climbed. A barometer scaled for the
/// standard atmosphere reads heights in air shifted by one temperature at the ratio of the
/// standard temperature to the day's, both at sea level.
#[test]
fn a_fit_given_no_temperature_leans_as_its_note_says() {
    let design = repo_file("validation/designs/synthetic-54mm-three-fin.json");
    for (day_c, sign) in [("35", -1.0), ("-5", 1.0)] {
        let air = ["--temperature", day_c];
        let ratio = 288.15 / (273.15 + day_c.parse::<f64>().unwrap());
        for (reads, gain, parameter) in [
            ("barometer", ratio, "impulse_scale"),
            ("height-climbed", 1.0, "drag_scale"),
        ] {
            let folder = tempfile::tempdir().unwrap();
            let (log, mapping) = compare_log_in(folder.path(), &design, &air, gain);
            let scale = |more: &[&str]| {
                let mut args = vec!["fit", &log, &design, "--mapping", &mapping];
                args.extend(["--height-reads", reads]);
                args.extend(more);
                let document = json(&args, 0, "fit.schema.json");
                let rows = document["parameters"].as_array().unwrap();
                let row = rows.iter().find(|row| row["parameter"] == parameter);
                let row = row.unwrap();
                let interval = &row["interval_90"];
                [&row["value"], &interval["low"], &interval["high"]].map(|v| v.as_f64().unwrap())
            };
            // Told the temperature, the fit lands within 0.025 of the flown scale, 1, which lies inside
            // its own 90% interval. The fit has the wind and the burn time free too, so it needn't land on
            // 1 itself: the most off is 0.021, on the warm day's barometer (ADR-494).
            let ([told, low, high], [untold, ..]) = (scale(&air), scale(&[]));
            assert!(
                (told - 1.0).abs() < 0.025 && low < 1.0 && 1.0 < high,
                "{reads} at {day_c}: told {told}, {low} to {high}"
            );
            assert!(
                sign * (untold - told) > 0.02,
                "{reads} at {day_c}: told {told}, not told {untold}"
            );
        }
    }
}

/// Issue #1726: `hpr fit` and `hpr compare` give the setup's warnings, as `hpr sim` does. A
/// site more than 100 km from where the `--weather` profile was measured is warned of at the
/// profile's file, and so is a flight that rises past the profile's top: the simulated flight
/// for a comparison, the fitted flight for a fit. A profile fetched for the site that reaches
/// past the flight warns of nothing.
#[test]
fn fit_and_compare_give_the_setups_warnings() {
    let scratch = tempfile::tempdir().unwrap();
    let written = scratch.path().join("profile.json");
    let written = written.to_str().unwrap();
    let recording = repo_file("crates/hpr-net/tests/fixtures/replay/open-meteo-historical.json");
    let fetched = hpr(&[
        "weather",
        "open-meteo",
        "--time",
        "2025-06-21T15:30Z",
        "--from",
        &recording,
        "--output",
        written,
    ]);
    assert_eq!(fetched.status.code(), Some(0));
    let design = repo_file("validation/designs/synthetic-54mm-three-fin.json");
    let (log, mapping) = compare_log(scratch.path(), &design);
    // The profile cut at its last level under 2,150 m above sea level, 750 m above the site:
    // about half the flight's apogee.
    let mut saved: Value =
        serde_json::from_str(&std::fs::read_to_string(written).unwrap()).unwrap();
    let levels = saved["levels"].as_array_mut().unwrap();
    levels.retain(|level| level["height_msl_m"].as_f64().unwrap() <= 2_150.0);
    assert!(levels.len() >= 2, "{levels:?}");
    let cut = scratch.path().join("cut.json");
    std::fs::write(&cut, saved.to_string()).unwrap();
    let cut = cut.to_str().unwrap();

    let run = |command: &str, profile: &str, latitude: &str, json: bool| {
        let mut args = vec![
            command,
            log.as_str(),
            design.as_str(),
            "--mapping",
            mapping.as_str(),
            "--weather",
            profile,
            "--latitude",
            latitude,
            "--longitude",
            "-106.97",
            "--elevation",
            "1400",
        ];
        if json {
            args.push("--json");
        }
        let output = hpr(&args);
        assert_eq!(output.status.code(), Some(0), "{args:?}: {output:?}");
        output
    };
    let warnings = |command: &str, profile: &str, latitude: &str| -> Vec<(String, String)> {
        let output = run(command, profile, latitude, true);
        let document: Value = serde_json::from_slice(&output.stdout).unwrap();
        validate(&format!("{command}.schema.json"), &document);
        // Every `--weather` flight warns that its profile's time is unchecked (#1263), once, at
        // the profile's file; the rest are this test's.
        let all = document["warnings"].as_array().unwrap();
        let unchecked = |w: &&Value| w["message"].as_str().unwrap().contains("issue #1263");
        assert_eq!(
            all.iter().filter(unchecked).count(),
            1,
            "{command}: {all:?}"
        );
        all.iter()
            .filter(|w| !unchecked(w))
            .map(|w| {
                (
                    w["at"].as_str().unwrap().to_owned(),
                    w["message"].as_str().unwrap().to_owned(),
                )
            })
            .collect()
    };
    // A comparison flies the profile's wind and air, so its flight passes the top of both: "the
    // weather profile's". A fit flies one fitted wind at every height, so only the air's table
    // ends under its flight.
    for (command, named, table) in [
        ("compare", "the simulated flight", "the weather profile's"),
        ("fit", "the fitted flight", "the air table's"),
    ] {
        // The whole profile, fetched for this site: nothing to warn of.
        let whole = warnings(command, written, "32.99");
        assert!(whole.is_empty(), "{command}: {whole:?}");
        // About 2° north of the profile's grid point: the distance, at the profile's file.
        let far = warnings(command, written, "34.99");
        let [(at, message)] = &far[..] else {
            panic!("{command}: {far:?}")
        };
        assert_eq!(at, "profile.json");
        assert!(
            message.contains("km from the site at 34.99°, -106.97°: more than 100 km away"),
            "{command}: {message}"
        );
        // The cut profile: the flight the numbers are against rose past its top.
        let past = warnings(command, cut, "32.99");
        let [(at, message)] = &past[..] else {
            panic!("{command}: {past:?}")
        };
        assert_eq!(at, "cut.json");
        assert!(
            message.starts_with(&format!("{named} rose to ")),
            "{command}: {message}"
        );
        assert!(
            message.contains(&format!("above {table} highest level")),
            "{command}: {message}"
        );
        // The text gives it as a warning at the file.
        let text = text(&run(command, cut, "32.99", false).stderr);
        assert!(
            text.contains(&format!("warning: cut.json, {named} rose to ")),
            "{command}: {text}"
        );
    }

    // The weather's issues on the flight the numbers are against (#595, #890): a comparison
    // flies the profile's wind table, and a fit one fitted wind, so never #890. The profile with
    // its humidity taken out, as ERA5's has none, flies its air dry, in both.
    let mut dry: Value = serde_json::from_str(&std::fs::read_to_string(written).unwrap()).unwrap();
    for level in dry["levels"].as_array_mut().unwrap() {
        assert!(
            level
                .as_object_mut()
                .unwrap()
                .remove("relative_humidity")
                .is_some()
        );
    }
    let dry_path = scratch.path().join("dry.json");
    std::fs::write(&dry_path, dry.to_string()).unwrap();
    let dry_path = dry_path.to_str().unwrap();
    let weathers = |command: &str, profile: &str| -> Vec<u64> {
        let document: Value =
            serde_json::from_slice(&run(command, profile, "32.99", true).stdout).unwrap();
        document["issues"]
            .as_array()
            .unwrap()
            .iter()
            .map(|issue| issue["issue"].as_u64().unwrap())
            .filter(|number| [595, 890].contains(number))
            .collect()
    };
    assert_eq!(weathers("compare", written), [890]);
    assert_eq!(weathers("fit", written), Vec::<u64>::new());
    assert_eq!(weathers("compare", dry_path), [595, 890]);
    assert_eq!(weathers("fit", dry_path), [595]);
    // The profile gives the day's temperature, so a fit in its air says none was missing.
    let fitted: Value = serde_json::from_slice(&run("fit", written, "32.99", true).stdout).unwrap();
    let notes = fitted["notes"].as_array().unwrap();
    assert!(
        !notes
            .iter()
            .any(|note| note.as_str().unwrap().contains("no temperature was given")),
        "{notes:?}"
    );
}

/// Whether a trust note names a range: "range safety officer" names a role, not a range.
fn names_a_range(note: &str) -> bool {
    note.replace("range safety officer", "").contains("range")
}

/// A mapped table of a 4 g climb off a 10 s pad to 392 m, a drogue at 25 m/s to 150 m and a
/// main at 6 m/s, every `dt` s, with a temperature in kelvin from `temperature` if it gives
/// one: the log's path and its mapping's.
fn canopy_log(
    folder: &Path,
    name: &str,
    dt: f64,
    temperature: Option<&dyn Fn(f64) -> f64>,
) -> (String, String) {
    const G: f64 = 9.806_65;
    let height = |t: f64| {
        let t = t - 10.0;
        let top = 40.0 * G;
        if t <= 0.0 {
            0.0
        } else if t < 2.0 {
            2.0 * G * t * t
        } else if t < 10.0 {
            let c = t - 2.0;
            8.0 * G + 8.0 * G * c - 0.5 * G * c * c
        } else {
            let fallen = t - 10.0;
            let opened = (top - 150.0) / 25.0;
            if fallen < opened {
                top - 25.0 * fallen
            } else {
                (150.0 - 6.0 * (fallen - opened)).max(0.0)
            }
        }
    };
    let mut log = String::from(if temperature.is_some() {
        "Time,Altitude,Temp\n"
    } else {
        "Time,Altitude\n"
    });
    let mut t = 0.0;
    while t <= 70.0 {
        match temperature {
            Some(value) => log.push_str(&format!("{t:.3},{:.4},{:.4}\n", height(t), value(t))),
            None => log.push_str(&format!("{t:.3},{:.4}\n", height(t))),
        }
        t += dt;
    }
    let mut columns = vec![
        json!({"name": "Time", "quantity": null, "unit": "s"}),
        json!({"name": "Altitude", "quantity": "altitude_above_ground", "unit": "m"}),
    ];
    if temperature.is_some() {
        columns.push(json!({"name": "Temp", "quantity": "temperature", "unit": "K"}));
    }
    let mapping = json!({
        "header_line": 1,
        "separator": ",",
        "decimal_comma": false,
        "clock": 0,
        "columns": columns,
    });
    let log_path = folder.join(format!("{name}.csv"));
    let mapping_path = folder.join(format!("{name}.json"));
    std::fs::write(&log_path, log).unwrap();
    std::fs::write(&mapping_path, mapping.to_string()).unwrap();
    (
        log_path.to_string_lossy().into_owned(),
        mapping_path.to_string_lossy().into_owned(),
    )
}

/// M10.2b11 (ADR-414, ADR-417): `hpr analyze` warns of the known issues its readings meet, each
/// by number, in the text and in the JSON as the library gives them, each with the readings it
/// bears on. A track too slow for the top speed's fit loses the top speed's issues with it. A
/// log with no reading warns of none, and two logs warn each under its own place.
#[test]
fn analyze_warns_of_the_readings_known_issues() {
    use hpr::hpr_flightdata::readings::{self, ReadingsIssue};
    use hpr::hpr_flightdata::{import, perfectflite};

    let path = &repo_file(SYNTHETIC_LOG);
    let log =
        perfectflite::read(&std::fs::read_to_string(root().join(SYNTHETIC_LOG)).unwrap()).unwrap();
    let read = readings::read(&log);
    let document = json(&["analyze", path], 0, "analyze.schema.json");
    // A log from launch on its logger's zero, a whole flight under two canopies, its barometer's
    // intervals stated (M10.2b19's #725, #958, #1052).
    assert_eq!(
        listed_issues(&document, &["reading_issues"]),
        [701, 725, 774, 779, 872, 958, 1052, 1056, 1062, 1070, 1281]
    );
    let met = read.issues();
    assert!(met.contains(&ReadingsIssue::ApogeeTimeNoise));
    assert!(!met.contains(&ReadingsIssue::TopSpeedNearTheCut));
    let entries = document["reading_issues"].as_array().unwrap();
    assert_eq!(entries.len(), met.len());
    for (entry, issue) in entries.iter().zip(&met) {
        assert_eq!(entry["issue"], issue.number());
        assert_eq!(entry["message"], issue.message());
        assert_eq!(entry["url"], issue.url());
        assert_eq!(
            entry["bears_on"],
            serde_json::to_value(read.parts_meeting(*issue)).unwrap(),
            "{issue:?}"
        );
        assert!(!entry["bears_on"].as_array().unwrap().is_empty());
    }
    // The text's error stream is those, each a warning of the readings, then the smoother's.
    let wanted: String = met
        .iter()
        .map(|issue| format!("warning: readings, {}\n", issue.message()))
        .collect();
    assert_eq!(
        streams(&["analyze", path]).err,
        wanted + &smoother_warnings(&["analyze", path], &[725, 958, 981, 1041])
    );

    // The same flight's shape every 0.05 s and every 0.2 s, mapped with its pad held.
    let folder = tempfile::tempdir().unwrap();
    let numbers = |dt: f64, name: &str| {
        let (log, mapping) = canopy_log(folder.path(), name, dt, None);
        let args = ["analyze", log.as_str(), "--mapping", mapping.as_str()];
        let document = json(&args, 0, "analyze.schema.json");
        let warned = streams(&args).err;
        for entry in document["reading_issues"].as_array().unwrap() {
            let line = format!(
                "warning: readings, {}\n",
                entry["message"].as_str().unwrap()
            );
            assert_eq!(warned.matches(&line).count(), 1, "{line}\n{warned}");
        }
        listed_issues(&document, &["reading_issues"])
    };
    assert_eq!(
        numbers(0.05, "fast"),
        [701, 725, 774, 779, 872, 958, 1052, 1056, 1062, 1070, 1281]
    );
    assert_eq!(
        numbers(0.2, "slow"),
        [701, 725, 774, 779, 958, 1052, 1056, 1062]
    );

    // A log with no height track read has no reading, and no issue of one.
    let unread = &repo_file("validation/fixtures/logs/ghost/invented-unix-clock.csv");
    let document = json(&["analyze", unread], 0, "analyze.schema.json");
    assert_eq!(document["apogee"]["status"], "withheld", "{document}");
    assert!(listed_issues(&document, &["reading_issues"]).is_empty());

    // Two logs of one flight: each log's warnings under its own place, as its own JSON lists.
    let (first, second) = (&repo_file(FIRST_BOARD), &repo_file(SECOND_BOARD));
    let together = json(
        &["analyze", first, second],
        0,
        "analyze-together.schema.json",
    );
    let warned = streams(&["analyze", first, second]).err;
    for (place, (log, board)) in together["logs"]
        .as_array()
        .unwrap()
        .iter()
        .zip([FIRST_BOARD, SECOND_BOARD])
        .enumerate()
    {
        let read =
            readings::read(&import::read(&std::fs::read(root().join(board)).unwrap()).unwrap());
        let numbers: Vec<u64> = read
            .issues()
            .iter()
            .map(|issue| u64::from(issue.number()))
            .collect();
        assert!(!numbers.is_empty());
        assert_eq!(listed_issues(log, &["reading_issues"]), numbers);
        for issue in read.issues() {
            let line = format!(
                "warning: log {}, readings, {}\n",
                place + 1,
                issue.message()
            );
            assert_eq!(warned.matches(&line).count(), 1, "{line}\n{warned}");
        }
    }
    assert_eq!(warned.matches("help: issues: ").count(), 1, "{warned}");
}

/// Issue #871: a log whose altimeter's own temperature moves more than 3 K from its pad value
/// before apogee, or faster than 1 K/s, gets a note beside its apogee, the row under it, that
/// names the change and links the research note; one that holds its temperature, or has none,
/// gets no note. The readings are the same with it or without.
#[test]
fn analyze_notes_an_altimeter_whose_temperature_moved() {
    let folder = tempfile::tempdir().unwrap();
    let run = |name: &str, temperature: Option<&dyn Fn(f64) -> f64>| {
        let (log, mapping) = canopy_log(folder.path(), name, 0.05, temperature);
        let args = ["analyze", log.as_str(), "--mapping", mapping.as_str()];
        (json(&args, 0, "analyze.schema.json"), streams(&args))
    };
    let (without, plain) = run("none", None);
    assert!(without["sensor_temperature"].is_null(), "{without}");
    assert!(!plain.err.contains("note: "), "{}", plain.err);
    let said_in = |text: &str| text.contains("taken as the altimeter's own");
    assert!(!said_in(&plain.out));

    // Liftoff at 10 s: a ramp of `rate` K/s that stops `most` K above the pad's 300 K.
    let ramp = |rate: f64, most: f64| move |t: f64| 300.0 + (rate * (t - 10.0).max(0.0)).min(most);
    let (held, quiet) = run("held", Some(&ramp(0.5, 3.0)));
    let sensor = &held["sensor_temperature"];
    assert_eq!(sensor["column"], "Temp");
    assert_eq!(sensor["pad_k"], 300.0);
    assert_eq!(sensor["largest_move_k"], 3.0);
    assert_eq!(sensor["past_the_lines"], false);
    assert!(sensor["note"].is_null(), "{sensor}");
    assert!(!quiet.err.contains("note: "), "{}", quiet.err);
    assert!(!said_in(&quiet.out), "{}", quiet.out);

    for (name, rate, most, said) in [
        (
            "moved",
            0.5,
            3.1,
            "moved +3.10 K from its pad value before apogee",
        ),
        ("fast", 1.2, 2.0, "changed by up to +1.20 K/s"),
    ] {
        let (document, printed) = run(name, Some(&ramp(rate, most)));
        let sensor = &document["sensor_temperature"];
        assert_eq!(sensor["past_the_lines"], true, "{sensor}");
        let note = sensor["note"].as_str().unwrap();
        assert!(note.contains(said), "{note}");
        assert!(note.contains("(`Temp`)"), "{note}");
        assert!(
            note.contains("docs/research/altimeter-bay-temperature.md"),
            "{note}"
        );
        // The note is the row under the apogee's, and no line of the diagnostics.
        let row = format!("{:<18}{note}\n", "");
        assert_eq!(printed.out.matches(&row).count(), 1, "{}", printed.out);
        let from_apogee = &printed.out[printed.out.find("\napogee ").unwrap() + 1..];
        let under = from_apogee.split('\n').nth(1).unwrap();
        assert_eq!(format!("{under}\n"), row, "{}", printed.out);
        assert!(!printed.err.contains("note: "), "{}", printed.err);
        // The readings are as they are without the temperature.
        for reading in ["apogee", "max_speed", "landing", "main_descent"] {
            assert_eq!(document[reading], without[reading], "{reading}");
        }
        assert_eq!(document["reading_issues"], without["reading_issues"]);
        // So is the text but for that row, after its head's lines about the file and its
        // channels.
        let after_head = |text: &str| text.split_once("\n\n").unwrap().1.to_owned();
        assert_eq!(
            after_head(&printed.out.replace(&row, "")),
            after_head(&plain.out)
        );
    }
}

/// M10.2b11: `hpr compare` and `hpr fit` warn of the known issues of the log's readings they
/// print, those `hpr analyze` lists for the same log on the parts each prints, and of no other
/// reading's. A comparison's rows hold no interval of the apogee's time, and the apogee height's
/// interval and the flight time's carry the intervals' issues; a fit states liftoff and the
/// apogee with their bounds alone, so none of those.
///
/// The log is of a rocket with a drogue and a main. Until ADR-494 it was the 54 mm design's, which
/// has no canopy: its fall read as two canopies, and on that record's force it reads as one.
#[test]
fn compare_and_fit_warn_of_the_readings_they_print() {
    use hpr::hpr_flightdata::readings::Part;
    use hpr::hpr_flightdata::timeline;

    let folder = tempfile::tempdir().unwrap();
    let design = repo_file("validation/fixtures/ork/loft-demo/demo-dual-deploy.ork");
    let motor = ["--motor", "J350W"];
    let (log, mapping) = compare_log_in(folder.path(), &design, &motor, 1.0);
    // The whole log's, as `hpr analyze` lists them (held to the library's in
    // `analyze_warns_of_the_readings_known_issues`).
    let analyzed = json(
        &["analyze", log.as_str(), "--mapping", mapping.as_str()],
        0,
        "analyze.schema.json",
    );
    // A flight past the transonic cut, so with no top speed, under a drogue and then a main.
    assert_eq!(analyzed["max_speed"]["status"], "withheld", "{analyzed}");
    assert_eq!(
        listed_issues(&analyzed, &["reading_issues"]),
        [701, 725, 774, 779, 958, 1052, 1056, 1062]
    );
    let check = |command: &str, schema: &str, parts: &[Part], numbers: &[u64]| {
        let names: Vec<Value> = parts
            .iter()
            .map(|part| serde_json::to_value(part).unwrap())
            .collect();
        // Each of the log's issues that bears on a part the surface prints, with those parts.
        let wanted: Vec<Value> = analyzed["reading_issues"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|issue| {
                let on: Vec<Value> = issue["bears_on"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .filter(|part| names.contains(part))
                    .cloned()
                    .collect();
                (!on.is_empty()).then(|| {
                    let mut issue = issue.clone();
                    issue["bears_on"] = Value::Array(on);
                    issue
                })
            })
            .collect();
        let args = [
            command,
            log.as_str(),
            design.as_str(),
            motor[0],
            motor[1],
            "--mapping",
            mapping.as_str(),
        ];
        let document = json(&args, 0, schema);
        assert_eq!(listed_issues(&document, &["reading_issues"]), numbers);
        assert_eq!(document["reading_issues"], Value::Array(wanted.clone()));
        let warned = streams(&args).err;
        let lines: String = wanted
            .iter()
            .map(|issue| {
                format!(
                    "warning: readings, {}\n",
                    issue["message"].as_str().unwrap()
                )
            })
            .collect();
        assert!(warned.starts_with(&lines), "{warned}");
        assert_eq!(warned.matches("warning: readings, ").count(), wanted.len());
        assert_eq!(warned.matches("help: issues: ").count(), 1, "{warned}");
    };
    check(
        "compare",
        "compare.schema.json",
        &timeline::READING_PARTS,
        &[701, 725, 774, 779, 958, 1052, 1062],
    );
    check(
        "fit",
        "fit.schema.json",
        &hpr::fit::READING_PARTS,
        &[701, 774],
    );
}

/// Issue #1220: an option the run knows changes no flight is warned of and left off the
/// scattered line, while the JSON's `dispersion` keeps it as given: the wind's two in air calm at
/// every height, the delay's on a motor with no timed delay or with nothing fired on it, and the
/// lag's with no device. The landing block names the part it covers when the stack can come
/// apart, and only then.
#[test]
fn mc_warns_of_and_leaves_out_a_scatter_that_changes_no_flight() {
    let guide = repo_file("validation/fixtures/ork/guides/level-1.ork");
    let scattered = |out: &str| {
        out.lines()
            .find_map(|line| line.strip_prefix("scattered, one standard deviation each: "))
            .map(str::to_owned)
    };
    let calm = "it changes no flight: the wind is calm at every height, and a calm wind scaled \
                or turned is still calm; give a wind that blows with --wind or --weather";
    let options = [
        "--runs",
        "3",
        "--seed",
        "1",
        "--wind-sd",
        "0.25",
        "--wind-from-sd",
        "15",
        "--delay-sd",
        "1",
        "--drag-sd",
        "0.05",
    ];
    let with = |extra: &[&'static str]| {
        let mut args = vec!["mc", guide.as_str()];
        args.extend(options);
        args.extend(extra);
        args
    };

    // Calm air, the default: the wind's options are idle, the file's timed delay is not.
    let text = streams(&with(&[]));
    assert_eq!(
        scattered(&text.out).as_deref(),
        Some("--drag-sd 0.05, --delay-sd 1"),
        "{}",
        text.out
    );
    for option in ["--wind-sd 0.25", "--wind-from-sd 15"] {
        let warning = format!("warning: {option}, {calm}");
        assert!(text.err.lines().any(|line| line == warning), "{}", text.err);
    }
    assert!(!text.err.contains("--delay-sd 1,"), "{}", text.err);
    assert!(!text.err.contains("no input is scattered"), "{}", text.err);
    let document = json(&with(&[]), 0, "mc.schema.json");
    assert_eq!(
        document["idle_options"],
        serde_json::json!(["--wind-sd", "--wind-from-sd"])
    );
    assert_eq!(document["dispersion"]["wind_sd_fraction"], 0.25);
    assert_eq!(document["dispersion"]["wind_from_sd_deg"], 15.0);
    assert_eq!(document["landing"]["separates"], false);

    // In a wind they act, and nothing is said of them.
    let text = streams(&with(&["--wind", "4"]));
    assert_eq!(
        scattered(&text.out).as_deref(),
        Some("--drag-sd 0.05, --delay-sd 1, --wind-sd 0.25, --wind-from-sd 15"),
        "{}",
        text.out
    );
    assert!(!text.err.contains(calm), "{}", text.err);
    let document = json(&with(&["--wind", "4"]), 0, "mc.schema.json");
    assert_eq!(document["idle_options"], serde_json::json!([]));

    // A plugged motor: its delay is idle too, and with the wind's, only the drag acts.
    let text = streams(&with(&["--motor", "H128", "--delay", "P"]));
    assert_eq!(
        scattered(&text.out).as_deref(),
        Some("--drag-sd 0.05"),
        "{}",
        text.out
    );
    let delay = "warning: --delay-sd 1, it changes no flight: no recovery device or separation \
                 fires on a motor's timed ejection delay";
    assert!(text.err.lines().any(|line| line == delay), "{}", text.err);
    // With nothing else, every flight is the nominal one, and the note says so.
    let text = streams(&[
        "mc",
        &guide,
        "--runs",
        "3",
        "--motor",
        "H128",
        "--delay",
        "P",
        "--delay-sd",
        "1",
        "--wind-sd",
        "0.25",
    ]);
    assert_eq!(scattered(&text.out), None, "{}", text.out);
    assert!(
        text.err
            .contains("note: no input is scattered, so every flight is the nominal one"),
        "{}",
        text.err
    );

    assert_eq!(
        json(
            &[
                "mc",
                &guide,
                "--runs",
                "3",
                "--motor",
                "H128",
                "--delay",
                "P",
                "--delay-sd",
                "1"
            ],
            0,
            "mc.schema.json"
        )["idle_options"],
        serde_json::json!(["--delay-sd"])
    );

    // A design with no recovery device: its motor's timed delay fires nothing, and no lag is
    // drawn, so both scatters are idle.
    let rod = repo_file("validation/fixtures/ork/rod-flights/rod-5-north.ork");
    let rod_args = [
        "mc",
        rod.as_str(),
        "--runs",
        "3",
        "--delay-sd",
        "1",
        "--deployment-lag-sd",
        "1",
        "--drag-sd",
        "0.05",
    ];
    let text = streams(&rod_args);
    assert_eq!(
        scattered(&text.out).as_deref(),
        Some("--drag-sd 0.05"),
        "{}",
        text.out
    );
    for warning in [
        "warning: --delay-sd 1, it changes no flight: no recovery device or separation fires on a \
         motor's timed ejection delay",
        "warning: --deployment-lag-sd 1, it changes no flight: no recovery device deploys, so no \
         lag is drawn",
    ] {
        assert!(text.err.lines().any(|line| line == warning), "{}", text.err);
    }
    let document = json(&rod_args, 0, "mc.schema.json");
    assert_eq!(
        document["idle_options"],
        serde_json::json!(["--delay-sd", "--deployment-lag-sd"])
    );
    assert_eq!(document["dispersion"]["deployment_lag_sd_s"], 1.0);
    assert_eq!(document["dispersion"]["delay_sd_s"], 1.0);

    // The landing block of a design whose stack comes apart names its part; the guide's doesn't.
    let heading =
        "where each flight's part that keeps the nose landed; the other parts are left out";
    assert!(!streams(&with(&[])).out.contains(heading));
    let folder = tempfile::tempdir().unwrap();
    let staged = folder.path().join("two-stage.ork");
    std::fs::write(&staged, two_stage_ork()).unwrap();
    let staged = staged.to_string_lossy().into_owned();
    let text = streams(&[
        "mc",
        &staged,
        "--runs",
        "3",
        "--wind",
        "3",
        "--wind-sd",
        "0.2",
    ]);
    let lines: Vec<&str> = text.out.lines().collect();
    let at = lines
        .iter()
        .position(|line| *line == heading)
        .unwrap_or_else(|| panic!("{}", text.out));
    assert!(
        lines[at + 1].starts_with("3 of 3 flights landed"),
        "{}",
        text.out
    );
    let document = json(&["mc", &staged, "--runs", "3"], 0, "mc.schema.json");
    assert_eq!(document["landing"]["separates"], true);
}
