//! `cargo xtask benchmark [--check | --cases [--check] | --score <file>]`: the open benchmark
//! (M2.6, ADR-209 §9), public real flights that any simulator can be scored on by one rule.
//!
//! The rule, the cases and the predictions file are [`hpr_validate::benchmark`]'s. This command:
//!
//! - with no flag, writes HPR Sim's predictions file from the committed real-flights report, scores
//!   every file under `validation/benchmark/predictions/`, and writes
//!   `validation/reports/benchmark.{json,md}` and the tables of `docs/benchmark.md`. It reads only committed files, so `--check` runs
//!   anywhere, and a test here runs it;
//! - with `--score <file>`, scores one predictions file, anyone's, and prints it. It writes nothing;
//! - with `--cases`, makes the cases again from `refs/` (each flight's design, table of air, motor
//!   and log), HPR Sim's flights with the whole base's drag under power, which the report sets
//!   beside the scores, and OpenRocket's inputs under `corpus-out/benchmark/`, which
//!   `validation/oracles/openrocket/benchmark.py` flies. With `--check` it writes neither the cases
//!   nor their files, and fails unless the committed ones reproduce and OpenRocket flew these inputs.
//!
//! OpenRocket's predictions are taken only from a run whose scripts are the committed ones and whose
//! rockets weigh and balance as the cases' do ([`weighed_problems`]).

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use hpr_core::random::SeededRng;
use hpr_validate::benchmark::{
    self, Built, CASES, CaseMass, CaseScore, CaseWeather, Cases, DIR, Means, PREDICTIONS_DIR,
    PREDICTIONS_FORMAT, Predictions, RULE, Score, WHOLE_BASE_FILE,
};
use hpr_validate::known_issues::{self, Warning};
use hpr_validate::real_flight::{Altimeter, ERA5_CREDIT};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::fixture_flights::openrocket_day;
use crate::ork_supply::sha256;

pub const USAGE: &str = "\
  benchmark [--check | --cases [--check] | --score <file>]
                           Score every simulator's predictions file under
                           validation/benchmark/predictions/ on the open benchmark's real flights,
                           by one rule, and write validation/reports/benchmark.{md,json} and the
                           tables of docs/benchmark.md; --check writes nothing and fails unless
                           they are current. --score prints one file's score, anyone's. --cases
                           makes the cases again from refs/, flies HPR Sim with the whole base's
                           drag under power, and writes OpenRocket's inputs under
                           corpus-out/benchmark/.";

/// The docs page, whose score and flight tables this command writes.
pub(crate) const DOCS_PAGE: &str = "docs/benchmark.md";

/// The committed report and its page.
pub(crate) const REPORT_JSON: &str = "validation/reports/benchmark.json";
pub(crate) const REPORT_MD: &str = "validation/reports/benchmark.md";

/// HPR Sim's predictions file, written from the real-flights report.
const HPR_FILE: &str = "validation/benchmark/predictions/hpr-sim.json";

/// OpenRocket's, written by its script.
const OPENROCKET_FILE: &str = "validation/benchmark/predictions/openrocket.json";

/// What that script flies.
const OPENROCKET_INPUTS: &str = "corpus-out/benchmark/openrocket-inputs.json";

/// The resamples of a paired interval, and its seed: this benchmark's milestone, M2.6.
const RESAMPLES: u32 = 10_000;
const SEED: u64 = 26;

/// How far OpenRocket's rocket may weigh from the case's: a share of the mass, and m of its balance
/// point. A design read as another rocket misses by far more; both leave room for the 4 decimals
/// each is kept to, and for a thrust curve's mass read between its points.
const MASS_WITHIN: f64 = 0.001;
const BALANCE_WITHIN_M: f64 = 0.002;

/// Two simulators on the flights both flew: the first's mean absolute error less the second's.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Pair {
    /// The two simulators.
    pub simulators: (String, String),
    /// The flights both flew.
    pub flights: usize,
    /// The rockets those flights are of: the unit resampled.
    pub rockets: usize,
    /// The first's mean absolute error over them, per cent, and the second's.
    pub mean_absolute_error_percent: (f64, f64),
    /// The first's less the second's, points of a per cent.
    pub difference: f64,
    /// The paired bootstrap's 95% interval on that difference, resampled by rocket.
    pub interval: Option<(f64, f64)>,
    /// The flights each came closer on.
    pub closer: (usize, usize),
}

/// The report.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Report {
    /// What wrote it.
    pub generated_by: String,
    /// The version of the cases.
    pub cases_version: u32,
    /// The SHA-256 of the cases file.
    pub cases_sha256: String,
    /// The rule.
    pub rule: String,
    /// The flights.
    pub flights: usize,
    /// Each simulator's score, by [`order`].
    pub scores: Vec<Score>,
    /// Every two simulators on the flights both flew.
    pub pairs: Vec<Pair>,
    /// HPR Sim's score with the whole base's drag kept under power, as OpenRocket keeps it
    /// ([`benchmark::whole_base_predictions`]). No simulator's entry, so it isn't in `scores`.
    pub whole_base: Score,
    /// That score against OpenRocket's.
    pub whole_base_pair: Pair,
}

pub fn run(args: &[String]) -> Result<(), String> {
    let root = crate::designs::root()?;
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args.as_slice() {
        [] => {
            for (path, text) in committed_texts(&root)? {
                write(&root, path, &text)?;
            }
            let report = report(&root)?;
            print_scores(&report.scores);
            write(&root, REPORT_JSON, &pretty(&report)?)?;
            write(&root, REPORT_MD, &page(&root, &report)?)?;
            write(&root, DOCS_PAGE, &docs_page(&root, &report)?)?;
            println!("benchmark: wrote {REPORT_JSON}, {REPORT_MD} and {DOCS_PAGE}'s tables");
            Ok(())
        }
        ["--check"] => {
            check(&root)?;
            println!("benchmark: the committed report is current");
            Ok(())
        }
        ["--score", file] => {
            let cases = benchmark::read_cases(&root).map_err(|error| error.to_string())?;
            let text =
                fs::read_to_string(file).map_err(|error| format!("reading {file}: {error}"))?;
            let score = scored(&root, &cases, named(&root, file), &text)?;
            print_flights(&cases, &score);
            print_scores(std::slice::from_ref(&score));
            Ok(())
        }
        ["--cases"] => make_cases(&root, false),
        ["--cases", "--check"] => make_cases(&root, true),
        _ => Err(format!("usage:\n{USAGE}")),
    }
}

/// `value` as indented JSON that ends in a newline.
fn pretty(value: &impl Serialize) -> Result<String, String> {
    serde_json::to_string_pretty(value)
        .map(|text| text + "\n")
        .map_err(|error| error.to_string())
}

/// Writes `text` to `path`, making its folder.
fn write(root: &Path, path: &str, text: &str) -> Result<(), String> {
    let full = root.join(path);
    if let Some(folder) = full.parent() {
        fs::create_dir_all(folder).map_err(|error| format!("{path}: {error}"))?;
    }
    fs::write(&full, text).map_err(|error| format!("writing {path}: {error}"))
}

/// Fails unless the file at `path` holds `text`.
fn current(root: &Path, path: &str, text: &str, how: &str) -> Result<(), String> {
    let committed =
        fs::read_to_string(root.join(path)).map_err(|error| format!("reading {path}: {error}"))?;
    if committed == text {
        Ok(())
    } else {
        Err(format!("{path} is stale: run `{how}`"))
    }
}

/// The committed files this command writes from other committed files, before it scores.
fn committed_texts(root: &Path) -> Result<Vec<(&'static str, String)>, String> {
    let cases = benchmark::read_cases(root).map_err(|error| error.to_string())?;
    let hpr = benchmark::hpr_predictions(root, &cases).map_err(|error| error.to_string())?;
    Ok(vec![(HPR_FILE, pretty(&hpr)?)])
}

/// Fails unless every committed file of the benchmark follows from the others.
pub(crate) fn check(root: &Path) -> Result<Report, String> {
    let how = "cargo xtask benchmark";
    for (path, text) in committed_texts(root)? {
        current(root, path, &text, how)?;
    }
    let report = report(root)?;
    current(root, REPORT_JSON, &pretty(&report)?, how)?;
    current(root, REPORT_MD, &page(root, &report)?, how)?;
    current(root, DOCS_PAGE, &docs_page(root, &report)?, how)?;
    Ok(report)
}

