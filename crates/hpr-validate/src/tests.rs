//! Tests of the harness itself: the Loft lessons it exists to prevent, and the committed cases.

use std::path::{Path, PathBuf};

use crate::case::{Case, CaseLock, Metric, Tolerance, cases_dir, committed_cases};
use crate::metrics::{Reference, ReferenceValue};
use crate::report::{Comparison, Report, Verdict};
use crate::run::{Flown, Settled, ValidateError, peak_between, run_case, run_lock, settle};

/// The repository root, from this crate's manifest.
pub(crate) fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("the crate is two directories below the workspace root")
        .to_path_buf()
}

/// The committed lock.
fn lock() -> CaseLock {
    let text = std::fs::read_to_string(cases_dir(&root()).join("lock.toml"))
        .expect("the case lock is committed");
    toml::from_str(&text).expect("the case lock parses")
}

/// Every committed case, in lock order.
pub(crate) fn cases() -> Vec<Case> {
    lock()
        .cases
        .iter()
        .map(|id| {
            let path = cases_dir(&root()).join(format!("{id}.toml"));
            let text = std::fs::read_to_string(&path)
                .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
            toml::from_str(&text).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
        })
        .collect()
}

/// A directory that removes itself, so a failing assertion cannot leave one behind.
pub(crate) struct Scratch(PathBuf);

impl Scratch {
    /// A fresh directory. Tests run in parallel and the clock may tick coarsely, so a counter
    /// keeps two made in the same instant apart.
    fn new() -> Self {
        static MADE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let path = std::env::temp_dir().join(format!(
            "hpr-validate-{}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |since| since.as_nanos()),
            MADE.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&path).expect("a temporary directory");
        Self(path)
    }

    /// Its path.
    pub(crate) fn path(&self) -> &Path {
        &self.0
    }

    /// Writes `text` to `relative`, creating what it needs.
    pub(crate) fn write(&self, relative: &str, text: &str) {
        let path = self.0.join(relative);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).expect("a temporary directory");
        }
        std::fs::write(&path, text).expect("writing a temporary file");
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).ok();
    }
}

/// A root holding one case, its design and its reference, so a test can change one of the three
/// and run the harness for real.
///
/// `edit` sees the reference document before it is written.
pub(crate) fn scratch_case(case_id: &str, edit: impl FnOnce(&mut serde_json::Value)) -> Scratch {
    let scratch = Scratch::new();
    let case = cases()
        .into_iter()
        .find(|case| case.id == case_id)
        .expect("a committed case");
    let source = root().join(&case.reference);
    let mut document: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(&source).expect("the reference is committed"),
    )
    .expect("the reference is JSON");
    edit(&mut document);
    scratch.write(
        &case.reference.display().to_string(),
        &serde_json::to_string_pretty(&document).expect("the reference serializes"),
    );
    let design_path = format!("validation/designs/{}.json", case.flight.design());
    scratch.write(
        &design_path,
        &std::fs::read_to_string(root().join(&design_path)).expect("the design is committed"),
    );
    scratch.write(
        &format!("validation/cases/{case_id}.toml"),
        &std::fs::read_to_string(cases_dir(&root()).join(format!("{case_id}.toml")))
            .expect("the case is committed"),
    );
    scratch.write(
        "validation/cases/lock.toml",
        &toml::to_string(&CaseLock {
            cases: vec![case_id.to_owned()],
            slow: Vec::new(),
        })
        .expect("the lock serializes"),
    );
    // Every run scores the flutter speed too, from these two files (M2.11).
    for file in [crate::flutter::ONSETS, crate::flutter::CALCULATORS] {
        scratch.write(
            file,
            &std::fs::read_to_string(root().join(file)).expect("the measured fins are committed"),
        );
    }
    scratch
}

#[test]
fn every_census_metric_has_a_per_case_tolerance() {
    // Loft lesson L79. Loft gated 2 of its 12 metrics, so a +204% deployment velocity passed as
    // "ungated". Here every metric a case reports is either held to a tolerance that bounds
    // something or declared, in writing, not to be scored.
    for case in cases() {
        assert!(
            !case.metrics.is_empty(),
            "case {} gates nothing at all",
            case.id
        );
        for (metric, gate) in &case.metrics {
            gate.check(&case.id, metric).expect("a committed case");
            if gate.reason().is_some() {
                continue;
            }
            let tolerance = gate.tolerance();
            assert!(tolerance.is_set());
            for bound in [tolerance.relative, tolerance.absolute]
                .into_iter()
                .flatten()
            {
                assert!(
                    bound.is_finite() && bound > 0.0,
                    "case {}: {metric}'s {bound} bounds nothing",
                    case.id
                );
            }
            if let Some(relative) = tolerance.relative {
                assert!(
                    relative > 0.0 && relative <= 0.05,
                    "case {}: {metric}'s {relative} is not a gate a milestone would accept",
                    case.id
                );
            }
        }
    }
    // A tolerance that bounds nothing accepts nothing, so it fails rather than passing quietly,
    // and neither an infinite nor a negative bound counts as one.
    for unset in [
        Tolerance::default(),
        Tolerance::relative(f64::INFINITY),
        Tolerance::relative(-1.0),
        Tolerance {
            relative: None,
            absolute: Some(f64::INFINITY),
        },
    ] {
        assert!(!unset.is_set(), "{unset:?}");
        assert!(!unset.accepts(1.0, 1.0), "{unset:?}");
        assert!(!unset.accepts(1e9, 1.0), "{unset:?}");
    }
    assert_eq!(Tolerance::default().describe(), "none");
    // And the harness refuses such a case before it flies anything.
    let mut case = cases().swap_remove(0);
    case.metrics
        .insert("descent_time_s".to_owned(), Metric::default());
    let error = run_case(&root(), &case).expect_err("an unbounded tolerance");
    assert!(
        matches!(&error, ValidateError::Case(message) if message.contains("bounds nothing")),
        "{error}"
    );
    // A metric cannot be both gated and excused: that is an argument waiting to be had in a diff.
    let mut case = cases().swap_remove(0);
    case.metrics.insert(
        "descent_time_s".to_owned(),
        Metric {
            relative: Some(0.03),
            absolute: None,
            not_scored: Some("because I say so".to_owned()),
        },
    );
    let error = run_case(&root(), &case).expect_err("gated and excused at once");
    assert!(
        matches!(&error, ValidateError::Case(message) if message.contains("one or the other")),
        "{error}"
    );
}

#[test]
fn no_committed_gate_is_looser_than_the_milestone_says() {
    // The floor an absolute bound provides is the quiet way to widen a gate: a meter of slack on a
    // meter of drift reads as "3% or 1.0" in the report and passes anything. Every scored
    // comparison's effective gate has to be within the 3% the milestone claims.
    // Predicted mode's targets too (ADR-023): a target widened past 3% would turn misses into
    // "within target" with nothing failing.
    let report = run_lock(&root(), false).expect("the committed cases run");
    // The time-series RMS has 0 for its reference, so its 3% is of the scale of its trace, the
    // same case's reference apogee or max speed (M2.1d1), as its case file argues.
    let reference_of = |case: &str, metric: &str| {
        report
            .comparisons
            .iter()
            .find(|c| c.case == case && c.metric == metric)
            .map(|c| c.reference)
            .expect("every whole flight reports its apogee and max speed")
    };
    let bounded = report
        .comparisons
        .iter()
        .filter(|c| c.scored() || c.targeted_row());
    // M2.1d2's calm-air cases add 42 point metrics and 6 RMS rows (Calisto's acceleration time is
    // not scored); M2.1d3 scores six drifts that were not (ADR-026): Calisto's two in wind,
    // Valetudo's and NDRT 2020's landing drift, and Juno III's two in calm air. M1.8a flies
    // Prometheus 2022 on the declared drag: 12 point metrics and 2 RMS rows (its drifts and its
    // main opening are not scored). M1.8b1 flies it on its own drag: 15 point targets and 2 RMS.
    // M1.14e scores Prometheus 2022's two drifts and NDRT 2020's at apogee, now within the 3%
    // (ADR-026's rule).
    assert_eq!(
        bounded.clone().count(),
        94 + 10 + 75 + 10 + 42 + 6 + 6 + 14 + 17 + 3
    );
    for comparison in bounded {
        let allowed = comparison.tolerance.allowed(comparison.reference);
        let scale = match comparison.metric.as_str() {
            "series_height_rms_m" => reference_of(&comparison.case, "apogee_agl_m"),
            "series_speed_rms_m_s" => reference_of(&comparison.case, "max_speed_m_s"),
            _ => comparison.reference,
        };
        let claimed = 0.03 * scale.abs();
        assert!(
            allowed <= claimed * (1.0 + 1e-12),
            "{}'s {} may move by {allowed} where the milestone allows {claimed}",
            comparison.case,
            comparison.metric
        );
    }
}

#[test]
fn same_drag_speeds_and_cause_free_apogees_hold_adr_289s_bounds() {
    // ADR-289 holds the burnout and largest speeds of the same-drag flights to 0.2%, and held the
    // apogee of the six flights with no written model difference to 0.5%: the largest differences
    // measured were 0.056% and 0.112%, and RocketPy's own solver moves them by at most 0.0032% and
    // 0.00064%. ADR-318 holds those six apogees to 0.35%, 3.2 times the largest (+0.1102%,
    // Valetudo). Juno III, Bella Lui and Prometheus 2022 in wind keep 3% on their apogee for the
    // causes their case files measure (hpr's rail release and body lift, and Juno III's fins). A
    // case file widened back, or a new same-drag case added at the old bound, fails here. The
    // rail-exit and landing speeds ADR-289 also set to 0.2% are held tighter since ADR-310, in the
    // test below.
    const SPEEDS: [&str; 2] = ["burnout_speed_m_s", "max_speed_m_s"];
    const APOGEE_WITH_A_CAUSE: [&str; 3] = [
        "flight-juno-iii",
        "flight-bella-lui",
        "flight-prometheus-2022-generic-motor",
    ];
    let (mut speeds, mut apogees) = (0, 0);
    for case in cases() {
        if !(case.id.starts_with("flight-") || case.id.starts_with("descent-")) {
            continue;
        }
        for (name, metric) in &case.metrics {
            let bound = if SPEEDS.contains(&name.as_str()) {
                speeds += 1;
                0.002
            } else if name == "apogee_agl_m" && !APOGEE_WITH_A_CAUSE.contains(&case.id.as_str()) {
                apogees += 1;
                0.0035
            } else {
                continue;
            };
            assert_eq!(
                (
                    metric.relative,
                    metric.absolute,
                    metric.not_scored.as_deref()
                ),
                (Some(bound), None, None),
                "{}'s {name} is held to {bound} relative, with no floor (ADR-289, ADR-318)",
                case.id
            );
        }
    }
    // Nine flights carry a burnout and a largest speed. Six apogees: Calisto in wind and calm,
    // Valetudo, NDRT 2020, Juno III and Bella Lui calm.
    assert_eq!((speeds, apogees), (9 * 2, 6));
}

#[test]
fn descents_hold_adr_319s_bounds() {
    // ADR-319 holds the descent time, mean descent rate and drifts of the descents where RocketPy's
    // added mass is small to 0.3%: the largest difference so held is +0.0857% (Prometheus 2022's
    // east drift), 3.5 times inside, and RocketPy's own solver moves them by at most 3.41e-6 of
    // their values. NDRT 2020 keeps the milestone's 3%, its descent time 0.705% off from RocketPy's
    // added mass, and so do Valetudo's drifts, made by the Earth's rotation alone in still air. A case
    // file widened back, or a new descent added at the old bound, fails here. The landing speed is
    // held to 0.1% since ADR-310.
    const METRICS: [&str; 5] = [
        "descent_time_s",
        "mean_descent_rate_m_s",
        "drift_m",
        "drift_east_m",
        "drift_north_m",
    ];
    const DRIFTS: [&str; 3] = ["drift_m", "drift_east_m", "drift_north_m"];
    let (mut tight, mut kept) = (0, 0);
    for case in cases() {
        if !case.id.starts_with("descent-") {
            continue;
        }
        for (name, metric) in &case.metrics {
            if !METRICS.contains(&name.as_str()) {
                continue;
            }
            let bound = if case.id == "descent-ndrt-2020-nose-to-tail"
                || (case.id == "descent-valetudo" && DRIFTS.contains(&name.as_str()))
            {
                kept += 1;
                0.03
            } else {
                tight += 1;
                0.003
            };
            assert_eq!(
                (
                    metric.relative,
                    metric.absolute,
                    metric.not_scored.as_deref()
                ),
                (Some(bound), None, None),
                "{}'s {name} is held to {bound} relative, with no floor (ADR-319)",
                case.id
            );
        }
    }
    // Five metrics each on Calisto, Prometheus 2022 and Juno III, and Valetudo's descent time and
    // rate, at 0.3%; NDRT 2020's five and Valetudo's three drifts at 3%.
    assert_eq!((tight, kept), (3 * 5 + 2, 5 + 3));
}

#[test]
fn no_same_drag_apogee_reads_low_adr_318() {
    // Too low an apogee is the flattering side for a waiver: it tells a flyer the rocket stays
    // under a ceiling it may pass. The two-sided bounds above would let a flight that reads high
    // swing to reading low unnoticed. None may read low by more than RocketPy's largest solver
    // movement on the metric, 0.000635% between `rtol` 1e-6 and 1e-8, rounded up (ADR-318).
    const MOST_LOW: f64 = -0.00001;
    // But Prometheus 2022, in wind. HPR Sim's fins push harder than their small-angle slope as it
    // turns into the wind (ADR-494), which RocketPy's don't, and its apogee reads 0.0819% low.
    // Given HPR Sim's rail release, body lift and fins, RocketPy's own apogee is 3,676.1 m against
    // HPR Sim's 3,676.17 (`wind_response.py`), so nothing else puts it low. The stop is that
    // reading, rounded up.
    const PROMETHEUS: (&str, f64) = ("flight-prometheus-2022-generic-motor", -0.00085);
    // The stop stays outside the reference's own noise: a regenerated fixture whose solver moves
    // an apogee by more than 0.001% fails here, not silently inside the stop.
    let fixture = "validation/fixtures/flight/rocketpy-whole-flight.json";
    let fixture: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(root().join(fixture)).expect("committed"))
            .expect("the fixture parses");
    let cases = fixture["cases"]
        .as_array()
        .expect("the fixture lists its cases");
    assert_eq!(cases.len(), 9);
    for case in cases {
        let movement = case["solver"]["relative_change_from_loose"]["apogee_agl_m"]
            .as_f64()
            .expect("each case records its solver movement on the apogee");
        assert!(
            movement.abs() < -MOST_LOW,
            "{}'s solver moves its apogee {movement}, past the stop {MOST_LOW} (ADR-318)",
            case["name"]
        );
    }
    let report = run_lock(&root(), false).expect("the committed cases run");
    let same_drag: Vec<_> = report
        .comparisons
        .iter()
        .filter(|c| c.metric == "apogee_agl_m" && c.case.starts_with("flight-"))
        .collect();
    assert_eq!(same_drag.len(), 9);
    for comparison in same_drag {
        let relative = comparison.relative.expect("the reference is not zero");
        let stop = if comparison.case == PROMETHEUS.0 {
            PROMETHEUS.1
        } else {
            MOST_LOW
        };
        assert!(
            relative >= stop,
            "{}'s apogee reads {relative} low, past {stop} (ADR-318, ADR-494)",
            comparison.case
        );
    }
}

#[test]
fn rail_exit_and_landing_speeds_hold_adr_310s_bounds() {
    // ADR-310 holds the rail-exit speed of the nine same-drag flights to 0.05% and the landing speed
    // of those flights and the five descents to 0.1%, with no floor: the largest differences
    // measured were -0.01435% (Prometheus 2022) and -0.03007% (its descent), 3.5 and 3.3 times
    // inside. In predicted mode the targets are 0.1% on the same two speeds and 0.5% on the rail-exit
    // time (+0.0295%, +0.0216% and -0.143%). A case file widened back, given a floor or marked not
    // scored, or a new case added at the old bound, fails here.
    let (mut rail_speeds, mut landings, mut predicted) = (0, 0, [0, 0, 0]);
    for case in cases() {
        let is_predicted = case.id.starts_with("predicted-");
        if !(is_predicted || case.id.starts_with("flight-") || case.id.starts_with("descent-")) {
            continue;
        }
        for (name, metric) in &case.metrics {
            let held = match (name.as_str(), is_predicted) {
                ("rail_exit_speed_m_s", false) => {
                    rail_speeds += 1;
                    0.0005
                }
                ("impact_speed_m_s", false) => {
                    landings += 1;
                    0.001
                }
                ("rail_exit_speed_m_s", true) => {
                    predicted[0] += 1;
                    0.001
                }
                ("impact_speed_m_s", true) => {
                    predicted[1] += 1;
                    0.001
                }
                ("rail_exit_time_s", true) => {
                    predicted[2] += 1;
                    0.005
                }
                _ => continue,
            };
            assert_eq!(
                (
                    metric.relative,
                    metric.absolute,
                    metric.not_scored.as_deref()
                ),
                (Some(held), None, None),
                "{}'s {name} is held to {held} relative, with no floor (ADR-310)",
                case.id
            );
        }
    }
    assert_eq!((rail_speeds, landings, predicted), (9, 9 + 5, [6, 6, 6]));

    // Too high a rail-exit speed is the flattering side: it tells a flyer the fins have more air
    // over them on leaving the rail than they will. All nine same-drag flights read low, for two
    // measured causes (ADR-310), so the two-sided bound above would let a row swing to reading high
    // unnoticed. None may read high by more than RocketPy's largest solver movement on this metric
    // in these flights, 0.00313%, rounded up.
    const MOST_HIGH: f64 = 0.00005;
    let report = run_lock(&root(), false).expect("the committed cases run");
    let same_drag: Vec<_> = report
        .comparisons
        .iter()
        .filter(|c| c.metric == "rail_exit_speed_m_s" && c.case.starts_with("flight-"))
        .collect();
    assert_eq!(same_drag.len(), 9);
    for comparison in same_drag {
        let relative = comparison.relative.expect("the reference is not zero");
        assert!(
            relative <= MOST_HIGH,
            "{}'s rail-exit speed reads {relative} high, past {MOST_HIGH} (ADR-310)",
            comparison.case
        );
    }
}

#[test]
fn same_drag_times_burnout_heights_and_traces_hold_adr_294s_bounds() {
    // ADR-294 holds the rail-exit time of the nine same-drag flights to 0.5%, and in the six with
    // no written model difference the apogee time to 1%, the burnout height to 0.2%, the height
    // trace to 1% of RocketPy's apogee and the speed trace to 0.5% of its top speed, each trace
    // bound rounded down to 0.1 m or 0.01 m/s. The largest differences measured were 0.143%,
    // 0.239%, 0.049%, 0.272% and 0.153% of those scales, each at least 3.2 times inside its bound.
    // Juno III, Bella Lui and Prometheus 2022 in wind keep 3% on the four others for the causes
    // their case files measure. A case file widened back, given a floor or marked not scored, or
    // a new same-drag case added at the old bound, fails here.
    const WITH_A_CAUSE: [&str; 3] = [
        "flight-juno-iii",
        "flight-bella-lui",
        "flight-prometheus-2022-generic-motor",
    ];
    // Each trace's bound, m and m/s: 1% of RocketPy's apogee and 0.5% of its top speed, rounded
    // down (checked against the reference below).
    const TRACES: [(&str, f64, f64); 6] = [
        ("flight-calisto-tests-motor-at-minus-1.373", 26.1, 1.21),
        ("flight-calisto-tests-motor-at-minus-1.373-calm", 26.1, 1.21),
        ("flight-valetudo", 7.7, 0.56),
        ("flight-ndrt-2020-nose-to-tail", 12.1, 0.91),
        ("flight-juno-iii-calm", 26.2, 1.13),
        ("flight-bella-lui-calm", 5.4, 0.49),
    ];
    let (mut rail_times, mut apogee_times, mut burnouts, mut traces) = (0, 0, 0, 0);
    for case in cases() {
        if !case.id.starts_with("flight-") {
            continue;
        }
        let cause_free = !WITH_A_CAUSE.contains(&case.id.as_str());
        // RocketPy's value of a metric of this case, from the reference the case names.
        let reference = |metric: &str| {
            let text = std::fs::read_to_string(root().join(&case.reference))
                .expect("the reference is committed");
            let document: serde_json::Value =
                serde_json::from_str(&text).expect("the reference is JSON");
            let name = case
                .reference_case
                .as_deref()
                .expect("a flight names its case");
            document["cases"]
                .as_array()
                .and_then(|cases| cases.iter().find(|c| c["name"] == name))
                .and_then(|c| c["metrics"][metric].as_f64())
                .unwrap_or_else(|| panic!("{}'s reference has its {metric}", case.id))
        };
        for (name, metric) in &case.metrics {
            let held = match name.as_str() {
                "rail_exit_time_s" => {
                    rail_times += 1;
                    (Some(0.005), None)
                }
                "apogee_time_s" if cause_free => {
                    apogee_times += 1;
                    (Some(0.01), None)
                }
                "burnout_altitude_agl_m" if cause_free => {
                    burnouts += 1;
                    (Some(0.002), None)
                }
                "series_height_rms_m" | "series_speed_rms_m_s" if cause_free => {
                    traces += 1;
                    let &(_, height, speed) = TRACES
                        .iter()
                        .find(|(id, ..)| *id == case.id)
                        .unwrap_or_else(|| panic!("{} has its trace bounds listed", case.id));
                    let (bound, share, step, scale) = if name == "series_height_rms_m" {
                        (height, 0.01, 0.1, reference("apogee_agl_m"))
                    } else {
                        (speed, 0.005, 0.01, reference("max_speed_m_s"))
                    };
                    let most = share * scale;
                    assert!(
                        bound <= most && most - bound < step,
                        "{}'s {name} bound {bound} is {share} of {scale} rounded down to {step}",
                        case.id
                    );
                    (None, Some(bound))
                }
                _ => continue,
            };
            assert_eq!(
                (
                    metric.relative,
                    metric.absolute,
                    metric.not_scored.as_deref()
                ),
                (held.0, held.1, None),
                "{}'s {name} is held to {held:?} (relative, absolute), with no floor (ADR-294)",
                case.id
            );
        }
    }
    // Nine flights carry a rail-exit time; the six with no written cause (Calisto in wind and
    // calm, Valetudo, NDRT 2020, Juno III and Bella Lui calm) an apogee time, a burnout height and
    // two traces each.
    assert_eq!(
        (rail_times, apogee_times, burnouts, traces),
        (9, 6, 6, 6 * 2)
    );
}

#[test]
fn same_drag_peaks_hold_adr_303s_bounds() {
    // ADR-303 holds the largest Mach number of the nine same-drag flights to 1%, and the largest
    // acceleration under power, with the whole flight's where it is scored, to 1% in the seven
    // that aren't Bella Lui's. The largest differences measured were -0.184% (Juno III's Mach)
    // and +0.248% (Valetudo's acceleration), 5.4 and 4.0 times inside 1%. Bella Lui keeps
    // 3% on its accelerations for the rail's variable-mass terms at its ignition spike (+1.78%).
    // A case file widened back, given a floor or marked not scored, or a new same-drag case added
    // at the old bound, fails here.
    const BELLA_LUI: [&str; 2] = ["flight-bella-lui", "flight-bella-lui-calm"];
    let (mut machs, mut powered, mut whole) = (0, 0, 0);
    for case in cases() {
        if !case.id.starts_with("flight-") {
            continue;
        }
        let bella_lui = BELLA_LUI.contains(&case.id.as_str());
        for (name, metric) in &case.metrics {
            let held = match name.as_str() {
                "max_mach" => {
                    machs += 1;
                    0.01
                }
                "max_acceleration_power_on_m_s2" if !bella_lui => {
                    powered += 1;
                    0.01
                }
                "max_acceleration_m_s2" if !bella_lui && metric.not_scored.is_none() => {
                    whole += 1;
                    0.01
                }
                _ => continue,
            };
            assert_eq!(
                (
                    metric.relative,
                    metric.absolute,
                    metric.not_scored.as_deref()
                ),
                (Some(held), None, None),
                "{}'s {name} is held to {held} relative, with no floor (ADR-303)",
                case.id
            );
        }
    }
    // Nine Mach numbers; seven powered peaks; the whole flight's peak in Calisto (wind and calm),
    // Juno III (wind and calm) and Valetudo, NDRT 2020's and Prometheus 2022's being their main
    // openings, not scored.
    assert_eq!((machs, powered, whole), (9, 7, 5));
}

#[test]
fn the_metrics_that_are_not_scored_are_these_and_no_others() {
    // Loft excused its two largest misses as "no single target" (L82). A metric that is measured
    // but not scored is the same move made honestly: it is printed with both numbers and a written
    // reason, it never counts as a pass, and the whole set is pinned here, so adding one means
    // editing a test whose name says what it is.
    let report = run_lock(&root(), false).expect("the committed cases run");
    let excused: Vec<(&str, &str)> = report
        .not_scored()
        .iter()
        .map(|comparison| (comparison.case.as_str(), comparison.metric.as_str()))
        .collect();
    // Valetudo's northward drift was excused while its 28x gap was unexplained; the gap was an
    // unlike gravity model, the suite now flies RocketPy's own, and the metric is gated like every
    // other. The ones below are whole flights (M2.1b2), each argued in its case file:
    //
    // - Calisto's maximum acceleration comes twice, 0.9% apart, and hpr's rail terms decide which
    //   is the higher, so its *time* jumps between the peaks; the value is gated.
    // - NDRT 2020's whole-flight maximum is the main opening, where RocketPy has added mass and hpr
    //   has none (ADR-012); the power-on maximum and the opening's time are gated.
    // - The drifts in wind where the two codes' models, not an error in either, carry them past 3%
    //   (ADR-026): Juno III's and Bella Lui's. hpr's body lift and its fins' curve at the rail
    //   exit's angle of attack, which RocketPy's linear normal force leaves out, its release at
    //   the last rail button, and Juno III's flat-plate fin slope; with all four added to RocketPy
    //   (`wind_response.py`) the drifts land within 1.1% of hpr's. Every other drift is gated:
    //   NDRT 2020's apogee drift and Prometheus 2022's two since the fins' curve (ADR-494).
    // - Prometheus 2022's whole-flight maximum is its main opening, as NDRT 2020's is.
    // - In calm air (M2.1d2), Calisto's acceleration time for the same reason as in wind.
    //
    // Adding an excuse means editing this list.
    let drifts = |case| [(case, "apogee_drift_m"), (case, "landing_drift_m")];
    let mut expected = vec![(
        "flight-calisto-tests-motor-at-minus-1.373",
        "max_acceleration_time_s",
    )];
    expected.push(("flight-ndrt-2020-nose-to-tail", "max_acceleration_m_s2"));
    expected.push((
        "flight-prometheus-2022-generic-motor",
        "max_acceleration_m_s2",
    ));
    expected.extend(drifts("flight-juno-iii"));
    expected.extend(drifts("flight-bella-lui"));
    expected.push((
        "flight-calisto-tests-motor-at-minus-1.373-calm",
        "max_acceleration_time_s",
    ));
    assert_eq!(excused, expected);
    // A known gap is the other way a case goes unscored, and the set of them is pinned the same
    // way: none since M1.8b1, when the drag buildup took Prometheus 2022 through Mach 1.048 on its
    // own drag (it flew on the declared drag since M1.8a).
    let gaps: Vec<&str> = report.gaps.iter().map(|gap| gap.case.as_str()).collect();
    assert!(gaps.is_empty(), "{gaps:?}");
    // Predicted mode's misses are pinned too, so a case file's account of them ("nothing else
    // misses") cannot go stale unnoticed (ADR-023). Adding a miss means editing this list and
    // explaining it in the case file.
    let outside: Vec<(&str, &str)> = report
        .comparisons
        .iter()
        .filter(|comparison| comparison.verdict == Verdict::OutsideTarget)
        .map(|comparison| (comparison.case.as_str(), comparison.metric.as_str()))
        .collect();
    let mut expected_outside = vec![];
    for metric in [
        "apogee_agl_m",
        "apogee_drift_m",
        "apogee_time_s",
        "flight_time_s",
        "landing_drift_m",
        "series_height_rms_m",
    ] {
        expected_outside.push(("predicted-valetudo", metric));
    }
    for metric in [
        "apogee_agl_m",
        "apogee_drift_m",
        "apogee_time_s",
        "flight_time_s",
        "landing_drift_m",
        "max_acceleration_m_s2",
        "max_acceleration_time_s",
        "series_height_rms_m",
        "series_speed_rms_m_s",
    ] {
        expected_outside.push(("predicted-ndrt-2020-nose-to-tail", metric));
    }
    for metric in [
        "apogee_agl_m",
        "apogee_drift_m",
        "apogee_time_s",
        "flight_time_s",
        "landing_drift_m",
        "max_acceleration_m_s2",
        "max_acceleration_time_s",
        "series_height_rms_m",
    ] {
        expected_outside.push(("predicted-prometheus-2022-generic-motor", metric));
    }
    expected_outside.extend(drifts("predicted-juno-iii"));
    expected_outside.extend(drifts("predicted-bella-lui"));
    assert_eq!(outside, expected_outside);
    // Predicted mode is the third, and it is reported against a target rather than excused: every
    // metric of every predicted case, and no other, is a target row (ADR-023).
    for comparison in &report.comparisons {
        assert_eq!(
            comparison.targeted_row(),
            comparison.case.starts_with("predicted-"),
            "{}'s {}",
            comparison.case,
            comparison.metric
        );
    }
    assert!(report.passed());

    // The hatch itself still works, and still refuses to be a quiet pass: a declared metric is
    // printed with both numbers and its reason, and one with a blank reason fails outright.
    let declared = Comparison::not_scored(
        "a-case",
        "drift_north_m",
        5.5e-4,
        2.0e-5,
        "rocketpy 1.13.0, ..., metrics.drift_north_m",
        "  the cause is not established: issue #27  ",
    );
    assert_eq!(declared.verdict, Verdict::NotScored);
    assert!(!declared.scored());
    assert_eq!(
        declared.note.as_deref(),
        Some("the cause is not established: issue #27")
    );
    let blank = Comparison::not_scored("a-case", "drift_north_m", 5.5e-4, 2.0e-5, "...", "   ");
    assert_eq!(
        blank.verdict,
        Verdict::Fail,
        "an excuse nobody wrote down is not an excuse"
    );
}

