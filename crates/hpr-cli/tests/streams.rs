//! Which stream each line goes to (`product/cli.md`, *Output*; issue #377): a command's result
//! alone on standard output, and every `warning:`, `note:` and `help:` line beside it on standard
//! error, so `hpr sim rocket.ork > flight.txt` writes the flight to the file and the warnings to
//! the terminal. One test for each command that prints such lines, run as a user runs the
//! binary, and one that `--json` is unchanged: one document on standard output, carrying the
//! warnings in its own fields, and nothing on standard error.

#![allow(
    clippy::disallowed_methods,
    clippy::disallowed_types,
    reason = "the tests run the binary and write its inputs; not the pure core"
)]
#![allow(
    clippy::unwrap_used,
    reason = "the helpers stop at the failure, as `#[test]` functions may (clippy.toml)"
)]

use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::bin;

/// The level 1 guide's rocket, which flies offline and prints `warning:`, `note:` and `help:`
/// lines.
const LEVEL_1: &str = "validation/fixtures/ork/guides/level-1.ork";
/// The prefixes a diagnostic line starts with.
const PREFIXES: [&str; 3] = ["warning: ", "note: ", "help: "];

/// The repository's root.
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// A file of the repository, by its path from the root.
fn repo_file(path: &str) -> String {
    root().join(path).to_string_lossy().into_owned()
}

/// `text` with its color codes, `ESC [ … m`, taken out.
fn plain(text: &str) -> String {
    let mut plain = String::new();
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        if c == '\u{1b}' {
            for c in chars.by_ref() {
                if c == 'm' {
                    break;
                }
            }
        } else {
            plain.push(c);
        }
    }
    plain
}

/// The prefix `line` starts with, its color aside, if it is a diagnostic.
fn prefix(line: &str) -> Option<&'static str> {
    let line = plain(line);
    PREFIXES.into_iter().find(|prefix| line.starts_with(prefix))
}

/// What one run printed.
struct Printed {
    /// Standard output.
    out: String,
    /// Standard error.
    err: String,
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

/// Runs `hpr` with `args`, offline with `cache` as its cache and no color variable set, expects
/// success, and returns both streams.
fn run_cached(args: &[&str], cache: &Path) -> Printed {
    let mut command = bin::hpr_command();
    command
        .args(no_spread(args))
        .env("HPR_CACHE_DIR", cache)
        .env("HPR_OFFLINE", "1");
    for variable in ["NO_COLOR", "FORCE_COLOR", "CLICOLOR_FORCE"] {
        command.env_remove(variable);
    }
    let output = command.output().unwrap();
    assert_eq!(output.status.code(), Some(0), "{args:?}: {output:?}");
    Printed {
        out: String::from_utf8(output.stdout).unwrap(),
        err: String::from_utf8(output.stderr).unwrap(),
    }
}

/// As [`run_cached`], with an empty cache.
fn run(args: &[&str]) -> Printed {
    let cache = tempfile::tempdir().unwrap();
    run_cached(args, cache.path())
}

/// Holds the split on what `args` printed, piped and with `--color always`: standard output has
/// a result and no `warning:`, `note:` or `help:` line; standard error has nothing else, and a
/// line of each prefix in `expected`. Returns the piped run's.
fn split(args: &[&str], cache: &Path, expected: &[&str]) -> Printed {
    let mut colored = args.to_vec();
    colored.extend(["--color", "always"]);
    let piped = run_cached(args, cache);
    for (printed, args) in [(&piped, args), (&run_cached(&colored, cache), &colored[..])] {
        assert!(!printed.out.trim().is_empty(), "{args:?}: no result");
        let on_stdout: Vec<&str> = printed
            .out
            .lines()
            .filter(|line| prefix(line).is_some())
            .collect();
        assert!(on_stdout.is_empty(), "{args:?}: {on_stdout:#?}");
        let others: Vec<&str> = printed
            .err
            .lines()
            .filter(|line| prefix(line).is_none())
            .collect();
        assert!(others.is_empty(), "{args:?}: {others:#?}");
        for wanted in expected {
            assert!(
                printed.err.lines().any(|line| prefix(line) == Some(wanted)),
                "{args:?}: no {wanted:?} line on standard error:\n{}",
                printed.err
            );
        }
    }
    piped
}

#[test]
fn sim_writes_its_diagnostics_to_stderr() {
    let cache = tempfile::tempdir().unwrap();
    let design = repo_file(LEVEL_1);
    let printed = split(&["sim", &design], cache.path(), &PREFIXES);
    assert!(printed.out.contains("\napogee "), "{}", printed.out);
    // The issue's count was seven lines, which once went to standard output; the help line
    // pointing at the Accuracy page has since become the trust note that ends the result. From
    // Mach 0.6 the flight meets #1290 too, past Mach 0.8 #1198, and one help line gives the
    // issues' address. Its fins add #858 (their edges) and #69 (their junction) at any speed,
    // and every flight on hpr's drag #913 (the base rule) and #1019 (the top Mach number). Its
    // parachute adds #741 (one drag coefficient at every speed), #756 (no airframe drag under
    // it) and #1038 (its opening shock), and its catalog motor #1264 (its curve flown as measured
    // at every air pressure). It has no rail button or launch lug, so #1201 (its rail exit taken
    // at its aft end). The motor's center of mass is taken at its mid-length, which one note says
    // (#2132). The Earth turns in its flight, so #1521 (its rate left out of the turning). Its
    // motor's delay fires the parachute, so #1813 (the delay timed from the curve's end); it
    // leaves the rail, so #2134 (a built rocket's center of gravity off its axis); and past Mach
    // 0.4 #2137 (the pitch damping). One note says its fins aren't checked for flutter.
    assert_eq!(printed.err.lines().count(), 24, "{}", printed.err);
    assert!(
        printed.out.contains("\nHow far to trust it. Simulated"),
        "{}",
        printed.out
    );
}

#[test]
fn mc_writes_its_diagnostics_to_stderr() {
    let cache = tempfile::tempdir().unwrap();
    let design = repo_file(LEVEL_1);
    let printed = split(
        &["mc", &design, "--runs", "3", "--seed", "1"],
        cache.path(),
        &PREFIXES,
    );
    assert!(
        printed.out.contains("3 simulated flights, seed 1: "),
        "{}",
        printed.out
    );
}

#[test]
fn motors_show_writes_its_warnings_to_stderr() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("odd.eng");
    // An invented motor whose delay list is unusual, as `cli.rs`'s two-motor file has.
    std::fs::write(
        &path,
        "T10 24 70 0-4 0.01 0.03 Test\n0.0 0.0\n0.5 20.0\n1.0 0.0\n;\n",
    )
    .unwrap();
    let path = path.to_string_lossy().into_owned();
    let cache = tempfile::tempdir().unwrap();
    let printed = split(&["motors", "show", &path], cache.path(), &["warning: "]);
    assert!(
        printed.out.starts_with("T10 (Test), from "),
        "{}",
        printed.out
    );
    assert!(
        printed
            .err
            .lines()
            .any(|line| line.starts_with("warning: in T10, delay 0 in \"0-4\" is ambiguous")),
        "{}",
        printed.err
    );
}

