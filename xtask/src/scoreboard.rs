//! `cargo xtask scoreboard [--check]`: HPR Sim against OpenRocket and RocketPy, axis by axis, read
//! from the committed reports, and a ratchet that keeps each of HPR Sim's numbers from getting worse
//! (M0.10, ADR-209 §3, ADR-240).
//!
//! The scoreboard is `validation/reports/scoreboard.json`, with its page `scoreboard.md`. Each row
//! is one measure on one of ADR-209 §3's axes (accuracy, bias, honest uncertainty, speed, round
//! trips, features, steps to a first answer) or on fin flutter (ADR-497); each cell is one tool's
//! value, read from a committed report and kept at the precision the page prints, or "not measured"
//! with the open milestone that measures it.
//!
//! - No flag builds the scoreboard from the committed reports and writes it, unless one of HPR
//!   Sim's cells is worse than the committed scoreboard's. A missing scoreboard is refused, since
//!   it is the mark; `--first` writes one where none was ever committed.
//! - `--check` writes nothing, and fails on the same worsening or when the committed files are not
//!   what the reports write. `--against <revision>` also holds the reports to the scoreboard
//!   committed there: CI gives `HEAD^1`, its checkout's first parent (main as a pull request was
//!   merged into it, or main before the commit a run on main checked out), and the gate gives
//!   `origin/main`, so a pull request that regenerates the scoreboard with a worse number still
//!   fails against main's.
//!
//! A cell is worse when its row's [`Worse`] rule says so at the printed precision, when it counts
//! fewer flights or designs, or when a measured cell is no longer measured; a worsening passes only when an accepted ADR names the
//! cell and the next release in a `- **Scoreboard:**` line (ADR-240). A cell may carry another
//! number the check holds it by in place of its value ([`Held`]): HPR Sim's collection cells are
//! held by the calibration half's, so a worse error on the held-out half alone can't block a
//! change of model (a drop in the cell's flight count still does). Where both scoreboards carry one, it is compared and the cell's own value is
//! shown, not held, though its count still is; against a scoreboard without one, the cells' own
//! values are compared (ADR-332 §4). Speed is reported, never
//! gated (ADR-209 §3), and the other tools' numbers are shown, not held, as are the held-out
//! rows' values and counts ([`Row::shown_only`], ADR-333), though their cells must stay measured. The `xtask` tests hold
//! the committed scoreboard to the committed reports, and each unmeasured cell's milestone to an
//! open entry in `docs/ROADMAP.md`, so closing that milestone without wiring its cell fails.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::fs;
use std::path::Path;
use std::process::Command;

use hpr_validate::known_issues::{self, Warning};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::features;
use crate::fixture_flights::{ERA5_CREDIT, FLIGHT_DATA_CREDIT};
use crate::steps::{self, Interface, Outcome, StepKind};

pub const USAGE: &str = "  scoreboard [--first | --check [--against <revision>]]
                           HPR Sim against OpenRocket and RocketPy on each axis of ADR-209 §3,
                           read from the committed reports. Writes
                           validation/reports/scoreboard.{json,md} unless one of HPR Sim's
                           numbers got worse than the committed scoreboard without an accepted
                           ADR naming it and the next release; --first writes one where none was
                           committed. --check writes nothing and fails on that or a stale file;
                           --against holds the reports to the scoreboard at that revision too.";

/// The committed scoreboard.
pub(crate) const SCOREBOARD_JSON: &str = "validation/reports/scoreboard.json";
/// Its page.
pub(crate) const SCOREBOARD_MD: &str = "validation/reports/scoreboard.md";

/// The public real flights (M2.3b).
const REAL_FLIGHTS: &str = "validation/reports/real-flights.json";
/// The same flights by every simulator on the open benchmark (M2.6, ADR-471).
const BENCHMARK: &str = crate::benchmark::REPORT_JSON;
/// The private collection's flights, as aggregates (M2.3c1).
const FIXTURE_FLIGHTS: &str = "validation/reports/fixture-flights.json";
/// Its page, which names the OpenRocket release its record came from.
const FIXTURE_FLIGHTS_MD: &str = "validation/reports/fixture-flights.md";
/// How often the apogee ranges of a Monte Carlo run hold the collection's logs (M2.8a).
const APOGEE_RANGES: &str = "validation/reports/apogee-ranges.json";
/// The private collection's apogee predicted from the boost, by halves (M7.3d6, ADR-329).
const COLLECTION_BOOST: &str = crate::collection_boost::REPORT_JSON;
/// That report's page.
const COLLECTION_BOOST_MD: &str = crate::collection_boost::REPORT_MD;
/// Where the repository's files are read on GitHub, for the page's links.
const BLOB: &str = "https://github.com/nrdptel/fusionspace-eridanus/blob/main";
/// The half of M2.7's split whose from-boost error the scoreboard holds (ADR-330).
const FROM_BOOST_HALF: &str = "calibration";
/// The other half, whose from-boost errors the note shows and the scoreboard doesn't hold.
const FROM_BOOST_HELD_OUT: &str = "held out";
/// OpenRocket flying HPR Sim's `.ork` exports (M3.2b).
const EXPORT_FLIGHTS: &str = "validation/reports/openrocket-export-flights.json";
/// HPR Sim against OpenRocket's flights of its own examples, which names its release.
const OPENROCKET_FLIGHTS: &str = "validation/reports/openrocket-flights.json";
/// The harness's report, whose sources name the RocketPy release.
const HARNESS: &str = "validation/reports/latest.json";
/// The workspace manifest, whose version names the release in progress.
const MANIFEST: &str = "Cargo.toml";
/// The ADRs, where a worsening is accepted.
const DECISIONS: &str = "docs/decisions";
/// The open milestones.
const ROADMAP: &str = "docs/ROADMAP.md";

/// The private collection's set the scoreboard reads: every flight both tools flew and compared.
const EVERY_FLIGHT: &str = "every flight compared";
/// Its calibration half (M2.7a, ADR-332 §4): the ratchet holds HPR Sim's collection cells by it,
/// so a worse error on the held-out half alone can't block a change of model.
const CALIBRATION_HALF: &str = "the calibration half";
/// Its held-out half (M2.7b, ADR-332 §4): the held-out rows' cells, shown, not held.
const HELD_OUT_HALF: &str = "the held-out half";

/// A tool with a column.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Tool {
    Hpr,
    Openrocket,
    Rocketpy,
}

impl Tool {
    /// The tool's part of a cell id.
    pub(crate) fn slug(self) -> &'static str {
        match self {
            Self::Hpr => "hpr",
            Self::Openrocket => "openrocket",
            Self::Rocketpy => "rocketpy",
        }
    }
}

/// One of ADR-209 §3's axes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Axis {
    Accuracy,
    Bias,
    Uncertainty,
    /// Added to ADR-209's by ADR-497: a safety number, held by its flattering side.
    Flutter,
    Speed,
    Interop,
    Features,
    Steps,
}

impl Axis {
    /// The page's heading for the axis.
    fn heading(self) -> &'static str {
        match self {
            Self::Accuracy => "Accuracy",
            Self::Bias => "Bias",
            Self::Uncertainty => "Honest uncertainty",
            Self::Flutter => "Fin flutter",
            Self::Speed => "Speed",
            Self::Interop => "Round trips",
            Self::Features => "Features",
            Self::Steps => "Steps to a first answer",
        }
    }
}

/// When a row's value is worse than before, as ADR-209 §3 defines it per axis.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Worse {
    /// A higher value: an error, a count of lossy round trips, steps.
    Higher,
    /// A lower value: features.
    Lower,
    /// A value farther from zero: a bias.
    FartherFromZero,
    /// A value farther from the level it states: a range's coverage, per cent.
    FartherFrom { level: f64 },
    /// Never: speed, reported from one machine and reviewed, not gated.
    NotGated,
}

impl Worse {
    /// Whether `new` is worse than `old`; both are already at the printed precision.
    fn worse(self, old: f64, new: f64) -> bool {
        match self {
            Self::Higher => new > old,
            Self::Lower => new < old,
            Self::FartherFromZero => new.abs() > old.abs(),
            Self::FartherFrom { level } => (new - level).abs() > (old - level).abs(),
            Self::NotGated => false,
        }
    }

    /// Which way is better, in words, for the page's column.
    fn words(self) -> String {
        match self {
            Self::Higher => "lower".to_owned(),
            Self::Lower => "higher".to_owned(),
            Self::FartherFromZero => "nearer zero".to_owned(),
            Self::FartherFrom { level } => format!("nearer {level}%"),
            Self::NotGated => "lower, not held".to_owned(),
        }
    }
}

/// One tool's cell: a value read from a report, or the milestone that will measure it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Cell {
    pub tool: Tool,
    /// The value at the row's printed precision, or `None` when not measured.
    pub value: Option<f64>,
    /// How many flights, configurations or designs the value counts over.
    pub count: Option<u64>,
    /// The report and the key the value was read from.
    pub source: Option<String>,
    /// The open milestone that measures an unmeasured cell.
    pub milestone: Option<String>,
    /// Why the tool can't do what the row measures, for a cell no milestone will measure, or
    /// that HPR Sim can't do until its milestone does.
    #[serde(default)]
    pub cannot: Option<String>,
    /// The number the ratchet holds the cell by in place of its own value, where the cell
    /// counts flights that must not veto a change (ADR-332 §4).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub held_by: Option<Held>,
}

/// What the ratchet holds a cell by in place of its value: the private collection's calibration
/// half, for a row over every flight compared, so a worse error on the held-out half alone can't
/// block a change of model, though a drop in the cell's flight count still does (ADR-209 §4,
/// ADR-322 §2, ADR-332 §4).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Held {
    /// The value at the row's printed precision.
    pub value: f64,
    /// How many flights it counts over.
    pub count: u64,
    /// Which flights, in words.
    pub what: String,
    /// The report and the key it was read from.
    pub source: String,
}

/// One measure on one axis, with a cell per tool.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Row {
    /// Stable id; a cell's id is the row's and the tool's, `accuracy.public.hpr`.
    pub id: String,
    pub axis: Axis,
    pub label: String,
    /// What the value is in: `%`, or empty for a count.
    pub unit: String,
    /// Printed digits after the point.
    pub decimals: u32,
    /// How a count reads after the value: `{n}` stands for it.
    pub count_words: String,
    /// Whether a value prints its sign.
    pub signed: bool,
    pub worse: Worse,
    pub cells: Vec<Cell>,
    /// What a reader needs beside the row's cells to read them, printed under its axis's table.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// Whether the check holds none of the row's values or flight counts: a row over the
    /// held-out flights, shown so that they can't veto a change of model (ADR-209 §4, ADR-330,
    /// ADR-332 §4). A measured cell must still stay measured.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub shown_only: bool,
}

impl Row {
    /// The row with `note` printed under its axis's table.
    fn with_note(self, note: String) -> Self {
        Self {
            note: Some(note),
            ..self
        }
    }

    /// The row with `note`, if any, printed under its axis's table.
    fn with_note_if(self, note: Option<String>) -> Self {
        Self { note, ..self }
    }

    /// Whether the ratchet holds `tool`'s value in this row: HPR Sim's numbers only, which are
    /// its own column's and every round trip's (a round trip through OpenRocket's file is HPR
    /// Sim's reading and writing), and never speed's nor a row shown only.
    fn holds(&self, tool: Tool) -> bool {
        !self.shown_only
            && self.worse != Worse::NotGated
            && (tool == Tool::Hpr || self.axis == Axis::Interop)
    }

    /// The row shown only ([`Row::shown_only`]).
    fn not_held(self) -> Self {
        Self {
            shown_only: true,
            ..self
        }
    }
}

/// The scoreboard.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Scoreboard {
    pub generated_by: String,
    /// Each tool's name with its release, in column order.
    pub tools: BTreeMap<Tool, String>,
    pub rows: Vec<Row>,
    /// Each tool's steps to a first answer, listed one by one on the page (M0.11).
    #[serde(default)]
    pub steps: Vec<steps::ToolSteps>,
}

/// A cell worse than the committed scoreboard's.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Worsening {
    pub cell: String,
    pub was: String,
    pub now: String,
}

/// Runs the command.
pub fn run(args: &[String]) -> Result<(), String> {
    let mut check = false;
    let mut first = false;
    let mut against = None;
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--check" => check = true,
            "--first" => first = true,
            "--against" => {
                against = Some(
                    args.next()
                        .ok_or_else(|| format!("`--against` needs a git revision\n\n{USAGE}"))?
                        .clone(),
                );
            }
            other => return Err(format!("unknown argument `{other}`\n\n{USAGE}")),
        }
    }
    if check && first {
        return Err(format!(
            "`--check` and `--first` exclude each other\n\n{USAGE}"
        ));
    }
    if against.is_some() && !check {
        return Err(format!("`--against` goes with `--check`\n\n{USAGE}"));
    }
    let root = crate::designs::root()?;
    if check {
        let lines = check_committed(&root, against.as_deref())?;
        for line in lines {
            println!("{line}");
        }
        println!("scoreboard: the committed scoreboard holds and is current");
        return Ok(());
    }
    let scoreboard = build(&root)?;
    let release = next_release(&root)?;
    let accepted = accepted_worsenings(&root)?;
    let lines = match mark(read_committed(&root)?, first)? {
        Some(committed) => gate(&committed, &scoreboard, &release, &accepted)?,
        None => Vec::new(),
    };
    for line in lines {
        println!("{line}");
    }
    let json = serde_json::to_string_pretty(&scoreboard).map_err(|error| error.to_string())? + "\n";
    let page = render(&scoreboard);
    for (path, text) in [(SCOREBOARD_JSON, json), (SCOREBOARD_MD, page)] {
        fs::write(root.join(path), text).map_err(|error| format!("writing {path}: {error}"))?;
    }
    println!("scoreboard: wrote {SCOREBOARD_JSON} and {SCOREBOARD_MD}");
    Ok(())
}

/// The scoreboard the writer holds a new one to: the committed one, which must be there unless
/// `first` says none ever was. Without its mark the writer couldn't tell a worse scoreboard from a
/// first one, so a deleted file would let any number through.
fn mark(committed: Option<Scoreboard>, first: bool) -> Result<Option<Scoreboard>, String> {
    match (committed, first) {
        (Some(committed), false) => Ok(Some(committed)),
        (None, true) => Ok(None),
        (Some(_), true) => Err(format!("`--first`: {SCOREBOARD_JSON} is already there")),
        (None, false) => Err(format!(
            "{SCOREBOARD_JSON} is missing: restore it (`git checkout -- {SCOREBOARD_JSON}`), since \
             the scoreboard is held to it; `--first` writes one where none was ever committed"
        )),
    }
}

/// Fails unless the committed reports are no worse than the committed scoreboard, nor than the one
/// at `against` when given (CI gives `HEAD^1`, the gate `origin/main`), or an accepted ADR names each worsening and
/// the next release; the committed files are what they write; and each unmeasured cell names an
/// open milestone. Returns the accepted worsenings' lines.
pub(crate) fn check_committed(root: &Path, against: Option<&str>) -> Result<Vec<String>, String> {
    let scoreboard = build(root)?;
    let committed = read_committed(root)?
        .ok_or_else(|| format!("{SCOREBOARD_JSON} is missing: restore it from git"))?;
    let release = next_release(root)?;
    let accepted = accepted_worsenings(root)?;
    let mut lines = gate(&committed, &scoreboard, &release, &accepted)?;
    if let Some(revision) = against
        && let Some(base) = scoreboard_at(root, revision)?
    {
        lines.extend(
            gate(&base, &scoreboard, &release, &accepted)
                .map_err(|error| format!("against {revision}: {error}"))?,
        );
    }
    if committed != scoreboard {
        return Err(format!(
            "{SCOREBOARD_JSON} is not what the committed reports give: run `cargo xtask scoreboard`"
        ));
    }
    let page = fs::read_to_string(root.join(SCOREBOARD_MD))
        .map_err(|error| format!("reading {SCOREBOARD_MD}: {error}"))?;
    if page.replace("\r\n", "\n") != render(&scoreboard) {
        return Err(format!(
            "{SCOREBOARD_MD} is not what {SCOREBOARD_JSON} writes: run `cargo xtask scoreboard`"
        ));
    }
    let roadmap = fs::read_to_string(root.join(ROADMAP))
        .map_err(|error| format!("reading {ROADMAP}: {error}"))?;
    check_milestones(&scoreboard, &roadmap)?;
    Ok(lines)
}

/// The committed scoreboard, or `None` before the first is written.
fn read_committed(root: &Path) -> Result<Option<Scoreboard>, String> {
    let path = root.join(SCOREBOARD_JSON);
    if !path.exists() {
        return Ok(None);
    }
    let text =
        fs::read_to_string(&path).map_err(|error| format!("reading {SCOREBOARD_JSON}: {error}"))?;
    serde_json::from_str(&text)
        .map(Some)
        .map_err(|error| format!("reading {SCOREBOARD_JSON}: {error}"))
}

