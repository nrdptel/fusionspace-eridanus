//! What `hpr` says, held to the writing rules the site's pages are held to (M0.9g1, decision
//! record ADR-389; issue #973).
//!
//! The site check reads Markdown. `hpr`'s own words are in three other places, and each is read
//! here:
//!
//! - **The messages, as the code holds them:** every line of the message census
//!   (`xtask_voice::messages`), the prose string literals of the crates that census reads.
//!   A placeholder's value isn't in a literal, so this alone can't see a date that a message
//!   takes from the catalog.
//! - **The messages, as a run prints them:** the output of every example `cargo xtask cli` runs
//!   for the README, the command-line page and the guides ([`output`]), where a placeholder has
//!   its value. The line that shows the command as typed isn't read: it is the reader's input.
//! - **The plot's words:** every `text`, `title` and `desc` element of each plot `cargo xtask
//!   cli` draws ([`figure`]), but the title block, which keeps the ISO form as tables do. The
//!   terminal figures aren't plots: their words are an example's output, read above.
//!
//! Two rules so far, the same two functions the pages' rules use:
//!
//! - **A date in prose is in words** (`October 4, 2026`), never ISO (`2026-10-04`). Data keeps
//!   the ISO form: a JSON string that is the date and nothing else, on a line of JSON, and the
//!   plot's title block. A time of day with its zone (`2025-06-21T15:30:00Z`) is not a date
//!   alone and isn't matched, as on the pages.
//! - **No en dash joins two words** (`Clopper–Pearson`); a range of figures keeps its dash.

use std::path::Path;

use roxmltree::{Document, Node};

use crate::site::{iso_dates, joined_pairs};

/// What is wrong with `text`, a line or a passage `hpr` writes for a person: each ISO date that
/// isn't a JSON value of its own on its line ([`is_json_value`]), and each en dash between two
/// words.
pub(crate) fn problems(text: &str) -> Vec<String> {
    let mut problems = Vec::new();
    for (at, date, words) in iso_dates(text) {
        // The date's own line: `iso_dates` gives byte offsets of an ASCII date, so each slice
        // here falls on a character boundary.
        let start = text[..at].rfind('\n').map_or(0, |newline| newline + 1);
        let end = text[at..]
            .find('\n')
            .map_or(text.len(), |newline| at + newline);
        if !is_json_value(&text[start..end], at - start, date.len()) {
            problems.push(format!(
                "`{date}` is an ISO date in prose: write `{words}` (writing.md, On screens: \
                 `October 4, 2026` in prose, `2026-10-04` in tables and data)"
            ));
        }
    }
    for (_, before, after) in joined_pairs(text) {
        problems.push(format!(
            "`{before}–{after}` joins two words with an en dash: write `{before}-{after}` \
             (writing.md, Mechanics: an en dash only in ranges)"
        ));
    }
    problems
}

/// Whether the date of `len` bytes at `at` in `line` is a JSON string that holds the date and
/// nothing else, on a line of JSON. Both must hold:
///
/// - **The string is the date alone:** a quote against each end, with a colon, a list's bracket
///   or comma, or nothing before the opening quote, and a comma, a closing bracket or brace, or
///   nothing after the closing one.
/// - **The line is JSON** ([`is_json`]). A sentence can quote a date after a comma or a colon
///   too (`the catalog's date, "2026-10-28", is older`; `newer than: "2026-10-28"`), and there
///   the date is prose.
fn is_json_value(line: &str, at: usize, len: usize) -> bool {
    let (Some(before), Some(after)) = (
        line[..at].strip_suffix('"'),
        line[at + len..].strip_prefix('"'),
    ) else {
        return false;
    };
    let opens = before
        .trim_end()
        .chars()
        .next_back()
        .is_none_or(|c| matches!(c, ':' | '[' | ','));
    let closes = after
        .trim_start()
        .chars()
        .next()
        .is_none_or(|c| matches!(c, ',' | ']' | '}'));
    opens && closes && is_json(line)
}

/// Whether `line` is a line of JSON as a command prints it: a whole value, or the members of an
/// object without its braces (`"as_of": "2026-10-28"`), with or without the comma that ends the
/// line. A line that opens a list or an object and doesn't close it isn't one, so a date on it
/// fails. `hpr` prints JSON one member to a line (`serde_json::to_string_pretty`), and each
/// such line parses here.
fn is_json(line: &str) -> bool {
    let line = line.trim();
    let line = line.strip_suffix(',').unwrap_or(line);
    let parses = |text: &str| serde_json::from_str::<serde_json::Value>(text).is_ok();
    parses(line) || parses(&format!("{{{line}}}"))
}

/// What is wrong with the messages as the code holds them: [`problems`] of every line of the
/// message census under `root`, each with its file and line.
pub(crate) fn census(root: &Path) -> Result<Vec<String>, String> {
    Ok(in_census(&xtask_voice::messages::census(root)?))
}