/// The predictions files, by path, in the order of their names.
fn predictions_files(root: &Path) -> Result<Vec<String>, String> {
    let entries = fs::read_dir(root.join(PREDICTIONS_DIR))
        .map_err(|error| format!("reading {PREDICTIONS_DIR}: {error}"))?;
    let mut files = Vec::new();
    for entry in entries {
        let name = entry
            .map_err(|error| format!("reading {PREDICTIONS_DIR}: {error}"))?
            .file_name()
            .to_string_lossy()
            .into_owned();
        if name.ends_with(".json") {
            files.push(format!("{PREDICTIONS_DIR}/{name}"));
        }
    }
    files.sort();
    Ok(files)
}

/// `file`, or [`OPENROCKET_FILE`] if it is that file under another spelling of its path, so that
/// its run is checked however it's named.
fn named<'a>(root: &Path, file: &'a str) -> &'a str {
    let committed = root.join(OPENROCKET_FILE).canonicalize();
    match (Path::new(file).canonicalize(), committed) {
        (Ok(given), Ok(committed)) if given == committed => OPENROCKET_FILE,
        _ => file,
    }
}

/// Refuses a file that takes the name of a simulator already scored, or one of the two this project
/// flies in a file that isn't theirs. Capitals, spaces and punctuation don't make a name another's.
fn own_name(file: &str, name: &str, taken: &[&str]) -> Result<(), String> {
    let plain = |name: &str| -> String {
        let letters = name.chars().filter(char::is_ascii_alphanumeric);
        letters.collect::<String>().to_ascii_lowercase()
    };
    for (theirs, path) in [("HPR Sim", HPR_FILE), ("OpenRocket", OPENROCKET_FILE)] {
        if (plain(name) == plain(theirs) || file == path) && (name != theirs || file != path) {
            return Err(format!(
                "{file} is named `{name}`: `{theirs}` is {path}'s name and no other's"
            ));
        }
    }
    match taken.iter().find(|other| plain(other) == plain(name)) {
        Some(other) => Err(format!("two predictions files are {other}'s: {file} too")),
        None => Ok(()),
    }
}

/// HPR Sim's score with the whole base's drag under power, from its committed file: refused once
/// HPR Sim's own flights have moved from those it was flown beside.
fn whole_base(root: &Path, cases: &Cases) -> Result<Score, String> {
    let text = fs::read_to_string(root.join(WHOLE_BASE_FILE))
        .map_err(|error| format!("reading {WHOLE_BASE_FILE}: {error}"))?;
    whole_base_of(root, cases, &text)
}

/// [`whole_base`], from the file's text.
fn whole_base_of(root: &Path, cases: &Cases, text: &str) -> Result<Score, String> {
    let file = benchmark::read_predictions(WHOLE_BASE_FILE, text, cases)
        .map_err(|error| error.to_string())?;
    let hpr = benchmark::hpr_predictions(root, cases).map_err(|error| error.to_string())?;
    let beside = json!({ "beside_apogees_m": benchmark::beside_apogees_m(&hpr) });
    if file.record != Some(beside) {
        return Err(format!(
            "{WHOLE_BASE_FILE} was flown beside other flights of HPR Sim's: run `cargo xtask \
             benchmark --cases`"
        ));
    }
    benchmark::score(root, cases, &file).map_err(|error| error.to_string())
}

/// The score of the predictions file `file`, whose text is `text`.
fn scored(root: &Path, cases: &Cases, file: &str, text: &str) -> Result<Score, String> {
    let predictions =
        benchmark::read_predictions(file, text, cases).map_err(|error| error.to_string())?;
    if file == OPENROCKET_FILE {
        openrocket_run_holds(root, cases, &predictions)?;
    }
    benchmark::score(root, cases, &predictions).map_err(|error| error.to_string())
}

/// The report from the committed cases and predictions files.
pub(crate) fn report(root: &Path) -> Result<Report, String> {
    let cases = benchmark::read_cases(root).map_err(|error| error.to_string())?;
    let mut scores = Vec::new();
    for file in predictions_files(root)? {
        let text = fs::read_to_string(root.join(&file))
            .map_err(|error| format!("reading {file}: {error}"))?;
        let score = scored(root, &cases, &file, &text)?;
        let taken: Vec<&str> = scores
            .iter()
            .map(|other: &Score| other.simulator.as_str())
            .collect();
        own_name(&file, &score.simulator, &taken)?;
        scores.push(score);
    }
    order(&mut scores);
    let mut pairs = Vec::new();
    for (index, first) in scores.iter().enumerate() {
        for second in &scores[index + 1..] {
            pairs.extend(pair(&cases, first, second));
        }
    }
    let whole_base = whole_base(root, &cases)?;
    let whole_base_pair = scores
        .iter()
        .find(|score| score.simulator == "OpenRocket")
        .and_then(|openrocket| pair(&cases, &whole_base, openrocket))
        .ok_or("OpenRocket flew no flight to set beside HPR Sim's whole base")?;
    let text = fs::read(root.join(CASES)).map_err(|error| format!("reading {CASES}: {error}"))?;
    Ok(Report {
        generated_by: "cargo xtask benchmark".to_owned(),
        cases_version: cases.version,
        cases_sha256: sha256(&text),
        rule: RULE.to_owned(),
        flights: cases.cases.len(),
        scores,
        pairs,
        whole_base,
        whole_base_pair,
    })
}

/// The scores' order: the simulators that flew the most flights first, and among those the
/// smallest mean absolute error, then the name. One that flew fewer flights can't pass one that
/// flew more.
fn order(scores: &mut [Score]) {
    let key = |score: &Score| {
        score.flown.as_ref().map_or((0, f64::INFINITY), |means| {
            (means.flights, means.mean_absolute_error_percent)
        })
    };
    scores.sort_by(|a, b| {
        let ((flown_a, error_a), (flown_b, error_b)) = (key(a), key(b));
        flown_b
            .cmp(&flown_a)
            .then(error_a.total_cmp(&error_b))
            .then_with(|| a.simulator.cmp(&b.simulator))
    });
}

/// `first` against `second` on the flights both flew, or `None` if there are none.
fn pair(cases: &Cases, first: &Score, second: &Score) -> Option<Pair> {
    let mut by_rocket: BTreeMap<&str, Vec<(f64, f64)>> = BTreeMap::new();
    for ((case, a), b) in cases.cases.iter().zip(&first.cases).zip(&second.cases) {
        if let (Some(a), Some(b)) = (a.error_percent, b.error_percent) {
            by_rocket
                .entry(case.rocket.as_str())
                .or_default()
                .push((a.abs(), b.abs()));
        }
    }
    let both: Vec<(f64, f64)> = by_rocket.values().flatten().copied().collect();
    let count = f64::from(u32::try_from(both.len()).ok().filter(|&n| n > 0)?);
    let means = (
        both.iter().map(|(a, _)| a).sum::<f64>() / count,
        both.iter().map(|(_, b)| b).sum::<f64>() / count,
    );
    let rockets: Vec<Vec<f64>> = by_rocket
        .values()
        .map(|flights| flights.iter().map(|(a, b)| a - b).collect())
        .collect();
    Some(Pair {
        simulators: (first.simulator.clone(), second.simulator.clone()),
        flights: both.len(),
        rockets: rockets.len(),
        mean_absolute_error_percent: means,
        difference: means.0 - means.1,
        interval: rocket_interval(&rockets),
        closer: (
            both.iter().filter(|(a, b)| a < b).count(),
            both.iter().filter(|(a, b)| b < a).count(),
        ),
    })
}

