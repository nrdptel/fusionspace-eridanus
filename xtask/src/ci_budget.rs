//! `cargo xtask ci-budget`: the time budget for CI and the gate, checked before a pull request
//! opens (M0.16a3, [ADR-149] amended 2026-11-03 and 2026-11-04).
//!
//! The budget: a pull request's CI within 20 minutes, counted as its longest job's run, a wait
//! for a runner apart; a passing full `scripts/gate.sh` within 30 minutes on the Mac; and the
//! flight censuses whole each night on main. A pull request's own run hasn't finished when the
//! check runs, so three records stand in for it:
//!
//! 1. **The gate.** The newest passing full run in the gate's history (`gate-history.tsv` in the
//!    git directory, or `$HPR_GATE_HISTORY`, as `scripts/gate.sh` writes it) at the branch's
//!    head (`HEAD`, or `--head <commit>`) or a commit on it since it left `origin/main`. Over
//!    1,800 s fails. A branch with no such run yet is a note: the gate is asked for before a
//!    merge.
//! 2. **A pull request's jobs.** Main's last passing CI run that ran a pull request's jobs: one
//!    started by a push, or by hand without `full`, in which no `census` job ran (ADR-149 §2) and
//!    `types` did. A run that skipped `types` changed research notes alone, so most of its checks
//!    ran no step; the check reads the run before it. A job whose run, from `started_at` to
//!    `completed_at`, passes 1,200 s fails, unless the branch repairs the jobs: a passing run
//!    started by hand without `full` on the branch's own head, holding every commit of main as
//!    GitHub has it, with every job within 1,200 s, stands in for main's ([ADR-383]). Only the
//!    head's own run counts: a change of pages alone can move the site's jobs. Without that, no
//!    split of a job main's runs found over the budget could open. The night's jobs are a full
//!    run's, not a pull request's; they are printed, not held.
//! 3. **The night.** A passing run on main, nightly or started by hand with `full`, in which every
//!    `census` job and `fit intervals` passed, made within the last 26 hours by its first
//!    attempt's time (a re-run of an old night's failed jobs is no new night). None fails,
//!    unless the branch repairs the night: a full run started by hand on the branch's own head
//!    that passed whole stands in for main's ([ADR-365], decision 6). The run's commit must
//!    hold every commit of main, as GitHub has it, and a run on an earlier commit of the
//!    branch counts only while pages alone changed since ([`speaks_for`]). Without that, no
//!    repair of a night older than 26 hours could merge.
//!
//! Reading GitHub's runs needs `gh` and the network; a failure to read them fails the check
//! and says why.
//!
//! [ADR-149]: ../../docs/decisions/0149-m0-5e-g-reviews-while-ci-runs-a-faster-gate-and.md
//! [ADR-365]: ../../docs/decisions/0365-a-smoothed-track-past-earths-escape-speed-is-withheld-as-diverged.md
//! [ADR-383]: ../../docs/decisions/0383-a-branchs-own-run-repairs-the-jobs-budget.md

use std::collections::HashMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::Deserialize;

pub const USAGE: &str = "  ci-budget [--head <commit>]
                           Check the time budget before a pull request (ADR-149): the
                           newest passing full gate on the branch whose head is HEAD (or
                           <commit>) within 30 minutes, every job of main's last passing
                           CI run with a pull request's jobs (pushed, or by hand without
                           `full`) within 20, or of a passing one started by hand without
                           `full` on the branch's own head (ADR-383), and a passing nightly
                           (or hand-started full)
                           run on main within 26 hours, or a passing hand-started full run
                           on the branch's own head, the repair of a failed night (ADR-365).
                           Reads the gate's history and GitHub's runs with `gh`.";

/// The repository whose runs are read.
const REPOSITORY: &str = "nrdptel/fusionspace-eridanus";
/// The workflow whose runs are read.
const WORKFLOW: &str = "ci.yml";
/// A passing full gate's budget on the Mac, seconds (ADR-149 §1).
pub(crate) const GATE_BUDGET_S: i64 = 30 * 60;
/// A pull request's longest job's budget, seconds, a wait for a runner apart (ADR-149 §1).
pub(crate) const JOB_BUDGET_S: i64 = 20 * 60;
/// How old main's newest passing full run may be, seconds: a day and two hours' slack.
pub(crate) const NIGHT_WINDOW_S: i64 = 26 * 3600;
/// The job that a run skips when it changes research notes alone (`ci.yml`'s `scope`).
const NOTES_SKIP_JOB: &str = "types";
/// The census jobs' names start so, one a platform (`census (windows-latest)`).
const CENSUS_JOB_PREFIX: &str = "census (";
/// The job that checks the fit's whole report from its parts.
const FIT_JOB: &str = "fit intervals";
/// Push runs read before giving up on finding one that changed more than research notes.
const PUSH_RUNS: usize = 30;
/// Hand-started runs read, full or not.
const HAND_RUNS: usize = 10;
/// The branch's newest commits whose own hand-started runs are read when main's night or jobs
/// fail.
const OWN_COMMITS: usize = 20;
/// Nightly runs read.
const NIGHT_RUNS: usize = 5;
/// Runs listed a query, GitHub's most: the list isn't filtered by status (#1660), so failed and
/// unfinished runs share it with the passing ones kept from it.
const RUNS_PAGE: usize = 100;
/// Jobs read a page. GitHub allows 100, but on 2026-11-08 it answered every page of 100 of a
/// rerun nightly (91 jobs) with HTTP 502 and pages of 50 at once, so a run is read in pages of 50.
const JOBS_PAGE: usize = 50;
/// The most pages of jobs read before a run is refused rather than read in part.
const JOBS_PAGES: usize = 10;

/// What one of the three checks found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Verdict {
    /// Within the budget.
    Ok(String),
    /// Nothing to hold yet; not a failure.
    Note(String),
    /// Over the budget, or the night missing.
    Fail(String),
}

impl Verdict {
    fn line(&self) -> String {
        match self {
            Verdict::Ok(text) => format!("ok    {text}"),
            Verdict::Note(text) => format!("note  {text}"),
            Verdict::Fail(text) => format!("FAIL  {text}"),
        }
    }
}

/// One workflow run as GitHub's runs API writes it.
#[derive(Debug, Clone, Deserialize)]
pub(crate) struct Run {
    /// The run's id.
    pub(crate) id: u64,
    /// What started it: `push`, `schedule`, `workflow_dispatch`, `pull_request`.
    pub(crate) event: String,
    /// `success`, `failure`, ...; absent while the run is going.
    pub(crate) conclusion: Option<String>,
    /// When the run was made, UTC, `YYYY-MM-DDTHH:MM:SSZ`: its first attempt's time, which a
    /// re-run keeps (`run_started_at` moves to the re-run's).
    pub(crate) created_at: String,
    /// The commit it ran on.
    pub(crate) head_sha: String,
}

/// A page of runs.
#[derive(Debug, Deserialize)]
struct Runs {
    workflow_runs: Vec<Run>,
}

/// One job of a run as GitHub's jobs API writes it.
#[derive(Debug, Clone, Deserialize)]
pub(crate) struct Job {
    /// The job's name as the run shows it (`test (windows-latest, 1/3)`).
    pub(crate) name: String,
    /// `success`, `skipped`, `failure`, ...; absent while it runs.
    pub(crate) conclusion: Option<String>,
    /// When a runner started it, UTC; absent for a job that never started.
    pub(crate) started_at: Option<String>,
    /// When it finished, UTC.
    pub(crate) completed_at: Option<String>,
}

/// A page of jobs, with the run's whole count.
#[derive(Debug, Deserialize)]
struct Jobs {
    total_count: usize,
    jobs: Vec<Job>,
}

/// Seconds since 1970-01-01T00:00:00Z of a UTC time written `YYYY-MM-DDTHH:MM:SSZ`, as GitHub
/// writes them, by the days-from-civil count of the proleptic Gregorian calendar. Refuses any
/// other form, and fields out of range.
pub(crate) fn unix_seconds(time: &str) -> Result<i64, String> {
    let bad = || format!("`{time}` is not a UTC time written YYYY-MM-DDTHH:MM:SSZ");
    let b = time.as_bytes();
    if b.len() != 20
        || b[4] != b'-'
        || b[7] != b'-'
        || b[10] != b'T'
        || b[13] != b':'
        || b[16] != b':'
        || b[19] != b'Z'
    {
        return Err(bad());
    }
    let field = |from: usize, to: usize| -> Result<i64, String> {
        let digits = &time[from..to];
        if !digits.bytes().all(|c| c.is_ascii_digit()) {
            return Err(bad());
        }
        digits.parse::<i64>().map_err(|_| bad())
    };
    let (year, month, day) = (field(0, 4)?, field(5, 7)?, field(8, 10)?);
    let (hour, minute, second) = (field(11, 13)?, field(14, 16)?, field(17, 19)?);
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let month_days = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return Err(bad()),
    };
    if day < 1 || day > month_days || hour > 23 || minute > 59 || second > 60 {
        return Err(bad());
    }
    // Days from 1970-01-01 (H. Hinnant, "chrono-Compatible Low-Level Date Algorithms").
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (month + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    Ok(days * 86_400 + hour * 3600 + minute * 60 + second)
}

/// A job's run in seconds, from a runner's start to its end; `None` if it never started or
/// hasn't ended.
pub(crate) fn job_seconds(job: &Job) -> Result<Option<i64>, String> {
    match (&job.started_at, &job.completed_at) {
        (Some(start), Some(end)) => Ok(Some(unix_seconds(end)? - unix_seconds(start)?)),
        _ => Ok(None),
    }
}

/// Minutes and seconds, `18m37s`.
fn minutes(seconds: i64) -> String {
    format!("{}m{:02}s", seconds / 60, seconds % 60)
}

/// The first eight characters of a commit's name, or all of it if shorter or not ASCII there.
fn short(sha: &str) -> &str {
    sha.get(..8).unwrap_or(sha)
}

/// One run of the gate, a line of its history.
struct GateRow<'a> {
    time: &'a str,
    head: &'a str,
    full: bool,
    passed: bool,
    seconds: i64,
    /// Each step's seconds, and whether it failed, in the order it ran.
    steps: Vec<(&'a str, i64, bool)>,
    /// The prose rule left validate out (`validate-left`).
    validate_left: bool,
    /// The page-prose rule left the site's layout check out (`site-left`).
    site_left: bool,
}

/// A line of the gate's history: UTC time, head, whether the tree had changes, whether every
/// default step ran (`1`), `PASS` or `FAIL`, the seconds, and each step's `name=seconds`
/// (`:FAIL` after a failed one), then, in rows from before ADR-455, `validate-left` and `site-left`
/// when the prose rules left validate or the site's layout check out.
fn gate_row(n: usize, line: &str) -> Result<GateRow<'_>, String> {
    let fields: Vec<&str> = line.split('\t').collect();
    if fields.len() < 6 {
        return Err(format!("gate history line {n}: fewer than six fields"));
    }
    let seconds = |text: &str| -> Result<i64, String> {
        text.parse()
            .map_err(|_| format!("gate history line {n}: `{text}` is no seconds"))
    };
    let mut steps = Vec::new();
    let mut validate_left = false;
    let mut site_left = false;
    for token in fields.get(6).copied().unwrap_or("").split_whitespace() {
        if token == "validate-left" {
            validate_left = true;
            continue;
        }
        if token == "site-left" {
            site_left = true;
            continue;
        }
        let (name, time) = token
            .split_once('=')
            .ok_or_else(|| format!("gate history line {n}: `{token}` is no step's time"))?;
        let (time, failed) = match time.strip_suffix(":FAIL") {
            Some(time) => (time, true),
            None => (time, false),
        };
        steps.push((name, seconds(time)?, failed));
    }
    Ok(GateRow {
        time: fields[0],
        head: fields[1],
        full: fields[3] == "1",
        passed: fields[4] == "PASS",
        seconds: seconds(fields[5])?,
        steps,
        validate_left,
        site_left,
    })
}

