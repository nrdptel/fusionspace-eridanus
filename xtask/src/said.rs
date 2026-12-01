//! What `hpr` says, held to the writing rules the site's pages are held to (M0.9g1 to M0.9g3,
//! decision records ADR-389, ADR-390 and ADR-392; issues #973 and #1681).
//!
//! The site check reads Markdown. `hpr`'s own words are in four other places, and each is read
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
//! - **The help text:** every command's `--help`, as its snapshot under the command-line
//!   crate's tests holds it ([`help`], #1682). It comes from doc comments and attributes, which
//!   the census doesn't read, and no example prints it.
//!
//! Five rules so far, the fifth in [`tables`]. The first two are the functions the pages' rules
//! use:
//!
//! - **A date in prose is in words** (`October 4, 2026`), never ISO (`2026-10-04`). Data keeps
//!   the ISO form: a JSON string that is the date and nothing else, on a line of JSON, and the
//!   plot's title block. A time of day with its zone (`2025-06-21T15:30:00Z`) is not a date
//!   alone and isn't matched, as on the pages.
//! - **No en dash joins two words** (`Clopper–Pearson`); a range of figures keeps its dash.
//! - **One colon to a sentence** ([`colon_problems`], ADR-389 §4, ADR-390 §1 and §2). A diagnostic's label
//!   (`error:`, `warning:`, `note:`, `help:`) isn't part of its sentence. A clock time's colons,
//!   an address's and a name's aren't punctuation. The prefix that names an input
//!   (`flight.csv: line 3: …`) counts. A line of JSON is read by its strings.
//! - **A role's name spelled out where its short name is first used** (`range safety officer
//!   (RSO)`; #1681), read in each example's output whole, as a page is
//!   ([`crate::site::first_unspelled`]). The census and the plots aren't read for it: a message
//!   or a label is only ever seen inside an output.
//! - **A column of numbers has a head with a label and a unit** ([`tables`], ADR-392), in each
//!   table an example prints ([`output_tables`]) and a plot draws ([`figure_tables`]), by the
//!   function the pages' tables go through.

use std::path::Path;

use roxmltree::{Document, Node};

use crate::site::{first_unspelled, iso_dates, joined_pairs, unspelled};

pub(crate) mod tables;

/// What is wrong with `text`, a line or a passage `hpr` writes for a person: each ISO date that
/// isn't a JSON value of its own on its line ([`is_json_value`]), each en dash between two
/// words, and each sentence with two or more colons ([`colon_problems`]).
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
    problems.extend(colon_problems(text));
    problems
}

/// The labels a diagnostic opens with. The terminal sets one apart from its sentence in weight
/// and color, as a table sets a head apart, so its colon isn't the sentence's (ADR-389 §4).
const LABELS: [&str; 4] = ["error:", "warning:", "note:", "help:"];

/// What is wrong with `text` by the colon rule: each sentence with two or more colons (ADR-389
/// §4; `writing.md`, *One colon to a sentence*). `text` is read a line at a time, and a line is
/// read as [`sentences`] gives them. A line of JSON is data: only its strings are read, each as
/// a line.
pub(crate) fn colon_problems(text: &str) -> Vec<String> {
    let mut problems = Vec::new();
    for line in text.lines() {
        let read = json_strings(line).unwrap_or_else(|| vec![line.to_owned()]);
        for passage in &read {
            for sentence in sentences(passage) {
                let colons = colons(sentence);
                if colons >= 2 {
                    problems.push(format!(
                        "\"{}\" has {colons} colons in one sentence: keep one, and make the rest \
                         a comma, a bracket or a sentence of its own (writing.md, One colon to a \
                         sentence)",
                        sentence.trim()
                    ));
                }
            }
        }
    }
    problems
}