/// The percentile interval, at 95%, on the mean of the flights' differences, resampled by rocket:
/// each of [`RESAMPLES`] resamples draws as many rockets as there are, with replacement, and takes
/// the mean over all the flights of those drawn (B. Efron and R. J. Tibshirani, *An Introduction to
/// the Bootstrap*, 1993, §13.3; a cluster is drawn whole because two flights of one rocket share
/// its design's errors, ADR-279). It is approximate, and on so few rockets it can cover less than
/// 95%. `None` for 3 rockets or fewer, where it is only the rockets' own range.
fn rocket_interval(rockets: &[Vec<f64>]) -> Option<(f64, f64)> {
    if !crate::collection_errors::resolves(rockets.len(), 0.95) {
        return None;
    }
    let count = u64::try_from(rockets.len()).ok()?;
    // A draw below the largest multiple of the count is kept, so each rocket is equally likely.
    let zone = u64::MAX - u64::MAX % count;
    let mut rng = SeededRng::seed_from_u64(SEED);
    let mut means: Vec<f64> = (0..RESAMPLES)
        .map(|_| {
            let (mut sum, mut flights) = (0.0, 0_u32);
            for _ in 0..rockets.len() {
                let index = loop {
                    let draw = rng.next_u64();
                    if draw < zone {
                        break draw % count;
                    }
                };
                // The index is below the count of rockets, a usize.
                for difference in &rockets[usize::try_from(index).unwrap_or(0)] {
                    sum += difference;
                    flights += 1;
                }
            }
            sum / f64::from(flights)
        })
        .collect();
    means.sort_by(f64::total_cmp);
    // The smallest mean at or below which 2.5% and 97.5% of the resamples lie.
    let at = |rank: u32| {
        usize::try_from(rank)
            .ok()
            .and_then(|r| means.get(r - 1))
            .copied()
    };
    Some((at(RESAMPLES / 40)?, at(RESAMPLES - RESAMPLES / 40)?))
}

/// What of an OpenRocket run's record isn't the case's rocket: a mass or a balance point, at
/// liftoff or once the motor is spent, further off than [`MASS_WITHIN`] or [`BALANCE_WITHIN_M`].
fn weighed_problems(id: &str, case: &CaseMass, flown: &Value) -> Vec<String> {
    let mut problems = Vec::new();
    for (key, ours, within) in [
        ("liftoff_kg", case.liftoff_kg, MASS_WITHIN * case.liftoff_kg),
        ("burnout_kg", case.burnout_kg, MASS_WITHIN * case.burnout_kg),
        ("liftoff_cg_aft_m", case.liftoff_cg_aft_m, BALANCE_WITHIN_M),
        ("burnout_cg_aft_m", case.burnout_cg_aft_m, BALANCE_WITHIN_M),
    ] {
        match flown.get(key).and_then(Value::as_f64) {
            Some(theirs) if (theirs - ours).abs() <= within => {}
            Some(theirs) => problems.push(format!(
                "{id}: OpenRocket's {key} is {theirs}, the case's {ours}"
            )),
            None => problems.push(format!("{id}: OpenRocket's record has no {key}")),
        }
    }
    problems
}

/// Fails unless OpenRocket's predictions come from the committed scripts, on the committed cases'
/// designs, motors, launches and air, and each rocket it flew weighs and balances as the case's
/// does.
fn openrocket_run_holds(
    root: &Path,
    cases: &Cases,
    predictions: &Predictions,
) -> Result<(), String> {
    let rerun = "run `cargo xtask benchmark --cases`, then \
                 `refs/venv/bin/python validation/oracles/openrocket/benchmark.py`";
    let record = predictions
        .record
        .as_ref()
        .ok_or_else(|| format!("{OPENROCKET_FILE} has no record of its run: {rerun}"))?;
    let scripts = record["scripts_sha256"]
        .as_object()
        .filter(|scripts| !scripts.is_empty())
        .ok_or_else(|| format!("{OPENROCKET_FILE} names no script: {rerun}"))?;
    for (path, recorded) in scripts {
        let bytes = fs::read(root.join(path)).map_err(|error| format!("{path}: {error}"))?;
        if recorded.as_str() != Some(sha256(&bytes).as_str()) {
            return Err(format!(
                "{path} changed since it wrote {OPENROCKET_FILE}: {rerun}"
            ));
        }
    }
    let mut problems = Vec::new();
    for case in &cases.cases {
        if record["flown_sha256"][&case.id] != benchmark::flown_sha256(case).as_str() {
            problems.push(format!(
                "{}: OpenRocket flew it before its design, motor, launch or air changed: {rerun}",
                case.id
            ));
        }
    }
    for answer in &predictions.predictions {
        if answer.apogee_m.is_none() {
            continue;
        }
        let case = cases
            .cases
            .iter()
            .find(|case| case.id == answer.case)
            .ok_or_else(|| format!("{OPENROCKET_FILE}: `{}` is not a case", answer.case))?;
        problems.extend(weighed_problems(
            &case.id,
            &case.mass,
            &record["weighed"][&case.id],
        ));
    }
    if problems.is_empty() {
        Ok(())
    } else {
        Err(problems.join("\n"))
    }
}

/// OpenRocket's inputs: what its script flies, from the committed cases and their motors' tables.
fn openrocket_inputs(root: &Path, built: &[Built]) -> Result<String, String> {
    let mut cases = Vec::new();
    for Built { case, motor, .. } in built {
        let day = benchmark::day(root, case).map_err(|error| error.to_string())?;
        let launch = &case.launch;
        cases.push(match (motor, day) {
            (Some(motor), Some((air, wind))) => json!({
                "id": case.id,
                "flown_sha256": benchmark::flown_sha256(case),
                "ork": case.design.ork.path,
                "ork_sha256": case.design.ork.sha256,
                "airframe": {
                    "motor": motor,
                    "launch_altitude_m": launch.elevation_m,
                    "launch_latitude_deg": launch.latitude_deg,
                    "launch_longitude_deg": launch.longitude_deg,
                    "rod_length_m": launch.rail_length_m,
                    "rod_angle_rad": (90.0 - launch.rail_inclination_deg).to_radians(),
                    "rod_direction_rad": launch.rail_heading_deg.to_radians(),
                    "weather": openrocket_day(&case.id, launch.elevation_m, &air, &wind)?,
                },
            }),
            (None, None) => json!({
                "id": case.id,
                "flown_sha256": benchmark::flown_sha256(case),
                "ork_sha256": case.design.ork.sha256,
                "ork": hpr_validate::public_predictions::DESIGN_FILE_FLIGHTS
                    .iter()
                    .find(|flight| flight.id == case.id)
                    .map(|flight| format!("{}/{}", flight.repository.dest, flight.design)),
                "stored": case.design.ork_simulation,
            }),
            _ => {
                return Err(format!(
                    "{}: a motor or a table of air without the other",
                    case.id
                ));
            }
        });
    }
    pretty(&json!({
        "predictions_format": PREDICTIONS_FORMAT,
        "cases_version": benchmark::VERSION,
        "cases": cases,
    }))
}

/// Makes the cases from `refs/`, and writes them and OpenRocket's inputs, or with `check` fails
/// unless the committed ones are the same.
fn make_cases(root: &Path, check: bool) -> Result<(), String> {
    let built = benchmark::build(root).map_err(|error| error.to_string())?;
    let how = "cargo xtask benchmark --cases";
    let mut files: Vec<(&str, String)> = built
        .iter()
        .flat_map(|built| &built.files)
        .map(|(path, text)| (path.as_str(), text.clone()))
        .collect();
    let cases = benchmark::cases_of(&built);
    files.push((CASES, pretty(&cases)?));
    let whole_base =
        benchmark::whole_base_predictions(root, &cases).map_err(|error| error.to_string())?;
    files.push((WHOLE_BASE_FILE, pretty(&whole_base)?));
    for (path, text) in &files {
        if check {
            current(root, path, text, how)?;
        } else {
            write(root, path, text)?;
        }
    }
    let inputs = openrocket_inputs(root, &built)?;
    if check {
        let text = fs::read_to_string(root.join(OPENROCKET_FILE))
            .map_err(|error| format!("reading {OPENROCKET_FILE}: {error}"))?;
        let flown: Value = serde_json::from_str(&text)
            .map_err(|error| format!("reading {OPENROCKET_FILE}: {error}"))?;
        if flown["record"]["inputs_sha256"].as_str() != Some(sha256(inputs.as_bytes()).as_str()) {
            return Err(format!(
                "{OPENROCKET_FILE} was flown on other inputs: run `{how}`, then \
                 `refs/venv/bin/python validation/oracles/openrocket/benchmark.py`"
            ));
        }
        println!("benchmark: the {} cases reproduce", built.len());
    } else {
        write(root, OPENROCKET_INPUTS, &inputs)?;
        println!(
            "benchmark: wrote {} files under {DIR} and {OPENROCKET_INPUTS}",
            files.len()
        );
    }
    Ok(())
}

