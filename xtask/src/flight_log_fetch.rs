//! Tests of `scripts/fetch-rocketpy-logs.py`, which gets CI RocketPy's public flight logs, and of the
//! cache `ci.yml` keeps them in (issue #2226).
//!
//! The script runs as it is, with two invented files for its list and a stand-in for the network
//! that notes each request, so no test here asks a server for anything.

use std::fs;

use crate::ci_budget::tests::{committed_ci, workflow_job};
use crate::release::tests::python;

/// Loads the script named by `argv[1]`, gives it two invented files and a network that `argv[3]`
/// describes, and runs it on the folder `argv[2]`. It prints each request, each wait in seconds and
/// what the script left in the folder.
const HARNESS: &str = r#"
import hashlib, importlib.util, io, pathlib, sys, urllib.error

spec = importlib.util.spec_from_file_location("fetch_logs", sys.argv[1])
script = importlib.util.module_from_spec(spec)
sys.dont_write_bytecode = True
spec.loader.exec_module(script)
out, network = pathlib.Path(sys.argv[2]), sys.argv[3]
served = {"a/one.csv": b"one\n", "b/two.csv": b"two\n"}
script.FILES = {name: hashlib.sha256(data).hexdigest() for name, data in served.items()}
waited = []
script.time.sleep = waited.append

def urlopen(url, timeout):
    name = url.split("/data/rockets/")[1]
    print("asked", name)
    if network == "down" or (network == "busy" and sum(waited) < 300):
        raise urllib.error.HTTPError(url, 503, "Backend.max_conn reached", None, None)
    data = b"changed\n" if network == "changed" and name == "b/two.csv" else served[name]
    return io.BytesIO(data)

script.urllib.request.urlopen = urlopen
sys.argv = [sys.argv[1], str(out)]
try:
    code = script.main()
except SystemExit as stop:
    print("stopped", stop.code)
    code = 1
print("waited", sum(waited))
for path in sorted(path for path in out.rglob("*") if path.is_file()):
    print("holds", path.relative_to(out).as_posix(), path.read_text().strip())
sys.exit(code)
"#;

