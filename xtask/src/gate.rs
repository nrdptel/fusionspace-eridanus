//! Tests of the local gate, `scripts/gate.sh`, and of the wait for CI, `scripts/ci-wait.sh`
//! (ADR-455).
//!
//! The gate's default run leaves some checks to CI: the site, the Python suite, the examples, the
//! reports' checks and the slow tests. What could go wrong is a check that then runs nowhere, so
//! these tests hold both halves: CI runs each of them (the fit's slice is `fit`'s own test), and
//! the gate still runs what CI can't. The gate runs here in a scratch repository and the wait from
//! the checkout, with stand-ins for `cargo` and `gh`.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

#[cfg(unix)]
mod run;

fn root() -> PathBuf {
    // xtask's manifest folder is the workspace root's child.
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_path_buf()
}

fn read(path: &str) -> String {
    let path = root().join(path);
    fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("{}: {e}", path.display()))
        .replace("\r\n", "\n")
}

/// The slow tests that read `refs/`, so CI skips them: the gate must keep them.
const SLOW_BUT_READ_REFS: [&str; 4] = [
    "aero::tests::fixture_matches_the_curves_when_the_checkout_is_present",
    "weather::a_whole_gfs_file_writes_the_profile_of_its_cut",
    "the_whole_test_set_where_fetched",
    "geotiff_rasterio::whole_usgs_tile_reads_as_rasterio_reads_it",
];

/// The slow tests that hold committed pages and outputs, which the gate keeps by choice.
const SLOW_BUT_KEPT: [&str; 5] = [
    "site::digits::tests::one_more_digit_on_any_held_figure_of_the_committed_pages_fails",
    "cli::tests::the_cli_outputs_are_current",
    "cli::tests::every_table_hpr_prints_and_draws_is_read_and_passes",
    "guides::tests::every_number_a_guide_quotes_fails_when_its_report_moves",
    "spelling::tests::the_scope_has_no_findings",
];

/// nextest's settings, and the tests its `gate` profile leaves out, by their whole names.
fn left_out() -> (toml::Table, Vec<String>) {
    let settings: toml::Table = toml::from_str(&read(".config/nextest.toml")).unwrap();
    let filter = settings["profile"]["gate"]["default-filter"]
        .as_str()
        .unwrap();
    let inside = filter
        .trim()
        .strip_prefix("not (")
        .and_then(|rest| rest.strip_suffix(')'))
        .unwrap_or_else(|| panic!("the gate's filter is not one `not (...)`: {filter}"));
    // Every term is one test by its whole name: no pattern can widen the list unseen.
    let names = inside
        .split('|')
        .map(|term| {
            let name = term
                .trim()
                .strip_prefix("test(=")
                .and_then(|rest| rest.strip_suffix(')'))
                .unwrap_or_else(|| panic!("`{}` is not `test(=<name>)`", term.trim()));
            assert!(
                name.chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == ':'),
                "{name}"
            );
            name.to_owned()
        })
        .collect();
    (settings, names)
}

/// Every Rust source of the workspace, by its path from the root.
fn sources() -> BTreeMap<String, String> {
    fn walk(dir: &Path, root: &Path, into: &mut BTreeMap<String, String>) {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                if path.file_name().is_some_and(|n| n != "target") {
                    walk(&path, root, into);
                }
            } else if path.extension().is_some_and(|e| e == "rs") {
                let name = path.strip_prefix(root).unwrap().to_string_lossy();
                into.insert(
                    name.replace('\\', "/"),
                    fs::read_to_string(&path).unwrap().replace("\r\n", "\n"),
                );
            }
        }
    }
    let root = root();
    let mut found = BTreeMap::new();
    walk(&root.join("crates"), &root, &mut found);
    walk(&root.join("xtask"), &root, &mut found);
    found
}