/// Prints one line a simulator.
fn print_scores(scores: &[Score]) {
    for score in scores {
        match &score.flown {
            Some(means) => println!(
                "benchmark: {} {}: {} of {} flights, mean absolute error {:.2}%, mean error \
                 {:+.2}%, {} within 5%",
                score.simulator,
                score.simulator_version,
                means.flights,
                score.cases.len(),
                means.mean_absolute_error_percent,
                means.mean_error_percent,
                means.within_5_percent
            ),
            None => println!("benchmark: {} flew no flight", score.simulator),
        }
    }
}

/// Prints one line a flight.
fn print_flights(cases: &Cases, score: &Score) {
    for (case, row) in cases.cases.iter().zip(&score.cases) {
        match (row.apogee_m, row.reading_m, row.error_percent) {
            (Some(height), Some(reading), Some(error)) => println!(
                "benchmark: {:<16} logged {:>7.1} m  predicted {height:>7.1} m, read as \
                 {reading:>7.1} m  {error:>+6.2}%",
                case.id, case.log.apogee_m
            ),
            _ => println!(
                "benchmark: {:<16} not flown: {}",
                case.id,
                row.not_flown.as_deref().unwrap_or("no reason given")
            ),
        }
    }
}

/// `value` with its sign and `decimals` decimals, a minus sign for a hyphen.
fn signed(value: f64, decimals: usize) -> String {
    let text = format!("{value:+.decimals$}");
    // Zero has no sign.
    if text[1..].chars().all(|c| c == '0' || c == '.') {
        text[1..].to_owned()
    } else {
        text.replace('-', "−")
    }
}

/// The open issues that bear on the scores ([`known_issues`]).
fn warnings(cases: &Cases) -> Vec<Warning> {
    let assumed = Altimeter::AssumedBarometric("").kind();
    let first: Vec<&str> = cases
        .cases
        .iter()
        .filter(|case| case.log.altimeter == assumed && case.untraced.is_none())
        .map(|case| case.id.as_str())
        .collect();
    let predicted: Vec<&str> = cases
        .cases
        .iter()
        .filter(|case| case.log.altimeter == assumed && case.untraced.is_some())
        .map(|case| case.id.as_str())
        .collect();
    let covers = |ids: &[&str]| {
        format!(
            "{}: every simulator's error on each, and every mean that includes it (what is said of \
             HPR Sim's heights holds for any simulator's)",
            known_issues::joined(ids)
        )
    };
    let mut warnings = vec![Warning::new(
        known_issues::BASE_UNDER_POWER,
        "HPR Sim's error on every flight, its means, and its lead over any simulator that keeps the \
         whole base (sized above)",
    )];
    if !first.is_empty() {
        warnings.push(Warning::new(
            known_issues::ASSUMED_ALTIMETER,
            covers(&first),
        ));
    }
    warnings.push(Warning::new(
        known_issues::NOT_HELD_OUT,
        "every score: the logged apogees are public",
    ));
    if !predicted.is_empty() {
        warnings.push(Warning::new(
            known_issues::ASSUMED_ALTIMETER_PREDICTED_FIRST,
            covers(&predicted),
        ));
    }
    warnings
}

/// The report's page.
pub(crate) fn page(root: &Path, report: &Report) -> Result<String, String> {
    let cases = benchmark::read_cases(root).map_err(|error| error.to_string())?;
    let mut page = String::new();
    let _ = write!(
        page,
        "# The open benchmark: scores\n\n\
         Written by `cargo xtask benchmark` from the [cases](../benchmark/cases.json) and the \
         [predictions files](../benchmark/predictions/). What the flights are, how to enter a \
         simulator and what a score means: [The open benchmark]\
         (https://hpr.fusionspace.co/benchmark.html).\n\n\
         - **The rule:** {}\n\
         - **The cases:** version {}, {} real flights of {} rockets. Scores on different versions \
         don't compare.\n\
         - **The order:** most flights flown first, then the smallest mean absolute error.\n\n",
        report.rule,
        report.cases_version,
        report.flights,
        rockets(&cases),
    );
    page.push_str(
        "## Scores\n\n\
         | simulator | its drag | flights flown | mean absolute error (%) | mean error (%) | \
         within 5% | mean absolute error, in the day's own air (%) | mean absolute error, every \
         log a true height (%) | both (%) |\n\
         |---|---|---:|---:|---:|---:|---:|---:|---:|\n",
    );
    for score in &report.scores {
        let _ = write!(
            page,
            "| {} {} | {} | {} of {} |",
            score.simulator,
            score.simulator_version,
            score.drag,
            score.flown.as_ref().map_or(0, |all| all.flights),
            report.flights
        );
        let Some(all) = &score.flown else {
            page.push_str(" | | | | | |\n");
            continue;
        };
        // A simulator may fly none of the flights that have their own day's air.
        let day = |value: fn(&Means) -> f64| {
            score.day_air.as_ref().map_or_else(
                || "none flown".to_owned(),
                |day| format!("{:.2} over {}", value(day), day.flights),
            )
        };
        let _ = writeln!(
            page,
            " {:.2} | {} | {} | {} | {:.2} | {} |",
            all.mean_absolute_error_percent,
            signed(all.mean_error_percent, 2),
            all.within_5_percent,
            day(|day| day.mean_absolute_error_percent),
            all.mean_absolute_error_as_heights_percent,
            day(|day| day.mean_absolute_error_as_heights_percent),
        );
    }
    page.push('\n');
    for score in &report.scores {
        let _ = writeln!(
            page,
            "- **{}, as its file says:** {}. Logs its file names as used to set, choose or turn \
             down anything: {}.",
            score.simulator,
            score.how.trim_end_matches('.'),
            match score.logs_used.len() {
                0 => "none".to_owned(),
                used if used == report.flights => format!("all {used}"),
                _ => score.logs_used.join(", "),
            }
        );
    }
    page.push('\n');
    page.push_str("## Two simulators at a time\n\nEach pair on the flights both flew.\n\n");
    for pair in &report.pairs {
        page.push_str(&pair_line(pair));
    }
    page.push_str(&whole_base_section(report)?);
    page.push_str(&flight_table(&cases, report));
    page.push_str(&known_issues::section(&warnings(&cases)));
    let _ = writeln!(page, "## Sources\n\n{ERA5_CREDIT}");
    Ok(page)
}

/// How many rockets the cases are of.
fn rockets(cases: &Cases) -> usize {
    let mut names: Vec<&str> = cases.cases.iter().map(|c| c.rocket.as_str()).collect();
    names.sort_unstable();
    names.dedup();
    names.len()
}

/// A pair in words.
fn pair_line(pair: &Pair) -> String {
    let (first, second) = &pair.simulators;
    let (a, b) = pair.mean_absolute_error_percent;
    let mut line = format!(
        "- **{first} and {second}**, {} of {}: mean absolute error {a:.2}% and {b:.2}%. The \
         first less the second is {} points.",
        counted(pair.flights, "flight"),
        counted(pair.rockets, "rocket"),
        signed(pair.difference, 2)
    );
    match pair.interval {
        Some((low, high)) => {
            let _ = write!(
                line,
                " Its 95% interval, a paired bootstrap that draws whole rockets ({} resamples, \
                 seed {SEED}), runs from {} to {} points, {}",
                thousands(f64::from(RESAMPLES)),
                signed(low, 2),
                signed(high, 2),
                if low > 0.0 || high < 0.0 {
                    "which leaves out zero."
                } else {
                    "which holds zero: these flights don't settle which is closer."
                }
            );
        }
        None => line.push_str(" There are too few rockets for an interval."),
    }
    let _ = writeln!(
        line,
        " {first} was closer on {}, {second} on {}.",
        pair.closer.0, pair.closer.1
    );
    line
}

/// The means of HPR Sim's flights with the whole base under power.
fn whole_base_means(report: &Report) -> Result<&Means, String> {
    let means = report.whole_base.flown.as_ref();
    means.ok_or_else(|| format!("{WHOLE_BASE_FILE} flew no flight"))
}