/// Runs the script on a folder that holds `there`, with `network` "up", "busy" (503 until 300 s have
/// been waited), "down" (503 always) or "changed" (one file isn't the one listed). Returns whether it
/// passed, and the harness's lines.
fn fetch(there: &[(&str, &str)], network: &str) -> (bool, String) {
    let dir = tempfile::tempdir().unwrap();
    for (name, text) in there {
        let path = dir.path().join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    let output = python()
        .args(["-c", HARNESS])
        .arg(
            crate::designs::root()
                .unwrap()
                .join("scripts/fetch-rocketpy-logs.py"),
        )
        .arg(dir.path())
        .arg(network)
        .output()
        .unwrap();
    let lines = String::from_utf8(output.stdout)
        .unwrap()
        .replace("\r\n", "\n");
    assert!(
        lines.contains("\nwaited ") || lines.starts_with("waited "),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    (output.status.success(), lines)
}

const ONE: (&str, &str) = ("a/one.csv", "one\n");
const TWO: (&str, &str) = ("b/two.csv", "two\n");
const BOTH_HELD: &str = "holds a/one.csv one\nholds b/two.csv two\n";

/// A folder that holds every log, as a warm cache leaves it, asks the network for nothing, so it
/// passes with the server down.
#[test]
fn a_folder_that_holds_every_log_asks_the_network_for_nothing() {
    let (passed, lines) = fetch(&[ONE, TWO], "down");
    assert!(passed, "{lines}");
    assert!(!lines.contains("asked"), "{lines}");
    assert!(lines.contains("2 files kept, 0 fetched"), "{lines}");
    assert!(lines.ends_with(BOTH_HELD), "{lines}");
}

/// A file in the folder is checked as a fetched one is: one whose bytes aren't the listed ones is
/// fetched again, and it alone.
#[test]
fn a_held_log_with_other_bytes_is_fetched_again() {
    let (passed, lines) = fetch(&[ONE, ("b/two.csv", "cut")], "up");
    assert!(passed, "{lines}");
    assert!(lines.starts_with("asked b/two.csv\n"), "{lines}");
    assert_eq!(lines.matches("asked").count(), 1, "{lines}");
    assert!(lines.contains("1 files kept, 1 fetched"), "{lines}");
    assert!(lines.ends_with(BOTH_HELD), "{lines}");
}

/// A server that answers 503 for five minutes is outlasted; one that stays down fails the run,
/// naming the file; and a file that isn't the one listed fails it with the folder left as it was.
#[test]
fn a_cold_fetch_outlasts_a_busy_server_and_names_what_it_could_not_get() {
    let (passed, lines) = fetch(&[], "busy");
    assert!(passed, "{lines}");
    assert!(lines.ends_with(BOTH_HELD), "{lines}");

    let (passed, lines) = fetch(&[TWO], "down");
    assert!(!passed, "{lines}");
    let stopped = lines.lines().find(|l| l.starts_with("stopped ")).unwrap();
    assert!(stopped.contains("data/rockets/a/one.csv: "), "{stopped}");
    assert!(stopped.contains("503"), "{stopped}");
    assert!(lines.ends_with("holds b/two.csv two\n"), "{lines}");
    assert!(!lines.contains("holds a/one.csv"), "{lines}");

    let (passed, lines) = fetch(&[("b/two.csv", "cut")], "changed");
    assert!(!passed, "{lines}");
    assert!(
        lines.contains("data/rockets/b/two.csv: SHA-256 "),
        "{lines}"
    );
    assert!(lines.ends_with("holds b/two.csv cut\n"), "{lines}");
    assert!(!lines.contains("holds a/one.csv"), "{lines}");
}

/// Each job that fetches the logs restores the folder first, under a key made from the script, which
/// lists each file's SHA-256, and from the lock, which pins the commit, or else the newest folder kept
/// under an older one. The test parts save the folder straight after the fetch; the Python jobs fetch
/// one log of it, so they only read.
#[test]
fn ci_restores_the_logs_before_it_fetches_them() {
    let ci = committed_ci();
    let restore = "        uses: actions/cache/restore@v6\n        with:\n          \
                   path: target/rocketpy-rockets\n          \
                   key: rocketpy-logs-${{ hashFiles('scripts/fetch-rocketpy-logs.py', \
                   'validation/refs.lock.toml') }}\n          restore-keys: rocketpy-logs-\n";
    let fetch = "python3 scripts/fetch-rocketpy-logs.py target/rocketpy-rockets";
    let save = "      - if: runner.os == 'Linux' && steps.flight-logs.outputs.cache-hit != 'true'\n        \
                uses: actions/cache/save@v6\n        with:\n          \
                path: target/rocketpy-rockets\n          \
                key: ${{ steps.flight-logs.outputs.cache-primary-key }}\n";
    for id in ["test-part-ubuntu", "python"] {
        let job = workflow_job(&ci, id);
        let restored = job.find(restore).expect(id);
        let fetched = job.find(fetch).expect(id);
        assert!(restored < fetched, "{id}");
    }
    let parts = workflow_job(&ci, "test-part-ubuntu");
    assert!(parts.contains(&format!("        id: flight-logs\n{restore}")));
    let saved = parts.find(save).expect("the parts save the folder");
    let tested = parts.find("cargo nextest run").expect("the parts' tests");
    assert!(parts.find(fetch).expect("the fetch") < saved && saved < tested);
    assert_eq!(ci.matches(fetch).count(), 2);
    assert_eq!(ci.matches("actions/cache/save").count(), 1);
    // `actions/cache` itself saves after its job: the Python jobs' one log would take the key.
    assert!(!ci.contains("actions/cache@"));
}