#[test]
fn every_reference_value_has_provenance() {
    // Loft lesson L77. Loft shipped hand-written "stored results" in its demo designs, one set
    // internally inconsistent. Every value the harness reads carries a source naming the oracle,
    // the generator and the field it came from, the file's own hash is in the report, and a
    // reference that does not say what produced it is refused.
    let report = run_lock(&root(), false).expect("the committed cases run");
    assert!(!report.comparisons.is_empty());
    for comparison in &report.comparisons {
        assert!(
            comparison.source.contains("rocketpy") && comparison.source.contains("oracles/"),
            "{}: {}",
            comparison.metric,
            comparison.source
        );
    }
    for source in &report.sources {
        assert!(source.oracle.starts_with("rocketpy "), "{source:?}");
        assert!(
            source.generator.starts_with("validation/oracles/"),
            "{source:?}"
        );
        // The command regenerates the reference from the generator it names, and the model says
        // what that generator flew: a descent's point mass, or a whole flight's rigid body.
        assert!(source.command.contains(&source.generator), "{source:?}");
        assert_eq!(source.sha256.len(), 64, "{source:?}");
        let expected_model = if source.generator.ends_with("recovery.py") {
            "point mass"
        } else {
            assert!(source.generator.ends_with("flight.py"), "{source:?}");
            "6-DOF variable-mass rigid body"
        };
        assert!(source.model.contains(expected_model), "{source:?}");
        assert!(source.overrides.contains("noise"), "{source:?}");
    }
    assert!(
        report
            .sources
            .iter()
            .any(|source| source.generator.ends_with("flight.py")),
        "the whole flights are among the sources"
    );
    // The hash is the file's, so an edited reference shows up in the report and not only in git.
    let committed =
        std::fs::read(root().join("validation/fixtures/recovery/rocketpy-descent.json"))
            .expect("the reference is committed");
    let expected: String = <sha2::Sha256 as sha2::Digest>::digest(&committed)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    assert_eq!(report.sources[0].sha256, expected);

    // A reference that does not name the run that produced it is not a reference.
    let scratch = scratch_case("descent-juno-iii", |document| {
        document["generator"] = serde_json::Value::String(String::new());
    });
    let error = run_lock(scratch.path(), false).expect_err("a reference with no generator");
    assert!(
        matches!(&error, ValidateError::Case(message) if message.contains("names the run")),
        "{error}"
    );
    // A blank per-value source is not provenance either.
    let blank = Reference {
        oracle: "rocketpy 1.13.0".to_owned(),
        generator: "validation/oracles/rocketpy/recovery.py".to_owned(),
        command: "...".to_owned(),
        model: "a point mass".to_owned(),
        overrides: "none".to_owned(),
        case: "x".to_owned(),
        file: "validation/fixtures/recovery/rocketpy-descent.json".to_owned(),
        sha256: "0".repeat(64),
        values: [(
            "descent_time_s".to_owned(),
            ReferenceValue {
                value: 1.0,
                source: "   ".to_owned(),
            },
        )]
        .into_iter()
        .collect(),
    };
    assert_eq!(blank.without_provenance(), vec!["descent_time_s"]);
}

#[test]
fn a_reference_metric_the_case_ignores_fails() {
    // The other direction of L79: a number the oracle published that no case mentions is a metric
    // nobody is watching, and the report would still call itself complete.
    let mut case = cases().swap_remove(0);
    case.metrics.remove("drift_north_m");
    let error = run_case(&root(), &case).expect_err("a reference metric the case ignores");
    assert!(
        matches!(&error, ValidateError::Case(message)
            if message.contains("drift_north_m") && message.contains("neither gates nor")),
        "{error}"
    );
}

#[test]
fn fewer_cases_run_than_the_lock_expects_fails() {
    // Loft lesson L78. Loft's suites skipped themselves when fixtures were missing and reported
    // green, and a filter quietly ignored 2 of 5 tool families. The lock names every case that
    // must run, so a missing one is an error, a committed case it does not name is an error too,
    // and `--fast` may only leave out cases the lock itself marks slow.
    let lock = lock();
    assert!(lock.cases.len() >= 5, "{:?}", lock.cases);
    assert!(lock.unknown_slow().is_empty(), "{:?}", lock.slow);
    assert_eq!(lock.wanted(false), lock.cases);
    assert!(lock.skipped(false).is_empty());
    for id in &lock.cases {
        assert!(
            cases_dir(&root()).join(format!("{id}.toml")).is_file(),
            "the lock names {id}, which is not there"
        );
    }
    let mut committed = committed_cases(&root()).expect("the cases directory is committed");
    let mut locked = lock.cases.clone();
    committed.sort();
    locked.sort();
    assert_eq!(committed, locked, "a case is committed but not locked");

    // A lock that names a case which is not there fails rather than running what it finds.
    let scratch = Scratch::new();
    scratch.write(
        "validation/cases/lock.toml",
        &toml::to_string(&CaseLock {
            cases: vec!["descent-nothing-like-this".to_owned()],
            slow: Vec::new(),
        })
        .expect("the lock serializes"),
    );
    let error =
        run_lock(scratch.path(), false).expect_err("a lock naming a case that is not there");
    assert!(
        matches!(&error, ValidateError::Case(message) if message.contains("is not there")),
        "{error}"
    );

    // And a case the lock does not name fails too, rather than sitting there never running.
    let scratch = scratch_case("descent-juno-iii", |_| {});
    scratch.write(
        "validation/cases/lock.toml",
        &toml::to_string(&CaseLock {
            cases: Vec::new(),
            slow: Vec::new(),
        })
        .expect("the lock serializes"),
    );
    let error = run_lock(scratch.path(), false).expect_err("a committed case nobody locked");
    assert!(
        matches!(&error, ValidateError::Case(message)
            if message.contains("descent-juno-iii") && message.contains("never run")),
        "{error}"
    );
}

#[test]
fn references_unchanged_when_hpr_drag_is_perturbed() {
    // Loft lesson L76. Loft's own instructions said "if the drift guard fails, regenerate the
    // reference", and the reference moved with Loft's drag. Here a reference is a file a generator
    // writes: running the harness reads it and never writes it, so hpr cannot move its own goal
    // posts. This flies a case twice with different drag and checks that every fixture in the
    // repository is byte-for-byte what it was, while the comparison moves.
    let fixtures = root().join("validation/fixtures");
    let before = tree(&fixtures);
    assert!(before.len() >= 5, "the fixtures are committed");
    let report = run_lock(&root(), false).expect("the committed cases run");
    assert_eq!(tree(&fixtures), before, "a run rewrote a reference");

    // Fly the same case with half the drag area: hpr lands somewhere else entirely.
    let scratch = scratch_case("descent-juno-iii", |document| {
        for case in document["cases"]
            .as_array_mut()
            .expect("the fixture has cases")
        {
            for device in case["devices"].as_array_mut().expect("a case has devices") {
                let halved = device["cd_s_m2"].as_f64().expect("a drag area") / 2.0;
                device["cd_s_m2"] = serde_json::json!(halved);
            }
        }
    });
    let perturbed = run_lock(scratch.path(), false).expect("the perturbed case runs");
    let hpr_of = |report: &Report, metric: &str| {
        report
            .comparisons
            .iter()
            .find(|comparison| comparison.case == "descent-juno-iii" && comparison.metric == metric)
            .map(|comparison| comparison.measured)
            .expect("the metric was compared")
    };
    assert!(
        hpr_of(&perturbed, "impact_speed_m_s") > 1.3 * hpr_of(&report, "impact_speed_m_s"),
        "halving the drag area has to move hpr's answer"
    );
    // The references did not move with it: not the committed ones, and not even the scratch copy
    // the perturbed run read, because a run has no way to write one.
    assert_eq!(
        tree(&fixtures),
        before,
        "a perturbed run rewrote a reference"
    );
    assert!(
        perturbed
            .comparisons
            .iter()
            .any(|c| c.verdict == Verdict::Fail),
        "a perturbed hpr has to fail against an unchanged reference"
    );
    let reference_of = |report: &Report, metric: &str| {
        report
            .comparisons
            .iter()
            .find(|comparison| comparison.case == "descent-juno-iii" && comparison.metric == metric)
            .map(|comparison| comparison.reference)
            .expect("the metric was compared")
    };
    assert_eq!(
        reference_of(&perturbed, "impact_speed_m_s"),
        reference_of(&report, "impact_speed_m_s"),
        "the reference followed hpr"
    );
}

#[test]
fn a_case_that_flies_another_rocket_than_the_reference_did_is_refused() {
    // Loft lesson L75: the comparison has to be like-for-like, and the reference records which
    // rocket the oracle flew. A case that names a different one would report the difference
    // between two vehicles as a difference in the physics.
    let scratch = scratch_case("descent-juno-iii", |document| {
        for case in document["cases"]
            .as_array_mut()
            .expect("the fixture has cases")
        {
            case["design"] = serde_json::json!("validation/designs/rocketpy-valetudo.json");
        }
    });
    let error = run_lock(scratch.path(), false).expect_err("a case flying another rocket");
    assert!(
        matches!(&error, ValidateError::Flight { what, .. }
            if what.contains("was flown with") && what.contains("valetudo")),
        "{error}"
    );

    // The same goes for the mass: two builds of one rocket, not two measurements of it.
    let scratch = scratch_case("descent-juno-iii", |document| {
        for case in document["cases"]
            .as_array_mut()
            .expect("the fixture has cases")
        {
            let heavier = case["dry_mass_kg"].as_f64().expect("a dry mass") * 1.01;
            case["dry_mass_kg"] = serde_json::json!(heavier);
        }
    });
    let error = run_lock(scratch.path(), false).expect_err("a case flying another mass");
    assert!(
        matches!(&error, ValidateError::Flight { what, .. } if what.contains("where the reference recorded")),
        "{error}"
    );
}

#[test]
fn the_committed_cases_all_pass_and_the_report_says_so() {
    // The milestone's own check: every locked case runs against its stored reference, and the
    // report that `cargo xtask validate` writes is the one this produces.
    let report = run_lock(&root(), false).expect("the committed cases run");
    assert_eq!(report.cases.len(), 20, "{:?}", report.cases);
    // Five descents of six metrics; six whole flights of seventeen on the declared drag and six
    // on their own (Prometheus 2022 on its own drag since M1.8b1). Three calm-air whole flights of
    // seventeen fly in same-drag mode only (ADR-025).
    assert_eq!(report.comparisons.len(), 285);
    // Six drifts that M2.1b2 and M2.1d2 left unscored are gated since M2.1d3 (ADR-026);
    // Prometheus 2022 adds its two drifts and its main opening (M1.8a). M1.14e gates three of
    // the drifts that were left, Prometheus 2022's two and NDRT 2020's at apogee.
    assert_eq!(report.not_scored().len(), 8, "argued in the case files");
    assert!(report.gaps.is_empty());
    // Predicted mode's 102 rows are reported against a target and never count towards the verdict.
    let targeted = report
        .comparisons
        .iter()
        .filter(|comparison| comparison.targeted_row())
        .count();
    assert_eq!(targeted, 102);
    assert!(report.passed(), "{:?}", report.failures());
    // M2.1b2's own bar: at least five whole flights, every metric scored or argued, all passing.
    let whole_flights: Vec<&String> = report
        .cases
        .iter()
        .filter(|case| case.starts_with("flight-"))
        .filter(|case| !report.gaps.iter().any(|gap| &gap.case == *case))
        .collect();
    assert!(whole_flights.len() >= 5, "{whole_flights:?}");
    let (worst, relative) = report.worst_scored().expect("something was scored");
    assert!(
        relative < 0.03,
        "{}'s {} is at {relative}",
        worst.case,
        worst.metric
    );
    let markdown = report.to_markdown();
    assert!(
        markdown.contains("175 scored, all within tolerance"),
        "{markdown}"
    );
    assert!(!markdown.contains("## Known gaps"), "{markdown}");
    assert!(
        markdown.contains("| descent-valetudo | descent_time_s |"),
        "{markdown}"
    );
    assert!(markdown.contains("never regenerated to make a comparison pass"));
    // The report records what ran, not what a lock hoped would run.
    let mut compared: Vec<String> = report
        .comparisons
        .iter()
        .map(|comparison| comparison.case.clone())
        .collect();
    compared.dedup();
    let flown: Vec<String> = report
        .cases
        .iter()
        .filter(|case| !report.gaps.iter().any(|gap| &gap.case == *case))
        .cloned()
        .collect();
    assert_eq!(compared, flown);
    // The committed reports are these reports, so a number that moves shows up in the diff. The
    // JSON is pinned too, to what the platforms share (`Report::reproduces`); CI's `reports` job
    // runs the same check through `cargo xtask validate --check`.
    let read = |name: &str| {
        std::fs::read_to_string(root().join("validation/reports").join(name))
            .expect("the report is committed")
    };
    if let Err(what) = report.reproduces(&read("latest.md"), &read("latest.json")) {
        panic!("{what}; run `cargo xtask validate`");
    }
    // It catches a report that moved, in either file.
    let moved = read("latest.md").replacen("| pass |", "| **fail** |", 1);
    let error = report
        .reproduces(&moved, &read("latest.json"))
        .expect_err("a verdict flipped in latest.md");
    assert!(
        error.0.starts_with("latest.md is not latest.json's"),
        "{error}"
    );
    let mut moved: Report = serde_json::from_str(&read("latest.json")).expect("it parses");
    moved.cases.pop();
    let moved = serde_json::to_string(&moved).expect("it serializes");
    let moved_markdown = serde_json::from_str::<Report>(&moved)
        .expect("it parses")
        .to_markdown();
    let error = report
        .reproduces(&moved_markdown, &moved)
        .expect_err("a case left out");
    assert!(error.0.starts_with("latest.json: the cases"), "{error}");
}

#[test]
fn reproducing_forgives_the_last_digits_and_nothing_else() {
    // A committed report of one row, and this run's, which differs in what each case says.
    let row = |measured: f64| {
        Comparison::new(
            "flight-x",
            "landing_drift_m",
            measured,
            340.986523,
            "rocketpy",
            Tolerance::relative(0.03),
        )
    };
    let report = |measured: f64| Report {
        harness_version: "0.0.0".to_owned(),
        fast: false,
        cases: vec!["flight-x".to_owned()],
        skipped: Vec::new(),
        comparisons: vec![row(measured)],
        gaps: Vec::new(),
        sources: Vec::new(),
        flutter: None,
    };
    let committed = report(345.240893);
    let json = serde_json::to_string(&committed).expect("it serializes");
    let markdown = committed.to_markdown();
    let check = |run: &Report, markdown: &str, json: &str| run.reproduces(markdown, json);
    assert_eq!(check(&committed, &markdown, &json), Ok(()));
    // Another platform's last digits, even where they move a printed percentage's last digit.
    assert_eq!(check(&report(345.240895), &markdown, &json), Ok(()));
    let at_a_boundary = report(340.986523 * 1.030_004_999_9);
    let json_there = serde_json::to_string(&at_a_boundary).expect("it serializes");
    assert_eq!(
        check(
            &report(340.986523 * 1.030_005_000_1),
            &at_a_boundary.to_markdown(),
            &json_there
        ),
        Ok(())
    );
    // A number that moved, which only the JSON shows at full precision.
    let error = check(&report(345.240993), &markdown, &json).expect_err("a number moved");
    assert!(
        error
            .0
            .starts_with("latest.json: flight-x's landing_drift_m's hpr value"),
        "{error}"
    );
    // A committed Markdown that is not its JSON's rendering.
    let edited = markdown.replace("| pass |", "| **fail** |");
    let error = check(&committed, &edited, &json).expect_err("the files disagree");
    assert!(
        error.0.starts_with("latest.md is not latest.json's"),
        "{error}"
    );
    let error =
        check(&committed, &format!("{markdown}more\n"), &json).expect_err("a line too many");
    assert!(error.0.contains("(the end)"), "{error}");
    // A committed difference that is not its own values' difference.
    let mut hand_edited = committed.clone();
    hand_edited.comparisons[0].relative = Some(0.02);
    let error = check(
        &committed,
        &hand_edited.to_markdown(),
        &serde_json::to_string(&hand_edited).expect("it serializes"),
    )
    .expect_err("a relative difference written by hand");
    assert!(
        error.0.contains("not its own values' difference"),
        "{error}"
    );
    // A note, a source or a case that changed.
    let mut noted = committed.clone();
    noted.comparisons[0].note = Some("a note".to_owned());
    assert!(check(&noted, &markdown, &json).is_err());
    let mut sourced = committed.clone();
    sourced.comparisons[0].source = "openrocket".to_owned();
    assert!(check(&sourced, &markdown, &json).is_err());
    let mut renamed = committed.clone();
    renamed.cases[0] = "flight-y".to_owned();
    assert!(check(&renamed, &markdown, &json).is_err());
    // The flutter section: a number that moved, and a section that is in one file only.
    let measured = crate::flutter::read_onsets(&root()).expect("the measured fins read");
    let calculators = crate::flutter::read_calculators(&root()).expect("the answers read");
    let mut with = committed.clone();
    with.flutter = Some(crate::flutter::score(&measured, &calculators).expect("every fin scores"));
    let there = serde_json::to_string(&with).expect("it serializes");
    assert_eq!(check(&with, &with.to_markdown(), &there), Ok(()));
    let mut moved = with.clone();
    let flutter = moved.flutter.as_mut().expect("the section");
    flutter.diverged[0].flutter_speed_m_s *= 1.001;
    let error = check(&moved, &with.to_markdown(), &there).expect_err("a number moved");
    assert!(error.0.starts_with("latest.json: flutter."), "{error}");
    let error = check(&committed, &with.to_markdown(), &there).expect_err("no section in the run");
    assert!(error.0.contains("one has the flutter readings"), "{error}");
}

#[test]
fn a_target_is_reported_and_never_gated_but_a_broken_one_fails() {
    // Predicted mode's rows (ADR-023): inside or outside the target, never scored, never failing
    // the run, never the worst scored difference; but a row with no bound or a number that is not
    // finite is a broken comparison, not a miss to explain.
    let row = |measured: f64, tolerance: Tolerance| {
        Comparison::targeted(
            "predicted-x",
            "apogee_agl_m",
            measured,
            100.0,
            "rocketpy",
            tolerance,
        )
    };
    let within = row(102.0, Tolerance::relative(0.03));
    let outside = row(110.0, Tolerance::relative(0.03));
    assert_eq!(within.verdict, Verdict::WithinTarget);
    assert_eq!(outside.verdict, Verdict::OutsideTarget);
    let gated = Comparison::new(
        "flight-x",
        "apogee_agl_m",
        101.0,
        100.0,
        "rocketpy",
        Tolerance::relative(0.03),
    );
    let report = Report {
        harness_version: "0.0.0".to_owned(),
        fast: false,
        cases: vec!["flight-x".to_owned(), "predicted-x".to_owned()],
        skipped: Vec::new(),
        comparisons: vec![gated, within.clone(), outside.clone()],
        gaps: Vec::new(),
        sources: Vec::new(),
        flutter: None,
    };
    assert!(!within.scored() && !outside.scored());
    assert!(within.targeted_row() && outside.targeted_row());
    assert!(report.passed());
    assert!(report.not_scored().is_empty());
    let (worst, _) = report.worst_scored().expect("the gated row");
    assert_eq!(worst.case, "flight-x");
    let markdown = report.to_markdown();
    assert!(markdown.contains("## Predicted mode"), "{markdown}");
    assert!(markdown.contains("| outside target |"), "{markdown}");
    assert!(
        markdown.contains("2 predicted-mode metric(s)"),
        "{markdown}"
    );
    for broken in [
        row(f64::NAN, Tolerance::relative(0.03)),
        row(102.0, Tolerance::default()),
    ] {
        assert_eq!(broken.verdict, Verdict::Fail);
    }
}

#[test]
fn a_fast_run_says_what_it_left_out() {
    // `--fast` may only leave out cases the lock marks slow, and the report names them, so a short
    // run cannot be mistaken for a whole one (Loft lesson L78's other half).
    let report = run_lock(&root(), true).expect("a fast run");
    assert!(report.fast);
    assert_eq!(report.cases, lock().wanted(true));
    assert!(report.skipped.is_empty(), "the lock marks no case slow");
    assert!(report.to_markdown().contains("nothing was left out"));

    // With every case marked slow, a fast run would cover nothing at all, and "ok" over nothing is
    // the report Loft's suites produced when their fixtures went missing. It fails instead.
    let scratch = scratch_case("descent-juno-iii", |_| {});
    scratch.write(
        "validation/cases/lock.toml",
        &toml::to_string(&CaseLock {
            cases: vec!["descent-juno-iii".to_owned()],
            slow: vec!["descent-juno-iii".to_owned()],
        })
        .expect("the lock serializes"),
    );
    let error = run_lock(scratch.path(), true).expect_err("a fast run that covers nothing");
    assert!(
        matches!(&error, ValidateError::Case(message) if message.contains("compared nothing")),
        "{error}"
    );
    // The same lock run whole covers it.
    let whole = run_lock(scratch.path(), false).expect("a whole run");
    assert_eq!(whole.cases, vec!["descent-juno-iii".to_owned()]);
    assert!(whole.skipped.is_empty());
}

#[test]
fn a_metric_the_flight_cannot_measure_is_refused_before_it_flies() {
    // A typo in a case file should not cost a flight to find, and it must never pass: the metric
    // names a flight can report are the ones the harness measures, and nothing else.
    let mut case = cases().swap_remove(0);
    case.metrics
        .insert("apogee_m".to_owned(), Metric::relative(0.01));
    let started = std::time::Instant::now();
    let error = run_case(&root(), &case).expect_err("a metric the descent does not measure");
    assert!(
        matches!(&error, ValidateError::Case(message)
            if message.contains("apogee_m") && message.contains("not metrics this flight measures")),
        "{error}"
    );
    // The flights in this suite take seconds; this has to fail without making one.
    assert!(
        started.elapsed() < std::time::Duration::from_secs(1),
        "it flew"
    );
}

#[test]
fn a_peak_inside_a_step_is_found_smooth_or_kinked() {
    let found = |value: fn(f64) -> f64| {
        peak_between::<()>(0.0, 0.05, |t| Ok(value(t))).expect("the value never fails")
    };
    // A smooth peak, as speed's at burnout: its top is flat to rounding within 2.6e-9 s of it,
    // so that is how near it can be found, and the value there is the peak's to rounding.
    let speed = |t: f64| 186.68 - 4e3 * (t - 0.0317).powi(2);
    let smooth = found(speed);
    assert!((smooth - 0.0317).abs() < 5e-9, "{smooth}");
    assert!((speed(smooth) - 186.68).abs() < 1e-13, "{}", speed(smooth));
    // A kinked one, as where a wind table changes level: within 3.5e-11 of the 0.05 s bracket.
    let kinked = found(|t| 115.3 - 900.0 * (t - 0.0083).abs());
    assert!((kinked - 0.0083).abs() < 2e-12, "{kinked}");
    // At an end of the bracket it finds that end.
    let rising = found(|t| t);
    assert!((rising - 0.05).abs() < 2e-12, "{rising}");
    // And it stops at the first error.
    let mut calls = 0;
    let failed = peak_between(0.0, 1.0, |_| {
        calls += 1;
        if calls < 3 { Ok(0.0) } else { Err("no sample") }
    });
    assert_eq!((failed, calls), (Err("no sample"), 3));
}

#[test]
fn a_tolerance_accepts_what_it_says() {
    // The values stay off the boundary itself, where the comparison is at the mercy of rounding
    // (`1.03 - 1.0` is 0.030000000000000027, which is not `<= 0.03`).
    let relative = Tolerance::relative(0.03);
    assert!(relative.accepts(1.02, 1.0));
    assert!(!relative.accepts(1.04, 1.0));
    assert!(relative.accepts(-1.02, -1.0), "it works on either sign");
    assert!(
        !relative.accepts(1.0, 0.0),
        "a zero reference has no fraction"
    );
    assert!(
        !relative.accepts(f64::NAN, 1.0) && !relative.accepts(f64::INFINITY, 1.0),
        "a value that is not a number never passes"
    );
    let either = Tolerance {
        relative: Some(0.03),
        absolute: Some(0.05),
    };
    assert!(
        either.accepts(0.05, 0.0),
        "the floor carries a zero reference"
    );
    assert!(!either.accepts(0.051, 0.0));
    assert!(
        either.accepts(103.0, 100.0),
        "the fraction carries a large one"
    );
    assert_eq!(either.allowed(100.0), 3.0);
    assert_eq!(either.allowed(0.0), 0.05);
    assert_eq!(either.describe(), "3.000% or 0.05");
    assert_eq!(Tolerance::relative(0.03).describe(), "3.000%");
}

/// `case_id`'s committed case file with `known_gap` set to `reason`, or removed for `None`.
fn with_gap(case_id: &str, reason: Option<&str>) -> String {
    let mut case = cases()
        .into_iter()
        .find(|case| case.id == case_id)
        .expect("a committed case");
    case.known_gap = reason.map(str::to_owned);
    toml::to_string(&case).expect("the case serializes")
}

#[test]
fn a_known_gap_is_checked_not_trusted() {
    // A known gap excuses a whole case, so it gets the scrutiny a not-scored metric does and more
    // (L82): the harness accepts one kind, hpr's refusal of a Mach number past its models' range
    // (5, since M1.8b1), and checks both sides of it.
    let file = |id: &str| format!("validation/cases/{id}.toml");

    // No committed case declares one: every case flies (Prometheus on its own drag was the last,
    // until M1.8b1).
    let report = run_lock(&root(), false).expect("the committed cases run");
    assert!(report.gaps.is_empty(), "{:?}", report.gaps);

    // A declared refusal becomes the gap, with the case's reason and hpr's words, rounded; no
    // reference reaches Mach 5, so the refusal here is built, not flown.
    let refusal = Flown::RefusedAtMach {
        mach: 5.000_000_000_000_1,
        limit: 5.0,
        model: "the drag buildup",
    };
    let settled = settle(
        "case",
        17,
        refusal.clone(),
        Some("hypersonic".to_owned()),
        Some(5.2),
    )
    .expect("a declared refusal");
    let Settled::Gap(gap) = settled else {
        panic!("{settled:?}")
    };
    assert_eq!(gap.reason, "hypersonic");
    assert_eq!(
        gap.refusal,
        "refused the flight at Mach 5.000, outside the drag buildup's range [0, 5)"
    );
    assert_eq!((gap.case.as_str(), gap.metric_count), ("case", 17));

    // Without the declaration, the same refusal fails the run: a case that stops short is not a
    // case that passes.
    let error =
        settle("case", 17, refusal.clone(), None, Some(5.2)).expect_err("an undeclared refusal");
    assert!(
        matches!(&error, ValidateError::Flight { what, .. } if what.contains("Mach 5.000")),
        "{error}"
    );
    // A refusal the reference doesn't reach isn't the gap declared, whatever the case says.
    let error = settle(
        "case",
        17,
        refusal,
        Some("hypersonic".to_owned()),
        Some(4.9),
    )
    .expect_err("a refusal past the reference's peak");
    assert!(
        error.to_string().contains("reference peaks at Mach"),
        "{error}"
    );

    // A gap the reference does not reach is refused before anything flies: Valetudo peaks at
    // Mach 0.33.
    let scratch = scratch_case("flight-valetudo", |_| {});
    scratch.write(
        &file("flight-valetudo"),
        &with_gap("flight-valetudo", Some("it goes supersonic")),
    );
    let error = run_lock(scratch.path(), false).expect_err("a gap the reference denies");
    assert!(
        error.to_string().contains("reference peaks at Mach"),
        "{error}"
    );

    // Loft lesson L85: a gap that has closed must not stay excused. With a reference that claims
    // Mach 5.2 but a flight hpr completes, the declared gap fails the run.
    let scratch = scratch_case("flight-valetudo", |document| {
        for case in document["cases"].as_array_mut().expect("cases") {
            case["metrics"]["max_mach"] = serde_json::json!(5.2);
        }
    });
    scratch.write(
        &file("flight-valetudo"),
        &with_gap("flight-valetudo", Some("it goes supersonic")),
    );
    let error = run_lock(scratch.path(), false).expect_err("a gap hpr flies through");
    assert!(error.to_string().contains("hpr flew it"), "{error}");

    // Each mode needs its own reference (ADR-023). A predicted case scored against the same-drag
    // reference would measure hpr's drag against the declared constant, and a same-drag case
    // against the own-drag reference would fly a table the reference never flew.
    let scratch = scratch_case("predicted-valetudo", |_| {});
    let predicted = std::fs::read_to_string(scratch.path().join(file("predicted-valetudo")))
        .expect("the scratch case");
    let same_drag_reference = "validation/fixtures/flight/rocketpy-whole-flight.json";
    scratch.write(
        same_drag_reference,
        &std::fs::read_to_string(root().join(same_drag_reference)).expect("committed"),
    );
    scratch.write(
        &file("predicted-valetudo"),
        &predicted.replace(
            "rocketpy-whole-flight-own-drag.json",
            "rocketpy-whole-flight.json",
        ),
    );
    let error = run_lock(scratch.path(), false).expect_err("predicted against the same drag");
    assert!(
        error
            .to_string()
            .contains("a predicted case needs a reference that flew the example's own drag"),
        "{error}"
    );
    scratch.write(
        &file("predicted-valetudo"),
        &predicted.replace("mode = \"predicted\"\n", ""),
    );
    let error = run_lock(scratch.path(), false).expect_err("same-drag against its own drag");
    assert!(
        error
            .to_string()
            .contains("a same-drag case needs a reference that flew its generator's"),
        "{error}"
    );

    // And a gap nobody explained is not one.
    let scratch = scratch_case("flight-prometheus-2022-generic-motor", |_| {});
    scratch.write(
        &file("flight-prometheus-2022-generic-motor"),
        &with_gap("flight-prometheus-2022-generic-motor", Some("   ")),
    );
    let error = run_lock(scratch.path(), false).expect_err("a blank gap");
    assert!(error.to_string().contains("gives no reason"), "{error}");
}

/// Every file under `path`, by relative name, with its bytes.
fn tree(path: &Path) -> std::collections::BTreeMap<String, Vec<u8>> {
    let mut files = std::collections::BTreeMap::new();
    let mut stack = vec![path.to_path_buf()];
    while let Some(directory) = stack.pop() {
        for entry in std::fs::read_dir(&directory)
            .expect("a directory")
            .flatten()
        {
            let entry = entry.path();
            if entry.is_dir() {
                stack.push(entry);
            } else if let Ok(bytes) = std::fs::read(&entry) {
                files.insert(entry.display().to_string(), bytes);
            }
        }
    }
    files
}

// What a metric word means, tool by tool and version by version (M2.2d1, Loft lessons L80, L81).

use crate::flight_metrics::{
    Definition, Event, Failure, FlightMetric, MetricOutcome, Occurrence, ReferenceReading, Side,
    Tool, Withheld, compare, definition,
};

/// OpenRocket 24.12's flights of the public designs, as `flights.py` recorded them.
/// Where the pod probes' files are (M1.13c2), and the tilted-rod probes' (M2.2e5).
const PROBES: [&str; 2] = [
    "validation/fixtures/ork/pod-flights/",
    "validation/fixtures/ork/rod-flights/",
];

fn openrocket_flights() -> serde_json::Value {
    serde_json::from_str(include_str!(
        "../../../validation/fixtures/ork/openrocket-flights.json"
    ))
    .expect("the committed record is JSON")
}

/// Every configuration OpenRocket flew, with its file, aborted runs included.
fn flown(record: &serde_json::Value) -> Vec<(&str, &serde_json::Value)> {
    let designs = record["designs"]
        .as_array()
        .expect("the record lists designs");
    designs
        .iter()
        // The pod and rod probes (M1.13c2, M2.2e5) carry no recovery device, so they say nothing
        // of the summary words' events; `xtask`'s `ork_flights` holds them.
        .filter(|design| {
            !design["file"]
                .as_str()
                .is_some_and(|file| PROBES.iter().any(|probes| file.starts_with(probes)))
        })
        .flat_map(|design| {
            let file = design["file"]
                .as_str()
                .expect("every design names its file");
            design["flights"]
                .as_array()
                .into_iter()
                .flatten()
                .filter(|flight| flight["summary"].is_object())
                .map(move |flight| (file, flight))
        })
        .collect()
}

/// The flights OpenRocket ran to their end: the references.
fn complete(record: &serde_json::Value) -> Vec<(&str, &serde_json::Value)> {
    flown(record)
        .into_iter()
        .filter(|(_, flight)| flight["aborted"] == false)
        .collect()
}

fn number(value: &serde_json::Value) -> Option<f64> {
    value.as_f64()
}