/// The scoreboard committed at a git revision, or `None` when that revision has none (before
/// the first was committed). A revision git doesn't know fails, so a check told to compare never
/// passes for want of the other side.
fn scoreboard_at(root: &Path, revision: &str) -> Result<Option<Scoreboard>, String> {
    let git = |args: &[&str]| {
        Command::new("git")
            .args(args)
            .current_dir(root)
            .output()
            .map_err(|error| format!("could not run git: {error}"))
    };
    if !git(&[
        "rev-parse",
        "--verify",
        "--quiet",
        &format!("{revision}^{{commit}}"),
    ])?
    .status
    .success()
    {
        return Err(format!(
            "git knows no revision `{revision}` (fetch it first)"
        ));
    }
    let blob = format!("{revision}:{SCOREBOARD_JSON}");
    if !git(&["cat-file", "-e", &blob])?.status.success() {
        return Ok(None);
    }
    let shown = git(&["show", &blob])?;
    if !shown.status.success() {
        return Err(format!(
            "git show {blob}: {}",
            String::from_utf8_lossy(&shown.stderr).trim()
        ));
    }
    serde_json::from_slice(&shown.stdout)
        .map(Some)
        .map_err(|error| format!("reading {blob}: {error}"))
}

/// Holds `new` to `old`: every cell `old` measured that its row holds ([`Row::holds`]) must be no
/// worse in `new` and count no fewer flights or designs, and every measured cell of a row that
/// isn't speed must still be measured, unless `accepted` holds the cell with `release`. Returns a
/// line for each accepted worsening.
pub(crate) fn gate(
    old: &Scoreboard,
    new: &Scoreboard,
    release: &str,
    accepted: &BTreeSet<(String, String)>,
) -> Result<Vec<String>, String> {
    let mut refused = Vec::new();
    let mut lines = Vec::new();
    for worsening in worsenings(old, new) {
        if accepted.contains(&(worsening.cell.clone(), release.to_owned())) {
            lines.push(format!(
                "scoreboard: {} went from {} to {}, accepted for release {release}",
                worsening.cell, worsening.was, worsening.now
            ));
        } else {
            refused.push(format!(
                "  {}: {} → {}",
                worsening.cell, worsening.was, worsening.now
            ));
        }
    }
    if refused.is_empty() {
        Ok(lines)
    } else {
        Err(format!(
            "the scoreboard got worse than the committed one, and no accepted ADR names these \
             cells with release {release} in a `- **Scoreboard:**` line (ADR-240):\n{}",
            refused.join("\n")
        ))
    }
}

/// Each cell `new` holds worse than `old` (ADR-209 §3): a measured value its row holds that is
/// worse at the printed precision or counts fewer flights or designs (a number made better by
/// leaving data out), or a measured cell, in any row but speed's, that is gone or no longer
/// measured.
pub(crate) fn worsenings(old: &Scoreboard, new: &Scoreboard) -> Vec<Worsening> {
    let mut found = Vec::new();
    for row in &old.rows {
        if row.worse == Worse::NotGated {
            continue;
        }
        let new_row = new.rows.iter().find(|candidate| candidate.id == row.id);
        for cell in &row.cells {
            let Some(was) = cell.value else { continue };
            let id = format!("{}.{}", row.id, cell.tool.slug());
            let new_cell =
                new_row.and_then(|new_row| new_row.cells.iter().find(|c| c.tool == cell.tool));
            let Some((now, after)) = new_cell.and_then(|c| c.value.map(|value| (value, c.count)))
            else {
                found.push(Worsening {
                    cell: id,
                    was: value_text(row, was),
                    now: new_cell
                        .and_then(|c| c.cannot.clone())
                        .unwrap_or_else(|| "not measured".to_owned()),
                });
                continue;
            };
            if !row.holds(cell.tool) {
                continue;
            }
            // Where both sides hold the cell by another number, that number is compared and the
            // cell's own is shown, not held (ADR-332 §4); otherwise the cells' own values.
            let (own_before, own_after) = (cell.count, after);
            let (was, before, now, after, by) = match (
                cell.held_by.as_ref(),
                new_cell.and_then(|c| c.held_by.as_ref()),
            ) {
                (Some(old), Some(new)) => (
                    old.value,
                    Some(old.count),
                    new.value,
                    Some(new.count),
                    Some(new.what.as_str()),
                ),
                _ => (was, cell.count, now, after, None),
            };
            let on = |text: String| match by {
                Some(what) => format!("{text} on {what}"),
                None => text,
            };
            if row.worse.worse(was, now) {
                found.push(Worsening {
                    cell: id,
                    was: on(value_text(row, was)),
                    now: on(value_text(row, now)),
                });
            } else if let (Some(before), Some(after)) = (before, after)
                && after < before
            {
                let counted = |value, count| match count_text(row, count) {
                    Some(words) => format!("{} {words}", value_text(row, value)),
                    None => format!("{} over {count}", value_text(row, value)),
                };
                found.push(Worsening {
                    cell: id,
                    was: on(counted(was, before)),
                    now: on(counted(now, after)),
                });
            } else if by.is_some()
                && let (Some(before), Some(after)) = (own_before, own_after)
                && after < before
            {
                // A held cell still counts every flight: leaving any out, the held-out half's
                // included, is a number made better by leaving data out.
                found.push(Worsening {
                    cell: id,
                    was: format!("over {before}"),
                    now: format!("over {after}"),
                });
            }
        }
    }
    found
}

/// The release the work in progress ships in: the workspace version's next minor release, since
/// the version names the last one published (`0.1.0` until 0.2 is out).
fn next_release(root: &Path) -> Result<String, String> {
    let text = fs::read_to_string(root.join(MANIFEST))
        .map_err(|error| format!("reading {MANIFEST}: {error}"))?;
    let manifest: toml::Table =
        toml::from_str(&text).map_err(|error| format!("reading {MANIFEST}: {error}"))?;
    let version = manifest
        .get("workspace")
        .and_then(|w| w.get("package"))
        .and_then(|p| p.get("version"))
        .and_then(toml::Value::as_str)
        .ok_or_else(|| format!("{MANIFEST} has no workspace.package.version"))?;
    release_after(version).ok_or_else(|| format!("{MANIFEST}'s version `{version}` isn't x.y.z"))
}

/// `0.1.0` → `0.2`.
fn release_after(version: &str) -> Option<String> {
    let mut parts = version.split('.');
    let major: u64 = parts.next()?.parse().ok()?;
    let minor: u64 = parts.next()?.parse().ok()?;
    Some(format!("{major}.{}", minor.checked_add(1)?))
}

/// Every (cell, release) an accepted ADR names in a `- **Scoreboard:**` line.
fn accepted_worsenings(root: &Path) -> Result<BTreeSet<(String, String)>, String> {
    let dir = root.join(DECISIONS);
    let mut accepted = BTreeSet::new();
    let entries = fs::read_dir(&dir).map_err(|error| format!("reading {DECISIONS}: {error}"))?;
    for entry in entries {
        let path = entry.map_err(|error| error.to_string())?.path();
        if path.extension().and_then(|e| e.to_str()) != Some("md") {
            continue;
        }
        let text = fs::read_to_string(&path)
            .map_err(|error| format!("reading {}: {error}", path.display()))?;
        accepted.extend(acceptances(&text));
    }
    Ok(accepted)
}

/// The (cell, release) pairs one ADR accepts: none unless its status line says accepted; else, on
/// each line that starts `- **Scoreboard:**`, every backticked cell id with the line's
/// `release <x.y>`.
pub(crate) fn acceptances(adr: &str) -> Vec<(String, String)> {
    let accepted = adr
        .lines()
        .find_map(|line| line.strip_prefix("- **Status:** "))
        .is_some_and(|status| status.starts_with("accepted"));
    if !accepted {
        return Vec::new();
    }
    let mut pairs = Vec::new();
    for line in adr.lines() {
        let Some(rest) = line.strip_prefix("- **Scoreboard:**") else {
            continue;
        };
        let Some(release) = rest.split_once("release ").map(|(_, after)| {
            after
                .chars()
                .take_while(|c| c.is_ascii_digit() || *c == '.')
                .collect::<String>()
                .trim_end_matches('.')
                .to_owned()
        }) else {
            continue;
        };
        if release.is_empty() {
            continue;
        }
        for (index, piece) in rest.split('`').enumerate() {
            if index % 2 == 1 && !piece.is_empty() {
                pairs.push((piece.to_owned(), release.clone()));
            }
        }
    }
    pairs
}

/// The ids of the roadmap's open entries, blocked ones included: `M2.9` from
/// `- [ ] **M2.9 The other tools' cells**`.
pub(crate) fn open_milestones(roadmap: &str) -> BTreeSet<&str> {
    roadmap
        .lines()
        .filter_map(|line| line.trim_start().strip_prefix("- [ ] "))
        .filter_map(|rest| {
            let rest = rest.strip_prefix("[blocked] ").unwrap_or(rest);
            rest.strip_prefix("**")?.split_whitespace().next()
        })
        .collect()
}

/// Fails unless each unmeasured cell names a milestone with an open entry in the roadmap, so a
/// milestone can't close while the cell it measures still says "not measured".
pub(crate) fn check_milestones(scoreboard: &Scoreboard, roadmap: &str) -> Result<(), String> {
    let open = open_milestones(roadmap);
    let mut problems = Vec::new();
    for row in &scoreboard.rows {
        for cell in &row.cells {
            let id = format!("{}.{}", row.id, cell.tool.slug());
            if cell.value.is_some() && cell.cannot.is_some() {
                problems.push(format!("{id}: measured, yet says the tool can't"));
            }
            match (&cell.value, &cell.milestone) {
                (Some(_), None) => {}
                (None, None) if cell.cannot.is_some() && cell.tool != Tool::Hpr => {}
                (None, Some(milestone)) if milestone_words(milestone).is_none() => problems.push(
                    format!("{id}: its milestone {milestone} has no words in `milestone_words`"),
                ),
                (None, Some(milestone)) if open.contains(milestone.as_str()) => {}
                (None, Some(milestone)) => problems.push(format!(
                    "{id}: not measured, and its milestone {milestone} has no open entry in \
                     {ROADMAP}: read the cell from the report it wrote, or name the milestone \
                     that will"
                )),
                (None, None) => problems.push(format!("{id}: not measured and names no milestone")),
                (Some(_), Some(_)) => {
                    problems.push(format!("{id}: measured, yet names a milestone"));
                }
            }
        }
    }
    if problems.is_empty() {
        Ok(())
    } else {
        Err(problems.join("\n"))
    }
}

/// A JSON report under the root.
fn report(root: &Path, path: &str) -> Result<Value, String> {
    let text =
        fs::read_to_string(root.join(path)).map_err(|error| format!("reading {path}: {error}"))?;
    serde_json::from_str(&text).map_err(|error| format!("reading {path}: {error}"))
}

/// The number at `pointer` in `report`.
fn number(report: &Value, path: &str, pointer: &str) -> Result<f64, String> {
    report
        .pointer(pointer)
        .and_then(Value::as_f64)
        .filter(|value| value.is_finite())
        .ok_or_else(|| format!("{path} has no finite number at {pointer}"))
}

/// The whole number at `pointer` in `report`.
fn whole(report: &Value, path: &str, pointer: &str) -> Result<u64, String> {
    report
        .pointer(pointer)
        .and_then(Value::as_u64)
        .ok_or_else(|| format!("{path} has no whole number at {pointer}"))
}

/// The string at `pointer` in `report`.
fn text<'a>(report: &'a Value, path: &str, pointer: &str) -> Result<&'a str, String> {
    report
        .pointer(pointer)
        .and_then(Value::as_str)
        .ok_or_else(|| format!("{path} has no string at {pointer}"))
}

/// `value` as the page prints it, to `decimals` places: formatted and read back, so the stored
/// value is the printed one even where `(x * 100).round() / 100` would differ (2.675 prints 2.67).
fn rounded(value: f64, decimals: u32) -> f64 {
    let decimals = usize::try_from(decimals).unwrap_or(usize::MAX);
    format!("{value:.decimals$}").parse().unwrap_or(value)
}

/// The reports' data the scoreboard reads.
pub(crate) struct Reports {
    pub real_flights: Value,
    pub benchmark: Value,
    pub fixture_flights: Value,
    pub fixture_flights_page: String,
    pub apogee_ranges: Value,
    pub collection_boost: Value,
    pub export_flights: Value,
    pub openrocket_flights: Value,
    pub harness: Value,
    pub steps: steps::Record,
    pub features: features::Record,
}

impl Reports {
    /// Reads the committed reports.
    pub(crate) fn read(root: &Path) -> Result<Self, String> {
        Ok(Self {
            real_flights: report(root, REAL_FLIGHTS)?,
            benchmark: report(root, BENCHMARK)?,
            fixture_flights: report(root, FIXTURE_FLIGHTS)?,
            fixture_flights_page: fs::read_to_string(root.join(FIXTURE_FLIGHTS_MD))
                .map_err(|error| format!("reading {FIXTURE_FLIGHTS_MD}: {error}"))?,
            apogee_ranges: report(root, APOGEE_RANGES)?,
            collection_boost: report(root, COLLECTION_BOOST)?,
            export_flights: report(root, EXPORT_FLIGHTS)?,
            openrocket_flights: report(root, OPENROCKET_FLIGHTS)?,
            harness: report(root, HARNESS)?,
            steps: steps::Record::read(root)?,
            features: features::Record::read(root)?,
        })
    }
}

/// The scoreboard of the committed reports under `root`.
fn build(root: &Path) -> Result<Scoreboard, String> {
    scoreboard(&Reports::read(root)?)
}

/// A count as an `f64`: exact, since a report's counts are far below 2^53.
#[allow(
    clippy::cast_precision_loss,
    reason = "a report's counts are far below 2^53, so exact as an f64"
)]
fn exact(count: u64) -> f64 {
    count as f64
}

/// A measured cell.
fn measured(tool: Tool, value: f64, decimals: u32, count: u64, source: String) -> Cell {
    Cell {
        tool,
        value: Some(rounded(value, decimals)),
        count: Some(count),
        source: Some(source),
        milestone: None,
        cannot: None,
        held_by: None,
    }
}

/// An unmeasured cell and the milestone that measures it.
fn later(tool: Tool, milestone: &str) -> Cell {
    Cell {
        tool,
        value: None,
        count: None,
        source: None,
        milestone: Some(milestone.to_owned()),
        cannot: None,
        held_by: None,
    }
}

/// `tool`'s place among the benchmark's scores, by the name its predictions file gives.
fn benchmark_score(reports: &Reports, name: &str) -> Result<usize, String> {
    reports
        .benchmark
        .pointer("/scores")
        .and_then(Value::as_array)
        .and_then(|scores| scores.iter().position(|score| score["simulator"] == name))
        .ok_or_else(|| format!("{BENCHMARK} has no score for {name}"))
}

/// OpenRocket's cell on the public flights, from its score on the open benchmark: the mean `field`
/// over the flights it flew.
fn benchmark_cell(reports: &Reports, field: &str) -> Result<Cell, String> {
    let flown = format!("/scores/{}/flown", benchmark_score(reports, "OpenRocket")?);
    let pointer = format!("{flown}/{field}");
    Ok(measured(
        Tool::Openrocket,
        number(&reports.benchmark, BENCHMARK, &pointer)?,
        2,
        whole(&reports.benchmark, BENCHMARK, &format!("{flown}/flights"))?,
        format!("{BENCHMARK} {pointer}"),
    ))
}

/// Each tool's release, read from the reports, with the OpenRocket release checked to be the
/// same in every report an OpenRocket cell reads.
fn tools(reports: &Reports) -> Result<BTreeMap<Tool, String>, String> {
    let openrocket = text(
        &reports.openrocket_flights,
        OPENROCKET_FLIGHTS,
        "/reference/version",
    )?;
    let export = text(&reports.export_flights, EXPORT_FLIGHTS, "/openrocket")?;
    if export != openrocket {
        return Err(format!(
            "{EXPORT_FLIGHTS} flew OpenRocket {export}, {OPENROCKET_FLIGHTS} {openrocket}"
        ));
    }
    let benchmark = text(
        &reports.benchmark,
        BENCHMARK,
        &format!(
            "/scores/{}/simulator_version",
            benchmark_score(reports, "OpenRocket")?
        ),
    )?;
    if benchmark != openrocket {
        return Err(format!(
            "{BENCHMARK} scores OpenRocket {benchmark}, {OPENROCKET_FLIGHTS} {openrocket}"
        ));
    }
    let fixture = reports
        .fixture_flights_page
        .lines()
        .find_map(|line| line.strip_prefix("| flown by OpenRocket "))
        .and_then(|rest| rest.split_whitespace().next())
        .ok_or_else(|| format!("{FIXTURE_FLIGHTS_MD} names no OpenRocket release"))?;
    if fixture != openrocket {
        return Err(format!(
            "{FIXTURE_FLIGHTS_MD} flew OpenRocket {fixture}, {OPENROCKET_FLIGHTS} {openrocket}"
        ));
    }
    let sources = reports
        .harness
        .pointer("/sources")
        .and_then(Value::as_array)
        .ok_or_else(|| format!("{HARNESS} has no sources"))?;
    let rocketpy: BTreeSet<&str> = sources
        .iter()
        .filter_map(|source| source.get("oracle").and_then(Value::as_str))
        .filter_map(|oracle| oracle.strip_prefix("rocketpy "))
        .filter_map(|rest| rest.split_whitespace().next())
        .collect();
    let [rocketpy] = rocketpy.into_iter().collect::<Vec<_>>()[..] else {
        return Err(format!("{HARNESS}'s sources name no one RocketPy release"));
    };
    Ok(BTreeMap::from([
        (Tool::Hpr, "HPR Sim".to_owned()),
        (Tool::Openrocket, format!("OpenRocket {openrocket}")),
        (Tool::Rocketpy, format!("RocketPy {rocketpy}")),
    ]))
}