/// How much of HPR Sim's score rests on its rule for the base under power, on the report's page.
fn whole_base_section(report: &Report) -> Result<String, String> {
    let means = whole_base_means(report)?;
    let pair = &report.whole_base_pair;
    let (hpr, openrocket) = pair.mean_absolute_error_percent;
    Ok(format!(
        "\n## HPR Sim with the whole base under power\n\nWhile a motor burns, HPR Sim takes the \
         motor case's area off its base drag, and OpenRocket 24.12 keeps the whole base. \
         Measurements don't support HPR Sim's rule \
         ([issue #633]({}633)). Flown again with the whole base \
         kept ([the flights](../benchmark/checks/hpr-sim-whole-base.json)), HPR Sim's mean \
         absolute error is {:.2}% and its mean error {}%, on {} flights. Against OpenRocket's \
         {openrocket:.2}% that is a difference of {}, HPR Sim's less OpenRocket's. It is \
         then closer on {} and OpenRocket on {}.\n",
        known_issues::ISSUE_URL,
        hpr,
        signed(means.mean_error_percent, 2),
        means.flights,
        match signed(pair.difference, 2) {
            size if size == "0.00" => "less than 0.01 points".to_owned(),
            size => format!("{size} points"),
        },
        pair.closer.0,
        pair.closer.1,
    ))
}

/// The flights, each with its log and every simulator's reading and error.
fn flight_table(cases: &Cases, report: &Report) -> String {
    let mut table = String::from(
        "\n## Flight by flight\n\nWhat each altimeter logged, and what it would read at each \
         simulator's apogee.\n\n| flight | altimeter | logged apogee (m) |",
    );
    let mut rule = String::from("|---|---|---:|");
    for score in &report.scores {
        let _ = write!(table, " {0} (m) | {0}'s error (%) |", score.simulator);
        rule.push_str("---:|---:|");
    }
    let _ = writeln!(table, "\n{rule}");
    for (index, case) in cases.cases.iter().enumerate() {
        let day = match &case.weather {
            CaseWeather::Table { own_day: true, .. } => "",
            CaseWeather::Table { own_day: false, .. } => " (in another day's air)",
            CaseWeather::StandardAtmosphere { .. } => " (in the standard atmosphere)",
        };
        let _ = write!(
            table,
            "| {}{day} | {} | {:.1} |",
            case.title, case.log.altimeter, case.log.apogee_m
        );
        for score in &report.scores {
            table.push_str(&flight_cells(score.cases.get(index)));
        }
        table.push('\n');
    }
    table.push('\n');
    for score in &report.scores {
        for row in &score.cases {
            if let Some(reason) = &row.not_flown {
                let _ = writeln!(
                    table,
                    "- {} did not fly `{}`: {reason}",
                    score.simulator, row.case
                );
            }
        }
    }
    table
}

/// The docs page with its written parts as the report makes them now.
fn docs_page(root: &Path, report: &Report) -> Result<String, String> {
    let cases = benchmark::read_cases(root).map_err(|error| error.to_string())?;
    let page = fs::read_to_string(root.join(DOCS_PAGE))
        .map_err(|error| format!("reading {DOCS_PAGE}: {error}"))?;
    let scores = format!("{}\n{}", docs_scores(report), docs_whole_base(report)?);
    let page = with_region(&page, "scores", &scores)?;
    with_region(&page, "flights", &docs_flights(&cases, report))
}

/// `page` with its part `name` replaced by `text`. The part stands between two comments, each once
/// on the page and on a line of its own.
fn with_region(page: &str, name: &str, text: &str) -> Result<String, String> {
    let start = format!(
        "<!-- benchmark: {name}; written by `cargo xtask benchmark` from {REPORT_JSON}; do not \
         edit -->\n"
    );
    let end = format!("<!-- benchmark: {name} end -->\n");
    match (
        page.split(&start).collect::<Vec<_>>().as_slice(),
        page.split(&end).collect::<Vec<_>>().as_slice(),
    ) {
        ([before, _], [_, after]) if before.len() + after.len() < page.len() => {
            Ok(format!("{before}{start}\n{text}\n{end}{after}"))
        }
        _ => Err(format!(
            "{DOCS_PAGE} must hold its `{name}` part once, between `{}` and `{}`",
            start.trim_end(),
            end.trim_end()
        )),
    }
}

/// The docs page's scores: a row a simulator, then each pair in words. A mean error is known to
/// about 2 points and is written to a tenth of one (docs/writing.md, *Digits*).
fn docs_scores(report: &Report) -> String {
    let mut text = String::from(
        "| Simulator | Flights flown | Mean absolute apogee error, % | Mean apogee error, % | \
         Flights within 5% |\n|---|---:|---:|---:|---:|\n",
    );
    for score in &report.scores {
        let _ = match &score.flown {
            Some(means) => writeln!(
                text,
                "| {} {} | {} | {:.1} | {} | {} |",
                score.simulator,
                score.simulator_version,
                means.flights,
                means.mean_absolute_error_percent,
                signed(means.mean_error_percent, 1),
                means.within_5_percent
            ),
            None => writeln!(
                text,
                "| {} {} | 0 | | | |",
                score.simulator, score.simulator_version
            ),
        };
    }
    for pair in &report.pairs {
        text.push('\n');
        text.push_str(&docs_pair(pair));
    }
    text
}

/// The docs page's word on HPR Sim's rule for the base under power.
fn docs_whole_base(report: &Report) -> Result<String, String> {
    let means = whole_base_means(report)?;
    let pair = &report.whole_base_pair;
    let openrocket = report
        .scores
        .iter()
        .find(|score| score.simulator == "OpenRocket")
        .and_then(|score| score.flown.as_ref())
        .ok_or("OpenRocket flew no flight")?;
    let row = |name: &str, means: &Means, closer: usize| {
        format!(
            "| {name} | {:.1} | {} | {closer} |\n",
            means.mean_absolute_error_percent,
            signed(means.mean_error_percent, 1),
        )
    };
    let left = match format!("{:.1}", pair.difference.abs()) {
        size if size == "0.0" => {
            "The two are then level, so that rule is all of HPR Sim's lead".to_owned()
        }
        size if pair.difference > 0.0 => {
            format!(
                "OpenRocket is then ahead by {size} points, so that rule is all of HPR Sim's lead"
            )
        }
        size => format!("HPR Sim is then ahead by {size} points"),
    };
    Ok(format!(
        "**One rule in HPR Sim's drag favors it here.** While a motor burns, HPR Sim takes the motor \
         case's area off the drag of the rocket's base. OpenRocket keeps the whole base, and wind-tunnel \
         tests don't support HPR Sim's rule. It makes HPR Sim's apogees higher, and most of them here \
         are too low. Changing the rule is [open work]({}633). With the whole base kept, HPR Sim \
         would have scored:\n\n\
         | With the whole base kept | Mean absolute apogee error, % | Mean apogee error, % | \
         Flights it came closer on |\n|---|---:|---:|---:|\n{}{}\n{left}.\n",
        known_issues::ISSUE_URL,
        row("HPR Sim", means, pair.closer.0),
        row("OpenRocket, as above", openrocket, pair.closer.1),
    ))
}

/// `count` of `what`, in the plural but for one.
fn counted(count: usize, what: &str) -> String {
    format!("{count} {what}{}", if count == 1 { "" } else { "s" })
}

/// A pair on the docs page.
fn docs_pair(pair: &Pair) -> String {
    let (first, second) = &pair.simulators;
    let mut text = format!(
        "On the {} flown by both, of {}, {first}'s mean absolute error is {} {second}'s. {first} \
         came closer on {} and {second} on {}.",
        counted(pair.flights, "flight"),
        counted(pair.rockets, "rocket"),
        match format!("{:.1}", pair.difference.abs()) {
            size if size == "0.0" => "within 0.1 points of".to_owned(),
            size if pair.difference > 0.0 => format!("{size} points larger than"),
            size => format!("{size} points smaller than"),
        },
        pair.closer.0,
        pair.closer.1
    );
    // A difference in words: below zero, the first's error is the smaller.
    let lead = |difference: f64| match format!("{:.1}", difference.abs()) {
        size if size == "0.0" => "level".to_owned(),
        size if difference < 0.0 => format!("{size} points in {first}'s favor"),
        size => format!("{size} points in {second}'s"),
    };
    if let Some((low, high)) = pair.interval {
        let _ = write!(
            text,
            " The 95% interval on that difference runs from {} to {}. {}",
            lead(low),
            lead(high),
            if low > 0.0 || high < 0.0 {
                "It leaves out zero."
            } else {
                "It holds zero, so these flights don't settle which one is closer."
            }
        );
    }
    text + "\n"
}