/// The functions and constants a source file defines, each name with its bodies' lines (comments
/// left out). As rustfmt lays a file out, a function ends at the first closing brace on its `fn`
/// line's indent, and a constant at the first line that ends in a semicolon.
fn items(source: &str) -> BTreeMap<&str, String> {
    let mut found: BTreeMap<&str, String> = BTreeMap::new();
    let lines: Vec<&str> = source.lines().collect();
    for (at, line) in lines.iter().enumerate() {
        let mut bare = line.trim_start();
        let indent = &line[..line.len() - bare.len()];
        for word in ["pub(crate) ", "pub(super) ", "pub "] {
            bare = bare.strip_prefix(word).unwrap_or(bare);
        }
        let function = bare.strip_prefix("const ").unwrap_or(bare);
        let (rest, closing) = if let Some(rest) = function.strip_prefix("fn ") {
            (rest, Some(format!("{indent}}}")))
        } else if let Some(rest) = ["const ", "static "]
            .iter()
            .find_map(|word| bare.strip_prefix(word))
        {
            (rest, None)
        } else {
            continue;
        };
        let end = rest
            .find(|c: char| !c.is_ascii_alphanumeric() && c != '_')
            .unwrap_or(rest.len());
        let body = found.entry(&rest[..end]).or_default();
        for (n, line) in lines[at..].iter().enumerate() {
            if !line.trim_start().starts_with("//") {
                body.push_str(line);
                body.push('\n');
            }
            let ends = match &closing {
                // The closing brace, or a body written on the `fn` line.
                Some(closing) => line == closing || (n == 0 && line.ends_with('}')),
                None => line.ends_with(';'),
            };
            if ends {
                break;
            }
        }
    }
    found
}

/// The one file that defines the test `name` (`module::tests::name`; `file::name` for a test of a
/// crate whose `tests/` is one program; or a bare name for one whose `tests/` has a single file, ADR-459),
/// or what's wrong.
fn file_of<'a>(sources: &'a BTreeMap<String, String>, name: &str) -> Result<&'a str, String> {
    let parts: Vec<&str> = name.split("::").collect();
    let (function, modules) = parts.split_last().unwrap();
    let ends: Vec<String> = (1..=modules.len())
        .map(|n| format!("/src/{}.rs", modules[..n].join("/")))
        .chain([format!("/tests/{}.rs", modules.join("/"))])
        .collect();
    // A file `tests/main.rs` names is a module of it, and its tests' names begin with the file's.
    let own_program = |path: &str| {
        path.rsplit_once('/')
            .is_some_and(|(folder, _)| !sources.contains_key(&format!("{folder}/main.rs")))
    };
    let defined = format!("fn {function}() {{");
    let found: Vec<&str> = sources
        .iter()
        .filter(|(path, text)| {
            let here = if modules.is_empty() {
                path.contains("/tests/") && own_program(path)
            } else {
                ends.iter().any(|end| path.ends_with(end))
            };
            here && text.contains(&defined)
        })
        .map(|(path, _)| path.as_str())
        .collect();
    match found[..] {
        [one] => Ok(one),
        [] => Err(format!("no test is named {name}")),
        _ => Err(format!("{name} is in {found:?}")),
    }
}

/// What the test `name` reaches in its own file that says it reads `refs/`, or the public logs CI
/// fetches for its Linux jobs alone; `None` when nothing does. It follows the file's own functions
/// and constants, not another file's: a first sieve, beside a CI run's times (ADR-455).
fn reaches_refs(source: &str, name: &str) -> Option<String> {
    let items = items(source);
    let mut next = vec![name.rsplit("::").next().unwrap()];
    let mut seen = BTreeSet::new();
    while let Some(at) = next.pop() {
        let Some(body) = items.get(at) else {
            continue;
        };
        if !seen.insert(at) {
            continue;
        }
        for sign in ["refs/", "\"refs\"", "CHECKOUT", "HPR_ROCKETPY", "HPR_NDRT"] {
            if body.contains(sign) {
                return Some(format!("`{at}` has `{sign}`"));
            }
        }
        let words: BTreeSet<&str> = body
            .split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
            .collect();
        for named in items.keys() {
            // A constant by its name alone, which a call's bracket needn't follow.
            let constant = !named.contains(|c: char| c.is_ascii_lowercase());
            if body.contains(&format!("{named}(")) || (constant && words.contains(named)) {
                next.push(named);
            }
        }
    }
    None
}