/// The private collection's set of every compared flight, and its flight count, checked to be
/// each tool's count.
fn every_flight(reports: &Reports) -> Result<(&Value, String, u64), String> {
    fixture_set(reports, EVERY_FLIGHT)
}

/// The private collection's set named `name`, its pointer, and its flight count, checked to be
/// each tool's count.
fn fixture_set<'a>(reports: &'a Reports, name: &str) -> Result<(&'a Value, String, u64), String> {
    let sets = reports
        .fixture_flights
        .pointer("/sets")
        .and_then(Value::as_array)
        .ok_or_else(|| format!("{FIXTURE_FLIGHTS} has no sets"))?;
    let index = sets
        .iter()
        .position(|set| set.get("name").and_then(Value::as_str) == Some(name))
        .ok_or_else(|| format!("{FIXTURE_FLIGHTS} has no set named \"{name}\""))?;
    let set = &sets[index];
    let pointer = format!("/sets/{index}");
    let flights = whole(set, FIXTURE_FLIGHTS, "/flights")?;
    for tool in ["hpr", "openrocket"] {
        let n = whole(set, FIXTURE_FLIGHTS, &format!("/{tool}/n"))?;
        if n != flights {
            return Err(format!(
                "{FIXTURE_FLIGHTS}{pointer}: {tool} counts {n} flights of the set's {flights}"
            ));
        }
    }
    Ok((set, pointer, flights))
}

/// The share of the set named `name` whose range at `level` (0 for 50%, 1 for 90%) held the
/// logged apogee, per cent, in the report of the apogee ranges, with its pointer and the set's
/// flight count, checked to be the count of that set in the collection's report: the two fly
/// the same flights.
fn range_share(reports: &Reports, name: &str, level: usize) -> Result<(f64, String, u64), String> {
    let sets = reports
        .apogee_ranges
        .pointer("/sets")
        .and_then(Value::as_array)
        .ok_or_else(|| format!("{APOGEE_RANGES} has no sets"))?;
    let index = sets
        .iter()
        .position(|set| set.get("name").and_then(Value::as_str) == Some(name))
        .ok_or_else(|| format!("{APOGEE_RANGES} has no set named \"{name}\""))?;
    let flights = whole(&sets[index], APOGEE_RANGES, "/coverage/flights")?;
    let (_, _, compared) = fixture_set(reports, name)?;
    if flights != compared {
        return Err(format!(
            "{APOGEE_RANGES}: {name} counts {flights} flights, {FIXTURE_FLIGHTS} {compared}"
        ));
    }
    let pointer = format!("/sets/{index}/coverage/levels/{level}/held_percent");
    let share = number(&reports.apogee_ranges, APOGEE_RANGES, &pointer)?;
    Ok((share, pointer, flights))
}

/// HPR Sim's cell for the range at `level` (0 for 50%, 1 for 90%): the share over every flight
/// compared, held by the calibration half's, as the collection's error cells are (ADR-332 §4).
fn range_cell(reports: &Reports, level: usize) -> Result<Cell, String> {
    let (share, pointer, flights) = range_share(reports, EVERY_FLIGHT, level)?;
    let (held, held_pointer, held_flights) = range_share(reports, CALIBRATION_HALF, level)?;
    let mut cell = measured(
        Tool::Hpr,
        share,
        2,
        flights,
        format!("{APOGEE_RANGES} {pointer}"),
    );
    cell.held_by = Some(Held {
        value: rounded(held, 2),
        count: held_flights,
        what: CALIBRATION_HALF.to_owned(),
        source: format!("{APOGEE_RANGES} {held_pointer}"),
    });
    Ok(cell)
}

/// The note under a range's row: what the run is, what the check holds, and where the bounds
/// are.
fn range_note(id: &str, cell: &Cell) -> Option<String> {
    let held = cell.held_by.as_ref()?;
    Some(format!(
        "**`{id}`**: each flight compared is flown {} times more with its inputs scattered \
         as `hpr mc` scatters them, on spreads stated before any count, and the logged apogee is \
         placed against that run's range; a sample that fails narrows its range, and a run left \
         with no range is a miss \
         ([the report](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/\
         reports/apogee-ranges.md), which gives each share's two-sided {}% Clopper–Pearson \
         bounds and each half; [ADR-386](https://github.com/nrdptel/fusionspace-eridanus/blob/\
         main/docs/decisions/0386-m2-8-in-two-the-ranges-coverage-measured-first.md)). The \
         scoreboard's check holds HPR Sim's cell by {}'s {:.2}% over {} flights, not by the \
         cell's own, so the held-out half alone can't block a change of model.",
        crate::apogee_ranges::thousands(hpr_validate::apogee_ranges::SAMPLES),
        crate::apogee_ranges::trimmed(100.0 * hpr_validate::apogee_ranges::BOUNDS_CONFIDENCE),
        held.what,
        held.value,
        held.count
    ))
}

/// The half of the collection's errors named `name` in the from-boost report, and its index.
fn boost_half<'a>(reports: &'a Reports, name: &str) -> Result<(&'a Value, usize), String> {
    let halves = reports
        .collection_boost
        .pointer("/predictions/halves")
        .and_then(Value::as_array)
        .ok_or_else(|| format!("{COLLECTION_BOOST} has no halves"))?;
    let index = halves
        .iter()
        .position(|half| half.get("name").and_then(Value::as_str) == Some(name))
        .ok_or_else(|| format!("{COLLECTION_BOOST} has no half named \"{name}\""))?;
    Ok((&halves[index], index))
}

/// The flights a half's errors count, checked to be every flight it predicts.
fn boost_flights(half: &Value, index: usize) -> Result<u64, String> {
    let flights = whole(half, COLLECTION_BOOST, "/every/flights")?;
    let predicted = whole(half, COLLECTION_BOOST, "/predicted")?;
    if flights != predicted || flights == 0 {
        return Err(format!(
            "{COLLECTION_BOOST} /predictions/halves/{index}: its errors count {flights} flights \
             of the {predicted} predicted"
        ));
    }
    Ok(flights)
}

/// HPR Sim's cell in `accuracy.from-boost`: the mean absolute error of the apogee predicted from
/// the log cut after burnout, over every flight [`FROM_BOOST_HALF`] predicts (ADR-329, ADR-330),
/// checked to count the half's predicted flights; and the note the page gives under the table:
/// which flights those are, the burn's counts, the forward simulation's error on them, and the
/// held-out half's.
fn from_boost(reports: &Reports) -> Result<(Cell, String), String> {
    let (half, index) = boost_half(reports, FROM_BOOST_HALF)?;
    let flights = boost_flights(half, index)?;
    let pointer = "/every/prediction_mean_absolute_percent";
    let cell = measured(
        Tool::Hpr,
        number(half, COLLECTION_BOOST, pointer)?,
        2,
        flights,
        format!("{COLLECTION_BOOST} /predictions/halves/{index}{pointer}"),
    );
    let forward = number(
        half,
        COLLECTION_BOOST,
        "/every/forward_mean_absolute_percent",
    )?;
    let (held, held_index) = boost_half(reports, FROM_BOOST_HELD_OUT)?;
    let held_flights = boost_flights(held, held_index)?;
    let held_prediction = number(held, COLLECTION_BOOST, pointer)?;
    let held_forward = number(
        held,
        COLLECTION_BOOST,
        "/every/forward_mean_absolute_percent",
    )?;
    let in_burn = whole(half, COLLECTION_BOOST, "/cut_in_burn")?;
    let burn_unknown = whole(half, COLLECTION_BOOST, "/cut_burn_unknown")?;
    let limit = hpr_flightdata::readings::TRANSONIC_SPEED_M_S;
    // The halves' names, from the constants the lookups use, name them in the note
    // (hyphenated for the held-out half).
    let held_name = FROM_BOOST_HELD_OUT.replace(' ', "-");
    let note = format!(
        "**`accuracy.from-boost`** counts only the flights the method can predict: the {flights} \
         of the {FROM_BOOST_HALF} half whose barometer's log was cut before its climb reached \
         {limit:.1} m/s ({:.0} ft/s), with enough of the log up to the cut to fit, among those the \
         forward report compares and flies in the day's ERA5 air; a faster climb gets no \
         prediction. Of the {flights} predicted flights, {in_burn} were cut less than the motor's \
         burn after liftoff, and for {burn_unknown} the motor's burn or the log's liftoff isn't \
         known. On those {flights} the forward simulation's mean absolute error is \
         {forward:.2}%. On the {held_flights} flights of the {held_name} half that were predicted (held out \
         from choices made after the seal, not blind) the prediction's is {held_prediction:.2}% and the \
         forward simulation's {held_forward:.2}%, shown on [the collection's \
         page]({BLOB}/{COLLECTION_BOOST_MD}) and not held.",
        limit / 0.3048
    );
    Ok((cell, note))
}

/// Why each other tool can't predict apogee from a log cut after burnout, read from its
/// documentation (ADR-257 §3, ADR-330): the tool, what the features record's `log` capability
/// says of it when this was read, and what its documentation shows. The page is the one that
/// cell cites; a change in the cell's answer fails the scoreboard until the reason is read
/// again, and the test pins the linked pages.
const FROM_BOOST_CANNOT: [(Tool, features::Has, &str); 2] = [
    (
        Tool::Openrocket,
        features::Has::No,
        "its documentation describes importing altimeter data only as a planned feature",
    ),
    (
        Tool::Rocketpy,
        features::Has::Yes,
        "its documentation describes a Flight Comparator, a log set beside a simulated flight \
         with their difference, but no fit to the log",
    ),
];

/// The features record's capability whose cells say whether a tool reads a flight log.
const LOG_CAPABILITY: &str = "log";
/// The features record's capability whose cells say whether a tool estimates fin flutter.
const FLUTTER_CAPABILITY: &str = "flutter";

/// Why OpenRocket has no fin flutter to score, from its guide's page of planned features (M2.11).
const FLUTTER_CANNOT: &str =
    "its guide, read on December 24, 2026, lists simulating fin flutter only as a planned feature";

/// A cell for a tool that can't do the row's task, its reason ending in a link to the page the
/// features record's `capability` cell cites for the tool, refused unless that cell still says
/// `has`; `row` is the scoreboard's row the reason was read for.
fn cannot_by_page(
    features: &features::Record,
    (capability, row): (&str, &str),
    tool: Tool,
    has: features::Has,
    reason: &str,
) -> Result<Cell, String> {
    let record = features::RECORD;
    let slug = tool.slug();
    let cell = features
        .capability
        .iter()
        .find(|candidate| candidate.id == capability)
        .and_then(|candidate| candidate.cell.iter().find(|cell| cell.tool == slug))
        .ok_or_else(|| format!("{record}: no `{capability}` cell for {slug}"))?;
    if cell.has != has {
        return Err(format!(
            "{record}: {slug}'s `{capability}` cell no longer says {has:?}: read its \
             documentation again for `{row}`"
        ));
    }
    let page = cell
        .source
        .as_deref()
        .ok_or_else(|| format!("{record}: {slug}'s `{capability}` cell cites no page"))?;
    let tool_record = features
        .tool
        .iter()
        .find(|candidate| candidate.id == slug)
        .ok_or_else(|| format!("{record} has no tool {slug}"))?;
    let source = tool_record
        .source
        .iter()
        .find(|source| source.id == page)
        .ok_or_else(|| format!("{record}: {slug} names no page \"{page}\""))?;
    Ok(Cell {
        tool,
        value: None,
        count: None,
        source: None,
        milestone: None,
        cannot: Some(format!(
            "can't: {reason} ([{}]({}))",
            source.title, source.url
        )),
        held_by: None,
    })
}

/// HPR Sim's largest flattering-side flutter error and RocketPy's on the same fins, from the
/// harness's report, each with the count of distinct designs; RocketPy's release checked to be the
/// column's. OpenRocket has no flutter to run.
fn flutter_cells(reports: &Reports, rocketpy: &str) -> Result<Vec<Cell>, String> {
    let harness = &reports.harness;
    let designs: BTreeSet<&str> = harness
        .pointer("/flutter/fins")
        .and_then(Value::as_array)
        .ok_or_else(|| format!("{HARNESS} scores no fin's flutter"))?
        .iter()
        .enumerate()
        .map(|(index, _)| text(harness, HARNESS, &format!("/flutter/fins/{index}/design")))
        .collect::<Result<_, _>>()?;
    let worst = |tool: Tool, index: usize, name: &str| -> Result<Cell, String> {
        let at = format!("/flutter/worst/{index}");
        let ran = text(harness, HARNESS, &format!("{at}/tool"))?;
        if ran != name {
            return Err(format!("{HARNESS} {at} is {ran}'s, not {name}'s"));
        }
        let pointer = format!("{at}/relative_error");
        Ok(measured(
            tool,
            100.0 * number(harness, HARNESS, &pointer)?,
            1,
            designs.len() as u64,
            format!("{HARNESS} {pointer}"),
        ))
    };
    Ok(vec![
        worst(Tool::Hpr, 0, "HPR Sim")?,
        cannot_by_page(
            &reports.features,
            (FLUTTER_CAPABILITY, "flutter.flattering"),
            Tool::Openrocket,
            features::Has::No,
            FLUTTER_CANNOT,
        )?,
        worst(Tool::Rocketpy, 1, rocketpy)?,
    ])
}

/// The note under a held-out row: what its flights are, and why the check doesn't hold it.
fn held_out_note(id: &str, flights: u64) -> String {
    format!(
        "**`{id}`**: the {flights} flights compared of the private collection's held-out half, \
         the part, a third in expectation, that no model, setting or correction may be tuned \
         on, chosen by a hash of each flight's id. Shown, not held: the check holds none of this \
         row's values or flight counts, so these flights can't veto a change of model, though a \
         measured cell must stay measured. They are held out, not blind: the errors over every \
         flight compared were published before the halves were sealed. A flight added to the \
         collection from now on is compared only once its prediction's hash has merged in an \
         earlier pull request \
         ([ADR-332](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/\
         0332-m2-7-in-two-the-halves-and-the-fits-guard-then-predictions-first.md))."
    )
}

/// The test that runs HPR Sim's step files.
const FIRST_ANSWER_TEST: &str = "crates/hpr-py/tests/test_first_answer.py";