fn openrocket(version: &str) -> Tool {
    Tool::OpenRocket {
        version: version.to_owned(),
    }
}

/// The key of a metric in the record's `summary`, which is OpenRocket's own getter's.
fn summary_key(metric: FlightMetric) -> Option<&'static str> {
    match metric {
        FlightMetric::Apogee => Some("max_altitude_m"),
        FlightMetric::MaxSpeed => Some("max_velocity_m_s"),
        FlightMetric::MaxAcceleration => Some("max_acceleration_m_s2"),
        FlightMetric::MaxMach => Some("max_mach"),
        FlightMetric::TimeToApogee => Some("time_to_apogee_s"),
        FlightMetric::FlightTime => Some("flight_time_s"),
        FlightMetric::RodClearanceSpeed => Some("launch_rod_velocity_m_s"),
        FlightMetric::DeploymentSpeed => Some("deployment_velocity_m_s"),
        FlightMetric::GroundHitSpeed => Some("ground_hit_velocity_m_s"),
        FlightMetric::OptimumDelay => Some("optimum_delay_s"),
        _ => None,
    }
}

/// OpenRocket's name for an event, as `flights.py` records it.
fn event_name(event: Event) -> &'static str {
    match event {
        Event::RodClearance => "LAUNCHROD",
        Event::Deployment => "RECOVERY_DEVICE_DEPLOYMENT",
        Event::GroundHit => "GROUND_HIT",
        _ => "none of OpenRocket's",
    }
}

/// The occurrences of the event OpenRocket names `kind` in a recorded flight, in time order.
fn named<'a>(flight: &'a serde_json::Value, kind: &str) -> Vec<&'a serde_json::Value> {
    flight["events"]
        .as_array()
        .expect("a flown configuration records its events")
        .iter()
        .filter(|e| e["type"] == kind)
        .collect()
}

fn occurrences(flight: &serde_json::Value, event: Event) -> Vec<&serde_json::Value> {
    named(flight, event_name(event))
}

/// The total velocity at an event, interpolated linearly in time between the rows either side.
fn speed_at(event: &serde_json::Value) -> Option<f64> {
    let (before, after) = (&event["before"], &event["after"]);
    let t = number(&event["time_s"])?;
    let (t0, v0) = (
        number(&before["time_s"])?,
        number(&before["total_velocity_m_s"])?,
    );
    let (t1, v1) = (
        number(&after["time_s"])?,
        number(&after["total_velocity_m_s"])?,
    );
    if t1 == t0 {
        return Some(v1);
    }
    Some(v0 + (v1 - v0) * (t - t0) / (t1 - t0))
}

/// The quantity `definition` names, taken from a recorded OpenRocket flight's time series.
fn taken(flight: &serde_json::Value, definition: Definition) -> Option<f64> {
    let series = &flight["series"];
    match definition {
        Definition::PeakHeight { .. } => number(&series["max_altitude_m"]),
        Definition::TimeOfPeakHeight { .. } => number(&series["time_of_max_altitude_s"]),
        Definition::PeakSpeed { .. } => number(&series["max_total_velocity_m_s"]),
        Definition::PeakMach => number(&series["max_mach"]),
        Definition::PeakAccelerationBefore { event } => {
            assert_eq!(
                event,
                Event::Deployment,
                "only before deployment is recorded"
            );
            number(&series["max_total_acceleration_before_deployment_m_s2"])
        }
        Definition::SpeedAtEvent { event, which, .. } => {
            let found = occurrences(flight, event);
            let chosen = match which {
                Occurrence::First => found.first(),
                Occurrence::Last => found.last(),
            };
            chosen.and_then(|e| speed_at(e))
        }
        Definition::TimeOfEvent { event } => number(&occurrences(flight, event).first()?["time_s"]),
        Definition::StabilityAtEvent { event } => {
            assert_eq!(event, Event::RodClearance, "only rod clearance is recorded");
            let rod = &flight["rod_clearance"];
            let (cp, cg) = (
                number(&rod["cp_from_nose_m"])?,
                number(&rod["cg_from_nose_m"])?,
            );
            Some((cp - cg) / number(&rod["reference_length_m"])?)
        }
    }
}

fn agree(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-9 * a.abs().max(1.0)
}

use crate::real_flight::sha256_hex;

/// The record moves only when its script runs (Loft lesson L76), on the pinned jar, and the
/// scripts it names are the committed ones.
#[test]
fn openrocket_flight_record_is_its_script_s_on_the_pinned_jar() {
    let record = openrocket_flights();
    assert_eq!(record["openrocket"], "24.12");
    assert_eq!(record["source"], "validation/oracles/openrocket/flights.py");
    assert_eq!(
        record["jar_sha256"],
        "4959b72f52f5f607941e9722abbb7b7f0c4a38ebbbf84204a329db9f31c4f897"
    );
    // `.gitattributes` keeps these files' line endings LF on every platform.
    for (name, bytes) in [
        (
            "flights.py",
            include_bytes!("../../../validation/oracles/openrocket/flights.py").as_slice(),
        ),
        (
            "events.py",
            include_bytes!("../../../validation/oracles/openrocket/events.py").as_slice(),
        ),
        (
            "geometry.py",
            include_bytes!("../../../validation/oracles/rocketserializer/geometry.py").as_slice(),
        ),
    ] {
        assert_eq!(
            record["inputs_sha256"][name],
            sha256_hex(bytes).as_str(),
            "{name} changed since the record was written: rerun it"
        );
    }
    // One design does not open; every configuration with a motor flew; one run was aborted.
    let designs = record["designs"]
        .as_array()
        .expect("the record lists designs");
    let refused: Vec<&str> = designs
        .iter()
        .filter(|d| d["refused"].is_string())
        .filter_map(|d| d["file"].as_str())
        .collect();
    assert_eq!(
        refused,
        ["validation/fixtures/ork/loft-demo/demo-quirks.ork"]
    );
    assert!(designs.iter().all(|d| d["driver_error"].is_null()));
    let flights = designs
        .iter()
        .flat_map(|d| d["flights"].as_array().into_iter().flatten());
    assert!(flights.clone().all(|f| f["refused"].is_null()));
    // 57 in the designs, and one in each of the six pod probes (M1.13c2) and the four rod probes
    // (M2.2e5).
    assert_eq!(flights.filter(|f| f["has_motors"] == true).count(), 67);
    let aborted: Vec<_> = flown(&record)
        .into_iter()
        .filter(|(_, flight)| flight["aborted"] == true)
        .collect();
    assert_eq!(aborted.len(), 1);
    let (file, flight) = aborted[0];
    assert!(file.ends_with("Pods--powered with recovery deployment.ork"));
    assert_eq!(
        named(flight, "SIM_ABORT")[0]["cause"],
        "Stage began to tumble under thrust."
    );
    // Calm air, the average wind model and OpenRocket's default reference length, so the flights
    // are repeatable and hpr can fly the same ones.
    for (file, flight) in flown(&record) {
        let conditions = &flight["conditions"];
        assert_eq!(conditions["wind_average_m_s"], 0.0, "{file}");
        assert_eq!(conditions["wind_turbulence"], 0.0, "{file}");
        assert_eq!(conditions["wind_model"], "AVERAGE", "{file}");
        assert_eq!(flight["reference_type"], "MAXIMUM", "{file}");
    }
    assert_eq!(complete(&record).len(), 56);
}

/// Loft lesson L80: the same word is a different quantity in another tool or version. Each of
/// OpenRocket 24.12's summary words is held, on every complete recorded flight, to the quantity
/// its [`Definition`] names; the choices that matter are shown to matter; the words with no
/// definition are shown not to be their obvious candidates; another version has no definition,
/// and its value is withheld.
#[allow(
    clippy::too_many_lines,
    reason = "one lesson, its evidence in one place"
)]
#[test]
fn stored_metric_definitions_are_per_tool_and_version() {
    let record = openrocket_flights();
    let flights = complete(&record);
    let current = openrocket("24.12");
    let mut held = 0;
    for &(file, flight) in &flights {
        for &metric in FlightMetric::ALL {
            let (Some(definition), Some(key)) = (definition(&current, metric), summary_key(metric))
            else {
                continue;
            };
            let word = number(&flight["summary"][key]).expect("a complete flight has every word");
            let quantity = taken(flight, definition).expect("and every quantity");
            assert!(
                agree(word, quantity),
                "{file} {metric:?}: {word} vs {quantity}"
            );
            held += 1;
        }
        // The margin has no summary word; the column is Niskanen's (CP - CG) / reference length.
        let stability = number(&flight["rod_clearance"]["stability_cal"]).expect("on every flight");
        let defined = definition(&current, FlightMetric::RodClearanceStability)
            .and_then(|d| taken(flight, d))
            .expect("defined");
        assert!(
            agree(stability, defined),
            "{file}: {stability} vs {defined}"
        );
    }
    assert_eq!(held, 56 * 9, "nine words on each complete flight");

    // Rod clearance is the first step past the rod's length (every rod is vertical here): the
    // step before is short of it, and the speed is above the speed at the rod's end.
    let mut above = Vec::new();
    for &(file, flight) in &flights {
        let rod = occurrences(flight, Event::RodClearance)[0];
        let length = number(&flight["conditions"]["rod_length_m"]).expect("recorded");
        assert_eq!(flight["conditions"]["rod_angle_rad"], 0.0, "{file}");
        let (before, after) = (&rod["before"], &rod["after"]);
        let (h0, h1) = (
            number(&before["altitude_m"]).expect("recorded"),
            number(&after["altitude_m"]).expect("recorded"),
        );
        assert_eq!(
            after["time_s"], rod["time_s"],
            "{file}: the event is on a step"
        );
        assert!(
            h0 < length && length <= h1,
            "{file}: {h0} < {length} <= {h1}"
        );
        let (v0, v1) = (
            number(&before["total_velocity_m_s"]).expect("recorded"),
            number(&after["total_velocity_m_s"]).expect("recorded"),
        );
        let at_end = v0 + (v1 - v0) * (length - h0) / (h1 - h0);
        let word = number(&flight["summary"]["launch_rod_velocity_m_s"]).expect("recorded");
        above.push(word / at_end - 1.0);
    }
    let lowest = above.iter().copied().fold(f64::INFINITY, f64::min);
    let highest = above.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    // The rod's end is placed by interpolating the speed linearly in height between the steps.
    assert!(
        (0.0006..0.00062).contains(&lowest) && (0.0750..0.0751).contains(&highest),
        "rod clearance speed above the rod's end by {lowest} to {highest}"
    );

    // A deployment falls between steps on these deployments, so the interpolation is tested.
    let between = flights
        .iter()
        .flat_map(|(_, flight)| occurrences(flight, Event::Deployment))
        .filter(|e| e["after"]["time_s"] != e["time_s"])
        .count();
    assert_eq!(between, 53);
    // The deployment speed is the last deployment's: on these flights the first differs, and on
    // one of them the last is not the faster.
    assert!(
        flights
            .iter()
            .all(|(_, f)| occurrences(f, Event::Deployment).len() <= 2)
    );
    let told_apart: Vec<_> = flights
        .iter()
        .filter(|(_, flight)| {
            let found = occurrences(flight, Event::Deployment);
            let first = found.first().and_then(|e| speed_at(e));
            let last = found.last().and_then(|e| speed_at(e));
            matches!((first, last), (Some(first), Some(last)) if !agree(first, last))
        })
        .collect();
    assert_eq!(told_apart.len(), 17);
    let mut slower_last = 0;
    for (file, flight) in &told_apart {
        let word = number(&flight["summary"]["deployment_velocity_m_s"]).expect("deployed");
        let first = speed_at(occurrences(flight, Event::Deployment)[0]).expect("recorded");
        assert!(
            !agree(word, first),
            "{file}: the first deployment's speed would pass as well"
        );
        slower_last += usize::from(word < first);
    }
    assert_eq!(
        slower_last, 1,
        "the largest deployment speed is not the word either"
    );

    // The time to apogee is the highest step's, not the apogee event's, on these flights.
    let event_differs = flights
        .iter()
        .filter(|(_, flight)| {
            let word = number(&flight["summary"]["time_to_apogee_s"]).expect("recorded");
            let event = number(&named(flight, "APOGEE")[0]["time_s"]).expect("recorded");
            !agree(word, event)
        })
        .count();
    assert_eq!(event_differs, 13);

    // The largest acceleration stops at the first deployment: over the whole flight it differs
    // on these. The optimum delay has no definition: it is not the apogee event less the last
    // burnout on exactly the flights that deploy before apogee, nor the same flight's with nothing
    // deployed on the same flights. Flown with nothing deployed, every flight's own optimum delay
    // is its apogee event less its last burnout: an early deployment is what is not understood.
    let mut delay_differs = Vec::new();
    let mut undeployed_differs = Vec::new();
    let mut acceleration_differs = 0;
    let mut early_charge_only = 0;
    for (index, (file, flight)) in flights.iter().enumerate() {
        let times = |kind: &str| -> Vec<f64> {
            named(flight, kind)
                .iter()
                .filter_map(|e| number(&e["time_s"]))
                .collect()
        };
        let apogee = times("APOGEE")[0];
        let burnout = *times("BURNOUT")
            .last()
            .expect("every complete flight burns out");
        let delay = number(&flight["summary"]["optimum_delay_s"]).expect("recorded");
        let deploys_early = times("RECOVERY_DEVICE_DEPLOYMENT")
            .first()
            .is_some_and(|&t| t < apogee);
        let misses = !agree(delay, apogee - burnout);
        assert_eq!(misses, deploys_early, "{file}");
        if misses {
            delay_differs.push(index);
        }
        let charges_early = times("EJECTION_CHARGE")
            .first()
            .is_some_and(|&t| t < apogee);
        early_charge_only += usize::from(charges_early && !deploys_early);
        let undeployed = &flight["undeployed"];
        assert_eq!(undeployed["aborted"], false, "{file}");
        let again = |key: &str| number(&undeployed[key]).expect("flown again");
        if !agree(delay, again("apogee_time_s") - burnout) {
            undeployed_differs.push(index);
        }
        let own = again("apogee_time_s") - again("last_burnout_time_s");
        assert!(agree(again("optimum_delay_s"), own), "{file}");
        let acceleration = number(&flight["summary"]["max_acceleration_m_s2"]).expect("recorded");
        let peak = number(&flight["series"]["max_total_acceleration_m_s2"]).expect("recorded");
        acceleration_differs += usize::from(!agree(acceleration, peak));
    }
    assert_eq!((delay_differs.len(), acceleration_differs), (15, 15));
    assert_eq!(undeployed_differs, delay_differs);
    assert_eq!(
        early_charge_only, 5,
        "an early charge alone changes nothing"
    );
    assert_eq!(definition(&current, FlightMetric::OptimumDelay), None);

    // Another OpenRocket version, as a `.ork` names its writer, has no definition measured: its
    // stored values are withheld, not read as 24.12 reads them.
    let older = Tool::from_ork_creator("OpenRocket 23.09").expect("an OpenRocket creator");
    assert_eq!(older, openrocket("23.09"));
    assert_eq!(
        Tool::from_ork_creator("OpenRocket 24.12"),
        Some(current.clone())
    );
    assert_eq!(Tool::from_ork_creator("RockSim 9"), None);
    for &metric in FlightMetric::ALL {
        assert_eq!(definition(&older, metric), None);
        assert_eq!(
            compare(
                &older,
                metric,
                ReferenceReading::Complete(Some(10.0)),
                Some(10.0)
            ),
            MetricOutcome::Withheld(Withheld::DefinitionUnmeasured)
        );
    }

    // RocketPy's leaving the rail is a different event from OpenRocket's rod clearance: the
    // travel equals the rail, found between steps, where OpenRocket takes the step past it.
    let rocketpy = Tool::RocketPy {
        version: "1.13.0".to_owned(),
    };
    let rail = definition(&rocketpy, FlightMetric::RodClearanceSpeed).expect("defined");
    let rod = definition(&current, FlightMetric::RodClearanceSpeed).expect("defined");
    assert_eq!(
        (rail.event(), rod.event()),
        (Some(Event::RailExit), Some(Event::RodClearance))
    );
    assert_eq!(definition(&rocketpy, FlightMetric::DeploymentSpeed), None);
}

/// Loft lesson L81: a metric for an event that never happened was scored as 0. Here it is withheld
/// when neither flight had the event, and fails when one did; either way it is never scored.
#[test]
fn metric_for_missing_event_is_withheld_not_scored() {
    let record = openrocket_flights();
    let current = openrocket("24.12");
    let events = [
        (FlightMetric::DeploymentSpeed, Event::Deployment),
        (FlightMetric::GroundHitSpeed, Event::GroundHit),
        (FlightMetric::RodClearanceSpeed, Event::RodClearance),
    ];
    // OpenRocket writes `NaN` exactly when the event never happened: on every complete flight,
    // and on the probe whose parachute was set never to open.
    let probe = &record["no_deployment"];
    assert_eq!(probe["aborted"], false);
    let mut missing = Vec::new();
    for (file, flight) in complete(&record)
        .into_iter()
        .chain([("no_deployment", probe)])
    {
        for (metric, event) in events {
            let key = summary_key(metric).expect("a summary word");
            let word = number(&flight["summary"][key]);
            let happened = !occurrences(flight, event).is_empty();
            assert_eq!(word.is_some(), happened, "{file} {metric:?}");
            if !happened {
                missing.push((file, metric));
            }
        }
    }
    assert_eq!(missing, [("no_deployment", FlightMetric::DeploymentSpeed)]);

    // The probe's missing deployment: withheld if hpr's parachute did not open either, failed if
    // it did, and never scored.
    let reading = ReferenceReading::Complete(number(&probe["summary"]["deployment_velocity_m_s"]));
    let neither = compare(&current, FlightMetric::DeploymentSpeed, reading, None);
    assert_eq!(
        neither,
        MetricOutcome::Withheld(Withheld::NoEventInEither {
            event: Event::Deployment
        })
    );
    let only_hpr = compare(&current, FlightMetric::DeploymentSpeed, reading, Some(12.0));
    assert_eq!(
        only_hpr,
        MetricOutcome::Failed(Failure::EventOnlyIn {
            event: Event::Deployment,
            side: Side::Measured
        })
    );
    assert_eq!((neither.difference(), only_hpr.difference()), (None, None));
    assert_eq!(
        compare(
            &current,
            FlightMetric::DeploymentSpeed,
            ReferenceReading::Complete(Some(14.2)),
            None
        ),
        MetricOutcome::Failed(Failure::EventOnlyIn {
            event: Event::Deployment,
            side: Side::Reference
        })
    );

    // The aborted run never deployed or landed either, and its peaks are where it stopped: every
    // metric of it is withheld, the apogee included.
    let (_, aborted) = flown(&record)
        .into_iter()
        .find(|(_, flight)| flight["aborted"] == true)
        .expect("one aborted run");
    assert!(occurrences(aborted, Event::Deployment).is_empty());
    assert!(number(&aborted["summary"]["max_altitude_m"]).is_some());
    for &metric in FlightMetric::ALL {
        let outcome = compare(&current, metric, ReferenceReading::Aborted, Some(100.0));
        assert!(
            matches!(
                outcome,
                MetricOutcome::Withheld(
                    Withheld::ReferenceAborted | Withheld::DefinitionUnmeasured
                )
            ),
            "{metric:?}: {outcome:?}"
        );
    }

    // hpr's side: a value that is not a number fails, and so does a missing apogee.
    let apogee = ReferenceReading::Complete(Some(300.0));
    assert_eq!(
        compare(&current, FlightMetric::Apogee, apogee, Some(f64::NAN)),
        MetricOutcome::Failed(Failure::NotANumber {
            side: Side::Measured
        })
    );
    assert_eq!(
        compare(
            &current,
            FlightMetric::RodClearanceStability,
            ReferenceReading::Complete(Some(1.0)),
            Some(f64::INFINITY)
        ),
        MetricOutcome::Failed(Failure::NotANumber {
            side: Side::Measured
        })
    );
    assert_eq!(
        compare(&current, FlightMetric::Apogee, apogee, None),
        MetricOutcome::Failed(Failure::NoValue {
            side: Side::Measured
        })
    );
    assert_eq!(
        compare(
            &current,
            FlightMetric::Apogee,
            ReferenceReading::Complete(Some(f64::INFINITY)),
            Some(300.0)
        ),
        MetricOutcome::Failed(Failure::NotANumber {
            side: Side::Reference
        })
    );
    let scored = compare(&current, FlightMetric::Apogee, apogee, Some(297.0));
    assert_eq!(scored.difference(), Some(-3.0));
    // Outcomes go into reports: each survives JSON.
    for outcome in [neither, only_hpr, scored] {
        let text = serde_json::to_string(&outcome).expect("serializes");
        let back: MetricOutcome = serde_json::from_str(&text).expect("deserializes");
        assert_eq!(back, outcome);
    }
}

#[test]
fn real_flight_cases_report_apogee_and_trace_rms() {
    // Loft lesson L83: no real-flight validation ever happened. The committed real-flight report
    // (M2.3b) has at least six flights, each with its apogee error and its altitude-trace RMS
    // against a log; its mean absolute apogee error is reported against the 5% target; and each
    // flight outside that target carries an explanation whose claim holds against its own numbers.
    // The logs are not in CI (they live under `refs/`), so this holds the committed report to
    // itself; `cargo xtask real-flights --check` flies it again where they are.
    use crate::real_flight::{
        APOGEE_TARGET_PERCENT, FLIGHTS, MASS_FIXTURE, REPORT_JSON, REPORT_MD, RealFlightReport,
    };
    let text = std::fs::read_to_string(root().join(REPORT_JSON)).expect("the report is committed");
    let report: RealFlightReport = serde_json::from_str(&text).expect("the report reads");
    let page = std::fs::read_to_string(root().join(REPORT_MD)).expect("the page is committed");
    report
        .check_consistent(&page)
        .expect("the report holds together");
    assert!(
        report.flights.len() >= 6,
        "{} flights",
        report.flights.len()
    );
    let ids: Vec<&str> = report.flights.iter().map(|row| row.id.as_str()).collect();
    let listed: Vec<&str> = FLIGHTS.iter().map(|flight| flight.id).collect();
    assert_eq!(
        ids, listed,
        "the report flies every listed flight, in order"
    );
    for (row, flight) in report.flights.iter().zip(&FLIGHTS) {
        // The words the report carries are the ones the code flies with now.
        let (year, month, day, hour) = flight.utc;
        assert_eq!(
            (
                row.title.as_str(),
                row.design.as_str(),
                row.source.as_str(),
                row.weather_time_utc.clone(),
                row.log_until_s,
                row.altimeter.as_str(),
                row.altimeter_evidence.as_str(),
                row.example_drag_source.as_str(),
                row.note.as_str(),
                row.explanation_kind.as_str(),
                row.explanation.as_str(),
            ),
            (
                flight.title,
                flight.design,
                flight.source,
                format!("{year:04}-{month:02}-{day:02}T{hour:02}:00Z"),
                flight.log.until_s,
                flight.log.altimeter.kind(),
                flight.log.altimeter.evidence(),
                flight.example_drag_source,
                flight.note,
                flight.explanation.kind(),
                flight.explanation.text(),
            ),
            "{}: rerun `cargo xtask real-flights`",
            row.id
        );
        // Each cross-check is there exactly when the flight has its data.
        assert_eq!(
            (
                row.pressure_reading_max_m.is_some(),
                row.gnss_apogee_m.is_some()
            ),
            (flight.log.pressure.is_some(), flight.log.gnss.is_some()),
            "{}",
            row.id
        );
        // So are its numbers: sites, rails, log columns, drags.
        assert_eq!(
            row.inputs_sha256,
            sha256_hex(format!("{flight:?}").as_bytes()),
            "{}: its inputs changed; rerun `cargo xtask real-flights`",
            row.id
        );
        // The committed files it read are the ones in the checkout: a regenerated design or
        // fixture makes the report stale.
        let design = format!("validation/designs/{}.json", flight.design);
        for committed in [design.as_str(), MASS_FIXTURE] {
            let file = row
                .files
                .iter()
                .find(|file| file.path == committed)
                .unwrap_or_else(|| panic!("{}: {committed} is not recorded", row.id));
            let bytes = std::fs::read(root().join(committed)).expect("committed");
            assert_eq!(
                file.sha256,
                sha256_hex(&bytes),
                "{}: {committed} changed; rerun `cargo xtask real-flights`",
                row.id
            );
        }
        assert!(
            row.log_apogee_m > 0.0 && row.hpr_apogee_m > 0.0,
            "{}",
            row.id
        );
        assert!(row.apogee_error_percent.is_finite(), "{}", row.id);
        assert!(
            row.trace_rms_m.is_finite() && row.trace_rms_m > 0.0 && row.trace_rows > 10,
            "{}: an RMS over {} rows",
            row.id,
            row.trace_rows
        );
        // Every file it read is recorded by its digest.
        assert!(row.files.len() >= 4, "{}", row.id);
        assert!(
            row.files.iter().all(|file| file.sha256.len() == 64),
            "{}",
            row.id
        );
    }
    assert_eq!(report.summary.target_percent, APOGEE_TARGET_PERCENT);
    // The mean with the assumed altimeters read as heights, worked here from the rows: the
    // flights compared first, then the flights predicted first.
    let assumed = |row: &&crate::real_flight::FlightRow| row.altimeter.ends_with("assumed");
    assert_eq!(report.flights.iter().filter(assumed).count(), 4);
    let every: Vec<(bool, f64, f64, f64)> = report
        .flights
        .iter()
        .map(|row| {
            (
                assumed(&row),
                row.hpr_apogee_m,
                row.hpr_height_apogee_m,
                row.log_apogee_m,
            )
        })
        .chain(report.predicted_first.iter().map(|row| {
            (
                row.altimeter.ends_with("assumed"),
                row.hpr_apogee_m,
                row.hpr_height_apogee_m,
                row.log_apogee_m,
            )
        }))
        .collect();
    assert_eq!(every.len(), report.summary.flights);
    let known_barometric = every
        .iter()
        .map(|(assumed, reading_m, height_m, log_m)| {
            let apogee_m = if *assumed { height_m } else { reading_m };
            (100.0 * (apogee_m - log_m) / log_m).abs()
        })
        .sum::<f64>()
        / every.len() as f64;
    assert!(
        (known_barometric
            - report
                .summary
                .mean_absolute_known_barometric_apogee_error_percent)
            .abs()
            < 1e-9
    );
    assert!(page.contains("Mean absolute apogee error"));
}

/// M1.14b16: the sentence under the numerical part's table rounds "at least N times" down, groups
/// its digits, and says so plainly where a u_num is zero or larger than its |E|.
#[test]
fn the_numerical_parts_sentence_rounds_down_and_names_the_edges() {
    use crate::real_flight::RealFlightReport;
    use crate::validation_uncertainty::UncertaintyRow;
    let row = |id: &str, error_m: f64, numerical_m: f64| UncertaintyRow {
        id: id.to_owned(),
        comparison_error_m: error_m,
        apogee_m: 1000.0,
        apogee_step_halved_m: 1000.0,
        steps: 500,
        steps_step_halved: 1000,
        numerical_m,
        log_apogee_m: 1000.0 - error_m,
        height_apogee_m: 1000.0,
        log_height_m: 1000.0 - error_m,
        data: no_data_part(),
        input: crate::input_uncertainty::part_for_tests(0.0),
        validation_m: None,
        within: None,
    };
    let say = |rows: &[UncertaintyRow]| RealFlightReport::smallest_share(rows);
    // 38,840 times rounds down to 38,000; the larger ratio elsewhere doesn't count.
    let text = say(&[row("a", 5.088, 0.000_131), row("b", -100.0, 0.000_1)]);
    assert!(text.contains("at least 38,000 times"), "{text}");
    assert!(text.contains("fewest times is on a"), "{text}");
    assert!(text.contains("largest u_num is 0.1310 mm (a)"), "{text}");
    // 999 stays 990 (two figures, rounded down); 1,000 is grouped.
    assert!(say(&[row("a", 999.0, 1.0)]).contains("at least 990 times"));
    assert!(say(&[row("a", 1000.0, 1.0)]).contains("at least 1,000 times"));
    assert!(say(&[row("a", 1.5, 1.0)]).contains("at least 1 times"));
    // A u_num larger than its |E| is said, never "one part in 0".
    let over = say(&[row("a", 0.5, 1.0), row("b", 10.0, 1.0)]);
    assert!(over.contains("On a, u_num is larger than |E|"), "{over}");
    // A zero u_num has no ratio; all zero, and none at all, are said.
    assert!(say(&[row("a", 0.0, 0.0), row("b", 20.0, 1.0)]).contains("at least 20 times"));
    assert!(say(&[row("a", 3.0, 0.0)]).contains("Every flight's u_num is zero"));
    assert!(say(&[]).contains("No flight has a numerical part"));
}

/// A data part with no published accuracy, for a row a test builds by hand.
fn no_data_part() -> crate::data_uncertainty::DataPart {
    crate::data_uncertainty::DataPart {
        altimeter: "not named".to_owned(),
        meters_per_pascal: None,
        pad_meters_per_pascal: None,
        components: Vec::new(),
        correction_m: None,
        data_m: None,
        without: "none stated".to_owned(),
    }
}