/// Each test the gate leaves out is a test, and nothing in its file has it read `refs/`: CI has
/// none, so a test that needs it passes there without checking anything. The slow tests known to
/// read it are the control: the same sieve finds each of them, and none is left out.
#[test]
fn each_test_left_out_is_one_ci_can_run() {
    let (_, names) = left_out();
    let sources = sources();
    assert_eq!(
        names.iter().collect::<BTreeSet<_>>().len(),
        names.len(),
        "a test is listed twice"
    );
    for name in &names {
        let file = file_of(&sources, name).unwrap();
        assert_eq!(reaches_refs(&sources[file], name), None, "{name}, {file}");
    }
    let settings = read(".config/nextest.toml");
    // The last reaches it through a constant alone.
    let theme = "site::theme::tests::the_committed_theme_passes";
    for name in SLOW_BUT_READ_REFS.into_iter().chain([theme]) {
        let file = file_of(&sources, name).unwrap();
        assert!(reaches_refs(&sources[file], name).is_some(), "{name}");
    }
    for name in SLOW_BUT_READ_REFS.into_iter().chain(SLOW_BUT_KEPT) {
        file_of(&sources, name).unwrap();
        assert!(!names.iter().any(|n| n == name), "{name} is left out");
        assert!(settings.contains(name), "{name}: say why it stays");
    }
    assert!(file_of(&sources, "gate::no_such_test").is_err());
    // A name without its file's would match no test, and the slow one would be back in the gate.
    assert!(file_of(&sources, "fit_refuses_a_log_it_cant_fit").is_err());
}

/// The job `id` of `ci.yml`: from its own line to the next line indented two spaces or less.
fn job<'a>(ci: &'a str, id: &str) -> &'a str {
    let start = ci.find(&format!("\n  {id}:\n")).unwrap() + 1;
    let after = start + ci[start..].find('\n').unwrap() + 1;
    let mut at = after;
    for line in ci[after..].split_inclusive('\n') {
        let indent = line.len() - line.trim_start_matches(' ').len();
        if !line.trim().is_empty() && indent <= 2 {
            break;
        }
        at += line.len();
    }
    &ci[start..at]
}

/// CI runs every test, the slow ones too: its test runs name no profile and no filter, nothing in
/// the workflow sets one, and the profile they get, `default`, leaves nothing out. That their
/// parts cover every test once on each platform is `ci_budget`'s test.
#[test]
fn ci_runs_every_test_the_gate_leaves_out() {
    let (settings, names) = left_out();
    assert!(!names.is_empty());
    let default = settings["profile"]["default"].as_table().unwrap();
    assert_eq!(default.keys().collect::<Vec<_>>(), ["overrides"]);
    for rule in default["overrides"].as_array().unwrap() {
        assert!(rule.get("default-filter").is_none(), "{rule}");
    }
    let ci = read(".github/workflows/ci.yml");
    assert!(!ci.contains("NEXTEST_"), "a nextest variable is set");
    let runs: Vec<&str> = ci
        .lines()
        .map(str::trim)
        .filter(|l| !l.starts_with('#') && l.contains("cargo nextest"))
        .collect();
    assert_eq!(
        runs,
        [
            "- run: cargo nextest archive --workspace --all-features --locked --archive-file \
             ${{ runner.temp }}/tests.tar.zst",
            "- run: cargo nextest run --archive-file ${{ runner.temp }}/tests.tar.zst \
             --workspace-remap . --no-fail-fast --partition count:${{ matrix.part }}",
        ]
    );
    assert!(ci.contains("- run: cargo test --workspace --all-features --locked --doc\n"));
}

