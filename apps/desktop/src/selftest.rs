//! `--self-test`: the shipped program checks itself in its own window. The page opens the example,
//! waits for its drawing and its apogee, and reports; this side adds the time and writes the file.

use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock, PoisonError};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};

use crate::Started;

/// How long the page has before the test fails for it: many times a slow machine's launch.
const PATIENCE: Duration = Duration::from_secs(90);

/// A self-test asked for on the command line.
#[derive(Debug)]
pub struct SelfTest {
    report: PathBuf,
    /// The files it drops on its window, in order, after the example.
    files: Mutex<VecDeque<PathBuf>>,
    /// When the program's own code began, and when its window was made, ms since 1970.
    began_at_ms: u128,
    window_at_ms: OnceLock<u128>,
}

fn now_ms() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_millis())
}

/// What the page saw.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Seen {
    /// What was wrong, in words: empty for a pass.
    pub failures: Vec<String>,
    /// The apogee on screen, m above the ground.
    pub apogee_m: Option<f64>,
    /// The apogee as its label reads.
    pub apogee_shown: String,
    /// When the apogee was on screen, ms since 1970: whoever started the program knows when that was.
    pub apogee_at_ms: f64,
    /// What came before it on the page, and when, ms since 1970: where a slow launch's time went.
    pub steps: Vec<(String, f64)>,
    /// The 90% range on screen, as its label reads.
    pub range_shown: String,
    /// The side view's drawing, `[width, height]` in CSS pixels.
    pub side_view_px: [f64; 2],
    /// The share of the 3D view's pixels that aren't its background, read back from WebGL 2.
    pub solid_share: Option<f64>,
    /// What each dropped file brought to the screen: its design's name and apogee, or the refusal.
    pub dropped: Vec<Dropped>,
    /// The graphics card's name for itself.
    pub graphics: String,
    /// The web view's own name for itself.
    pub web_view: String,
}

/// What stood on screen once a dropped file was answered.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Dropped {
    /// The open design's name.
    pub design: String,
    /// Its apogee, as its label reads.
    pub apogee_shown: String,
    /// The refusal in words: empty for a file that opened.
    pub refused: String,
}

/// The file the test writes.
#[derive(Debug, Serialize)]
struct Report<'a> {
    passed: bool,
    version: &'static str,
    system: &'static str,
    machine: &'static str,
    /// From the program's start to the page's report, ms.
    ready_ms: u128,
    began_at_ms: u128,
    window_at_ms: Option<u128>,
    seen: Option<&'a Seen>,
    failures: Vec<String>,
}

impl SelfTest {
    /// A test that writes to `report` and drops `files` on its window.
    pub fn new(report: PathBuf, files: VecDeque<PathBuf>) -> Self {
        Self {
            report,
            files: Mutex::new(files),
            began_at_ms: now_ms(),
            window_at_ms: OnceLock::new(),
        }
    }

    /// The next file to drop, once each.
    pub fn next_file(&self) -> Option<PathBuf> {
        let mut files = self.files.lock().unwrap_or_else(PoisonError::into_inner);
        files.pop_front()
    }

    /// Fails the test if the page never reports.
    pub fn watch(&self, app: AppHandle) {
        let _ = self.window_at_ms.set(now_ms());
        std::thread::spawn(move || {
            std::thread::sleep(PATIENCE);
            if let Some(test) = app.state::<Option<Self>>().inner() {
                let why = format!("the page said nothing in {} s", PATIENCE.as_secs());
                test.finish(&app, None, vec![why]);
            }
        });
    }

    /// Writes the report and ends the program: 0 for a pass, 1 for anything else.
    pub fn finish(&self, app: &AppHandle, seen: Option<&Seen>, mut failures: Vec<String>) {
        failures.extend(
            seen.into_iter()
                .flat_map(|seen| seen.failures.iter().cloned()),
        );
        // A page that says nothing is wrong must also have seen what it was to look at.
        if let Some(seen) = seen {
            for (what, there) in [
                ("no apogee", seen.apogee_m.is_some()),
                ("nothing of the 3D view", seen.solid_share.is_some()),
            ] {
                if !there {
                    failures.push(format!("the page reported {what}"));
                }
            }
        }
        let report = Report {
            passed: failures.is_empty(),
            version: env!("CARGO_PKG_VERSION"),
            system: std::env::consts::OS,
            machine: std::env::consts::ARCH,
            ready_ms: app.state::<Started>().0.elapsed().as_millis(),
            began_at_ms: self.began_at_ms,
            window_at_ms: self.window_at_ms.get().copied(),
            seen,
            failures,
        };
        let written = serde_json::to_vec_pretty(&report)
            .map_err(std::io::Error::other)
            .and_then(|text| std::fs::write(&self.report, text));
        // A report that couldn't be written is a failure too, and its absence says which.
        std::process::exit(i32::from(!report.passed || written.is_err()));
    }
}