#[test]
fn motors_fetch_writes_its_hints_to_stderr() {
    use hpr::hpr_net::{Cache, Client, Mode, Replay, on_demand};
    let cache = tempfile::tempdir().unwrap();
    let replay = Replay::open(root().join("crates/hpr-net/tests/fixtures/replay")).unwrap();
    let online = Client::new(replay, Cache::new(cache.path()), Mode::Online);
    let now_s = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    // An invented motor the bundled catalog lacks, so the hint is the cache's.
    on_demand::find(&online, &on_demand::Wanted::named("Z20-INVENTED"), now_s).unwrap();
    let printed = split(
        &["motors", "fetch", "Z20-INVENTED"],
        cache.path(),
        &["help: "],
    );
    assert!(printed.out.starts_with("Z20-INVENTED ("), "{}", printed.out);
    assert!(
        printed
            .err
            .contains("help: kept in the cache: `hpr sim --motor Z20-INVENTED` flies it"),
        "{}",
        printed.err
    );
}

#[test]
fn convert_writes_a_motors_warnings_to_stderr() {
    let folder = tempfile::tempdir().unwrap();
    let rse = repo_file("crates/hpr-motor/data/thrustcurve/curves/5f4294d20002e90000000719.rse");
    let eng = folder.path().join("h.eng").to_string_lossy().into_owned();
    let cache = tempfile::tempdir().unwrap();
    let printed = split(&["convert", &rse, &eng], cache.path(), &["warning: "]);
    assert!(printed.out.starts_with("read   "), "{}", printed.out);
    assert!(printed.out.contains("\nwrote  h.eng: "), "{}", printed.out);
    assert!(printed.err.contains(" were left out: "), "{}", printed.err);
}