/// The strings of `line` if it is a line of JSON ([`is_json`]), each a passage of its own, and
/// none if it holds no string; `None` if it isn't JSON. A key is a name, not a sentence, and
/// isn't read.
fn json_strings(line: &str) -> Option<Vec<String>> {
    fn walk(value: &serde_json::Value, found: &mut Vec<String>) {
        match value {
            serde_json::Value::String(text) => found.push(text.clone()),
            serde_json::Value::Array(items) => items.iter().for_each(|item| walk(item, found)),
            serde_json::Value::Object(members) => members.values().for_each(|v| walk(v, found)),
            _ => {}
        }
    }
    let trimmed = line.trim();
    let trimmed = trimmed.strip_suffix(',').unwrap_or(trimmed);
    let parsed = serde_json::from_str::<serde_json::Value>(trimmed)
        .or_else(|_| serde_json::from_str::<serde_json::Value>(&format!("{{{trimmed}}}")));
    let value = parsed.ok()?;
    // A bare string on its own line (`"a note: one"`) is still a line of JSON, read whole.
    let mut found = Vec::new();
    walk(&value, &mut found);
    Some(found)
}

/// The sentences of `line`, by ADR-389 §4's and ADR-390 §2's reading: a sentence ends at a line's end or at a
/// `.`, `?` or `!` with a space after it, and a diagnostic's label ([`LABELS`]) isn't part of the
/// sentence it opens. A point inside a figure (`0.52 s`) has no space after it and ends nothing.
/// An abbreviation's point (`e.g. `) ends a sentence here too: that can split a sentence and
/// miss a colon, never add one.
fn sentences(line: &str) -> Vec<&str> {
    let mut line = line.trim_start();
    if let Some(label) = LABELS.iter().find(|label| line.starts_with(*label)) {
        line = &line[label.len()..];
    }
    let mut found = Vec::new();
    let mut start = 0;
    let mut chars = line.char_indices().peekable();
    while let Some((at, c)) = chars.next() {
        if matches!(c, '.' | '?' | '!')
            && chars.peek().is_some_and(|(_, next)| next.is_whitespace())
        {
            found.push(&line[start..=at]);
            start = at + 1;
        }
    }
    found.push(&line[start..]);
    found.retain(|sentence| !sentence.trim().is_empty());
    found
}

/// How many colons in `sentence` are punctuation (ADR-389 §4, ADR-390 §1). These aren't:
///
/// - **A clock time's, an address's or a name's:** a letter, a digit, a colon or a slash right
///   against it on each side (`15:30:00`, `https://`, `arXiv:1109.4448`, `f64::MAX`,
///   `hh:mm:ss`). A colon that ends a sentence's clause has a space or the line's end after it.
/// - **A time the code formats, as the census reads it:** a code word on each side
///   (`{h:02}:{m:02}`; the census sets each placeholder off with spaces,
///   [`xtask_voice::voice::CODE`]).
///
/// The census can't tell `{h}:{m}` from `{a}: {b}`, so a real colon between two placeholders
/// passes in a literal (ADR-390 §1); a run's output shows it with its values.
fn colons(sentence: &str) -> usize {
    use xtask_voice::voice::CODE;
    let chars: Vec<char> = sentence.chars().collect();
    let mut count = 0;
    for (at, &c) in chars.iter().enumerate() {
        if c != ':' {
            continue;
        }
        let before = at.checked_sub(1).map(|i| chars[i]);
        let after = chars.get(at + 1).copied();
        let codes = chars[..at].iter().rev().find(|c| **c != ' ') == Some(&CODE)
            && chars[at + 1..].iter().find(|c| **c != ' ') == Some(&CODE);
        let joined =
            |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == ':' || c == '/');
        let inside = joined(before) && joined(after);
        if !(codes || inside) {
            count += 1;
        }
    }
    count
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
///
/// The block is also read whole for the role names (#1681): an example's output is read on its
/// own, as a page is, so each spells a role out where it first uses its short name
/// ([`first_unspelled`]).
pub(crate) fn output(block: &str) -> Vec<String> {
    let mut found: Vec<String> = block
        .lines()
        .enumerate()
        .filter(|(_, line)| !line.starts_with("$ "))
        .flat_map(|(index, line)| {
            problems(line)
                .into_iter()
                .map(move |problem| format!("line {}: {problem}", index + 1))
        })
        .collect();
    // The command as typed is blanked, not dropped, so each line keeps its number.
    let said: Vec<&str> = block
        .lines()
        .map(|line| if line.starts_with("$ ") { "" } else { line })
        .collect();
    let said = said.join("\n");
    for (at, short, full) in first_unspelled(&said) {
        let line = said[..at].matches('\n').count() + 1;
        found.push(format!("line {line}: {}", unspelled(short, full)));
    }
    found
}

