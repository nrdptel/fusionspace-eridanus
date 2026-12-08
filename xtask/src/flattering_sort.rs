//! Release 0.2's flattering-side sort ([M10.2b2], [ADR-412] decision 1), checked against what it
//! claims: `docs/research/flattering-side-sort.toml` sorts every issue of ADR-412's population
//! into [ADR-188]'s five sorts, and `docs/research/flattering-side-sort.md` reports it.
//!
//! - The record holds exactly ADR-412 decision 4's 316 issues and the ones it adds, each once.
//! - Each row has one of the five sorts, and a `warned` state where its sort needs a warning
//!   (flattering, mixed or unknown sign) and none where it doesn't.
//! - Each issue `crates/hpr-sim/src/issues.rs` warns of is marked warned by its `KnownIssue`, and
//!   every row marked warned is one of those or a warning whose source file names the issue.
//! - The audit's 30 are ADR-412's rule's: the lowest SHA-256 of `ADR-412:<n>`, as hexadecimal
//!   text. Where the audit and the record's first sort disagree on whether a warning is needed,
//!   there are at most 3 such rows and each now holds a sort that needs one.
//! - The note's table and its lists of issue numbers are the record's.
//!
//! [M10.2b2]: https://hpr.fusionspace.co/decisions-and-roadmap.html#m10-2b2
//! [ADR-412]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0412-m10-2b-in-eight-the-release-one-part-of-its-checklist-each.md
//! [ADR-188]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0188-release-notes-and-the-flattering-side-survey.md

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::PathBuf;

use serde::Deserialize;
use sha2::{Digest, Sha256};

const RECORD: &str = "docs/research/flattering-side-sort.toml";
const NOTE: &str = "docs/research/flattering-side-sort.md";
const ADR: &str =
    "docs/decisions/0412-m10-2b-in-eight-the-release-one-part-of-its-checklist-each.md";
const ISSUES_RS: &str = "crates/hpr-sim/src/issues.rs";

/// The sorts, in the note's table's order; the first three need a warning.
const SORTS: [&str; 5] = ["flattering", "mixed", "unknown", "safe", "not-accuracy"];

/// Warnings outside `issues.rs` that name an issue: the issue, the file that prints it, and the
/// text in that file that names it.
const OTHER_WARNINGS: [(u32, &str, &str); 2] = [
    (367, "crates/hpr-design/src/checks.rs", "issue #367"),
    (
        1108,
        "crates/hpr/src/fit.rs",
        "fusionspace-eridanus/issues/1108\"",
    ),
];

#[derive(Deserialize)]
struct Record {
    population: Population,
    audit: Audit,
    issue: Vec<Row>,
}

#[derive(Deserialize)]
struct Population {
    added: Vec<Added>,
    closed: Vec<Closed>,
}

#[derive(Deserialize)]
struct Added {
    number: u32,
    why: String,
}

#[derive(Deserialize)]
struct Closed {
    number: u32,
    by: String,
}