/// [`problems`] of every line of every message in `census`, each with its file and line.
fn in_census(census: &[xtask_voice::messages::Census]) -> Vec<String> {
    let mut found = Vec::new();
    for held in census {
        for message in &held.messages {
            for line in &message.lines {
                found.extend(
                    problems(line)
                        .into_iter()
                        .map(|problem| format!("{}:{}: {problem}", message.file, message.line)),
                );
            }
        }
    }
    found
}

/// What is wrong with `block`, an example's output as a terminal shows it: [`problems`] of each
/// line but the command as typed (`$ hpr …`), each with its line's number in the block.
pub(crate) fn output(block: &str) -> Vec<String> {
    block
        .lines()
        .enumerate()
        .filter(|(_, line)| !line.starts_with("$ "))
        .flat_map(|(index, line)| {
            problems(line)
                .into_iter()
                .map(move |problem| format!("line {}: {problem}", index + 1))
        })
        .collect()
}

/// The `id` of the group that holds a plot's title block.
const TITLE_BLOCK: &str = "title-block";

/// What is wrong with the words of `svg`, a figure `hpr` draws: [`problems`] of each `text`,
/// `title` and `desc` element outside the title block, each with the element's words. The
/// `metadata` element, the tool's stamp, is data and isn't read. A figure that isn't XML is the
/// figure check's to refuse, and reads as no words here.
pub(crate) fn figure(svg: &str) -> Vec<String> {
    let Ok(doc) = Document::parse(svg) else {
        return Vec::new();
    };
    let in_title_block = |node: Node<'_, '_>| {
        node.ancestors()
            .any(|above| above.attribute("id") == Some(TITLE_BLOCK))
    };
    doc.descendants()
        .filter(|node| {
            ["text", "title", "desc"]
                .iter()
                .any(|tag| node.has_tag_name(*tag))
        })
        .filter(|node| !in_title_block(*node))
        .flat_map(|node| {
            let words: String = node
                .descendants()
                .filter(Node::is_text)
                .filter_map(|text| text.text())
                .collect();
            problems(&words)
                .into_iter()
                .map(move |problem| format!("\"{}\": {problem}", words.trim()))
                .collect::<Vec<_>>()
        })
        .collect()
}