/// The scoreboard of `reports`.
pub(crate) fn scoreboard(reports: &Reports) -> Result<Scoreboard, String> {
    use Tool::{Hpr, Openrocket, Rocketpy};
    let tools = tools(reports)?;
    let public = &reports.real_flights;
    let public_flights = whole(public, REAL_FLIGHTS, "/summary/flights")?;
    let (set, set_pointer, collection_flights) = every_flight(reports)?;
    let (calibration_set, calibration_pointer, calibration_flights) =
        fixture_set(reports, CALIBRATION_HALF)?;
    let (held_out_set, held_out_pointer, held_out_flights) = fixture_set(reports, HELD_OUT_HALF)?;
    // A cell over the held-out half, shown, not held (ADR-332 §4).
    let held_out = |field: &str, tool: Tool, key: &str| -> Result<Cell, String> {
        let pointer = format!("/{key}/{field}");
        Ok(measured(
            tool,
            number(held_out_set, FIXTURE_FLIGHTS, &pointer)?,
            2,
            held_out_flights,
            format!("{FIXTURE_FLIGHTS} {held_out_pointer}{pointer}"),
        ))
    };
    let percent = |axis, id: &str, label: &str, signed, worse, cells| Row {
        id: id.to_owned(),
        axis,
        label: label.to_owned(),
        unit: "%".to_owned(),
        decimals: 2,
        count_words: "over {n} flights".to_owned(),
        signed,
        worse,
        cells,
        note: None,
        shown_only: false,
    };
    let collection = |field: &str, tool: Tool, key: &str| -> Result<Cell, String> {
        let pointer = format!("/{key}/{field}");
        Ok(measured(
            tool,
            number(set, FIXTURE_FLIGHTS, &pointer)?,
            2,
            collection_flights,
            format!("{FIXTURE_FLIGHTS} {set_pointer}{pointer}"),
        ))
    };
    // HPR Sim's collection cells are held by the calibration half's numbers (ADR-332 §4).
    let held_collection = |field: &str| -> Result<Cell, String> {
        let pointer = format!("/hpr/{field}");
        let mut cell = collection(field, Hpr, "hpr")?;
        cell.held_by = Some(Held {
            value: rounded(number(calibration_set, FIXTURE_FLIGHTS, &pointer)?, 2),
            count: calibration_flights,
            what: CALIBRATION_HALF.to_owned(),
            source: format!("{FIXTURE_FLIGHTS} {calibration_pointer}{pointer}"),
        });
        Ok(cell)
    };
    // The note under a held collection row: what the ratchet holds, and why.
    let held_note = |id: &str, signed: bool, cell: &Cell| -> Option<String> {
        let held = cell.held_by.as_ref()?;
        let value = if signed {
            format!("{:+.2}%", held.value)
        } else {
            format!("{:.2}%", held.value)
        };
        Some(format!(
            "**`{id}`**: the scoreboard's check (see *How far to trust it*) holds HPR Sim's \
             cell by {}'s {value} over {} flights, not by the cell's own, so a worse error on \
             the held-out half alone can't block a change of model, though a drop in the cell's \
             flight count still does; the cell still shows every flight compared ([ADR-332](https://github.com/nrdptel/\
             fusionspace-eridanus/blob/main/docs/decisions/\
             0332-m2-7-in-two-the-halves-and-the-fits-guard-then-predictions-first.md)).",
            held.what, held.count
        ))
    };
    let (range_50, range_90) = (range_cell(reports, 0)?, range_cell(reports, 1)?);
    let public_cell = |pointer: &str| -> Result<Cell, String> {
        Ok(measured(
            Hpr,
            number(public, REAL_FLIGHTS, pointer)?,
            2,
            public_flights,
            format!("{REAL_FLIGHTS} {pointer}"),
        ))
    };

    let total = |key: &str| {
        whole(
            &reports.export_flights,
            EXPORT_FLIGHTS,
            &format!("/total/{key}"),
        )
    };
    let compared = total("compared")?;
    let within = total("within")?;
    let unmatched = total("unmatched")?;
    let designs = total("designs")?;
    let unread = total("unread")?;
    let refused_differently = total("refused_differently")?;
    let originals_opened = total("originals_opened")?;
    let exports_opened = total("exports_opened")?;
    let only_exports_opened = total("only_exports_opened")?;
    let changed = compared
        .checked_sub(within)
        .and_then(|outside| outside.checked_add(unmatched))
        .ok_or_else(|| format!("{EXPORT_FLIGHTS}: more within tolerance than compared"))?;
    // Designs that don't make the trip: HPR Sim can't read them, or OpenRocket opens one of the
    // original and the export but not the other, or refuses the two for different reasons.
    // `exports_opened` counts only designs whose original opened too.
    let failed = originals_opened
        .checked_sub(exports_opened)
        .and_then(|lost| lost.checked_add(only_exports_opened))
        .and_then(|lost| lost.checked_add(unread))
        .and_then(|lost| lost.checked_add(refused_differently))
        .ok_or_else(|| format!("{EXPORT_FLIGHTS}: its design counts don't add up"))?;
    let largest = number(
        &reports.export_flights,
        EXPORT_FLIGHTS,
        "/total/largest_percent",
    )?;
    let tolerance = number(
        &reports.export_flights,
        EXPORT_FLIGHTS,
        "/tolerance_percent",
    )?;
    let counted =
        |id: &str, label: String, words: &str, value: u64, count: u64, source: &str| Row {
            id: id.to_owned(),
            axis: Axis::Interop,
            label,
            unit: String::new(),
            decimals: 0,
            count_words: words.to_owned(),
            signed: false,
            worse: Worse::Higher,
            cells: vec![
                measured(
                    Openrocket,
                    exact(value),
                    0,
                    count,
                    format!("{EXPORT_FLIGHTS} {source}"),
                ),
                later(Rocketpy, "M2.9"),
            ],
            note: None,
            shown_only: false,
        };

    let (boost_cell, boost_note) = from_boost(reports)?;
    let accuracy_held = held_collection("mean_absolute_percent")?;
    let accuracy_note = held_note("accuracy.collection", false, &accuracy_held);
    let bias_held = held_collection("mean_percent")?;
    let bias_note = held_note("bias.collection", true, &bias_held);
    let mut rows = vec![
        percent(
            Axis::Accuracy,
            "accuracy.public",
            "Mean absolute apogee error, public logged flights",
            false,
            Worse::Higher,
            vec![
                public_cell("/summary/mean_absolute_apogee_error_percent")?,
                benchmark_cell(reports, "mean_absolute_error_percent")?,
                later(Rocketpy, "M2.9"),
            ],
        ),
        percent(
            Axis::Accuracy,
            "accuracy.collection",
            "Mean absolute apogee error, the private collection's logged flights",
            false,
            Worse::Higher,
            vec![
                accuracy_held,
                collection("mean_absolute_percent", Openrocket, "openrocket")?,
                later(Rocketpy, "M2.9"),
            ],
        )
        .with_note_if(accuracy_note),
        percent(
            Axis::Accuracy,
            "accuracy.held-out",
            "Mean absolute apogee error, held-out flights",
            false,
            Worse::Higher,
            vec![
                held_out("mean_absolute_percent", Hpr, "hpr")?,
                held_out("mean_absolute_percent", Openrocket, "openrocket")?,
                later(Rocketpy, "M2.9"),
            ],
        )
        .not_held()
        .with_note(held_out_note("accuracy.held-out", held_out_flights)),
        percent(
            Axis::Accuracy,
            "accuracy.supersonic",
            "Mean absolute apogee error, published flights past Mach 1",
            false,
            Worse::Higher,
            vec![
                later(Hpr, "M2.3c7"),
                later(Openrocket, "M2.9"),
                later(Rocketpy, "M2.9"),
            ],
        ),
        percent(
            Axis::Accuracy,
            "accuracy.from-boost",
            "Mean absolute error of the apogee predicted from the log cut after burnout, the \
             private collection's calibration-half flights it can predict",
            false,
            Worse::Higher,
            std::iter::once(Ok(boost_cell))
                .chain(FROM_BOOST_CANNOT.iter().map(|&(tool, has, reason)| {
                    let row = (LOG_CAPABILITY, "accuracy.from-boost");
                    cannot_by_page(&reports.features, row, tool, has, reason)
                }))
                .collect::<Result<Vec<_>, _>>()?,
        )
        .with_note(boost_note),
        percent(
            Axis::Bias,
            "bias.public",
            "Mean apogee error, public logged flights",
            true,
            Worse::FartherFromZero,
            vec![
                public_cell("/summary/mean_apogee_error_percent")?,
                benchmark_cell(reports, "mean_error_percent")?,
                later(Rocketpy, "M2.9"),
            ],
        ),
        percent(
            Axis::Bias,
            "bias.collection",
            "Mean apogee error, the private collection's logged flights",
            true,
            Worse::FartherFromZero,
            vec![
                bias_held,
                collection("mean_percent", Openrocket, "openrocket")?,
                later(Rocketpy, "M2.9"),
            ],
        )
        .with_note_if(bias_note),
        percent(
            Axis::Bias,
            "bias.held-out",
            "Mean apogee error, held-out flights",
            true,
            Worse::FartherFromZero,
            vec![
                held_out("mean_percent", Hpr, "hpr")?,
                held_out("mean_percent", Openrocket, "openrocket")?,
                later(Rocketpy, "M2.9"),
            ],
        )
        .not_held()
        .with_note(format!(
            "**`bias.held-out`**: the same {held_out_flights} flights as `accuracy.held-out`, \
             likewise shown, not held."
        )),
        percent(
            Axis::Uncertainty,
            "uncertainty.range-50",
            "Logged apogees inside the 50% range",
            false,
            Worse::FartherFrom { level: 50.0 },
            vec![
                range_50.clone(),
                later(Openrocket, "M2.9"),
                later(Rocketpy, "M2.9"),
            ],
        )
        .with_note_if(range_note("uncertainty.range-50", &range_50)),
        percent(
            Axis::Uncertainty,
            "uncertainty.range-90",
            "Logged apogees inside the 90% range",
            false,
            Worse::FartherFrom { level: 90.0 },
            vec![
                range_90.clone(),
                later(Openrocket, "M2.9"),
                later(Rocketpy, "M2.9"),
            ],
        )
        .with_note_if(range_note("uncertainty.range-90", &range_90)),
        Row {
            id: "flutter.flattering".to_owned(),
            axis: Axis::Flutter,
            label: "Largest error on the flattering side, over the published fins and wings whose \
                    flutter onset was measured"
                .to_owned(),
            unit: "%".to_owned(),
            decimals: 1,
            count_words: "over {n} designs".to_owned(),
            signed: true,
            worse: Worse::Higher,
            cells: flutter_cells(reports, &tools[&Rocketpy])?,
            note: None,
            shown_only: false,
        },
        Row {
            id: "speed.flight".to_owned(),
            axis: Axis::Speed,
            label: "One flight, pad to landing, on one reference machine".to_owned(),
            unit: " ms".to_owned(),
            decimals: 1,
            count_words: String::new(),
            signed: false,
            worse: Worse::NotGated,
            cells: vec![
                later(Hpr, "M2.9"),
                later(Openrocket, "M2.9"),
                later(Rocketpy, "M2.9"),
            ],
            note: None,
            shown_only: false,
        },
        counted(
            "interop.changed",
            format!(
                "Configurations whose apogee moves by more than {tolerance}%, or that fly only one \
                 way, after HPR Sim reads the tool's file and writes it back"
            ),
            "of {n}",
            changed,
            compared + unmatched,
            "/total: compared − within + unmatched",
        ),
        counted(
            "interop.failed",
            "Designs that don't make the trip: HPR Sim can't read them, or the tool opens one of \
             the original and the export but not the other, or refuses the two differently"
                .to_owned(),
            "of {n}",
            failed,
            designs,
            "/total: originals_opened − exports_opened + only_exports_opened + unread + \
             refused_differently",
        ),
        Row {
            id: "interop.largest".to_owned(),
            axis: Axis::Interop,
            label: "Largest apogee change through a round trip".to_owned(),
            unit: "%".to_owned(),
            decimals: 6,
            count_words: "over {n} configurations".to_owned(),
            signed: false,
            worse: Worse::Higher,
            cells: vec![
                measured(
                    Openrocket,
                    largest,
                    6,
                    compared,
                    format!("{EXPORT_FLIGHTS} /total/largest_percent"),
                ),
                later(Rocketpy, "M2.9"),
            ],
            note: None,
            shown_only: false,
        },
        Row {
            id: "features.count".to_owned(),
            axis: Axis::Features,
            label: "Capabilities of the simulator guide's comparison table that the tool has"
                .to_owned(),
            unit: String::new(),
            decimals: 0,
            count_words: "of {n}".to_owned(),
            signed: false,
            worse: Worse::Lower,
            cells: [Hpr, Openrocket, Rocketpy]
                .into_iter()
                .map(|tool| {
                    let has = reports.features.count(tool.slug());
                    measured(
                        tool,
                        exact(has as u64),
                        0,
                        reports.features.capability.len() as u64,
                        format!(
                            "{}: the capabilities whose {} cell says yes",
                            features::RECORD,
                            tool.slug()
                        ),
                    )
                })
                .collect(),
            note: None,
            shown_only: false,
        },
    ];
    rows.extend(step_rows(&reports.steps)?);
    Ok(Scoreboard {
        generated_by: "cargo xtask scoreboard".to_owned(),
        tools,
        rows,
        steps: reports.steps.tool.clone(),
    })
}

/// The steps rows (M0.11, ADR-241): one a way in and kind of step, each cell the steps of that
/// kind through the last task, or why the tool can't, with the steps to the last task it reaches.
fn step_rows(record: &steps::Record) -> Result<Vec<Row>, String> {
    use Tool::{Hpr, Openrocket, Rocketpy};
    const TO: &str = "to open a design, fly it and get its landing spread";
    let rows = [
        (
            "steps.command-line",
            Interface::CommandLine,
            StepKind::Command,
            format!("Commands typed at a command line {TO}"),
        ),
        (
            "steps.script",
            Interface::Script,
            StepKind::Line,
            format!("Script lines, one statement each and imports included, {TO}"),
        ),
        (
            "steps.window-clicks",
            Interface::Window,
            StepKind::Click,
            format!("Clicks in the tool's window {TO}"),
        ),
        (
            "steps.window-entries",
            Interface::Window,
            StepKind::Entry,
            "Entries typed into the tool's window on the way: file names, numbers".to_owned(),
        ),
    ];
    rows.into_iter()
        .map(|(id, interface, kind, label)| {
            let cells = [Hpr, Openrocket, Rocketpy]
                .into_iter()
                .map(|tool| step_cell(record, tool, interface, kind))
                .collect::<Result<Vec<_>, _>>()?;
            Ok(Row {
                id: id.to_owned(),
                axis: Axis::Steps,
                label,
                unit: String::new(),
                decimals: 0,
                count_words: String::new(),
                signed: false,
                worse: Worse::Higher,
                cells,
                note: None,
                shown_only: false,
            })
        })
        .collect()
}

/// One tool's cell in a steps row.
fn step_cell(
    record: &steps::Record,
    tool: Tool,
    interface: Interface,
    kind: StepKind,
) -> Result<Cell, String> {
    let of_tool = record
        .of(tool)
        .ok_or_else(|| format!("{}: no steps for {}", steps::STEPS, tool.slug()))?;
    let way = of_tool.way(interface).ok_or_else(|| {
        format!(
            "{}: {} has no {}",
            steps::STEPS,
            tool.slug(),
            interface.words()
        )
    })?;
    Ok(match way.outcome() {
        Outcome::Done(counts) => {
            let source = match (&way.file, &of_tool.release) {
                (Some(file), _) => format!("{file}, run by {FIRST_ANSWER_TEST}"),
                (None, Some(release)) => format!(
                    "{}: {}'s documentation for {release}, read {}",
                    steps::STEPS,
                    tool.slug(),
                    of_tool.counted_on
                ),
                (None, None) => format!("{}: {}", steps::STEPS, tool.slug()),
            };
            Cell {
                tool,
                value: Some(exact(u64::try_from(counts.of(kind)).unwrap_or(u64::MAX))),
                count: None,
                source: Some(source),
                milestone: None,
                cannot: None,
                held_by: None,
            }
        }
        Outcome::Cannot {
            reason,
            reached,
            milestone,
        } => Cell {
            tool,
            value: None,
            count: None,
            source: None,
            cannot: Some(match (reached, milestone.is_some()) {
                (_, true) => format!("can't yet: {reason}"),
                (Some((task, counts)), false) => format!(
                    "{} to {}, then can't: {reason}",
                    kind.words(counts.of(kind)),
                    task.words()
                ),
                (None, false) => format!("can't: {reason}"),
            }),
            milestone,
            held_by: None,
        },
    })
}

/// A value as the page prints it: its decimals, its sign where the row has one (a minus sign,
/// never a hyphen), and its unit.
fn value_text(row: &Row, value: f64) -> String {
    let decimals = usize::try_from(row.decimals).unwrap_or(usize::MAX);
    let digits = format!("{:.decimals$}", value.abs());
    let zero = !digits.chars().any(|c| c.is_ascii_digit() && c != '0');
    let sign = if zero {
        ""
    } else if value < 0.0 {
        "\u{2212}"
    } else if row.signed {
        "+"
    } else {
        ""
    };
    format!("{sign}{digits}{}", row.unit)
}

/// A count as the row words it after a value (`over 53 flights`), or `None` for a row that
/// prints none.
fn count_text(row: &Row, count: u64) -> Option<String> {
    (!row.count_words.is_empty()).then(|| row.count_words.replace("{n}", &count.to_string()))
}

/// A cell as the page prints it.
fn cell_text(row: &Row, cell: &Cell) -> String {
    match (cell.value, &cell.milestone) {
        (Some(value), _) => {
            let mut text = value_text(row, value);
            if let Some(words) = cell.count.and_then(|count| count_text(row, count)) {
                let _ = write!(text, " {words}");
            }
            text
        }
        (None, Some(milestone)) => match &cell.cannot {
            Some(cannot) => format!("{cannot}; {}", milestone_link(milestone)),
            None => format!("not measured: {}", milestone_link(milestone)),
        },
        (None, None) => match &cell.cannot {
            Some(cannot) => cannot.clone(),
            None => "not measured".to_owned(),
        },
    }
}

/// A link to a milestone's row on the records page, its words in the link.
fn milestone_link(milestone: &str) -> String {
    let anchor = milestone.to_ascii_lowercase().replace('.', "-");
    let words = milestone_words(milestone).unwrap_or("a milestone");
    format!(
        "[{milestone}, {words}](https://hpr.fusionspace.co/decisions-and-roadmap.html#{anchor})"
    )
}

/// What each milestone a cell waits on will do, in a few words; `None` for one the page doesn't
/// know, which [`check_milestones`] refuses.
fn milestone_words(milestone: &str) -> Option<&'static str> {
    Some(match milestone {
        "M0.8a" => "the simulator's guide",
        "M2.3c7" => "published flights past Mach 1",
        "M2.7" => "held-out flights",
        "M2.8" => "honest uncertainty",
        "M2.9" => "the other tools' cells",
        "M9.1" => "the desktop app",
        _ => return None,
    })
}