/// What is wrong with the tables in `block`, an example's output whose head lines are `heads`
/// (line numbers in the block from 0, as [`tables::styled`] finds them): each column of numbers
/// whose head lacks a label or a unit ([`tables::Table::problems`]), and each line that reads
/// as a row with no head over it ([`tables::unheaded`]). M0.9g3, #973.
pub(crate) fn output_tables(block: &str, heads: &[usize]) -> Vec<String> {
    let mut found: Vec<String> = tables::printed(block, heads)
        .iter()
        .flat_map(|table| {
            table
                .problems()
                .into_iter()
                .map(move |problem| format!("line {}: the table's {problem}", table.line))
        })
        .collect();
    found.extend(tables::unheaded(block, heads));
    found
}

/// What is wrong with the tables `svg`, a plot, draws: each column of numbers whose head lacks a
/// label or a unit ([`tables::drawn`], [`tables::Table::problems`]), each named by its table's
/// first head. M0.9g3, #973.
pub(crate) fn figure_tables(svg: &str) -> Vec<String> {
    tables::drawn(svg)
        .iter()
        .flat_map(|table| {
            let first = table.heads.first().cloned().unwrap_or_default();
            table
                .problems()
                .into_iter()
                .map(move |problem| format!("the table headed \"{first}\": {problem}"))
        })
        .collect()
}

/// Where the command-line crate's tests keep each command's `--help`, one file a command.
const HELP: &str = "crates/hpr-cli/tests/help";

/// The notes clap adds in brackets after an option's description. They are its values, not
/// prose, as the voice check reads them (`xtask_voice::voice`, `HELP_NOTES`).
const HELP_NOTES: [&str; 4] = ["default: ", "possible values: ", "aliases: ", "env: "];

/// The line clap opens a list of an option's values with.
const HELP_VALUES: &str = "Possible values:";

/// What is wrong with `help`, a command's `--help` as clap lays it out: what [`output`] finds in
/// it, each line read as a line of an example's output is (#1682). Neither the census nor an
/// example reads the help: it comes from doc comments and attributes, and no example prints it.
///
/// Three things clap sets are code here. The first two are code to the voice check too
/// (`xtask_voice::voice`, and `writing.md` where it says how a command's help is held); the
/// third is this check's own:
///
/// - **A bracketed note at a line's end** (`[default: auto] [possible values: auto, always,
///   never]`, [`HELP_NOTES`]): an option's values. The line before the note is read.
/// - **An example command** (a line that starts `hpr ` under `Examples:`): the reader's input,
///   as the command as typed is in an example's output. The whole line is left out.
/// - **The name that opens a value's line** in a list of values (`- barometer: A barometer's
///   reading: …` under `Possible values:`). Clap writes the name and its colon, as it writes an
///   option's name, so that colon isn't the sentence's. The line after the name is read.
///
/// Every other line is read whole: the `Usage:` line, the section titles and the names of
/// options and commands too, which the voice check leaves out.
pub(crate) fn help_problems(help: &str) -> Vec<String> {
    let mut section = "";
    let mut values = false;
    let read: Vec<String> = help
        .lines()
        .map(|line| {
            let text = line.trim();
            if line.starts_with(|c: char| !c.is_whitespace())
                && let Some(title) = text.strip_suffix(':').filter(|title| !title.contains(' '))
            {
                section = title;
            }
            let value = values && text.starts_with("- ");
            values = text == HELP_VALUES || value;
            if section == "Examples" && text.starts_with("hpr ") {
                return String::new();
            }
            let mut text = text;
            while text.ends_with(']') {
                let Some(open) = text.rfind('[') else {
                    break;
                };
                if !HELP_NOTES
                    .iter()
                    .any(|note| text[open + 1..].starts_with(note))
                {
                    break;
                }
                text = text[..open].trim_end();
            }
            // A value's name ends at its colon, which clap follows with a space or nothing.
            if value
                && let Some((name, said)) = text
                    .strip_prefix("- ")
                    .and_then(|rest| rest.split_once(':'))
                && !name.contains(char::is_whitespace)
                && (said.is_empty() || said.starts_with(' '))
            {
                return said.to_owned();
            }
            text.to_owned()
        })
        .collect();
    // Each line keeps its number: a line left out is blank, not dropped.
    output(&read.join("\n"))
}

