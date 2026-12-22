//! `scripts/gate.sh` and `scripts/ci-wait.sh`, run for real on stand-ins.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::Command;

use super::root;
use crate::ci_budget::tests::scratch_git;

/// A `cargo` that writes down what it was asked and fails on a command holding `$FAIL_ON`.
const CARGO: &str = r#"#!/usr/bin/env bash
if [ "$1 $2" = "nextest --version" ]; then [ -z "${NO_NEXTEST:-}" ]; exit; fi
echo "cargo $*" >> "$ASKED"
printf '%s\n' "${PRINTS:-}"
[ -n "${FAIL_ON:-}" ] && [[ "$*" == *"$FAIL_ON"* ]] && { echo "error: stand-in"; exit 1; }
exit 0
"#;

/// Another of the gate's scripts, which writes down that it ran.
const SCRIPT: &str = "#!/usr/bin/env bash\necho \"$(basename \"$0\") $*\" >> \"$ASKED\"\n";

/// The gate's default steps.
const DEFAULT: &str = "fmt deny evidence clippy doc wasm quick test";

/// The gate's test runs, up to the filter.
const NEXTEST: &str =
    "cargo nextest run --workspace --all-features --locked --no-fail-fast --profile gate";

/// Variables of the caller's that would change what a run does.
const KNOBS: [&str; 13] = [
    "CI_WAIT_ALL",
    "GATE_EGO",
    "GATE_PAGES",
    "GATE_PYTHON",
    "GATE_PYTHON_REFS",
    "GATE_REFS",
    "GATE_SITE",
    "GATE_TAIL",
    "GATE_VALIDATE",
    "GIT_COMMON_DIR",
    "GIT_DIR",
    "GIT_INDEX_FILE",
    "GIT_WORK_TREE",
];

fn program(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
}

/// `script` run by bash with `bin` first on the path and none of the caller's knobs.
fn bash(script: &Path, bin: &Path) -> Command {
    let mut run = Command::new("bash");
    run.arg(script);
    for knob in KNOBS {
        run.env_remove(knob);
    }
    let path = std::env::var("PATH").unwrap();
    run.env("PATH", format!("{}:{path}", bin.display()));
    run
}

/// What one run of the gate did.
struct Ran {
    code: Option<i32>,
    said: String,
    asked: String,
    history: Vec<String>,
}

impl Ran {
    /// The steps a passing run took, as its verdict lists them.
    fn steps(&self) -> &str {
        let verdict = self.said.lines().last().unwrap_or_default();
        verdict
            .strip_prefix("GATE PASSED in ")
            .and_then(|rest| rest.split_once("s ("))
            .and_then(|(_, steps)| steps.strip_suffix(')'))
            .unwrap_or_else(|| panic!("no pass: {}", self.said))
    }
}

/// Runs the gate in a repository of its own whose branch changes `changed` against `origin/main`,
/// with the folders `refs` made under `refs/` (never committed), `args` named and `env` set.
fn gate(changed: &[&str], refs: &[&str], args: &[&str], env: &[(&str, &str)]) -> Ran {
    let dir = tempfile::tempdir().unwrap();
    let (at, bin) = (dir.path().join("repo"), dir.path().join("bin"));
    program(
        &at.join("scripts/gate.sh"),
        &fs::read_to_string(root().join("scripts/gate.sh")).unwrap(),
    );
    program(&at.join("scripts/lanes.sh"), SCRIPT);
    program(&at.join("scripts/python-tests.sh"), SCRIPT);
    program(&bin.join("cargo"), CARGO);
    fs::create_dir_all(at.join(".config")).unwrap();
    fs::copy(
        root().join(".config/nextest.toml"),
        at.join(".config/nextest.toml"),
    )
    .unwrap();
    fs::write(at.join(".gitignore"), "/refs/\n/target/\n").unwrap();
    scratch_git(&at, &["init", "-q", "-b", "main"]);
    scratch_git(&at, &["add", "-A"]);
    scratch_git(&at, &["commit", "-q", "-m", "main"]);
    scratch_git(&at, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    for path in changed {
        let path = at.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, "changed\n").unwrap();
    }
    scratch_git(&at, &["add", "-A"]);
    scratch_git(&at, &["commit", "-q", "-m", "change", "--allow-empty"]);
    for path in refs {
        fs::create_dir_all(at.join("refs").join(path)).unwrap();
    }
    let (asked, history) = (dir.path().join("asked"), dir.path().join("history"));
    let out = bash(&at.join("scripts/gate.sh"), &bin)
        .args(args)
        .env("ASKED", &asked)
        .env("HPR_GATE_HISTORY", &history)
        .envs(env.iter().copied())
        .output()
        .unwrap();
    Ran {
        code: out.status.code(),
        said: String::from_utf8(out.stdout).unwrap(),
        asked: fs::read_to_string(asked).unwrap_or_default(),
        // A run that named no step writes none.
        history: fs::read_to_string(history)
            .map(|row| row.trim_end().split('\t').map(str::to_owned).collect())
            .unwrap_or_default(),
    }
}