/// The docs page's flights: each log's apogee and every simulator's error on it.
fn docs_flights(cases: &Cases, report: &Report) -> String {
    let mut text = String::from("| Flight | Logged apogee, m (ft) |");
    let mut rule = String::from("|---|---:|");
    for score in &report.scores {
        let _ = write!(text, " {}'s apogee error, % |", score.simulator);
        rule.push_str("---:|");
    }
    let _ = writeln!(text, "\n{rule}");
    for (index, case) in cases.cases.iter().enumerate() {
        let _ = write!(
            text,
            "| {} | {} ({}) |",
            // The title less its motor, which the cases and the report give.
            case.title.split(" (").next().unwrap_or(&case.title),
            thousands(case.log.apogee_m),
            thousands(case.log.apogee_m.round() / 0.3048)
        );
        for score in &report.scores {
            match score.cases.get(index).and_then(|row| row.error_percent) {
                Some(error) => {
                    let _ = write!(text, " {} |", signed(error, 1));
                }
                None => text.push_str(" not flown |"),
            }
        }
        text.push('\n');
    }
    text
}

/// `value` to the nearest whole number, its digits in groups of three.
fn thousands(value: f64) -> String {
    let digits = format!("{value:.0}");
    let mut text = String::new();
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            text.push(',');
        }
        text.push(digit);
    }
    text
}