/// What an axis measures, in words, above its table.
fn axis_words(axis: Axis, hpr: &str) -> String {
    match axis {
        Axis::Accuracy => "How far each simulator's apogee lands from the logged one, its sign \
            dropped, averaged over the flights: the mean absolute error, per cent of the logged \
            apogee. The public flights are those with a published altimeter log: RocketPy's example \
            rockets and one rocket flown from its published OpenRocket design file; the private collection's are logged flights whose owners allow only \
            aggregates. Held-out flights are the part of the collection, a third in expectation, \
            that no model or setting may be tuned on (below the table). Predicted from the boost, the simulation is fitted to \
            a flight's own log, cut after motor burnout, then flown on to apogee ([apogee from \
            the boost](https://hpr.fusionspace.co/physics/flight-fit.html#apogee-from-the-boost)). \
            Since the prediction reads the flight's own log up to its cut, and covers only the \
            flights it can predict (below the table), its error isn't comparable with the rows \
            above it. The calibration half is the part of the collection a correction may be \
            tuned on."
            .to_owned(),
        Axis::Bias => "The same errors with their signs, averaged: above zero, the simulator's \
            apogee comes out higher than the log on average."
            .to_owned(),
        Axis::Uncertainty => "How often the logged apogee falls inside the range a simulator \
            predicts for it from a scattered run (a Monte Carlo): a 50% range should hold half \
            the logs, a 90% range nine in ten."
            .to_owned(),
        Axis::Flutter => format!(
            "How far a simulator's flutter speed lies above the airspeed at which a fin was measured \
             to begin fluttering, on the fin where it's furthest above, per cent of the measured \
             speed. Of a fin's several onsets, the one at the lowest dynamic pressure counts: that \
             is where the error is largest. Above zero, the simulator calls a speed safe at which \
             that fin fluttered. The fins are plates and wings from wind tunnels, rockets and a \
             dropped bomb, not hobby fins glued to a tube, and another fin may do worse ([how \
             {hpr}'s flutter was checked](https://hpr.fusionspace.co/physics/flutter.html#held-to-measurement)). A \
             design tested twice counts once."
        ),
        Axis::Speed => "Time on one machine, the same for every tool. Shown, never held, since \
            machines differ."
            .to_owned(),
        Axis::Interop => format!(
            "How well {hpr} reads each tool's design file and writes it back: the tool flies the \
             original and {hpr}'s copy, and the two are compared. So the numbers in the \
             OpenRocket column are {hpr}'s, through OpenRocket's file, and {hpr}'s own column \
             is n/a. A configuration is one of a design's motor choices; a design can have \
             several."
        ),
        Axis::Features => "How many of the capabilities listed in the simulator guide's \
            comparison table each tool has in full, each read from the tool's own documentation \
            ([Compared with other \
            simulators](https://hpr.fusionspace.co/simulator-compared.html)). The rows are the \
            project's choice, so the count leans toward what HPR Sim was built to do: read the \
            rows, not the count."
            .to_owned(),
        Axis::Steps => "How many steps it takes to open a design, fly it once and see its \
            apogee, and get its landing spread: where it may land, from many flights with their \
            inputs scattered (a [Monte \
            Carlo](https://hpr.fusionspace.co/glossary.html#monte-carlo) run). It starts fresh, \
            with the design's `.ork` file on disk. Each \
            command, script line, click and typed entry is a step, each kind counted apart; a step \
            that serves two tasks counts once. HPR Sim's are counted from files a test runs; the \
            other tools' from their documentation, listed one by one under *Steps, one by one* \
            below. A tool that can't do a task a way says so, with the steps to the last task it \
            reaches."
            .to_owned(),
    }
}

/// Who is ahead in a row between HPR Sim's value and another tool's, by the row's rule (lower
/// for speed): `Some(true)` when HPR Sim, `Some(false)` when the other, `None` when level.
fn hpr_ahead(row: &Row, hpr: f64, other: f64) -> Option<bool> {
    let rule = if row.worse == Worse::NotGated {
        Worse::Higher
    } else {
        row.worse
    };
    // `worse(old, new)`: whether `new` is the worse of the two.
    if rule.worse(hpr, other) {
        Some(true)
    } else if rule.worse(other, hpr) {
        Some(false)
    } else {
        None
    }
}

/// The opening summary: how many cells are measured, per tool, and each row where HPR Sim and
/// another tool are both measured, with which is ahead.
fn standing(scoreboard: &Scoreboard) -> String {
    let name = |tool: Tool| scoreboard.tools.get(&tool).map_or("?", String::as_str);
    let hpr = name(Tool::Hpr);
    let cells: Vec<&Cell> = scoreboard.rows.iter().flat_map(|row| &row.cells).collect();
    let measured = cells.iter().filter(|cell| cell.value.is_some()).count();
    let per_tool: Vec<String> = scoreboard
        .tools
        .iter()
        .map(|(tool, tool_name)| {
            let of_tool: Vec<_> = cells.iter().filter(|cell| cell.tool == *tool).collect();
            let done = of_tool.iter().filter(|cell| cell.value.is_some()).count();
            format!("{tool_name}'s {done} of {}", of_tool.len())
        })
        .collect();
    let mut both = Vec::new();
    for row in &scoreboard.rows {
        let Some(mine) = row.cells.iter().find(|cell| cell.tool == Tool::Hpr) else {
            continue;
        };
        let Some(mine) = mine.value else {
            // Where HPR Sim can't yet, what another tool does reach.
            if let Some(yet) = mine.cannot.as_deref() {
                for cell in row.cells.iter().filter(|cell| cell.tool != Tool::Hpr) {
                    let reached = match (&cell.value, &cell.cannot) {
                        (Some(value), _) => Some(value_text(row, *value)),
                        (None, Some(cannot)) if !cannot.starts_with("can't") => {
                            cannot.split(", then can't").next().map(str::to_owned)
                        }
                        _ => None,
                    };
                    if let Some(reached) = reached {
                        both.push(format!(
                            "`{}`, {hpr} {yet} and {} {reached}",
                            row.id,
                            name(cell.tool)
                        ));
                    }
                }
            }
            continue;
        };
        for cell in row.cells.iter().filter(|cell| cell.tool != Tool::Hpr) {
            let other = name(cell.tool);
            if cell.value.is_none() && cell.milestone.is_none() && cell.cannot.is_some() {
                both.push(format!(
                    "`{}`, {hpr} {} and {other} can't: {hpr} has a way, {other} none",
                    row.id,
                    value_text(row, mine)
                ));
                continue;
            }
            let Some(theirs) = cell.value else { continue };
            let verdict = match hpr_ahead(row, mine, theirs) {
                Some(true) => format!("{hpr} ahead"),
                Some(false) => format!("{other} ahead"),
                None => "level".to_owned(),
            };
            both.push(format!(
                "`{}`, {hpr} {} and {other} {}: {verdict}",
                row.id,
                value_text(row, mine),
                value_text(row, theirs)
            ));
        }
    }
    let cannot = |yet: bool| {
        cells
            .iter()
            .filter(|cell| {
                cell.value.is_none() && cell.cannot.is_some() && cell.milestone.is_some() == yet
            })
            .count()
    };
    let (cannot, cannot_yet) = (cannot(false), cannot(true));
    let mut text = format!(
        "**Where it stands.** {measured} of the {} cells below are measured: {}.",
        cells.len(),
        per_tool.join(", ")
    );
    if cannot + cannot_yet > 0 {
        let _ = write!(
            text,
            " {cannot} say another tool can't do the row's task that way, and {cannot_yet} that \
             {hpr} can't yet."
        );
    }
    if both.is_empty() {
        let _ = write!(text, " No row yet measures {hpr} and another tool both.");
    } else {
        let _ = write!(
            text,
            " Where {hpr} and another tool can be set side by side: {}.",
            both.join("; ")
        );
    }
    text
}

/// The page's list of every tool's steps, one by one, with where each comes from.
fn write_steps(page: &mut String, scoreboard: &Scoreboard) {
    if scoreboard.steps.is_empty() {
        return;
    }
    let _ = writeln!(page, "## Steps, one by one\n");
    let _ = writeln!(
        page,
        "Each step the steps rows count, from a fresh start: the tool installed and open, or a \
         terminal or a Python session, and the design's `.ork` file on disk with its motor \
         chosen (and, for OpenRocket, a simulation saved in it). Installing isn't counted. A \
         command is one command line, a script line one statement, a click one press of the \
         mouse (a double click is one) and an entry one value typed \
         ([ADR-241]({BLOB}/docs/decisions/0241-steps-to-a-first-answer.md), the rules). These \
         are counts of documented steps, not timings or a test with flyers.\n"
    );
    for tool in &scoreboard.steps {
        let name = match tool.tool {
            Tool::Hpr => "HPR Sim",
            Tool::Openrocket => "OpenRocket",
            Tool::Rocketpy => "RocketPy",
        };
        let _ = writeln!(page, "### {name}\n");
        match (&tool.release, &tool.released) {
            (Some(release), Some(released)) => {
                let _ = writeln!(
                    page,
                    "Counted on {} from the documentation of {name} {release}, released \
                     {released}.\n",
                    tool.counted_on
                );
            }
            _ => {
                let _ = writeln!(
                    page,
                    "Counted on {} from files a test runs on every change \
                     ([`{FIRST_ANSWER_TEST}`]({BLOB}/{FIRST_ANSWER_TEST})), so each step \
                     works.\n",
                    tool.counted_on
                );
            }
        }
        if let Some(note) = &tool.note {
            let _ = writeln!(page, "{note}\n");
        }
        let cite = |id: &str| -> String {
            match tool.source.iter().find(|source| source.id == id) {
                Some(source) => format!("[{}]({})", source.title, source.url),
                None => format!("[`{id}`]({BLOB}/{id})"),
            }
        };
        for way in &tool.way {
            let mut heading = way.interface.words().to_owned();
            if let Some(first) = heading.get_mut(..1) {
                first.make_ascii_uppercase();
            }
            if let Some(reason) = &way.cannot {
                let from = match (&way.source, &way.milestone) {
                    (Some(source), _) => cite(source),
                    (None, Some(milestone)) => milestone_link(milestone),
                    (None, None) => String::new(),
                };
                let _ = writeln!(page, "- **{heading}:** can't: {reason} ({from}).");
                continue;
            }
            match &way.file {
                Some(file) => {
                    let _ = writeln!(page, "- **{heading}** ({}):", cite(file));
                }
                None => {
                    let _ = writeln!(page, "- **{heading}:**");
                }
            }
            let mut number = 0;
            for section in &way.section {
                let tasks: Vec<&str> = section.tasks.iter().map(|task| task.words()).collect();
                let tasks = tasks.join(", ");
                if let Some(reason) = &section.cannot {
                    let from = section.source.as_deref().map(cite).unwrap_or_default();
                    let _ = writeln!(page, "  - *{tasks}:* can't: {reason} ({from}).");
                    continue;
                }
                let _ = writeln!(page, "  - *{tasks}:*");
                for step in &section.steps {
                    number += 1;
                    let kind = match step.kind {
                        StepKind::Command => "command",
                        StepKind::Line => "line",
                        StepKind::Click => "click",
                        StepKind::Entry => "entry",
                    };
                    let what = if matches!(step.kind, StepKind::Command | StepKind::Line) {
                        format!("`{}`", step.what)
                    } else {
                        step.what.clone()
                    };
                    if way.file.as_deref() == Some(step.source.as_str()) {
                        let _ = writeln!(page, "    {number}. {kind}: {what}");
                    } else {
                        let _ = writeln!(
                            page,
                            "    {number}. {kind}: {what} ({}).",
                            cite(&step.source)
                        );
                    }
                }
            }
        }
        page.push('\n');
    }
}

/// The open issues the page warns of ([`known_issues`]), on each of HPR Sim's cells that is
/// measured and that each bears on: [#674] and [#1403] on the public flights' rows, whose flights
/// include ones whose altimeter is assumed, compared first and predicted first; [#675] on the
/// flutter row, whose fins aren't a hobby rocket's; [#676] and [#667] on every real flight's
/// apogee error, public, private and past Mach 1 once measured; and [#1774] on the apogee
/// predicted from the boost cut. Another tool's cells are its own model's, and aren't covered.
///
/// [#674]: known_issues::ASSUMED_ALTIMETER
/// [#675]: known_issues::NO_HOBBY_FIN_MEASURED
/// [#1403]: known_issues::ASSUMED_ALTIMETER_PREDICTED_FIRST
/// [#676]: known_issues::NOT_HELD_OUT
/// [#667]: known_issues::BASE_UNDER_POWER
/// [#1774]: known_issues::BOOST_CUT_LONG_RUN
fn page_issues(scoreboard: &Scoreboard) -> Vec<Warning> {
    use hpr_validate::real_flight::assumed_altimeters;
    let measured = |ids: &[&str]| -> Vec<String> {
        scoreboard
            .rows
            .iter()
            .filter(|row| {
                ids.contains(&row.id.as_str())
                    && row
                        .cells
                        .iter()
                        .any(|cell| cell.tool == Tool::Hpr && cell.value.is_some())
            })
            .map(|row| format!("`{}.hpr`", row.id))
            .collect()
    };
    let cells = |cells: &[String]| {
        let cells: Vec<&str> = cells.iter().map(String::as_str).collect();
        known_issues::joined(&cells)
    };
    let public = measured(&["accuracy.public", "bias.public"]);
    let collection = measured(&[
        "accuracy.collection",
        "bias.collection",
        "accuracy.held-out",
        "bias.held-out",
    ]);
    let supersonic = measured(&["accuracy.supersonic"]);
    let boost = measured(&["accuracy.from-boost"]);
    let flutter = measured(&["flutter.flattering"]);
    let mut warnings = Vec::new();
    let compared = assumed_altimeters(false);
    if !public.is_empty() && !compared.is_empty() {
        warnings.push(Warning::new(
            known_issues::ASSUMED_ALTIMETER,
            format!(
                "{}, whose flights include {}",
                cells(&public),
                known_issues::joined(&compared)
            ),
        ));
    }
    if !flutter.is_empty() {
        warnings.push(Warning::new(
            known_issues::NO_HOBBY_FIN_MEASURED,
            cells(&flutter),
        ));
    }
    let every: Vec<String> = [public.clone(), collection, supersonic, boost.clone()].concat();
    if !every.is_empty() {
        warnings.push(Warning::new(known_issues::NOT_HELD_OUT, cells(&every)));
    }
    let predicted = assumed_altimeters(true);
    if !public.is_empty() && !predicted.is_empty() {
        warnings.push(Warning::new(
            known_issues::ASSUMED_ALTIMETER_PREDICTED_FIRST,
            format!(
                "{}, whose flights include {}",
                cells(&public),
                known_issues::joined(&predicted)
            ),
        ));
    }
    if !every.is_empty() {
        warnings.push(Warning::new(
            known_issues::BASE_UNDER_POWER,
            format!(
                "{}. OpenRocket keeps the whole base too, on a coefficient of its own",
                cells(&every)
            ),
        ));
    }
    if !boost.is_empty() {
        warnings.push(Warning::new(
            known_issues::BOOST_CUT_LONG_RUN,
            cells(&boost),
        ));
    }
    warnings
}