/// M1.14b17: the sentences under the data part's tables count the flights with a part, name the
/// largest correction, round "at least N times" down on the corrected error, name the flight
/// with the fewest, conclude only from twice u_D up, and say so plainly where a u_D is larger
/// than its corrected |E| or no flight has one; the conversion's sentence names the largest
/// and what it leaves in E, rounded up, and counts the flights where that exceeds u_D.
#[test]
fn the_data_parts_sentences_count_round_down_and_name_the_edges() {
    use crate::data_uncertainty::{DataComponent, DataPart};
    use crate::real_flight::RealFlightReport;
    use crate::validation_uncertainty::UncertaintyRow;
    let part = |data_m: Option<f64>, correction_m: f64| DataPart {
        altimeter: "an altimeter".to_owned(),
        meters_per_pascal: None,
        pad_meters_per_pascal: None,
        components: data_m
            .map(|standard_m| DataComponent {
                what: "sensor".to_owned(),
                correction_m,
                standard_m,
                from: "a sheet".to_owned(),
            })
            .into_iter()
            .collect(),
        correction_m: data_m.map(|_| correction_m),
        data_m,
        without: String::new(),
    };
    // HPR Sim reads 1000 m at a height of 1040 m; the log reads 1000 − E at 1040 − E + left.
    let row = |id: &str, error_m: f64, data_m: Option<f64>, left_m: f64| UncertaintyRow {
        id: id.to_owned(),
        comparison_error_m: error_m,
        apogee_m: 1000.0,
        apogee_step_halved_m: 1000.0,
        steps: 500,
        steps_step_halved: 1000,
        numerical_m: 0.0,
        log_apogee_m: 1000.0 - error_m,
        height_apogee_m: 1040.0,
        log_height_m: 1040.0 - error_m + left_m,
        data: part(data_m, 0.0),
        input: crate::input_uncertainty::part_for_tests(0.0),
        validation_m: None,
        within: None,
    };
    let corrected = |id: &str, error_m: f64, data_m: f64, correction_m: f64| UncertaintyRow {
        data: part(Some(data_m), correction_m),
        ..row(id, error_m, Some(data_m), 0.0)
    };
    let say = |rows: &[UncertaintyRow]| RealFlightReport::smallest_data_share(rows);
    let text = say(&[
        row("a", 174.8, Some(17.0), 0.0),
        row("b", -137.1, Some(5.58), 0.0),
        row("c", 300.0, None, 0.0),
    ]);
    assert!(
        text.contains("2 of the 3 flights have a u_D; 1 have none"),
        "{text}"
    );
    assert!(text.contains("largest u_D is 17.00 m (a)"), "{text}");
    // a's 17 m is 2.06% of its 825.2 m; b's 5.58 m is 0.49% of its 1137.1 m: neither is under
    // 0.34%, nor under the pair range's widened top, 0.415%; b alone is under the resampled
    // range's, 0.655%. Half the flights at most under its low end, half at least under its top:
    // the flights can't settle it.
    assert!(
        text.contains(
            "On 0 of the 2 flights with a u_D, it is under 0.34% of the log's apogee, the \
             two-altimeter figure. Taking each end of a range as far out as its rounding allows, \
             the count is 0 by which pair a flight with three units counts (0.26% to 0.41%) and \
             0 to 1 across the resampled range (0.25% to 0.65%), so these flights can't settle \
             whether u_D is too small."
        ),
        "{text}"
    );
    // 0.34% of a 900 m log is 3.06 m: 3.05 m is under it, 3.07 m isn't; both are inside both
    // ranges, so each range counts 0 to 2.
    let small = say(&[
        row("a", 100.0, Some(3.05), 0.0),
        row("b", 100.0, Some(3.07), 0.0),
    ]);
    assert!(
        small.contains(
            "On 1 of the 2 flights with a u_D, it is under 0.34% of the log's apogee, the \
             two-altimeter figure. Taking each end of a range as far out as its rounding allows, \
             the count is 0 to 2 by which pair a flight with three units counts (0.26% to \
             0.41%) and 0 to 2 across the resampled range (0.25% to 0.65%), so these flights \
             can't settle whether u_D is too small."
        ),
        "{small}"
    );
    // Each end counts as far out as its rounding allows. Of a 900 m log, a's 2.322 m is 0.258%:
    // under 0.26% but not 0.255%. b's 3.717 m is 0.413%: under 0.415% but not 0.41%. The pair
    // range counts 0 to 2; at the ends as printed it would count 1.
    let edges = say(&[
        row("a", 100.0, Some(2.322), 0.0),
        row("b", 100.0, Some(3.717), 0.0),
    ]);
    assert!(
        edges.contains(
            "On 1 of the 2 flights with a u_D, it is under 0.34% of the log's apogee, the \
             two-altimeter figure. Taking each end of a range as far out as its rounding allows, \
             the count is 0 to 2 by which pair a flight with three units counts"
        ),
        "{edges}"
    );
    // 9 m is 1% of 900 m, over the resampled range's widened top, 0.655% (5.895 m): no flight
    // is under anywhere in it, so the sentence makes no claim that the flights can't settle.
    let over = say(&[
        row("a", 100.0, Some(9.0), 0.0),
        row("b", 100.0, Some(9.0), 0.0),
    ]);
    assert!(over.contains("the count is 0 by which pair"), "{over}");
    assert!(
        over.contains("and 0 across the resampled range (0.25% to 0.65%). "),
        "{over}"
    );
    assert!(!over.contains("can't settle"), "{over}");
    // 2 m is 0.22% of 900 m, under the resampled range's widened low end, 0.245% (2.205 m):
    // both flights are under across it, so again no such claim.
    let under = say(&[
        row("a", 100.0, Some(2.0), 0.0),
        row("b", 100.0, Some(2.0), 0.0),
    ]);
    assert!(
        under.contains("and 2 across the resampled range (0.25% to 0.65%). "),
        "{under}"
    );
    assert!(!under.contains("can't settle"), "{under}");
    // The resampled range's ends widen too (#1995). Of a 900 m log, a's 2.2275 m is 0.2475%:
    // under 0.25% but not the widened 0.245%. b's 5.88 m is 0.6533%: under the widened 0.655%
    // but not 0.65%. Widened, the range counts 0 to 2; at the ends as printed it would count 1.
    // The pair range, widened to 0.255% and 0.415%, counts a alone at both ends.
    let resampled_edges = say(&[
        row("a", 100.0, Some(2.2275), 0.0),
        row("b", 100.0, Some(5.88), 0.0),
    ]);
    assert!(
        resampled_edges.contains(
            "the count is 1 by which pair a flight with three units counts (0.26% to 0.41%) \
             and 0 to 2 across the resampled range (0.25% to 0.65%), so these flights can't \
             settle whether u_D is too small."
        ),
        "{resampled_edges}"
    );
    // Exactly half under the resampled range's widened low end, and exactly half under its
    // widened high end, still can't settle it (#1995): a's 2 m (0.22%) is under 2.205 m, b's
    // 9 m (1%) is over 5.895 m, so each end counts 1 of 2.
    let half = say(&[
        row("a", 100.0, Some(2.0), 0.0),
        row("b", 100.0, Some(9.0), 0.0),
    ]);
    assert!(
        half.contains(
            "and 1 across the resampled range (0.25% to 0.65%), so these flights can't settle \
             whether u_D is too small."
        ),
        "{half}"
    );
    // 174.8/17 = 10.28 rounds down to 10; b's 24.6 doesn't count.
    assert!(text.contains("at least 10 times"), "{text}");
    assert!(text.contains("fewest times is on a"), "{text}");
    // 19.99 times stays 19, never 20.
    assert!(say(&[row("a", 19.99, Some(1.0), 0.0)]).contains("at least 19 times"));
    let over = say(&[
        row("a", 5.0, Some(6.0), 0.0),
        row("b", 50.0, Some(1.0), 0.0),
    ]);
    assert!(
        over.contains("On a, u_D is larger than the corrected |E|"),
        "{over}"
    );
    assert!(!over.contains("can't account"), "{over}");
    // The conclusion needs every corrected |E| at twice its u_D, the band's own factor: at 1.5
    // times the ratio is given and nothing is concluded; at 2 times it is.
    let between = say(&[
        row("a", 15.0, Some(10.0), 0.0),
        row("b", 50.0, Some(1.0), 0.0),
    ]);
    assert!(between.contains("at least 1 times"), "{between}");
    assert!(between.contains("fewest times is on a"), "{between}");
    assert!(!between.contains("can't account"), "{between}");
    assert!(say(&[row("a", 20.0, Some(10.0), 0.0)]).contains("can't account"));
    assert!(text.contains("can't account"), "{text}");
    assert!(text.contains("No log is corrected"), "{text}");
    // The ratio is the corrected error's. A log 15 m low and one 2 m high: E = −174.8 m less
    // +15 m is −189.8 m, 11.16 times a u_D of 17 m, where the uncorrected 10.28 would give 10;
    // b's −137.1 m less −2 m is −135.1 m, 24.2 times.
    let moved = say(&[
        corrected("a", -174.8, 17.0, 15.0),
        corrected("b", -137.1, 5.58, -2.0),
    ]);
    assert!(
        moved.contains("largest correction is +15.00 m (a)"),
        "{moved}"
    );
    assert!(moved.contains("at least 11 times"), "{moved}");
    // a's +15 m takes −174.8 m to −189.8 m, away from zero; b's −2 m takes −137.1 m to
    // −135.1 m, toward it.
    assert!(
        moved.contains("The corrections move E away from zero on a and toward it on b."),
        "{moved}"
    );
    assert!(!text.contains("The corrections move"), "{text}");
    // A correction toward the simulation shrinks the ratio: 20 m less +15 m is 5 m, under u_D.
    let toward = say(&[corrected("a", 20.0, 6.0, 15.0)]);
    assert!(
        toward.contains("The corrections move E toward zero on a."),
        "{toward}"
    );
    // One side alone; a correction that only flips E's sign, and an E that isn't finite, in
    // neither list.
    let away = say(&[
        corrected("a", -20.0, 6.0, 15.0),
        corrected("b", 1.0, 6.0, 2.0),
        corrected("c", f64::INFINITY, 6.0, 2.0),
    ]);
    assert!(
        away.contains("The corrections move E away from zero on a."),
        "{away}"
    );
    assert!(!away.contains("toward"), "{away}");
    assert!(
        !away.contains("on a, b") && !away.contains("on a and"),
        "{away}"
    );
    assert!(
        toward.contains("On a, u_D is larger than the corrected |E|"),
        "{toward}"
    );
    assert!(say(&[row("a", 5.0, None, 0.0)]).contains("No flight's altimeter has a published"));
    // A u_D of zero has no ratio and is named; with every u_D zero no ratio is given at all.
    let one_zero = say(&[
        row("a", 174.8, Some(17.0), 0.0),
        row("b", 50.0, Some(0.0), 0.0),
    ]);
    assert!(
        one_zero.contains("One flight has a u_D of zero, so it has no ratio."),
        "{one_zero}"
    );
    assert!(one_zero.contains("at least 10 times"), "{one_zero}");
    let all_zero = say(&[row("a", 5.0, Some(0.0), 0.0), row("b", 7.0, Some(0.0), 0.0)]);
    assert!(
        all_zero.contains("2 flights have a u_D of zero, so they have no ratio."),
        "{all_zero}"
    );
    assert!(!all_zero.contains("times"), "{all_zero}");
    assert!(!all_zero.contains("can't account"), "{all_zero}");
    // The conversion: −40 m in both of a's readings, and b's two differ by 6 m, 5% of its E.
    let conversion = RealFlightReport::conversion_sentence(&[
        row("a", 100.0, None, 0.0),
        row("b", -120.0, None, 6.0),
    ]);
    assert!(
        conversion.contains("as large as 46.0 m in a reading (b)"),
        "{conversion}"
    );
    // b: E = −120 m of a 1120 m reading; as heights −126 m of 1166 m: 6 m apart.
    assert!(
        conversion.contains("differs from E by at most 6.0 m (b)"),
        "{conversion}"
    );
    assert!(
        conversion.contains("larger than u_D on 0 of the 0 flights with one"),
        "{conversion}"
    );
    // 6.04 m rounds up to 6.1, never down to 6.0; it is over b's u_D of 5 m and not a's.
    let rounded = RealFlightReport::conversion_sentence(&[
        row("a", 100.0, Some(3.0), 0.0),
        row("b", -120.0, Some(5.0), 6.04),
    ]);
    assert!(rounded.contains("by at most 6.1 m (b)"), "{rounded}");
    assert!(
        rounded.contains("larger than u_D on 1 of the 2 flights with one"),
        "{rounded}"
    );
    // a: E = 100 m of a 900 m reading, 11.111%; as heights 100 m of 940 m, 10.638%. The 0.4728
    // points between them round up to 0.48, never down to 0.47. b's are 0.0919 points apart.
    assert!(
        conversion.contains("by at most 0.48 points (a)"),
        "{conversion}"
    );
    assert!(RealFlightReport::conversion_sentence(&[]).contains("No flight has a conversion"));
}

/// M1.14b18: the band is about the error against the corrected log, at twice the root sum of
/// squares of all three parts, its edge inside. Each case is worked by hand on u_num = 0,
/// u_input = 30 m (an impulse part of 18 m and a wind part of 24 m) and u_D = 40 m, so
/// u_val = 50 m and the band is 100 m. A smaller band is the unflattering side: every case here
/// would move to "within" only by a wider band or a smaller error, and each wrong reading of the
/// rule flips a named case.
#[test]
fn the_band_is_about_the_corrected_error_at_twice_the_three_parts() {
    use crate::input_uncertainty::part_with_for_tests;
    use crate::real_flight::RealFlightReport;
    use crate::validation_uncertainty::{COVERAGE_K, UncertaintyRow};
    let data = |data_m: f64, correction_m: f64| crate::data_uncertainty::DataPart {
        altimeter: "an altimeter".to_owned(),
        meters_per_pascal: None,
        pad_meters_per_pascal: None,
        components: vec![crate::data_uncertainty::DataComponent {
            what: "sensor".to_owned(),
            correction_m,
            standard_m: data_m,
            from: "a sheet".to_owned(),
        }],
        correction_m: Some(correction_m),
        data_m: Some(data_m),
        without: String::new(),
    };
    let row = |id: &str, error_m: f64, part: Option<(f64, f64)>, input_m: f64| {
        let mut row = UncertaintyRow {
            id: id.to_owned(),
            comparison_error_m: error_m,
            apogee_m: 1000.0,
            apogee_step_halved_m: 1000.0,
            steps: 500,
            steps_step_halved: 1000,
            numerical_m: 0.0,
            log_apogee_m: 1000.0 - error_m,
            height_apogee_m: 1000.0,
            log_height_m: 1000.0 - error_m,
            data: part.map_or_else(no_data_part, |(data_m, correction_m)| {
                data(data_m, correction_m)
            }),
            input: part_with_for_tests([0.0, 18.0, 24.0, 0.0, 0.0, 0.0, 0.0], input_m),
            validation_m: None,
            within: None,
        };
        row.validation_m = row.validation_of_parts_m();
        row.within = row.within_band();
        row
    };
    assert_eq!(COVERAGE_K, 2.0);
    // The parts: 30 m of inputs (to rounding) and 40 m of log give 50 m.
    let edge = row("edge", 130.0, Some((40.0, 30.0)), 30.0);
    assert!((edge.input.input_m - 30.0).abs() < 1e-12);
    assert_eq!(edge.input.local_m, 30.0);
    let validation_m = edge.validation_m.expect("a flight with a u_D has a u_val");
    assert!((validation_m - 50.0).abs() < 1e-12, "{validation_m}");
    // E = +130 m with a correction of +30 m: 100 m against the corrected log. Just inside the
    // band's edge (the corrected error is taken a hair under it, clear of the rounding in the
    // hypercubes' spreads) it is within. On the log as logged, 130 m, it would be outside; at
    // one u_val, or without the log's 40 m (2 × 30 = 60 m), it would be outside.
    let edge = row("edge", 130.0 - 1e-9, Some((40.0, 30.0)), 30.0);
    let corrected_m = edge.corrected_error_m().expect("a flight with a u_D");
    assert!(
        (corrected_m - (100.0 - 1e-9)).abs() < 1e-12,
        "{corrected_m}"
    );
    assert_eq!(edge.within, Some(true));
    // A millimeter past the edge is outside, hpr high.
    let over = row("over", 130.001, Some((40.0, 30.0)), 30.0);
    assert_eq!(over.within, Some(false));
    // E = −70 m with a correction of +31 m: −101 m corrected, outside and low, though the 70 m
    // on the log as logged would be within.
    let low = row("low", -70.0, Some((40.0, 31.0)), 30.0);
    assert_eq!(low.corrected_error_m(), Some(-101.0));
    assert_eq!(low.within, Some(false));
    // Far outside, hpr high.
    let far = row("far", 400.0, Some((40.0, 0.0)), 30.0);
    assert_eq!(far.within, Some(false));
    // No u_D: no u_val and no band, whatever the error.
    let none = row("none", 5.0, None, 30.0);
    assert_eq!((none.validation_m, none.within), (None, None));
    assert_eq!(none.corrected_error_m(), None);
    // A smaller input part gives a narrower band: the same error as the edge's with 29.9 m of
    // inputs is outside.
    let narrower = row("narrower", 130.0 - 1e-9, Some((40.0, 30.0)), 29.9);
    assert_eq!(narrower.within, Some(false));
    // The exact edge, on parts with no rounding: |E corrected| = 2·u_val is within.
    let mut exact = row("exact", 130.0, Some((40.0, 30.0)), 30.0);
    exact.input.input_m = 30.0;
    assert_eq!(exact.validation_of_parts_m(), Some(50.0));
    assert_eq!(exact.within_band(), Some(true));
    exact.comparison_error_m = 130.0 + 1e-9;
    assert_eq!(exact.within_band(), Some(false));

    // With the impulse at 3.1% in place of 2.5%, its part of 18 m is 22.32 m; with the wind's
    // 24 m the seven parts sum to √(22.32² + 24²) = 32.775 m in place of 30, u_input scales
    // with them, and with the log's 40 m u_val is √(32.775² + 40²) = 51.713 m.
    let at_other = RealFlightReport::validation_at_impulse_m(&over, 0.031)
        .expect("a flight with a u_D has a u_val");
    let by_hand = (22.32_f64 * 22.32 + 24.0 * 24.0 + 40.0 * 40.0).sqrt();
    assert!(
        (at_other - by_hand).abs() < 1e-9,
        "{at_other} for {by_hand}"
    );
    assert!((at_other - 51.713).abs() < 1e-3, "{at_other}");
    // At its own 2.5% the figure is the row's own u_val, and with no u_D there is none.
    let at_own = RealFlightReport::validation_at_impulse_m(&over, 0.025).expect("a u_val");
    assert!((at_own - over.validation_m.expect("a u_val")).abs() < 1e-12);
    assert_eq!(
        RealFlightReport::validation_at_impulse_m(&none, 0.031),
        None
    );
    // At 3.56%, the top of the impulse's range for one motor a test, the impulse's part is
    // 25.632 m, the seven sum to √(25.632² + 24²) = 35.114 m and u_val is
    // √(35.114² + 40²) = 53.226 m: a band of 106.45 m, which takes in the 100.001 m and the
    // 101 m and not the 110 m or the 400 m.
    let at_end = RealFlightReport::validation_at_impulse_m(&over, 0.0356).expect("a u_val");
    assert!((at_end - 53.226).abs() < 1e-3, "{at_end}");
    // At 5.03%, the top for a mean of three motors a test, the impulse's part is 36.216 m, the
    // seven sum to √(36.216² + 24²) = 43.447 m and u_val is √(43.447² + 40²) = 59.056 m: a band
    // of 118.11 m, which takes in the 110 m too and not the 400 m.
    let at_three = RealFlightReport::validation_at_impulse_m(&over, 0.0503).expect("a u_val");
    let by_hand = (36.216_f64 * 36.216 + 24.0 * 24.0 + 40.0 * 40.0).sqrt();
    assert!(
        (at_three - by_hand).abs() < 1e-9,
        "{at_three} for {by_hand}"
    );
    assert!((at_three - 59.056).abs() < 1e-3, "{at_three}");
    // Outside at 2.5% and at 3.56%, within at 5.03% alone.
    let wide = row("wide", 110.0, Some((40.0, 0.0)), 30.0);
    assert_eq!(wide.within, Some(false));

    // A flight on a design file's mass, with the growth as built taken out. Its mass's flight
    // one standard uncertainty (10.75%) heavier is 40 m lower, so 7.4% more mass is
    // 40 × 7.4/10.75 = 27.535 m lower: an error of −80 m, within the 100 m band, is −107.535 m
    // with the growth out, and outside it. A flight on a team's mass has no such figure.
    let mut design = row("macie-xl-1", -80.0, Some((40.0, 0.0)), 30.0);
    design.input.components[0].sigma = 0.1075;
    design.input.components[0].low_m = 1040.0;
    design.input.components[0].high_m = 960.0;
    assert_eq!(design.within, Some(true));
    let grown_m = RealFlightReport::error_as_built_m(&design).expect("a design file's mass");
    assert!((grown_m + 107.534_883_720_930_2).abs() < 1e-9, "{grown_m}");
    // The figure starts from the corrected error, not the error as logged: with a correction of
    // +12 m the −80 m is −92 m corrected and −119.535 m with the growth out.
    let mut shifted = row("macie-xl-1", -80.0, Some((40.0, 12.0)), 30.0);
    shifted.input.components[0] = design.input.components[0].clone();
    let shifted_m = RealFlightReport::error_as_built_m(&shifted).expect("a design file's mass");
    assert!(
        (shifted_m + 119.534_883_720_930_2).abs() < 1e-9,
        "{shifted_m}"
    );
    let mut teams = design.clone();
    teams.id = "cavour".to_owned();
    assert_eq!(RealFlightReport::error_as_built_m(&teams), None);
    assert_eq!(RealFlightReport::error_as_built_m(&edge), None);

    let rows = [edge.clone(), over, low, wide, far, none];
    assert_eq!(
        RealFlightReport::band_sentence(&rows),
        "Of the 5 flights with a band, the corrected |E| is within 2·u_val on 1 (edge) and \
         outside it on 4: hpr high on 3 (over, wide, far), hpr low on 1 (low). No u_D and so \
         no band on 1 of the 6 flights. The count moves with the inputs' figures. With the \
         impulse's standard uncertainty at 3.56%, the top of its range if each certification \
         test fired one motor, the seven parts put 3 of the 5 within (edge, over, low). At \
         5.03%, the top if each test's figure is the mean of three motors, they put 4 of the 5 \
         within (edge, over, low, wide). Outside at all three figures: 1 (far)."
    );
    assert_eq!(
        RealFlightReport::band_sentence(&[edge, design.clone()]),
        "Of the 2 flights with a band, the corrected |E| is within 2·u_val on 2 (edge, \
         macie-xl-1) and outside it on 0: hpr high on 0, hpr low on 0. No u_D and so no band \
         on 0 of the 2 flights. The count moves with the inputs' figures. With the impulse's \
         standard uncertainty at 3.56%, the top of its range if each certification test fired \
         one motor, the seven parts put 2 of the 2 within (edge, macie-xl-1). At 5.03%, the \
         top if each test's figure is the mean of three motors, they put 2 of the 2 within \
         (edge, macie-xl-1). Outside at all three figures: 0. The other way: with a \
         rocket's median growth as built, 7.4% of the mass without motors, taken out of each \
         flight on a design file's mass, by the mass's flight alone, the errors would be \
         -107.5 m (macie-xl-1), and at the figures used 1 of the 2 would lie within (edge)."
    );
    assert_eq!(
        RealFlightReport::band_sentence(&rows[5..]),
        "No flight has a band: none of the 1 has a u_D."
    );

    // The input part's table keeps its nine columns on a row with too few numbers.
    let mut short = row("short", 10.0, Some((40.0, 0.0)), 30.0);
    short.input.components.pop();
    let mut section = String::new();
    RealFlightReport::input_uncertainty_section(&[design, short], &mut section);
    let cells = |id: &str| {
        section
            .lines()
            .find(|line| line.starts_with(&format!("| {id} | ")) && line.matches('|').count() > 8)
            .unwrap_or_else(|| panic!("no row for {id} in {section}"))
            .to_owned()
    };
    assert_eq!(cells("macie-xl-1").matches('|').count(), 10);
    let short_line = cells("short");
    assert_eq!(short_line.matches('|').count(), 10, "{short_line}");
    assert!(short_line.contains("6 numbers, not 7"), "{short_line}");
}

/// M1.14b18: a source's path under `docs/` becomes a link to the file, where it starts the text
/// or follows a space or an opening bracket; a URL's own `docs/`, a word that ends in it (with
/// another `docs/` right behind it, too) and a path that isn't a Markdown file are left as they are, and a sentence's period stays outside the link.
#[test]
fn a_sources_path_becomes_a_link() {
    use crate::real_flight::RealFlightReport;
    let blob = "https://github.com/nrdptel/fusionspace-eridanus/blob/main/";
    assert_eq!(
        RealFlightReport::with_links("docs/research/a-note.md, §3: 0.5% (as docs/VALIDATION.md)."),
        format!(
            "[docs/research/a-note.md]({blob}docs/research/a-note.md), §3: 0.5% (as \
             [docs/VALIDATION.md]({blob}docs/VALIDATION.md))."
        )
    );
    assert_eq!(
        RealFlightReport::with_links("See docs/physics/flight.md."),
        format!("See [docs/physics/flight.md]({blob}docs/physics/flight.md).")
    );
    for plain in [
        "at https://host/docs/x.md there",
        "mydocs/x.md",
        "mydocs/docs/x.md",
        "a/docs/docs/x.md and https://host/docs/docs/y.md",
        "the folder docs/ holds notes",
        "docs/figure.svg",
        "no path here: 3.56/√2 = 2.5%",
        "",
    ] {
        assert_eq!(RealFlightReport::with_links(plain), plain);
    }
}

/// M1.14b18: the sentence under the input part's table names the largest u_input and the
/// largest share, counts the flights whose largest part is the impulse's, rounds each "at most"
/// up, and says how far the samples' mean lies under the report's apogee.
#[test]
fn the_input_parts_sentence_names_the_largest_and_rounds_up() {
    use crate::input_uncertainty::part_with_for_tests;
    use crate::real_flight::RealFlightReport;
    use crate::validation_uncertainty::UncertaintyRow;
    let row = |id: &str, apogee_m: f64, halves_m: [f64; 7], input_m: f64| UncertaintyRow {
        id: id.to_owned(),
        comparison_error_m: 10.0,
        apogee_m,
        apogee_step_halved_m: apogee_m,
        steps: 500,
        steps_step_halved: 1000,
        numerical_m: 0.0,
        log_apogee_m: apogee_m - 10.0,
        height_apogee_m: apogee_m,
        log_height_m: apogee_m - 10.0,
        data: no_data_part(),
        input: part_with_for_tests(halves_m, input_m),
        validation_m: None,
        within: None,
    };
    // The impulse's 18 m is under the wind's 24 m on the first flight and over it on the
    // second, where the two are swapped; a negative part counts by its size.
    let mut first = row("first", 1000.0, [0.0, 18.0, 24.0, 0.0, 0.0, 0.0, 0.0], 31.0);
    let mut second = row(
        "second",
        2000.0,
        [0.0, -24.0, 18.0, 0.0, 0.0, 0.0, 0.0],
        40.0,
    );
    // The first's parts sum to 30 m against a u_input of 31 m: 1/31 = 3.226%, written 3.3%.
    // Its hypercubes' spreads of 30 and 32.5 m stand 1/31 and 1.5/31 = 4.839% off: 4.9%.
    first.input.input_m = 31.0;
    first.input.hypercubes_m = vec![30.0, 32.5];
    // The second's mean is 12.34 m under its apogee, "at most 12.4 m"; the wind's two flights
    // alone, 2000 − 18 − 9 and 2000 + 18 − 9, bend 9 m under it.
    second.input.input_m = 40.0;
    second.input.hypercubes_m = vec![40.0, 40.0];
    second.input.mean_m = 2000.0 - 12.34;
    for each in &mut second.input.components {
        (each.low_m, each.high_m) = (2000.0, 2000.0);
    }
    second.input.components[2].low_m = 2000.0 - 18.0 - 9.0;
    second.input.components[2].high_m = 2000.0 + 18.0 - 9.0;
    second.input.components[1].low_m = 2000.0 + 24.0;
    second.input.components[1].high_m = 2000.0 - 24.0;
    let sentence = RealFlightReport::input_sentence(&[first.clone(), second.clone()]);
    assert_eq!(
        sentence,
        "The largest u_input is 40.0 m (second); as a share of the apogee the largest is 3.10% \
         (first). On 1 of the 2 flights the impulse's part is the largest of the seven. The \
         seven parts' root sum of squares stands at most 25.0% from u_input (second), and a \
         hypercube's own spread at most 4.9% from it (first). The samples' mean lies below the \
         report's apogee on 1 of the 2 flights, by at most 12.4 m (second). There the seven \
         inputs' own bends, each the mean of an input's two flights alone less the report's \
         apogee, sum to -9.0 m. The band is about E on the report's own flight, not about the \
         mean of the samples."
    );
    // No mean under its apogee, and no flight at all.
    let alone = RealFlightReport::input_sentence(&[first]);
    assert!(
        alone.ends_with(
            "at most 3.3% from u_input (first), and a hypercube's own spread at most 4.9% from \
             it (first). The samples' mean lies below the report's apogee on none of the 1 \
             flights."
        ),
        "{alone}"
    );
    assert_eq!(
        RealFlightReport::input_sentence(&[]),
        "No flight has an input part."
    );
}

