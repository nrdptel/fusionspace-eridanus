//! Release 0.2's flattering-side sort ([M10.2b2], [ADR-412] decision 1), checked against what it
//! claims: `docs/research/flattering-side-sort.toml` sorts every issue of ADR-412's population
//! into [ADR-188]'s five sorts, and `docs/research/flattering-side-sort.md` reports it.
//!
//! - The record holds exactly ADR-412 decision 4's 316 issues and the ones it adds, each once,
//!   but an issue a merged fix closed, which the record lists and doesn't sort.
//! - Each row has one of the five sorts, and a `warned` state where its sort needs a warning
//!   (flattering, mixed or unknown sign) and none where it doesn't.
//! - Each issue a `KnownIssue` in `crates/hpr-sim/src/issues.rs` names, and each issue another
//!   printed warning names, is marked warned by that warning; no other row is marked warned.
//! - The audit's 30 are ADR-412's rule's: the lowest SHA-256 of `ADR-412:<n>`, as hexadecimal
//!   text. A row records the record's first sort only where the audit's rule changed it, and
//!   where the audit and that first sort disagree on whether a warning is needed, there are at
//!   most 3 such rows and each now holds a sort that needs one. One of the 30 that a merged fix
//!   closed since keeps its two sorts in the closed list, so the sample and its agreements stay
//!   the audit's.
//! - The note's *In short* counts, its §3 table and lists, and its §5 sample, agreements and
//!   disagreements are the record's.
//!
//! [M10.2b2]: https://hpr.fusionspace.co/decisions-and-roadmap.html#m10-2b2
//! [ADR-412]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0412-m10-2b-in-eight-the-release-one-part-of-its-checklist-each.md
//! [ADR-188]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0188-release-notes-and-the-flattering-side-survey.md

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::PathBuf;

use hpr_sim::KnownIssue;
use serde::Deserialize;
use sha2::{Digest, Sha256};

const RECORD: &str = "docs/research/flattering-side-sort.toml";
const NOTE: &str = "docs/research/flattering-side-sort.md";
const SINCE_NOTE: &str = "docs/research/flattering-side-sort-since.md";
const ADR: &str =
    "docs/decisions/0412-m10-2b-in-eight-the-release-one-part-of-its-checklist-each.md";
const ISSUES_RS: &str = "crates/hpr-sim/src/issues.rs";

/// The sorts, in the note's table's order; the first three need a warning.
const SORTS: [&str; 5] = ["flattering", "mixed", "unknown", "safe", "not-accuracy"];

/// The note's names for [`SORTS`], in the same order.
const LABELS: [&str; 5] = [
    "flattering",
    "mixed",
    "unknown sign",
    "safe side",
    "not an accuracy error",
];