/// The scoreboard's page.
pub(crate) fn render(scoreboard: &Scoreboard) -> String {
    let names: Vec<&str> = scoreboard.tools.values().map(String::as_str).collect();
    let hpr = scoreboard.tools.get(&Tool::Hpr).map_or("?", String::as_str);
    let mut page = String::new();
    let _ = writeln!(page, "# The scoreboard\n");
    let _ = writeln!(
        page,
        "{hpr} against {}, axis by axis, by the project's standard: never worse than the best \
         comparable tool on any axis it measures \
         ([ADR-209](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0209-the-2026-10-08-best-on-the-market-measured.md), \
         the decision record that set it). Generated by `{}` from the committed reports: each \
         number is read from the report and key the sources below name, rounded as printed; a \
         cell no report measures yet says so and links the milestone that will.\n",
        names.get(1..).unwrap_or_default().join(" and "),
        scoreboard.generated_by
    );
    let _ = writeln!(page, "{}\n", standing(scoreboard));
    let _ = writeln!(
        page,
        "> **How far to trust it.** A cell is exactly as good as the report it comes from. Errors \
         are each simulator's apogee less the logged one, over the logged one; the private \
         collection's are aggregates of flights whose designs and logs are not public. A check \
         fails when one of {hpr}'s numbers gets worse than this page, or counts fewer flights or \
         designs, or a measured cell is no longer measured, unless an accepted decision record \
         names that cell and the release the change ships in \
         ([ADR-240](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0240-the-scoreboard.md), \
         how the check works). The other tools' numbers are shown, not held, and so are speed and the held-out rows' values and counts.\n"
    );
    let mut milestones: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    for row in &scoreboard.rows {
        for cell in &row.cells {
            if let Some(milestone) = &cell.milestone {
                milestones
                    .entry(milestone.as_str())
                    .or_default()
                    .push(format!("`{}.{}`", row.id, cell.tool.slug()));
            }
        }
    }
    let _ = writeln!(page, "## Reading it\n");
    let _ = writeln!(
        page,
        "- **A cell's id** is its row's and its tool's, such as `accuracy.public.hpr`: the name a \
         decision record uses to accept a worse number."
    );
    let _ = writeln!(
        page,
        "- **Ahead** compares two printed numbers and says nothing of chance. On the few public \
         flights a lead may be luck: [the open benchmark's report](benchmark.md) gives the \
         interval on the lead in mean absolute error."
    );
    let _ = writeln!(
        page,
        "- **Not measured** means no committed report measures the cell yet; its link names the \
         milestone that will. Those milestones, and the cells each fills:"
    );
    for (milestone, ids) in &milestones {
        let _ = writeln!(
            page,
            "  - {}: {}.",
            milestone_link(milestone),
            ids.join(", ")
        );
    }
    let _ = writeln!(
        page,
        "- **can't** means the tool has no way to do the row's task that way, by the documentation \
         the cell cites, or for the steps rows by the source *Steps, one by one* names; **can't \
         yet** is {hpr}'s, with the milestone that brings it."
    );
    let _ = writeln!(
        page,
        "- **n/a:** a round-trip row measures {hpr} reading and writing another tool's file, so \
         {hpr} has no cell of its own there.\n"
    );
    page.push_str(&known_issues::section(&page_issues(scoreboard)));
    for (index, row) in scoreboard.rows.iter().enumerate() {
        if index == 0 || scoreboard.rows[index - 1].axis != row.axis {
            let _ = writeln!(page, "## {}\n", row.axis.heading());
            let _ = writeln!(page, "{}\n", axis_words(row.axis, hpr));
            let _ = writeln!(page, "| measure | better | {} |", names.join(" | "));
            let _ = writeln!(page, "|---|---|{}", "---:|".repeat(names.len()));
        }
        let cells: Vec<String> = scoreboard
            .tools
            .keys()
            .map(|tool| {
                row.cells
                    .iter()
                    .find(|cell| cell.tool == *tool)
                    .map_or_else(|| "n/a".to_owned(), |cell| cell_text(row, cell))
            })
            .collect();
        let _ = writeln!(
            page,
            "| {} (`{}`) | {} | {} |",
            row.label,
            row.id,
            if row.shown_only {
                format!("{}, not held", row.worse.words())
            } else {
                row.worse.words()
            },
            cells.join(" | ")
        );
        if scoreboard
            .rows
            .get(index + 1)
            .is_none_or(|next| next.axis != row.axis)
        {
            page.push('\n');
            for note in scoreboard
                .rows
                .iter()
                .filter(|other| other.axis == row.axis)
                .filter_map(|other| other.note.as_deref())
            {
                let _ = writeln!(page, "{note}\n");
            }
        }
    }
    write_steps(&mut page, scoreboard);
    let _ = writeln!(page, "## Sources\n");
    for row in &scoreboard.rows {
        for cell in &row.cells {
            if let Some(source) = &cell.source {
                let _ = writeln!(page, "- `{}.{}`: `{source}`", row.id, cell.tool.slug());
            }
            if let Some(held) = &cell.held_by {
                let _ = writeln!(
                    page,
                    "- `{}.{}`, held by {}: `{}`",
                    row.id,
                    cell.tool.slug(),
                    held.what,
                    held.source
                );
            }
        }
    }
    let _ = writeln!(page, "\n## Credits\n");
    let _ = writeln!(page, "{FLIGHT_DATA_CREDIT}\n");
    let _ = writeln!(page, "{ERA5_CREDIT}");
    page
}

#[cfg(test)]
mod tests {
    use super::*;

    /// M10.2b20 (ADR-420), and M2.6 for #633: the page warns of #674 and #1403 on the public
    /// flights' cells, of #676 and #667 on those, the collection's, the held-out flights' and the
    /// apogee predicted from the boost, and of #1774 on that last (#1979, fixed, no longer), each
    /// while its cell is measured; an unmeasured cell warns of nothing.
    #[test]
    fn the_page_warns_of_each_issue_on_hpr_s_measured_cells() {
        let (_, _, committed) = committed();
        let on = |scoreboard: &Scoreboard, number: u32| {
            page_issues(scoreboard)
                .into_iter()
                .find(|warning| warning.issue.number == number)
                .map(|warning| warning.on)
        };
        assert_eq!(
            on(&committed, 674).as_deref(),
            Some(
                "`accuracy.public.hpr` and `bias.public.hpr`, whose flights include bella-lui, \
                 cavour, genesis and lince"
            )
        );
        assert_eq!(
            on(&committed, 1403).as_deref(),
            Some(
                "`accuracy.public.hpr` and `bias.public.hpr`, whose flights include astra, \
                 andromeda and erebus-11"
            )
        );
        assert_eq!(
            on(&committed, 676).as_deref(),
            Some(
                "`accuracy.public.hpr`, `bias.public.hpr`, `accuracy.collection.hpr`, \
                 `accuracy.held-out.hpr`, `bias.collection.hpr`, `bias.held-out.hpr` and \
                 `accuracy.from-boost.hpr`"
            )
        );
        assert_eq!(
            on(&committed, 1774).as_deref(),
            Some("`accuracy.from-boost.hpr`")
        );
        assert_eq!(on(&committed, 1979), None);
        assert_eq!(
            on(&committed, 675).as_deref(),
            Some("`flutter.flattering.hpr`")
        );
        assert_eq!(
            on(&committed, 667).as_deref(),
            Some(
                "`accuracy.public.hpr`, `bias.public.hpr`, `accuracy.collection.hpr`, \
                 `accuracy.held-out.hpr`, `bias.collection.hpr`, `bias.held-out.hpr` and \
                 `accuracy.from-boost.hpr`. OpenRocket keeps the whole base too, on a coefficient of \
                 its own"
            )
        );
        let page = render(&committed);
        let section = page.find("## Known issues").expect("the section");
        assert!(section < page.find("## Accuracy").expect("the first axis"));
        // The other side: each of those cells unmeasured.
        let mut unmeasured = committed.clone();
        for row in &mut unmeasured.rows {
            if ["accuracy.", "bias.", "flutter."]
                .iter()
                .any(|axis| row.id.starts_with(axis))
            {
                for cell in &mut row.cells {
                    if cell.tool == Tool::Hpr {
                        cell.value = None;
                    }
                }
            }
        }
        assert!(page_issues(&unmeasured).is_empty());
        assert!(!render(&unmeasured).contains("## Known issues"));
        // The boost's cell alone measured: only its three.
        let mut boost = unmeasured.clone();
        let row = boost
            .rows
            .iter_mut()
            .find(|row| row.id == "accuracy.from-boost")
            .expect("the row");
        row.cells[0].value = Some(3.0);
        let numbers: Vec<u32> = page_issues(&boost)
            .iter()
            .map(|warning| warning.issue.number)
            .collect();
        assert_eq!(numbers, [676, 667, 1774]);
    }

    /// Every measured cell of HPR Sim's on the accuracy and bias axes is a real flight's apogee
    /// error, so #676 covers it. Every unmeasured cell is measured here first, so a row added there
    /// fails until `page_issues` lists it, and `accuracy.supersonic` is covered before M2.3c7
    /// measures it.
    #[test]
    fn every_measured_accuracy_or_bias_cell_of_hpr_s_is_covered_by_676() {
        let (_, _, mut scoreboard) = committed();
        for row in &mut scoreboard.rows {
            for cell in &mut row.cells {
                if cell.tool == Tool::Hpr && cell.value.is_none() && cell.cannot.is_none() {
                    cell.value = Some(1.0);
                }
            }
        }
        let covered = page_issues(&scoreboard)
            .into_iter()
            .find(|warning| warning.issue.number == 676)
            .map(|warning| warning.on)
            .unwrap_or_default();
        let mut checked = Vec::new();
        for row in &scoreboard.rows {
            if matches!(row.axis, Axis::Accuracy | Axis::Bias)
                && row
                    .cells
                    .iter()
                    .any(|c| c.tool == Tool::Hpr && c.value.is_some())
            {
                let cell = format!("`{}.hpr`", row.id);
                assert!(covered.contains(&cell), "{cell}: not covered by #676");
                checked.push(row.id.clone());
            }
        }
        assert!(
            checked.iter().any(|id| id == "accuracy.supersonic"),
            "{checked:?}"
        );
    }

    /// The committed reports and scoreboard.
    fn committed() -> (std::path::PathBuf, Reports, Scoreboard) {
        let root = crate::designs::root().expect("the repository root");
        let reports = Reports::read(&root).expect("the committed reports");
        let committed = read_committed(&root)
            .expect("the committed scoreboard")
            .expect("a committed scoreboard");
        (root, reports, committed)
    }

    /// The live check: the committed scoreboard is no worse than the committed reports give, and
    /// current, and each unmeasured cell's milestone is open.
    #[test]
    fn the_committed_scoreboard_holds() {
        let root = crate::designs::root().expect("the repository root");
        check_committed(&root, None).expect("the committed scoreboard holds");
    }

    /// Every row has a cell per tool except the round trips', which have none for HPR Sim, and
    /// every axis ADR-209 §3 names has a row.
    #[test]
    fn every_axis_has_a_row_and_every_tool_a_cell() {
        let (_, reports, _) = committed();
        let scoreboard = scoreboard(&reports).expect("the scoreboard");
        for axis in [
            Axis::Accuracy,
            Axis::Bias,
            Axis::Uncertainty,
            Axis::Flutter,
            Axis::Speed,
            Axis::Interop,
            Axis::Features,
            Axis::Steps,
        ] {
            assert!(
                scoreboard.rows.iter().any(|row| row.axis == axis),
                "{axis:?}"
            );
        }
        let mut ids = BTreeSet::new();
        for row in &scoreboard.rows {
            assert!(ids.insert(row.id.clone()), "{} twice", row.id);
            let tools: Vec<Tool> = row.cells.iter().map(|cell| cell.tool).collect();
            let expected = if row.axis == Axis::Interop {
                vec![Tool::Openrocket, Tool::Rocketpy]
            } else {
                vec![Tool::Hpr, Tool::Openrocket, Tool::Rocketpy]
            };
            assert_eq!(tools, expected, "{}", row.id);
        }
    }

    /// `accuracy.from-boost` reads the calibration half wherever it stands in the report and
    /// holds it; a worse held-out error doesn't fail the check; its note gives the burn's
    /// counts, the forward simulation's error on the same flights and the held-out half's, from
    /// the report; a count
    /// that isn't the half's predicted flights, a page the features record doesn't have, or a
    /// changed `log` cell fails; the other tools' cells link their pages.
    #[test]
    fn the_from_boost_row_reads_the_calibration_half() {
        let (root, mut reports, committed) = committed();
        let release = next_release(&root).expect("the release");
        let none = BTreeSet::new();
        let row = |board: &Scoreboard| {
            board
                .rows
                .iter()
                .find(|row| row.id == "accuracy.from-boost")
                .cloned()
                .expect("the row")
        };
        let halves = reports
            .collection_boost
            .pointer("/predictions/halves")
            .and_then(Value::as_array)
            .cloned()
            .expect("the halves");
        let calibration = halves
            .iter()
            .find(|half| half["name"] == FROM_BOOST_HALF)
            .expect("the calibration half");
        let held_out = halves
            .iter()
            .find(|half| half["name"] == FROM_BOOST_HELD_OUT)
            .expect("the held-out half");
        let pma = "/every/prediction_mean_absolute_percent";
        let value = number(calibration, COLLECTION_BOOST, pma).expect("the error");
        let flights = whole(calibration, COLLECTION_BOOST, "/every/flights").expect("flights");
        assert_ne!(
            rounded(value, 2),
            rounded(
                number(held_out, COLLECTION_BOOST, pma).expect("held out"),
                2
            ),
            "the halves' errors must differ for this test to tell them apart"
        );

        let built = row(&scoreboard(&reports).expect("the scoreboard"));
        assert_eq!(built, row(&committed), "the committed row is the built one");
        let mine = &built.cells[0];
        assert_eq!(mine.tool, Tool::Hpr);
        assert_eq!(mine.value, Some(rounded(value, 2)));
        assert_eq!(mine.count, Some(flights));
        let note = built.note.as_deref().expect("the note");
        // Each figure in the sentence that names its half, so a swap between the halves fails.
        let fma = "/every/forward_mean_absolute_percent";
        let figure = |half: &Value, key: &str| {
            format!("{:.2}%", number(half, COLLECTION_BOOST, key).expect(key))
        };
        let held_flights = whole(held_out, COLLECTION_BOOST, "/every/flights").expect("flights");
        assert_ne!(
            flights, held_flights,
            "the halves' counts must differ to tell them apart"
        );
        assert_ne!(
            figure(calibration, fma),
            figure(held_out, fma),
            "the halves' forward errors must differ to tell them apart"
        );
        for sentence in [
            format!("the {flights} of the calibration half whose barometer's log"),
            format!(
                "On those {flights} the forward simulation's mean absolute error is {}.",
                figure(calibration, fma)
            ),
            format!(
                "On the {held_flights} flights of the held-out half that were predicted (held out \
                 from choices made after the seal, not blind) the prediction's is {} and the \
                 forward simulation's {},",
                figure(held_out, pma),
                figure(held_out, fma)
            ),
        ] {
            assert!(note.contains(&sentence), "{sentence} in {note}");
        }
        assert!(note.contains("227.7 m/s (747 ft/s)"), "{note}");
        let count = |key: &str| whole(calibration, COLLECTION_BOOST, key).expect(key);
        let counts = format!(
            "Of the {flights} predicted flights, {} were cut less than the motor's burn after \
             liftoff, and for {} the motor's burn",
            count("/cut_in_burn"),
            count("/cut_burn_unknown")
        );
        assert!(note.contains(&counts), "{counts} in {note}");
        for (cell, url) in built.cells[1..].iter().zip([
            "https://openrocket.readthedocs.io/en/latest/introduction/\
             features.html#planned-future-features",
            "https://docs.rocketpy.org/en/latest/user/flight_comparator.html",
        ]) {
            let cannot = cell.cannot.as_deref().expect("can't");
            assert!(cannot.starts_with("can't: "), "{cannot}");
            assert!(cannot.ends_with(&format!("]({url}))")), "{cannot}");
            assert_eq!((cell.value, &cell.milestone), (None, &None));
        }

        // The halves swapped in the report: still the calibration half's.
        let original = reports.collection_boost.clone();
        let swapped: Vec<Value> = halves.iter().rev().cloned().collect();
        *reports
            .collection_boost
            .pointer_mut("/predictions/halves")
            .expect("the halves") = swapped.into();
        assert_eq!(
            row(&scoreboard(&reports).expect("the scoreboard")).cells[0].value,
            Some(rounded(value, 2))
        );
        reports.collection_boost = original.clone();

        // A worse held-out error moves nothing; a worse calibration error fails the gate.
        let index = |name: &str| {
            halves
                .iter()
                .position(|half| half["name"] == name)
                .expect("the half")
        };
        let at = |name: &str, key: &str| format!("/predictions/halves/{}{key}", index(name));
        *reports
            .collection_boost
            .pointer_mut(&at(FROM_BOOST_HELD_OUT, pma))
            .expect("held out") = 99.0.into();
        gate(
            &committed,
            &scoreboard(&reports).expect("the scoreboard"),
            &release,
            &none,
        )
        .expect("the held-out half isn't held");
        reports.collection_boost = original.clone();
        *reports
            .collection_boost
            .pointer_mut(&at(FROM_BOOST_HALF, pma))
            .expect("calibration") = (value + 0.01).into();
        let error = gate(
            &committed,
            &scoreboard(&reports).expect("the scoreboard"),
            &release,
            &none,
        )
        .expect_err("worse fails");
        assert!(error.contains("accuracy.from-boost.hpr"), "{error}");
        reports.collection_boost = original.clone();

        // Errors over fewer flights than the half predicts.
        *reports
            .collection_boost
            .pointer_mut(&at(FROM_BOOST_HALF, "/every/flights"))
            .expect("flights") = (flights - 1).into();
        let error = scoreboard(&reports).expect_err("a short count fails");
        assert!(error.contains("predicted"), "{error}");
        reports.collection_boost = original;

        // A `log` cell that no longer says what was read.
        let features = reports.features.clone();
        for capability in &mut reports.features.capability {
            if capability.id == LOG_CAPABILITY {
                for cell in &mut capability.cell {
                    if cell.tool == "openrocket" {
                        cell.has = features::Has::Yes;
                    }
                }
            }
        }
        let error = scoreboard(&reports).expect_err("a changed log cell fails");
        assert!(error.contains("openrocket's `log` cell"), "{error}");
        reports.features = features;

        // A page the features record doesn't have.
        for tool in &mut reports.features.tool {
            tool.source.retain(|source| source.id != "comparator");
        }
        let error = scoreboard(&reports).expect_err("a missing page fails");
        assert!(error.contains("comparator"), "{error}");
    }