/// M1.14b16: the report's check refuses a validation-uncertainty row that isn't its flight's,
/// each by its own refusal: one moved out of order, a comparison error, a first run that isn't
/// the report's flight, a numerical part that isn't its runs', and a row missing.
#[test]
fn the_real_flights_validation_uncertainty_rows_hold_to_their_flights() {
    use crate::real_flight::{REPORT_JSON, RealFlightReport};
    let text = std::fs::read_to_string(root().join(REPORT_JSON)).expect("the report is committed");
    let committed: RealFlightReport = serde_json::from_str(&text).expect("the report reads");
    assert_eq!(committed.validation_uncertainty.len(), 12);
    let page = committed.to_markdown();
    committed
        .check_consistent(&page)
        .expect("the committed rows hold");
    let refused = |change: &dyn Fn(&mut RealFlightReport)| {
        let mut report = committed.clone();
        change(&mut report);
        report
            .check_consistent(&page)
            .expect_err("a changed row is refused")
    };
    let swapped = refused(&|r| r.validation_uncertainty.swap(0, 1));
    assert!(swapped.contains("stands where"), "{swapped}");
    let error = refused(&|r| r.validation_uncertainty[3].comparison_error_m += 0.1);
    assert!(error.contains("the comparison error"), "{error}");
    let flight = refused(&|r| {
        r.validation_uncertainty[8].apogee_m += 1e-9;
        let row = &mut r.validation_uncertainty[8];
        let ratio = row
            .refinement_ratio()
            .expect("the committed runs are finer");
        row.numerical_m = crate::validation_uncertainty::numerical_uncertainty_m(
            row.apogee_m,
            row.apogee_step_halved_m,
            ratio,
        )
        .expect("the committed runs are finer");
    });
    assert!(flight.contains("not the report's flight"), "{flight}");
    let part = refused(&|r| r.validation_uncertainty[10].numerical_m *= 1.5);
    assert!(part.contains("the numerical part isn't"), "{part}");
    let steps = refused(&|r| r.validation_uncertainty[10].steps_step_halved += 1);
    assert!(steps.contains("the numerical part isn't"), "{steps}");
    // M1.14b17: the data part is the flight's own, each by its own refusal. Row 3 is Juno III
    // (an RRC3: a pressure term, a formula gap and the cut), row 7 Astra (no altimeter named),
    // row 10 Macie XL's first flight (a PerfectFlite: no pressure term).
    assert_eq!(committed.validation_uncertainty[3].id, "juno-iii");
    assert_eq!(committed.validation_uncertainty[7].id, "astra");
    assert_eq!(committed.validation_uncertainty[10].id, "macie-xl-1");
    let log = refused(&|r| r.validation_uncertainty[3].log_apogee_m += 0.5);
    assert!(log.contains("the log's apogee"), "{log}");
    let larger = refused(&|r| {
        let data = &mut r.validation_uncertainty[3].data;
        data.data_m = data.data_m.map(|u| u * 0.5);
    });
    assert!(
        larger.contains("the data part isn't its altimeter's"),
        "{larger}"
    );
    let dropped = refused(&|r| {
        let data = &mut r.validation_uncertainty[3].data;
        data.components.pop();
        data.data_m = Some(crate::data_uncertainty::root_sum_of_squares(
            &data.components,
        ));
    });
    assert!(
        dropped.contains("the data part isn't its altimeter's"),
        "{dropped}"
    );
    let invented = refused(&|r| {
        r.validation_uncertainty[7].data = committed.validation_uncertainty[10].data.clone();
    });
    assert!(
        invented.contains("the data part isn't its altimeter's"),
        "{invented}"
    );
    let withheld = refused(&|r| {
        r.validation_uncertainty[10].data = committed.validation_uncertainty[7].data.clone();
    });
    assert!(
        withheld.contains("the data part isn't its altimeter's"),
        "{withheld}"
    );
    // A pascal's height from another site, the part recomputed so that only the site is wrong.
    let site = refused(&|r| {
        let row = &mut r.validation_uncertainty[3];
        let gap = row.data.formula_gap_m("juno-iii");
        let elsewhere = crate::data_uncertainty::meters_per_pascal(0.0, row.log_apogee_m)
            .expect("the troposphere");
        row.data = crate::data_uncertainty::data_part(
            crate::data_uncertainty::instrument("juno-iii").expect("in the table"),
            row.log_apogee_m,
            &crate::data_uncertainty::Measured {
                meters_per_pascal: Some(elsewhere),
                pad_meters_per_pascal: row.data.pad_meters_per_pascal,
                formula_gap_m: gap,
            },
        )
        .expect("every input");
    });
    assert!(site.contains("a pascal's height at the apogee"), "{site}");
    // The same on the pad: another site's pad, the part recomputed.
    let pad = refused(&|r| {
        let row = &mut r.validation_uncertainty[3];
        let gap = row.data.formula_gap_m("juno-iii");
        let elsewhere =
            crate::data_uncertainty::meters_per_pascal(0.0, 0.0).expect("the troposphere");
        row.data = crate::data_uncertainty::data_part(
            crate::data_uncertainty::instrument("juno-iii").expect("in the table"),
            row.log_apogee_m,
            &crate::data_uncertainty::Measured {
                meters_per_pascal: row.data.meters_per_pascal,
                pad_meters_per_pascal: Some(elsewhere),
                formula_gap_m: gap,
            },
        )
        .expect("every input");
    });
    assert!(pad.contains("a pascal's height on the pad"), "{pad}");
    // A formula gap that isn't the row's, the part recomputed likewise.
    let gap = refused(&|r| {
        let row = &mut r.validation_uncertainty[3];
        row.data = crate::data_uncertainty::data_part(
            crate::data_uncertainty::instrument("juno-iii").expect("in the table"),
            row.log_apogee_m,
            &crate::data_uncertainty::Measured {
                meters_per_pascal: row.data.meters_per_pascal,
                pad_meters_per_pascal: row.data.pad_meters_per_pascal,
                formula_gap_m: Some(0.5),
            },
        )
        .expect("every input");
    });
    assert!(gap.contains("the formula component"), "{gap}");
    // The sign of the gap is the row's too: the same size the other way is refused.
    let turned = refused(&|r| {
        let row = &mut r.validation_uncertainty[3];
        let gap = row.data.formula_gap_m("juno-iii").expect("a formula gap");
        row.data = crate::data_uncertainty::data_part(
            crate::data_uncertainty::instrument("juno-iii").expect("in the table"),
            row.log_apogee_m,
            &crate::data_uncertainty::Measured {
                meters_per_pascal: row.data.meters_per_pascal,
                pad_meters_per_pascal: row.data.pad_meters_per_pascal,
                formula_gap_m: Some(0.0 - gap),
            },
        )
        .expect("every input");
    });
    assert!(turned.contains("the formula component"), "{turned}");
    // A correction changed alone, its sum left as it was.
    let correction = refused(&|r| {
        let data = &mut r.validation_uncertainty[3].data;
        data.correction_m = data.correction_m.map(|sum| sum - 15.0);
    });
    assert!(
        correction.contains("the data part isn't its altimeter's"),
        "{correction}"
    );
    // A flight predicted first holds its height too (row 10 is Macie XL's first flight).
    let predicted = refused(&|r| r.validation_uncertainty[10].height_apogee_m += 1e-9);
    assert!(predicted.contains("the apogee as a height"), "{predicted}");
    let height = refused(&|r| r.validation_uncertainty[3].height_apogee_m += 1e-9);
    assert!(height.contains("the apogee as a height"), "{height}");
    // The committed parts: eight flights with a u_D and four named without.
    let with_part = committed
        .validation_uncertainty
        .iter()
        .filter(|row| row.data.data_m.is_some())
        .count();
    assert_eq!(with_part, 8);
    for row in &committed.validation_uncertainty {
        assert_eq!(
            row.data.data_m.is_none(),
            !row.data.without.is_empty(),
            "{}",
            row.id
        );
        // A flight with no part is listed by name with its reason; a part's every source is on
        // the page.
        if row.data.data_m.is_none() {
            assert!(
                page.contains(&format!(
                    "- `{}` ({}): {}.",
                    row.id, row.data.altimeter, row.data.without
                )),
                "{}",
                row.id
            );
        }
        for each in &row.data.components {
            assert!(
                page.contains(&format!("{}.", each.from)),
                "{}: {}",
                row.id,
                each.what
            );
        }
    }
    let missing = refused(&|r| {
        r.validation_uncertainty.pop();
    });
    assert!(
        missing.contains("rows of the validation uncertainty"),
        "{missing}"
    );
    // M1.14b18: the input part is the flight's own, the validation uncertainty its three parts'
    // and the band's call its error's, each by its own refusal. Row 4 is Cavour (a team's mass
    // in ERA5's air), row 10 Macie XL's first flight (a design file's mass in standard air).
    assert_eq!(committed.validation_uncertainty[4].id, "cavour");
    let input = "the input part isn't its flight's stated inputs'";
    let wider = refused(&|r| r.validation_uncertainty[4].input.input_m *= 1.01);
    assert!(wider.contains(input), "{wider}");
    let restated = refused(&|r| r.validation_uncertainty[4].input.components[1].sigma = 0.031);
    assert!(restated.contains(input), "{restated}");
    let moved = refused(&|r| r.validation_uncertainty[4].input.components[1].high_m += 5.0);
    assert!(moved.contains(input), "{moved}");
    let anothers = refused(&|r| {
        r.validation_uncertainty[10].input = committed.validation_uncertainty[4].input.clone();
    });
    assert!(anothers.contains(input), "{anothers}");
    let fewer = refused(&|r| r.validation_uncertainty[4].input.samples = 100);
    assert!(fewer.contains(input), "{fewer}");
    let halved = refused(&|r| {
        let row = &mut r.validation_uncertainty[4];
        row.validation_m = row.validation_m.map(|u| 2.0 * u);
    });
    assert!(halved.contains("the validation uncertainty"), "{halved}");
    let invented = refused(&|r| r.validation_uncertainty[7].validation_m = Some(80.0));
    assert!(
        invented.contains("the validation uncertainty"),
        "{invented}"
    );
    let flipped = refused(&|r| {
        let row = &mut r.validation_uncertainty[4];
        row.within = row.within.map(|within| !within);
    });
    assert!(flipped.contains("within the band is"), "{flipped}");
    let called = refused(&|r| r.validation_uncertainty[7].within = Some(true));
    assert!(called.contains("within the band is"), "{called}");
    // Each flight's row is on the page with its call, and each stated input with its source.
    let section = page
        .split("## The band: each error against its validation uncertainty")
        .nth(1)
        .expect("the band has its section");
    for row in &committed.validation_uncertainty {
        let call = match row.within {
            Some(true) => "| yes |",
            Some(false) => "| no |",
            None => "| no band |",
        };
        assert!(
            section
                .lines()
                .any(|line| line.starts_with(&format!("| {} |", row.id)) && line.ends_with(call)),
            "{}",
            row.id
        );
        assert_eq!(
            row.within.is_some(),
            row.data.data_m.is_some(),
            "{}",
            row.id
        );
        let stated = crate::input_uncertainty::stated(&row.id).expect("a public flight");
        for (_, _, figure) in stated.each() {
            assert!(page.contains(figure.basis), "{}: {}", row.id, figure.basis);
        }
    }
    // The counts in the band's sentence are the rows' own.
    let count = |call: Option<bool>| {
        committed
            .validation_uncertainty
            .iter()
            .filter(|row| row.within == call)
            .count()
    };
    assert!(
        section.contains(&format!(
            "Of the {} flights with a band, the corrected |E| is within 2·u_val on {}",
            count(Some(true)) + count(Some(false)),
            count(Some(true))
        )),
        "the band's sentence"
    );
    assert!(section.contains(&format!(
        "No u_D and so no band on {} of the 12 flights.",
        count(None)
    )));
    assert_eq!(count(None), 4);
}

#[test]
fn real_flights_print_each_merged_prediction_beside_its_error() {
    // M2.3d2 (ADR-328 §1b, ADR-342): the committed real-flights report holds all 12 public
    // flights, the seven compared first and the five predicted first, each of the five with its
    // merged prediction beside its log's apogee and its error; its means are over all 12, with
    // the means over the flights tagged with every input traced beside them. The logs are not in CI, so
    // this holds the committed report to the code's lists, to the committed predictions and to
    // itself; `cargo xtask real-flights --check` flies and reads them again where they are.
    use crate::predicted_first::{RULES, check_listed};
    use crate::public_predictions::{MERGED, REVISIONS};
    use crate::real_flight::{REPORT_JSON, REPORT_MD, RealFlightReport};
    let text = std::fs::read_to_string(root().join(REPORT_JSON)).expect("the report is committed");
    let report: RealFlightReport = serde_json::from_str(&text).expect("the report reads");
    let page = std::fs::read_to_string(root().join(REPORT_MD))
        .expect("the page is committed")
        .replace("\r\n", "\n");
    let (predictions, _) = committed_predictions();
    let same = crate::report::same_but_for_platform_rounding;

    // All 12: the seven, then the five in the order their predictions merged.
    assert_eq!(report.flights.len(), 7);
    let ids: Vec<&str> = report
        .predicted_first
        .iter()
        .map(|row| row.id.as_str())
        .collect();
    assert_eq!(
        ids,
        [
            "astra",
            "andromeda",
            "erebus-11",
            "macie-xl-1",
            "macie-xl-2"
        ]
    );
    check_listed(&report.predicted_first).expect("the five are the code's");
    assert_eq!(report.summary.flights, 12);

    // Each row is its committed prediction: the same log by its digest, the same tags, the
    // same flown apogee; its merged number is the code's, to the digit.
    struct Committed<'a> {
        id: &'a str,
        sha256: &'a str,
        apogee_m: f64,
        height_m: f64,
        traced: bool,
        untraced: &'a [String],
        design: String,
        weather: String,
        impulse_ns: f64,
        catalog_impulse_ns: Option<f64>,
    }
    let predicted: Vec<Committed<'_>> = predictions
        .flights
        .iter()
        .map(|row| Committed {
            id: row.id.as_str(),
            sha256: row.reference_log_sha256.as_str(),
            apogee_m: row.predicted_apogee_m,
            height_m: row.predicted_height_apogee_m,
            traced: row.all_inputs_traced,
            untraced: row.untraced.as_slice(),
            design: format!("the design built from RocketPy's example, `{}`", row.design),
            weather: format!("the ERA5 weather of {}", row.weather_time_utc),
            impulse_ns: row.total_impulse_ns,
            catalog_impulse_ns: row
                .catalog_curve
                .as_ref()
                .map(|catalog| catalog.total_impulse_ns),
        })
        .chain(predictions.design_file_flights.iter().map(|row| Committed {
            id: row.id.as_str(),
            sha256: row.reference_log_sha256.as_str(),
            apogee_m: row.predicted_apogee_m,
            height_m: row.predicted_height_apogee_m,
            traced: row.all_inputs_traced,
            untraced: row.untraced.as_slice(),
            design: format!(
                "the design file `{}` as saved, as its stored simulation `{}` flies it",
                row.design_file, row.simulation
            ),
            weather: row.atmosphere.clone(),
            impulse_ns: row.total_impulse_ns,
            catalog_impulse_ns: None,
        }))
        .collect();
    assert_eq!(predicted.len(), 5);
    for ((row, merged), committed) in report.predicted_first.iter().zip(&MERGED).zip(predicted) {
        let Committed {
            id,
            sha256,
            apogee_m,
            height_m,
            traced,
            untraced,
            design,
            weather,
            impulse_ns,
            catalog_impulse_ns,
        } = committed;
        assert_eq!((row.id.as_str(), merged.id), (id, id));
        // Its weather and the impulse flown are its prediction's, and the page names both: the
        // ERA5 hour for a flight in its day's air, the stored atmosphere for the others; and,
        // where the flight is shown on its catalog's curve too, that curve's impulse and the gap.
        assert_eq!((&row.design, &row.weather), (&design, &weather), "{id}");
        assert_eq!(
            row.era5_weather,
            weather.starts_with("the ERA5 weather of 2022-10-1")
        );
        assert!(same(row.total_impulse_ns, impulse_ns), "{id}");
        assert_eq!(
            row.catalog_total_impulse_ns.is_some(),
            catalog_impulse_ns.is_some(),
            "{id}"
        );
        let gap = catalog_impulse_ns.map_or(String::new(), |catalog| {
            assert!(same(row.catalog_total_impulse_ns.unwrap_or(0.0), catalog));
            format!(
                ", {:+.1}% against the {catalog:.1} N s of the catalog's curve shown above",
                100.0 * (impulse_ns - catalog) / catalog
            )
        });
        let named = format!(
            "- **{}** (`{id}`): {design}, flown in {weather}, on {impulse_ns:.1} N s of impulse{gap}. The log is",
            row.title
        );
        assert!(page.contains(&named), "{id}: the page has no line {named}");
        assert_eq!(row.reference_log_sha256, sha256, "{id}: another log");
        assert_eq!(
            (row.all_inputs_traced, row.untraced.as_slice()),
            (traced, untraced),
            "{id}: its tags are the ones merged with its prediction"
        );
        assert!(
            same(row.hpr_apogee_m, apogee_m) && same(row.hpr_height_apogee_m, height_m),
            "{id}: {} m is not the committed prediction's {apogee_m} m",
            row.hpr_apogee_m
        );
        assert_eq!(
            (row.merged_apogee_m, row.merged_height_apogee_m),
            (merged.apogee_m, merged.height_apogee_m),
            "{id}"
        );
        // The error is the prediction less the log's apogee, over the log's.
        let error = 100.0 * (row.hpr_apogee_m - row.log_apogee_m) / row.log_apogee_m;
        assert!(same(row.apogee_error_percent, error), "{id}");
        // The page prints the merged prediction beside the log's apogee and the error.
        let line = format!(
            "| {} | {} | {:.1} | {:.1} | {:.1} | {:+.2}% | {:+.2}% |",
            row.title,
            row.altimeter,
            row.log_apogee_m,
            merged.apogee_m,
            row.hpr_apogee_m,
            row.apogee_error_percent,
            row.merged_apogee_error_percent
        );
        assert!(page.contains(&line), "{id}: the page has no row {line}");
        // A header rule shows the highest sample beside it; a column rule has none to show.
        let (_, rule) = RULES.iter().find(|(rule, _)| *rule == id).expect("a rule");
        assert_eq!(
            row.log_highest_sample_m.is_some(),
            *rule == crate::predicted_first::ApogeeRule::PerfectFliteHeader,
            "{id}"
        );
    }
    // Each row's reason is its revision's in the code's list, and the means on the merged
    // predictions are given exactly when that list holds one. Today it holds all five: each
    // was revised by the base drag of ADR-491 and the fins' force of ADR-494, the first four by an
    // earlier change too.
    for row in &report.predicted_first {
        let listed = REVISIONS.iter().find(|revision| revision.id == row.id);
        assert_eq!(
            row.revised_because.as_deref(),
            listed.map(|revision| revision.because),
            "{}",
            row.id
        );
    }
    assert_eq!(
        report.summary.on_merged_predictions.is_some(),
        !REVISIONS.is_empty()
    );
    assert_eq!(
        page.contains("No merged prediction has been revised"),
        REVISIONS.is_empty()
    );
    assert_eq!(
        REVISIONS.map(|revision| revision.id),
        [
            "astra",
            "andromeda",
            "erebus-11",
            "macie-xl-1",
            "macie-xl-2"
        ],
        "every merged prediction has been revised since"
    );

    // The means, worked here from the rows: over all 12, and over each part.
    let seven: Vec<f64> = report
        .flights
        .iter()
        .map(|row| row.apogee_error_percent)
        .collect();
    let five: Vec<(f64, bool, bool)> = report
        .predicted_first
        .iter()
        .map(|row| {
            (
                row.apogee_error_percent,
                row.all_inputs_traced,
                row.era5_weather,
            )
        })
        .collect();
    let means = |errors: Vec<f64>| {
        let n = errors.len() as f64;
        (
            errors.len(),
            errors.iter().map(|error| error.abs()).sum::<f64>() / n,
            errors.iter().sum::<f64>() / n,
        )
    };
    let with = |keep: fn(&(f64, bool, bool)) -> bool| {
        seven
            .iter()
            .copied()
            .chain(five.iter().filter(|row| keep(row)).map(|row| row.0))
            .collect::<Vec<f64>>()
    };
    let summary = &report.summary;
    let held = [
        ("all", means(with(|_| true)), 12, None),
        (
            "compared first",
            means(seven.clone()),
            7,
            Some(&summary.compared_first),
        ),
        (
            "predicted first",
            means(five.iter().map(|row| row.0).collect()),
            5,
            Some(&summary.predicted_first),
        ),
        // Traced, as tagged with the predictions: the seven carry no tag and are not counted.
        (
            "traced",
            means(five.iter().filter(|row| row.1).map(|row| row.0).collect()),
            2,
            Some(&summary.traced),
        ),
        (
            "ERA5",
            means(with(|row| row.2)),
            10,
            Some(&summary.era5_weather),
        ),
    ];
    for (what, (flights, absolute, signed), expected, kept) in held {
        assert_eq!(flights, expected, "{what}");
        let (kept_flights, kept_absolute, kept_signed) = kept.map_or(
            (
                summary.flights,
                summary.mean_absolute_apogee_error_percent,
                summary.mean_apogee_error_percent,
            ),
            |means| {
                (
                    means.flights,
                    means.mean_absolute_apogee_error_percent,
                    means.mean_apogee_error_percent,
                )
            },
        );
        assert_eq!(kept_flights, flights, "{what}");
        assert!(
            (kept_absolute - absolute).abs() < 1e-9 && (kept_signed - signed).abs() < 1e-9,
            "{what}: {kept_absolute} and {kept_signed}, the rows give {absolute} and {signed}"
        );
    }
    // The logs' apogees, by their rules, as read where the logs are: public numbers, pinned
    // here because CI holds no log, so an edited apogee fails without one. The two in feet are
    // the PerfectFlite headers' 2765 ft and 3208 ft.
    let logs: Vec<f64> = report
        .predicted_first
        .iter()
        .map(|row| row.log_apogee_m)
        .collect();
    for (log, pinned) in logs.iter().zip([
        3249.46,
        3438.549384,
        3001.75136,
        2765.0 * 0.3048,
        3208.0 * 0.3048,
    ]) {
        assert!(
            (log - pinned).abs() < 1e-9,
            "a log apogee of {log} m, read as {pinned} m"
        );
    }
    // Which predicted flights the traced means leave out: the three tagged with the
    // predictions, and no other.
    let untraced: Vec<&str> = report
        .predicted_first
        .iter()
        .filter(|row| !row.all_inputs_traced)
        .map(|row| row.id.as_str())
        .collect();
    assert_eq!(untraced, ["andromeda", "macie-xl-1", "macie-xl-2"]);

    // A flight outside the target is listed whichever part it is in, and none is dropped: a
    // report without one of the five does not hold together (ADR-328 §3).
    for row in &report.predicted_first {
        assert_eq!(
            summary.outliers.contains(&row.id),
            row.apogee_error_percent.abs() > summary.target_percent,
            "{}",
            row.id
        );
    }
    let mut dropped = report.clone();
    let worst = dropped
        .predicted_first
        .iter()
        .enumerate()
        .max_by(|a, b| {
            a.1.apogee_error_percent
                .abs()
                .total_cmp(&b.1.apogee_error_percent.abs())
        })
        .map(|(index, _)| index)
        .expect("five rows");
    dropped.predicted_first.remove(worst);
    dropped.summary = crate::real_flight::summarize(&dropped.flights, &dropped.predicted_first);
    let error = dropped
        .check_consistent(&dropped.to_markdown())
        .expect_err("a report that drops its worst flight");
    assert!(error.contains("not the 5 merged"), "{error}");
    assert!(
        dropped.summary.mean_absolute_apogee_error_percent
            < summary.mean_absolute_apogee_error_percent,
        "dropping the worst flight would flatter the mean, which is why it fails"
    );

    // A prediction moved off its merged number, with no revision, does not hold together
    // either, whichever way it moves: the mechanism the comparison must have (ADR-328 §1b). Nor
    // does a revised one moved off its revision's number. Every row is revised now, so each is held
    // to its revision; `held_to`'s own test holds an unrevised one to its merged number.
    for (index, row) in report.predicted_first.iter().enumerate() {
        assert!(REVISIONS.iter().any(|revision| revision.id == row.id));
        let says = "its revision says";
        for moved_m in [-1.0, 1.0] {
            let mut moved = report.clone();
            let row = &mut moved.predicted_first[index];
            let id = row.id.clone();
            row.hpr_apogee_m += moved_m;
            row.apogee_error_percent =
                100.0 * (row.hpr_apogee_m - row.log_apogee_m) / row.log_apogee_m;
            moved.summary = crate::real_flight::summarize(&moved.flights, &moved.predicted_first);
            let error = moved
                .check_consistent(&moved.to_markdown())
                .expect_err("a moved prediction");
            assert!(error.contains(&id) && error.contains(says), "{error}");
        }
    }

    // Two edits to a committed row that CI, with no log, could otherwise not see. An assumed
    // altimeter called a known one would move the known-barometric mean; a flight read from a
    // design file would lose the stored simulation shown beside it.
    let mut known = report.clone();
    known.predicted_first[0].altimeter = "barometric".to_owned();
    let error = check_listed(&known.predicted_first).expect_err("another altimeter");
    assert!(error.contains("altimeter"), "{error}");
    let mut unshown = report.clone();
    unshown.predicted_first[3].openrocket_stored = None;
    let error = check_listed(&unshown.predicted_first).expect_err("no stored simulation");
    assert!(error.contains("stored simulation"), "{error}");
    let mut shown = report.clone();
    shown.predicted_first[0].openrocket_stored =
        report.predicted_first[3].openrocket_stored.clone();
    let error = check_listed(&shown.predicted_first).expect_err("a stored simulation too many");
    assert!(error.contains("stored simulation"), "{error}");
}

#[test]
fn a_revised_prediction_gives_the_means_on_the_merged_ones_beside_todays() {
    // ADR-328 §1b's last clause: where any prediction was revised, the means are also given over
    // the predictions as first merged. Erebus 11's has been (ADR-362); this revises one more in
    // a copy of the committed report: Astra's flown apogee moved 100 m up, with a reason.
    // (Whether a revision may stand at all is `held_to`'s, tested in the predictions' module.)
    use crate::real_flight::{REPORT_JSON, RealFlightReport, summarize};
    let text = std::fs::read_to_string(root().join(REPORT_JSON)).expect("the report is committed");
    let mut report: RealFlightReport = serde_json::from_str(&text).expect("the report reads");
    let same = crate::report::same_but_for_platform_rounding;
    let before = report.summary.mean_apogee_error_percent;
    let before_on_merged = report
        .summary
        .on_merged_predictions
        .as_ref()
        .expect("Erebus 11's revision gives the means on the merged predictions")
        .mean_apogee_error_percent;

    let astra = &mut report.predicted_first[0];
    assert_eq!(astra.id, "astra");
    astra.hpr_apogee_m += 100.0;
    astra.apogee_error_percent =
        100.0 * (astra.hpr_apogee_m - astra.log_apogee_m) / astra.log_apogee_m;
    astra.revised_because = Some("an invented reason".to_owned());
    let (merged_m, todays_m) = (astra.merged_apogee_m, astra.hpr_apogee_m);
    let (merged_error, todays_error) = (
        astra.merged_apogee_error_percent,
        astra.apogee_error_percent,
    );
    // Astra flies 18.7 m below its merged prediction today (its revision, ADR-491 and ADR-494).
    assert!((todays_m - merged_m - 81.3).abs() < 0.1);

    let summary = summarize(&report.flights, &report.predicted_first);
    let seven = report.flights.iter().map(|row| row.apogee_error_percent);
    let todays: Vec<f64> = seven
        .clone()
        .chain(
            report
                .predicted_first
                .iter()
                .map(|row| row.apogee_error_percent),
        )
        .collect();
    let merged: Vec<f64> = seven
        .chain(
            report
                .predicted_first
                .iter()
                .map(|row| row.merged_apogee_error_percent),
        )
        .collect();
    let mean = |errors: &[f64]| errors.iter().sum::<f64>() / errors.len() as f64;
    let mean_absolute =
        |errors: &[f64]| errors.iter().map(|error| error.abs()).sum::<f64>() / errors.len() as f64;

    // The headline means are today's: they move with the revised number.
    assert_eq!(summary.flights, 12);
    assert!(same(summary.mean_apogee_error_percent, mean(&todays)));
    assert!(same(
        summary.mean_absolute_apogee_error_percent,
        mean_absolute(&todays)
    ));
    assert!(summary.mean_apogee_error_percent > before + 0.2);
    // Beside them, the means on the predictions as first merged: the revised flight counts there
    // with its merged prediction's error, the others unchanged.
    let on_merged = summary
        .on_merged_predictions
        .as_ref()
        .expect("a revision gives the means on the merged predictions");
    assert_eq!(on_merged.flights, 12);
    assert!(same(on_merged.mean_apogee_error_percent, mean(&merged)));
    assert!(same(
        on_merged.mean_absolute_apogee_error_percent,
        mean_absolute(&merged)
    ));
    assert!((on_merged.mean_apogee_error_percent - before_on_merged).abs() < 0.01);

    // The page says so, and keeps both numbers and both errors on the flight's row.
    report.summary = summary;
    let page = report.to_markdown();
    assert!(!page.contains("No merged prediction has been revised"));
    assert!(page.contains(&format!(
        "On the predictions as first merged, each revised one put back: mean absolute apogee \
         error {:.2}%, with its sign {:.2}%.",
        mean_absolute(&merged),
        mean(&merged)
    )));
    assert!(page.contains(&format!(
        "| {merged_m:.1} | {todays_m:.1} | {todays_error:+.2}% | {merged_error:+.2}% |"
    )));
    assert!(page.contains("Revised, because an invented reason."));
}

/// Holds the flight `id`, one whose prediction was merged first, to its one place in the compared
/// reports: since the errors (M2.3d2) the real-flights report has it once among its flights
/// predicted first, where its merged prediction is held, and never among the flights compared as
/// soon as they were flown; the two reports of the climb hold none of them.
fn compared_only_as_predicted_first(id: &str) {
    let read = |name: &str| {
        std::fs::read_to_string(root().join("validation/reports").join(name))
            .unwrap_or_else(|error| panic!("{name}: {error}"))
    };
    let real: serde_json::Value =
        serde_json::from_str(&read("real-flights.json")).expect("the report reads");
    let ids = |list: &str| -> Vec<&str> {
        real[list]
            .as_array()
            .unwrap_or_else(|| panic!("real-flights.json has no `{list}`"))
            .iter()
            .filter_map(|row| row["id"].as_str())
            .collect()
    };
    assert!(
        !ids("flights").contains(&id),
        "real-flights.json holds {id} among the flights compared first"
    );
    assert_eq!(
        ids("predicted_first")
            .iter()
            .filter(|listed| **listed == id)
            .count(),
        1,
        "real-flights.json holds {id} once among the flights predicted first"
    );
    for name in ["flight-residuals.json", "from-boost.json"] {
        assert!(
            !read(name).contains(&format!("\"{id}\"")),
            "{name} holds {id}"
        );
    }
}

/// The committed predictions' file, as text.
fn committed_predictions_text() -> String {
    std::fs::read_to_string(root().join(crate::public_predictions::PREDICTIONS_JSON))
        .expect("the predictions are committed")
        .replace("\r\n", "\n")
}

/// The committed predictions, read.
fn committed_predictions() -> (crate::public_predictions::PredictionsReport, String) {
    let page = std::fs::read_to_string(root().join(crate::public_predictions::PREDICTIONS_MD))
        .expect("the page is committed")
        .replace("\r\n", "\n");
    (
        serde_json::from_str(&committed_predictions_text()).expect("the predictions read"),
        page,
    )
}

/// The key in `text`, a JSON document, that names an error, a measured value or a difference, if
/// one does: the words no predictions file may hold.
fn key_for_an_error(text: &str) -> Option<String> {
    let json: serde_json::Value = serde_json::from_str(text).ok()?;
    let mut stack = vec![&json];
    while let Some(value) = stack.pop() {
        match value {
            serde_json::Value::Object(map) => {
                for (key, value) in map {
                    let lower = key.to_lowercase();
                    let named = [
                        "error",
                        "measured",
                        "log_apogee",
                        "residual",
                        "rms",
                        "miss",
                        "delta",
                        "diff",
                        "actual",
                        "observed",
                        "logged",
                    ]
                    .iter()
                    .any(|word| lower.contains(word));
                    if named {
                        return Some(key.clone());
                    }
                    stack.push(value);
                }
            }
            serde_json::Value::Array(items) => stack.extend(items),
            _ => {}
        }
    }
    None
}