/// The gate's check, on the history's runs whose head is one of `commits` (the branch's head
/// and its commits since `origin/main`): the newest passing full run's seconds, each step's
/// replaced by the newest passing reading of that step in a later run, so a step run alone after
/// it (`scripts/gate.sh validate`) still counts. Over [`GATE_BUDGET_S`] fails.
pub(crate) fn gate_verdict(history: &str, commits: &[String]) -> Result<Verdict, String> {
    let mut rows = Vec::new();
    for (n, line) in history.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let row = gate_row(n + 1, line)?;
        if commits.iter().any(|c| c == row.head) {
            rows.push(row);
        }
    }
    let Some(at) = rows.iter().rposition(|row| row.full && row.passed) else {
        return Ok(Verdict::Note(
            "gate: no passing full run on this branch yet (run `scripts/gate.sh`)".to_owned(),
        ));
    };
    let full = &rows[at];
    // The newest passing reading of each step after the full run, by name.
    let mut newer: Vec<(&str, i64, &str)> = Vec::new();
    for row in &rows[at + 1..] {
        for &(name, seconds, failed) in &row.steps {
            if failed {
                continue;
            }
            newer.retain(|(n, _, _)| *n != name);
            newer.push((name, seconds, row.head));
        }
    }
    let mut total = full.seconds;
    let mut changed = Vec::new();
    for &(name, seconds, head) in &newer {
        let old = full
            .steps
            .iter()
            .find(|(n, _, _)| *n == name)
            .map_or(0, |&(_, s, _)| s);
        if seconds != old {
            total += seconds - old;
            changed.push(format!("{name} {seconds} s at {}", short(head)));
        }
    }
    let mut what = format!(
        "gate: the newest passing full run on this branch, {} at {}, took {} s ({})",
        full.time,
        short(full.head),
        full.seconds,
        minutes(full.seconds)
    );
    if full.validate_left {
        what.push_str(", validate left out as the branch changed only prose");
    }
    if full.site_left {
        what.push_str(", the site left out as the branch changed only the words of pages");
    }
    if !changed.is_empty() {
        let _ = write!(
            what,
            "; with the newer steps ({}), {total} s ({})",
            changed.join(", "),
            minutes(total)
        );
    }
    Ok(if total > GATE_BUDGET_S {
        // The slowest step as the total counts it: the full run's, or a later run's alone.
        let slowest = full
            .steps
            .iter()
            .map(|&(name, seconds, _)| {
                let seconds = newer
                    .iter()
                    .find(|(n, _, _)| *n == name)
                    .map_or(seconds, |&(_, s, _)| s);
                (name, seconds)
            })
            .chain(
                newer
                    .iter()
                    .filter(|(name, _, _)| full.steps.iter().all(|(n, _, _)| n != name))
                    .map(|&(name, seconds, _)| (name, seconds)),
            )
            .max_by(|a, b| a.1.cmp(&b.1).then(b.0.cmp(a.0)));
        let advice = slowest.map_or_else(
            || "; split what made it slow (ADR-149 §1)".to_string(),
            |(name, seconds)| {
                format!(
                    "; its slowest step, `{name}`, took {seconds} s: if that was this run's load or \
                     an emptied cache, not the branch, run it alone again on a quiet machine \
                     (`scripts/gate.sh {name}`) and its newer time counts in place of this one; \
                     else split what made it slow (ADR-149 §1)"
                )
            },
        );
        Verdict::Fail(format!("{what}, over the {GATE_BUDGET_S} s budget{advice}"))
    } else {
        Verdict::Ok(format!("{what}, within {GATE_BUDGET_S} s"))
    })
}

/// Whether a run ran a pull request's jobs: its `types` job passed (a run that changed research
/// notes alone skips it, and most of its checks run no step), and no `census` job ran (only a
/// full run's do).
pub(crate) fn pull_request_jobs(jobs: &[Job]) -> bool {
    fn conclusion(job: &Job) -> Option<&str> {
        job.conclusion.as_deref()
    }
    jobs.iter()
        .any(|job| job.name == NOTES_SKIP_JOB && conclusion(job) == Some("success"))
        && jobs
            .iter()
            .filter(|job| job.name.starts_with(CENSUS_JOB_PREFIX))
            .all(|job| conclusion(job) == Some("skipped"))
}

/// The jobs' check on main's last passing push run that changed more than research notes: every
/// job within the budget, the longest named either way.
pub(crate) fn jobs_verdict(run: &Run, jobs: &[Job]) -> Result<Verdict, String> {
    timed_jobs_verdict(
        "main's last passing run with a pull request's jobs",
        run,
        jobs,
    )
}

/// The jobs' check on `run`, which `whose` names: every job within the budget, the longest
/// named either way.
fn timed_jobs_verdict(whose: &str, run: &Run, jobs: &[Job]) -> Result<Verdict, String> {
    let mut timed = Vec::new();
    for job in jobs {
        if let Some(seconds) = job_seconds(job)? {
            timed.push((seconds, job.name.as_str()));
        }
    }
    timed.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(b.1)));
    let Some(&(longest, name)) = timed.first() else {
        return Err(format!("run {}: no job with a start and an end", run.id));
    };
    let what = format!(
        "jobs: {whose}, {} ({}) at {} ({} jobs), longest `{name}` {longest} s ({})",
        run.id,
        run.event,
        short(&run.head_sha),
        timed.len(),
        minutes(longest)
    );
    let over: Vec<String> = timed
        .iter()
        .filter(|(seconds, _)| *seconds > JOB_BUDGET_S)
        .map(|(seconds, name)| format!("`{name}` {seconds} s"))
        .collect();
    Ok(if over.is_empty() {
        Verdict::Ok(format!("{what}, within {JOB_BUDGET_S} s"))
    } else {
        Verdict::Fail(format!(
            "{what}; over the {JOB_BUDGET_S} s budget: {}; split them (ADR-149 §1)",
            over.join(", ")
        ))
    })
}

/// The jobs' check for a branch that may repair it ([ADR-383]): `main`'s verdict stands unless it
/// fails (a job over the budget, or no run of a pull request's jobs found) and one of `own` is a
/// passing run of a pull request's jobs ([`pull_request_jobs`]) on `head` itself that speaks for
/// it ([`speaks_for`]); that run's jobs are then held to the budget in main's place. `own` holds
/// the passing hand-started runs on the branch's own commits, each with its jobs and whether it
/// speaks for the head.
///
/// A run on an earlier commit doesn't count, though only pages changed since: a page moves the
/// site's jobs. A run on a commit behind main doesn't speak for the head, so it doesn't count
/// either: main's jobs it never ran may be the slow ones.
///
/// [ADR-383]: ../../docs/decisions/0383-a-branchs-own-run-repairs-the-jobs-budget.md
pub(crate) fn repaired_jobs_verdict(
    main: Verdict,
    own: &[(Run, Vec<Job>, bool)],
    head: &str,
) -> Result<Verdict, String> {
    let Verdict::Fail(why) = main else {
        return Ok(main);
    };
    let found = own.iter().find(|(run, jobs, speaks)| {
        *speaks
            && run.head_sha == head
            && run.conclusion.as_deref() == Some("success")
            && pull_request_jobs(jobs)
    });
    let Some((run, jobs, _)) = found else {
        return Ok(Verdict::Fail(format!(
            "{why}; a branch that splits them passes on a hand-started run of its own head, main \
             merged in, every job within {JOB_BUDGET_S} s (`gh workflow run ci.yml --ref \
             <branch>`, without `full`; ADR-383)"
        )));
    };
    Ok(
        match timed_jobs_verdict("this branch's own hand-started run on its head", run, jobs)? {
            Verdict::Ok(text) => Verdict::Ok(format!("{text}: the repair of {why} (ADR-383)")),
            Verdict::Fail(text) | Verdict::Note(text) => {
                Verdict::Fail(format!("{why}; and {text}"))
            }
        },
    )
}

/// Whether a run is a passing full one: it passed, every `census` job (at least one) passed,
/// and so did `fit intervals`.
pub(crate) fn full_pass(run: &Run, jobs: &[Job]) -> bool {
    let passed = |job: &Job| job.conclusion.as_deref() == Some("success");
    let census: Vec<&Job> = jobs
        .iter()
        .filter(|job| job.name.starts_with(CENSUS_JOB_PREFIX))
        .collect();
    run.conclusion.as_deref() == Some("success")
        && !census.is_empty()
        && census.iter().all(|job| passed(job))
        && jobs.iter().any(|job| job.name == FIT_JOB && passed(job))
}

/// The night's check, from main's passing nightly and hand-started runs, each with its jobs,
/// newest first: the newest passing full run must have been made within 26 hours of `now`, by
/// its first attempt's time, so a re-run of an old night's failed jobs passes for no new night.
pub(crate) fn night_verdict(runs: &[(Run, Vec<Job>)], now: i64) -> Result<Verdict, String> {
    for (run, jobs) in runs {
        if !full_pass(run, jobs) {
            continue;
        }
        let age = now - unix_seconds(&run.created_at)?;
        let what = format!(
            "night: main's newest passing full run, {} ({}) made at {}, {} ago",
            run.id,
            run.event,
            run.created_at,
            hours(age)
        );
        return Ok(if age > NIGHT_WINDOW_S {
            Verdict::Fail(format!(
                "{what}, over 26 h: find why the night didn't run or pass (ADR-149 §3)"
            ))
        } else {
            Verdict::Ok(format!("{what}, within 26 h"))
        });
    }
    Ok(Verdict::Fail(
        "night: no passing full run on main among the runs read (ADR-149 §2, §3)".to_owned(),
    ))
}

/// Hours and minutes, `25h04m`.
fn hours(seconds: i64) -> String {
    let minutes = seconds.max(0) / 60;
    format!("{}h{:02}m", minutes / 60, minutes % 60)
}

/// Whether every path is a page: a Markdown file under `docs/`, or the README or the changelog
/// at the root. Nothing a census flies or compares is among them, so a full run on an earlier
/// commit of a branch still speaks for a head that differs from it by pages alone. A report
/// under `validation/` is no page: the censuses compare those.
pub(crate) fn pages_only(paths: &[&str]) -> bool {
    paths.iter().all(|path| {
        *path == "README.md"
            || *path == "CHANGELOG.md"
            || (path.starts_with("docs/") && path.ends_with(".md"))
    })
}

/// The night's check for a branch that may repair the night ([ADR-365], decision 6): `main`'s
/// verdict stands unless it fails and one of `own` is a passing full run. `own` holds the
/// passing hand-started runs on the branch's own commits, each with its jobs and whether it
/// speaks for the head ([`speaks_for`]).
///
/// A run that speaks for the head flew every census on main's commits and the branch's, so it
/// shows what a night on main after the merge would. A run that isn't full (no census ran), or
/// that doesn't speak for the head, shows nothing and the failure stands.
///
/// [ADR-365]: ../../docs/decisions/0365-a-smoothed-track-past-earths-escape-speed-is-withheld-as-diverged.md
pub(crate) fn repaired_night_verdict(main: Verdict, own: &[(Run, Vec<Job>, bool)]) -> Verdict {
    let Verdict::Fail(why) = main else {
        return main;
    };
    match own
        .iter()
        .find(|(run, jobs, speaks)| *speaks && full_pass(run, jobs))
    {
        Some((run, _, _)) => Verdict::Ok(format!(
            "{why}; this branch's own full run, {} on {}, passed whole: the repair (ADR-365 §6)",
            run.id,
            run.head_sha.get(..10).unwrap_or(&run.head_sha)
        )),
        None => Verdict::Fail(format!(
            "{why}; a repair's branch passes on a hand-started full run of its own head, main \
             merged in (`gh workflow run ci.yml --ref <branch> -f full=true`; ADR-365 §6)"
        )),
    }
}