#[test]
fn convert_writes_a_designs_warnings_to_stderr() {
    let folder = tempfile::tempdir().unwrap();
    let path = |name: &str| folder.path().join(name).to_string_lossy().into_owned();
    let log = path("flight-1.csv");
    std::fs::write(&log, "time_s,altitude_m\n0,0\n").unwrap();
    let hprz = path("level-1.hprz");
    run(&["convert", &repo_file(LEVEL_1), &hprz, "--attach", &log]);
    // A .hpr has no place for the attachment, and says so.
    let hpr = path("level-1.hpr");
    let cache = tempfile::tempdir().unwrap();
    let printed = split(&["convert", &hprz, &hpr], cache.path(), &["warning: "]);
    assert!(
        printed
            .out
            .starts_with("read   level-1.hprz\nwrote  level-1.hpr: "),
        "{}",
        printed.out
    );
    assert!(
        printed.err.starts_with("warning: in flight-1.csv, "),
        "{}",
        printed.err
    );
}

#[test]
fn analyze_writes_a_logs_notes_to_stderr() {
    let folder = tempfile::tempdir().unwrap();
    let log = std::fs::read_to_string(root().join("validation/fixtures/logs/synthetic-pnut.pf2"))
        .unwrap();
    assert_eq!(log.matches("NumSamps: 984").count(), 1);
    let path = folder.path().join("short.pf2");
    std::fs::write(&path, log.replace("NumSamps: 984", "NumSamps: 1")).unwrap();
    let path = path.to_string_lossy().into_owned();
    let cache = tempfile::tempdir().unwrap();
    let printed = split(&["analyze", &path], cache.path(), &["note: "]);
    assert!(
        printed.out.starts_with("short.pf2: PerfectFlite Pnut"),
        "{}",
        printed.out
    );
    // The note, then the warnings of the known issues this log's readings meet, then of those
    // its barometer's smoothed apogee meets, as the same run's JSON lists them.
    use hpr::hpr_flightdata::{perfectflite, readings};
    let met = readings::read(&perfectflite::read(&log).unwrap()).issues();
    assert!(met.len() > 1);
    let of_readings: String = met
        .iter()
        .map(|issue| format!("warning: readings, {}\n", issue.message()))
        .collect();
    let document: Value =
        serde_json::from_str(&run_cached(&["analyze", &path, "--json"], cache.path()).out).unwrap();
    let smoothed = document["smoother"]["issues"].as_array().unwrap();
    let numbers: Vec<u64> = smoothed
        .iter()
        .map(|issue| issue["issue"].as_u64().unwrap())
        .collect();
    // The Pnut's from launch, its pad under 2 s (#876), its barometer fused (#958).
    assert_eq!(numbers, [725, 876, 958, 981, 1041]);
    let of_smoother: String = smoothed
        .iter()
        .map(|issue| {
            format!(
                "warning: smoother, {}\n",
                issue["message"].as_str().unwrap()
            )
        })
        .collect();
    assert_eq!(
        printed.err,
        format!(
            "note: the file states 1 samples and holds 984\n{of_readings}{of_smoother}help: \
             issues: https://github.com/nrdptel/fusionspace-eridanus/issues/<number>\n"
        )
    );
}

/// `--json` is unchanged: standard output is one JSON document, which carries the notes,
/// warnings, flags and issues in its own fields, and standard error stays empty, with color
/// asked for or not. The text run's `warning:` and `note:` lines say what those fields do, one
/// line each, in their order.
#[test]
fn json_output_is_one_document_carrying_the_warnings() {
    let cache = tempfile::tempdir().unwrap();
    let design = repo_file(LEVEL_1);
    let text = split(&["sim", &design], cache.path(), &PREFIXES);
    for color in [&[][..], &["--color", "always"][..]] {
        let mut args = vec!["sim", design.as_str(), "--json"];
        args.extend(color);
        let printed = run_cached(&args, cache.path());
        assert!(printed.err.is_empty(), "{args:?}: {}", printed.err);
        // `from_str` refuses anything after the document but white space.
        let document: Value = serde_json::from_str(&printed.out).unwrap();
        let schema: Value = serde_json::from_str(
            &std::fs::read_to_string(root().join("schema/cli/sim.schema.json")).unwrap(),
        )
        .unwrap();
        assert!(
            jsonschema::validator_for(&schema)
                .unwrap()
                .is_valid(&document),
            "{document:#}"
        );
        let mut said: Vec<String> = Vec::new();
        for note in document["notes"].as_array().unwrap() {
            said.push(format!("note: {}", note.as_str().unwrap()));
        }
        for warning in document["warnings"].as_array().unwrap() {
            said.push(format!(
                "warning: {}, {}",
                warning["at"].as_str().unwrap(),
                warning["message"].as_str().unwrap()
            ));
        }
        // The JSON keeps each issue's address in its message; the text leaves it to one help
        // line.
        for issue in document["issues"].as_array().unwrap() {
            let url = issue["url"].as_str().unwrap();
            let message = issue["message"].as_str().unwrap();
            said.push(format!(
                "warning: {}, {}",
                issue["kind"].as_str().unwrap(),
                message.strip_suffix(&format!(" ({url})")).unwrap()
            ));
        }
        assert!(!said.is_empty(), "{document:#}");
        let lines: Vec<&str> = text
            .err
            .lines()
            .filter(|line| !line.starts_with("help: "))
            .collect();
        assert_eq!(lines, said, "{document:#}");
    }
}