/// Warnings that name an issue other than by a `KnownIssue`'s own number: the issue, the file that
/// prints it, and the printed text in that file that names it (not a doc comment's). Those in
/// `issues.rs` are the issues a `KnownIssue`'s message names beside its own, on its condition
/// (M10.2b13).
const OTHER_WARNINGS: [(u32, &str, &str); 91] = [
    (
        367,
        "crates/hpr-design/src/checks.rs",
        "margin may read high (issue #367, \\",
    ),
    (
        1108,
        "crates/hpr/src/fit.rs",
        "pub const INTERVAL_ISSUE_URL: &str = \"https://github.com/nrdptel/fusionspace-eridanus/issues/1108\";",
    ),
    (
        1782,
        "crates/hpr-flightdata/src/readings/known_air.rs",
        "\"issue #1782: the corrected readings' intervals are fitted",
    ),
    (
        1788,
        "crates/hpr-flightdata/src/readings/known_air.rs",
        "\"issue #1788: the intervals take the temperature given",
    ),
    (
        1790,
        "crates/hpr-flightdata/src/readings/known_air.rs",
        "\"issue #1790: the corrected top speed's interval takes",
    ),
    // Opened after the record's day, so it has no row yet; the text is still held to the file.
    (
        1888,
        "crates/hpr-flightdata/src/readings/known_air.rs",
        "\"issue #1888: on days more than 15 K colder",
    ),
    (
        981,
        "crates/hpr-flightdata/src/smoother/issues.rs",
        "\"issue #981: the smoother's 90% intervals are checked",
    ),
    (
        1041,
        "crates/hpr-flightdata/src/smoother/issues.rs",
        "\"issue #1041: with no trusted GNSS track across the flight's heights",
    ),
    (
        1073,
        "crates/hpr-flightdata/src/smoother/issues.rs",
        "\"issue #1073: the smoothed apogee lies past the reading's bound",
    ),
    (
        1752,
        "crates/hpr-flightdata/src/smoother/issues.rs",
        "\"issue #1752: the track climbs past 4,800 m above its pad",
    ),
    (
        1760,
        "crates/hpr-flightdata/src/smoother/issues.rs",
        "\"issue #1760: the smoothed vertical speed at apogee leans low",
    ),
    (
        1221,
        "crates/hpr/src/fit.rs",
        "\"issue #1221: on some designs of one synthetic set",
    ),
    (
        1597,
        "crates/hpr/src/fit.rs",
        "\"issue #1597: the fit stopped before it settled",
    ),
    (
        1651,
        "crates/hpr/src/fit.rs",
        "\"issue #1651: the wind fitted from a track read slower",
    ),
    (
        1654,
        "crates/hpr/src/fit.rs",
        "\"issue #1654: the fit kept another answer",
    ),
    (
        1752,
        "crates/hpr/src/fit.rs",
        "\"issue #1752: the log's apogee is past 4,800 m above its pad",
    ),
    (
        1262,
        "crates/hpr-forensics/src/residuals.rs",
        "\"issue #1262: the log's liftoff is read less closely than",
    ),
    (
        1262,
        "crates/hpr-forensics/src/residuals.rs",
        "\"issue #1262: a barometric reading's interval is mostly",
    ),
    (
        701,
        "crates/hpr-flightdata/src/readings/issues.rs",
        "\"issue #701: the heights are the altitude the log's record holds, for most \\",
    ),
    (
        774,
        "crates/hpr-flightdata/src/readings/issues.rs",
        "\"issue #774: the top speed lies within its bound of 227.7 m/s, the speed from \\",
    ),
    (
        774,
        "crates/hpr-flightdata/src/readings/issues.rs",
        "\"issue #774: the apogee time's bound counts the track's noise once where the \\",
    ),
    (
        779,
        "crates/hpr-flightdata/src/readings/issues.rs",
        "\"issue #779: the main's opening is read where the descent slows, and its bound \\",
    ),
    (
        787,
        "crates/hpr-flightdata/src/readings/issues.rs",
        "\"issue #787: burnout's bound from the accelerometer takes the noise of its \\",
    ),
    (
        789,
        "crates/hpr-flightdata/src/readings/issues.rs",
        "\"issue #789: the accelerometer's cleaned trace rises past 2 g again before apogee \\",
    ),
    (
        805,
        "crates/hpr-flightdata/src/readings/issues.rs",
        "\"issue #805: the descent reads as one canopy's, and so does one under a drogue \\",
    ),
    (
        872,
        "crates/hpr-flightdata/src/readings/issues.rs",
        "\"issue #872: the top speed's bound carries the barometer's port error at a wind \\",
    ),
    (
        1056,
        "crates/hpr-flightdata/src/readings/issues.rs",
        "\"issue #1056: the apogee time's 90% interval is fitted over the synthetic \\",
    ),
    (
        1062,
        "crates/hpr-flightdata/src/readings/issues.rs",
        "\"issue #1062: the 90% intervals of liftoff, landing and the flight time are \\",
    ),
    (
        1070,
        "crates/hpr-flightdata/src/readings/issues.rs",
        "\"issue #1070: the top acceleration's 90% interval is fitted on the synthetic \\",
    ),
    (
        1281,
        "crates/hpr-flightdata/src/readings/issues.rs",
        "\"issue #1281: a barometer's port error reads the top speed high and a vented \\",
    ),
    (
        725,
        "crates/hpr-flightdata/src/readings/issues.rs",
        "\"issue #725: the 90% intervals and lower ends were fitted and judged on synthetic \\",
    ),
    (
        958,
        "crates/hpr-flightdata/src/readings/issues.rs",
        "\"issue #958: the synthetic barometers the intervals were judged on draw a noise \\",
    ),
    (
        1052,
        "crates/hpr-flightdata/src/readings/issues.rs",
        "\"issue #1052: the 90% intervals of liftoff, the apogee's height and time, the top \\",
    ),
    (
        717,
        "crates/hpr-flightdata/src/smoother/issues.rs",
        "\"issue #717: the track fuses a GNSS receiver's altitude once the smoother trusts \\",
    ),
    (
        725,
        "crates/hpr-flightdata/src/smoother/issues.rs",
        "\"issue #725: the smoother's 90% intervals were judged on synthetic flights whose \\",
    ),
    (
        875,
        "crates/hpr-flightdata/src/smoother/issues.rs",
        "\"issue #875: the track fuses an accelerometer that may be a Blue Raven's, on a \\",
    ),
    (
        958,
        "crates/hpr-flightdata/src/smoother/issues.rs",
        "\"issue #958: the synthetic barometers the smoother's intervals were judged on \\",
    ),
    (
        725,
        "crates/hpr/src/fit.rs",
        "\"issue #725: the fit's 90% intervals were counted on synthetic flights whose \\",
    ),
    (
        958,
        "crates/hpr/src/fit.rs",
        "\"issue #958: the synthetic barometers the fit's intervals were counted on draw a \\",
    ),
    (
        674,
        "crates/hpr-validate/src/known_issues.rs",
        "\"issue #674: the altimeter is taken as barometric without evidence of how it made its \\",
    ),
    (
        676,
        "crates/hpr-validate/src/known_issues.rs",
        "\"issue #676: no flight here is held out from every choice of model and every fit with \\",
    ),
    (
        1344,
        "crates/hpr-validate/src/known_issues.rs",
        "\"issue #1344: a barometer's port or vent can make its trace read tens to hundreds of \\",
    ),
    (
        1403,
        "crates/hpr-validate/src/known_issues.rs",
        "\"issue #1403: the altimeter is taken as barometric without evidence of its make or \\",
    ),
    (
        1774,
        "crates/hpr-validate/src/known_issues.rs",
        "\"issue #1774: bad readings that run past ignition, and a barometer that stalls in the \\",
    ),
    (
        668,
        "crates/hpr-sim/src/issues.rs",
        "no logged calm, vertical flight of such a rocket was found (#668). \\",
    ),
    (
        585,
        "crates/hpr-sim/src/issues.rs",
        "on a 1 m rocket (#585). Most painted, gel-coated or sanded hobby finishes come to \\",
    ),
    (
        782,
        "crates/hpr-sim/src/issues.rs",
        "ridges can be rougher than its finish, so its friction reads low (#782): {high}\"",
    ),
    (
        614,
        "crates/hpr-sim/src/issues.rs",
        "(#614 sizes them against real flights). A square leading edge takes 0.85 of the \\",
    ),
    (
        484,
        "crates/hpr-sim/src/issues.rs",
        "against 0.0028 on a tunnel model (#484). So their drag may read low: {high}\"",
    ),
    (
        1812,
        "crates/hpr-sim/src/issues.rs",
        "base area from Mach 0.6 to 0.9 (#1812). So {low}\"",
    ),
    (
        1826,
        "crates/hpr-sim/src/issues.rs",
        "1.5 to 1.75 (#1826). If these fins are sharp or beveled, {low}\"",
    ),
    (
        1827,
        "crates/hpr-sim/src/issues.rs",
        "(#1827). Faster than sound it is +26% to +54% at 16°. So {low}\",",
    ),
    (1828, "crates/hpr-sim/src/issues.rs", "(#1828). So {low}\""),
    (
        618,
        "crates/hpr-sim/src/issues.rs",
        "four-fin body (#618) and Allen 2001's fin pairs (#710) were measured in a tunnel \\",
    ),
    (
        710,
        "crates/hpr-sim/src/issues.rs",
        "Allen 2001's fin pairs (#710) were measured in a tunnel \\",
    ),
    (
        619,
        "crates/hpr-sim/src/issues.rs",
        "center of pressure sits forward of the measured one, the safe side (#619). On \\",
    ),
    (
        1346,
        "crates/hpr-sim/src/issues.rs",
        "than in NACA TN 3671 and DATCOM (#1346)\",",
    ),
    (
        234,
        "crates/hpr-sim/src/issues.rs",
        "measurement of tubes beside a body was found (#234). On the Tube fin rocket, \\",
    ),
    (
        767,
        "crates/hpr-sim/src/issues.rs",
        "and the body and separation at the lip may choke a tube sooner (#767). Where a tube \\",
    ),
    (
        635,
        "crates/hpr-sim/src/issues.rs",
        "0.8 to 1.2. It peaks at Mach 1.08, not 1.04 to 1.05 (#635). What that \\",
    ),
    (
        709,
        "crates/hpr-sim/src/issues.rs",
        "does to a real flight's apogee is not yet sized (#709)\",",
    ),
    (
        622,
        "crates/hpr-sim/src/issues.rs",
        "Mach 1.3 to 3.1, and about 42% below the X-15's blunt fin at Mach 2.4 (#622 \\",
    ),
    (
        616,
        "crates/hpr-sim/src/issues.rs",
        "Mach 1.44 on a 2.93:1 nose, and 38% at Mach 1.98 on a 5.75:1 one (#616 \\",
    ),
    (
        633,
        "crates/hpr-sim/src/issues.rs",
        "rocket (#633). So {high}. Two rockets flown \\",
    ),
    (
        667,
        "crates/hpr-sim/src/issues.rs",
        "1.8 (#667). So while a motor burns it may read high: {low}\"",
    ),
    (
        678,
        "crates/hpr-sim/src/issues.rs",
        "no measurement checks (#678)\",",
    ),
    (
        675,
        "crates/hpr-sim/src/flutter.rs",
        "\"issue #675: no measured flutter onset of a hobby rocket's fin checks this \\",
    ),
    (
        1263,
        "crates/hpr-cli/src/sim.rs",
        "\"the profile keeps no time of its own, so HPR Sim can't check it against the \\",
    ),
    (
        1814,
        "crates/hpr/src/ranges.rs",
        "\"issue #1814: the counts of logged flights such a range held treat the 60 \\",
    ),
    (
        1815,
        "crates/hpr/src/ranges.rs",
        "\"issue #1815: the motors' burn time is scattered by 9.2%, the low end of the \\",
    ),
    (
        1878,
        "crates/hpr/src/ranges.rs",
        "\"issue #1878: the mass without motors is scattered by 10.75%, from the quartiles \\",
    ),
    (
        1807,
        "crates/hpr-sim/src/flutter.rs",
        "Either puts the flutter speed high (#1807 names both)",
    ),
    (
        1811,
        "crates/hpr-sim/src/recovery.rs",
        "\"issue #1811: a canopy on Knacke's fill constant fills over a time fixed from \\",
    ),
    (
        1805,
        "crates/hpr-flightdata/src/readings/known_air.rs",
        "\"issue #1805: the corrected apogee and descent rate take",
    ),
    (
        1977,
        "crates/hpr-flightdata/src/readings/known_air.rs",
        "(#1977: with humid midday soundings drawn",
    ),
    (
        1942,
        "crates/hpr-flightdata/src/readings/known_air.rs",
        "(#1942: the turn to geometric height takes",
    ),
    (
        1829,
        "crates/hpr-flightdata/src/readings/issues.rs",
        "\"issue #1829: the top acceleration's bound takes the accelerometer's scale \\",
    ),
    (
        1936,
        "crates/hpr-flightdata/src/readings/issues.rs",
        "\"issue #1936: liftoff is withheld, as on a log that starts in the climb or the \\",
    ),
    (
        1950,
        "crates/hpr-flightdata/src/smoother/issues.rs",
        "\"issue #1950: the log may be a Blue Raven's",
    ),
    (
        1817,
        "crates/hpr-flightdata/src/ghost.rs",
        "\"issue #1817: the log holds more than one channel",
    ),
    (
        2059,
        "crates/hpr-validate/src/known_issues.rs",
        "(issue #2059, which the cut's rules",
    ),
    (
        2149,
        "crates/hpr-io/src/ork/attached.rs",
        "and top speed low or high (issue #2149)",
    ),
    (
        2109,
        "crates/hpr-motor/src/catalog.rs",
        // With the line after it, so the test's copy of the sentence can't stand in for it.
        "neither, the margin may read high or low (issue #2109)\",\n            self.motor.name(),",
    ),
    (
        1870,
        "crates/hpr-design/src/checks.rs",
        "may read high (issue #1870, \\",
    ),
    (
        2138,
        "crates/hpr-sim/src/issues.rs",
        "78% high, 90% at Mach 0.8 (#2138). It shows in the body \\",
    ),
    (
        2080,
        "crates/hpr-sim/src/issues.rs",
        "near Mach 1.5 (#2080)\"",
    ),
    (
        2078,
        "crates/hpr-sim/src/issues.rs",
        "axis with a motor aboard (#2078). Once a motor or another stage moves the \\",
    ),
    (
        2136,
        "crates/hpr-sim/src/issues.rs",
        "22% to 41% below DRDC's fits, cause not found (#2136)\",",
    ),
    (
        1830,
        "crates/hpr-cli/src/sim_text.rs",
        "certification firings (flown delays leave it, most often early, #1830){soonest}: \\",
    ),
    (
        2114,
        "crates/hpr-sim/src/issues.rs",
        "flatters (#2114). Add the guides to the design for the speed it leaves at\"",
    ),
    (
        1813,
        "crates/hpr-cli/src/sim_text.rs",
        "1125's burn end (#1813), with the charges held\",",
    ),
];