/// One simulator's two cells for one flight.
fn flight_cells(row: Option<&CaseScore>) -> String {
    match row.and_then(|row| Some((row.reading_m?, row.error_percent?))) {
        Some((reading, error)) => format!(" {reading:.1} | {} |", signed(error, 2)),
        None => " not flown | |".to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn root() -> std::path::PathBuf {
        crate::designs::root().expect("the repository root")
    }

    fn cases() -> Cases {
        benchmark::read_cases(&root()).expect("the committed cases")
    }

    /// A simulator's score with these errors, one a case, `None` for one not flown.
    fn score(name: &str, errors: &[Option<f64>]) -> Score {
        let rows: Vec<CaseScore> = errors
            .iter()
            .zip(cases().cases)
            .map(|(&error, case)| CaseScore {
                case: case.id,
                apogee_m: error.map(|_| 1000.0),
                reading_m: error.map(|_| 1000.0),
                error_percent: error,
                error_as_height_percent: error,
                not_flown: error.is_none().then(|| "no".to_owned()),
            })
            .collect();
        Score {
            simulator: name.to_owned(),
            simulator_version: "1".to_owned(),
            drag: "its own".to_owned(),
            how: "by hand.".to_owned(),
            logs_used: Vec::new(),
            flown: benchmark::means(&rows),
            day_air: benchmark::means(&rows),
            cases: rows,
        }
    }

    /// The live check: HPR Sim's file, the report, its page and the docs page's tables are what
    /// the committed cases and predictions give.
    #[test]
    fn the_committed_benchmark_is_current() {
        let report = check(&root()).expect("current");
        let names: Vec<&str> = report.scores.iter().map(|s| s.simulator.as_str()).collect();
        for name in ["HPR Sim", "OpenRocket"] {
            assert!(names.contains(&name), "{names:?}");
        }
        // HPR Sim turned a correction down on these logs (ADR-348), so its file names them all.
        let of = |name: &str| report.scores.iter().find(|s| s.simulator == name);
        assert_eq!(of("HPR Sim").map(|s| s.logs_used.len()), Some(12));
        // The pages say these two flew the same 12 flights. Another simulator may fly fewer.
        for name in ["HPR Sim", "OpenRocket"] {
            let flown = of(name).and_then(|score| score.flown.as_ref());
            assert_eq!(flown.map(|means| means.flights), Some(12), "{name}");
        }
        // Which way each way of counting falls, as the docs page's *Scores* says it.
        let [hpr, openrocket] = ["HPR Sim", "OpenRocket"].map(|name| {
            let of = |score: &&Score| score.simulator == name;
            let score = report.scores.iter().find(of).expect("scored");
            let all = score.flown.as_ref().expect("it flew");
            let day = score.day_air.as_ref().expect("it flew in the day's air");
            assert_eq!(day.flights, 9, "{name}");
            [
                all.mean_absolute_error_percent,
                day.mean_absolute_error_percent,
                all.mean_absolute_error_as_heights_percent,
                day.mean_absolute_error_as_heights_percent,
            ]
        });
        let closer = [0, 1, 2, 3].map(|way| hpr[way] < openrocket[way]);
        assert_eq!(closer, [true, true, true, false], "{hpr:?} {openrocket:?}");
        // And by how much, in points of a per cent, to the decimal the pages give a mean error in.
        let [_, day, heights, both] = [0, 1, 2, 3].map(|way| (hpr[way] - openrocket[way]).abs());
        let ways = format!(
            "HPR Sim's average miss is the smaller on each of those, by no more than {:.1} points. \
             With both changes at once, OpenRocket's is, by {both:.1} points",
            day.max(heights)
        );
        // The pages call the gap too small for 12 flights to settle: its interval holds zero.
        let two = |pair: &&Pair| pair.simulators == ("HPR Sim".to_owned(), "OpenRocket".to_owned());
        let pair = report.pairs.iter().find(two).expect("compared");
        let (low, high) = pair.interval.expect("11 rockets give one");
        assert!(low < 0.0 && high > 0.0, "{low} to {high}");
        // The rule that favors HPR Sim: it lifts every one of its apogees, seven of which read low,
        // and without it the lead is gone. The page and the decision record say each.
        let whole = report.whole_base.flown.as_ref().expect("it flew");
        let rows = &report.scores.iter().find(|s| s.simulator == "HPR Sim");
        let rows = &rows.expect("scored").cases;
        assert_eq!(
            rows.iter().filter(|r| r.error_percent < Some(0.0)).count(),
            7
        );
        for (with, without) in rows.iter().zip(&report.whole_base.cases) {
            assert!(with.apogee_m > without.apogee_m, "{}", with.case);
        }
        let left = report.whole_base_pair.difference.abs();
        assert!(left < 0.01, "{left}");
        let lead = format!(
            "With the whole base kept, its mean absolute error is {:.2}% and its mean error {}%. The \
             gap to OpenRocket's falls from {:.2} points to less than 0.01. HPR Sim is then closer on \
             {} flights and OpenRocket on {}.",
            whole.mean_absolute_error_percent,
            signed(whole.mean_error_percent, 2),
            pair.difference.abs(),
            report.whole_base_pair.closer.0,
            report.whole_base_pair.closer.1,
        );
        // The other pages that say OpenRocket's miss or who is ahead.
        let miss = format!(
            "OpenRocket's apogees miss the same 12 flights by {:.1}% on average.** That's too close \
             to HPR Sim's for 12 flights to say which is better",
            openrocket[0]
        );
        for (page, said) in [
            (DOCS_PAGE, ways.as_str()),
            (
                "docs/decisions/0471-the-open-benchmark-one-number-a-flight-one-rule.md",
                lead.as_str(),
            ),
            ("docs/start-here.md", miss.as_str()),
            (
                "docs/simulator-compared.md",
                "HPR Sim came out closer on average, but the flights are too few to settle it",
            ),
        ] {
            let text = fs::read_to_string(root().join(page)).expect("the page");
            let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
            assert!(text.contains(said), "{page} doesn't say: {said}");
        }
    }

    /// What the correction these logs turned down would have done to them is the fit page's.
    #[test]
    fn the_dropped_corrections_error_is_the_fit_pages() {
        let text = |path: &str| {
            let page = fs::read_to_string(root().join(path)).expect("the page");
            page.split_whitespace().collect::<Vec<_>>().join(" ")
        };
        let fit = text("docs/physics/flight-fit.md");
        let moved = fit
            .split_once("On the 12 public flights it takes the mean absolute error ")
            .and_then(|(_, rest)| rest.split_once(','))
            .expect("the fit page gives it")
            .0;
        assert!(
            moved.starts_with("from ") && moved.contains("% to "),
            "{moved}"
        );
        let page = text(DOCS_PAGE);
        assert!(
            page.contains(&format!("average miss here {moved}, behind OpenRocket's")),
            "{moved}"
        );
        let with_it = moved.rsplit_once(" to ").expect("a second number").1;
        let with_it: f64 = with_it.trim_end_matches('%').parse().expect("a number");
        let report = check(&root()).expect("current");
        let openrocket = report.scores.iter().find(|s| s.simulator == "OpenRocket");
        let openrocket = openrocket.and_then(|s| s.flown.as_ref()).expect("it flew");
        assert!(
            with_it > openrocket.mean_absolute_error_percent,
            "{with_it}"
        );
    }

    /// The docs page's fastest flight and its Mach number are the real-flights report's.
    #[test]
    fn the_fastest_flight_is_the_one_the_page_names() {
        let root = root();
        let text = fs::read_to_string(root.join("validation/reports/real-flights.json"));
        let flights: Value = serde_json::from_str(&text.expect("the report")).expect("JSON");
        let (mach, id) = ["flights", "predicted_first"]
            .iter()
            .flat_map(|part| flights[part].as_array().expect("flights"))
            .map(|flight| {
                let mach = flight["hpr_max_mach"].as_f64().expect("a Mach number");
                (mach, flight["id"].as_str().expect("an id"))
            })
            .max_by(|a, b| a.0.total_cmp(&b.0))
            .expect("12 flights");
        assert_eq!(id, "andromeda");
        let page = fs::read_to_string(root.join(DOCS_PAGE)).expect("the page");
        let page = page.split_whitespace().collect::<Vec<_>>().join(" ");
        let says = format!("The fastest in HPR Sim, Andromeda, reaches Mach {mach:.2} ");
        assert!(page.contains(&says), "{says}");
    }

    /// A simulator that skips a flight is listed after one that flew them all, however small its
    /// error; among equals the smaller error leads.
    #[test]
    fn a_skipped_flight_costs_the_lead() {
        let mut skipped = [Some(0.1); 12];
        skipped[0] = None;
        let mut scores = [
            score("Skips one", &skipped),
            score("Worse", &[Some(-9.0); 12]),
            score("Better", &[Some(8.0); 12]),
            score("Flies none", &[None; 12]),
        ];
        order(&mut scores);
        let names: Vec<&str> = scores.iter().map(|s| s.simulator.as_str()).collect();
        assert_eq!(names, ["Better", "Worse", "Skips one", "Flies none"]);
    }

    /// A pair by hand: the first misses by 6 on every flight, the second by 4 on ten and 10 on two,
    /// so 5 on average; a flight one of them skipped is left out for both.
    #[test]
    fn a_pair_compares_the_flights_both_flew() {
        let cases = cases();
        let mut second = [Some(-4.0); 12];
        second[0] = Some(10.0);
        second[1] = Some(10.0);
        let (a, b) = (score("A", &[Some(6.0); 12]), score("B", &second));
        let both = pair(&cases, &a, &b).expect("a pair");
        assert_eq!((both.flights, both.rockets), (12, 11));
        assert!((both.mean_absolute_error_percent.0 - 6.0).abs() < 1e-12);
        assert!((both.mean_absolute_error_percent.1 - 5.0).abs() < 1e-12);
        assert!((both.difference - 1.0).abs() < 1e-12);
        assert_eq!(both.closer, (2, 10));
        let (low, high) = both.interval.expect("11 rockets give one");
        assert!((-4.0..1.0).contains(&low) && high > 1.0 && high <= 2.0);
        second[0] = None;
        let fewer = pair(&cases, &a, &score("B", &second)).expect("a pair");
        assert_eq!(fewer.flights, 11);
        assert!((fewer.mean_absolute_error_percent.1 - 50.0 / 11.0).abs() < 1e-12);
        assert_eq!(pair(&cases, &a, &score("C", &[None; 12])), None);
    }

    /// A simulator that flies only the three flights without their own day's air has its flights
    /// and its error on the report and the page, as any other does.
    #[test]
    fn a_simulator_without_a_flight_in_its_days_air_is_scored() {
        let (root, cases) = (root(), cases());
        let mut report = report(&root).expect("the report");
        let text = fs::read_to_string(root.join(HPR_FILE)).expect("the file");
        let mut file = benchmark::read_predictions(HPR_FILE, &text, &cases).expect("it reads");
        for (answer, case) in file.predictions.iter_mut().zip(&cases.cases) {
            assert_eq!(answer.case, case.id);
            if matches!(case.weather, CaseWeather::Table { own_day: true, .. }) {
                answer.apogee_m = None;
                answer.not_flown = Some("it takes no table of air".to_owned());
            }
        }
        file.logs_used.truncate(2);
        let few = benchmark::score(&root, &cases, &file).expect("it scores");
        assert_eq!(few.day_air, None);
        let error = few.flown.as_ref().expect("3 flown");
        let error = error.mean_absolute_error_percent;
        report.scores = vec![few];
        report.pairs.clear();
        let page = page(&root, &report).expect("the page");
        assert!(
            page.contains(&format!("| 3 of 12 | {error:.2} |")),
            "{page}"
        );
        assert!(page.contains("none flown"), "{page}");
        assert!(
            page.contains("turn down anything: bella-lui, ndrt-2020."),
            "{page}"
        );
        assert!(page.contains("named as used. Logs its file"), "{page}");
        assert!(docs_scores(&report).contains(&format!("| 3 | {error:.1} |")));
    }

    /// Two simulators level to a tenth of a point have no leader, and one flight is one flight.
    #[test]
    fn a_level_pair_names_no_leader() {
        let cases = cases();
        let mut errors = [None; 12];
        errors[0] = Some(6.0);
        let a = score("A", &errors);
        errors[0] = Some(6.04);
        let one = pair(&cases, &a, &score("B", &errors)).expect("a pair");
        let words = docs_pair(&one);
        let level = "On the 1 flight flown by both, of 1 rocket, A's mean absolute error is \
                     within 0.1 points of B's.";
        assert!(words.starts_with(level), "{words}");
        assert!(pair_line(&one).contains("1 flight of 1 rocket:"));
        errors[0] = Some(7.0);
        let apart = pair(&cases, &a, &score("B", &errors)).expect("a pair");
        assert!(docs_pair(&apart).contains("is 1.0 points smaller than B's"));
        // The interval says who is closer at each end, whichever way it leans.
        let mut spread = apart;
        spread.interval = Some((-1.56, 0.6));
        let ends = "runs from 1.6 points in A's favor to 0.6 points in B's. It holds zero";
        assert!(docs_pair(&spread).contains(ends), "{}", docs_pair(&spread));
        spread.interval = Some((-1.5, -0.02));
        let ends = "runs from 1.5 points in A's favor to level. It leaves out zero.";
        assert!(docs_pair(&spread).contains(ends), "{}", docs_pair(&spread));
    }

    /// A name is one file's: no other file can take HPR Sim's or OpenRocket's, or one already
    /// scored, by its capitals, spaces or punctuation.
    #[test]
    fn a_name_is_one_files() {
        assert_eq!(own_name(HPR_FILE, "HPR Sim", &[]), Ok(()));
        assert_eq!(
            own_name(OPENROCKET_FILE, "OpenRocket", &["HPR Sim"]),
            Ok(())
        );
        let other = "validation/benchmark/predictions/other.json";
        assert_eq!(
            own_name(other, "RocketPy", &["HPR Sim", "OpenRocket"]),
            Ok(())
        );
        for (file, name) in [
            (other, "HPR Sim"),
            (other, "hpr-sim"),
            (other, "Open Rocket"),
            (OPENROCKET_FILE, "OpenRocket 2"),
            (HPR_FILE, "HPR sim"),
        ] {
            let error = own_name(file, name, &[]).expect_err("refused");
            assert!(error.contains("name and no other's"), "{error}");
        }
        for name in ["RocketPy", "Rocket-Py", "ROCKETPY"] {
            let error = own_name(other, name, &["RocketPy"]).expect_err("refused");
            assert!(
                error.contains("two predictions files are RocketPy's"),
                "{error}"
            );
        }
    }

    /// OpenRocket's file is known as its own however its path is written.
    #[test]
    fn openrockets_file_is_known_by_any_path() {
        let root = root();
        let long = format!("{}/validation/../{OPENROCKET_FILE}", root.display());
        assert_eq!(named(&root, &long), OPENROCKET_FILE);
        let hpr = root.join(HPR_FILE).display().to_string();
        assert_eq!(named(&root, &hpr), hpr);
        assert_eq!(named(&root, "no-such-file.json"), "no-such-file.json");
    }

    /// The whole-base flights are refused once HPR Sim's own have moved from under them.
    #[test]
    fn the_whole_base_flights_go_stale_with_hpr_sims() {
        let (root, cases) = (root(), cases());
        let text = fs::read_to_string(root.join(WHOLE_BASE_FILE)).expect("its file");
        assert!(whole_base_of(&root, &cases, &text).is_ok());
        let mut file: Predictions = serde_json::from_str(&text).expect("it reads");
        let beside = file
            .record
            .as_mut()
            .and_then(|r| r.pointer_mut("/beside_apogees_m/astra"));
        *beside.expect("recorded") = json!(1.0);
        let text = pretty(&file).expect("it writes");
        let error = whole_base_of(&root, &cases, &text).expect_err("refused");
        assert!(error.contains("other flights of HPR Sim's"), "{error}");
    }

    /// The bootstrap draws whole rockets. With one flight each, n rockets of values 0 and 1 in
    /// equal parts have a mean whose standard error is 0.5/√n, so 95% lies within 1.96 of those
    /// of 0.5. Two flights that always agree carry no more than one: doubling every rocket's
    /// flights leaves the interval as it was, where drawing flights would shrink it by √2.
    #[test]
    fn the_interval_draws_whole_rockets() {
        let half: Vec<Vec<f64>> = (0..100).map(|k| vec![f64::from(k % 2)]).collect();
        let (low, high) = rocket_interval(&half).expect("100 rockets");
        assert!((low - (0.5 - 1.96 * 0.05)).abs() < 0.011, "{low}");
        assert!((high - (0.5 + 1.96 * 0.05)).abs() < 0.011, "{high}");
        let doubled: Vec<Vec<f64>> = half
            .iter()
            .map(|f| [f.clone(), f.clone()].concat())
            .collect();
        assert_eq!(rocket_interval(&doubled), Some((low, high)));
        // All alike, there is no spread; too few, there is no interval.
        assert_eq!(rocket_interval(&vec![vec![2.0]; 8]), Some((2.0, 2.0)));
        assert_eq!(rocket_interval(&vec![vec![2.0]; 3]), None);
    }

    /// OpenRocket's file is refused when its rocket isn't the case's, or its script has changed.
    #[test]
    fn openrockets_run_is_held_to_its_rockets_and_its_scripts() {
        let (root, cases) = (root(), cases());
        let text = fs::read_to_string(root.join(OPENROCKET_FILE)).expect("its file");
        let file = benchmark::read_predictions(OPENROCKET_FILE, &text, &cases).expect("it reads");
        openrocket_run_holds(&root, &cases, &file).expect("the committed run holds");
        let spoiled = |pointer: &str, value: Value| {
            let mut file = file.clone();
            *file
                .record
                .as_mut()
                .and_then(|record| record.pointer_mut(pointer))
                .expect("the record has it") = value;
            openrocket_run_holds(&root, &cases, &file).expect_err("refused")
        };
        let flown = file.predictions.iter().find(|p| p.apogee_m.is_some());
        let id = &flown.expect("it flew one").case;
        let mass = cases.cases.iter().find(|c| &c.id == id).expect("a case");
        let heavier = mass.mass.liftoff_kg * 1.0011;
        let error = spoiled(&format!("/weighed/{id}/liftoff_kg"), json!(heavier));
        assert!(error.contains("liftoff_kg"), "{error}");
        let aft = mass.mass.burnout_cg_aft_m + 0.0021;
        let error = spoiled(&format!("/weighed/{id}/burnout_cg_aft_m"), json!(aft));
        assert!(error.contains("burnout_cg_aft_m"), "{error}");
        let error = spoiled(&format!("/weighed/{id}"), json!({}));
        assert!(error.contains("has no liftoff_kg"), "{error}");
        let script = "/scripts_sha256/validation~1oracles~1openrocket~1benchmark.py";
        assert!(spoiled(script, json!("0")).contains("changed since"));
        assert!(spoiled("/scripts_sha256", json!({})).contains("names no script"));
        // An input changed since it flew: a longer rail.
        let mut changed = cases.clone();
        changed.cases[0].launch.rail_length_m += 0.1;
        let error = openrocket_run_holds(&root, &changed, &file).expect_err("refused");
        assert!(
            error.contains("before its design, motor, launch or air changed"),
            "{error}"
        );
        // Its log is no part of what it flew.
        let mut relogged = cases.clone();
        relogged.cases[0].log.apogee_m += 1.0;
        openrocket_run_holds(&root, &relogged, &file).expect("the log changes nothing flown");
    }

    /// A written part goes between its two comments, and a page without both is refused.
    #[test]
    fn a_docs_part_is_replaced_whole() {
        let start = format!(
            "<!-- benchmark: scores; written by `cargo xtask benchmark` from {REPORT_JSON}; do not \
             edit -->\n"
        );
        let end = "<!-- benchmark: scores end -->\n";
        let page = format!("before\n{start}old\n{end}after\n");
        let new = with_region(&page, "scores", "new\n").expect("replaced");
        assert_eq!(new, format!("before\n{start}\nnew\n\n{end}after\n"));
        assert_eq!(with_region(&new, "scores", "new\n").as_ref(), Ok(&new));
        assert!(with_region("before\n", "scores", "new\n").is_err());
        assert!(with_region(&format!("{end}{start}"), "scores", "new\n").is_err());
        assert!(with_region(&format!("{page}{page}"), "scores", "new\n").is_err());
    }

    /// The docs page's example is a predictions file but for the cases it leaves out, and the
    /// counts in its words are the cases'.
    #[test]
    fn the_docs_pages_example_and_counts_are_the_cases() {
        let (root, cases) = (root(), cases());
        let page = fs::read_to_string(root.join(DOCS_PAGE)).expect("the page");
        let example = page
            .split_once("```json\n")
            .and_then(|(_, rest)| rest.split_once("```"))
            .expect("the example")
            .0;
        let mut file: Predictions = serde_json::from_str(example).expect("it reads");
        let answered: Vec<String> = file.predictions.iter().map(|p| p.case.clone()).collect();
        for case in &cases.cases {
            if !answered.contains(&case.id) {
                file.predictions.push(benchmark::Prediction {
                    case: case.id.clone(),
                    apogee_m: Some(1000.0),
                    not_flown: None,
                });
            }
        }
        let text = pretty(&file).expect("it writes");
        benchmark::read_predictions("the example", &text, &cases).expect("it answers the cases");
        let assumed = Altimeter::AssumedBarometric("").kind();
        let assumed = cases
            .cases
            .iter()
            .filter(|c| c.log.altimeter == assumed)
            .count();
        assert_eq!((cases.cases.len(), rockets(&cases), assumed), (12, 11, 7));
        let made = cases
            .cases
            .iter()
            .filter(|c| c.design.json.is_some())
            .count();
        assert_eq!(made, 10);
        for words in [
            "on 12 public real flights",
            "Seven of the 12 altimeters are assumed to be barometric",
            "None of the 12 is",
            "Ten are university rockets",
            "The ten made here",
            &format!("version, {} today", cases.version),
            &format!("{} times", thousands(f64::from(RESAMPLES))),
        ] {
            let page = page.split_whitespace().collect::<Vec<_>>().join(" ");
            let page = page.replace(" > ", " ");
            assert!(page.contains(words), "{DOCS_PAGE} doesn't say \"{words}\"");
        }
    }

    #[test]
    fn figures_are_written_as_the_pages_write_them() {
        assert_eq!(signed(-4.61, 1), "−4.6");
        assert_eq!(signed(0.04, 1), "0.0");
        assert_eq!(signed(-0.04, 1), "0.0");
        assert_eq!(signed(3.96, 1), "+4.0");
        assert_eq!(thousands(999.4), "999");
        assert_eq!(thousands(999.6), "1,000");
        assert_eq!(thousands(12_345_678.0), "12,345,678");
    }
}