/// Whether a full run on `commit` speaks for `head`, in the repository at `dir` (the current
/// directory if `None`), with main at `main`:
///
/// - `commit` holds every commit of `main`. A branch behind main has flown none of what main
///   gained since, and GitHub merges such a branch; its run says nothing of the merge.
/// - `commit` is `head`, or pages alone changed from it to `head` ([`pages_only`]). The paths
///   are read with renames off, so a report or a source file moved under `docs/` shows its old
///   path too, and NUL-separated, so git quotes none of them.
fn speaks_for(dir: Option<&Path>, main: &str, commit: &str, head: &str) -> Result<bool, String> {
    let behind = git_in(dir, &["rev-list", "--count", main, "--not", commit])?;
    if behind != "0" {
        return Ok(false);
    }
    if commit == head {
        return Ok(true);
    }
    let changed = git_in(
        dir,
        &[
            "diff-tree",
            "-r",
            "--no-renames",
            "--name-only",
            "-z",
            commit,
            head,
        ],
    )?;
    let paths: Vec<&str> = changed.split('\0').filter(|p| !p.is_empty()).collect();
    Ok(pages_only(&paths))
}

/// Main's head as GitHub has it now, so a local `origin/main` not fetched since main moved
/// can't pass for it.
fn main_head() -> Result<String, String> {
    #[derive(Deserialize)]
    struct Commit {
        sha: String,
    }
    let commit: Commit =
        serde_json::from_str(&gh_api(&format!("repos/{REPOSITORY}/commits/main"))?)
            .map_err(|error| format!("reading main's head: {error}"))?;
    Ok(commit.sha)
}

/// The passing hand-started runs on the branch's own commits, newest commit first, each with its
/// jobs and whether it speaks for `head` ([`speaks_for`], against main's head on GitHub). A
/// head with no commit of its own past main has none: main's own runs are the night's and the
/// jobs'.
fn own_runs(head: &str) -> Result<Vec<(Run, Vec<Job>, bool)>, String> {
    let head_sha = git(&[
        "rev-parse",
        "--verify",
        "--end-of-options",
        &format!("{head}^{{commit}}"),
    ])?;
    let main = main_head()?;
    let commits = git(&["rev-list", &head_sha, "--not", &main]).map_err(|error| {
        format!("{error}; main's head on GitHub is {main}: `git fetch origin` first")
    })?;
    let mut own = Vec::new();
    for commit in commits.lines().take(OWN_COMMITS) {
        let mut runs = passing_of(
            &gh_api(&own_runs_path(commit))?,
            HAND_RUNS,
            &format!("{commit}'s hand-started runs"),
        )?;
        // The query's own filter, held here too: a run on another commit never counts.
        runs.retain(|run| run.head_sha == commit);
        if runs.is_empty() {
            continue;
        }
        let speaks = speaks_for(None, &main, commit, &head_sha)?;
        for run in runs {
            let jobs = run_jobs(&run)?;
            own.push((run, jobs, speaks));
        }
    }
    Ok(own)
}

/// The night's longest jobs, printed for the record: they are a full run's, not a pull
/// request's, so the budget doesn't hold them.
fn night_jobs_line(jobs: &[Job]) -> Result<String, String> {
    let mut timed = Vec::new();
    for job in jobs {
        if let Some(seconds) = job_seconds(job)? {
            timed.push((seconds, job.name.as_str()));
        }
    }
    timed.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(b.1)));
    let longest: Vec<String> = timed
        .iter()
        .take(3)
        .map(|(seconds, name)| format!("`{name}` {}", minutes(*seconds)))
        .collect();
    Ok(format!(
        "note  night: its longest jobs, a full run's and not held to {JOB_BUDGET_S} s: {}",
        longest.join(", ")
    ))
}