/// What each kind of change brings into the default run. The site, the Python suite, the examples
/// and the reports' checks never are, and a run without them is a full one.
#[test]
fn a_change_brings_in_what_ci_cant_check() {
    const SAMPLES: &str = "hpr-sim-fixtures";
    let pages = DEFAULT.replace("fmt", "fmt pages");
    let python = format!("{DEFAULT} python-refs");
    for (changed, refs, steps) in [
        ("crates/hpr-core/src/lib.rs", "", DEFAULT.to_owned()),
        ("docs/a.md", "", pages),
        // xtask's own tests, in `quick`, hold the theme to the design system's checkout.
        ("theme/hpr.css", "", DEFAULT.to_owned()),
        ("crates/hpr-aero/src/lib.rs", "x", format!("{DEFAULT} refs")),
        // Physics, with no refs/ to check it against: said, below.
        ("crates/hpr-aero/src/drag.rs", "", DEFAULT.to_owned()),
        ("crates/hpr-py/src/lib.rs", SAMPLES, python.clone()),
        ("crates/hpr-core/src/units.rs", SAMPLES, python.clone()),
        ("validation/log-held-mappings.json", SAMPLES, python.clone()),
        ("xtask/src/logs/held.rs", SAMPLES, python.clone()),
        ("Cargo.lock", SAMPLES, python),
        (
            "crates/hpr-analysis/src/optimize/ego.rs",
            "",
            format!("{DEFAULT} ego"),
        ),
    ] {
        let refs: &[&str] = if refs.is_empty() { &[] } else { &[refs] };
        let ran = gate(&[changed], refs, &[], &[]);
        assert_eq!(ran.code, Some(0), "{changed}: {}", ran.said);
        assert_eq!(ran.steps(), steps, "{changed}");
        assert_eq!(ran.history[3..5], ["1", "PASS"], "{changed}: a full run");
        assert!(
            ran.said
                .contains("LEFT TO CI: site validate python examples slow "),
            "{changed}: {}",
            ran.said
        );
        for left in [
            "-- site --locked",
            "-- examples",
            "-- validate",
            "python-tests.sh \n",
            "not default()",
        ] {
            assert!(
                !ran.asked.contains(left),
                "{changed}: {left}: {}",
                ran.asked
            );
        }
        if changed.ends_with("drag.rs") {
            assert!(ran.said.contains("SKIP refs: "), "{}", ran.said);
        }
    }
    // A run that names every default step is a full one too, so it takes the page checks.
    let named: Vec<&str> = DEFAULT.split(' ').collect();
    let ran = gate(&["docs/a.md"], &[], &named, &[]);
    assert_eq!(ran.steps(), DEFAULT.replace("fmt", "fmt pages"));
    assert_eq!(ran.history[3], "1");
    let ran = gate(&["docs/a.md"], &[], &["clippy", "test"], &[]);
    assert_eq!(ran.steps(), "clippy quick test");

    // A physics change in the Python package too: the refs step has those tests as a lane.
    let both = ["crates/hpr-aero/src/lib.rs", "crates/hpr-py/src/lib.rs"];
    let ran = gate(&both, &["hpr-sim-fixtures"], &[], &[]);
    assert_eq!(ran.steps(), format!("{DEFAULT} refs"));
    let lanes = ran
        .asked
        .lines()
        .find(|l| l.starts_with("lanes.sh"))
        .unwrap();
    assert!(lanes.ends_with("scripts/python-tests.sh --refs"), "{lanes}");
}