#[derive(Deserialize)]
struct Record {
    population: Population,
    audit: Audit,
    since: Since,
    issue: Vec<Row>,
}

/// M10.2b8's part (ADR-412 decision 1, ADR-451): each issue opened, reopened or labeled
/// `P-critical` or `env-core` after the record's day, sorted the same way, its rows marked
/// `since`. `closed` lists those closed since: a merged fix's have no row.
#[derive(Deserialize)]
struct Since {
    added: Vec<Added>,
    closed: Vec<Closed>,
    audit: Audit,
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

/// An issue of the population closed or unlabeled since: `by` is the pull request that closed
/// it or why its label went; `fixed` when a merged fix closed it, so it has no row. `first_sort`
/// and `audit` are the record's sort and the audit's of a fixed issue that is one of the audit's 30,
/// and of no other: the audit drew its sample and counted its agreements before the fix. `listed_as`
/// is the sort of the row a fixed issue had when release 0.2.0's changelog listed it.
/// `after_audit` marks one of the issues since that closed, with its error and its row still there,
/// after their audit drew its ten: it was open then, so the draw still counts it.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Closed {
    number: u32,
    by: String,
    fixed: bool,
    first_sort: Option<String>,
    audit: Option<String>,
    listed_as: Option<String>,
    after_audit: Option<bool>,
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
    since: Option<bool>,
}

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn read(path: &str) -> String {
    fs::read_to_string(root().join(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// The record as M10.2b2 sorted it: its rows only, not those M10.2b8 added (`since`).
fn record() -> Record {
    let mut record = full_record();
    record.issue.retain(|r| r.since != Some(true));
    record
}

/// The record whole, M10.2b8's rows with M10.2b2's.
fn full_record() -> Record {
    toml::from_str(&read(RECORD)).unwrap_or_else(|e| panic!("{RECORD}: {e}"))
}

fn needs_warning(sort: &str) -> bool {
    SORTS[..3].contains(&sort)
}

/// The text from `start` to `end`, each found once in order, or a panic naming what's missing.
fn between<'a>(text: &'a str, start: &str, end: &str, what: &str) -> &'a str {
    let from = text
        .find(start)
        .unwrap_or_else(|| panic!("{what}: no {start:?}"));
    let rest = &text[from + start.len()..];
    let to = rest
        .find(end)
        .unwrap_or_else(|| panic!("{what}: no {end:?} after {start:?}"));
    &rest[..to]
}

/// ADR-412 decision 4's list: every number after its query (`--limit 500`) up to the literal
/// `**Alternatives` that opens the next part.
fn adr_population() -> Vec<u32> {
    let text = read(ADR);
    let decision = between(&text, "4. **M10.2b2's population.**", "**Alternatives", ADR);
    let query = "--limit 500`)";
    let at = decision
        .find(query)
        .unwrap_or_else(|| panic!("{ADR}: decision 4 gives no query"));
    let list = &decision[at + query.len()..];
    list.split(|c: char| !c.is_ascii_digit())
        .filter(|s| !s.is_empty())
        .map(|s| {
            s.parse()
                .unwrap_or_else(|e| panic!("{ADR}: {s:?} in decision 4's list: {e}"))
        })
        .collect()
}

#[test]
fn the_record_holds_adr_412s_population_and_what_it_adds_each_once() {
    let record = record();
    let listed = adr_population();
    let adr: BTreeSet<u32> = listed.iter().copied().collect();
    assert_eq!(listed.len(), 316, "ADR-412 decision 4 lists 316 numbers");
    assert_eq!(
        adr.len(),
        316,
        "ADR-412 decision 4 lists 316 issues, each once"
    );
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
    for closed in &record.population.closed {
        assert!(
            wanted.contains(&closed.number),
            "closed #{} is not in the population",
            closed.number
        );
        assert!(
            !closed.by.trim().is_empty(),
            "closed #{} names no pull request or reason",
            closed.number
        );
        if closed.fixed {
            wanted.remove(&closed.number);
        }
    }
    let have: BTreeSet<u32> = numbers.into_iter().collect();
    assert_eq!(
        have, wanted,
        "the record's issues are ADR-412's and the added ones, but those a merged fix closed"
    );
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

/// `issues.rs`'s map from each issue number to its `KnownIssue`, from the arms of
/// `KnownIssue::number` (`Self::BaseDrag => 68,`). Every line of that `match` must be such an
/// arm, the arms must be as many as the enum's variants, and each must agree with the compiled
/// `KnownIssue::number`, so an arm written another way can't be skipped.
fn known_issues() -> BTreeMap<u32, String> {
    let text = read(ISSUES_RS);
    let variants = between(&text, "pub enum KnownIssue {", "\n}", ISSUES_RS)
        .lines()
        .filter(|l| {
            let l = l.trim();
            l.ends_with(',') && l.starts_with(|c: char| c.is_ascii_uppercase())
        })
        .count();
    let body = between(
        &text,
        "pub fn number(self) -> u32 {\n        match self {",
        "\n        }",
        ISSUES_RS,
    );
    let mut found = BTreeMap::new();
    for line in body.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let arm = line
            .strip_prefix("Self::")
            .and_then(|rest| rest.split_once(" => "))
            .and_then(|(variant, n)| Some((variant, n.strip_suffix(',')?.parse::<u32>().ok()?)));
        let (variant, number) =
            arm.unwrap_or_else(|| panic!("{ISSUES_RS}: KnownIssue::number's arm {line:?}"));
        let snake: String = variant
            .chars()
            .enumerate()
            .flat_map(|(i, c)| {
                let lead = (i > 0 && c.is_ascii_uppercase()).then_some('_');
                lead.into_iter()
                    .chain(std::iter::once(c.to_ascii_lowercase()))
            })
            .collect();
        let compiled: KnownIssue = serde_json::from_value(serde_json::Value::String(snake))
            .unwrap_or_else(|e| panic!("KnownIssue::{variant}: {e}"));
        assert_eq!(compiled.number(), number, "KnownIssue::{variant}");
        assert!(
            found.insert(number, variant.to_owned()).is_none(),
            "#{number} twice"
        );
    }
    assert_eq!(found.len(), variants, "{ISSUES_RS}: arms {found:?}");
    found
}

/// The pages that size each warning a flight can carry: the operating envelope's tables, and the
/// recovery page's for the warnings about a descent.
const WARNING_PAGES: [&str; 2] = ["docs/VALIDATION.md", "docs/physics/recovery.md"];

/// The warnings those pages size in a paragraph, not a row: #1019, about the top Mach number a
/// flight prints, and #1811, which a library caller's own law of filling meets.
const WARNINGS_IN_PROSE: [u32; 2] = [1019, 1811];

/// Every `KnownIssue` has a table row on one of [`WARNING_PAGES`] that links its issue, so a
/// reader who meets the warning finds its size there.
#[test]
fn every_known_issue_has_a_row_on_a_warning_page() {
    let pages = WARNING_PAGES.map(read);
    // The row's own issue is its first cell's: a link in another's text doesn't size it.
    let linked = |number: u32, rows_only: bool| {
        let link = format!("/issues/{number})");
        let own = format!("| [#{number}](");
        pages
            .iter()
            .flat_map(|page| page.lines())
            .any(|l| l.contains(&link) && (!rows_only || l.starts_with(&own)))
    };
    let missing: Vec<u32> = known_issues()
        .into_keys()
        .filter(|&n| !linked(n, !WARNINGS_IN_PROSE.contains(&n)))
        .collect();
    assert!(
        missing.is_empty(),
        "no row on {WARNING_PAGES:?} for {missing:?}"
    );
}

/// Each issue the readings warn of (`ReadingsIssue::ALL`) has its needle above, the start of its
/// own message: a variant added without one fails here.
#[test]
fn each_issue_the_readings_warn_of_has_its_needle() {
    use hpr_flightdata::readings::ReadingsIssue;
    const FILE: &str = "crates/hpr-flightdata/src/readings/issues.rs";
    let needles: Vec<(u32, &str)> = OTHER_WARNINGS
        .iter()
        .filter(|(_, file, _)| *file == FILE)
        .map(|(number, _, needle)| {
            let start = needle.trim_start_matches('"').trim_end_matches('\\');
            (*number, start.trim_end())
        })
        .collect();
    assert_eq!(needles.len(), ReadingsIssue::ALL.len());
    for issue in ReadingsIssue::ALL {
        let message = issue.message();
        let own = needles
            .iter()
            .filter(|(number, start)| *number == issue.number() && message.starts_with(start))
            .count();
        assert_eq!(own, 1, "{issue:?}");
    }
}

/// The log-readings page's example of the note on an altimeter whose own temperature moved
/// (#871) is the sentence the library writes for the figures the page gives: a column 5 K over
/// its pad value that changed by 2.5 K/s on the way.
#[test]
fn the_readings_pages_example_note_is_the_one_the_library_writes() {
    let sensor = hpr_flightdata::readings::SensorTemperature {
        column: "Temperature (C)".to_owned(),
        pad_k: 293.15,
        largest_move_k: 5.0,
        largest_move_time_s: 12.0,
        fastest_rate_k_per_s: Some(2.5),
        past_the_lines: true,
    };
    let note = sensor.note().expect("past the lines");
    let page = read("docs/physics/log-readings.md");
    assert!(page.contains(&format!("\nnote: {note}\n")), "{note}");
}

/// The height past which the smoother and the fit warn of the barometer's gain (#1752,
/// `hpr_flightdata::smoother::GAIN_ISSUE_HEIGHT_M`) is the committed report's: the highest apogee
/// of the three synthetic sets, to the 100 m below. A set that climbs higher, or a line moved
/// without the report, fails here.
#[test]
fn the_gain_warnings_line_is_the_synthetic_flights_highest_apogee() {
    let report: serde_json::Value =
        serde_json::from_str(&read("validation/reports/synthetic-flights.json")).unwrap();
    let sets = report["sets"].as_array().unwrap();
    assert_eq!(sets.len(), 3, "the tuning set and sets A and B");
    let highest = sets
        .iter()
        .map(|set| set["apogee_m"]["max"].as_f64().unwrap())
        .fold(f64::NEG_INFINITY, f64::max);
    assert!(highest.is_finite(), "{highest}");
    let line = hpr_flightdata::smoother::GAIN_ISSUE_HEIGHT_M;
    assert_eq!(line, (highest / 100.0).floor() * 100.0, "{highest}");
    // The report rounds an apogee to three figures: the line still lies at or under the highest.
    assert!(highest - line >= 5.0, "{highest} against {line}");
}

/// The size #1790's warning gives (`KnownAirIssue::HumidField`) is the one the research note
/// measured: on days more than 10 K warmer than standard, the 12 humid stations' midday rows
/// against the top speed's dry draw, 100, 250 and 500 m above the pad, in the mean and at the
/// 5th percentile (`docs/research/humid-midday-vs-evening-profile.md`, §5, *The warning's
/// size*). The warning and the guide quote the six gaps to a tenth, the readings page the mean's
/// and the 5th percentile's apart to a hundredth, and the flattering-side record and its note
/// the tenths. A size moved in the note, or one of those copies moved alone, fails here; the
/// warning's doc comments are not read.
#[test]
fn the_humid_fields_warning_gives_the_notes_measured_size() {
    const HUMID_NOTE: &str = "docs/research/humid-midday-vs-evening-profile.md";
    let note = flat(&read(HUMID_NOTE));
    let size = between(
        &note,
        "**The warning's size,** humid less the dry draw: with midday rows the mean is ",
        " and p1 ",
        HUMID_NOTE,
    );
    // "0.48–0.51 lower, p5 0.41, 0.49 and 0.47 lower"
    let (mean, p5) = size
        .split_once(" lower, p5 ")
        .unwrap_or_else(|| panic!("{HUMID_NOTE}: the size's mean and p5: {size:?}"));
    let figures = |text: &str| -> Vec<f64> {
        text.split(|c: char| !(c.is_ascii_digit() || c == '.'))
            .filter(|word| !word.is_empty())
            .map(|word| {
                word.parse()
                    .unwrap_or_else(|e| panic!("{HUMID_NOTE}: `{word}` in {text:?}: {e}"))
            })
            .collect()
    };
    let (mean, p5) = (figures(mean), figures(p5.trim_end_matches(" lower")));
    assert_eq!(mean.len(), 2, "the mean's range: {mean:?}");
    assert_eq!(p5.len(), 3, "the 5th percentile at three heights: {p5:?}");
    let least = |xs: &[f64]| xs.iter().copied().fold(f64::INFINITY, f64::min);
    let most = |xs: &[f64]| xs.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    assert!(
        least(&p5) > 0.0 && least(&mean) > 0.0,
        "the humid rows read lower"
    );
    let all: Vec<f64> = mean.iter().chain(&p5).copied().collect();
    let tenths = format!(
        "{:.1} to {:.1}% of the speed lower",
        least(&all),
        most(&all)
    );
    let hundredths = format!(
        "by {:.2} to {:.2}% of the speed in the mean and by {:.2} to {:.2}% at the 5th",
        least(&mean),
        most(&mean),
        least(&p5),
        most(&p5)
    );
    let message = hpr_flightdata::readings::KnownAirIssue::HumidField.message();
    assert!(message.contains(&tenths), "{tenths:?} in {message:?}");
    // The guide's bullet and its example's printed warning; the readings page's table row, and
    // its bullet's two ranges.
    let guide = flat(&read("docs/cli.md"));
    assert_eq!(guide.matches(&tenths).count(), 2, "docs/cli.md: {tenths:?}");
    assert!(
        guide.contains(&flat(message)),
        "docs/cli.md prints {message:?}"
    );
    let page = flat(&read("docs/physics/log-readings.md"));
    assert_eq!(
        page.matches(&tenths).count(),
        1,
        "log-readings.md: {tenths:?}"
    );
    assert_eq!(
        page.matches(&hundredths).count(),
        1,
        "log-readings.md: {hundredths:?}"
    );
    // The record's evidence and the note's list of warnings whose issue closed.
    let short = format!("{:.1} to {:.1}% of the speed", least(&all), most(&all));
    for file in ["docs/research/flattering-side-sort.toml", NOTE] {
        assert!(flat(&read(file)).contains(&short), "{file}: {short:?}");
    }
}

/// M10.2b20 (ADR-420): each page passage that quotes a validation report's real-flight errors,
/// climb RMS or predictions from the boost names the open issues that report warns of, beside
/// the numbers: the accuracy page's census, real flights, flights predicted first and the
/// private collection, the fit page's apogee from the boost, and the passages of the start page,
/// the comparing page and the trusting page that quote them.
#[test]
fn the_pages_that_quote_the_reports_name_their_known_issues() {
    let accuracy = read("docs/accuracy.md");
    let fit = read("docs/physics/flight-fit.md");
    let start = read("docs/start-here.md");
    let comparing = read("docs/comparing-a-flight.md");
    let trusting = read("docs/trusting-a-simulation.md");
    let passages = [
        (
            between(
                &accuracy,
                "\n## The census\n",
                "\n### The scoreboard\n",
                "census",
            ),
            "the census",
            &[674, 676, 1344, 1403][..],
        ),
        (
            between(
                &accuracy,
                "\n## Real flights\n",
                "\n### Predicted before compared\n",
                "real flights",
            ),
            "the real flights",
            &[674, 676, 1344, 1403],
        ),
        (
            between(
                &accuracy,
                "\n### Predicted before compared\n",
                "\n### Real flights of the private collection\n",
                "predicted first",
            ),
            "the flights predicted first",
            &[676, 1403],
        ),
        (
            between(
                &accuracy,
                "\n### Real flights of the private collection\n",
                "\n#### ",
                "private collection",
            ),
            "the private collection",
            &[676],
        ),
        (
            between(
                &fit,
                "\n## Apogee from the boost\n",
                "\n## ",
                "from the boost",
            ),
            "the apogee from the boost",
            &[674, 676, 1403, 1774],
        ),
        (
            between(
                &start,
                "predicts apogee from a log cut after burnout",
                "\nThe library reads each format",
                "start page",
            ),
            "the start page's apogee from the boost",
            &[674, 676, 1774],
        ),
        (
            between(
                &comparing,
                "Here is a real one: Bella Lui's",
                "\n## ",
                "comparing page",
            ),
            "the comparing page's residuals",
            &[674, 1344],
        ),
        (
            between(
                &trusting,
                "For example, the public flight of Cavour",
                "\n![",
                "trusting page",
            ),
            "the trusting page's misses",
            &[674, 676],
        ),
    ];
    for (text, what, numbers) in passages {
        for number in numbers {
            let link = format!("(https://github.com/nrdptel/fusionspace-eridanus/issues/{number})");
            assert!(text.contains(&link), "{what} doesn't name #{number}");
        }
    }
}

#[test]
fn every_issue_a_warning_names_is_marked_warned_and_every_warned_row_has_one() {
    let known = known_issues();
    let rows: BTreeMap<u32, Row> = full_record()
        .issue
        .into_iter()
        .map(|r| (r.number, r))
        .collect();
    let mut named = BTreeMap::new();
    for (number, variant) in &known {
        named.insert(*number, format!("KnownIssue::{variant}"));
    }
    for (number, file, needle) in OTHER_WARNINGS {
        assert!(
            read(file).contains(needle),
            "{file} no longer prints #{number}"
        );
        named.insert(number, file.to_owned());
    }
    for (number, by_name) in &named {
        let Some(row) = rows.get(number) else {
            continue;
        };
        assert_eq!(row.warned, Some(true), "#{number}: {by_name} warns of it");
        let by = row.warned_by.as_deref().unwrap_or_default();
        assert!(by.contains(by_name.as_str()), "#{number}: warned_by {by:?}");
    }
    for (number, row) in &rows {
        if row.warned == Some(true) {
            assert!(
                named.contains_key(number),
                "#{number} is marked warned, but nothing names it"
            );
        }
    }
}

/// The 30 of ADR-412's sample: the lowest SHA-256 of `ADR-412:<n>` over the record's rows and
/// the issues a merged fix closed, which had rows when the audit drew it.
fn sample(record: &Record) -> Vec<u32> {
    let fixed = record.population.closed.iter().filter(|c| c.fixed);
    let mut digests: Vec<(String, u32)> = record
        .issue
        .iter()
        .map(|r| r.number)
        .chain(fixed.map(|c| c.number))
        .map(|number| {
            let digest = Sha256::digest(format!("ADR-412:{number}").as_bytes());
            (digest.iter().map(|b| format!("{b:02x}")).collect(), number)
        })
        .collect();
    digests.sort();
    let mut sample: Vec<u32> = digests.iter().take(30).map(|(_, n)| *n).collect();
    sample.sort_unstable();
    sample
}

/// The record's first sort and the audit's for each of the 30: a row's, or a fixed issue's from
/// the closed list.
fn audited(record: &Record) -> Vec<(u32, &str, &str)> {
    let rows = record.issue.iter().filter_map(|r| {
        let first = r.before_audit.as_deref().unwrap_or(&r.sort);
        Some((r.number, first, r.audit.as_deref()?))
    });
    let closed = record
        .population
        .closed
        .iter()
        .filter_map(|c| Some((c.number, c.first_sort.as_deref()?, c.audit.as_deref()?)));
    let mut all: Vec<_> = rows.chain(closed).collect();
    all.sort_unstable();
    all
}

/// Those of the 30 whose first sort and the audit's disagree on whether a warning is needed.
fn disagreements(record: &Record) -> Vec<u32> {
    audited(record)
        .into_iter()
        .filter(|(_, first, audit)| needs_warning(first) != needs_warning(audit))
        .map(|(number, _, _)| number)
        .collect()
}

#[test]
fn the_audits_thirty_are_adr_412s_rule_and_no_disagreement_left_the_cautious_sort() {
    let record = record();
    let sample = sample(&record);
    assert_eq!(
        record.audit.sample, sample,
        "the audit's sample is ADR-412's rule's"
    );
    for row in &record.issue {
        let n = row.number;
        assert_eq!(
            row.audit.is_some(),
            sample.contains(&n),
            "#{n}: an audit sort only on the 30"
        );
        if let Some(before) = row.before_audit.as_deref() {
            let audit = row
                .audit
                .as_deref()
                .unwrap_or_else(|| panic!("#{n}: before_audit off the sample"));
            assert!(
                before != row.sort && needs_warning(before) != needs_warning(audit),
                "#{n}: before_audit only where the audit's rule changed the sort"
            );
        }
    }
    for closed in &record.population.closed {
        let n = closed.number;
        assert_eq!(
            closed.audit.is_some(),
            closed.fixed && sample.contains(&n),
            "closed #{n}: an audit sort only on a fixed issue of the 30"
        );
        assert_eq!(
            closed.first_sort.is_some(),
            closed.audit.is_some(),
            "closed #{n}: the record's sort beside the audit's, and nowhere else"
        );
        for sort in closed.first_sort.iter().chain(&closed.audit) {
            assert!(SORTS.contains(&sort.as_str()), "closed #{n}: sort {sort:?}");
        }
    }
    let audited: Vec<u32> = audited(&record).iter().map(|(n, _, _)| *n).collect();
    assert_eq!(audited, sample, "each of the 30 has both sorts, once");
    let disagreements = disagreements(&record);
    for n in &disagreements {
        // A fixed issue has no row, and its fix leaves nothing to warn of.
        if let Some(row) = record.issue.iter().find(|r| r.number == *n) {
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

/// The names `hpr_atmos` gives its Dryden turbulence: the module and what it exports.
const TURBULENCE_NAMES: [&str; 6] = [
    "dryden",
    "DrydenGenerator",
    "DrydenParameters",
    "GustField",
    "GustSample",
    "TurbulenceSeverity",
];

/// Every file under `dir` whose name ends in one of `endings`, at any depth.
fn files_under(dir: &std::path::Path, endings: &[&str], found: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            files_under(&path, endings, found);
        } else if endings
            .iter()
            .any(|ending| path.to_string_lossy().ends_with(ending))
        {
            found.push(path);
        }
    }
}

/// #665 is sorted as no accuracy error because no flight flies the Dryden turbulence its
/// evidence row G12 is about (ADR-443): nothing HPR Sim prints rests on it. That holds while no
/// crate names it in its sources, examples, benches or Python, and xtask, which flies the reports,
/// doesn't either. `hpr-atmos` defines it: its `dryden.rs`, its errors (an empty gust field's)
/// and its benches are the model's own, and the rest of its sources may name it only in a comment or where `lib.rs` declares and
/// re-exports it, so a wind built on it there fails too. A flight, a command, a binding or a
/// report that starts to fly it fails here until #665 is sorted again and warned of where it
/// prints.
#[test]
fn no_flight_flies_the_turbulence_665_is_about() {
    let row = record()
        .issue
        .into_iter()
        .find(|row| row.number == 665)
        .unwrap_or_else(|| panic!("{RECORD}: no row for #665"));
    assert_eq!(row.sort, "not-accuracy", "#665");
    let mut files = Vec::new();
    let crates = root().join("crates");
    for entry in fs::read_dir(&crates)
        .unwrap_or_else(|e| panic!("crates/: {e}"))
        .flatten()
    {
        let own = entry.file_name() == "hpr-atmos";
        let parts: &[&str] = if own {
            &["src"]
        } else {
            &["src", "examples", "python", "benches"]
        };
        for part in parts {
            files_under(
                &entry.path().join(part),
                &[".rs", ".py", ".pyi"],
                &mut files,
            );
        }
    }
    // The reports' flights are flown by xtask; this file names the model only to look for it.
    files_under(&root().join("xtask/src"), &[".rs"], &mut files);
    files.retain(|file| {
        !file.ends_with("xtask/src/flattering_sort.rs")
            && !file.ends_with("crates/hpr-atmos/src/dryden.rs")
            && !file.ends_with("crates/hpr-atmos/src/error.rs")
    });
    assert!(files.len() > 100, "{} source files", files.len());
    let atmos = root().join("crates/hpr-atmos/src");
    for file in files {
        let text = fs::read_to_string(&file).unwrap_or_else(|e| panic!("{}: {e}", file.display()));
        let inside = file.starts_with(&atmos);
        for (index, line) in text.lines().enumerate() {
            let code = line.trim_start();
            // Inside `hpr-atmos`, a comment may name the model, and `lib.rs` declares and
            // re-exports it; anywhere else, any mention counts.
            if inside
                && (code.starts_with("//")
                    || code == "pub mod dryden;"
                    || code.starts_with("pub use dryden::{"))
            {
                continue;
            }
            for name in TURBULENCE_NAMES {
                assert!(
                    !line.contains(name),
                    "{}:{} names `{name}`: a flight may fly turbulence, so #665 needs a warning",
                    file.display(),
                    index + 1
                );
            }
        }
    }
}

/// The note with its whitespace collapsed, so a check reads past its line breaks.
fn flat(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The issue numbers in `text`, in order, each `#<digits>`.
fn numbers(text: &str, what: &str) -> Vec<u32> {
    text.split('#')
        .skip(1)
        .map(|s| {
            let digits: String = s.chars().take_while(char::is_ascii_digit).collect();
            digits
                .parse()
                .unwrap_or_else(|e| panic!("{NOTE}: {what}: #{s:.20}: {e}"))
        })
        .collect()
}

/// The numbers after `<label>(<count>):` in the note's flattened `part`, up to the end of that
/// bullet or sentence, each once and as many as the count says.
fn note_list(part: &str, label: &str) -> BTreeSet<u32> {
    let text = between(part, label, ".", label);
    let (count, list) = text
        .split_once("):")
        .unwrap_or_else(|| panic!("{NOTE}: {label}: no count"));
    let count: usize = count
        .trim()
        .parse()
        .unwrap_or_else(|e| panic!("{NOTE}: {label}: count {count:?}: {e}"));
    let found = numbers(list, label);
    let set: BTreeSet<u32> = found.iter().copied().collect();
    assert_eq!(
        set.len(),
        found.len(),
        "{NOTE}: {label} lists an issue twice"
    );
    assert_eq!(
        found.len(),
        count,
        "{NOTE}: {label}{count}) lists {}",
        found.len()
    );
    set
}

#[test]
fn the_notes_counts_table_lists_and_audit_are_the_records() {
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
    let count = |sort: &str| by(sort, None).len();
    let table = between(&note, "## 3. What the sort found\n\n", "\n\n", NOTE)
        .trim()
        .to_owned();
    let mut wanted = vec![
        "| sort | issues | warned by name | not warned |".to_owned(),
        "|---|---|---|---|".to_owned(),
    ];
    let (mut warned_all, mut unwarned_all) = (0, 0);
    for (sort, label) in SORTS.iter().zip(LABELS) {
        if needs_warning(sort) {
            let (w, u) = (by(sort, Some(true)).len(), by(sort, Some(false)).len());
            warned_all += w;
            unwarned_all += u;
            wanted.push(format!("| {label} | {} | {w} | {u} |", count(sort)));
        } else {
            wanted.push(format!(
                "| {label} | {} | not needed | not needed |",
                count(sort)
            ));
        }
    }
    let all = record.issue.len();
    wanted.push(format!("| all | {all} | {warned_all} | {unwarned_all} |"));
    assert_eq!(table, wanted.join("\n"), "{NOTE}: §3's table");

    let short = flat(between(&note, "**In short.**", "## 1.", NOTE));
    let needing = warned_all + unwarned_all;
    for claim in [
        format!("**{all} issues:**"),
        format!(
            "**{needing} need a warning:** {} flattering, {} mixed and {} of unknown sign. \
             The other {} are {} on the safe side and {} that are no accuracy error.",
            count("flattering"),
            count("mixed"),
            count("unknown"),
            all - needing,
            count("safe"),
            count("not-accuracy"),
        ),
        format!(
            "**{warned_all} of the {needing} are warned by name, {unwarned_all} are not.** Those {unwarned_all} are"
        ),
        format!(
            "**The blind audit:** {} disagreement",
            disagreements(&record).len()
        ),
    ] {
        assert!(short.contains(&claim), "{NOTE}: In short lacks {claim:?}");
    }

    let found = flat(between(&note, "## 3. What the sort found", "## 4.", NOTE));
    let warned = between(&found, "Warned by name:", "Not warned,", NOTE);
    let unwarned = between(&found, "Not warned,", "On the safe side", NOTE);
    for (sort, label) in SORTS[..3].iter().zip(LABELS) {
        let open = format!("**{label} (");
        assert_eq!(
            note_list(warned, &open),
            by(sort, Some(true)),
            "warned {label}"
        );
        assert_eq!(
            note_list(unwarned, &open),
            by(sort, Some(false)),
            "unwarned {label}"
        );
    }
    assert_eq!(
        note_list(&found, "On the safe side ("),
        by("safe", None),
        "safe side"
    );

    let audit = flat(between(&note, "## 5. The blind audit", "## 6.", NOTE));
    let listed: Vec<u32> = numbers(
        between(&audit, "They are", ". A validation", NOTE),
        "§5's 30",
    );
    assert_eq!(listed, record.audit.sample, "{NOTE}: §5's list of the 30");
    let agree = audited(&record)
        .iter()
        .filter(|(_, first, audit)| first == audit)
        .count();
    let agreement = format!("**{agree} agree with the record's first sort.**");
    assert!(audit.contains(&agreement), "{NOTE}: §5 lacks {agreement:?}");
}

/// The issues the table under `heading` in `gaps` links, in its order: each row's first cell.
fn gaps_table(gaps: &str, heading: &str) -> Vec<u32> {
    let Some((_, after)) = gaps.split_once(heading) else {
        panic!("CHANGELOG.md: the known gaps lack `{heading}`");
    };
    after
        .lines()
        .skip_while(|line| !line.starts_with('|'))
        .take_while(|line| line.starts_with('|'))
        .skip(2)
        .map(|line| {
            let cell = line
                .trim_start_matches('|')
                .split(" | ")
                .next()
                .unwrap_or_default();
            numbers(cell, "a changelog row")
                .first()
                .copied()
                .unwrap_or_else(|| panic!("CHANGELOG.md: a row names no issue: {line}"))
        })
        .collect()
}

/// M10.2b6 (ADR-412 decision 1): the known gaps of the changelog's entry for release 0.2.0,
/// list by number every issue this record sorts as flattering, mixed or of unknown sign, warned or
/// not, each in its sort's table under a heading that counts it; and #462, #504 and the fit's drag
/// interval (ADR-385), which the release goes ahead without. The release is out, so its entry keeps
/// an issue fixed since (`listed_as`), and names it as fixed after 0.2.0 (ADR-456).
#[test]
fn the_changelog_lists_every_issue_the_sort_needs_a_warning_for() {
    let record = full_record();
    let changelog = read("CHANGELOG.md");
    let entry = changelog
        .split("\n## ")
        .find(|entry| entry.starts_with("0.2.0 ("))
        .expect("CHANGELOG.md has release 0.2.0's entry");
    let gaps = between(
        entry,
        "### Known gaps\n",
        "**Not in this release:**",
        "CHANGELOG.md",
    );
    let fixed_since_the_release: Vec<&Closed> = record
        .population
        .closed
        .iter()
        .chain(&record.since.closed)
        .filter(|c| c.listed_as.is_some())
        .collect();
    let since_the_release = flat(between(
        gaps,
        "**Fixed since 0.2.0,",
        "Closed without removing the error",
        "CHANGELOG.md",
    ));
    for closed in &fixed_since_the_release {
        let n = closed.number;
        let sort = closed.listed_as.as_deref().unwrap_or_default();
        assert!(
            closed.fixed && needs_warning(sort),
            "closed #{n}: listed_as is a fixed issue's sort in the changelog, not {sort:?}"
        );
        assert!(
            since_the_release.contains(&format!("/issues/{n})")),
            "CHANGELOG.md: the fixes since 0.2.0 don't name #{n}"
        );
    }
    let mut listed = 0;
    for (sort, heading) in [
        ("flattering", "that err on the flattering side:**"),
        ("mixed", "that err either way,**"),
        ("unknown", "whose sign isn't known,**"),
    ] {
        let fixed_since = fixed_since_the_release
            .iter()
            .filter(|c| c.listed_as.as_deref() == Some(sort))
            .map(|c| c.number);
        let rows: Vec<u32> = record
            .issue
            .iter()
            .filter(|r| r.sort == sort)
            .map(|r| r.number)
            .chain(fixed_since)
            .collect();
        let mut sorted = rows.clone();
        sorted.sort_unstable();
        let table = gaps_table(gaps, heading);
        assert_eq!(
            table, sorted,
            "CHANGELOG.md: the {sort} table isn't the record's {sort} rows, in order"
        );
        let counted = format!("**The {} {heading}", rows.len());
        assert!(gaps.contains(&counted), "CHANGELOG.md: no `{counted}`");
        listed += rows.len();
    }
    let total = record
        .issue
        .iter()
        .filter(|r| needs_warning(&r.sort))
        .count()
        + fixed_since_the_release.len();
    assert_eq!(listed, total);
    assert!(
        gaps.contains(&format!("These are the {total} issues")),
        "CHANGELOG.md: the known gaps don't count the {total}"
    );
    for issue in [462, 504] {
        assert!(
            gaps.contains(&format!("/issues/{issue})")),
            "CHANGELOG.md: the known gaps don't link #{issue}"
        );
    }
    assert!(
        gaps.contains("docs/decisions/0385-") && gaps.contains("The fit's drag interval"),
        "CHANGELOG.md: the known gaps don't give the fit's drag interval with ADR-385"
    );
}

/// The 10 of M10.2b8's sample (ADR-451): the lowest SHA-256 of `ADR-412:<n>` over the issues
/// since that were open when it was drawn, M10.2b8's rows less those closed by then.
fn since_sample(record: &Record) -> Vec<u32> {
    let closed: BTreeSet<u32> = record
        .since
        .closed
        .iter()
        .filter(|c| c.after_audit != Some(true))
        .map(|c| c.number)
        .collect();
    let mut digests: Vec<(String, u32)> = record
        .issue
        .iter()
        .filter(|r| r.since == Some(true) && !closed.contains(&r.number))
        .map(|r| {
            let digest = Sha256::digest(format!("ADR-412:{}", r.number).as_bytes());
            (
                digest.iter().map(|b| format!("{b:02x}")).collect(),
                r.number,
            )
        })
        .collect();
    digests.sort();
    let mut sample: Vec<u32> = digests.iter().take(10).map(|(_, n)| *n).collect();
    sample.sort_unstable();
    sample
}

/// M10.2b8 (ADR-412 decision 1, ADR-451): the rows marked `since` are the issues it adds, each
/// once and none of M10.2b2's population, less those a merged fix closed; an issue closed any
/// other way keeps its row.
#[test]
fn the_issues_since_are_the_ones_m10_2b8_adds_each_once() {
    let record = full_record();
    let mut earlier: BTreeSet<u32> = adr_population().into_iter().collect();
    earlier.extend(record.population.added.iter().map(|a| a.number));
    let mut wanted = BTreeSet::new();
    for added in &record.since.added {
        assert!(
            !added.why.trim().is_empty(),
            "#{} is added with no reason",
            added.number
        );
        assert!(
            !earlier.contains(&added.number),
            "#{} is already of M10.2b2's population",
            added.number
        );
        assert!(
            wanted.insert(added.number),
            "#{} is added twice",
            added.number
        );
    }
    for closed in &record.since.closed {
        let n = closed.number;
        assert!(
            wanted.contains(&n),
            "closed #{n} is not of the issues since"
        );
        assert!(
            !closed.by.trim().is_empty(),
            "closed #{n} names no pull request or reason"
        );
        assert!(
            closed.first_sort.is_none() && closed.audit.is_none(),
            "closed #{n}: the issues since were sampled after it closed"
        );
        assert!(
            closed.after_audit.is_none() || !closed.fixed,
            "closed #{n}: only an issue whose row stays was still in the audit's draw"
        );
        if closed.fixed {
            wanted.remove(&n);
        }
    }
    let have: BTreeSet<u32> = record
        .issue
        .iter()
        .filter(|r| r.since == Some(true))
        .map(|r| r.number)
        .collect();
    assert_eq!(
        have, wanted,
        "the rows marked since are the issues M10.2b8 adds, but those a merged fix closed"
    );
    for row in record.issue.iter().filter(|r| r.since.is_some()) {
        assert_eq!(
            row.since,
            Some(true),
            "#{}: since is true or absent",
            row.number
        );
    }
}

/// M10.2b8's blind audit (ADR-451): its 10 are the rule's, each of them and no other row since
/// has the audit's sort, a row keeps its first sort only where the audit changed whether it
/// needs a warning, every disagreement left the sort that needs one, and there is at most one.
#[test]
fn the_audits_ten_are_adr_451s_rule_and_no_disagreement_left_the_cautious_sort() {
    let record = full_record();
    let sample = since_sample(&record);
    assert_eq!(
        record.since.audit.sample, sample,
        "the audit's 10 are the rule's"
    );
    let mut disagreements = Vec::new();
    for row in record.issue.iter().filter(|r| r.since == Some(true)) {
        let n = row.number;
        assert_eq!(
            row.audit.is_some(),
            sample.contains(&n),
            "#{n}: an audit sort only on the 10"
        );
        let Some(audit) = row.audit.as_deref() else {
            continue;
        };
        assert!(SORTS.contains(&audit), "#{n}: audit sort {audit:?}");
        let first = row.before_audit.as_deref().unwrap_or(&row.sort);
        if let Some(before) = row.before_audit.as_deref() {
            assert!(
                before != row.sort && needs_warning(before) != needs_warning(audit),
                "#{n}: before_audit only where the audit's rule changed the sort"
            );
        }
        if needs_warning(first) != needs_warning(audit) {
            assert!(
                needs_warning(&row.sort),
                "#{n}: the audit disagrees and the sort needs no warning"
            );
            disagreements.push(n);
        }
    }
    assert!(
        disagreements.len() <= 1,
        "more than 1 disagreement, sort again: {disagreements:?}"
    );
}

/// The note on the issues since (ADR-451): its table, its two lists and its audit's 10 are the
/// record's rows marked `since`.
#[test]
fn the_note_on_the_issues_since_is_the_records() {
    let record = full_record();
    let rows: Vec<&Row> = record
        .issue
        .iter()
        .filter(|r| r.since == Some(true))
        .collect();
    let part = read(SINCE_NOTE);
    let mut wanted = vec![
        "| sort | issues | warned by name | not warned |".to_owned(),
        "|---|---|---|---|".to_owned(),
    ];
    let (mut warned_all, mut unwarned_all) = (0, 0);
    for (sort, label) in SORTS.iter().zip(LABELS) {
        let of: Vec<&&Row> = rows.iter().filter(|r| r.sort == *sort).collect();
        if needs_warning(sort) {
            let warned = of.iter().filter(|r| r.warned == Some(true)).count();
            let unwarned = of.len() - warned;
            warned_all += warned;
            unwarned_all += unwarned;
            wanted.push(format!(
                "| {label} | {} | {warned} | {unwarned} |",
                of.len()
            ));
        } else {
            wanted.push(format!(
                "| {label} | {} | not needed | not needed |",
                of.len()
            ));
        }
    }
    wanted.push(format!(
        "| all | {} | {warned_all} | {unwarned_all} |",
        rows.len()
    ));
    assert!(
        part.contains(&wanted.join("\n")),
        "{SINCE_NOTE}: its table isn't the record's:\n{}",
        wanted.join("\n")
    );
    let flat_part = flat(&part);
    let listed = |label: &str, end: &str| -> BTreeSet<u32> {
        let text = between(&flat_part, label, end, SINCE_NOTE);
        numbers(text, label).into_iter().collect()
    };
    let by = |warned: bool| -> BTreeSet<u32> {
        rows.iter()
            .filter(|r| r.warned == Some(warned))
            .map(|r| r.number)
            .collect()
    };
    assert_eq!(
        listed(
            &format!("**Warned by name ({warned_all}):**"),
            "**Not warned"
        ),
        by(true),
        "{SINCE_NOTE}: its warned list"
    );
    assert_eq!(
        listed(
            &format!("**Not warned ({unwarned_all}):**"),
            "## The blind audit"
        ),
        by(false),
        "{SINCE_NOTE}: its not-warned list"
    );
    let sample: Vec<u32> = numbers(
        between(&flat_part, "They are", ". It agreed", SINCE_NOTE),
        "its 10",
    );
    assert_eq!(
        sample, record.since.audit.sample,
        "{SINCE_NOTE}: its list of the 10"
    );
}