#[derive(Deserialize)]
struct Audit {
    sample: Vec<u32>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Row {
    number: u32,
    title: String,
    sort: String,
    bears_on: String,
    side: String,
    evidence: String,
    warned: Option<bool>,
    warned_by: Option<String>,
    audit: Option<String>,
    before_audit: Option<String>,
    note: Option<String>,
}

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn read(path: &str) -> String {
    fs::read_to_string(root().join(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn record() -> Record {
    toml::from_str(&read(RECORD)).unwrap_or_else(|e| panic!("{RECORD}: {e}"))
}

fn needs_warning(sort: &str) -> bool {
    SORTS[..3].contains(&sort)
}

/// ADR-412 decision 4's list: every number between its query's closing backtick and the next
/// bold heading.
fn adr_population() -> BTreeSet<u32> {
    let text = read(ADR);
    let start = text
        .find("4. **M10.2b2's population.**")
        .expect("ADR-412 has decision 4");
    let list = &text[start..];
    let list = &list[list
        .find("--limit 500`)")
        .expect("decision 4 gives its query")
        + 13..];
    let list = &list[..list
        .find("**Alternatives")
        .expect("the list ends at the alternatives")];
    list.split(|c: char| !c.is_ascii_digit())
        .filter(|s| !s.is_empty())
        .map(|s| s.parse().expect("a number"))
        .collect()
}

#[test]
fn the_record_holds_adr_412s_population_and_what_it_adds_each_once() {
    let record = record();
    let adr = adr_population();
    assert_eq!(adr.len(), 316, "ADR-412 decision 4 lists 316 issues");
    let numbers: Vec<u32> = record.issue.iter().map(|r| r.number).collect();
    let mut sorted = numbers.clone();
    sorted.sort_unstable();
    sorted.dedup();
    assert_eq!(numbers, sorted, "rows in ascending order, each issue once");
    let mut wanted = adr.clone();
    for added in &record.population.added {
        assert!(
            !added.why.trim().is_empty(),
            "#{} is added with no reason",
            added.number
        );
        assert!(
            wanted.insert(added.number),
            "#{} is added but already in ADR-412",
            added.number
        );
    }
    let have: BTreeSet<u32> = numbers.into_iter().collect();
    assert_eq!(
        have, wanted,
        "the record's issues are ADR-412's and the added ones"
    );
    for closed in &record.population.closed {
        assert!(
            have.contains(&closed.number),
            "closed #{} is not in the population",
            closed.number
        );
        assert!(
            !closed.by.trim().is_empty(),
            "closed #{} names no pull request or reason",
            closed.number
        );
    }
}

#[test]
fn each_row_has_one_of_five_sorts_and_a_warned_state_only_where_its_sort_needs_one() {
    for row in record().issue {
        let n = row.number;
        assert!(
            SORTS.contains(&row.sort.as_str()),
            "#{n}: sort {:?}",
            row.sort
        );
        for (field, text) in [
            ("title", &row.title),
            ("bears_on", &row.bears_on),
            ("side", &row.side),
        ] {
            assert!(!text.trim().is_empty(), "#{n}: empty {field}");
        }
        let words = row.evidence.split_whitespace().count();
        assert!((3..=40).contains(&words), "#{n}: evidence of {words} words");
        if needs_warning(&row.sort) {
            let warned = row
                .warned
                .unwrap_or_else(|| panic!("#{n}: {} with no warned", row.sort));
            let by = row
                .warned_by
                .as_deref()
                .unwrap_or_else(|| panic!("#{n}: no warned_by"));
            assert!(
                !warned || !by.trim().is_empty(),
                "#{n}: warned, but warned_by names nothing"
            );
        } else {
            assert!(
                row.warned.is_none() && row.warned_by.is_none(),
                "#{n}: {} needs no warning",
                row.sort
            );
        }
        for sort in row.audit.iter().chain(row.before_audit.iter()) {
            assert!(SORTS.contains(&sort.as_str()), "#{n}: audit sort {sort:?}");
        }
        assert!(
            row.note.as_deref().is_none_or(|t| !t.trim().is_empty()),
            "#{n}: empty note"
        );
    }
}

/// `issues.rs`'s map from each `KnownIssue` to its issue number (`Self::BaseDrag => 68,`).
fn known_issues() -> BTreeMap<u32, String> {
    let text = read(ISSUES_RS);
    let mut found = BTreeMap::new();
    for line in text.lines() {
        let line = line.trim();
        let Some(rest) = line.strip_prefix("Self::") else {
            continue;
        };
        let Some((variant, number)) = rest.split_once(" => ") else {
            continue;
        };
        if let Ok(number) = number.trim_end_matches(',').parse::<u32>() {
            found.insert(number, variant.to_owned());
        }
    }
    assert!(
        found.len() >= 22,
        "issues.rs's issue numbers not found: {found:?}"
    );
    found
}

#[test]
fn every_issue_a_warning_names_is_marked_warned_and_every_warned_row_has_one() {
    let known = known_issues();
    for (number, file, needle) in OTHER_WARNINGS {
        assert!(
            read(file).contains(needle),
            "{file} no longer names #{number}"
        );
    }
    let rows: BTreeMap<u32, Row> = record().issue.into_iter().map(|r| (r.number, r)).collect();
    for (number, variant) in &known {
        let Some(row) = rows.get(number) else {
            continue;
        };
        assert_eq!(
            row.warned,
            Some(true),
            "#{number}: issues.rs warns of it ({variant})"
        );
        let by = row.warned_by.as_deref().unwrap_or_default();
        assert!(
            by.contains(&format!("KnownIssue::{variant}")),
            "#{number}: warned_by {by:?}"
        );
    }
    for (number, row) in &rows {
        if row.warned != Some(true) {
            continue;
        }
        let other = OTHER_WARNINGS.iter().any(|(n, _, _)| n == number);
        assert!(
            known.contains_key(number) || other,
            "#{number} is marked warned, but nothing names it"
        );
    }
}

#[test]
fn the_audits_thirty_are_adr_412s_rule_and_no_disagreement_left_the_cautious_sort() {
    let record = record();
    let mut digests: Vec<(String, u32)> = record
        .issue
        .iter()
        .map(|r| {
            let digest = Sha256::digest(format!("ADR-412:{}", r.number).as_bytes());
            (
                digest.iter().map(|b| format!("{b:02x}")).collect(),
                r.number,
            )
        })
        .collect();
    digests.sort();
    let mut sample: Vec<u32> = digests.iter().take(30).map(|(_, n)| *n).collect();
    sample.sort_unstable();
    assert_eq!(
        record.audit.sample, sample,
        "the audit's sample is ADR-412's rule's"
    );
    let mut disagreements = Vec::new();
    for row in &record.issue {
        let n = row.number;
        assert_eq!(
            row.audit.is_some(),
            sample.contains(&n),
            "#{n}: an audit sort only on the 30"
        );
        let Some(audit) = row.audit.as_deref() else {
            assert!(
                row.before_audit.is_none(),
                "#{n}: before_audit off the sample"
            );
            continue;
        };
        let first = row.before_audit.as_deref().unwrap_or(&row.sort);
        if needs_warning(first) != needs_warning(audit) {
            disagreements.push(n);
            assert!(
                needs_warning(&row.sort),
                "#{n}: the audit disagrees and the sort needs no warning"
            );
        }
    }
    assert!(
        disagreements.len() <= 3,
        "more than 3 disagreements, sort again: {disagreements:?}"
    );
}

/// The numbers after each `**<label> (<count>):**` in the note, up to the next bullet or heading.
fn note_list(note: &str, label: &str, after: &str) -> BTreeSet<u32> {
    let from = note
        .find(after)
        .unwrap_or_else(|| panic!("{NOTE}: no {after:?}"));
    let text = &note[from..];
    let start = text
        .find(label)
        .unwrap_or_else(|| panic!("{NOTE}: no {label:?} after {after:?}"));
    let text = &text[start + label.len()..];
    let end = text
        .find("\n- ")
        .into_iter()
        .chain(text.find("\n\n"))
        .min()
        .unwrap_or(text.len());
    let text = &text[..end];
    let body = &text[text.find("):").expect("a count, then the list") + 2..];
    let count: usize = text[..text.find(')').expect("a count")]
        .trim()
        .parse()
        .expect("a count");
    let found: BTreeSet<u32> = body
        .split('#')
        .skip(1)
        .map(|s| {
            s.split(|c: char| !c.is_ascii_digit())
                .next()
                .unwrap_or("")
                .parse()
                .expect("a number")
        })
        .collect();
    assert_eq!(
        found.len(),
        count,
        "{NOTE}: {label}{count}) lists {}",
        found.len()
    );
    found
}

#[test]
fn the_notes_table_and_lists_are_the_records() {
    let record = record();
    let note = read(NOTE);
    let by = |sort: &str, warned: Option<bool>| -> BTreeSet<u32> {
        record
            .issue
            .iter()
            .filter(|r| r.sort == sort && (warned.is_none() || r.warned == warned))
            .map(|r| r.number)
            .collect()
    };
    let labels = [
        "flattering",
        "mixed",
        "unknown sign",
        "safe side",
        "not an accuracy error",
    ];
    let (mut warned_all, mut unwarned_all) = (0, 0);
    for (sort, label) in SORTS.iter().zip(labels) {
        let all = by(sort, None).len();
        let row = if needs_warning(sort) {
            let (w, u) = (by(sort, Some(true)).len(), by(sort, Some(false)).len());
            warned_all += w;
            unwarned_all += u;
            format!("| {label} | {all} | {w} | {u} |")
        } else {
            format!("| {label} | {all} | not needed | not needed |")
        };
        assert!(note.contains(&row), "{NOTE} lacks the row {row}");
    }
    let total = format!(
        "| all | {} | {warned_all} | {unwarned_all} |",
        record.issue.len()
    );
    assert!(note.contains(&total), "{NOTE} lacks the row {total}");
    for (sort, label) in SORTS[..3].iter().zip(labels) {
        let open = format!("**{label} (");
        assert_eq!(
            note_list(&note, &open, "Warned by name:"),
            by(sort, Some(true)),
            "warned {label}"
        );
        assert_eq!(
            note_list(&note, &open, "Not warned,"),
            by(sort, Some(false)),
            "unwarned {label}"
        );
    }
    assert_eq!(
        note_list(&note, "On the safe side (", "## 3."),
        by("safe", None),
        "safe side"
    );
}