/// What is wrong with the help snapshots under `root` ([`HELP`]): [`help_problems`] of each,
/// with its file's name. An error if the folder can't be read or holds no snapshot, so a moved
/// folder fails instead of passing unread.
pub(crate) fn help(root: &Path) -> Result<Vec<String>, String> {
    let folder = root.join(HELP);
    let failed = |error: std::io::Error| format!("{}: {error}", folder.display());
    let mut paths = Vec::new();
    for entry in std::fs::read_dir(&folder).map_err(failed)? {
        let path = entry.map_err(failed)?.path();
        if path
            .extension()
            .is_some_and(|extension| extension == "help")
        {
            paths.push(path);
        }
    }
    if paths.is_empty() {
        return Err(format!("{}: no help snapshot to read", folder.display()));
    }
    paths.sort();
    let mut found = Vec::new();
    for path in paths {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        let text =
            std::fs::read_to_string(&path).map_err(|error| format!("{HELP}/{name}: {error}"))?;
        found.extend(
            help_problems(&text)
                .into_iter()
                .map(|problem| format!("{HELP}/{name}: {problem}")),
        );
    }
    Ok(found)
}

/// The `id` of the group that holds a plot's title block.
const TITLE_BLOCK: &str = "title-block";

/// What is wrong with the words of `svg`, a figure `hpr` draws: [`problems`] of each `text`,
/// `title` and `desc` element outside the title block, each with the element's words. The
/// `metadata` element, the tool's stamp, is data and isn't read. A figure that isn't XML is the
/// figure check's to refuse, and reads as no words here.
///
/// An element's words are read two ways (#1682), since a `tspan` can be a part of a line or a
/// line of its own. Joined with nothing between, a name set in two spans is one word
/// (`Clopper–` and `Pearson`). Joined with a space, a line that ends in a date is apart from
/// the line after it: `2026-10-28` and `Apogee` would read `2026-10-28Apogee` joined, and the
/// letter would hide the date. Neither reading sees a date that is itself split over two spans
/// and then followed by a line that opens with a letter (`2026-10-`, `28`, `Apogee`).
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
            let spans: Vec<&str> = node
                .descendants()
                .filter(Node::is_text)
                .filter_map(|text| text.text())
                .collect();
            let joined = spans.concat();
            let apart = spans.join(" ");
            let first = problems(&joined);
            // A date or a joined name both readings find reads the same in each, and is said
            // once. A sentence with two colons is quoted in its problem, so one whose words
            // differ between the readings is said for each. A problem is said as many times as
            // the reading that finds it more often finds it (#1689): each of the first
            // reading's problems stands for one of the second's that reads the same. The count
            // can still be low, never zero: a date written twice, one copy split over two spans
            // and the other followed by a line that opens with a letter, is one problem to
            // each reading, said once.
            let mut unmatched = first.clone();
            let second: Vec<String> = problems(&apart)
                .into_iter()
                .filter(
                    |problem| match unmatched.iter().position(|said| said == problem) {
                        Some(at) => {
                            unmatched.swap_remove(at);
                            false
                        }
                        None => true,
                    },
                )
                .collect();
            let said = |words: &str, problem: &String| format!("\"{}\": {problem}", words.trim());
            first
                .iter()
                .map(|problem| said(&joined, problem))
                .chain(second.iter().map(|problem| said(&apart, problem)))
                .collect::<Vec<_>>()
        })
        .collect()
}

/// Fails unless the message census under `root` passes [`census`] and the help snapshots pass
/// [`help`].
pub(crate) fn check(root: &Path) -> Result<(), String> {
    check_with(root, root)
}