    /// `flutter.flattering` reads the harness's flutter section: HPR Sim's largest flattering
    /// error and RocketPy's, over the designs, not the wings; a worse error fails the check and a
    /// smaller one doesn't; a design lost fails it; another release of RocketPy, or a report
    /// without the section, is refused; OpenRocket's cell links the page that lists flutter as
    /// planned, and fails once the features record says otherwise.
    #[test]
    fn the_flutter_row_reads_the_harness() {
        let (root, mut reports, committed) = committed();
        let release = next_release(&root).expect("the release");
        let none = BTreeSet::new();
        let built = scoreboard(&reports).expect("the scoreboard");
        let row = built
            .rows
            .iter()
            .find(|row| row.id == "flutter.flattering")
            .expect("the row");
        let worst =
            |at: &str| 100.0 * number(&reports.harness, HARNESS, at).expect("the harness's number");
        let [mine, openrocket, rocketpy] = &row.cells[..] else {
            panic!("three cells");
        };
        assert_eq!(
            mine.value,
            Some(rounded(worst("/flutter/worst/0/relative_error"), 1))
        );
        assert_eq!(
            rocketpy.value,
            Some(rounded(worst("/flutter/worst/1/relative_error"), 1))
        );
        assert_eq!((mine.count, rocketpy.count), (Some(85), Some(85)));
        let cannot = openrocket.cannot.as_deref().expect("can't");
        assert!(cannot.starts_with("can't: its guide, read on"), "{cannot}");
        assert!(
            cannot.ends_with("features.html#planned-future-features))"),
            "{cannot}"
        );
        assert_eq!(hpr_ahead(row, 80.6, 155.3), Some(true));

        let original = reports.harness.clone();
        let pointer = "/flutter/worst/0/relative_error";
        let value = number(&original, HARNESS, pointer).expect("the error");
        let set = |reports: &mut Reports, at: &str, to: Value| {
            *reports.harness.pointer_mut(at).expect("the key") = to;
        };
        set(&mut reports, pointer, (value + 0.002).into());
        let worse = scoreboard(&reports).expect("the scoreboard");
        let error = gate(&committed, &worse, &release, &none).expect_err("worse fails");
        assert!(error.contains("flutter.flattering.hpr"), "{error}");
        set(&mut reports, pointer, (value - 0.002).into());
        let better = scoreboard(&reports).expect("the scoreboard");
        gate(&committed, &better, &release, &none).expect("better passes");
        reports.harness = original.clone();

        reports.harness["flutter"]["fins"]
            .as_array_mut()
            .expect("the fins")
            .remove(0);
        let fewer = scoreboard(&reports).expect("the scoreboard");
        let error = gate(&committed, &fewer, &release, &none).expect_err("a lost design fails");
        assert!(error.contains("flutter.flattering.hpr"), "{error}");
        reports.harness = original.clone();

        set(&mut reports, "/flutter/worst/1/tool", "RocketPy 0.1".into());
        let error = scoreboard(&reports).expect_err("another release");
        assert!(error.contains("RocketPy 0.1"), "{error}");
        reports.harness = original.clone();
        reports
            .harness
            .as_object_mut()
            .expect("an object")
            .remove("flutter");
        assert!(scoreboard(&reports).is_err());
        reports.harness = original;

        for capability in &mut reports.features.capability {
            if capability.id == FLUTTER_CAPABILITY {
                for cell in &mut capability.cell {
                    if cell.tool == "openrocket" {
                        cell.has = features::Has::Yes;
                    }
                }
            }
        }
        let error = scoreboard(&reports).expect_err("a changed flutter cell fails");
        assert!(error.contains("openrocket's `flutter` cell"), "{error}");
    }

    /// The collection rows are held by the calibration half (ADR-332 §4): a worse number over
    /// every flight with the calibration half's unchanged, which only the held-out half can do,
    /// shows in the cell and fails nothing; a worse calibration half fails; and against a
    /// scoreboard from before the hold, the cells' own values are compared.
    #[test]
    fn the_collection_rows_are_held_by_the_calibration_half() {
        let (root, reports, committed) = committed();
        let release = next_release(&root).expect("the release");
        let none = BTreeSet::new();
        let every = every_flight(&reports).expect("every flight").1;
        let calibration = fixture_set(&reports, CALIBRATION_HALF)
            .expect("the calibration half")
            .1;
        assert_ne!(every, calibration);
        let row = |board: &Scoreboard, id: &str| -> Cell {
            board
                .rows
                .iter()
                .find(|row| row.id == id)
                .and_then(|row| row.cells.iter().find(|cell| cell.tool == Tool::Hpr))
                .cloned()
                .expect("the cell")
        };
        let held = row(&committed, "accuracy.collection")
            .held_by
            .expect("held by the calibration half");
        assert_eq!(
            held.source,
            format!("{FIXTURE_FLIGHTS} {calibration}/hpr/mean_absolute_percent")
        );
        assert!(row(&committed, "bias.collection").held_by.is_some());
        // One number in the fixture report moved by `step`, the scoreboard built again.
        let changed = |pointer: &str, step: &dyn Fn(f64) -> f64| -> Scoreboard {
            let mut reports = Reports::read(&root).expect("the committed reports");
            let value = number(&reports.fixture_flights, FIXTURE_FLIGHTS, pointer).expect("it");
            *reports
                .fixture_flights
                .pointer_mut(pointer)
                .expect("the number") = step(value).into();
            scoreboard(&reports).expect("the scoreboard")
        };
        // Worse by one printed step: a higher error, or a bias farther from zero.
        let worse = |set: &str, field: &str| -> Scoreboard {
            changed(&format!("{set}/hpr/{field}"), &|value| {
                value + 0.01 * value.signum()
            })
        };

        // The whole collection's numbers worse, the calibration half's not: shown, not held.
        for (id, field) in [
            ("accuracy.collection", "mean_absolute_percent"),
            ("bias.collection", "mean_percent"),
        ] {
            let moved = worse(&every, field);
            let was = row(&committed, id).value.expect("measured");
            let shown = row(&moved, id).value.expect("measured");
            assert!(shown.abs() > was.abs(), "{id}: {was} → {shown}");
            assert!(gate(&committed, &moved, &release, &none).is_ok(), "{id}");
        }

        // The calibration half's worse: refused, and said to be the calibration half's.
        for (id, field) in [
            ("accuracy.collection.hpr", "mean_absolute_percent"),
            ("bias.collection.hpr", "mean_percent"),
        ] {
            let error = gate(&committed, &worse(&calibration, field), &release, &none)
                .expect_err("a worse calibration half fails");
            assert!(error.contains(id), "{error}");
            assert!(error.contains("on the calibration half"), "{error}");
        }

        // Fewer flights, in the calibration half or in the cell's own count (a held-out flight
        // left out): refused, though no value is worse.
        let fewer = |set: &str| -> Scoreboard {
            let mut reports = Reports::read(&root).expect("the committed reports");
            for key in ["/flights", "/hpr/n", "/openrocket/n"] {
                let at = format!("{set}{key}");
                let n = whole(&reports.fixture_flights, FIXTURE_FLIGHTS, &at).expect("a count");
                *reports.fixture_flights.pointer_mut(&at).expect("a count") = (n - 1).into();
            }
            // The ranges' report counts the same flights, set by set, in the same order.
            let at = format!("{set}/coverage/flights");
            let n = whole(&reports.apogee_ranges, APOGEE_RANGES, &at).expect("a count");
            *reports.apogee_ranges.pointer_mut(&at).expect("a count") = (n - 1).into();
            scoreboard(&reports).expect("the scoreboard")
        };
        for set in [&calibration, &every] {
            let error =
                gate(&committed, &fewer(set), &release, &none).expect_err("fewer flights fail");
            for id in [
                "accuracy.collection.hpr",
                "bias.collection.hpr",
                "uncertainty.range-50.hpr",
                "uncertainty.range-90.hpr",
            ] {
                assert!(error.contains(id), "{set}: {error}");
            }
            // The calibration half's count is named as its; the cell's own count isn't.
            let half = error.contains("on the calibration half");
            assert_eq!(half, set == &calibration, "{set}: {error}");
        }

        // Against a scoreboard that held the cells' own values, those are compared.
        let mut before = committed.clone();
        for cell in before.rows.iter_mut().flat_map(|row| row.cells.iter_mut()) {
            cell.held_by = None;
        }
        let moved = worse(&every, "mean_absolute_percent");
        let error = gate(&before, &moved, &release, &none).expect_err("the cell's own, worse");
        assert!(error.contains("accuracy.collection.hpr"), "{error}");
    }

    /// The held-out rows are measured from the fixture report's held-out half, HPR Sim's and
    /// OpenRocket's cells over its flights, and shown, not held: a worse held-out error, or
    /// fewer held-out flights, fails nothing (ADR-332 §4), while a row that holds still fails.
    #[test]
    fn the_held_out_rows_are_shown_not_held() {
        let (root, reports, committed) = committed();
        let release = next_release(&root).expect("the release");
        let none = BTreeSet::new();
        let (_, pointer, flights) = fixture_set(&reports, HELD_OUT_HALF).expect("the half");
        // Only the held-out rows are shown only: any other row so marked would lose its ratchet.
        let shown: Vec<&str> = committed
            .rows
            .iter()
            .filter(|row| row.shown_only)
            .map(|row| row.id.as_str())
            .collect();
        assert_eq!(shown, ["accuracy.held-out", "bias.held-out"]);
        // A measured held-out cell no longer measured still fails.
        let mut unmeasured = committed.clone();
        for row in unmeasured.rows.iter_mut().filter(|row| row.shown_only) {
            row.cells[0].value = None;
        }
        let error = gate(&committed, &unmeasured, &release, &none).expect_err("unmeasured");
        assert!(error.contains("accuracy.held-out.hpr"), "{error}");
        for (id, field) in [
            ("accuracy.held-out", "mean_absolute_percent"),
            ("bias.held-out", "mean_percent"),
        ] {
            let row = committed
                .rows
                .iter()
                .find(|row| row.id == id)
                .expect("the row");
            assert!(row.shown_only, "{id}");
            assert!(!row.holds(Tool::Hpr), "{id}");
            for (tool, key) in [(Tool::Hpr, "hpr"), (Tool::Openrocket, "openrocket")] {
                let cell = row.cells.iter().find(|c| c.tool == tool).expect("the cell");
                assert!(cell.value.is_some(), "{id}: {key} measured");
                assert_eq!(cell.count, Some(flights), "{id}");
                assert_eq!(
                    cell.source.as_deref(),
                    Some(format!("{FIXTURE_FLIGHTS} {pointer}/{key}/{field}").as_str())
                );
            }
        }
        // The held-out half worse, or smaller, each alone: shown, nothing fails; the same rows
        // held, each fails.
        let worse = |reports: &mut Reports| {
            for field in ["mean_absolute_percent", "mean_percent"] {
                let at = format!("{pointer}/hpr/{field}");
                let value = number(&reports.fixture_flights, FIXTURE_FLIGHTS, &at).expect("it");
                *reports.fixture_flights.pointer_mut(&at).expect("it") =
                    (value + 5.0 * value.signum()).into();
            }
        };
        let smaller = |reports: &mut Reports| {
            for key in ["/flights", "/hpr/n", "/openrocket/n"] {
                let at = format!("{pointer}{key}");
                let n = whole(&reports.fixture_flights, FIXTURE_FLIGHTS, &at).expect("a count");
                *reports.fixture_flights.pointer_mut(&at).expect("a count") = (n - 1).into();
            }
        };
        for what in ["worse", "smaller"] {
            let mut reports = Reports::read(&root).expect("the committed reports");
            if what == "worse" {
                worse(&mut reports);
            } else {
                smaller(&mut reports);
            }
            let moved = scoreboard(&reports).expect("the scoreboard");
            assert_ne!(moved, committed, "{what}");
            assert!(gate(&committed, &moved, &release, &none).is_ok(), "{what}");
            let mut holding = committed.clone();
            let mut moved_held = moved;
            for board in [&mut holding, &mut moved_held] {
                for row in &mut board.rows {
                    row.shown_only = false;
                }
            }
            let error = gate(&holding, &moved_held, &release, &none).expect_err(what);
            assert!(error.contains("accuracy.held-out.hpr"), "{what}: {error}");
            assert!(error.contains("bias.held-out.hpr"), "{what}: {error}");
        }
    }

    /// A worse HPR Sim number in a report fails the gate, for each kind of rule that holds a
    /// measured cell today; a better one passes.
    #[test]
    fn a_report_that_worsens_a_number_fails() {
        let (root, mut reports, committed) = committed();
        let release = next_release(&root).expect("the release");
        let none = BTreeSet::new();
        let real = reports.real_flights.clone();
        let fixture = reports.fixture_flights.clone();
        let export = reports.export_flights.clone();
        let set = every_flight(&reports).expect("the set").1;
        // HPR Sim's collection cells are held by the calibration half (ADR-332 §4).
        let calibration = fixture_set(&reports, CALIBRATION_HALF)
            .expect("the calibration half")
            .1;

        // A higher mean absolute error, by one printed step.
        let pointer = "/summary/mean_absolute_apogee_error_percent";
        let value = number(&real, REAL_FLIGHTS, pointer).expect("the error");
        *reports
            .real_flights
            .pointer_mut(pointer)
            .expect("the error") = (value + 0.01).into();
        let worse = scoreboard(&reports).expect("the scoreboard");
        let error = gate(&committed, &worse, &release, &none).expect_err("worse fails");
        assert!(error.contains("accuracy.public.hpr"), "{error}");
        // A lower one passes.
        *reports
            .real_flights
            .pointer_mut(pointer)
            .expect("the error") = (value - 0.01).into();
        let better = scoreboard(&reports).expect("the scoreboard");
        gate(&committed, &better, &release, &none).expect("better passes");
        reports.real_flights = real;

        // A bias farther from zero on the other side.
        let pointer = format!("{calibration}/hpr/mean_percent");
        let value = number(&fixture, FIXTURE_FLIGHTS, &pointer).expect("the bias");
        *reports
            .fixture_flights
            .pointer_mut(&pointer)
            .expect("the bias") = (-(value.abs() + 0.01)).into();
        let worse = scoreboard(&reports).expect("the scoreboard");
        let error = gate(&committed, &worse, &release, &none).expect_err("worse fails");
        assert!(error.contains("bias.collection.hpr"), "{error}");
        // The same size on the other side is no worse.
        *reports
            .fixture_flights
            .pointer_mut(&pointer)
            .expect("the bias") = (-value).into();
        let mirrored = scoreboard(&reports).expect("the scoreboard");
        gate(&committed, &mirrored, &release, &none).expect("the same size passes");
        reports.fixture_flights = fixture.clone();

        // A round trip that loses a configuration.
        let within = whole(&export, EXPORT_FLIGHTS, "/total/within").expect("within");
        *reports
            .export_flights
            .pointer_mut("/total/within")
            .expect("within") = (within - 1).into();
        let worse = scoreboard(&reports).expect("the scoreboard");
        let error = gate(&committed, &worse, &release, &none).expect_err("worse fails");
        assert!(error.contains("interop.changed.openrocket"), "{error}");
        reports.export_flights = export;

        // OpenRocket's own number getting worse is shown, not held.
        let pointer = format!("{set}/openrocket/mean_absolute_percent");
        let value = number(&fixture, FIXTURE_FLIGHTS, &pointer).expect("the error");
        *reports
            .fixture_flights
            .pointer_mut(&pointer)
            .expect("the error") = (value + 1.0).into();
        let theirs = scoreboard(&reports).expect("the scoreboard");
        gate(&committed, &theirs, &release, &none).expect("another tool's number is shown");
    }

    /// A change below the printed precision is no change.
    #[test]
    fn a_change_below_the_printed_precision_passes() {
        let (root, mut reports, committed) = committed();
        let release = next_release(&root).expect("the release");
        let pointer = "/summary/mean_absolute_apogee_error_percent";
        let value = number(&reports.real_flights, REAL_FLIGHTS, pointer).expect("the error");
        let printed = rounded(value, 2);
        // Just under the next printed step, without crossing it.
        *reports
            .real_flights
            .pointer_mut(pointer)
            .expect("the error") = (printed + 0.004_9).into();
        let nudged = scoreboard(&reports).expect("the scoreboard");
        gate(&committed, &nudged, &release, &BTreeSet::new()).expect("same printed value");
    }

    /// A measured cell that is no longer measured fails, in any column.
    #[test]
    fn a_measured_cell_turned_not_measured_fails() {
        let (root, reports, committed) = committed();
        let release = next_release(&root).expect("the release");
        let mut new = scoreboard(&reports).expect("the scoreboard");
        let row = new
            .rows
            .iter_mut()
            .find(|row| row.id == "accuracy.collection")
            .expect("the row");
        for cell in &mut row.cells {
            if cell.tool == Tool::Openrocket {
                *cell = later(Tool::Openrocket, "M2.3c3");
            }
        }
        let error = gate(&committed, &new, &release, &BTreeSet::new()).expect_err("dropped fails");
        assert!(error.contains("accuracy.collection.openrocket"), "{error}");
        new.rows.retain(|row| row.id != "bias.public");
        let error = gate(&committed, &new, &release, &BTreeSet::new()).expect_err("dropped fails");
        assert!(error.contains("bias.public.hpr"), "{error}");
    }