#[test]
fn public_predictions_are_the_listed_flights_and_hold_no_error() {
    // M2.3d3 (ADR-328 §1a, ADR-334): each new public flight's inputs, sources, apogee rule and
    // predicted apogee are committed before its log is compared (the Macie XL two, read from a
    // design file, are held by `design_file_predictions_fly_the_pinned_file_as_saved`). The thrust files, logs and
    // weather are not in CI (they live under `refs/`), so this holds the committed predictions to
    // the code's list and to themselves; `cargo xtask public-predictions --check` flies them
    // again where the files are.
    use crate::public_predictions::{CONVERSION_RECORD, NEW_FLIGHTS, TRACED_RULE};
    use crate::real_flight::{FLIGHTS, MASS_FIXTURE, ROCKETPY};
    let (report, page) = committed_predictions();
    report
        .check_consistent(&page)
        .expect("the predictions hold together");
    assert_eq!(report.traced_rule, TRACED_RULE);
    let ids: Vec<&str> = report.flights.iter().map(|row| row.id.as_str()).collect();
    let listed: Vec<&str> = NEW_FLIGHTS.iter().map(|flight| flight.id).collect();
    assert_eq!(ids, listed, "every listed flight is predicted, in order");

    // The conversion the report names is the committed record's.
    let record: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(root().join(CONVERSION_RECORD)).expect("the record is committed"),
    )
    .expect("the record reads");
    let weather = &report.weather_conversion;
    assert_eq!(
        (
            weather.record.as_str(),
            weather.source.as_str(),
            weather.source_sha256.as_str(),
            weather.converted.as_str(),
            weather.converted_sha256.as_str(),
            weather.conversion.as_str(),
        ),
        (
            CONVERSION_RECORD,
            record["source"]["path"].as_str().unwrap(),
            record["source"]["sha256"].as_str().unwrap(),
            record["converted"]["path"].as_str().unwrap(),
            record["converted"]["sha256"].as_str().unwrap(),
            record["conversion"].as_str().unwrap(),
        ),
        "rerun `cargo xtask public-predictions`"
    );
    // The record is of a conversion that was checked: every field value and every flight's
    // reading compared, the three flights' hours among the file's.
    assert_eq!(record["checks"]["field_values_identical"], 4 * 40 * 37 * 25);
    let read_hours: Vec<&str> = record["rocketpy_readings"]
        .as_array()
        .unwrap()
        .iter()
        .map(|reading| reading["utc"].as_str().unwrap())
        .collect();
    // And it keeps RocketPy's levels at each, which a prediction's air is held to where the
    // files are (`levels_are_rocketpys`).
    for reading in record["rocketpy_readings"].as_array().unwrap() {
        assert_eq!(reading["levels_identical"], 37, "{}", reading["id"]);
        assert_eq!(
            reading["levels"].as_array().map(Vec::len),
            Some(37),
            "{}",
            reading["id"]
        );
        assert!(
            reading["earth_radius_m"]
                .as_f64()
                .is_some_and(|r| r > 6.3e6)
        );
    }

    for (row, flight) in report.flights.iter().zip(&NEW_FLIGHTS) {
        // The words the predictions carry are the ones the code flies with now.
        let (year, month, day, hour) = flight.utc;
        let hour_utc = format!("{year:04}-{month:02}-{day:02}T{hour:02}:00Z");
        assert_eq!(
            (
                row.title.as_str(),
                row.design.as_str(),
                row.source.as_str(),
                row.motor.as_str(),
                row.motor_source.as_str(),
                row.mass_source.as_str(),
                row.weather_time_utc.as_str(),
                row.reference_rule.as_str(),
                row.altimeter.as_str(),
                row.altimeter_evidence.as_str(),
                row.note.as_str(),
            ),
            (
                flight.title,
                flight.design,
                flight.source,
                flight.motor,
                flight.motor_source,
                flight.mass_source,
                hour_utc.as_str(),
                flight.reference.rule,
                flight.reference.altimeter.kind(),
                flight.reference.altimeter.evidence(),
                flight.note,
            ),
            "{}: rerun `cargo xtask public-predictions`",
            row.id
        );
        assert_eq!(
            (row.latitude_deg, row.longitude_deg, row.elevation_m),
            flight.site,
            "{}",
            row.id
        );
        assert_eq!(
            (
                row.rail_length_m,
                row.rail_inclination_deg,
                row.rail_heading_deg
            ),
            flight.rail,
            "{}",
            row.id
        );
        assert_eq!(row.untraced, flight.untraced, "{}", row.id);
        assert_eq!(
            row.inputs_sha256,
            sha256_hex(format!("{flight:?}").as_bytes()),
            "{}: its inputs changed; rerun `cargo xtask public-predictions`",
            row.id
        );
        assert!(
            read_hours.contains(&hour_utc.as_str()),
            "{}: the conversion was not checked at {hour_utc}",
            row.id
        );
        // The committed files it read are the ones in the checkout.
        let design = format!("validation/designs/{}.json", flight.design);
        for committed in [design.as_str(), MASS_FIXTURE] {
            let file = row
                .files
                .iter()
                .find(|file| file.path == committed)
                .unwrap_or_else(|| panic!("{}: {committed} is not recorded", row.id));
            let bytes = std::fs::read(root().join(committed)).expect("committed");
            assert_eq!(
                file.sha256,
                sha256_hex(&bytes),
                "{}: {committed} changed; rerun `cargo xtask public-predictions`",
                row.id
            );
        }
        // It flew the committed conversion, and its log is pinned by its bytes alone.
        let flown = row
            .files
            .iter()
            .find(|file| file.path == weather.converted)
            .unwrap_or_else(|| panic!("{}: no weather file", row.id));
        assert_eq!(flown.sha256, weather.converted_sha256, "{}", row.id);
        let log = format!("{ROCKETPY}/data/rockets/{}", flight.reference.log);
        assert_eq!(row.reference_log, log, "{}", row.id);
        let logs: Vec<_> = row.files.iter().filter(|file| file.path == log).collect();
        assert_eq!(logs.len(), 1, "{}", row.id);
        assert_eq!(logs[0].sha256, row.reference_log_sha256, "{}", row.id);
        // The catalog curve is beside the flight that names one, and is the smaller impulse here.
        assert_eq!(
            row.catalog_curve.is_some(),
            flight.catalog_curve.is_some(),
            "{}",
            row.id
        );
        // No error has been computed: the flight is in no compared list yet. M2.3d2 replaces
        // this with its check that each prediction here is printed beside its error.
        assert!(
            FLIGHTS.iter().all(|compared| compared.id != flight.id),
            "{}: compared with its log; its merged prediction must be printed beside its error \
             (ADR-328 §1b)",
            row.id
        );
    }
    let andromeda = &report.flights[1];
    let catalog = andromeda.catalog_curve.as_ref().expect("Andromeda's");
    // The catalog flight is the committed design's own motor, at the counted flight's mass.
    let designation = catalog.motor.rsplit(' ').next().unwrap();
    let design = std::fs::read_to_string(
        root().join(format!("validation/designs/{}.json", andromeda.design)),
    )
    .unwrap();
    assert!(
        design.contains(&format!("\"{designation}\"")),
        "the design doesn't carry {designation}"
    );
    assert_eq!(catalog.liftoff_mass_kg, andromeda.liftoff_mass_kg);
    assert!(catalog.total_impulse_ns < andromeda.total_impulse_ns);
    assert!(catalog.predicted_apogee_m < andromeda.predicted_apogee_m);
    assert!(!andromeda.all_inputs_traced);
    assert!(report.flights[0].all_inputs_traced && report.flights[2].all_inputs_traced);

    // Neither the data nor the page has a place for a measured apogee or an error. The committed
    // file is the report's own writing, byte for byte, so it holds no key the report's types
    // don't have; and no key it does hold, read from the file itself, names an error.
    let text = committed_predictions_text();
    assert_eq!(
        text,
        serde_json::to_string_pretty(&report).unwrap() + "\n",
        "the committed predictions are not what the report writes: a key it has no field for, \
         or a hand edit; rerun `cargo xtask public-predictions`"
    );
    assert_eq!(key_for_an_error(&text), None, "the predictions hold it");
    assert!(!page.contains('%'), "the page states a percentage");
    // Nor does the module read a log as numbers: it names none of the functions that do, the
    // compared flights' own among them.
    let source = include_str!("public_predictions.rs");
    for reader in [
        "parse_log",
        "compare_traces",
        "read_rows",
        "highest(",
        "real_flight::fly",
        "real_flight::run",
        "::fly(",
        " fly(",
        " fly,",
        "{fly",
        "hpr_flightdata",
        ".lines()",
    ] {
        assert!(!source.contains(reader), "the predictions call `{reader}`");
    }
    // And each is compared only as a flight predicted first.
    for flight in &NEW_FLIGHTS {
        compared_only_as_predicted_first(flight.id);
    }
}

#[test]
fn a_prediction_that_changes_or_stops_holding_fails() {
    // The checks above can fail: a flipped tag, a page that is not the data's, a height that is
    // not one, and, where the files are, a prediction or a source that differs from the merged
    // one.
    let (report, page) = committed_predictions();
    let altered = |change: &dyn Fn(&mut crate::public_predictions::PredictionsReport)| {
        let mut altered = report.clone();
        change(&mut altered);
        altered
    };
    let flipped = altered(&|report| report.flights[0].all_inputs_traced = false);
    assert!(
        flipped
            .check_consistent(&flipped.to_markdown())
            .unwrap_err()
            .contains("traced tag")
    );
    let nan = altered(&|report| report.flights[2].predicted_apogee_m = f64::NAN);
    assert!(
        nan.check_consistent(&nan.to_markdown())
            .unwrap_err()
            .contains("predicted apogee")
    );
    let light = altered(&|report| report.flights[1].liftoff_mass_kg = 20.0);
    assert!(
        light
            .check_consistent(&light.to_markdown())
            .unwrap_err()
            .contains("no heavier")
    );
    // A prediction moved from the number first merged, however it got into the file: the writer
    // checks the same thing before it writes, so it refuses a flown one that moved too.
    // Astra's is revised, so it is held to its revision's number, and so is the second design-file
    // flight's.
    let moved = altered(&|report| report.flights[0].predicted_apogee_m += 0.5);
    let error = moved.check_consistent(&moved.to_markdown()).unwrap_err();
    assert!(
        error.contains("astra") && error.contains("its revision says 3018.4 m"),
        "{error}"
    );
    let id = report.design_file_flights[1].id.clone();
    let revised_m = crate::public_predictions::REVISIONS
        .iter()
        .find(|revision| revision.id == id)
        .expect("its revision")
        .apogee_m;
    let second = altered(&|report| report.design_file_flights[1].predicted_apogee_m += 0.5);
    let error = second.check_consistent(&second.to_markdown()).unwrap_err();
    assert!(
        error.contains(&id) && error.contains(&format!("its revision says {revised_m} m")),
        "{error}"
    );
    // Erebus 11 is held to its revision's height (ADR-362, then the tip-off default), not the
    // one first merged.
    let lower = altered(&|report| report.flights[2].predicted_height_apogee_m -= 0.2);
    assert!(
        lower
            .check_consistent(&lower.to_markdown())
            .unwrap_err()
            .contains("its revision says 2833.5 m"),
        "{}",
        lower.check_consistent(&lower.to_markdown()).unwrap_err()
    );
    let recurved = altered(&|report| {
        report.flights[1]
            .catalog_curve
            .as_mut()
            .unwrap()
            .predicted_apogee_m += 0.2;
    });
    // Andromeda's catalog curve is revised with its counted flight, so it is held to the
    // revision's number too.
    let error = recurved
        .check_consistent(&recurved.to_markdown())
        .unwrap_err();
    assert!(
        error.contains("catalog curve's apogee") && error.contains("its revision says 3049.5 m"),
        "{error}"
    );
    let uncurved = altered(&|report| report.flights[1].catalog_curve = None);
    assert!(
        uncurved
            .check_consistent(&uncurved.to_markdown())
            .unwrap_err()
            .contains("catalog curve")
    );
    let renamed = altered(&|report| report.flights[0].id = "astra-2".to_owned());
    assert!(
        renamed
            .check_consistent(&renamed.to_markdown())
            .unwrap_err()
            .contains("no merged prediction")
    );
    // A page that is not the data's.
    let retitled = altered(&|report| report.flights[0].title.push('!'));
    assert!(
        retitled
            .check_consistent(&page)
            .unwrap_err()
            .contains("rendering"),
        "a page with the old title passes"
    );
    // A key for an error or a measured value in the file itself, which reading it into the
    // report's types would drop without a word.
    let text = committed_predictions_text();
    assert_eq!(key_for_an_error(&text), None);
    for key in [
        "measured_apogee_m",
        "apogee_error_percent",
        "delta_m",
        "observed_m",
    ] {
        let edited = text.replacen(
            "\"predicted_apogee_m\"",
            &format!("\"{key}\": 1.0,\n      \"predicted_apogee_m\""),
            1,
        );
        assert_ne!(edited, text);
        assert_eq!(key_for_an_error(&edited).as_deref(), Some(key));
        // It still reads as a report, which is why the file's own text is what is checked.
        let read: crate::public_predictions::PredictionsReport =
            serde_json::from_str(&edited).unwrap();
        assert_ne!(serde_json::to_string_pretty(&read).unwrap() + "\n", edited);
    }
    // Against a flight flown now: half a meter of apogee, a catalog apogee, a reworded source.
    assert_eq!(report.reproduces(&report), Ok(()));
    let error = report.reproduces(&moved).unwrap_err();
    assert!(
        error.contains("astra") && error.contains("revised"),
        "{error}"
    );
    let catalog = altered(&|report| {
        report.flights[1]
            .catalog_curve
            .as_mut()
            .unwrap()
            .predicted_apogee_m *= 1.0001;
    });
    assert!(
        report
            .reproduces(&catalog)
            .unwrap_err()
            .contains("catalog curve's apogee")
    );
    let reworded = altered(&|report| report.flights[2].reference_rule.push('!'));
    assert!(
        report
            .reproduces(&reworded)
            .unwrap_err()
            .contains("erebus-11")
    );
    let rehashed = altered(&|report| report.flights[0].reference_log_sha256 = "0".repeat(64));
    assert!(report.reproduces(&rehashed).is_err());
    let fewer = altered(&|report| {
        report.flights.pop();
    });
    // The count is of all five predictions: the EuRoC 2022 three and the Macie XL two.
    assert!(
        report
            .reproduces(&fewer)
            .unwrap_err()
            .contains("5 flights committed, 4 flown")
    );
}

#[test]
fn design_file_predictions_fly_the_pinned_file_as_saved() {
    // M2.3d5 (ADR-328 §1a, ADR-337): the two Macie XL flights' inputs, sources, apogee rules and
    // predicted apogees, each flown from the design file in its pinned repository as OpenRocket
    // saved it, and with them all five predictions. The design file and the logs are not in CI
    // (they live under `refs/`), so this holds the committed rows to the code's list, to the
    // lock's pin and to the digest table; `cargo xtask public-predictions --check` flies them
    // again where the files are.
    use crate::public_predictions::{
        DESIGN_FILE_FLIGHTS, DESIGN_FILE_TRACED_RULE, MERGED, NEW_FLIGHTS, ROCKETRY_FILES,
    };
    use crate::real_flight::FLIGHTS;
    let (report, page) = committed_predictions();
    report
        .check_consistent(&page)
        .expect("the predictions hold together");
    assert_eq!(report.design_file_traced_rule, DESIGN_FILE_TRACED_RULE);
    let ids: Vec<&str> = report
        .design_file_flights
        .iter()
        .map(|row| row.id.as_str())
        .collect();
    let listed: Vec<&str> = DESIGN_FILE_FLIGHTS.iter().map(|flight| flight.id).collect();
    assert_eq!(ids, listed, "every listed flight is predicted, in order");
    assert_eq!(ids, ["macie-xl-1", "macie-xl-2"]);

    // All five predictions are here, each held to a merged number, in the order they merged.
    let all: Vec<&str> = NEW_FLIGHTS
        .iter()
        .map(|flight| flight.id)
        .chain(listed.iter().copied())
        .collect();
    let merged: Vec<&str> = MERGED.iter().map(|merged| merged.id).collect();
    assert_eq!(all, merged);
    assert_eq!(merged.len(), 5);
    assert_eq!(
        report.flights.len() + report.design_file_flights.len(),
        5,
        "five predictions are committed"
    );
    for merged in &MERGED {
        assert!(
            merged.apogee_m > 0.0 && merged.height_apogee_m > 0.0,
            "{}",
            merged.id
        );
    }

    // The repository is the one the lock pins, at the lock's commit, outside `refs/research`
    // (unpinned) and the `.ork` survey's corpus.
    let lock: toml::Value = toml::from_str(
        &std::fs::read_to_string(root().join("validation/refs.lock.toml"))
            .expect("the lock is committed"),
    )
    .expect("the lock reads");
    let pinned: Vec<&toml::Value> = lock["git"]
        .as_array()
        .expect("the lock's repositories")
        .iter()
        .filter(|entry| entry["name"].as_str() == Some(ROCKETRY_FILES.name))
        .collect();
    assert_eq!(pinned.len(), 1, "{} is pinned once", ROCKETRY_FILES.name);
    assert_eq!(
        (
            pinned[0]["url"].as_str(),
            pinned[0]["commit"].as_str(),
            pinned[0]["dest"].as_str(),
            pinned[0]["license"].as_str(),
        ),
        (
            Some(ROCKETRY_FILES.url),
            Some(ROCKETRY_FILES.commit),
            Some(ROCKETRY_FILES.dest),
            Some(ROCKETRY_FILES.license),
        )
    );
    assert_eq!(ROCKETRY_FILES.commit.len(), 40);
    assert!(ROCKETRY_FILES.dest.starts_with("refs/public-flights/"));

    // The table that says which bundled file holds OpenRocket's curve for a digest.
    let table: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(root().join("crates/hpr-motor/data/openrocket-curves.json"))
            .expect("the table is committed"),
    )
    .expect("the table reads");
    let bound = table["match_bound"].as_f64().expect("the table's bound");

    for (row, flight) in report.design_file_flights.iter().zip(&DESIGN_FILE_FLIGHTS) {
        // The words the prediction carries are the ones the code flies with now.
        assert_eq!(
            (
                row.title.as_str(),
                row.simulation.as_str(),
                row.source.as_str(),
                row.motor.as_str(),
                row.motor_source.as_str(),
                row.mass_source.as_str(),
                row.conditions_source.as_str(),
                row.reference_rule.as_str(),
                row.altimeter.as_str(),
                row.altimeter_evidence.as_str(),
                row.note.as_str(),
            ),
            (
                flight.title,
                flight.simulation,
                flight.source,
                flight.motor,
                flight.motor_source,
                flight.mass_source,
                flight.conditions_source,
                flight.reference.rule,
                flight.reference.altimeter.kind(),
                flight.reference.altimeter.evidence(),
                flight.note,
            ),
            "{}: rerun `cargo xtask public-predictions`",
            row.id
        );
        assert_eq!(row.untraced, flight.untraced, "{}", row.id);
        assert_eq!(
            row.inputs_sha256,
            sha256_hex(format!("{flight:?}").as_bytes()),
            "{}: its inputs changed; rerun `cargo xtask public-predictions`",
            row.id
        );
        // It was read from the pinned repository, the design and the log each once, by hash.
        assert_eq!(flight.repository, ROCKETRY_FILES);
        assert_eq!(
            (
                row.repository.as_str(),
                row.repository_commit.as_str(),
                row.repository_license.as_str(),
            ),
            (
                ROCKETRY_FILES.url,
                ROCKETRY_FILES.commit,
                ROCKETRY_FILES.license
            ),
            "{}",
            row.id
        );
        let design = format!("{}/{}", ROCKETRY_FILES.dest, flight.design);
        let log = format!("{}/{}", ROCKETRY_FILES.dest, flight.reference.log);
        assert_eq!(
            (row.design_file.as_str(), row.reference_log.as_str()),
            (design.as_str(), log.as_str()),
            "{}",
            row.id
        );
        for (path, sha256) in [
            (&design, &row.design_file_sha256),
            (&log, &row.reference_log_sha256),
        ] {
            let read: Vec<_> = row.files.iter().filter(|file| &file.path == path).collect();
            assert_eq!(read.len(), 1, "{}: {path}", row.id);
            assert_eq!(&read[0].sha256, sha256, "{}: {path}", row.id);
        }
        assert_eq!(row.files.len(), 2, "{}: it read another file", row.id);
        assert_ne!(row.design_file_sha256, row.reference_log_sha256);

        // The stored simulation's conditions, as the file saves them: the site, a vertical 1 m
        // rod, a steady 2 m/s wind from the east, the standard atmosphere.
        assert_eq!(
            (row.latitude_deg, row.longitude_deg, row.elevation_m),
            (28.61, -80.6, 0.0),
            "{}",
            row.id
        );
        assert_eq!(
            (
                row.rail_length_m,
                row.rail_inclination_deg,
                row.wind_speed_m_s
            ),
            (1.0, 90.0, 2.0),
            "{}",
            row.id
        );
        assert!((row.wind_from_deg - 90.0).abs() < 1e-9, "{}", row.id);
        assert!(row.atmosphere.contains("1976 US Standard Atmosphere"));

        // The curve flown is the bundled file the table gives for the design's digest, a file
        // whose thrust is OpenRocket's for that digest to within the table's bound.
        assert_eq!(
            hpr_motor::openrocket_curves::files_for(&row.motor_digest),
            [row.curve_file.as_str()],
            "{}: rerun `cargo xtask ork-curves`",
            row.id
        );
        let entry = table["files"]
            .as_array()
            .expect("the table's files")
            .iter()
            .find(|entry| entry["digest"].as_str() == Some(row.motor_digest.as_str()))
            .unwrap_or_else(|| panic!("{}: its digest is not in the table", row.id));
        assert_eq!(entry["simfile_id"].as_str(), Some(row.curve_file.as_str()));
        assert!(
            entry["largest_difference"]
                .as_f64()
                .is_some_and(|difference| difference < bound),
            "{}: {entry}",
            row.id
        );
        assert!(
            entry["motor"]
                .as_str()
                .is_some_and(|named| named.ends_with(flight.motor.split_once(' ').unwrap().1)),
            "{}: {entry}",
            row.id
        );

        // Neither flight's inputs are all traced, and the tag on the curve is the reader's own
        // warning, which the row carries.
        assert!(!row.all_inputs_traced, "{}", row.id);
        assert_eq!(row.untraced.len(), 3, "{}", row.id);
        assert!(
            row.reader_warnings
                .iter()
                .any(|warning| warning.contains("ThrustCurve.org")),
            "{}: no warning on its curve: {:?}",
            row.id,
            row.reader_warnings
        );
        // OpenRocket's stored run is kept as a number of its own; nothing is taken from it.
        assert!(row.openrocket_stored_apogee_m > 0.0);

        // No error has been computed: the flight is in no compared list yet.
        assert!(
            FLIGHTS.iter().all(|compared| compared.id != flight.id),
            "{}: compared with its log; its merged prediction must be printed beside its error \
             (ADR-328 §1b)",
            row.id
        );
    }
    // The two flights fly one design file on two motors, each paired with its own log.
    let [first, second] = report.design_file_flights.as_slice() else {
        panic!("two design-file flights");
    };
    assert_eq!(first.design_file_sha256, second.design_file_sha256);
    assert_ne!(first.reference_log_sha256, second.reference_log_sha256);
    assert_ne!(first.configuration, second.configuration);
    assert_ne!(first.curve_file, second.curve_file);
    assert_ne!(first.simulation, second.simulation);

    // And each is compared only as a flight predicted first.
    for flight in &DESIGN_FILE_FLIGHTS {
        compared_only_as_predicted_first(flight.id);
    }
}

#[test]
fn a_design_file_prediction_that_changes_or_stops_holding_fails() {
    // The checks on the design-file rows can fail too: a flipped tag, a moved apogee, a row
    // dropped or out of order, and, where the files are, a changed file, condition or number.
    type Report = crate::public_predictions::PredictionsReport;
    let (report, _) = committed_predictions();
    let altered = |change: &dyn Fn(&mut Report)| {
        let mut altered = report.clone();
        change(&mut altered);
        altered
    };
    let fails = |report: &Report| report.check_consistent(&report.to_markdown()).unwrap_err();

    let flipped = altered(&|report| report.design_file_flights[0].all_inputs_traced = true);
    assert!(fails(&flipped).contains("traced tag"));
    let moved = altered(&|report| report.design_file_flights[0].predicted_apogee_m += 0.5);
    let error = fails(&moved);
    assert!(
        error.contains("macie-xl-1") && error.contains("its revision says 700.2 m"),
        "{error}"
    );
    let lower = altered(&|report| report.design_file_flights[1].predicted_height_apogee_m -= 0.2);
    assert!(fails(&lower).contains("its revision says 687.6 m"));
    let nan = altered(&|report| report.design_file_flights[1].predicted_apogee_m = f64::NAN);
    assert!(fails(&nan).contains("predicted apogee"));
    let light = altered(&|report| report.design_file_flights[0].liftoff_mass_kg = 3.0);
    assert!(fails(&light).contains("no heavier"));
    let unhashed = altered(&|report| report.design_file_flights[0].design_file_sha256.clear());
    assert!(fails(&unhashed).contains("design file has no SHA-256"));
    let unlogged = altered(&|report| report.design_file_flights[1].reference_log_sha256.clear());
    assert!(fails(&unlogged).contains("log has no SHA-256"));
    let renamed = altered(&|report| report.design_file_flights[0].id = "macie-xl-3".to_owned());
    assert!(fails(&renamed).contains("no merged prediction"));
    // Four of the five, or the five out of the order they merged in.
    let dropped = altered(&|report| {
        report.design_file_flights.pop();
    });
    assert!(fails(&dropped).contains("not the 5 merged predictions"));
    let swapped = altered(&|report| report.design_file_flights.swap(0, 1));
    assert!(fails(&swapped).contains("in their order"));
    // A page that is not the data's.
    let retitled = altered(&|report| report.design_file_flights[1].title.push('!'));
    assert!(
        retitled
            .check_consistent(&report.to_markdown())
            .unwrap_err()
            .contains("rendering")
    );

    // Against a flight flown now.
    assert_eq!(report.reproduces(&report), Ok(()));
    let error = report.reproduces(&moved).unwrap_err();
    assert!(
        error.contains("macie-xl-1") && error.contains("revised"),
        "{error}"
    );
    let heavier = altered(&|report| report.design_file_flights[1].liftoff_mass_kg *= 1.0001);
    assert!(
        report
            .reproduces(&heavier)
            .unwrap_err()
            .contains("liftoff mass")
    );
    for change in [
        (&|report: &mut Report| report.design_file_flights[0].design_file_sha256 = "0".repeat(64))
            as &dyn Fn(&mut Report),
        &|report| report.design_file_flights[0].reference_log_sha256 = "0".repeat(64),
        &|report| report.design_file_flights[0].wind_speed_m_s = 0.0,
        &|report| report.design_file_flights[0].curve_file.push('0'),
        &|report| report.design_file_flights[1].openrocket_stored_apogee_m += 1.0,
        &|report| report.design_file_flights[1].reader_warnings.clear(),
        &|report| report.design_file_flights[1].reference_rule.push('!'),
        &|report| report.design_file_traced_rule.push('!'),
        &|report| {
            report.design_file_flights.pop();
        },
    ] {
        assert!(report.reproduces(&altered(change)).is_err());
    }
}

/// An invented design with one stored simulation, for [`stored_launch`]'s refusals: a cone, a
/// tube, three fins and a 38 mm mount. `motor` is the mount's `<motor>` elements, `conditions`
/// the stored simulation's, and `rest` what follows it inside `<simulations>`.
///
/// [`stored_launch`]: crate::public_predictions::stored_launch
fn invented_design(motor: &str, conditions: &str, results: &str, rest: &str) -> String {
    format!(
        r#"<?xml version='1.0' encoding='utf-8'?>
<openrocket version="1.10" creator="hpr-sim test"><rocket><name>Invented</name>
<id>00000000-0000-4000-8000-0000000000a0</id>
<motorconfiguration configid="{INVENTED_CONFIGURATION}" default="true">
<stage number="0" active="true"/></motorconfiguration>
<referencetype>maximum</referencetype><subcomponents><stage><name>Stage</name>
<id>00000000-0000-4000-8000-0000000000a1</id><subcomponents>
<nosecone><name>Nose</name><id>00000000-0000-4000-8000-0000000000a2</id><length>0.25</length>
<thickness>0.002</thickness><shape>conical</shape><aftradius>0.04</aftradius>
<material type="bulk" density="1000.0">Invented</material><finish>normal</finish></nosecone>
<bodytube><name>Tube</name><id>00000000-0000-4000-8000-0000000000a3</id><length>0.8</length>
<thickness>0.002</thickness><radius>0.04</radius>
<material type="bulk" density="1000.0">Invented</material><finish>normal</finish><subcomponents>
<innertube><name>Mount</name><id>00000000-0000-4000-8000-0000000000a4</id>
<axialoffset method="bottom">0.0</axialoffset><position type="bottom">0.0</position>
<length>0.3</length><outerradius>0.0205</outerradius><thickness>0.001</thickness>
<material type="bulk" density="1000.0">Invented</material>
<motormount><ignitionevent>automatic</ignitionevent><ignitiondelay>0.0</ignitiondelay>
<overhang>0.0</overhang>{motor}</motormount></innertube>
<trapezoidfinset><name>Fins</name><id>00000000-0000-4000-8000-0000000000a5</id>
<instancecount>3</instancecount><fincount>3</fincount>
<radiusoffset method="surface">0.0</radiusoffset><angleoffset method="relative">0.0</angleoffset>
<rotation>0.0</rotation><axialoffset method="bottom">0.0</axialoffset>
<position type="bottom">0.0</position><rootchord>0.15</rootchord><tipchord>0.07</tipchord>
<sweeplength>0.07</sweeplength><height>0.09</height><thickness>0.003</thickness>
<crosssection>square</crosssection><material type="bulk" density="1000.0">Invented</material>
<finish>normal</finish></trapezoidfinset></subcomponents></bodytube>
</subcomponents></stage></subcomponents></rocket>
<simulations><simulation status="uptodate"><name>Invented flight</name>
<simulator>RK4Simulator</simulator><calculator>BarrowmanCalculator</calculator>
<conditions>{conditions}</conditions>{results}</simulation>{rest}</simulations></openrocket>
"#
    )
}

/// The invented design's one motor configuration.
const INVENTED_CONFIGURATION: &str = "00000000-0000-4000-8000-0000000000af";

/// An AeroTech I284W as OpenRocket writes it in a mount, with `digest` as its `<digest>` element
/// (or nothing).
fn invented_motor(digest: &str) -> String {
    format!(
        "<motor configid=\"{INVENTED_CONFIGURATION}\"><type>reloadable</type>\
         <manufacturer>AeroTech</manufacturer><designation>I284W</designation>{digest}\
         <diameter>0.038</diameter><length>0.297</length><delay>0.0</delay></motor>"
    )
}

/// The `<digest>` OpenRocket's database gives its I284W, which the committed table knows.
const I284W_DIGEST: &str = "<digest>d9da87018adebbef9d8f3d8bfbc9c1e6</digest>";

/// The invented stored simulation's conditions, one element a line: a 1.5 m rod leaning 5° to
/// the east, a 3 m/s wind from the east, a site at 41.5° N 88.25° W and 210 m, standard air.
const INVENTED_CONDITIONS: [&str; 13] = [
    "<configid>00000000-0000-4000-8000-0000000000af</configid>",
    "<launchrodlength>1.5</launchrodlength>",
    "<launchintowind>false</launchintowind>",
    "<launchrodangle>5.0</launchrodangle>",
    "<launchroddirection>90.0</launchroddirection>",
    "<windaverage>3.0</windaverage>",
    "<windturbulence>0.1</windturbulence>",
    "<winddirection>1.5707963267948966</winddirection>",
    "<windmodeltype>Average</windmodeltype>",
    "<launchaltitude>210.0</launchaltitude>",
    "<launchlatitude>41.5</launchlatitude>",
    "<launchlongitude>-88.25</launchlongitude>",
    "<atmosphere model=\"isa\"/><timestep>0.05</timestep><maxtime>1200.0</maxtime>",
];

/// The invented stored simulation's results: OpenRocket's own apogee, 512.5 m.
const INVENTED_RESULTS: &str = "<flightdata maxaltitude=\"512.5\" maxvelocity=\"101.0\" \
     maxacceleration=\"90.0\" maxmach=\"0.3\" timetoapogee=\"10.5\" flighttime=\"80.0\" \
     groundhitvelocity=\"6.0\" launchrodvelocity=\"18.0\"/>";

/// What [`stored_launch`] says of an invented design: the launch it read, as text, or its
/// refusal.
///
/// [`stored_launch`]: crate::public_predictions::stored_launch
fn invented_launch(document: &str) -> Result<String, String> {
    let file = hpr_io::ork::read(document.as_bytes()).map_err(|error| error.to_string())?;
    let design = hpr_io::ork::design(&file.value);
    if design.value.is_reduced() {
        return Err(format!(
            "the invented design reads reduced: {:?}",
            design.warnings
        ));
    }
    crate::public_predictions::stored_launch(&design.value, "Invented flight", "invented.ork").map(
        |launch| {
            format!(
                "{} rod {} m {:.4} rad toward {:.4} rad; wind {} m/s from {:.4} rad; site {} N {} E \
                 {} m; OpenRocket {} m; {} digest {} file {}",
                launch.configuration_id,
                launch.rod_length_m,
                launch.rod_angle_rad,
                launch.rod_direction_rad,
                launch.wind_speed_m_s,
                launch.wind_from_rad,
                launch.latitude_deg,
                launch.longitude_deg,
                launch.elevation_m,
                launch.openrocket_stored_apogee_m,
                launch.motor.designation,
                launch.motor_digest,
                launch.simfile_id
            )
        },
    )
}