/// The two test steps run the profile's tests between them, each package's in one of the two, and
/// `slow` runs only what the profile leaves out. Naming `test` or `docs` still runs xtask's.
#[test]
fn the_test_steps_share_every_test() {
    let ran = gate(&[], &[], &["clippy", "test"], &[]);
    assert_eq!(ran.steps(), "clippy quick test");
    assert_eq!(ran.history[3], "0", "not a full run");
    let xtask = "package(=xtask) | package(=xtask-voice)";
    assert_eq!(
        ran.asked.lines().skip(1).collect::<Vec<_>>(),
        [
            format!("{NEXTEST} -E {xtask}").as_str(),
            format!("{NEXTEST} -E not ({xtask})").as_str(),
            "cargo test --workspace --all-features --locked --doc",
        ]
    );
    let ran = gate(&[], &[], &["docs", "pages"], &[]);
    assert_eq!(ran.steps(), "quick pages");
    let ran = gate(&[], &[], &["test", "docs"], &[]);
    assert_eq!(ran.steps(), "quick test");
    // An empty argument, as an unset variable gives, is no step: bash 5 once read it as them all.
    let ran = gate(&[], &[], &[""], &[]);
    assert_eq!(ran.code, Some(64), "a run of no step passes: {}", ran.said);
    assert_eq!(ran.asked, "");
    assert!(ran.history.is_empty(), "{:?}", ran.history);
    let ran = gate(&[], &[], &["slow"], &[]);
    assert_eq!(
        ran.asked.trim_end(),
        format!("{NEXTEST} --ignore-default-filter -E not default()")
    );
    // Without nextest, every test, the slow ones too.
    let ran = gate(&[], &[], &["test"], &[("NO_NEXTEST", "1")]);
    assert_eq!(
        ran.asked.lines().collect::<Vec<_>>(),
        [
            "cargo test --all-features --locked -p xtask -p xtask-voice",
            "cargo test --workspace --all-features --locked --exclude xtask --exclude xtask-voice",
        ]
    );
}

/// A failed quick check ends the tests there and fails the run; another failed step doesn't, but
/// leaves out the slow steps after it. Neither run can pass for a full one that passed.
#[test]
fn a_failed_quick_check_stops_the_rest_of_the_tests() {
    let physics = ["crates/hpr-aero/src/lib.rs"];
    let ran = gate(&physics, &["x"], &[], &[("FAIL_ON", "-E package(=xtask)")]);
    assert_eq!(ran.code, Some(1), "{}", ran.said);
    assert!(ran.said.contains("SKIP test: quick failed"), "{}", ran.said);
    assert!(ran.said.contains("SKIP refs: quick failed"), "{}", ran.said);
    assert!(!ran.asked.contains("-E not ("), "{}", ran.asked);
    assert!(!ran.asked.contains("lanes.sh"), "{}", ran.asked);
    assert_eq!(ran.history[4], "FAIL");
    let ran = gate(&physics, &["x"], &[], &[("FAIL_ON", "clippy")]);
    assert_eq!(ran.code, Some(1));
    // The tests still say what they have to say.
    assert!(ran.asked.contains("-E not ("), "{}", ran.asked);
    assert!(
        ran.said.contains("SKIP refs: clippy failed"),
        "{}",
        ran.said
    );
    assert_eq!(ran.history[4], "FAIL");
}

/// The knobs bring back what's left to CI, and a slow test that nothing names is listed.
#[test]
fn the_knobs_and_the_note_on_new_slow_tests() {
    let knobs = [
        ("GATE_SITE", "1"),
        ("GATE_VALIDATE", "1"),
        ("GATE_PYTHON", "1"),
    ];
    let ran = gate(&["docs/a.md"], &[], &[], &knobs);
    let pages = DEFAULT.replace("fmt", "fmt pages");
    assert_eq!(ran.steps(), format!("{pages} site validate python"));
    assert!(
        ran.said.contains("LEFT TO CI: examples slow "),
        "{}",
        ran.said
    );

    let prints = "        SLOW [> 15.000s] (───) hpr-new::a a_test_near_the_line\n        \
                  SLOW [> 30.000s] (───) hpr-new::a a_new_slow_test\n        \
                  SLOW [> 45.000s] (───) hpr-new::a a_new_slow_test\n        \
                  SLOW [> 30.000s] (───) xtask::bin/xtask cli::tests::the_cli_outputs_are_current";
    let ran = gate(&[], &[], &["quick"], &[("PRINTS", prints)]);
    assert_eq!(ran.code, Some(0), "a note is no failure: {}", ran.said);
    let named = "not named in .config/nextest.toml: ";
    let noted: Vec<&str> = ran.said.lines().filter(|l| l.contains(named)).collect();
    assert_eq!(noted.len(), 1, "{}", ran.said);
    assert!(noted[0].ends_with(": a_new_slow_test"), "{}", noted[0]);
}