/// CI runs each step the gate's default run leaves out, on every pull request (but one that
/// changes research notes alone, for all but the site), and what it runs can fail it. `ci_layout`'s
/// tests hold `validate`'s checks and the fit's slice, which take a build another job makes.
#[test]
fn ci_runs_every_step_the_gate_leaves_out() {
    const PLATFORMS: &str =
        "os: [ubuntu-latest, ubuntu-24.04-arm, macos-latest, windows-latest, windows-11-arm]\n";
    let ci = read(".github/workflows/ci.yml");
    assert!(ci.contains("\non:\n  pull_request:\n  push:\n"));
    for (id, spread, commands) in [
        (
            "site-part",
            "part: [1, 2, 3, 4]\n",
            &["-- site --locked --widths ${{ matrix.part }}/4\n"][..],
        ),
        (
            "python",
            PLATFORMS,
            &[
                "run: scripts/python-tests.sh ${{ matrix.os == 'windows-11-arm' && '3.11 3.13' || '' }}\n",
            ],
        ),
        ("examples", PLATFORMS, &["-- examples --check --locked\n"]),
        (
            "reports",
            PLATFORMS,
            &[
                "-- validate --check\n",
                "-- tip-off-model --check\n",
                "-- asymmetries --check\n",
                "-- scoreboard --check --against HEAD^1\n",
            ],
        ),
    ] {
        let job = job(&ci, id);
        assert!(job.contains(spread), "{id}");
        for command in commands {
            assert!(job.contains(command), "{id}: {command}");
        }
        for unseen in ["continue-on-error", "exclude:", "\n    if:"] {
            assert!(!job.contains(unseen), "{id}: {unseen}");
        }
        for line in job.lines().filter(|l| l.contains("- if: ")) {
            let condition = line.trim().trim_start_matches("- if: ");
            assert!(
                condition.starts_with("env.RUN == 'true'") || condition == "matrix.part == 1",
                "{id}: {condition}"
            );
        }
    }
}

/// Each Python test that skips for want of a file under `refs/` is one `scripts/python-tests.sh
/// --refs` runs here, and there it fails without the file rather than skip. CI has the private
/// samples of the one nowhere, and the public log of the other on its Linux jobs alone.
#[test]
fn the_gate_runs_the_python_tests_ci_skips() {
    let script = read("scripts/python-tests.sh");
    let mut run: Vec<&str> = script
        .lines()
        .filter_map(|l| l.trim().strip_prefix("crates/hpr-py/tests/"))
        .collect();
    run.sort_unstable();
    assert!(script.contains("  export HPR_NEEDS_REFS=1\n"));

    let needs = "assert os.environ.get(\"HPR_NEEDS_REFS\") != \"1\"";
    let mut skips = Vec::new();
    for entry in fs::read_dir(root().join("crates/hpr-py/tests")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|e| e != "py") {
            continue;
        }
        let file = path.file_name().unwrap().to_string_lossy().into_owned();
        let text = fs::read_to_string(&path).unwrap().replace("\r\n", "\n");
        assert!(!text.contains("mark.skip"), "{file}: a skip this can't see");
        let functions: Vec<(&str, &str)> = text
            .split("\ndef ")
            .skip(1)
            .map(|body| (body.split('(').next().unwrap(), body))
            .collect();
        let skipping: Vec<&str> = functions
            .iter()
            .filter(|(_, body)| body.contains("pytest.skip("))
            .map(|(name, body)| {
                let fails = body.find(needs).unwrap_or_else(|| panic!("{file}: {name}"));
                assert!(fails < body.find("pytest.skip(").unwrap(), "{file}: {name}");
                *name
            })
            .collect();
        for (name, body) in &functions {
            let skips_here = skipping
                .iter()
                .any(|s| s == name || body.contains(&format!("{s}(")));
            if skips_here && name.starts_with("test_") {
                skips.push(format!("{file}::{name}"));
            }
        }
    }
    skips.sort_unstable();
    assert_eq!(skips.len(), 2, "{skips:?}");
    assert_eq!(run, skips);
    assert!(read(".github/workflows/ci.yml").contains("HPR_NDRT_2020_LOG="));
}