#[test]
fn a_stored_simulation_is_read_whole_or_refused() {
    // M2.3d5 (ADR-337 §2, §3): a design-file prediction flies what its stored simulation
    // states, and chooses nothing for it. On an invented design, the launch is read as stated;
    // then each thing the simulation could leave out, or state differently, is refused by name.
    let whole = INVENTED_CONDITIONS.concat();
    let motor = invented_motor(I284W_DIGEST);
    let read = invented_launch(&invented_design(&motor, &whole, INVENTED_RESULTS, ""));
    assert_eq!(
        read.as_deref(),
        Ok(
            "00000000-0000-4000-8000-0000000000af rod 1.5 m 0.0873 rad toward 1.5708 rad; wind 3 \
             m/s from 1.5708 rad; site 41.5 N -88.25 E 210 m; OpenRocket 512.5 m; I284W digest \
             d9da87018adebbef9d8f3d8bfbc9c1e6 file 5f4294d20002e9000000003b"
        )
    );

    // Each condition left out, one at a time.
    for (element, refusal) in [
        ("<configid>", "states no motor configuration"),
        ("<launchrodlength>", "states no rod length"),
        ("<launchrodangle>", "states no rod angle"),
        ("<launchroddirection>", "states no rod direction"),
        ("<windaverage>", "states no wind speed"),
        ("<winddirection>", "states no wind direction"),
        ("<launchaltitude>", "states no launch altitude"),
        ("<launchlatitude>", "states no latitude"),
        ("<launchlongitude>", "states no longitude"),
        ("<atmosphere", "was not run in the standard atmosphere"),
        ("<windmodeltype>", "was not run in an average wind"),
    ] {
        let kept: Vec<&str> = INVENTED_CONDITIONS
            .iter()
            .copied()
            .filter(|line| !line.starts_with(element))
            .collect();
        assert_eq!(kept.len(), INVENTED_CONDITIONS.len() - 1, "{element}");
        let refused = invented_launch(&invented_design(
            &motor,
            &kept.concat(),
            INVENTED_RESULTS,
            "",
        ))
        .expect_err(element);
        assert!(refused.contains(refusal), "{element}: {refused}");
        assert!(
            refused.contains("`Invented flight`"),
            "{element}: {refused}"
        );
    }

    // Conditions stated, but not the ones a prediction here flies; no result.
    let swapped = |from: &str, to: &str| {
        assert!(whole.contains(from), "{from}");
        whole.replace(from, to)
    };
    for (conditions, results, refusal) in [
        (
            swapped(
                "<atmosphere model=\"isa\"/>",
                "<atmosphere model=\"extendedisa\"><basetemperature>300.0</basetemperature>\
                 <basepressure>100000.0</basepressure></atmosphere>",
            ),
            INVENTED_RESULTS,
            "was not run in the standard atmosphere",
        ),
        (
            swapped("Average", "MultiLevel"),
            INVENTED_RESULTS,
            "was not run in an average wind",
        ),
        (
            swapped(
                INVENTED_CONFIGURATION,
                "00000000-0000-4000-8000-0000000000ae",
            ),
            INVENTED_RESULTS,
            "invented.ork has no motor configuration `00000000-0000-4000-8000-0000000000ae`",
        ),
        (
            whole.clone(),
            "",
            "states no apogee of OpenRocket's own run",
        ),
    ] {
        let refused =
            invented_launch(&invented_design(&motor, &conditions, results, "")).expect_err(refusal);
        assert!(refused.contains(refusal), "{refusal}: {refused}");
    }

    // No conditions at all.
    let stated = format!("<conditions>{whole}</conditions>");
    let document = invented_design(&motor, &whole, INVENTED_RESULTS, "");
    assert_eq!(document.matches(&stated).count(), 1);
    let bare = invented_launch(&document.replace(&stated, ""));
    assert_eq!(
        bare.as_ref().map_err(String::as_str).map(String::as_str),
        Err("the stored simulation `Invented flight` states no launch conditions")
    );

    // The simulation's name: none of it, or two.
    let missing = invented_launch(
        &invented_design(&motor, &whole, INVENTED_RESULTS, "").replace(
            "<name>Invented flight</name>",
            "<name>Another flight</name>",
        ),
    );
    assert_eq!(
        missing.as_ref().map_err(String::as_str).map(String::as_str),
        Err("invented.ork holds 0 simulations named `Invented flight`")
    );
    let twin = format!(
        "<simulation status=\"uptodate\"><name>Invented flight</name>\
         <conditions>{whole}</conditions>{INVENTED_RESULTS}</simulation>"
    );
    let twice = invented_launch(&invented_design(&motor, &whole, INVENTED_RESULTS, &twin));
    assert_eq!(
        twice.as_ref().map_err(String::as_str).map(String::as_str),
        Err("invented.ork holds 2 simulations named `Invented flight`")
    );
}

/// An invented design-file flight, read from `invented/` under a temporary root.
const INVENTED_FLIGHT: crate::public_predictions::DesignFileFlight =
    crate::public_predictions::DesignFileFlight {
        id: "invented",
        title: "Invented",
        repository: crate::public_predictions::PinnedRepository {
            name: "invented",
            url: "https://example.invalid/invented.git",
            commit: "0000000000000000000000000000000000000000",
            dest: "invented",
            license: "MIT",
        },
        design: "invented.ork",
        simulation: "Invented flight",
        source: "an invented design",
        motor: "AeroTech I284W",
        motor_source: "the invented design's stored simulation",
        mass_source: "the invented design's parts",
        conditions_source: "the invented design's stored simulation",
        reference: crate::public_predictions::Reference {
            log: "invented.log",
            rule: "none: no flight was flown",
            altimeter: crate::real_flight::Altimeter::Barometric("invented"),
        },
        untraced: &["everything: the design is invented"],
        note: "",
    };

/// A temporary root holding `document` as [`INVENTED_FLIGHT`]'s design and `log` as its log.
fn invented_checkout(document: &str, log: &[u8]) -> tempfile::TempDir {
    let root = tempfile::tempdir().expect("a temporary directory");
    let dest = root.path().join(INVENTED_FLIGHT.repository.dest);
    std::fs::create_dir_all(&dest).expect("the checkout's directory");
    std::fs::write(dest.join(INVENTED_FLIGHT.design), document).expect("the design");
    std::fs::write(dest.join(INVENTED_FLIGHT.reference.log), log).expect("the log");
    root
}

#[test]
fn a_design_file_flight_flies_what_its_stored_simulation_states() {
    // ADR-337 §2: CI holds neither the pinned design nor its logs, so this flies an invented
    // design from a temporary checkout, whole: the row carries the stored simulation's site,
    // rod and wind, the file the digest names, both files' SHA-256, and a flight that the rod's
    // lean lowers.
    use crate::public_predictions::predict_design_file;
    use crate::real_flight::sha256_hex;
    let whole = INVENTED_CONDITIONS.concat();
    let motor = invented_motor(I284W_DIGEST);
    let document = invented_design(&motor, &whole, INVENTED_RESULTS, "");
    let log = b"not a log: a prediction hashes these bytes and reads nothing in them\n";
    let root = invented_checkout(&document, log);
    let row = predict_design_file(root.path(), &INVENTED_FLIGHT).expect("the invented flight");

    assert_eq!(row.design_file, "invented/invented.ork");
    assert_eq!(row.design_file_sha256, sha256_hex(document.as_bytes()));
    assert_eq!(row.reference_log, "invented/invented.log");
    assert_eq!(row.reference_log_sha256, sha256_hex(log));
    let read: Vec<&str> = row.files.iter().map(|file| file.path.as_str()).collect();
    assert_eq!(read, ["invented/invented.ork", "invented/invented.log"]);
    assert_eq!(row.simulation, "Invented flight");
    assert_eq!(row.configuration, INVENTED_CONFIGURATION);
    assert_eq!(row.motor_digest, "d9da87018adebbef9d8f3d8bfbc9c1e6");
    assert_eq!(row.curve_file, "5f4294d20002e9000000003b");
    assert_eq!(
        (row.latitude_deg, row.longitude_deg, row.elevation_m),
        (41.5, -88.25, 210.0)
    );
    assert_eq!(row.rail_length_m, 1.5);
    // The rod leans 5° from the vertical toward the east: 85° above the horizon, heading 90°.
    assert!((row.rail_inclination_deg - 85.0).abs() < 1e-9, "{row:?}");
    assert!((row.rail_heading_deg - 90.0).abs() < 1e-9, "{row:?}");
    assert_eq!(row.wind_speed_m_s, 3.0);
    assert!((row.wind_from_deg - 90.0).abs() < 1e-9, "{row:?}");
    assert_eq!(row.openrocket_stored_apogee_m, 512.5);
    assert_eq!(row.altimeter, "barometric");
    assert!(!row.all_inputs_traced);
    // The reader's two warnings on this motor's curve file are kept with the row: its own case
    // length, 1 mm short of the catalog's (#2067), and its 1% check.
    assert_eq!(row.reader_warnings.len(), 2, "{:?}", row.reader_warnings);
    assert!(
        row.reader_warnings[0].contains(
            "I284W: its curve file 5f4294d20002e9000000003b gives the case as 297 mm long, and \
             HPR Sim's motor catalog as 298 mm"
        ) && row.reader_warnings[0].contains("(issue #2067)"),
        "{:?}",
        row.reader_warnings
    );
    assert!(
        row.reader_warnings[1]
            .contains("I284W's curve file 5f4294d20002e9000000003b is more than 1% from"),
        "{:?}",
        row.reader_warnings
    );
    // The I284W's impulse, on the file its digest names; a rocket heavier with its motor in.
    assert!((row.total_impulse_ns - 599.5).abs() < 0.05, "{row:?}");
    assert!(row.liftoff_mass_kg > row.mass_without_motor_kg && row.mass_without_motor_kg > 0.0);
    // In the standard atmosphere a barometric altimeter reads the climb in geopotential
    // meters, from the stored site's 210 m: r z / (r + z), with r = 6,356,766 m (U.S. Standard
    // Atmosphere 1976). Read from sea level instead, it would sit 0.08 m higher.
    assert!(row.predicted_height_apogee_m > 100.0, "{row:?}");
    let geopotential = |z_m: f64| 6_356_766.0 * z_m / (6_356_766.0 + z_m);
    let reading_m = geopotential(210.0 + row.predicted_height_apogee_m) - geopotential(210.0);
    assert!(
        (row.predicted_apogee_m - reading_m).abs() < 0.01,
        "{} m read, {reading_m} m expected",
        row.predicted_apogee_m
    );

    // The same design from a vertical rod in still air climbs higher: the stored rod and wind
    // are what is flown.
    let still = whole
        .replace("<launchrodangle>5.0<", "<launchrodangle>0.0<")
        .replace("<windaverage>3.0<", "<windaverage>0.0<");
    assert_ne!(still, whole);
    let root = invented_checkout(&invented_design(&motor, &still, INVENTED_RESULTS, ""), log);
    let upright = predict_design_file(root.path(), &INVENTED_FLIGHT).expect("the upright flight");
    assert!((upright.rail_inclination_deg - 90.0).abs() < 1e-9);
    assert!(
        upright.predicted_height_apogee_m > row.predicted_height_apogee_m,
        "{} m upright, {} m leaning",
        upright.predicted_height_apogee_m,
        row.predicted_height_apogee_m
    );

    // The stored wind is from the east, the way the rod leans, so the rocket leaves the rod
    // leaning into the wind and weathercocks further over. The same rod with the wind from the
    // west leans downwind and weathercocks back toward the vertical, so it climbs higher. A wind
    // or a rod flown the other way round swaps the two.
    let from_west = whole.replace(
        "<winddirection>1.5707963267948966<",
        "<winddirection>4.71238898038469<",
    );
    assert_ne!(from_west, whole);
    let root = invented_checkout(
        &invented_design(&motor, &from_west, INVENTED_RESULTS, ""),
        log,
    );
    let downwind = predict_design_file(root.path(), &INVENTED_FLIGHT).expect("the downwind lean");
    assert!((downwind.wind_from_deg - 270.0).abs() < 1e-9);
    assert!(
        downwind.predicted_height_apogee_m > row.predicted_height_apogee_m + 0.5,
        "{} m leaning downwind, {} m leaning into the wind",
        downwind.predicted_height_apogee_m,
        row.predicted_height_apogee_m
    );

    // Another configuration's motor draws its own warning from the reader, which a flight of
    // this configuration leaves out.
    let other = "00000000-0000-4000-8000-0000000000ad";
    let two_motors = format!(
        "{motor}<motor configid=\"{other}\"><type>reloadable</type>\
         <manufacturer>Cesaroni Technology</manufacturer><designation>601I350-16A</designation>\
         <digest>84414906dddfb169c96ef1f7cf8d0ff7</digest><diameter>0.038</diameter>\
         <length>0.36</length><delay>0.0</delay></motor>"
    );
    let two_configurations = invented_design(&two_motors, &whole, INVENTED_RESULTS, "").replace(
        "</motorconfiguration>",
        &format!(
            "</motorconfiguration><motorconfiguration configid=\"{other}\">\
             <stage number=\"0\" active=\"true\"/></motorconfiguration>"
        ),
    );
    assert_eq!(
        two_configurations.matches("<motorconfiguration ").count(),
        2
    );
    let file = hpr_io::ork::read(two_configurations.as_bytes()).expect("the two configurations");
    let design = hpr_io::ork::design(&file.value);
    assert!(
        design
            .warnings
            .iter()
            .any(|warning| warning.message.contains("601I350-16A")),
        "the reader warns on the other motor: {:?}",
        design.warnings
    );
    let root = invented_checkout(&two_configurations, log);
    let one_of_two = predict_design_file(root.path(), &INVENTED_FLIGHT).expect("one of two");
    assert_eq!(one_of_two.reader_warnings, row.reader_warnings);
    assert_eq!(one_of_two.predicted_apogee_m, row.predicted_apogee_m);

    // A missing log, a stored simulation that is refused, and a part HPR Sim doesn't read each
    // stop the flight.
    let root = invented_checkout(&document, log);
    std::fs::remove_file(root.path().join("invented/invented.log")).expect("removing the log");
    assert!(predict_design_file(root.path(), &INVENTED_FLIGHT).is_err());
    let root = invented_checkout(
        &invented_design(&invented_motor(""), &whole, INVENTED_RESULTS, ""),
        log,
    );
    let refused = predict_design_file(root.path(), &INVENTED_FLIGHT).expect_err("no digest");
    assert!(
        refused
            .to_string()
            .contains("I284W is not flown on a bundled curve named by a digest"),
        "{refused}"
    );
    assert_eq!(document.matches("<trapezoidfinset>").count(), 1);
    let unread = document.replace(
        "<trapezoidfinset>",
        "<gizmo><name>Gizmo</name><mass>0.1</mass></gizmo><trapezoidfinset>",
    );
    let root = invented_checkout(&unread, log);
    let reduced = predict_design_file(root.path(), &INVENTED_FLIGHT).expect_err("an unread part");
    assert!(
        reduced
            .to_string()
            .contains("holds a part HPR Sim doesn't read, so it is not flown as saved"),
        "{reduced}"
    );
}

#[test]
fn a_stored_simulation_flies_one_motor_on_the_curve_its_digest_names() {
    // ADR-337 §3: the curve is the bundled file the motor's digest names in the committed
    // table, the one OpenRocket flew. A motor with no digest, a digest the table doesn't know,
    // a second motor, a booster, or no motor at all is refused: a prediction here flies one
    // motor from the pad on the curve OpenRocket flew, or nothing.
    let whole = INVENTED_CONDITIONS.concat();
    let launch =
        |motor: &str| invented_launch(&invented_design(motor, &whole, INVENTED_RESULTS, ""));
    assert_eq!(
        launch(&invented_motor(""))
            .as_ref()
            .map_err(String::as_str)
            .map(String::as_str),
        Err("I284W is not flown on a bundled curve named by a digest")
    );
    // A well-formed digest of no curve: the reader falls back to the catalog's default file,
    // which the table does not name for it.
    let unknown = launch(&invented_motor(
        "<digest>00000000000000000000000000000000</digest>",
    ))
    .expect_err("a digest the table doesn't know");
    assert!(
        unknown.starts_with("I284W: the bundled curve file ")
            && unknown.ends_with(
                " is not the one the design's digest 00000000000000000000000000000000 names"
            ),
        "{unknown}"
    );
    // The table knows this digest, but as another motor's: an I284W's bundled file is not it.
    let anothers = launch(&invented_motor(
        "<digest>84414906dddfb169c96ef1f7cf8d0ff7</digest>",
    ))
    .expect_err("another motor's digest");
    assert!(
        anothers.ends_with(
            " is not the one the design's digest 84414906dddfb169c96ef1f7cf8d0ff7 names"
        ),
        "{anothers}"
    );
    let none = launch("").expect_err("no motor");
    assert_eq!(
        none,
        "the configuration of `Invented flight` is not flown: it holds no motor"
    );
    // A second mount with its own motor, lit with the first.
    let second = format!(
        "<innertube><name>Second mount</name><id>00000000-0000-4000-8000-0000000000a6</id>\
         <axialoffset method=\"bottom\">0.0</axialoffset><position type=\"bottom\">0.0</position>\
         <length>0.3</length><outerradius>0.0205</outerradius><thickness>0.001</thickness>\
         <material type=\"bulk\" density=\"1000.0\">Invented</material>\
         <motormount><ignitionevent>automatic</ignitionevent><ignitiondelay>0.0</ignitiondelay>\
         <overhang>0.0</overhang>{}</motormount></innertube><trapezoidfinset>",
        invented_motor(I284W_DIGEST)
    );
    let document = invented_design(&invented_motor(I284W_DIGEST), &whole, INVENTED_RESULTS, "");
    assert_eq!(document.matches("<trapezoidfinset>").count(), 1);
    let two = invented_launch(&document.replace("<trapezoidfinset>", &second));
    assert_eq!(
        two.as_ref().map_err(String::as_str).map(String::as_str),
        Err("the configuration of `Invented flight` flies 2 motors, not one")
    );
    // A booster under it, its motor the only one: a flight that stages.
    let booster = format!(
        "</stage><stage><name>Booster</name><id>00000000-0000-4000-8000-0000000000a7</id>\
         <separationevent>burnout</separationevent><separationdelay>0.0</separationdelay>\
         <subcomponents><bodytube><name>Booster tube</name>\
         <id>00000000-0000-4000-8000-0000000000a8</id><length>0.4</length>\
         <thickness>0.002</thickness><radius>0.04</radius>\
         <material type=\"bulk\" density=\"1000.0\">Invented</material><finish>normal</finish>\
         <motormount><ignitionevent>automatic</ignitionevent><ignitiondelay>0.0</ignitiondelay>\
         <overhang>0.0</overhang>{}</motormount></bodytube></subcomponents></stage>\
         </subcomponents></rocket>",
        invented_motor(I284W_DIGEST)
    );
    let one_stage = invented_design("", &whole, INVENTED_RESULTS, "");
    assert_eq!(
        one_stage
            .matches("</stage></subcomponents></rocket>")
            .count(),
        1
    );
    assert_eq!(
        one_stage
            .matches("<stage number=\"0\" active=\"true\"/>")
            .count(),
        1
    );
    let two_stages = one_stage
        .replace("</stage></subcomponents></rocket>", &booster)
        .replace(
            "<stage number=\"0\" active=\"true\"/>",
            "<stage number=\"0\" active=\"true\"/><stage number=\"1\" active=\"true\"/>",
        );
    let staged = invented_launch(&two_stages);
    assert_eq!(
        staged.as_ref().map_err(String::as_str).map(String::as_str),
        Err("the configuration of `Invented flight` stages, which no prediction here expects")
    );
}

#[test]
fn a_real_flight_explanation_that_stops_holding_fails() {
    // An explanation is a claim checked against the row's numbers: "drag" says the flight on the
    // example's own drag is within the target, so a row where it isn't fails the check.
    use crate::real_flight::{FlightRow, REPORT_JSON, RealFlightReport, summarize};
    let text = std::fs::read_to_string(root().join(REPORT_JSON)).expect("the report is committed");
    let fails_with = |kind: &str, change: &dyn Fn(&mut FlightRow), expected: &str| {
        let mut report: RealFlightReport = serde_json::from_str(&text).expect("the report reads");
        let row = report
            .flights
            .iter_mut()
            .find(|row| row.explanation_kind == kind)
            .unwrap_or_else(|| panic!("a flight explained by {kind:?}"));
        change(row);
        report.summary = summarize(&report.flights, &report.predicted_first);
        let page = report.to_markdown();
        let error = report.check_consistent(&page).unwrap_err();
        assert!(error.contains(expected), "{kind}: {error}");
    };
    fails_with(
        "drag",
        &|row| {
            row.example_drag_apogee_m = 1.07 * row.log_apogee_m;
            row.example_drag_apogee_error_percent =
                100.0 * (row.example_drag_apogee_m - row.log_apogee_m) / row.log_apogee_m;
        },
        "doesn't hold",
    );
    // "thrust" says the flight on the thrust file as recorded is within the target, and the one on
    // the example's drag is not.
    fails_with(
        "thrust",
        &|row| {
            let flown = row
                .recorded_thrust
                .as_mut()
                .expect("a recorded-thrust flight");
            flown.apogee_m = 1.07 * row.log_apogee_m;
            flown.apogee_error_percent =
                100.0 * (flown.apogee_m - row.log_apogee_m) / row.log_apogee_m;
        },
        "doesn't hold",
    );
    fails_with("thrust", &|row| row.recorded_thrust = None, "doesn't hold");
    // Drag would explain it as well, so it names no single candidate.
    fails_with(
        "thrust",
        &|row| {
            row.example_drag_apogee_m = row.log_apogee_m;
            row.example_drag_apogee_error_percent = 0.0;
        },
        "doesn't hold",
    );
    // "drag" fails where the recorded thrust would explain it as well.
    fails_with(
        "drag",
        &|row| {
            row.recorded_thrust = Some(crate::real_flight::RecordedThrust {
                impulse_ns: row.total_impulse_ns,
                apogee_m: row.log_apogee_m,
                apogee_error_percent: 0.0,
            });
        },
        "doesn't hold",
    );
    // A kind the check doesn't know fails rather than passing.
    fails_with(
        "drag",
        &|row| row.explanation_kind = "weather".to_owned(),
        "no explanation is called",
    );
    // A percentage that isn't its meters' fails, whatever the summary says.
    fails_with(
        "drag",
        &|row| row.apogee_error_percent = 1.0,
        "its meters give",
    );
    // And a flight within the target that carries an explanation fails.
    fails_with(
        "",
        &|row| {
            row.explanation = "no reason".to_owned();
            row.explanation_kind = "drag".to_owned();
        },
        "within the target",
    );
    // And a flight outside the target with no explanation fails too.
    let mut report: RealFlightReport = serde_json::from_str(&text).expect("the report reads");
    let row = report
        .flights
        .iter_mut()
        .find(|row| !row.explanation.is_empty())
        .expect("an outlier");
    row.explanation.clear();
    row.explanation_kind.clear();
    let page = report.to_markdown();
    let error = report.check_consistent(&page).unwrap_err();
    assert!(error.contains("no explanation"), "{error}");
}

/// OpenRocket 24.12 keeps the whole base's drag while a motor burns (ADR-097): on every example
/// design's flight of one data branch (nothing separating), its base-drag column over
/// Niskanen's whole-base coefficient (eq. 3.94) is the same while a motor burns as while none
/// does, to 1e-12. Taking the motors' cross-section off the base would drop that ratio by about
/// `motor_area_fraction` while they all burn: at least 5% of the reference area on every flight
/// compared and over 90% on one. One of them burns motors in pods. On every flight, the base
/// column is what OpenRocket flies: the drag coefficient is the sum of its friction, pressure
/// and base columns to 1e-12 while a motor burns. hpr keeps the whole base too (ADR-491).
#[test]
fn openrocket_keeps_the_whole_base_drag_under_power() {
    let record: serde_json::Value = serde_json::from_str(include_str!(
        "../../../validation/fixtures/ork/openrocket-base-drag.json"
    ))
    .expect("the committed record is JSON");
    assert_eq!(record["openrocket"], "24.12");
    assert_eq!(
        record["jar_sha256"],
        "4959b72f52f5f607941e9722abbb7b7f0c4a38ebbbf84204a329db9f31c4f897"
    );
    for (name, bytes) in [
        (
            "base_drag.py",
            include_bytes!("../../../validation/oracles/openrocket/base_drag.py").as_slice(),
        ),
        (
            "flights.py",
            include_bytes!("../../../validation/oracles/openrocket/flights.py").as_slice(),
        ),
        (
            "events.py",
            include_bytes!("../../../validation/oracles/openrocket/events.py").as_slice(),
        ),
    ] {
        assert_eq!(
            record["inputs_sha256"][name],
            sha256_hex(bytes).as_str(),
            "{name} changed since the record was written: rerun it"
        );
    }
    let number = |value: &serde_json::Value| value.as_f64().expect("a number");
    let mut compared = 0;
    let mut largest_fraction: f64 = 0.0;
    let mut smallest_fraction = f64::INFINITY;
    let mut pods = 0;
    for flight in record["flights"].as_array().expect("flights") {
        assert!(flight["refused"].is_null(), "{flight}");
        if flight["burning"]["rows"] != 0 {
            assert!(number(&flight["sum_residual"]) <= 1e-12, "{flight}");
        }
        let (burning, coasting) = (&flight["burning"], &flight["coasting"]);
        if flight["branches"] != 1 || burning["rows"] == 0 || coasting["rows"] == 0 {
            continue;
        }
        let whole = number(&coasting["min"]);
        for value in [&burning["min"], &burning["max"], &coasting["max"]] {
            assert!(
                (number(value) - whole).abs() <= 1e-12 * whole,
                "{} {}: {value} against {whole}",
                flight["file"],
                flight["configuration"]
            );
        }
        compared += 1;
        let fraction = number(&flight["motor_area_fraction"]);
        largest_fraction = largest_fraction.max(fraction);
        smallest_fraction = smallest_fraction.min(fraction);
        if number(&flight["pod_motors"]) > 0.0 {
            pods += 1;
        }
    }
    assert_eq!(
        compared, 42,
        "the example flights of one branch with both kinds of row"
    );
    assert!(largest_fraction > 0.9, "{largest_fraction}");
    assert!(smallest_fraction > 0.05, "{smallest_fraction}");
    assert_eq!(
        pods, 1,
        "the flight of one branch that burns motors in pods"
    );
}

#[test]
fn excused_cases_stay_in_the_census_statistics_against_both_references() {
    // Loft lesson L82. Loft let a design whose two references were 60% apart off as "no single
    // target", and known issues excused its two largest misses, so none of them counted in its
    // error statistics. In hpr an explanation or a named cause is written beside a miss, never in
    // place of it:
    //
    // - every number a report compares is a census row, with the report's own difference, and a
    //   scored one is never withheld: the OpenRocket flights with written causes (ADR-073) and the
    //   real flights with written explanations among them;
    // - every group's spread and bar counts are over all its compared rows, the misses with them;
    // - a rocket with two references counts against each. For the harness's rockets that is
    //   RocketPy's flight and the team's altimeter log (the real flights), which disagree.
    use crate::census::{Census, Group, Reports, Standing};
    use crate::real_flight::{REPORT_JSON, RealFlightReport};
    let read = |name: &str| {
        let path = root().join("validation/reports").join(name);
        std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{path:?}: {error}"))
    };
    let harness: Report = serde_json::from_str(&read("latest.json")).expect("the harness report");
    let real: RealFlightReport = serde_json::from_str(
        &std::fs::read_to_string(root().join(REPORT_JSON)).expect("the real-flight report"),
    )
    .expect("the real-flight report reads");
    let examples: serde_json::Value =
        serde_json::from_str(&read("openrocket-flights.json")).expect("the examples' report");
    let library: serde_json::Value =
        serde_json::from_str(&read("openrocket-library-flights.json")).expect("the library's");
    let census = Census::take(Reports {
        harness: &harness,
        real_flights: &real,
        openrocket_examples: &examples,
        openrocket_library: &library,
    })
    .expect("the committed reports make a census");
    let row = |group: Group, case: &str, metric: &str| {
        census
            .rows
            .iter()
            .find(|row| row.group == group && row.case == case && row.metric == metric)
            .unwrap_or_else(|| panic!("{group:?} {case} {metric} is not in the census"))
    };

    // Every compared number is a row, with the report's own difference, and never withheld; a
    // per-cent one keeps its per cent, which the spreads below are taken over.
    let held = |group: Group, case: &str, metric: &str, value: f64| {
        let found = row(group, case, metric);
        let close = |got: f64| (got - value).abs() <= 1e-12 * value.abs().max(1.0);
        assert!(
            close(found.difference),
            "{case} {metric}: {} against the report's {value}",
            found.difference
        );
        assert_ne!(found.standing, Standing::Withheld, "{case} {metric}");
        let in_percent = matches!(
            metric,
            "apogee" | "max_speed" | "launch_mass" | "rod_clearance_mass" | "climb"
        );
        match found.percent {
            Some(percent) => assert!(in_percent && close(percent), "{case} {metric}: {percent}"),
            None => assert!(!in_percent, "{case} {metric} has lost its per cent"),
        }
        found
    };
    for comparison in &harness.comparisons {
        let group = crate::census::harness_group(&comparison.case).expect("a harness case");
        let found = row(group, &comparison.case, &comparison.metric);
        let case = &comparison.case;
        assert_eq!(found.difference, comparison.difference, "{case}");
        assert_eq!(
            found.percent,
            comparison.relative.map(|relative| 100.0 * relative),
            "{case} {}",
            comparison.metric
        );
        let standing = match comparison.verdict {
            Verdict::Pass => Standing::Pass,
            Verdict::Fail => Standing::Fail,
            Verdict::NotScored => Standing::NotScored,
            Verdict::WithinTarget => Standing::WithinTarget,
            Verdict::OutsideTarget => Standing::OutsideTarget,
        };
        assert_eq!(found.standing, standing, "{case} {}", comparison.metric);
    }
    let number = |value: &serde_json::Value| value.as_f64().expect("a number");
    let percent = |hpr: &serde_json::Value, openrocket: &serde_json::Value| {
        100.0 * (number(hpr) - number(openrocket)) / number(openrocket)
    };
    let mut caused = 0;
    for flight in examples["flights"]
        .as_array()
        .expect("the examples' flights")
    {
        let case = format!(
            "{} / {}",
            flight["design"].as_str().expect("a design"),
            flight["configuration"].as_str().expect("a configuration")
        );
        let group = Group::OpenRocketExamples;
        for (key, metric, field) in [
            ("apogee_m", "apogee", "relative_percent"),
            ("max_speed_m_s", "max_speed", "relative_percent"),
            ("rod_clearance_margin_cal", "margin", "difference"),
        ] {
            let entry = &flight["metrics"][key];
            if entry["outcome"]["outcome"] != "scored" {
                continue;
            }
            let found = held(group, &case, metric, number(&entry[field]));
            if metric == "apogee" && flight["apogee_with_the_causes_removed"].is_object() {
                caused += usize::from(found.standing == Standing::OverBar);
            }
        }
        if flight["aborted"] == true {
            continue;
        }
        let (launch, at) = (&flight["launch_mass_kg"], &flight["at_rod_clearance"]);
        let (ours, theirs) = (&at["hpr"], &at["openrocket"]);
        held(
            group,
            &case,
            "launch_mass",
            percent(&launch["hpr"], &launch["openrocket"]),
        );
        held(
            group,
            &case,
            "rod_clearance_mass",
            percent(&ours["mass_kg"], &theirs["mass_kg"]),
        );
        let cg = (number(&ours["cg_from_nose_m"]) - number(&theirs["cg_from_nose_m"]))
            / number(&theirs["reference_length_m"]);
        held(group, &case, "rod_clearance_cg", cg);
    }
    assert!(
        caused > 0,
        "no OpenRocket miss with a written cause to hold"
    );
    for flight in library["flights"]
        .as_array()
        .expect("the library's flights")
    {
        let case = flight["flight"].as_str().expect("an id");
        let group = Group::OpenRocketLibrary;
        for (metric, field, outcome) in [
            ("apogee", "apogee_percent", "apogee_outcome"),
            ("max_speed", "max_speed_percent", "max_speed_outcome"),
            ("margin", "margin_cal", "margin_outcome"),
        ] {
            if flight[outcome] == "scored" {
                held(group, case, metric, number(&flight[field]));
            }
        }
        if flight["aborted"] == true {
            continue;
        }
        for (metric, field) in [
            ("launch_mass", "launch_mass_percent"),
            ("rod_clearance_mass", "rod_clearance_mass_percent"),
            ("rod_clearance_cg", "rod_clearance_cg_cal"),
        ] {
            held(group, case, metric, number(&flight[field]));
        }
    }
    let mut explained = 0;
    for flight in &real.flights {
        let found = held(
            Group::FlightLogs,
            &flight.id,
            "apogee",
            flight.apogee_error_percent,
        );
        held(
            Group::FlightLogs,
            &flight.id,
            "climb",
            flight.trace_rms_percent,
        );
        if !flight.explanation.is_empty() {
            assert_eq!(found.standing, Standing::OverBar, "{}", flight.id);
            explained += 1;
        }
    }
    assert!(explained > 0, "no explained flight to hold");

    // Every group's statistics are over all its compared rows, the misses with them.
    let summaries = census.summaries();
    let mut misses_counted = 0;
    for summary in &summaries {
        let rows: Vec<_> = census
            .rows
            .iter()
            .filter(|row| row.group == summary.group)
            .collect();
        let apogees: Vec<f64> = rows
            .iter()
            .filter(|row| matches!(row.metric.as_str(), "apogee" | "apogee_agl_m"))
            .filter_map(|row| row.percent)
            .collect();
        match summary.apogee_percent {
            None => assert!(apogees.is_empty(), "{:?}: {apogees:?}", summary.group),
            Some(spread) => {
                assert_eq!(spread.count, apogees.len(), "{:?}", summary.group);
                let largest = apogees.iter().copied().fold(f64::NEG_INFINITY, f64::max);
                let least = apogees.iter().copied().fold(f64::INFINITY, f64::min);
                #[allow(clippy::cast_precision_loss, reason = "a count of rows")]
                let mean = apogees.iter().map(|p| p.abs()).sum::<f64>() / apogees.len() as f64;
                assert_eq!(spread.max, largest, "{:?}", summary.group);
                assert_eq!(spread.min, least, "{:?}", summary.group);
                assert!(
                    (spread.mean_absolute - mean).abs() <= 1e-12 * mean,
                    "{:?}: {} against {mean}",
                    summary.group,
                    spread.mean_absolute
                );
            }
        }
        let judged: std::collections::BTreeSet<&str> = rows
            .iter()
            .filter(|row| matches!(row.standing, Standing::WithinBar | Standing::OverBar))
            .map(|row| row.metric.as_str())
            .collect();
        assert_eq!(summary.bars.len(), judged.len(), "{:?}", summary.group);
        for metric in judged {
            let bar = summary
                .bars
                .iter()
                .find(|bar| bar.metric == metric)
                .unwrap_or_else(|| panic!("{:?}: no bar counts {metric}", summary.group));
            let rows: Vec<_> = rows.iter().filter(|row| row.metric == metric).collect();
            let over = rows
                .iter()
                .filter(|row| row.standing == Standing::OverBar)
                .count();
            let within = rows
                .iter()
                .filter(|row| row.standing == Standing::WithinBar)
                .count();
            assert_eq!(
                (bar.within, bar.compared),
                (within, within + over),
                "{:?} {metric}",
                summary.group
            );
            misses_counted += over;
        }
    }
    assert!(misses_counted > 0, "no miss is in the committed reports");

    // A rocket with both references counts against each: its log and RocketPy's flights of it.
    let cases = cases();
    let mut both = Vec::new();
    for flight in &real.flights {
        for case in cases
            .iter()
            .filter(|case| case.flight.design() == flight.design)
        {
            let group = crate::census::harness_group(&case.id).expect("a harness case");
            if group == Group::Descent {
                continue;
            }
            let rocketpy = row(group, &case.id, "apogee_agl_m");
            assert!(rocketpy.percent.is_some(), "{}", case.id);
            let reference = harness
                .comparisons
                .iter()
                .find(|row| row.case == case.id && row.metric == "apogee_agl_m")
                .map(|row| row.reference)
                .expect("the harness compared its apogee");
            let apart = (reference - flight.log_apogee_m).abs() / flight.log_apogee_m;
            both.push((flight, case.id.as_str(), apart));
        }
    }
    // Two references more than 5% apart on a flight whose miss is explained: Loft's case, counted.
    assert!(
        both.iter()
            .any(|(flight, _, apart)| !flight.explanation.is_empty() && *apart > 0.05),
        "no explained flight has a second reference more than 5% from its log"
    );
}