/// A `gh` whose checks are, look by look, the lines of `$LOOKS/1`, `$LOOKS/2`, ..., the last one
/// staying. A look with no lines is GitHub not answering.
const GH: &str = r#"#!/usr/bin/env bash
case "$*" in
  *headRefName*) echo another-branch ;;
  *headRefOid*) echo 0123abc ;;
  *"--jq length"*) echo 3 ;;
  *"--json bucket"*)
    n=$(( $(cat "$LOOKS/n" 2>/dev/null || echo 0) + 1 )); echo "$n" > "$LOOKS/n"
    while [ ! -e "$LOOKS/$n" ]; do n=$((n - 1)); done
    [ -s "$LOOKS/$n" ] || exit 1
    cat "$LOOKS/$n" ;;
  *"--json name,bucket,link"*) echo "fail test (windows-latest, 2/5) https://example.com" ;;
  *) echo "the whole table" ;;
esac
"#;

/// The exit code, the output and the looks taken of a wait on `looks`.
fn wait(looks: &[&str], env: &[(&str, &str)]) -> (Option<i32>, String, u32) {
    let dir = tempfile::tempdir().unwrap();
    program(&dir.path().join("bin/gh"), GH);
    for (n, look) in looks.iter().enumerate() {
        let lines: String = look.split_whitespace().map(|l| format!("{l}\n")).collect();
        fs::write(dir.path().join((n + 1).to_string()), lines).unwrap();
    }
    let out = bash(&root().join("scripts/ci-wait.sh"), &dir.path().join("bin"))
        .arg("7")
        .env("LOOKS", dir.path())
        .env("CI_WAIT_POLL", "0")
        .env("CI_WAIT_MAX", "60")
        .envs(env.iter().copied())
        .output()
        .unwrap();
    let taken = fs::read_to_string(dir.path().join("n")).unwrap();
    (
        out.status.code(),
        String::from_utf8(out.stdout).unwrap(),
        taken.trim().parse().unwrap(),
    )
}

/// The wait ends at the first check that fails or is cancelled, naming it, and passes only when
/// every check has ended and none failed.
#[test]
fn the_wait_for_ci_ends_at_the_first_failure() {
    let failed = "fail pending pass";
    let (code, said, looks) = wait(&["pending pass", failed, failed, "pass pass"], &[]);
    assert_eq!((code, looks), (Some(1), 3), "{said}");
    assert!(said.contains("test (windows-latest, 2/5)"), "{said}");
    assert!(
        said.contains("1 check(s) failed or were cancelled, 1 still running"),
        "{said}"
    );
    let (code, said, _) = wait(&["cancel pending"], &[]);
    assert_eq!(code, Some(1), "{said}");
    // With nothing left to wait for, the whole table.
    let (code, said, _) = wait(&["pending", "fail pass"], &[]);
    assert_eq!(code, Some(1), "{said}");
    assert!(
        said.contains("the whole table") && !said.contains("still running"),
        "{said}"
    );
    let (code, said, looks) = wait(&["fail pending", "fail pass"], &[("CI_WAIT_ALL", "1")]);
    assert_eq!((code, looks), (Some(1), 3), "{said}");
    let (code, said, looks) = wait(&["pending", "pass skipping"], &[]);
    assert_eq!((code, looks), (Some(0), 3), "{said}");
    assert!(said.ends_with("CI PASSED on PR 7\n"), "{said}");
    // GitHub not answering is neither a pass nor a failure.
    let (code, said, looks) = wait(&["", "pass"], &[]);
    assert_eq!((code, looks), (Some(0), 3), "{said}");
    // The last commit's cancelled checks, and a check not registered yet, each seen once.
    let (code, said, looks) = wait(&["cancel pending", "pass", "pass pending", "pass"], &[]);
    assert_eq!((code, looks), (Some(0), 5), "{said}");
    // An unknown state is no pass.
    for look in ["pending", "", "pass stale"] {
        let (code, said, _) = wait(&[look], &[("CI_WAIT_MAX", "0")]);
        assert_eq!(code, Some(3), "{said}");
    }
}