/// [`check`], the help snapshots read under `help_root`. Its own function so a test can show
/// that a snapshot with a wrong word fails the check (#1682): the committed snapshots are
/// clean, so no run would notice the reading gone.
fn check_with(root: &Path, help_root: &Path) -> Result<(), String> {
    let mut found = census(root)?;
    found.extend(help(help_root)?);
    if found.is_empty() {
        Ok(())
    } else {
        let places = if found.len() == 1 { "place" } else { "places" };
        Err(format!(
            "`hpr`'s messages and help break a writing rule in {} {places}:\n  {}",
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
        // (Not JSON, the line is a sentence, whose two colons the colon rule fails too.)
        let open = problems(r#"{"as_of": "2026-10-28", "motors": ["#);
        assert_eq!(
            open.iter().filter(|p| p.contains("is an ISO date")).count(),
            1,
            "{open:?}"
        );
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

    #[test]
    fn a_sentence_with_two_colons_in_what_hpr_says_fails() {
        let found = problems("drag: issue #67: a cone-like nose's pressure drag reads high");
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(
            found[0].contains("has 2 colons in one sentence"),
            "{found:?}"
        );
        assert!(
            problems("drag, issue #67: a cone-like nose's pressure drag reads high").is_empty()
        );
        // A diagnostic's label isn't part of its sentence; the prefix that names an input is.
        assert!(problems("error: couldn't read flight.csv: no such file").is_empty());
        assert_eq!(
            problems("warning: flight.csv: line 3: a bad value").len(),
            1
        );
        assert_eq!(problems("help: flight.csv: line 3: a bad value").len(), 1);
        // A clock time's colons, an address's and a name's aren't punctuation.
        for one in [
            "the hour: 2025-06-21T15:30:00Z, as `--time` takes it",
            "the page: https://hpr.fusionspace.co/fly-your-ork.html",
            "arXiv:1109.4448 gives the bound: 3",
            "the variable's bound: within f64::MAX/4",
            "reference time in the file is not hh:mm:ss: it reads 7",
            "9.12 s: apogee",
        ] {
            assert!(problems(one).is_empty(), "{one}");
        }
        // Each sentence is judged alone: a point with a space after it ends one, and so does a
        // line's end.
        assert!(problems("apogee: 390 m. Burnout: 1.2 s! Why: none? Rail: 2 m.").is_empty());
        assert!(problems("apogee: 390 m\nburnout: 1.2 s").is_empty());
        assert_eq!(problems("apogee: 390.1 m: high").len(), 1);
        // A line of JSON is read by its strings; its keys are names.
        assert_eq!(problems(r#"  "note": "drag: issue #67: a cone","#).len(), 1);
        assert!(problems(r#"  "note": "drag, issue #67: a cone","#).is_empty());
        assert!(problems(r#"{"kind": "catalog", "as_of": "2026-10-28"}"#).is_empty());
        assert_eq!(problems(r#"["a: b: c", "d"]"#).len(), 1);
        // A line of JSON with no string holds no sentence: its keys' colons aren't read.
        assert!(problems(r#"{"apogee_m": 390.1, "burnout_s": 1.2}"#).is_empty());
        assert!(problems(r#"  "apogee_m": 390.1, "burnout_s": 1.2,"#).is_empty());
        // The census reads a placeholder as a code word set off with spaces: one on each side of
        // a colon is a time the code formats; one on a side alone is not.
        let code = xtask_voice::voice::CODE;
        assert!(problems(&format!("{code} : {code} : {code} UTC")).is_empty());
        assert_eq!(
            problems(&format!("{code} : not a weather profile: {code}")).len(),
            1
        );
    }

    #[test]
    fn an_example_s_output_holds_one_colon_to_a_sentence_and_spells_a_role_out() {
        let block = "$ hpr sim a.ork\n\
                     warning: drag: issue #67: reads high\n\
                     the altimeter's reading is the one to log, and the RSO decides.\n";
        let found = output(block);
        assert_eq!(found.len(), 2, "{found:?}");
        assert!(
            found[0].starts_with("line 2: \"drag: issue #67: reads high\""),
            "{found:?}"
        );
        assert!(
            found[1].starts_with("line 3: `RSO` is used before"),
            "{found:?}"
        );
        // Spelled out at its first use, the short name may follow; the command as typed isn't
        // read, nor counted as a first use.
        let spelled = "$ hpr sim --note RSO a.ork\n\
                       the range safety officer (RSO) decides.\n\
                       the RSO decides.\n";
        assert!(output(spelled).is_empty(), "{:?}", output(spelled));
        assert!(output("$ hpr sim a.ork\nthe range safety officer decides.\n").is_empty());
    }

    #[test]
    fn a_plot_s_words_hold_one_colon_to_a_sentence() {
        let svg = |tip: &str| {
            format!(
                "<svg xmlns=\"http://www.w3.org/2000/svg\"><title>{tip}</title>\
                 <g id=\"title-block\"><text>MOTOR: H54: FROM THE CATALOG</text></g></svg>"
            )
        };
        assert!(figure(&svg("liftoff at 0.00 s; rail exit at 0.12 s")).is_empty());
        let found = figure(&svg("0.00 s: liftoff; 0.12 s: rail exit"));
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(
            found[0].contains("has 2 colons in one sentence"),
            "{found:?}"
        );
    }

    /// The crates' messages, as the census reads them, hold one colon to a sentence; and a census
    /// line that held two would be found, with its file and line.
    #[test]
    fn the_messages_hold_one_colon_to_a_sentence() {
        use xtask_voice::messages::{Census, Message};

        let held = Census {
            messages: vec![Message {
                file: "crates/hpr-cli/src/sim.rs".to_owned(),
                line: 820,
                error: true,
                lines: vec![
                    format!("{} : not a weather profile: {}", CODE_WORD, CODE_WORD),
                    format!("{} is not a weather profile: {}", CODE_WORD, CODE_WORD),
                ],
            }],
            ..Census::default()
        };
        let found = in_census(&[held]);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(
            found[0].starts_with("crates/hpr-cli/src/sim.rs:820: \""),
            "{found:?}"
        );
        assert!(found[0].contains("has 2 colons"), "{found:?}");
        let root = crate::designs::root().unwrap();
        let colons: Vec<String> = xtask_voice::messages::census(&root)
            .unwrap()
            .iter()
            .flat_map(|held| &held.messages)
            .flat_map(|message| &message.lines)
            .flat_map(|line| colon_problems(line))
            .collect();
        assert!(colons.is_empty(), "{colons:#?}");
    }

    /// A placeholder as the census reads it.
    const CODE_WORD: char = xtask_voice::voice::CODE;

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

    /// The help text is what `hpr` says too (#1682). Each help snapshot the command-line
    /// crate's tests hold to the commands is read as an example's output is, and none breaks a
    /// rule.
    #[test]
    fn the_help_text_is_read_and_breaks_no_rule() {
        let root = crate::designs::root().unwrap();
        assert_eq!(help(&root).unwrap(), Vec::<String>::new());
        let snapshots = std::fs::read_dir(root.join(HELP))
            .unwrap()
            .filter(|entry| {
                entry
                    .as_ref()
                    .unwrap()
                    .path()
                    .extension()
                    .is_some_and(|extension| extension == "help")
            })
            .count();
        assert!(snapshots >= 22, "{snapshots} help snapshots under {HELP}");
        // A folder with no snapshot is an error, not a pass.
        let empty = tempfile::tempdir().unwrap();
        assert!(help(empty.path()).is_err());
        std::fs::create_dir_all(empty.path().join(HELP)).unwrap();
        let error = help(empty.path()).unwrap_err();
        assert!(error.ends_with("no help snapshot to read"), "{error}");
        // A snapshot that breaks a rule is found, with its file and its line.
        std::fs::write(
            empty.path().join(HELP).join("hpr-new.help"),
            "Does a new thing\n\nUsage: hpr new\n\nOptions:\n      --since <DAY>\n          Only \
             files captured since 2026-10-28\n",
        )
        .unwrap();
        let found = help(empty.path()).unwrap();
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(
            found[0].starts_with(&format!("{HELP}/hpr-new.help: line 7: `2026-10-28`")),
            "{found:?}"
        );
        // The check that `cargo xtask cli --check` runs reads the snapshots: it passes on the
        // committed ones and fails on this one, by name.
        check_with(&root, &root).unwrap();
        let error = check_with(&root, empty.path()).unwrap_err();
        assert!(
            error.contains(&format!("{HELP}/hpr-new.help: line 7: `2026-10-28`")),
            "{error}"
        );
    }

    #[test]
    fn a_help_s_lines_are_read_but_for_what_clap_sets() {
        let help = "\
Flies a design, as Clopper–Pearson would

Usage: hpr sim [OPTIONS] <DESIGN>

Options:
      --color <WHEN>
          Whether to color the output: on a terminal, the default [default: auto] [possible values: auto, always, never]

      --height <KIND>
          What the height is: the pad's: a guess

          Possible values:
          - barometer:      A barometer's reading: the standard atmosphere's altitude
          - height-climbed: A height climbed: by a GPS receiver: or an integral
          - gps

      --since <DAY>
          - note: files captured since 2026-10-28: a day [env: HPR_SINCE=]

Examples:
  The flight of 2026-10-04:
  hpr sim a.ork --time 2026-10-04T15:30:00Z --since 2026-10-04
";
        let found = help_problems(help);
        let starts = [
            "line 1: `Clopper–Pearson` joins two words",
            // A description's own two colons fail; clap's notes after one colon don't (line 7).
            "line 10: \"What the height is: the pad's: a guess\" has 2 colons",
            // A value's name isn't its sentence's (line 13); its words are held (line 14).
            "line 14: \"A height climbed: by a GPS receiver: or an integral\" has 2 colons",
            // Outside a list of values, a line that opens `- note:` is a sentence.
            "line 18: `2026-10-28` is an ISO date in prose",
            "line 18: \"- note: files captured since 2026-10-28: a day\" has 2 colons",
            // A caption is prose; the command under it is the reader's input (line 22).
            "line 21: `2026-10-04` is an ISO date in prose",
        ];
        assert_eq!(found.len(), starts.len(), "{found:#?}");
        for (found, start) in found.iter().zip(starts) {
            assert!(found.starts_with(start), "{found}\n  wanted: {start}");
        }
        // A value's line that is a note alone, or a dash alone, is read without a fault.
        let bare = "Options:\n      --a <A>\n          Possible values:\n          - [env: X]\n          -\n";
        assert_eq!(help_problems(bare), Vec::<String>::new());
        // The fourth rule, a role's short name before it is spelled out (#1681), reads a help
        // as it reads an example's output: whole, the first use spelled out (#1689).
        let role = "Usage: hpr waiver [OPTIONS]\n\nOptions:\n      --note <TEXT>\n          A note the RSO reads\n";
        let found = help_problems(role);
        assert_eq!(found.len(), 1, "{found:#?}");
        assert!(
            found[0].starts_with("line 5: `RSO` is used before"),
            "{}",
            found[0]
        );
        let spelled = role.replace("the RSO reads", "the range safety officer (RSO) reads");
        assert_eq!(help_problems(&spelled), Vec::<String>::new());
    }

    /// A scratch workspace for the checks' forwarding calls: a git repository whose census
    /// crates each hold one file with `message` in it, and whose help folder holds one
    /// snapshot, `help`. The census reads tracked files, so each is added.
    fn scratch_workspace(message: &str, help: &str) -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        for name in xtask_voice::messages::CRATES {
            let src = root.join("crates").join(name).join("src");
            std::fs::create_dir_all(&src).unwrap();
            std::fs::write(
                src.join("lib.rs"),
                format!("/// Says it.\npub fn say() -> &'static str {{\n    \"{message}\"\n}}\n"),
            )
            .unwrap();
        }
        std::fs::create_dir_all(root.join(HELP)).unwrap();
        std::fs::write(root.join(HELP).join("hpr-new.help"), help).unwrap();
        for args in [&["init", "-q"][..], &["add", "-A"]] {
            // The repository's own git helper, so a `GIT_DIR` or `GIT_INDEX_FILE` a hook
            // exports can't point `git add` at the real index.
            let status = crate::refs::tool::git(root).args(args).status().unwrap();
            assert!(status.success(), "git {args:?}");
        }
        dir
    }

    /// `said::check` reads the census and the help under the root it is given, and
    /// `cli::check` runs it first (#1689): dropping either forwarding call fails here, where a
    /// run on the committed tree, which is clean, would pass.
    #[test]
    fn the_checks_forward_to_the_census_and_the_help() {
        let clean_help = "Does a new thing\n\nUsage: hpr new\n";
        let wrong_help = "Does a new thing\n\nUsage: hpr new\n\nOptions:\n      --since <DAY>\n          Only files captured since 2026-10-28\n";
        let clean_message = "Flies the rocket to its apogee.";
        let wrong_message = "Flies the rocket as of 2026-10-04.";
        let clean = scratch_workspace(clean_message, clean_help);
        check(clean.path()).unwrap();
        let census_wrong = scratch_workspace(wrong_message, clean_help);
        let error = check(census_wrong.path()).unwrap_err();
        assert!(
            error.contains("crates/hpr-cli/src/lib.rs:3: `2026-10-04` is an ISO date"),
            "{error}"
        );
        let help_wrong = scratch_workspace(clean_message, wrong_help);
        let error = check(help_wrong.path()).unwrap_err();
        assert!(
            error.contains(&format!("{HELP}/hpr-new.help: line 7: `2026-10-28`")),
            "{error}"
        );
        // `cargo xtask cli --check` refuses the wrong help by this check's words, before it
        // reads the examples the scratch workspace doesn't have.
        let error = crate::cli::check(help_wrong.path()).unwrap_err();
        assert!(
            error.starts_with("`hpr`'s messages and help break a writing rule in 1 place:"),
            "{error}"
        );
        assert!(
            error.contains(&format!("{HELP}/hpr-new.help: line 7: `2026-10-28`")),
            "{error}"
        );
        // On the clean workspace it gets past this check and fails on what it reads next.
        let error = crate::cli::check(clean.path()).unwrap_err();
        assert!(!error.contains("break a writing rule"), "{error}");
    }

    /// A `tspan` can be a part of a line or a line of its own, so a `text`'s words are read
    /// both ways (#1682): a date that ends one line isn't hidden by the next line's first
    /// letter, and a name set in two spans is still one word.
    #[test]
    fn a_plot_s_spans_are_read_joined_and_apart() {
        let svg = |text: &str| {
            format!("<svg xmlns=\"http://www.w3.org/2000/svg\"><text>{text}</text></svg>")
        };
        let lines = svg(
            "<tspan x=\"0\">Motor data as of 2026-10-28</tspan><tspan x=\"0\" dy=\"12\">Apogee at 9.12 s</tspan>",
        );
        // Joined, the words read `2026-10-28Apogee`, which is no date.
        assert!(iso_dates("Motor data as of 2026-10-28Apogee at 9.12 s").is_empty());
        let found = figure(&lines);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(
            found[0].starts_with(
                "\"Motor data as of 2026-10-28 Apogee at 9.12 s\": `2026-10-28` is an ISO date"
            ),
            "{found:?}"
        );
        let name = svg("the bounds are Clopper–<tspan>Pearson</tspan>'s");
        let found = figure(&name);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].contains("`Clopper–Pearson` joins"), "{found:?}");
        // A date both readings find is said once, and a date written twice is said twice.
        let both = svg("as of <tspan>2026-10-28</tspan> <tspan>it flew</tspan>");
        assert_eq!(figure(&both).len(), 1, "{:?}", figure(&both));
        let twice = svg("from 2026-10-28 <tspan>to 2026-10-28</tspan>");
        assert_eq!(figure(&twice).len(), 2, "{:?}", figure(&twice));
        // The same date twice, one of them hidden from the joined reading by the next line's
        // first letter: the apart reading finds it twice and the joined once, and both are said
        // (#1689).
        let hidden = svg(
            "<tspan x=\"0\">from 2026-10-28</tspan><tspan x=\"0\" dy=\"12\">Apogee 2026-10-28</tspan>",
        );
        assert_eq!(
            problems("from 2026-10-28Apogee 2026-10-28").len(),
            1,
            "the joined reading sees one date"
        );
        let found = figure(&hidden);
        assert_eq!(found.len(), 2, "{found:?}");
        assert!(
            found
                .iter()
                .all(|problem| problem.contains("`2026-10-28` is an ISO date"))
        );
        // Twice in the joined reading and once apart is said twice too.
        let joined_twice = svg("2026-10-<tspan>28 and 2026-10-28</tspan>");
        assert_eq!(problems("2026-10- 28 and 2026-10-28").len(), 1);
        assert_eq!(
            figure(&joined_twice).len(),
            2,
            "{:?}",
            figure(&joined_twice)
        );
        // Clean words pass both ways.
        assert!(figure(&svg("ALTITUDE <tspan>m AGL</tspan>")).is_empty());
    }
}