/// `gh api <path>`'s output.
fn gh_api(path: &str) -> Result<String, String> {
    let output = Command::new("gh")
        .args(["api", path])
        .output()
        .map_err(|error| format!("running `gh api {path}`: {error}"))?;
    if !output.status.success() {
        return Err(format!(
            "`gh api {path}` failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// Main's passing runs of CI started by `event`, newest first: at most `count` of the newest
/// [`RUNS_PAGE`] runs, by [`passing_of`].
fn passing_runs(event: &str, count: usize) -> Result<Vec<Run>, String> {
    passing_of(
        &gh_api(&main_runs_path(event))?,
        count,
        &format!("{event} runs"),
    )
}

/// The query for main's newest [`RUNS_PAGE`] runs started by `event`, any status (#1660).
fn main_runs_path(event: &str) -> String {
    format!(
        "repos/{REPOSITORY}/actions/workflows/{WORKFLOW}/runs?branch=main\
         &event={event}&per_page={RUNS_PAGE}"
    )
}

/// The query for the newest [`RUNS_PAGE`] hand-started runs on `commit`, any status (#1660).
fn own_runs_path(commit: &str) -> String {
    format!(
        "repos/{REPOSITORY}/actions/workflows/{WORKFLOW}/runs\
         ?event=workflow_dispatch&head_sha={commit}&per_page={RUNS_PAGE}"
    )
}

/// The first `count` runs of a page of GitHub's runs API whose own `conclusion` is `success`,
/// in the page's order (newest first); `what` names the page in an error.
///
/// The page is read unfiltered and the runs are kept here: on 2026-11-27 the API's
/// `status=success` filter left main's newest passing run (46011041210) out of every filtered
/// query for more than two and a half hours after it finished, while an unfiltered query listed
/// it completed and passed (#1660). A run still going has no conclusion, and a failed one
/// another, so neither counts.
fn passing_of(page: &str, count: usize, what: &str) -> Result<Vec<Run>, String> {
    let runs: Runs =
        serde_json::from_str(page).map_err(|error| format!("reading {what}: {error}"))?;
    Ok(runs
        .workflow_runs
        .into_iter()
        .filter(|run| run.conclusion.as_deref() == Some("success"))
        .take(count)
        .collect())
}

/// A run's jobs, its latest attempt's, read page by page.
fn run_jobs(run: &Run) -> Result<Vec<Job>, String> {
    every_page(run.id, |page| {
        let path = format!(
            "repos/{REPOSITORY}/actions/runs/{}/jobs?filter=latest&per_page={JOBS_PAGE}&page={page}",
            run.id
        );
        serde_json::from_str(&gh_api(&path)?)
            .map_err(|error| format!("reading run {}'s jobs: {error}", run.id))
    })
}

/// Every job of run `id`, from `page(1)`, `page(2)`, ... until the run's whole count is read;
/// refusing a run whose count a page contradicts, an empty page before the count is reached, or
/// more than [`JOBS_PAGES`] pages, rather than reading it in part.
fn every_page(
    id: u64,
    mut page: impl FnMut(usize) -> Result<Jobs, String>,
) -> Result<Vec<Job>, String> {
    let mut jobs = Vec::new();
    let mut total = None;
    for number in 1..=JOBS_PAGES {
        let read = page(number)?;
        if *total.get_or_insert(read.total_count) != read.total_count {
            return Err(format!("run {id}'s job count changed between pages"));
        }
        let empty = read.jobs.is_empty();
        jobs.extend(read.jobs);
        if jobs.len() >= read.total_count {
            return Ok(jobs);
        }
        if empty {
            return Err(format!(
                "run {id} has {} jobs, but its pages hold {}",
                read.total_count,
                jobs.len()
            ));
        }
    }
    Err(format!(
        "run {id} has more than {JOBS_PAGES} pages of {JOBS_PAGE} jobs: read them all"
    ))
}

/// `git <args>`'s output, run in the current directory: the branch being checked.
fn git(args: &[&str]) -> Result<String, String> {
    git_in(None, args)
}

/// `git <args>`'s output, run in `dir`, or in the current directory.
fn git_in(dir: Option<&Path>, args: &[&str]) -> Result<String, String> {
    let mut command = Command::new("git");
    if let Some(dir) = dir {
        command.current_dir(dir);
        // A git hook sets these to its own repository, and they would win over `dir`.
        for set in [
            "GIT_COMMON_DIR",
            "GIT_DIR",
            "GIT_INDEX_FILE",
            "GIT_WORK_TREE",
        ] {
            command.env_remove(set);
        }
    }
    let output = command
        .args(args)
        .output()
        .map_err(|error| format!("running `git {}`: {error}", args.join(" ")))?;
    if !output.status.success() {
        return Err(format!(
            "`git {}` failed: {}",
            args.join(" "),
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

/// The gate's history file, where `scripts/gate.sh` writes it.
fn history_path() -> Result<PathBuf, String> {
    if let Some(path) = std::env::var_os("HPR_GATE_HISTORY").filter(|p| !p.is_empty()) {
        return Ok(PathBuf::from(path));
    }
    Ok(Path::new(&git(&["rev-parse", "--git-common-dir"])?).join("gate-history.tsv"))
}

/// The branch's head (`rev`, a commit) and its commits since it left `origin/main`.
fn branch_commits(rev: &str) -> Result<Vec<String>, String> {
    let commit = format!("{rev}^{{commit}}");
    let head = git(&["rev-parse", "--verify", "--end-of-options", &commit])?;
    let mut commits: Vec<String> = git(&["rev-list", &head, "--not", "origin/main"])?
        .lines()
        .map(str::to_owned)
        .collect();
    if !commits.contains(&head) {
        commits.push(head);
    }
    Ok(commits)
}

/// The command: print each check's line, and fail if any failed.
pub fn run(args: &[String]) -> Result<(), String> {
    let head = match args {
        [] => "HEAD",
        [flag, rev] if flag == "--head" => rev.as_str(),
        _ => return Err(format!("ci-budget takes only `--head <commit>`\n{USAGE}")),
    };
    let mut verdicts = Vec::new();

    let path = history_path()?;
    let history = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(error) => return Err(format!("{}: {error}", path.display())),
    };
    verdicts.push(gate_verdict(&history, &branch_commits(head)?)?);

    let hand = passing_runs("workflow_dispatch", HAND_RUNS)?;
    let mut runs = passing_runs("push", PUSH_RUNS)?;
    runs.extend(hand.iter().cloned());
    runs.sort_by(|a, b| b.created_at.cmp(&a.created_at));
    let mut read: HashMap<u64, Vec<Job>> = HashMap::new();
    let mut jobs_found = None;
    for run in &runs {
        let jobs = read.entry(run.id).or_insert(run_jobs(run)?);
        if pull_request_jobs(jobs) {
            jobs_found = Some(jobs_verdict(run, jobs)?);
            break;
        }
    }
    let jobs = jobs_found.unwrap_or_else(|| {
        Verdict::Fail(format!(
            "jobs: none of the passing runs among main's last {RUNS_PAGE} push runs (at most \
             {PUSH_RUNS} read) and {RUNS_PAGE} hand-started ones (at most {HAND_RUNS}) ran a pull \
             request's jobs; read further back"
        ))
    });

    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|error| format!("the clock reads before 1970: {error}"))?
        .as_secs();
    let now = i64::try_from(now).map_err(|_| "the clock is past i64's seconds".to_owned())?;
    let mut nights = passing_runs("schedule", NIGHT_RUNS)?;
    nights.extend(hand);
    nights.sort_by(|a, b| b.created_at.cmp(&a.created_at));
    let mut with_jobs = Vec::new();
    let mut night_line = None;
    for run in nights {
        let jobs = match read.remove(&run.id) {
            Some(jobs) => jobs,
            None => run_jobs(&run)?,
        };
        let full = full_pass(&run, &jobs);
        if full {
            night_line = Some(night_jobs_line(&jobs)?);
        }
        with_jobs.push((run, jobs));
        if full {
            break;
        }
    }
    let night = night_verdict(&with_jobs, now)?;
    // The branch's own runs are read only when main's jobs or night fail: the repairs' case.
    let own = if matches!(jobs, Verdict::Fail(_)) || matches!(night, Verdict::Fail(_)) {
        own_runs(head)?
    } else {
        Vec::new()
    };
    let head_sha = git(&[
        "rev-parse",
        "--verify",
        "--end-of-options",
        &format!("{head}^{{commit}}"),
    ])?;
    verdicts.push(repaired_jobs_verdict(jobs, &own, &head_sha)?);
    verdicts.push(repaired_night_verdict(night, &own));

    for verdict in &verdicts {
        println!("{}", verdict.line());
    }
    if let Some(line) = night_line {
        println!("{line}");
    }
    let failed = verdicts
        .iter()
        .filter(|v| matches!(v, Verdict::Fail(_)))
        .count();
    if failed > 0 {
        return Err(format!("ci-budget: {failed} over the budget (ADR-149)"));
    }
    println!("ci-budget: within the budget");
    Ok(())
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// Pages of `sizes` jobs, each saying the run has `total`; the pages asked for are counted.
    fn pages(total: usize, sizes: &[usize], asked: &mut Vec<usize>) -> Result<Vec<Job>, String> {
        every_page(7, |number| {
            asked.push(number);
            let size = sizes.get(number - 1).copied().unwrap_or(0);
            Ok(Jobs {
                total_count: total,
                jobs: (0..size)
                    .map(|i| job(&format!("job {number}.{i}"), "success", "", ""))
                    .collect(),
            })
        })
    }

    #[test]
    fn a_runs_jobs_are_read_to_their_whole_count() {
        let mut asked = Vec::new();
        let jobs = pages(91, &[50, 41], &mut asked).expect("two pages hold 91");
        assert_eq!((jobs.len(), asked), (91, vec![1, 2]));
        assert_eq!(jobs[50].name, "job 2.0");
        let mut asked = Vec::new();
        assert_eq!(pages(0, &[], &mut asked).map(|j| j.len()), Ok(0));
        assert_eq!(asked, vec![1]);
    }

    #[test]
    fn a_run_read_in_part_is_refused() {
        // An empty page before the count is reached.
        let error = pages(91, &[50], &mut Vec::new()).expect_err("41 jobs missing");
        assert!(error.contains("91 jobs, but its pages hold 50"), "{error}");
        // More pages than the cap, each full.
        let full = [JOBS_PAGE; JOBS_PAGES + 1];
        let error = pages(JOBS_PAGE * (JOBS_PAGES + 1), &full, &mut Vec::new()).expect_err("cap");
        assert!(error.contains("more than 10 pages"), "{error}");
        // A count that changes between pages.
        let mut number = 0;
        let error = every_page(7, |_| {
            number += 1;
            Ok(Jobs {
                total_count: 90 + number,
                jobs: vec![job("a", "success", "", "")],
            })
        })
        .expect_err("count moved");
        assert!(error.contains("changed between pages"), "{error}");
    }

    fn job(name: &str, conclusion: &str, start: &str, end: &str) -> Job {
        Job {
            name: name.to_owned(),
            conclusion: Some(conclusion.to_owned()),
            started_at: Some(start.to_owned()),
            completed_at: Some(end.to_owned()),
        }
    }

    fn run(id: u64, event: &str, started: &str) -> Run {
        Run {
            id,
            event: event.to_owned(),
            conclusion: Some("success".to_owned()),
            created_at: started.to_owned(),
            head_sha: "0123456789abcdef".to_owned(),
        }
    }

    #[test]
    fn unix_seconds_matches_known_times() {
        assert_eq!(unix_seconds("1970-01-01T00:00:00Z"), Ok(0));
        // `date -u -d 2026-11-04T01:25:08Z +%s`
        assert_eq!(unix_seconds("2026-11-04T01:25:08Z"), Ok(1_793_755_508));
        assert_eq!(unix_seconds("2000-02-29T23:59:59Z"), Ok(951_868_799));
        assert_eq!(unix_seconds("2024-03-01T00:00:00Z"), Ok(1_709_251_200));
        for bad in [
            "2026-11-04 01:25:08Z",
            "2026-11-04T01:25:08",
            "2026-11-04T01:25:08+00:00",
            "2026-13-04T01:25:08Z",
            "2026-02-29T00:00:00Z",
            "2100-02-29T00:00:00Z",
            "2026-11-31T00:00:00Z",
            "2026-11-04T24:00:00Z",
            "2026-11-04T01:60:00Z",
            "2026-1a-04T01:25:08Z",
            "+026-11-04T01:25:08Z",
            "",
        ] {
            assert!(unix_seconds(bad).is_err(), "{bad}");
        }
    }

    const HISTORY: &str = "\
2026-11-04T10:00:00Z\taaaa\t0\t1\tPASS\t1700\tfmt=7
2026-11-04T11:00:00Z\tbbbb\t0\t1\tFAIL\t2400\tfmt=7 test=2000:FAIL
2026-11-04T12:00:00Z\tbbbb\t0\t0\tPASS\t2500\tfmt=7
2026-11-04T13:00:00Z\tcccc\t0\t1\tPASS\t1801\tfmt=7
";

    fn commits(list: &[&str]) -> Vec<String> {
        list.iter().map(|c| (*c).to_owned()).collect()
    }

    #[test]
    fn the_gate_reads_the_newest_passing_full_run_on_the_branch() {
        // On aaaa alone: 1,700 s passes.
        let v = gate_verdict(HISTORY, &commits(&["aaaa"])).unwrap();
        assert!(
            matches!(v, Verdict::Ok(ref t) if t.contains("1700 s")),
            "{v:?}"
        );
        // cccc's 1,801 s, newest, fails by one second.
        let v = gate_verdict(HISTORY, &commits(&["aaaa", "cccc"])).unwrap();
        assert!(
            matches!(v, Verdict::Fail(ref t) if t.contains("1801 s")),
            "{v:?}"
        );
        // bbbb's failed full run and passing partial run are neither counted: no run yet.
        let v = gate_verdict(HISTORY, &commits(&["bbbb"])).unwrap();
        assert!(matches!(v, Verdict::Note(_)), "{v:?}");
        // A head off the branch isn't counted.
        let v = gate_verdict(HISTORY, &commits(&["dddd"])).unwrap();
        assert!(matches!(v, Verdict::Note(_)), "{v:?}");
        // Exactly 30 minutes passes.
        let v = gate_verdict(
            "2026-11-04T10:00:00Z\teeee\t1\t1\tPASS\t1800\t\n",
            &commits(&["eeee"]),
        )
        .unwrap();
        assert!(matches!(v, Verdict::Ok(_)), "{v:?}");
        assert!(gate_verdict("x\ty\n", &commits(&["y"])).is_err());
        assert!(gate_verdict("t\taaaa\t0\t1\tPASS\tfast\n", &commits(&["aaaa"])).is_err());
        assert!(gate_verdict("t\taaaa\t0\t1\tPASS\t9\tfmt:7\n", &commits(&["aaaa"])).is_err());
    }

    /// Over the budget, the line names the slowest step as the total counts it, and the command
    /// that times it again alone; a step a later run took alone counts at that run's time.
    #[test]
    fn over_the_budget_the_slowest_step_is_named_with_its_command() {
        let history = "\
t1\taaaa\t0\t1\tPASS\t2000\tfmt=7 test=300 site=900 validate=600
";
        let v = gate_verdict(history, &commits(&["aaaa"])).unwrap();
        let Verdict::Fail(text) = v else {
            panic!("{v:?}")
        };
        assert!(
            text.contains("its slowest step, `site`, took 900 s"),
            "{text}"
        );
        assert!(text.contains("(`scripts/gate.sh site`)"), "{text}");
        assert!(
            text.ends_with("else split what made it slow (ADR-149 §1)"),
            "{text}"
        );
        // validate run alone later at 1,000 s: the total is 2,400 s and validate is the slowest.
        let later = format!("{history}t2\tbbbb\t0\t0\tPASS\t1000\tvalidate=1000\n");
        let v = gate_verdict(&later, &commits(&["aaaa", "bbbb"])).unwrap();
        let Verdict::Fail(text) = v else {
            panic!("{v:?}")
        };
        assert!(
            text.contains("its slowest step, `validate`, took 1000 s"),
            "{text}"
        );
        // A step the full run left out and a later run took alone counts too.
        let left = "\
t1\taaaa\t0\t1\tPASS\t1700\tfmt=7 test=150 validate-left
t2\tbbbb\t0\t0\tPASS\t1500\tvalidate=1500
";
        let v = gate_verdict(left, &commits(&["aaaa", "bbbb"])).unwrap();
        let Verdict::Fail(text) = v else {
            panic!("{v:?}")
        };
        assert!(
            text.contains("its slowest step, `validate`, took 1500 s"),
            "{text}"
        );
        // Two steps as slow: the first by name is named, the same on every run.
        let tie = "t1\taaaa\t0\t1\tPASS\t2000\tsite=900 docs=900 fmt=7\n";
        let v = gate_verdict(tie, &commits(&["aaaa"])).unwrap();
        let Verdict::Fail(text) = v else {
            panic!("{v:?}")
        };
        assert!(
            text.contains("its slowest step, `docs`, took 900 s"),
            "{text}"
        );
        assert!(text.contains("on a quiet machine"), "{text}");
        // No step times recorded: nothing to name, only the split.
        let bare = "t1\taaaa\t0\t1\tPASS\t2000\t\n";
        let v = gate_verdict(bare, &commits(&["aaaa"])).unwrap();
        let Verdict::Fail(text) = v else {
            panic!("{v:?}")
        };
        assert!(
            text.ends_with("budget; split what made it slow (ADR-149 §1)"),
            "{text}"
        );
        // Within the budget nothing is named.
        let v = gate_verdict("t1\taaaa\t0\t1\tPASS\t900\tsite=800\n", &commits(&["aaaa"])).unwrap();
        assert!(
            matches!(v, Verdict::Ok(ref t) if !t.contains("slowest")),
            "{v:?}"
        );
    }

    /// A step run alone after the newest full run, at a later commit of the branch, replaces that
    /// step's time in it: a full run of 600 s and a later validate alone of 7,867 s make 8,267 s.
    /// A failed step's reading isn't one, and a step the prose rule left out is added.
    #[test]
    fn a_step_run_alone_after_the_full_run_counts() {
        let history = "\
t1\taaaa\t0\t1\tPASS\t600\tfmt=7 test=150 validate=200
t2\tbbbb\t0\t0\tPASS\t7870\tvalidate=7867
";
        let v = gate_verdict(history, &commits(&["aaaa", "bbbb"])).unwrap();
        let Verdict::Fail(text) = v else {
            panic!("{v:?}")
        };
        assert!(text.contains("took 600 s"), "{text}");
        assert!(text.contains("validate 7867 s at bbbb"), "{text}");
        assert!(text.contains("8267 s"), "{text}");
        // The later run off the branch isn't counted.
        let v = gate_verdict(history, &commits(&["aaaa"])).unwrap();
        assert!(
            matches!(v, Verdict::Ok(ref t) if !t.contains("newer")),
            "{v:?}"
        );
        // A failed step's time is no reading of it.
        let failed = "\
t1\taaaa\t0\t1\tPASS\t600\tfmt=7 test=150 validate=200
t2\tbbbb\t0\t0\tFAIL\t7870\tvalidate=7867:FAIL
";
        let v = gate_verdict(failed, &commits(&["aaaa", "bbbb"])).unwrap();
        assert!(matches!(v, Verdict::Ok(_)), "{v:?}");
        // The newest reading wins: validate 7,867 s, then 250 s.
        let again = format!("{history}t3\tbbbb\t0\t0\tPASS\t250\tvalidate=250\n");
        let v = gate_verdict(&again, &commits(&["aaaa", "bbbb"])).unwrap();
        assert!(
            matches!(v, Verdict::Ok(ref t) if t.contains("650 s")),
            "{v:?}"
        );
        // validate left out by the prose rule, then run: added, and the line says so.
        let left = "\
t1\taaaa\t0\t1\tPASS\t400\tfmt=7 test=150 validate-left
t2\tbbbb\t0\t0\tPASS\t1500\tvalidate=1500
";
        let v = gate_verdict(left, &commits(&["aaaa", "bbbb"])).unwrap();
        let Verdict::Fail(text) = v else {
            panic!("{v:?}")
        };
        assert!(text.contains("validate left out"), "{text}");
        assert!(text.contains("1900 s"), "{text}");
        // The site left out by the page-prose rule: read, not refused as a step with no time.
        let site = "t1\taaaa\t0\t1\tPASS\t300\tfmt=7 pages=80 validate-left site-left\n";
        let v = gate_verdict(site, &commits(&["aaaa"])).unwrap();
        let Verdict::Ok(text) = v else {
            panic!("{v:?}")
        };
        assert!(text.contains("the site left out"), "{text}");
        assert!(text.contains("validate left out"), "{text}");
        assert!(text.contains("300 s"), "{text}");
    }

    #[test]
    fn a_job_over_twenty_minutes_fails_and_a_wait_for_a_runner_is_apart() {
        let r = run(7, "push", "2026-11-04T13:00:00Z");
        // Queued an hour (not counted), then 20 minutes on its runner: passes.
        let mut jobs = vec![
            job(
                "site (2/3)",
                "success",
                "2026-11-04T14:00:00Z",
                "2026-11-04T14:20:00Z",
            ),
            job(
                "fmt",
                "success",
                "2026-11-04T13:00:00Z",
                "2026-11-04T13:01:00Z",
            ),
        ];
        let v = jobs_verdict(&r, &jobs).unwrap();
        assert!(
            matches!(v, Verdict::Ok(ref t) if t.contains("`site (2/3)` 1200 s")),
            "{v:?}"
        );
        jobs.push(job(
            "test (windows-latest, 1/2)",
            "success",
            "2026-11-04T13:00:00Z",
            "2026-11-04T13:20:01Z",
        ));
        let v = jobs_verdict(&r, &jobs).unwrap();
        let Verdict::Fail(text) = v else {
            panic!("{v:?}")
        };
        assert!(
            text.contains("`test (windows-latest, 1/2)` 1201 s"),
            "{text}"
        );
        assert!(!text.contains("budget: `site"), "{text}");
        // A job that never started is left out; a run with none started is refused.
        let unstarted = Job {
            name: "deploy".to_owned(),
            conclusion: Some("skipped".to_owned()),
            started_at: None,
            completed_at: None,
        };
        assert!(jobs_verdict(&r, &[unstarted]).is_err());
    }

    #[test]
    fn a_pull_requests_jobs_ran_types_and_no_census() {
        let t = "2026-11-04T13:00:00Z";
        let types = |c: &str| job("types", c, t, t);
        let census = |c: &str| job("census (windows-latest)", c, t, t);
        assert!(pull_request_jobs(&[types("success")]));
        assert!(pull_request_jobs(&[types("success"), census("skipped")]));
        // Research notes alone: `types` skipped.
        assert!(!pull_request_jobs(&[types("skipped"), census("skipped")]));
        // A full run: a census ran.
        assert!(!pull_request_jobs(&[types("success"), census("success")]));
        // No `types` job at all is no pull request's run.
        assert!(!pull_request_jobs(&[job("wasm-check", "success", t, t)]));
    }

    fn night_jobs(census: &str, fit: &str) -> Vec<Job> {
        let (t0, t1) = ("2026-11-04T08:20:00Z", "2026-11-04T08:50:00Z");
        vec![
            job("census (ubuntu-latest)", "success", t0, t1),
            job("census (windows-latest)", census, t0, t1),
            job("fit intervals (1/8)", "success", t0, t1),
            job("fit intervals", fit, t0, t1),
        ]
    }

    #[test]
    fn the_night_must_pass_whole_within_twenty_six_hours() {
        let now = unix_seconds("2026-11-05T10:17:00Z").unwrap();
        let night = run(1, "schedule", "2026-11-04T08:17:00Z");
        // 26 h exactly passes; a second past fails.
        let v = night_verdict(&[(night.clone(), night_jobs("success", "success"))], now).unwrap();
        assert!(matches!(v, Verdict::Ok(_)), "{v:?}");
        let v = night_verdict(
            &[(night.clone(), night_jobs("success", "success"))],
            now + 1,
        )
        .unwrap();
        assert!(matches!(v, Verdict::Fail(_)), "{v:?}");
        // A run whose census or fit check skipped is no full run: the older one is read.
        let older = run(0, "workflow_dispatch", "2026-11-03T08:17:00Z");
        let runs = [
            (night.clone(), night_jobs("skipped", "success")),
            (older.clone(), night_jobs("success", "success")),
        ];
        let v = night_verdict(&runs, now).unwrap();
        assert!(
            matches!(v, Verdict::Fail(ref t) if t.contains("run, 0 ")),
            "{v:?}"
        );
        let runs = [(night.clone(), night_jobs("success", "skipped"))];
        assert!(matches!(
            night_verdict(&runs, now).unwrap(),
            Verdict::Fail(_)
        ));
        // A run with no census job at all is no full run.
        let mut jobs = night_jobs("success", "success");
        jobs.retain(|job| !job.name.starts_with("census"));
        assert!(matches!(
            night_verdict(&[(night.clone(), jobs)], now).unwrap(),
            Verdict::Fail(_)
        ));
        // None read fails.
        assert!(matches!(night_verdict(&[], now).unwrap(), Verdict::Fail(_)));
    }

    #[test]
    fn a_repairs_own_full_run_stands_in_for_a_failed_night() {
        let failed = || Verdict::Fail("night: main's newest passing full run is old".to_owned());
        let hand = run(7, "workflow_dispatch", "2026-11-21T20:45:43Z");
        let full = night_jobs("success", "success");
        // Main's night within its window is left as it is, whatever the branch ran.
        let ok = repaired_night_verdict(Verdict::Ok("night: fine".to_owned()), &[]);
        assert!(
            matches!(ok, Verdict::Ok(ref t) if t == "night: fine"),
            "{ok:?}"
        );
        // A failed night with no run of the branch's own fails, and says what would pass.
        let v = repaired_night_verdict(failed(), &[]);
        assert!(
            matches!(v, Verdict::Fail(ref t) if t.contains("is old") && t.contains("full=true")),
            "{v:?}"
        );
        // The branch's own full run that speaks for its head passes, naming the run.
        let v = repaired_night_verdict(failed(), &[(hand.clone(), full.clone(), true)]);
        assert!(
            matches!(v, Verdict::Ok(ref t) if t.contains("run, 7 on 0123456789,")),
            "{v:?}"
        );
        // One that ran before a change the censuses could read doesn't.
        let v = repaired_night_verdict(failed(), &[(hand.clone(), full.clone(), false)]);
        assert!(matches!(v, Verdict::Fail(_)), "{v:?}");
        // A hand-started run without `full` flew no census; one whose census failed on a
        // platform, or whose fit check skipped, is no full pass either.
        let mut no_census = full.clone();
        no_census.retain(|job| !job.name.starts_with("census"));
        for jobs in [
            no_census,
            night_jobs("failure", "success"),
            night_jobs("success", "skipped"),
        ] {
            let v = repaired_night_verdict(failed(), &[(hand.clone(), jobs, true)]);
            assert!(matches!(v, Verdict::Fail(_)), "{v:?}");
        }
        // A run that didn't pass as a whole doesn't, though its censuses did.
        let mut red = hand.clone();
        red.conclusion = Some("failure".to_owned());
        let v = repaired_night_verdict(failed(), &[(red, full.clone(), true)]);
        assert!(matches!(v, Verdict::Fail(_)), "{v:?}");
        // The first that qualifies is taken, past ones that don't.
        let own = [
            (
                run(8, "workflow_dispatch", "2026-11-21T21:00:00Z"),
                full.clone(),
                false,
            ),
            (hand, full, true),
        ];
        let v = repaired_night_verdict(failed(), &own);
        assert!(
            matches!(v, Verdict::Ok(ref t) if t.contains("run, 7 on")),
            "{v:?}"
        );
    }

    /// A pull request's jobs on a branch's own run: `types` passed, no census, and a test part
    /// that ran `seconds` on its runner.
    fn branch_jobs(seconds: u32) -> Vec<Job> {
        let start = "2026-11-27T10:00:00Z";
        let end = format!("2026-11-27T10:{:02}:{:02}Z", seconds / 60, seconds % 60);
        vec![
            job("types", "success", start, "2026-11-27T10:01:00Z"),
            job("census (windows-latest)", "skipped", start, start),
            job("test (windows-latest, 2/3)", "success", start, &end),
        ]
    }

    #[test]
    fn a_branchs_own_run_on_its_head_stands_in_for_main_s_jobs() {
        let failed = || {
            Verdict::Fail(
                "jobs: main's last passing run, `test (windows-latest, 2/2)` 1269 s".to_owned(),
            )
        };
        let head = "0123456789abcdef";
        let hand = run(9, "workflow_dispatch", "2026-11-27T10:00:00Z");
        // Main's jobs within the budget are left as they are, whatever the branch ran.
        let ok = repaired_jobs_verdict(Verdict::Ok("jobs: fine".to_owned()), &[], head).unwrap();
        assert_eq!(ok, Verdict::Ok("jobs: fine".to_owned()));
        // Main's over the budget with no run of the branch's own fails, and says what would pass.
        let v = repaired_jobs_verdict(failed(), &[], head).unwrap();
        assert!(
            matches!(v, Verdict::Fail(ref t) if t.contains("1269 s") && t.contains("without `full`")),
            "{v:?}"
        );
        // The branch's own run on its head, every job within the budget: passes, naming the run.
        let v = repaired_jobs_verdict(failed(), &[(hand.clone(), branch_jobs(1000), true)], head)
            .unwrap();
        assert!(
            matches!(v, Verdict::Ok(ref t) if t.contains("own hand-started run on its head, 9 ")
                && t.contains("`test (windows-latest, 2/3)` 1000 s")
                && t.contains("the repair of jobs: main's")),
            "{v:?}"
        );
        // At the budget passes; a second over it fails, naming both runs' jobs.
        let v = repaired_jobs_verdict(failed(), &[(hand.clone(), branch_jobs(1200), true)], head)
            .unwrap();
        assert!(matches!(v, Verdict::Ok(_)), "{v:?}");
        let v = repaired_jobs_verdict(failed(), &[(hand.clone(), branch_jobs(1201), true)], head)
            .unwrap();
        assert!(
            matches!(v, Verdict::Fail(ref t) if t.contains("1269 s")
                && t.contains("`test (windows-latest, 2/3)` 1201 s")),
            "{v:?}"
        );
        // A run on a commit that doesn't hold main speaks for nothing: not counted.
        let v = repaired_jobs_verdict(failed(), &[(hand.clone(), branch_jobs(1000), false)], head)
            .unwrap();
        assert!(
            matches!(v, Verdict::Fail(ref t) if t.contains("without `full`")),
            "{v:?}"
        );
        // A run on an earlier commit of the branch isn't the head's, though it speaks for it
        // (pages alone since): not counted.
        let mut earlier = hand.clone();
        earlier.head_sha = "fedcba9876543210".to_owned();
        let v =
            repaired_jobs_verdict(failed(), &[(earlier, branch_jobs(1000), true)], head).unwrap();
        assert!(matches!(v, Verdict::Fail(_)), "{v:?}");
        // A full run (a census ran), one that skipped `types`, and one that didn't pass whole
        // are no pull request's passing run.
        let mut full = branch_jobs(1000);
        full[1].conclusion = Some("success".to_owned());
        let mut notes = branch_jobs(1000);
        notes[0].conclusion = Some("skipped".to_owned());
        for jobs in [full, notes] {
            let v = repaired_jobs_verdict(failed(), &[(hand.clone(), jobs, true)], head).unwrap();
            assert!(matches!(v, Verdict::Fail(_)), "{v:?}");
        }
        let mut red = hand.clone();
        red.conclusion = Some("failure".to_owned());
        let v = repaired_jobs_verdict(failed(), &[(red, branch_jobs(1000), true)], head).unwrap();
        assert!(matches!(v, Verdict::Fail(_)), "{v:?}");
        // The first that qualifies is taken, past one that doesn't.
        let own = [
            (
                run(10, "workflow_dispatch", "2026-11-27T11:00:00Z"),
                branch_jobs(1000),
                false,
            ),
            (hand, branch_jobs(1100), true),
        ];
        let v = repaired_jobs_verdict(failed(), &own, head).unwrap();
        assert!(
            matches!(v, Verdict::Ok(ref t) if t.contains("head, 9 ") && t.contains("1100 s")),
            "{v:?}"
        );
    }

    /// The platforms every pull request is checked on, in `ci.yml`'s order (ADR-222). Intel Macs,
    /// the sixth, are checked each night (ADR-411).
    pub(crate) const CI_PLATFORMS: [&str; 5] = [
        "ubuntu-latest",
        "ubuntu-24.04-arm",
        "macos-latest",
        "windows-latest",
        "windows-11-arm",
    ];

    /// The job ids' endings for [`CI_PLATFORMS`], in its order: a job id takes no dot.
    pub(crate) const PLATFORM_IDS: [&str; 5] =
        ["ubuntu", "ubuntu-arm", "macos", "windows", "windows-arm"];

    /// The job `id` of `ci.yml`: from its own line to the next line indented two spaces or less
    /// (the next job, the comment over it, or a key of the file's own), blank lines and all, so
    /// a key after a blank line is still read as the job's.
    pub(crate) fn workflow_job<'a>(ci: &'a str, id: &str) -> &'a str {
        let job = &ci[ci.find(&format!("\n  {id}:\n")).unwrap() + 1..];
        let mut at = job.find('\n').map_or(job.len(), |end| end + 1);
        while at < job.len() {
            let line = job[at..].split('\n').next().unwrap_or_default();
            let indent = line.len() - line.trim_start_matches(' ').len();
            if !line.trim().is_empty() && indent <= 2 {
                return &job[..at];
            }
            at += line.len() + 1;
        }
        job
    }

    /// A job's key after a blank line is still the job's: `continue-on-error` there would pass
    /// every part whatever its tests did, and the layout's test must see it.
    #[test]
    fn a_workflow_job_reads_past_its_blank_lines() {
        let ci = "jobs:\n  a:\n    steps:\n      - run: x\n\n        continue-on-error: true\n\n  \
                  # b's\n  b:\n    runs-on: y\n";
        assert_eq!(
            workflow_job(ci, "a"),
            "  a:\n    steps:\n      - run: x\n\n        continue-on-error: true\n\n"
        );
        assert_eq!(workflow_job(ci, "b"), "  b:\n    runs-on: y\n");
    }

    /// Each platform builds its tests once, in a job that runs the doctests too, and runs them
    /// from that build's archive in parts 1 to n of one split, which nextest takes as
    /// `count:K/N`: so every test runs once on each platform, and no part passes without its
    /// platform's build (ADR-400).
    #[test]
    fn every_platforms_test_parts_cover_its_tests_once() {
        let root = crate::designs::root().unwrap();
        let ci = std::fs::read_to_string(root.join(".github/workflows/ci.yml")).unwrap();
        let ci = ci.replace("\r\n", "\n");
        let mut needs = String::new();
        for (at, (os, id)) in CI_PLATFORMS.iter().zip(PLATFORM_IDS).enumerate() {
            let build = workflow_job(&ci, &format!("test-build-{id}"));
            let part = workflow_job(&ci, &format!("test-part-{id}"));
            assert!(build.contains(&format!("    name: test ({os}, build)\n")));
            assert!(build.contains(&format!("    runs-on: {os}\n")), "{os}");
            assert!(part.contains(&format!("    name: test ({os}, ${{{{ matrix.part }}}})\n")));
            assert!(part.contains(&format!("    runs-on: {os}\n")), "{os}");
            assert!(part.contains(&format!("    needs: test-build-{id}\n")));
            assert!(part.contains("      fail-fast: false\n"), "{os}");
            // The first platform's jobs spell the steps out; the others take the same lists.
            let (build_env, build_steps, part_steps) = if at == 0 {
                (
                    "    env: &test-env\n",
                    "    steps: &test-build-steps\n",
                    "    steps: &test-part-steps\n",
                )
            } else {
                (
                    "    env: *test-env\n",
                    "    steps: *test-build-steps\n",
                    "    steps: *test-part-steps\n",
                )
            };
            // Warnings fail the build on every platform, Windows' own among them.
            assert!(build.contains(build_env), "{os}");
            assert!(build.contains(build_steps), "{os}");
            assert!(part.contains(part_steps), "{os}");
            let split = part.split_once("        part: [").unwrap().1;
            let split: Vec<&str> = split.split_once("]\n").unwrap().0.split(", ").collect();
            let of = split.len();
            assert!(of >= 2, "{os}");
            let whole: Vec<String> = (1..=of).map(|k| format!("{k}/{of}")).collect();
            assert_eq!(split, whole, "{os}");
            for unseen in ["continue-on-error", "exclude:", "    if:"] {
                assert!(!build.contains(unseen), "{os}: {unseen}");
                assert!(!part.contains(unseen), "{os}: {unseen}");
            }
            needs.push_str(&format!(
                "      - test-build-{id}\n      - test-part-{id}\n"
            ));
        }
        // No platform's jobs but these five's and the night's Intel Mac's.
        assert_eq!(
            ci.matches("\n  test-build-").count(),
            CI_PLATFORMS.len() + 1
        );
        assert_eq!(ci.matches("\n  test-part-").count(), CI_PLATFORMS.len() + 1);
        // The build packs every test and runs the doctests; a part runs its share of the archive
        // its own platform's build handed on, and builds nothing.
        let build = workflow_job(&ci, "test-build-ubuntu");
        let archive = "${{ runner.temp }}/tests.tar.zst";
        let artifact = "          name: tests-${{ runner.os }}-${{ runner.arch }}\n";
        assert!(build.contains(&format!(
            "      - run: cargo nextest archive --workspace --all-features --locked \
             --archive-file {archive}\n"
        )));
        assert!(build.contains(&format!(
            "      - uses: actions/upload-artifact@v7\n        with:\n{artifact}          path: \
             {archive}\n          if-no-files-found: error\n"
        )));
        assert!(
            build.contains("      - run: cargo test --workspace --all-features --locked --doc\n")
        );
        let part = workflow_job(&ci, "test-part-ubuntu");
        assert!(part.contains(&format!(
            "      - uses: actions/download-artifact@v8\n        with:\n{artifact}          path: \
             ${{{{ runner.temp }}}}\n"
        )));
        assert!(part.contains(&format!(
            "      - run: cargo nextest run --archive-file {archive} --workspace-remap . \
             --no-fail-fast --partition count:${{{{ matrix.part }}}}\n"
        )));
        assert!(!part.contains("cargo test") && !part.contains("cargo build"));
        // The checks branch protection requires, one a platform, pass only when every build and
        // every part did: a skipped part, whose build failed, is no pass.
        let all = workflow_job(&ci, "test");
        assert!(all.contains(&format!("    needs:\n{needs}    if: always()\n")));
        assert!(all.contains(&format!("        os: [{}]\n", CI_PLATFORMS.join(", "))));
        let passed = vec!["success"; 2 * CI_PLATFORMS.len()].join(" ");
        assert!(all.contains(&format!(
            "        run: test \"${{{{ join(needs.*.result, ' ') }}}}\" = \"{passed}\"\n"
        )));
    }

    /// The jobs whose matrix has the other five platforms: each has an Intel Mac job of its name,
    /// which takes its env and steps. The rest of the Intel Mac's jobs take theirs from the first
    /// platform's.
    const SHARED_WITH_INTEL_MACS: [&str; 3] = ["examples", "python", "reports"];

    /// Panics unless `ci`, the text of `ci.yml`, checks Intel Macs each night as the other
    /// platforms are checked (ADR-411): each Intel Mac job takes its namesake's steps whole, so
    /// nothing checked on the other five platforms is left out there, and runs on the night's
    /// condition alone; the shared steps treat no machine apart; the tests run once each, in
    /// parts 1 to n of one split; the censuses' matrix has the Intel Mac; and the night's alert
    /// waits for `Intel Mac`, which passes only when every one of the jobs did.
    fn intel_mac_checks(ci: &str) {
        const NIGHTLY: &str = "    needs: scope\n    if: needs.scope.outputs.full == 'true'\n";
        // The tests: built once, then run in parts, as on the other platforms.
        let build = workflow_job(ci, "test-build-macos-intel");
        assert!(build.contains("    name: test (macos-15-intel, build)\n"));
        assert!(build.contains(NIGHTLY));
        assert!(build.contains(
            "    runs-on: macos-15-intel\n    env: *test-env\n    steps: *test-build-steps\n"
        ));
        let part = workflow_job(ci, "test-part-macos-intel");
        assert!(part.contains("    name: test (macos-15-intel, ${{ matrix.part }})\n"));
        assert!(part.contains("    needs: test-build-macos-intel\n"));
        assert!(part.contains("    runs-on: macos-15-intel\n    steps: *test-part-steps\n"));
        assert!(part.contains("      fail-fast: false\n"));
        let split = part.split_once("        part: [").unwrap().1;
        let split: Vec<&str> = split.split_once("]\n").unwrap().0.split(", ").collect();
        let of = split.len();
        assert!(of >= 2);
        let whole: Vec<String> = (1..=of).map(|k| format!("{k}/{of}")).collect();
        assert_eq!(split, whole);
        // The other checks a platform gets: each job's env and steps are its namesake's.
        let mut needs = String::from(
            "    needs:\n      - scope\n      - test-build-macos-intel\n      - \
             test-part-macos-intel\n",
        );
        for id in SHARED_WITH_INTEL_MACS {
            let all = workflow_job(ci, id);
            assert!(all.contains(&format!("    env: &{id}-env\n")), "{id}");
            assert!(all.contains(&format!("    steps: &{id}-steps\n")), "{id}");
            let intel = workflow_job(ci, &format!("{id}-macos-intel"));
            assert!(intel.contains(NIGHTLY), "{id}");
            assert!(intel.contains("        os: [macos-15-intel]\n"), "{id}");
            assert!(
                intel.contains(&format!(
                    "    runs-on: ${{{{ matrix.os }}}}\n    env: *{id}-env\n    steps: \
                     *{id}-steps\n"
                )),
                "{id}"
            );
            assert!(intel.contains("      fail-fast: false\n"), "{id}");
            needs.push_str(&format!("      - {id}-macos-intel\n"));
        }
        // The optimized build, and the jobs that take it (ADR-459).
        let taken = |id: &str, steps: &str, when: &str| {
            let intel = workflow_job(ci, &format!("{id}-macos-intel"));
            assert!(intel.contains(when), "{id}");
            assert!(
                intel.contains(&format!(
                    "    runs-on: macos-15-intel\n    env: *optimized-env\n    steps: *{steps}\n"
                )),
                "{id}"
            );
        };
        const FROM_BUILD: &str = "    needs: [scope, optimized-macos-intel]\n    if: \
                                  needs.scope.outputs.full == 'true'\n";
        taken("optimized", "optimized-steps", NIGHTLY);
        taken("validate", "validate-steps", FROM_BUILD);
        taken("fit-slice-part", "fit-slice-steps", FROM_BUILD);
        for id in ["optimized", "validate", "fit-slice-part"] {
            needs.push_str(&format!("      - {id}-macos-intel\n"));
        }
        // The shared steps treat no machine apart: none names the Intel Mac or asks the CPU, but
        // for two logs' whole census, which the Intel Mac runs in `census` (below).
        let shared = SHARED_WITH_INTEL_MACS.into_iter().chain([
            "test-build-ubuntu",
            "test-part-ubuntu",
            "optimized-ubuntu",
            "validate-ubuntu",
            "fit-slice-part-ubuntu",
        ]);
        for id in shared {
            let job = workflow_job(ci, id).replace(crate::ci_layout::TWO_LOGS_WHOLE, "");
            for apart in ["macos-15-intel", "runner.arch =", "runner.arch !", "X64"] {
                assert!(!job.contains(apart), "{id}: {apart}");
            }
        }
        // The fit's slice: parts 1 to n of one split.
        let slice = workflow_job(ci, "fit-slice-part-macos-intel");
        assert!(slice.contains("      fail-fast: false\n"));
        let split = slice.split_once("        part: [").unwrap().1;
        let split: Vec<&str> = split.split_once("]\n").unwrap().0.split(", ").collect();
        let of = split.len();
        let whole: Vec<String> = (1..=of).map(|k| format!("{k}/{of}")).collect();
        assert_eq!(split, whole);
        // Nothing lets an Intel Mac job fail quietly or drops one of its rows.
        let jobs: Vec<&str> = ci
            .lines()
            .filter_map(|l| l.strip_prefix("  ")?.strip_suffix(':'))
            .filter(|id| id.ends_with("-macos-intel"))
            .collect();
        assert_eq!(jobs.len(), 8, "{jobs:?}");
        for id in jobs.iter().copied().chain(["macos-intel"]) {
            let job = workflow_job(ci, id);
            for unseen in ["continue-on-error", "exclude:", "include:"] {
                assert!(!job.contains(unseen), "{id}: {unseen}");
            }
        }
        for id in jobs {
            assert!(needs.contains(&format!("      - {id}\n")), "{id}");
        }
        // The censuses run each night already, the Intel Mac among their platforms.
        let census = workflow_job(ci, "census");
        assert!(census.contains(NIGHTLY));
        assert!(census.contains(
            "        os: [ubuntu-latest, ubuntu-24.04-arm, macos-latest, macos-15-intel, \
             windows-latest, windows-11-arm]\n"
        ));
        // `Intel Mac` passes only when each of its jobs did, and the night's alert waits for it.
        let all = workflow_job(ci, "macos-intel");
        assert!(all.contains("    name: Intel Mac\n"));
        assert!(all.contains(&format!(
            "{needs}    if: ${{{{ !cancelled() && needs.scope.outputs.full == 'true' }}}}\n"
        )));
        let passed = ["success"; 9].join(" ");
        assert!(all.contains(&format!(
            "        run: test \"${{{{ join(needs.*.result, ' ') }}}}\" = \"{passed}\"\n"
        )));
        let alert = workflow_job(ci, "nightly-alert");
        let line = alert
            .lines()
            .find(|l| l.starts_with("    needs: ["))
            .unwrap();
        assert!(line.ends_with(", macos-intel]"), "{line}");
        assert!(alert.contains("contains(needs.*.result, 'failure')"));
    }

    /// `ci.yml` as it is committed, with Unix line ends.
    pub(crate) fn committed_ci() -> String {
        let root = crate::designs::root().unwrap();
        let ci = std::fs::read_to_string(root.join(".github/workflows/ci.yml")).unwrap();
        ci.replace("\r\n", "\n")
    }

    /// Intel Macs are checked each night and on a run started by hand with `full`, by jobs of
    /// their own that take the other platforms' steps ([`intel_mac_checks`], ADR-411).
    #[test]
    fn the_night_checks_intel_macs_as_the_other_platforms_are_checked() {
        intel_mac_checks(&committed_ci());
    }

    /// Each way of dropping or weakening an Intel Mac check fails [`intel_mac_checks`]: a job
    /// off the night's condition, with steps of its own, left out of `Intel Mac`, allowed to
    /// fail or on another machine; a part left out; a shared step that treats the Intel Mac
    /// apart; the censuses without it; `Intel Mac` asking for fewer passes or allowed to fail;
    /// and the alert not waiting for it.
    #[test]
    fn an_intel_mac_check_dropped_or_weakened_is_caught() {
        let ci = committed_ci();
        // `old` for `new`, at its first place in the job `id`.
        let in_job = |id: &str, old: &str, new: &str| {
            let job = ci.find(&format!("\n  {id}:\n")).unwrap();
            let at = job + ci[job..].find(old).unwrap();
            format!("{}{new}{}", &ci[..at], &ci[at + old.len()..])
        };
        let nightly = "    if: needs.scope.outputs.full == 'true'\n";
        let probes = [
            (
                "a job off the night's condition",
                in_job("examples-macos-intel", nightly, ""),
            ),
            (
                "a job with steps of its own",
                in_job(
                    "reports-macos-intel",
                    "    steps: *reports-steps\n",
                    "    steps:\n      - run: true\n",
                ),
            ),
            (
                "a job left out of `Intel Mac`",
                ci.replace("      - python-macos-intel\n", ""),
            ),
            (
                "a job allowed to fail",
                in_job(
                    "validate-macos-intel",
                    "    runs-on: macos-15-intel\n",
                    "    runs-on: macos-15-intel\n    continue-on-error: true\n",
                ),
            ),
            (
                "the tests' build on another machine",
                in_job(
                    "test-build-macos-intel",
                    "    runs-on: macos-15-intel\n",
                    "    runs-on: macos-latest\n",
                ),
            ),
            (
                "the fit's slice on another machine",
                in_job(
                    "fit-slice-part-macos-intel",
                    "    runs-on: macos-15-intel\n",
                    "    runs-on: macos-latest\n",
                ),
            ),
            (
                "the slice on another platform's build",
                in_job(
                    "fit-slice-part-macos-intel",
                    "optimized-macos-intel]\n",
                    "optimized-macos]\n",
                ),
            ),
            (
                "a test part left out",
                in_job("test-part-macos-intel", ", 6/6]\n", "]\n"),
            ),
            (
                "a shared step skipped on the Intel Mac",
                in_job(
                    "examples",
                    "      - if: env.RUN == 'true'\n        run: cargo run",
                    "      - if: env.RUN == 'true' && matrix.os != 'macos-15-intel'\n        run: \
                     cargo run",
                ),
            ),
            (
                "the censuses without the Intel Mac",
                in_job("census", "macos-latest, macos-15-intel, ", "macos-latest, "),
            ),
            (
                "`Intel Mac` asking for eight passes",
                in_job("macos-intel", "= \"success success ", "= \"success "),
            ),
            (
                "`Intel Mac` allowed to fail",
                in_job(
                    "macos-intel",
                    "    runs-on: ubuntu-latest\n",
                    "    runs-on: ubuntu-latest\n    continue-on-error: true\n",
                ),
            ),
            (
                "the alert not waiting for `Intel Mac`",
                ci.replace(", deny, site, macos-intel]", ", deny, site]"),
            ),
        ];
        for (what, broken) in probes {
            assert_ne!(broken, ci, "{what}: the edit changed nothing");
            let caught = std::panic::catch_unwind(|| intel_mac_checks(&broken)).is_err();
            assert!(caught, "{what} passed");
        }
    }

    /// Every `.rs` file under `folder`, build directories left out.
    fn rust_sources(folder: &Path, found: &mut Vec<PathBuf>) {
        for entry in std::fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                if path.file_name().is_some_and(|name| name != "target") {
                    rust_sources(&path, found);
                }
            } else if path.extension().is_some_and(|ext| ext == "rs") {
                found.push(path);
            }
        }
    }

    /// CI's test parts run from an archive in a checkout that has no build directory, so a test
    /// that takes a program's path from compile time (`env!` of the variable cargo names the
    /// program in, which `assert_cmd`'s two `cargo_bin` macros read) passes here and finds nothing
    /// there (ADR-400). The CLI's tests take the path at run time from one place,
    /// `support/bin.rs`: no other file may name the variable or use the macros, in the spellings
    /// it reads (`option_env!`, a space after the bracket, a line break).
    #[test]
    fn no_test_takes_a_programs_path_from_compile_time() {
        let root = crate::designs::root().unwrap();
        let mut sources = Vec::new();
        rust_sources(&root.join("crates"), &mut sources);
        rust_sources(&root.join("xtask"), &mut sources);
        assert!(sources.len() > 100, "{}", sources.len());
        let one_place = Path::new("crates/hpr-cli/tests/support/bin.rs");
        // Spelled in pieces, so this file doesn't hold what it looks for.
        let variable = concat!("CARGO_BIN", "_EXE_");
        let macros = [concat!("cargo_bin", "!"), concat!("cargo_bin", "_cmd!")];
        let mut found = Vec::new();
        for path in &sources {
            let text = std::fs::read_to_string(path).unwrap();
            let relative = path.strip_prefix(&root).unwrap();
            for (n, line) in text.lines().enumerate() {
                let named = line.contains(variable) && relative != one_place;
                if named || macros.iter().any(|name| line.contains(name)) {
                    found.push(format!("{}:{}", relative.display(), n + 1));
                }
            }
        }
        assert!(found.is_empty(), "{found:?}");
        let bin = std::fs::read_to_string(root.join(one_place)).unwrap();
        assert!(bin.contains(&format!("std::env::var_os(\"{variable}hpr\")")));
    }

    /// `git <args>` in `dir`, as a committer with a name.
    pub(crate) fn scratch_git(dir: &Path, args: &[&str]) -> String {
        let mut all = vec!["-c", "user.name=test", "-c", "user.email=test@example.com"];
        all.extend_from_slice(args);
        git_in(Some(dir), &all).unwrap()
    }

    /// Writes `text` to `path` under `dir` and commits everything; the commit's hash.
    fn scratch_commit(dir: &Path, path: &str, text: &str) -> String {
        let file = dir.join(path);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, text).unwrap();
        scratch_git(dir, &["add", "-A"]);
        scratch_git(dir, &["commit", "-q", "-m", path]);
        scratch_git(dir, &["rev-parse", "HEAD"])
    }

    #[test]
    fn a_run_speaks_for_a_head_only_on_top_of_main_and_past_pages_alone() {
        // CI's checkout holds one commit, so the history is a scratch repository's.
        let scratch = tempfile::tempdir().unwrap();
        let dir = scratch.path();
        let report = "a report of many lines\n".repeat(40);
        scratch_git(dir, &["init", "-q", "-b", "main"]);
        scratch_commit(dir, "validation/reports/census.md", &report);
        let fork = scratch_commit(dir, "docs/page.md", "a page\n");
        let main = scratch_commit(dir, "crates/code.rs", "the break\n");
        let speaks = |commit: &str, head: &str| speaks_for(Some(dir), "main", commit, head);

        // A branch that forked before main's last commit: its own run flew none of it.
        scratch_git(dir, &["checkout", "-q", "-b", "behind", &fork]);
        let behind = scratch_commit(dir, "docs/page.md", "a page, edited\n");
        assert_eq!(speaks(&behind, &behind), Ok(false));

        // The repair, on top of main: a run on its head speaks for it.
        scratch_git(dir, &["checkout", "-q", "-b", "repair", &main]);
        let fix = scratch_commit(dir, "crates/code.rs", "the fix\n");
        assert_eq!(speaks(&fix, &fix), Ok(true));
        // Pages alone since, a new page among them: the run on the fix still speaks.
        scratch_commit(dir, "docs/page.md", "a page, reworded\n");
        let pages = scratch_commit(dir, "docs/physics/new page.md", "another\n");
        assert_eq!(speaks(&fix, &pages), Ok(true));
        // A report moved under `docs/` is a page gained and a report lost: with renames on,
        // git would list the new path alone.
        scratch_git(
            dir,
            &["mv", "validation/reports/census.md", "docs/census.md"],
        );
        scratch_git(dir, &["commit", "-q", "-m", "move"]);
        let moved = scratch_git(dir, &["rev-parse", "HEAD"]);
        assert_eq!(
            scratch_git(dir, &["diff", "--name-only", "-M", &pages, &moved]),
            "docs/census.md"
        );
        assert_eq!(speaks(&pages, &moved), Ok(false));
        assert_eq!(speaks(&fix, &moved), Ok(false));
        // Code changed since: the earlier run doesn't speak, the head's own would.
        let code = scratch_commit(dir, "crates/code.rs", "the fix, again\n");
        assert_eq!(speaks(&moved, &code), Ok(false));
        assert_eq!(speaks(&code, &code), Ok(true));
        // Main moves on: the repair is behind it until main is merged in.
        scratch_git(dir, &["checkout", "-q", "main"]);
        scratch_commit(dir, "crates/other.rs", "more\n");
        assert_eq!(speaks(&code, &code), Ok(false));
        scratch_git(dir, &["checkout", "-q", "repair"]);
        scratch_git(dir, &["merge", "-q", "--no-edit", "main"]);
        let merged = scratch_git(dir, &["rev-parse", "HEAD"]);
        assert_eq!(speaks(&merged, &merged), Ok(true));
        // A commit git doesn't hold is an error, not a no.
        assert!(speaks("0123456789abcdef0123456789abcdef01234567", &merged).is_err());
    }

    #[test]
    fn only_pages_leave_an_earlier_full_run_standing() {
        assert!(pages_only(&[]));
        assert!(pages_only(&[
            "docs/physics/smoother.md",
            "README.md",
            "CHANGELOG.md"
        ]));
        assert!(pages_only(&["docs/decisions/0365-a-record.md"]));
        // Code, a report the censuses compare, a workflow, a page's figure, a Markdown file
        // elsewhere, and a path that only starts like a page's.
        for path in [
            "crates/hpr-flightdata/src/smoother.rs",
            "validation/reports/synthetic-flights.md",
            "validation/reports/synthetic-flights.json",
            ".github/workflows/ci.yml",
            "docs/images/figure.svg",
            "xtask/README.md",
            "docs.md",
            "docs/physics/smoother.md.rs",
        ] {
            assert!(!pages_only(&["docs/a.md", path]), "{path}");
        }
    }

    #[test]
    fn the_api_fields_read() {
        let runs: Runs = serde_json::from_str(
            r#"{"total_count":1,"workflow_runs":[{"id":41753918203,"event":"workflow_dispatch",
            "conclusion":"success","created_at":"2026-11-04T01:25:08Z","head_sha":"abc",
            "run_started_at":"2026-11-05T01:25:08Z",
            "status":"completed"}]}"#,
        )
        .unwrap();
        assert_eq!(runs.workflow_runs[0].id, 41_753_918_203);
        // The first attempt's time, not a re-run's.
        assert_eq!(runs.workflow_runs[0].created_at, "2026-11-04T01:25:08Z");
        let jobs: Jobs = serde_json::from_str(
            r#"{"total_count":1,"jobs":[{"name":"deploy","conclusion":null,"started_at":null,
            "completed_at":null,"status":"queued"}]}"#,
        )
        .unwrap();
        assert_eq!(job_seconds(&jobs.jobs[0]), Ok(None));
    }

    /// A page holding two passing runs, a failed one and one still going keeps only the passing
    /// ones, at most `count` of them, in the page's order (#1660).
    #[test]
    fn a_page_of_runs_keeps_the_passing_ones() {
        let page = r#"{"total_count":4,"workflow_runs":[
            {"id":4,"event":"push","status":"in_progress","conclusion":null,
             "created_at":"2026-11-27T20:33:57Z","head_sha":"d"},
            {"id":3,"event":"push","status":"completed","conclusion":"success",
             "created_at":"2026-11-27T13:53:42Z","head_sha":"c"},
            {"id":2,"event":"push","status":"completed","conclusion":"failure",
             "created_at":"2026-11-27T06:21:34Z","head_sha":"b"},
            {"id":1,"event":"push","status":"completed","conclusion":"success",
             "created_at":"2026-11-26T23:23:28Z","head_sha":"a"}]}"#;
        let ids = |runs: Vec<Run>| runs.iter().map(|run| run.id).collect::<Vec<_>>();
        assert_eq!(ids(passing_of(page, 10, "push runs").unwrap()), [3, 1]);
        assert_eq!(ids(passing_of(page, 1, "push runs").unwrap()), [3]);
        assert_eq!(
            ids(passing_of(page, 0, "push runs").unwrap()),
            Vec::<u64>::new()
        );
        let error = passing_of("{", 10, "push runs").unwrap_err();
        assert!(error.starts_with("reading push runs: "), "{error}");
    }

    /// Neither query asks GitHub to filter by status: its `status=success` left a passing run
    /// out for hours (#1660), so the runs are kept by their own conclusion.
    #[test]
    fn the_runs_queries_carry_no_status_filter() {
        for path in [main_runs_path("push"), own_runs_path("abc")] {
            assert!(!path.contains("status="), "{path}");
            assert!(path.contains(&format!("per_page={RUNS_PAGE}")), "{path}");
        }
        assert!(main_runs_path("push").contains("branch=main&event=push&"));
        assert!(own_runs_path("abc").contains("?event=workflow_dispatch&head_sha=abc&"));
    }

    /// The names the check reads are `ci.yml`'s: `types` skips on a change to research notes
    /// alone, a `census` job runs on every platform, and `fit intervals` checks the fit's parts.
    #[test]
    fn the_job_names_read_are_ci_yml_s() {
        let root = crate::designs::root().unwrap();
        let ci = std::fs::read_to_string(root.join(".github/workflows/ci.yml")).unwrap();
        let ci = ci.replace("\r\n", "\n");
        let types = &ci[ci.find("\n  types:\n").unwrap()..];
        let types = &types[..types[1..].find("\n  # ").unwrap_or(types.len() - 1)];
        assert!(types.contains("    name: types\n"), "{types}");
        assert!(
            types.contains("    if: needs.scope.outputs.notes != 'true'\n"),
            "{types}"
        );
        assert!(ci.contains("    name: census (${{ matrix.os }})\n"));
        assert!(ci.contains("    name: fit intervals\n"));
        assert!(ci.contains("  push:\n    branches: [main]\n"));
        assert!(ci.contains("  schedule:\n"));
    }

    /// Whether a workflow line runs rustup's install itself: `rustup install` or `rustup
    /// toolchain install`, with any of rustup's own options (`-v`, `+stable`) between, however
    /// spaced or quoted, in any line but a comment, so a line of a `run: |` block counts as a
    /// `run:` line does. A command continued onto the next line with `\` isn't read whole.
    fn bare_toolchain_install(line: &str) -> bool {
        if line.trim_start().starts_with('#') {
            return false;
        }
        let words: Vec<&str> = line
            .split(|c: char| !(c.is_ascii_alphanumeric() || "_.+/-".contains(c)))
            .filter(|w| !w.is_empty())
            .collect();
        words.iter().enumerate().any(|(at, &word)| {
            let command: Vec<&str> = words[at + 1..]
                .iter()
                .copied()
                .skip_while(|w| w.starts_with('-') || w.starts_with('+'))
                .take(2)
                .collect();
            word == "rustup"
                && (command.first() == Some(&"install") || command == ["toolchain", "install"])
        })
    }

    /// Each spelling listed here of a step running rustup's install itself is found, and the
    /// script, a comment, rustup's other commands and a `cargo install` after one are not.
    #[test]
    fn a_bare_toolchain_install_is_found_however_it_is_written() {
        for bare in [
            "      - run: rustup toolchain install",
            "        run: rustup toolchain install stable",
            "          rustup  toolchain\tinstall --profile minimal",
            "      - run: \"rustup toolchain install\"",
            "      - run: cargo --version && rustup install stable",
            "      - run: x;rustup toolchain install",
            "      - run: echo $(rustup toolchain install)",
            "      - run: rustup -v toolchain install",
            "      - run: rustup +stable toolchain install",
        ] {
            assert!(bare_toolchain_install(bare), "{bare}");
        }
        for fine in [
            "      - run: scripts/rustup-install.sh",
            "      # rustup toolchain install, tried again on a failed download",
            "      - run: rustup show",
            "      - run: rustup component list --installed",
            "      - run: rustup show; cargo install cargo-nextest",
        ] {
            assert!(!bare_toolchain_install(fine), "{fine}");
        }
    }

    /// Every workflow that installs the toolchain does it through `scripts/rustup-install.sh`,
    /// under bash (a Windows runner's default shell is PowerShell), so a download that fails for
    /// a moment is tried again instead of failing the job: on 2026-12-13 one DNS lookup failed a
    /// night (#1989).
    #[test]
    fn every_workflow_installs_the_toolchain_through_the_retrying_script() {
        let root = crate::designs::root().unwrap();
        let mut installs = std::collections::BTreeMap::new();
        for entry in std::fs::read_dir(root.join(".github/workflows")).unwrap() {
            let path = entry.unwrap().path();
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            let text = std::fs::read_to_string(&path)
                .unwrap()
                .replace("\r\n", "\n");
            let lines: Vec<&str> = text.lines().collect();
            for (at, line) in lines.iter().enumerate() {
                let step = line.trim_start().trim_start_matches("- ");
                assert!(
                    !bare_toolchain_install(line),
                    "{name}:{}: install the toolchain with scripts/rustup-install.sh",
                    at + 1
                );
                if step == "run: scripts/rustup-install.sh" {
                    *installs.entry(name.clone()).or_insert(0) += 1;
                    let shell = format!("{}shell: bash", " ".repeat(line.len() - step.len()));
                    assert_eq!(
                        lines.get(at + 1).copied(),
                        Some(shell.as_str()),
                        "{name}:{}: the script runs under bash",
                        at + 2
                    );
                }
            }
        }
        for workflow in ["ci.yml", "release.yml", "regenerate-references.yml"] {
            assert!(
                installs.get(workflow).is_some_and(|&n| n > 0),
                "{installs:?}"
            );
        }
    }

    /// `scripts/rustup-install.sh` runs `rustup toolchain install` again after a failure, up to
    /// one attempt more than it has delays, and fails once every attempt has. A fake `rustup`
    /// that fails its first calls stands in for a network that is down for a while (#1989).
    #[cfg(unix)]
    #[test]
    fn the_install_script_tries_again_after_a_failed_download() {
        use std::os::unix::fs::PermissionsExt;
        let root = crate::designs::root().unwrap();
        let script = root.join("scripts/rustup-install.sh");
        // The script's success, the fake's calls, one a line, and the script's stderr.
        let run = |failures: u32, delays: &str| -> (bool, String, String) {
            let scratch = tempfile::tempdir().unwrap();
            let dir = scratch.path();
            let calls = dir.join("calls");
            let fake = dir.join("rustup");
            let body = format!(
                "#!/bin/sh\necho \"$*\" >> '{calls}'\ntest \"$(grep -c . '{calls}')\" -gt {failures}\n",
                calls = calls.display()
            );
            std::fs::write(&fake, body).unwrap();
            std::fs::set_permissions(&fake, std::fs::Permissions::from_mode(0o755)).unwrap();
            let path = format!(
                "{}:{}",
                dir.display(),
                std::env::var("PATH").unwrap_or_default()
            );
            let out = std::process::Command::new("bash")
                .arg(&script)
                .env("PATH", path)
                .env("RUSTUP_INSTALL_DELAYS", delays)
                .output()
                .unwrap();
            let calls = std::fs::read_to_string(calls).unwrap_or_default();
            (
                out.status.success(),
                calls,
                String::from_utf8_lossy(&out.stderr).into_owned(),
            )
        };
        let install = "toolchain install\n";

        // The first attempt works: one call, nothing said.
        let (ok, calls, err) = run(0, "0 0 0");
        assert!(ok && err.is_empty(), "{err}");
        assert_eq!(calls, install);
        // Two failed downloads, then one that works: the job goes on.
        let (ok, calls, err) = run(2, "0 0 0");
        assert!(ok, "{err}");
        assert_eq!(calls, install.repeat(3));
        assert!(
            err.contains("attempt 2 of 4 failed; trying again in 0 s"),
            "{err}"
        );
        // Down through every attempt: the step fails after the fourth.
        let (ok, calls, err) = run(9, "0 0 0");
        assert!(!ok);
        assert_eq!(calls, install.repeat(4));
        assert!(err.contains("all 4 attempts failed"), "{err}");
        // The attempts follow the delays given: one delay, two attempts.
        let (ok, calls, _) = run(9, "0");
        assert!(!ok);
        assert_eq!(calls, install.repeat(2));
        // A delay that is no whole number of seconds stops the script before rustup runs.
        for delays in ["0 x", "1.5", "-1"] {
            let (ok, calls, err) = run(0, delays);
            assert!(!ok && calls.is_empty(), "{delays}: {calls}");
            assert!(err.contains("not a whole number of seconds"), "{err}");
        }
    }
}