    /// An accepted ADR naming the cell and the next release lets a worsening through; the wrong
    /// release, another cell, or an ADR not accepted doesn't.
    #[test]
    fn only_an_accepted_adr_naming_the_cell_and_release_accepts_it() {
        let (root, mut reports, committed) = committed();
        let release = next_release(&root).expect("the release");
        let pointer = "/summary/mean_absolute_apogee_error_percent";
        let value = number(&reports.real_flights, REAL_FLIGHTS, pointer).expect("the error");
        *reports
            .real_flights
            .pointer_mut(pointer)
            .expect("the error") = (value + 1.0).into();
        let worse = scoreboard(&reports).expect("the scoreboard");
        let adr = |status: &str, line: &str| -> BTreeSet<(String, String)> {
            acceptances(&format!(
                "# ADR-999: x\n\n- **Status:** {status}\n\n{line}\n"
            ))
            .into_iter()
            .collect()
        };
        let line = format!("- **Scoreboard:** `accuracy.public.hpr` worse in release {release}.");
        let lines = gate(&committed, &worse, &release, &adr("accepted", &line)).expect("accepted");
        assert_eq!(lines.len(), 1, "{lines:?}");
        assert!(gate(&committed, &worse, &release, &adr("proposed", &line)).is_err());
        let other = "- **Scoreboard:** `accuracy.public.hpr` worse in release 9.9.";
        assert!(gate(&committed, &worse, &release, &adr("accepted", other)).is_err());
        let cell = format!("- **Scoreboard:** `bias.public.hpr` worse in release {release}.");
        assert!(gate(&committed, &worse, &release, &adr("accepted", &cell)).is_err());
        let prose = format!("The scoreboard's `accuracy.public.hpr` in release {release}.");
        assert!(gate(&committed, &worse, &release, &adr("accepted", &prose)).is_err());
    }

    /// The writer needs its mark: a missing scoreboard is refused unless `--first` says none was
    /// ever committed, and `--first` is refused when one is there.
    #[test]
    fn the_writer_needs_its_mark() {
        let (_, _, committed) = committed();
        assert!(mark(None, false).is_err());
        assert_eq!(mark(None, true), Ok(None));
        assert!(mark(Some(committed.clone()), true).is_err());
        assert_eq!(mark(Some(committed.clone()), false), Ok(Some(committed)));
    }

    /// CI holds the scoreboard to the checked-out commit's first parent, which the checkout
    /// fixes, and never to main fetched as the step runs: a merge landing mid-run made the older
    /// commit read as worse than main (issue #1426).
    #[test]
    fn ci_holds_the_scoreboard_to_the_checkout_s_own_parent() {
        let root = crate::designs::root().unwrap();
        let ci = fs::read_to_string(root.join(".github/workflows/ci.yml")).unwrap();
        let ci = ci.replace("\r\n", "\n");
        let checks: Vec<&str> = ci
            .lines()
            .filter(|l| l.contains("scoreboard --check"))
            .collect();
        assert_eq!(checks.len(), 1, "{checks:?}");
        assert!(
            checks[0].ends_with("scoreboard --check --against HEAD^1"),
            "{}",
            checks[0]
        );
        assert!(ci.contains("        run: git fetch --no-tags --depth=2 origin \"$GITHUB_SHA\"\n"));
        assert!(
            !ci.contains("refs/remotes/origin/main"),
            "main fetched afresh"
        );
    }

    /// A revision git doesn't know fails rather than comparing with nothing; one it knows gives
    /// the scoreboard committed there, or none before the first. Run in a repository of its own,
    /// since CI's checkouts hold one commit, the scoreboard already in it.
    #[test]
    fn the_check_against_a_revision_fails_closed() {
        let (_, _, committed) = committed();
        let repo = std::env::temp_dir().join(format!("scoreboard-at-{}", std::process::id()));
        let _ = fs::remove_dir_all(&repo);
        fs::create_dir_all(repo.join("validation/reports")).expect("a scratch repository");
        let git = |args: &[&str]| {
            let output = Command::new("git")
                .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid"])
                .args(["-c", "commit.gpgsign=false"])
                .args(args)
                .current_dir(&repo)
                .output()
                .expect("git");
            assert!(output.status.success(), "git {args:?}: {output:?}");
        };
        git(&["init", "--quiet"]);
        fs::write(repo.join("README"), "x\n").expect("a file");
        git(&["add", "README"]);
        git(&["commit", "--quiet", "-m", "before the scoreboard"]);
        git(&["tag", "before"]);
        let json = serde_json::to_string_pretty(&committed).expect("json");
        fs::write(repo.join(SCOREBOARD_JSON), json).expect("the scoreboard");
        git(&["add", SCOREBOARD_JSON]);
        git(&["commit", "--quiet", "-m", "the scoreboard"]);

        let error = scoreboard_at(&repo, "no-such-revision").expect_err("unknown");
        assert!(error.contains("no revision"), "{error}");
        assert_eq!(scoreboard_at(&repo, "before"), Ok(None));
        assert_eq!(scoreboard_at(&repo, "HEAD"), Ok(Some(committed)));
        let _ = fs::remove_dir_all(&repo);
    }

    /// A held number made better by counting fewer flights is worse; another tool's isn't held.
    #[test]
    fn fewer_flights_is_worse() {
        let (root, mut reports, committed) = committed();
        let release = next_release(&root).expect("the release");
        let flights = whole(&reports.real_flights, REAL_FLIGHTS, "/summary/flights").expect("n");
        *reports
            .real_flights
            .pointer_mut("/summary/flights")
            .expect("n") = (flights - 1).into();
        let fewer = scoreboard(&reports).expect("the scoreboard");
        let error = gate(&committed, &fewer, &release, &BTreeSet::new()).expect_err("fewer fails");
        assert!(error.contains("accuracy.public.hpr"), "{error}");
        assert!(
            error.contains(&format!("over {} flights", flights - 1)),
            "{error}"
        );
        *reports
            .real_flights
            .pointer_mut("/summary/flights")
            .expect("n") = (flights + 1).into();
        let more = scoreboard(&reports).expect("the scoreboard");
        gate(&committed, &more, &release, &BTreeSet::new()).expect("more passes");
    }

    /// Values are stored as the page prints them, by formatting, not by scaling.
    #[test]
    fn values_round_as_printed() {
        assert_eq!(rounded(2.675, 2).to_string(), format!("{:.2}", 2.675_f64));
        assert_eq!(rounded(0.125, 2).to_string(), format!("{:.2}", 0.125_f64));
        assert_eq!(rounded(5e-7, 6), 0.0);
        assert_eq!(rounded(0.000_191, 6), 0.000_191);
    }

    /// Who is ahead, by each row's rule: the lower error, the bias nearer zero, the coverage
    /// nearer its level, the lower time.
    #[test]
    fn the_standing_names_who_is_ahead() {
        let (_, reports, _) = committed();
        let board = scoreboard(&reports).expect("the scoreboard");
        let row = |id: &str| board.rows.iter().find(|row| row.id == id).expect("the row");
        assert_eq!(
            hpr_ahead(row("accuracy.collection"), 12.95, 12.02),
            Some(false)
        );
        assert_eq!(
            hpr_ahead(row("accuracy.collection"), 12.02, 12.95),
            Some(true)
        );
        assert_eq!(hpr_ahead(row("bias.collection"), -7.0, 8.0), Some(true));
        assert_eq!(hpr_ahead(row("bias.collection"), 8.0, -8.0), None);
        assert_eq!(
            hpr_ahead(row("uncertainty.range-90"), 85.0, 96.0),
            Some(true)
        );
        assert_eq!(hpr_ahead(row("speed.flight"), 2.0, 3.0), Some(true));
        // The committed collection rows, both measured: the page says who leads each.
        let mine = |id: &str, tool: Tool| {
            row(id)
                .cells
                .iter()
                .find(|c| c.tool == tool)
                .and_then(|c| c.value)
                .expect("measured")
        };
        let text = standing(&board);
        for id in ["accuracy.collection", "bias.collection"] {
            let ahead = hpr_ahead(row(id), mine(id, Tool::Hpr), mine(id, Tool::Openrocket));
            let leader = match ahead {
                Some(true) => "HPR Sim ahead",
                Some(false) => "OpenRocket 24.12 ahead",
                None => "level",
            };
            assert!(text.contains(&format!("`{id}`")), "{text}");
            let after = text
                .split(&format!("`{id}`"))
                .nth(1)
                .expect("the row's entry");
            let entry = after.split(';').next().expect("its verdict");
            assert!(entry.contains(leader), "{id}: {entry}");
        }
    }

    /// The next release is the version's next minor.
    #[test]
    fn the_next_release_is_the_next_minor() {
        assert_eq!(release_after("0.1.0").as_deref(), Some("0.2"));
        assert_eq!(release_after("1.9.3").as_deref(), Some("1.10"));
        assert_eq!(release_after("x"), None);
    }

    /// An unmeasured cell's milestone must be open in the roadmap.
    #[test]
    fn an_unmeasured_cell_needs_an_open_milestone() {
        let (_, reports, _) = committed();
        let scoreboard = scoreboard(&reports).expect("the scoreboard");
        let open = "- [ ] **M0.8a x\n  - [ ] **M2.3c7 x\n\
                    - [ ] **M2.7 x\n- [ ] [blocked] **M2.9 x\n- [ ] **M9.1 x\n";
        check_milestones(&scoreboard, open).expect("all open");
        // A cell a tool can't fill needs no milestone, but a measured one can't say it can't.
        let cant = |cell: &Cell| cell.cannot.is_some() && cell.milestone.is_none();
        assert!(scoreboard.rows.iter().flat_map(|row| &row.cells).any(cant));
        let mut both = scoreboard.clone();
        let measured = both
            .rows
            .iter_mut()
            .flat_map(|row| &mut row.cells)
            .find(|cell| cell.value.is_some())
            .expect("a measured cell");
        measured.cannot = Some("x".to_owned());
        let error = check_milestones(&both, open).expect_err("measured and can't");
        assert!(
            error.contains("measured, yet says the tool can't"),
            "{error}"
        );
        // HPR Sim's own *can't* is only until a milestone: without one it fails.
        let mut unnamed = scoreboard.clone();
        let hpr_cant = unnamed
            .rows
            .iter_mut()
            .flat_map(|row| &mut row.cells)
            .find(|cell| cell.tool == Tool::Hpr && cell.cannot.is_some())
            .expect("HPR Sim's window cell");
        hpr_cant.milestone = None;
        let error = check_milestones(&unnamed, open).expect_err("HPR Sim can't, no milestone");
        assert!(error.contains("names no milestone"), "{error}");
        let closed = open.replace("- [ ] **M9.1", "- [x] **M9.1");
        let error = check_milestones(&scoreboard, &closed).expect_err("M9.1 closed");
        assert!(error.contains("steps.window-clicks.hpr"), "{error}");
        let closed = open.replace("- [ ] **M2.3c7", "- [x] **M2.3c7");
        let error = check_milestones(&scoreboard, &closed).expect_err("M2.3c7 closed");
        assert!(error.contains("accuracy.supersonic.hpr"), "{error}");
        // A milestone the page has no words for fails, open or not.
        let mut unknown = scoreboard.clone();
        let unmeasured = unknown
            .rows
            .iter_mut()
            .find(|row| row.id == "accuracy.supersonic")
            .expect("an unmeasured row");
        assert_eq!(unmeasured.cells[0].value, None);
        unmeasured.cells[0].milestone = Some("M9.99".to_owned());
        let open = format!("{open}- [ ] **M9.99 x\n");
        let error = check_milestones(&unknown, &open).expect_err("no words");
        assert!(error.contains("M9.99"), "{error}");
    }

    /// The two range cells read the ranges' report (M2.8a, ADR-386): the share over every flight
    /// compared, held by the calibration half's. A calibration half's share farther from its
    /// level fails, one nearer it doesn't, a share over every flight that moves alone is shown
    /// and fails nothing, and a ranges' report that counts other flights than the collection's
    /// report builds no scoreboard.
    #[test]
    fn the_range_cells_read_the_ranges_report() {
        let (root, reports, committed) = committed();
        let release = next_release(&root).expect("the release");
        let none = BTreeSet::new();
        let cell = |board: &Scoreboard, id: &str| -> Cell {
            board
                .rows
                .iter()
                .find(|row| row.id == id)
                .and_then(|row| row.cells.iter().find(|cell| cell.tool == Tool::Hpr))
                .cloned()
                .expect("the cell")
        };
        // One share of the ranges' report moved by `step` points, the scoreboard built again.
        let moved = |pointer: &str, step: f64| -> Scoreboard {
            let mut reports = Reports::read(&root).expect("the committed reports");
            let value = number(&reports.apogee_ranges, APOGEE_RANGES, pointer).expect("a share");
            *reports
                .apogee_ranges
                .pointer_mut(pointer)
                .expect("the share") = (value + step).into();
            scoreboard(&reports).expect("the scoreboard")
        };
        for (id, level, percent) in [
            ("uncertainty.range-50", 0, 50.0),
            ("uncertainty.range-90", 1, 90.0),
        ] {
            let (share, pointer, flights) =
                range_share(&reports, EVERY_FLIGHT, level).expect("every flight's share");
            let (held, held_pointer, held_flights) =
                range_share(&reports, CALIBRATION_HALF, level).expect("the calibration half's");
            assert_ne!(pointer, held_pointer);
            assert!(held_flights < flights, "{held_flights} of {flights}");
            let shown = cell(&committed, id);
            assert_eq!(shown.value, Some(share), "{id}");
            assert_eq!(
                shown.source,
                Some(format!("{APOGEE_RANGES} {pointer}")),
                "{id}"
            );
            let by = shown.held_by.expect("held by the calibration half");
            assert_eq!(by.value, held, "{id}");
            assert_eq!(by.source, format!("{APOGEE_RANGES} {held_pointer}"), "{id}");
            // Farther from the level, whichever side the share is on: refused, as the half's.
            let away = if held < percent { -0.01 } else { 0.01 };
            let error = gate(&committed, &moved(&held_pointer, away), &release, &none)
                .expect_err("a calibration half farther from its level fails");
            assert!(error.contains(&format!("{id}.hpr")), "{error}");
            assert!(error.contains("on the calibration half"), "{error}");
            // Nearer the level: nothing fails.
            assert!(
                gate(&committed, &moved(&held_pointer, -away), &release, &none).is_ok(),
                "{id}"
            );
            // Past the level by more than it was short of it: farther, so refused.
            let past = 2.0 * (percent - held) + away.signum() * -0.01;
            let error = gate(&committed, &moved(&held_pointer, past), &release, &none)
                .expect_err("a share past its level by more than it was short fails");
            assert!(error.contains(&format!("{id}.hpr")), "{error}");
            // Every flight's share alone, which only the held-out half can move: shown, not held.
            let alone = moved(&pointer, away);
            assert_ne!(cell(&alone, id).value, Some(share), "{id}");
            assert!(gate(&committed, &alone, &release, &none).is_ok(), "{id}");
        }
        // The two reports count their sets' flights apart: no scoreboard.
        let mut apart = Reports::read(&root).expect("the committed reports");
        let (_, pointer, flights) =
            range_share(&apart, CALIBRATION_HALF, 0).expect("the calibration half's");
        let at = pointer.replace("/levels/0/held_percent", "/flights");
        *apart.apogee_ranges.pointer_mut(&at).expect("its count") = (flights - 1).into();
        let error = scoreboard(&apart).expect_err("counts that differ fail");
        assert!(
            error.contains(&format!(
                "the calibration half counts {} flights, {FIXTURE_FLIGHTS} {flights}",
                flights - 1
            )),
            "{error}"
        );
    }

    /// A worse rule at its edges.
    #[test]
    fn worse_rules() {
        assert!(Worse::Higher.worse(1.0, 1.01));
        assert!(!Worse::Higher.worse(1.0, 1.0));
        assert!(Worse::Lower.worse(3.0, 2.0));
        assert!(Worse::FartherFromZero.worse(-1.0, 1.01));
        assert!(!Worse::FartherFromZero.worse(-1.0, 1.0));
        let fifty = Worse::FartherFrom { level: 50.0 };
        assert!(fifty.worse(52.0, 47.0));
        assert!(!fifty.worse(47.0, 53.0));
        assert!(!Worse::NotGated.worse(1.0, 100.0));
    }

    /// The page prints a minus sign, a plus on a signed row, and no sign on a printed zero.
    #[test]
    fn values_print_signs() {
        let (_, reports, _) = committed();
        let scoreboard = scoreboard(&reports).expect("the scoreboard");
        let bias = scoreboard
            .rows
            .iter()
            .find(|r| r.id == "bias.public")
            .expect("the row");
        assert_eq!(value_text(bias, -0.25), "\u{2212}0.25%");
        assert_eq!(value_text(bias, 8.73), "+8.73%");
        assert_eq!(value_text(bias, -0.001), "0.00%");
    }
}