/// A metric's point written before the move to US spelling, `centre_of_dry_mass`, reads as the same
/// point.
#[test]
fn a_point_with_the_old_uk_name_reads_the_same() {
    use crate::flight_metrics::Point;
    assert_eq!(
        serde_json::to_string(&Point::CenterOfDryMass).unwrap(),
        "\"center_of_dry_mass\""
    );
    assert_eq!(
        serde_json::from_str::<Point>("\"centre_of_dry_mass\"").unwrap(),
        Point::CenterOfDryMass
    );
}

/// The `*mach*` keys anywhere in a committed report, sorted.
fn mach_keys(report: &serde_json::Value) -> Vec<String> {
    let mut keys = Vec::new();
    let mut stack = vec![report];
    while let Some(value) = stack.pop() {
        match value {
            serde_json::Value::Object(map) => {
                for (key, value) in map {
                    if key.contains("mach") && !keys.contains(key) {
                        keys.push(key.clone());
                    }
                    stack.push(value);
                }
            }
            serde_json::Value::Array(items) => stack.extend(items),
            _ => {}
        }
    }
    keys.sort();
    keys
}

#[test]
fn the_validated_range_is_the_fastest_public_reference() {
    // ADR-143 §1 (i), ADR-179: the beyond-the-validated-range flag starts past the fastest
    // public whole flight compared with an independent reference, gated or not, read from the
    // committed reports. OpenRocket's own top Mach number on its examples and probes (runs it
    // finished), and RocketPy's on the cases. The real flights' report holds hpr's top Mach
    // number only, the logs giving none, and the other public reports none at all; a report that
    // gains one fails here until this reads it, and so does a new report. The private library's
    // report never counts, and the census only restates the cases' differences, as the scoreboard
    // (M0.10) restates other reports' aggregates. The private
    // collection's logged flights (M2.3c1) never count either, and publish no Mach number. The
    // guide rocket's center of pressure (M0.7a3) is hpr's aerodynamics alone at Mach numbers it
    // picks, with no reference and no flight, so it never counts; nor do its flutter numbers
    // (M0.7a4), hpr's own flights of it with no reference, nor its drag (M0.7a5), hpr's model
    // alone. Nor does the flight-log survey (M7.1a), which reads logs and compares nothing, nor
    // the synthetic flights' census (M7.2a), hpr's own flights with no reference.
    let reports = root().join("validation/reports");
    let read = |name: &str| -> serde_json::Value {
        serde_json::from_str(&std::fs::read_to_string(reports.join(name)).unwrap()).unwrap()
    };
    let known = [
        "openrocket-flights.json",
        "latest.json",
        "real-flights.json",
        "openrocket-export-flights.json",
        "ork-cli-flights.json",
        "openrocket-library-flights.json",
        "census.json",
        "fixture-flights.json",
        "scoreboard.json",
        "guide-rocket-cp.json",
        "guide-rocket-flutter.json",
        "guide-rocket-drag.json",
        "log-import.json",
        "synthetic-flights.json",
        // Clock offsets between two logs: no Mach number in it.
        "two-logs.json",
        // Residuals against the flights `real-flights.json` already holds: no Mach number in it.
        "flight-residuals.json",
        // The fit's intervals on synthetic flights, counted by parameter: no Mach number in it.
        "fit-intervals.json",
        // Public flights predicted before their logs are compared (M2.3d3): hpr's own top Mach
        // number a flight and no reference yet. They count when the real-flights report
        // compares them (M2.3d2).
        "public-predictions.json",
        // Apogee from the boost on the flights `real-flights.json` already holds: its one Mach
        // number a flight, the forward simulation's top, restates that report's.
        "from-boost.json",
        // The private collection's logs counted up to the boost's cut: counts only, no Mach
        // number in it.
        "collection-boost.json",
        // NASA's check cases 1 to 3 and 6 to 10 (M1.14b3, M1.14b4): a free body under the
        // test's damping or drag against other codes, differences in altitude, body rate and
        // position only: no whole flight of a rocket and no Mach number in it.
        "check-cases.json",
        // What RocketPy's tip-off phase moves on its example rockets (M1.14b5): RocketPy
        // against itself with the phase off, on one declared drag coefficient. HPR Sim flies
        // nothing in it, and it holds no Mach number.
        "tip-off.json",
        // HPR Sim's tip-off phase against RocketPy's on those rockets (M1.14b11): one code
        // against another on one declared drag coefficient, compared where the last guide
        // leaves the rail. Its one Mach number a flight is the Mach number there, 0.16 at most,
        // so it never sets the fastest reference.
        "tip-off-model.json",
        // What a small build error moves in HPR Sim against RocketPy (M1.14f1): one code against
        // another on one declared drag coefficient, compared at the apogee, the landing and
        // burnout. The Mach numbers of its one-fin slopes are a table's, not a flight's.
        "asymmetries.json",
        // What HPR Sim's tip-off phase moves on the real flights (M1.14b14): the flights
        // `real-flights.json` already holds, flown again with and without the phase, and the
        // private collection's aggregate. Apogees and errors only: no Mach number in it.
        "tip-off-flights.json",
        // The wind from the public flights' GPS descents beside ERA5's (M1.14b6): winds,
        // heights and descent rates under a canopy only: no Mach number in it.
        "descent-wind.json",
        // The slices of the synthetic flights, two logs (M0.16a1) and the fit (M0.16a2): each
        // flight's lines as text, hpr's own flights with no reference, as in the reports they sit
        // beside.
        "synthetic-flights.slice.json",
        "two-logs.slice.json",
        "fit-intervals.slice.json",
        // MAPLEAF's whole flights of three public designs (M1.14b8): an independent code's own
        // top Mach number a flight, read below with RocketPy's and OpenRocket's.
        "mapleaf-flights.json",
        // How often a Monte Carlo run's apogee ranges hold the private collection's logs
        // (M2.8a): counts of flights and shares of apogees over sets of the flights
        // `fixture-flights.json` already holds: no Mach number in it.
        "apogee-ranges.json",
        // The open benchmark's scores (M2.6): each simulator's apogee on the flights
        // `real-flights.json` already holds, and its error: no Mach number in it.
        "benchmark.json",
        // Finned models held at an angle in wind tunnels (M1.14e), Mach 0.12 to 0.8: none of them
        // a flight, and each slower than the whole flights read below, so none sets the fastest
        // reference.
        "large-angles.json",
    ];
    // Only committed files: `latest-fast.json` is a local partial run, never committed.
    let listed = std::process::Command::new("git")
        .args(["ls-files", "--", "validation/reports/*.json"])
        .current_dir(root())
        .output()
        .unwrap();
    assert!(listed.status.success());
    for path in String::from_utf8(listed.stdout).unwrap().lines() {
        let name = path.trim_start_matches("validation/reports/");
        assert!(
            known.contains(&name),
            "{name}: a new report; read its Mach references here, or say why it has none"
        );
    }
    let mut fastest: Vec<(f64, String)> = Vec::new();
    let openrocket = read("openrocket-flights.json");
    assert_eq!(
        mach_keys(&openrocket),
        ["mach", "max_mach_openrocket"],
        "openrocket-flights.json"
    );
    for list in ["flights", "probes"] {
        for flight in openrocket[list].as_array().unwrap() {
            if flight["aborted"] == serde_json::Value::Bool(false) {
                let mach = flight["max_mach_openrocket"].as_f64().unwrap();
                fastest.push((mach, format!("OpenRocket, {}", flight["design"])));
            }
        }
    }
    let mut latest = read("latest.json");
    // The measured fins' onsets (M2.11), to Mach 1.64: fins and wings in tunnels and on test
    // rockets, scored on the speed they fluttered at. None is a whole flight compared, so none sets
    // the fastest reference.
    let flutter = latest["flutter"].take();
    assert_eq!(mach_keys(&flutter), ["mach", "mach_range"], "latest.json");
    assert_eq!(mach_keys(&latest), Vec::<String>::new(), "latest.json");
    let before = fastest.len();
    for comparison in latest["comparisons"].as_array().unwrap() {
        if comparison["metric"] == "max_mach" {
            let mach = comparison["reference"].as_f64().unwrap();
            fastest.push((mach, format!("RocketPy, {}", comparison["case"])));
        }
    }
    assert!(
        fastest.len() > before,
        "latest.json compares no top Mach number"
    );
    // MAPLEAF's flights, with its own drag and with the shared table: each is a whole flight
    // by an independent code, compared and not gated. Its matched-gravity flights are a
    // measurement on a changed MAPLEAF and carry no Mach number.
    let mapleaf = read("mapleaf-flights.json");
    assert_eq!(
        mach_keys(&mapleaf),
        ["after_burnout_mach", "max_mach"],
        "mapleaf-flights.json"
    );
    let before = fastest.len();
    for row in mapleaf["rows"].as_array().unwrap() {
        for drag in ["own_drag", "same_drag"] {
            let mach = row[drag]["mapleaf"]["max_mach"].as_f64().unwrap();
            fastest.push((mach, format!("MAPLEAF, {} ({drag})", row["name"])));
        }
    }
    assert_eq!(fastest.len(), before + 6, "mapleaf-flights.json");
    assert_eq!(mach_keys(&read("real-flights.json")), ["hpr_max_mach"]);
    assert_eq!(
        mach_keys(&read("public-predictions.json")),
        ["hpr_max_mach"],
        "public-predictions.json: hpr's flights alone, no log compared; a reference's key belongs above"
    );
    assert_eq!(
        mach_keys(&read("from-boost.json")),
        ["forward_max_mach"],
        "from-boost.json: real-flights.json's own top Mach numbers; a reference's key belongs above"
    );
    assert_eq!(
        mach_keys(&read("guide-rocket-cp.json")),
        ["angle_mach", "by_mach", "fins_supersonic_mach", "mach"],
        "guide-rocket-cp.json: hpr's model alone; a reference's key belongs above"
    );
    assert_eq!(
        mach_keys(&read("guide-rocket-flutter.json")),
        ["max_mach", "unfailed_mach"],
        "guide-rocket-flutter.json: hpr's flights alone; a reference's key belongs above"
    );
    assert_eq!(
        mach_keys(&read("guide-rocket-drag.json")),
        ["by_mach", "finish_mach", "mach"],
        "guide-rocket-drag.json: hpr's model alone; a reference's key belongs above"
    );
    assert_eq!(
        mach_keys(&read("synthetic-flights.json")),
        ["top_mach"],
        "synthetic-flights.json: hpr's flights alone; a reference's key belongs above"
    );
    for name in [
        "openrocket-export-flights.json",
        "ork-cli-flights.json",
        "benchmark.json",
    ] {
        assert_eq!(mach_keys(&read(name)), Vec::<String>::new(), "{name}");
    }
    // The base drag's measured reference (M1.14i2) is a part's drag below Mach 0.8, not a whole
    // flight: its rows are taken out and held below Mach 0.8, and any other `mach` key in the
    // report still fails here.
    let mut fixture_flights = read("fixture-flights.json");
    let reference = fixture_flights["terms"]["reference"]["rows"]
        .as_array_mut()
        .map(std::mem::take)
        .expect("fixture-flights.json: the base drag's reference rows");
    assert!(!reference.is_empty());
    for row in &reference {
        let mach = row["mach"].as_f64().expect("a reference row's Mach number");
        assert!(
            mach < 0.8,
            "fixture-flights.json: a reference row at Mach {mach}"
        );
    }
    assert_eq!(
        mach_keys(&fixture_flights),
        ["hpr_mean_top_mach", "hpr_top_mach_over_1_3"],
        "fixture-flights.json: a mean and a count over hpr's own flights of private designs, no reference; a reference's key belongs above"
    );
    let (mach, flight) = fastest
        .iter()
        .max_by(|a, b| a.0.total_cmp(&b.0))
        .expect("the public reports compare top Mach numbers");
    assert!(fastest.len() > 20, "{fastest:?}");
    assert_eq!(
        hpr_sim::envelope::VALIDATED_MACH,
        *mach,
        "the fastest public reference is {flight}"
    );
}

/// The real-flights page publishes results computed in RocketPy's ERA5 files, so it ends with the
/// Copernicus attribution and the ERA5 citation, and says its EuRoC 2022 file is a conversion; the
/// credit holds what the Copernicus license asks
/// for and names the dataset and its license, as `THIRD-PARTY-NOTICES.md` does (#1095).
#[test]
fn the_real_flights_page_credits_the_era5_weather() {
    use crate::real_flight::{ERA5_CREDIT, EUROC_2022_CONVERTED, REPORT_MD};
    let page = std::fs::read_to_string(root().join(REPORT_MD))
        .expect("the page is committed")
        .replace("\r\n", "\n");
    assert!(
        page.ends_with(&format!(
            "\n## Sources\n\n{ERA5_CREDIT} {EUROC_2022_CONVERTED}\n"
        )),
        "{:?}",
        page.lines().rev().take(4).collect::<Vec<_>>()
    );
    for words in [
        "generated using Copernicus Climate Change Service information 2026",
        "contains modified Copernicus Climate Change Service information 2026",
        "Neither the European Commission nor ECMWF is responsible for any use that may be made of \
         the Copernicus information or data it contains",
        "Hersbach, H. et al. (2023)",
        "https://doi.org/10.24381/cds.bd0915c6",
        "CC BY 4.0",
    ] {
        assert!(ERA5_CREDIT.contains(words), "{words}");
    }
    // The notices' paragraph on the two reports, its lines joined, names both and gives the
    // credit lines; the dataset's citation and license are the entry's own, above it.
    let notices = std::fs::read_to_string(root().join("THIRD-PARTY-NOTICES.md"))
        .expect("the notices are committed");
    let paragraph = notices
        .split("\n\n")
        .flat_map(|block| block.split("\n- "))
        .find(|block| block.contains("validation/reports/real-flights.md"))
        .expect("the notices name the real-flights report")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    for words in [
        "`validation/reports/flight-residuals.md`",
        "generated using Copernicus Climate Change Service information 2026, and contains \
         modified Copernicus Climate Change Service information 2026",
        "neither the European Commission nor ECMWF is responsible",
        "DOI 10.24381/cds.bd0915c6",
        "licensed CC BY 4.0",
    ] {
        assert!(
            paragraph.contains(words),
            "the notices' entry lacks {words}"
        );
    }
}

/// The committed descent-wind report (M1.14b6): its bands are its flights' sums', its page is its
/// data's, it lists every flight of the report's table in order (the public flights HPR Sim flies
/// or predicts first), it credits ERA5, the validation plan's row states its flight count and
/// calls the reconstruction a method, not yet a comparison, exactly while fewer than three
/// flights are compared, every GPS descent the research notes mark is one of its rows, and the
/// pages quote its pooled comparison.
#[test]
fn the_descent_wind_report_holds_together() {
    use crate::descent_wind::{
        DescentWindReport, FLIGHTS_FOR_A_COMPARISON, REPORT_JSON, REPORT_MD, Status,
    };
    let report: DescentWindReport =
        serde_json::from_str(&std::fs::read_to_string(root().join(REPORT_JSON)).unwrap()).unwrap();
    report.check_bands().unwrap();
    report
        .check_page(&std::fs::read_to_string(root().join(REPORT_MD)).unwrap())
        .unwrap();
    // Every flight of the table is listed, the real-flights report's and the predictions' first.
    let ids: Vec<&str> = report.flights.iter().map(|f| f.id.as_str()).collect();
    let required = crate::descent_wind::required_ids();
    assert_eq!(ids.get(..required.len()), Some(required.as_slice()));
    assert_eq!(ids, crate::descent_wind::table_ids());
    for flight in &report.flights {
        match &flight.status {
            Status::NotRun(why) | Status::NotCompared(why) => {
                assert!(!why.is_empty(), "{}", flight.id);
                assert!(flight.bands.is_empty(), "{}", flight.id);
            }
            Status::Compared => {
                // Each read fix is compared, or counted outside ERA5's levels.
                let counted: usize = flight.bands.iter().map(|band| band.count).sum();
                assert_eq!(counted + flight.outside_era5, flight.read, "{}", flight.id);
                assert!(counted > 0, "{}", flight.id);
            }
        }
        if matches!(flight.status, Status::NotRun(_)) {
            assert_eq!(flight.read, 0, "{}", flight.id);
        }
        // Fixes, where committed, are every read fix.
        if !flight.samples.is_empty() {
            assert_eq!(flight.samples.len(), flight.read, "{}", flight.id);
            let compared = flight
                .samples
                .iter()
                .filter(|s| s.era5_m_s.is_some())
                .count();
            let expected = if flight.status == Status::Compared {
                flight.read - flight.outside_era5
            } else {
                0
            };
            assert_eq!(compared, expected, "{}", flight.id);
        }
    }
    // The page credits Copernicus for the ERA5 it is computed in.
    let page = std::fs::read_to_string(root().join(REPORT_MD)).unwrap();
    assert!(
        page.contains(&format!(
            "## Sources\n\n{}",
            crate::real_flight::ERA5_CREDIT
        )),
        "{REPORT_MD} must carry the ERA5 credit under its sources"
    );
    let plan = std::fs::read_to_string(root().join("docs/VALIDATION.md")).unwrap();
    let row = plan
        .lines()
        .find(|line| line.starts_with("| Wind reconstructed from the GPS descent |"))
        .expect("the validation plan's row for the wind from the GPS descent");
    // The plan's row states how many flights the report lists.
    let count = format!("Of {} public flights", report.flights.len());
    assert!(row.contains(&count), "the plan's row must say \"{count}\"");
    // Every public log the public-flights and smoother-truth notes mark as holding GPS fixes in
    // the descent names, in backticks, the report's row it is read in (issues #1605, #1613):
    // none is left unread.
    for note in [
        "docs/research/public-flights.md",
        "docs/research/smoother-truth-flights.md",
    ] {
        let text = std::fs::read_to_string(root().join(note)).unwrap();
        let marked: Vec<&str> = text
            .lines()
            .filter(|line| line.starts_with('|') && line.contains("GPS in the descent"))
            .collect();
        assert!(!marked.is_empty(), "{note} marks no GPS descent");
        for line in marked {
            assert!(
                ids.iter().any(|id| line.contains(&format!("`{id}`"))),
                "{note}'s row `{line}` holds GPS in the descent but names no flight of the \
                 descent-wind report"
            );
        }
    }
    // The pages quote the pooled comparison as the report gives it (issue #1613): the compared
    // flights in words, the fixes, the mean difference in speed to hundredths of a m/s and its
    // side of ERA5's, and the RMS to tenths (hundredths on the start page), each with its mph;
    // and the wind page's summary and trust box count the compared flights in words too.
    let all = &report.all;
    let flights = *[
        "no", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten",
        "eleven", "twelve",
    ]
    .get(report.compared())
    .unwrap_or_else(|| panic!("add a word for {} compared flights", report.compared()));
    let flights_capital = format!("{}{}", flights[..1].to_uppercase(), &flights[1..]);
    let fixes = {
        let digits = all.samples.to_string();
        let mut out = String::new();
        for (i, digit) in digits.chars().enumerate() {
            if i > 0 && (digits.len() - i).is_multiple_of(3) {
                out.push(',');
            }
            out.push(digit);
        }
        out
    };
    let mph = |m_s: f64, places: usize| format!("{:.places$} mph", m_s / 0.447_04);
    let mean = all.mean_speed_difference_m_s;
    let side = if mean < 0.0 { "below" } else { "above" };
    let mean = format!("{:.2} m/s ({})", mean.abs(), mph(mean.abs(), 1));
    let rms = all.rms_speed_difference_m_s;
    let rms_tenths = format!("{rms:.1} m/s ({})", mph(rms, 1));
    let rms_hundredths = format!("{rms:.2} m/s ({})", mph(rms, 1));
    // A page's words, its lines joined and a quote block's `>` marks dropped.
    let words = |text: &str| {
        text.lines()
            .flat_map(|line| line.trim_start().trim_start_matches('>').split_whitespace())
            .collect::<Vec<_>>()
            .join(" ")
    };
    let wind = words(&std::fs::read_to_string(root().join("docs/physics/wind.md")).unwrap());
    let start = words(&std::fs::read_to_string(root().join("docs/start-here.md")).unwrap());
    for (page, text, quote) in [
        (
            "docs/VALIDATION.md",
            row,
            format!(
                "{flights} are compared with ERA5: over {fixes} fixes the speed is {mean} \
                 {side} ERA5's on average and {rms_tenths} from it RMS"
            ),
        ),
        (
            "docs/physics/wind.md",
            wind.as_str(),
            format!(
                "Over the {flights} compared flights and {fixes} fixes, the reconstructed speed is \
                 {mean} {side} ERA5's on average. Root-mean-square, it is {rms_tenths} from it."
            ),
        ),
        (
            "docs/physics/wind.md",
            wind.as_str(),
            format!("It is set beside ERA5 on {flights} public flights"),
        ),
        (
            "docs/physics/wind.md",
            wind.as_str(),
            format!(
                "{flights_capital} public flights are compared with ERA5, but one of them gives \
                 three fixes in four. Read the differences as {flights} examples"
            ),
        ),
        (
            "docs/start-here.md",
            start.as_str(),
            format!(
                "Over {flights} public flights its speed differed from ERA5's by {rms_hundredths} RMS"
            ),
        ),
    ] {
        assert!(
            text.contains(&quote),
            "{page} must quote the report's pooled comparison: \"{quote}\""
        );
    }
    assert_eq!(
        row.contains("a method, not yet a comparison"),
        report.compared() < FLIGHTS_FOR_A_COMPARISON,
        "{} flights compared: the row must call the reconstruction a method, not yet a \
         comparison, exactly while fewer than {FLIGHTS_FOR_A_COMPARISON} are",
        report.compared()
    );
}

/// M10.2b20 (ADR-420): the real-flights page warns of #674 on each flight compared first whose
/// altimeter is assumed and of #1403 on each predicted first whose altimeter is, and of neither
/// once each is known; of #1344 on each barometric log's trace RMS and not on a height's; and of
/// #676 on every flight, and not on a report with none.
#[test]
fn the_real_flights_page_warns_of_each_issue_on_the_flights_that_meet_it() {
    use crate::known_issues::{
        ASSUMED_ALTIMETER, ASSUMED_ALTIMETER_PREDICTED_FIRST, NOT_HELD_OUT, PORT_AND_VENT,
    };
    use crate::real_flight::{Altimeter, REPORT_JSON, RealFlightReport};
    let text = std::fs::read_to_string(root().join(REPORT_JSON)).expect("the report is committed");
    let committed: RealFlightReport = serde_json::from_str(&text).expect("the report reads");
    let on = |report: &RealFlightReport, number: u32| {
        report
            .known_issues()
            .into_iter()
            .find(|warning| warning.issue.number == number)
            .map(|warning| warning.on)
    };
    let assumed = Altimeter::AssumedBarometric("").kind();
    let known = Altimeter::Barometric("").kind();
    // The committed report: four compared first and three predicted first are assumed.
    assert_eq!(
        on(&committed, ASSUMED_ALTIMETER.number).as_deref(),
        Some(
            "bella-lui, cavour, genesis and lince: each one's apogee error and trace RMS, and \
             every mean and largest value that includes them"
        )
    );
    assert_eq!(
        on(&committed, ASSUMED_ALTIMETER_PREDICTED_FIRST.number).as_deref(),
        Some(
            "astra, andromeda and erebus-11: each one's apogee error, its merged prediction's, \
             and every mean that includes it"
        )
    );
    assert_eq!(
        on(&committed, NOT_HELD_OUT.number).as_deref(),
        Some("all 12 flights' apogee errors, and every mean of them")
    );
    let traced = on(&committed, PORT_AND_VENT.number).expect("every log is a barometer's");
    assert!(
        traced.starts_with("bella-lui, ndrt-2020, prometheus-2022, juno-iii"),
        "{traced}"
    );
    let page = committed.to_markdown();
    let section = page
        .split("## Known issues\n")
        .nth(1)
        .and_then(|rest| rest.split("\n## ").next())
        .expect("the page has its section");
    for number in [674, 676, 1344, 1403] {
        assert!(
            section.contains(&format!("[issue #{number}](")),
            "#{number}: {section}"
        );
    }
    assert!(
        page.find("## Known issues").expect("the section")
            < page.find("## Flights compared first").expect("the table"),
        "the section comes before the numbers' tables"
    );
    // The other side: each altimeter known, and one a height.
    let mut known_kinds = committed.clone();
    for row in &mut known_kinds.flights {
        row.altimeter = known.to_owned();
    }
    for row in &mut known_kinds.predicted_first {
        row.altimeter = known.to_owned();
    }
    known_kinds.flights[0].altimeter = Altimeter::Height("").kind().to_owned();
    assert_eq!(on(&known_kinds, ASSUMED_ALTIMETER.number), None);
    assert_eq!(
        on(&known_kinds, ASSUMED_ALTIMETER_PREDICTED_FIRST.number),
        None
    );
    let traced = on(&known_kinds, PORT_AND_VENT.number).expect("six barometers");
    assert!(!traced.contains("bella-lui"), "{traced}");
    assert!(traced.starts_with("ndrt-2020, "), "{traced}");
    // One assumed of each set warns of that one alone.
    let mut one = known_kinds.clone();
    one.flights[2].altimeter = assumed.to_owned();
    one.predicted_first[1].altimeter = assumed.to_owned();
    let compared = on(&one, ASSUMED_ALTIMETER.number).expect("one assumed");
    assert!(compared.starts_with("prometheus-2022: "), "{compared}");
    let predicted = on(&one, ASSUMED_ALTIMETER_PREDICTED_FIRST.number).expect("one assumed");
    assert!(predicted.starts_with("andromeda: "), "{predicted}");
    // No flight: no warning and no section.
    let mut none = committed.clone();
    none.flights.clear();
    none.predicted_first.clear();
    assert!(none.known_issues().is_empty());
}

/// M10.2b20 (ADR-420): the census and the scoreboard read a flight's altimeter from its
/// declaration, by id; each committed real-flights row's altimeter, and whether it was predicted
/// first, is that declaration's, so the reports warn of the same flights.
#[test]
fn each_committed_flights_altimeter_is_its_declarations() {
    use crate::real_flight::{REPORT_JSON, RealFlightReport, altimeter_of};
    let text = std::fs::read_to_string(root().join(REPORT_JSON)).expect("the report is committed");
    let committed: RealFlightReport = serde_json::from_str(&text).expect("the report reads");
    let rows = committed
        .flights
        .iter()
        .map(|row| (row.id.as_str(), row.altimeter.as_str(), false))
        .chain(
            committed
                .predicted_first
                .iter()
                .map(|row| (row.id.as_str(), row.altimeter.as_str(), true)),
        );
    let mut seen = 0;
    for (id, kind, predicted) in rows {
        let (altimeter, first) = altimeter_of(id).unwrap_or_else(|| panic!("{id}: undeclared"));
        assert_eq!(altimeter.kind(), kind, "{id}");
        assert_eq!(first, predicted, "{id}");
        seen += 1;
    }
    assert_eq!(seen, 12);
    assert!(altimeter_of("unlisted").is_none());
}