/// Fails unless the message census under `root` passes [`census`].
pub(crate) fn check(root: &Path) -> Result<(), String> {
    let found = census(root)?;
    if found.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "`hpr`'s messages break a writing rule in {} places:\n  {}",
            found.len(),
            found.join("\n  ")
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_iso_date_in_what_hpr_says_fails() {
        let said = "motor: 1 × H54 (from the bundled catalog, as of 2026-10-28), lit at launch";
        let found = problems(said);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(
            found[0].contains("`2026-10-28`") && found[0].contains("`October 28, 2026`"),
            "{found:?}"
        );
        // In words, it passes.
        assert!(problems(&said.replace("2026-10-28", "October 28, 2026")).is_empty());
        // A sentence inside a JSON string is still a sentence.
        let json = r#"  "trust": "Copied from a curve file, downloaded 2026-10-28, not measured","#;
        assert_eq!(problems(json).len(), 1);
        // Data keeps the ISO form: a JSON value that is the date alone, and a time of day with
        // its zone, which is the form `--time` takes.
        assert!(problems(r#"  "as_of": "2026-10-28","#).is_empty());
        assert!(problems("Open-Meteo at 32.99° N, for 2025-06-21T15:30:00Z").is_empty());
        assert!(problems("in the list built 2026-10-01T07:07:29Z.").is_empty());
        assert!(problems(r#"  "days": ["2026-10-28", "2026-10-29"]"#).is_empty());
        assert!(problems(r#"    "2026-10-28""#).is_empty());
        // A date with only one quote beside it is in a sentence that ends or starts there.
        assert_eq!(problems(r#""note": "as of 2026-10-28""#).len(), 1);
        assert_eq!(problems(r#""note": "2026-10-28 is the day""#).len(), 1);
        // A date quoted inside a sentence is still in the sentence.
        assert_eq!(
            problems(r#"the day "2026-10-28" is the catalog's"#).len(),
            1
        );
        assert_eq!(problems(r#"captured "2026-10-28", they say"#).len(), 1);
        assert_eq!(problems(r#"newer than: "2026-10-28" or so"#).len(), 1);
        // So is one a sentence sets off with a comma, a colon or a bracket, with the sentence
        // ending there or going on: the line isn't JSON.
        for sentence in [
            r#"the catalog's date, "2026-10-28", is older than the cache"#,
            r#"help: newer than: "2026-10-28""#,
            r#"as of ["2026-10-28"]"#,
            r#""2026-10-28", they say"#,
            r#"captured: "2026-10-28","#,
        ] {
            assert_eq!(problems(sentence).len(), 1, "{sentence}");
        }
        // A line of JSON is a whole value or an object's members, whole on the line.
        assert!(problems(r#"{"kind": "catalog", "as_of": "2026-10-28"}"#).is_empty());
        assert!(problems(r#"  "source": {"kind": "catalog", "as_of": "2026-10-28"},"#).is_empty());
        assert_eq!(problems(r#"{"as_of": "2026-10-28", "motors": ["#).len(), 1);
        // In a passage of several lines, each date is judged on its own line.
        let passage = "as of 2026-10-28\n  \"as_of\": \"2026-10-29\",\nand, \"2026-10-30\",";
        let found = problems(passage);
        assert_eq!(found.len(), 2, "{found:?}");
        assert!(found[0].contains("`2026-10-28`") && found[1].contains("`2026-10-30`"));
    }

    #[test]
    fn an_en_dash_between_two_words_in_what_hpr_says_fails() {
        let found = problems("90% bounds are Clopper–Pearson's, over the flights that ran");
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(
            found[0].contains("`Clopper–Pearson`") && found[0].contains("`Clopper-Pearson`"),
            "{found:?}"
        );
        assert!(problems("90% bounds are Clopper-Pearson's").is_empty());
        // A range keeps its dash: figures, or one letter each side.
        assert!(problems("class H (160.01–320 N·s), classes H–O").is_empty());
    }

    #[test]
    fn an_example_s_output_is_read_but_for_the_command_as_typed() {
        let block = "$ hpr motors show H54 --since 2026-10-28\n\
                     How far to trust it. Copied from a curve file, downloaded 2026-10-28.\n\
                     bounds are Clopper–Pearson's\n";
        let found = output(block);
        assert_eq!(found.len(), 2, "{found:?}");
        assert!(found[0].starts_with("line 2: `2026-10-28`"), "{found:?}");
        assert!(
            found[1].starts_with("line 3: `Clopper–Pearson`"),
            "{found:?}"
        );
        assert!(output("$ hpr sim a.ork\napogee  390.1 m (1280 ft)\n").is_empty());
    }

    #[test]
    fn a_plot_s_words_are_read_but_for_its_title_block() {
        let svg = |caption: &str, tip: &str| {
            format!(
                "<svg xmlns=\"http://www.w3.org/2000/svg\">\
                 <metadata>HPR 0.1.0 2026-10-28</metadata>\
                 <title>{tip}</title>\
                 <text x=\"0\" y=\"0\">{caption}</text>\
                 <g id=\"title-block\"><text>MOTOR CATALOG</text>\
                 <text>as of 2026-10-28</text></g></svg>"
            )
        };
        // The title block keeps the ISO date, as a table does.
        assert!(figure(&svg("ALTITUDE · m AGL", "9.12 s: apogee")).is_empty());
        // A caption or a tooltip is prose; a `tspan`'s words are its `text`'s.
        let found = figure(&svg(
            "Motor data <tspan>as of 2026-10-28</tspan>",
            "9.12 s: apogee",
        ));
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(
            found[0].starts_with("\"Motor data as of 2026-10-28\": `2026-10-28`"),
            "{found:?}"
        );
        let found = figure(&svg("ALTITUDE · m AGL", "a Dormand–Prince step"));
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].contains("`Dormand–Prince`"), "{found:?}");
        // A description is read as a caption is.
        let described = svg("ALTITUDE · m AGL", "9.12 s: apogee").replace(
            "<title>",
            "<desc>A flight simulated on 2026-10-28.</desc><title>",
        );
        assert_eq!(figure(&described).len(), 1, "{described}");
    }

    /// The crates' messages, as the census reads them, hold no ISO date and no joined name; and a
    /// census line that held one would be found, with its file and line.
    #[test]
    fn the_messages_hold_no_iso_date_and_no_joined_name() {
        use xtask_voice::messages::{Census, Message};

        let held = Census {
            messages: vec![
                Message {
                    file: "crates/hpr-cli/src/motors.rs".to_owned(),
                    line: 7,
                    error: false,
                    lines: vec![
                        "the bundled catalog reads well".to_owned(),
                        "its files were captured 2026-10-28".to_owned(),
                    ],
                },
                Message {
                    file: "crates/hpr-cli/src/mc.rs".to_owned(),
                    line: 9,
                    error: true,
                    lines: vec!["the bounds are Clopper–Pearson's".to_owned()],
                },
            ],
            ..Census::default()
        };
        let found = in_census(&[held]);
        assert_eq!(found.len(), 2, "{found:?}");
        assert!(
            found[0].starts_with("crates/hpr-cli/src/motors.rs:7: `2026-10-28`"),
            "{found:?}"
        );
        assert!(
            found[1].starts_with("crates/hpr-cli/src/mc.rs:9: `Clopper–Pearson`"),
            "{found:?}"
        );

        let root = crate::designs::root().unwrap();
        check(&root).unwrap();
        // The census is read: it isn't empty, and a line of it that broke a rule would be found.
        let lines: usize = xtask_voice::messages::census(&root)
            .unwrap()
            .iter()
            .flat_map(|held| &held.messages)
            .map(|message| message.lines.len())
            .sum();
        assert!(lines > 1000, "{lines} lines in the census");
    }
}