/// What the hostile names below carry: a color change, the issue's own example; a screen clear;
/// a window title set and ended by a bell; the one-character CSI (U+009B) some terminals act on;
/// and a carriage return.
const HOSTILE: &str = "\u{1b}[31m\u{1b}[2J\u{1b}]0;t\u{7}\u{9b}31m\r";

/// The control characters in `text` but a line break or a tab, escape among them.
fn controls(text: &str) -> Vec<char> {
    text.chars()
        .filter(|&c| c.is_control() && c != '\n' && c != '\t')
        .collect()
}

/// Issue #989: a file's own text, such as a design's or a channel's name, is shown with its
/// control characters as `?` or escaped, never written to the terminal, by each command that
/// quotes it, on standard output and standard error. Piped, no control character but a line
/// break or a tab is printed, no escape at all; with `--color always`, taking the color codes
/// out leaves the piped run's text exactly, so every escape left was one of the tool's own.
#[test]
fn a_files_control_characters_never_reach_the_terminal() {
    let folder = tempfile::tempdir().unwrap();
    let path = |name: &str| folder.path().join(name).to_string_lossy().into_owned();
    let design = path("level-1.hpr");
    run(&["convert", &repo_file(LEVEL_1), &design]);
    let mut document: Value =
        serde_json::from_str(&std::fs::read_to_string(&design).unwrap()).unwrap();
    /// Appends [`HOSTILE`] to every `name` in `value`.
    fn spoil(value: &mut Value) -> usize {
        match value {
            Value::Object(map) => {
                let mut count = 0;
                for (key, value) in map.iter_mut() {
                    if let (true, Value::String(name)) = (key == "name", &mut *value) {
                        name.push_str(HOSTILE);
                        count += 1;
                    } else {
                        count += spoil(value);
                    }
                }
                count
            }
            Value::Array(values) => values.iter_mut().map(spoil).sum(),
            _ => 0,
        }
    }
    assert!(spoil(&mut document) > 5);
    let hostile = path("hostile.hpr");
    std::fs::write(&hostile, serde_json::to_string(&document).unwrap()).unwrap();
    let log = path("hostile.csv");
    std::fs::write(
        &log,
        format!("time_s,altitude_m,spare{HOSTILE}\n0,0,1\n0.1,1,2\n0.2,3,3\n"),
    )
    .unwrap();
    let converted = path("converted.hpr");
    let cache = tempfile::tempdir().unwrap();
    for args in [
        &["sim", &hostile][..],
        &["mc", &hostile, "--runs", "2", "--seed", "1"],
        &["convert", &hostile, &converted],
        &["analyze", &log],
    ] {
        let piped = run_cached(args, cache.path());
        for (stream, text) in [("stdout", &piped.out), ("stderr", &piped.err)] {
            let found = controls(text);
            assert!(found.is_empty(), "{args:?} {stream}: {found:?}\n{text}");
        }
        // The names are printed, not left out: the clear's `[2J` is still there, after its
        // escape shown as `?` or as Rust escapes it, `\u{1b}`.
        assert!(
            piped.out.contains("?[2J") || piped.out.contains("\\u{1b}[2J"),
            "{args:?}: {}",
            piped.out
        );
        let mut colored = args.to_vec();
        colored.extend(["--color", "always"]);
        let colored = run_cached(&colored, cache.path());
        assert!(colored.out.contains('\u{1b}'), "{args:?}: no color");
        for (stream, text, piped) in [
            ("stdout", &colored.out, &piped.out),
            ("stderr", &colored.err, &piped.err),
        ] {
            assert_eq!(&plain(text), piped, "{args:?} {stream}, colored");
            let found: Vec<char> = controls(text)
                .into_iter()
                .filter(|&c| c != '\u{1b}')
                .collect();
            assert!(
                found.is_empty(),
                "{args:?} {stream}, colored: {found:?}\n{text}"
            );
        }
    }
}
