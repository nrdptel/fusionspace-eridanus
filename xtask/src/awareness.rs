//! The awareness table (ADR-275): the dated, sourced rows the notice strip and the footer's
//! notice line choose from, in `theme/awareness.toml`, and their copy in `theme/awareness.js`,
//! the script that chooses in the reader's browser.
//!
//! [`problems`] keeps the table true, as ADR-275 §5 asks: a row fails without its organizer's
//! page, a year after the day it was checked (its stale-after date), with a window that doesn't
//! parse, with a banner over 90 characters or a footer line over 120, or with an exclamation
//! mark. `cargo xtask awareness` writes the checked rows into the script, each window already
//! parsed, so the script reads no window text of its own; a test fails a script whose rows
//! aren't the table's.
//!
//! Two pages go stale the same way: [`READ_PAGES`] list outside services and programs, each read
//! on its organizer's own page on a day the page's note names. [`unread_pages`] fails a page a
//! year after that day (ADR-469 §4).

use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::HashSet;
use std::fs;
use std::path::Path;

/// The command's line in `cargo xtask help`.
pub(crate) const USAGE: &str =
    "  awareness                Check theme/awareness.toml (ADR-275) and write its rows into
                           theme/awareness.js, the notice strip's script";

/// The table, under the repository's root.
const TABLE: &str = "theme/awareness.toml";
/// The script that holds the table's rows, under the repository's root.
const SCRIPT: &str = "theme/awareness.js";
/// The lines the rows sit between in [`SCRIPT`].
const BEGIN: &str = "  // The table's rows, written by `cargo xtask awareness`: begin.";
const END: &str = "  // The table's rows: end.";
/// The longest banner, in characters (ADR-275 §1).
const BANNER_MAX: usize = 90;
/// The longest footer line, in characters.
const FOOTER_MAX: usize = 120;
/// How long a row stays true after the day it was checked (ADR-275 §5: a year).
const STALE_AFTER_DAYS: i64 = 365;
/// The pages that list outside services or programs, under the repository's root. Each one's note,
/// `How far to trust it.`, names the day its rows were read.
const READ_PAGES: [&str; 2] = ["docs/getting-involved.md", "docs/help.md"];
/// The regions a row may name.
const REGIONS: [&str; 5] = ["INTL", "US", "CA", "UK", "AU"];
/// The groups a row may be in, the nearest the project first: the order breaks a tie between
/// windows of one width after an international row beats a regional one (ADR-275 §1).
pub(crate) const GROUPS: [&str; 6] = [
    "safety",
    "space",
    "access",
    "health",
    "environment",
    "heritage",
];
/// The days of the week as a window names them, Sunday first, as JavaScript's `getUTCDay` counts.
const WEEKDAYS: [&str; 7] = ["sun", "mon", "tue", "wed", "thu", "fri", "sat"];

/// The table as `theme/awareness.toml` holds it.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Table {
    row: Vec<Row>,
}

/// One observance.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Row {
    /// Its name in the script and in the reader's browser, where closing it is kept.
    id: String,
    /// Its name.
    name: String,
    /// When it shows, as [`parse_window`] reads it.
    window: String,
    /// Where it is observed: `INTL` or the countries.
    region: Vec<String>,
    /// One of [`GROUPS`].
    group: String,
    /// A solemn day stands alone (ADR-275 §2).
    #[serde(default)]
    solemn: bool,
    /// The banner, if it takes one; a row without one shows only in the footer.
    banner: Option<String>,
    /// The footer line.
    footer: String,
    /// What the line links to: an `https://` address, or a page of the site (`help.html`).
    link: String,
    /// The page the row was read on.
    source: String,
    /// The day the row was last read there.
    checked: toml::value::Datetime,
    /// `S` for a row read only on a secondary page or an archive copy, as the calendar note marks
    /// it; left out for every other row.
    #[serde(default)]
    mark: Option<String>,
}

/// When a row shows, each year or in one year only.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Window {
    /// One day, by month and day: shown from two days before through the day.
    Day(u32, u32),
    /// From one month and day through another, which may cross the new year.
    Span((u32, u32), (u32, u32)),
    /// The `n`th weekday of a month, `n` 1 to 4 or -1 for the last; the weekday Sunday 0.
    Nth { n: i32, weekday: u32, month: u32 },
}

/// A row's window: each year, or in the year given.
#[derive(Debug, Clone, PartialEq, Eq)]
struct When {
    year: Option<i64>,
    window: Window,
}

/// The days in `month` of a leap year: a window may name February 29.
fn month_days(month: u32) -> Option<u32> {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => Some(31),
        4 | 6 | 9 | 11 => Some(30),
        2 => Some(29),
        _ => None,
    }
}

/// `MM` as a month, 1 to 12.
fn month(text: &str) -> Result<u32, String> {
    let ok = text.len() == 2 && text.bytes().all(|b| b.is_ascii_digit());
    let month: u32 = text
        .parse()
        .ok()
        .filter(|_| ok)
        .ok_or_else(|| format!("`{text}` isn't a month as MM"))?;
    month_days(month)
        .map(|_| month)
        .ok_or_else(|| format!("`{text}` isn't a month"))
}

/// `MM-DD` as a month and a day of it.
fn month_day(text: &str) -> Result<(u32, u32), String> {
    let (m, d) = text
        .split_once('-')
        .ok_or_else(|| format!("`{text}` isn't a day as MM-DD"))?;
    let month = month(m)?;
    let ok = d.len() == 2 && d.bytes().all(|b| b.is_ascii_digit());
    let day: u32 = d
        .parse()
        .ok()
        .filter(|_| ok)
        .ok_or_else(|| format!("`{text}` isn't a day as MM-DD"))?;
    let last = month_days(month).unwrap_or(0);
    if (1..=last).contains(&day) {
        Ok((month, day))
    } else {
        Err(format!("`{text}` isn't a day of the calendar"))
    }
}

/// `YYYY-MM-DD` as a year and a month and day, if it is a day of the calendar that year.
fn dated(text: &str) -> Result<(i64, (u32, u32)), String> {
    if crate::evidence::day_number(text).is_none() || text.len() != 10 {
        return Err(format!("`{text}` isn't a day as YYYY-MM-DD"));
    }
    let year: i64 = text[..4]
        .parse()
        .map_err(|_| format!("`{text}` isn't a day as YYYY-MM-DD"))?;
    Ok((year, month_day(&text[5..])?))
}

/// A window's text as the table writes it: `MM-DD` (a day each year), `MM` (a month),
/// `MM-DD..MM-DD` or `MM..MM` (a span, which may cross the new year), `N DOW MM` (the `N`th
/// weekday of a month, `N` 1 to 4 or `last`, the weekday `sun` to `sat`), or `YYYY-MM-DD` and
/// `YYYY-MM-DD..YYYY-MM-DD` (a day or a span in one year only, the span's end in that year or,
/// crossing the new year, the next).
fn parse_window(text: &str) -> Result<When, String> {
    let each = |window| Ok(When { year: None, window });
    let words: Vec<&str> = text.split(' ').collect();
    if let [n, weekday, m] = words[..] {
        let n = match n {
            "last" => -1,
            "1" | "2" | "3" | "4" => n.parse().unwrap_or(0),
            _ => return Err(format!("`{text}`: `{n}` isn't 1 to 4 or `last`")),
        };
        let weekday = WEEKDAYS
            .iter()
            .position(|day| *day == weekday)
            .and_then(|at| u32::try_from(at).ok())
            .ok_or_else(|| format!("`{text}`: `{weekday}` isn't a weekday as `sun` to `sat`"))?;
        return each(Window::Nth {
            n,
            weekday,
            month: month(m)?,
        });
    }
    if words.len() != 1 {
        return Err(format!("`{text}` isn't a window"));
    }
    match text.split_once("..") {
        None if text.len() == 10 => {
            let (year, day) = dated(text)?;
            Ok(When {
                year: Some(year),
                window: Window::Day(day.0, day.1),
            })
        }
        None if text.len() == 5 => {
            let (m, d) = month_day(text)?;
            each(Window::Day(m, d))
        }
        None => {
            let m = month(text)?;
            each(Window::Span((m, 1), (m, month_days(m).unwrap_or(31))))
        }
        Some((from, to)) if from.len() == 10 && to.len() == 10 => {
            let (year, start) = dated(from)?;
            let (end_year, end) = dated(to)?;
            let crosses = end < start;
            if end_year != year + i64::from(crosses) {
                return Err(format!(
                    "`{text}`: the span ends before it starts or a year late"
                ));
            }
            Ok(When {
                year: Some(year),
                window: Window::Span(start, end),
            })
        }
        Some((from, to)) if from.len() == 5 && to.len() == 5 => {
            each(Window::Span(month_day(from)?, month_day(to)?))
        }
        Some((from, to)) if from.len() == 2 && to.len() == 2 => {
            let (start, end) = (month(from)?, month(to)?);
            each(Window::Span(
                (start, 1),
                (end, month_days(end).unwrap_or(31)),
            ))
        }
        Some(_) => Err(format!("`{text}` isn't a window")),
    }
}

/// What is wrong with each row of `rows` on day `today` (days since 1970-01-01), each problem
/// naming its row; none for a table that is true.
fn problems(rows: &[Row], today: i64) -> Vec<String> {
    let mut found = Vec::new();
    let mut ids = HashSet::new();
    for row in rows {
        let mut say = |why: String| found.push(format!("row `{}`: {why}", row.id));
        let kebab = !row.id.is_empty()
            && row
                .id
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
        if !kebab {
            say("its id isn't lowercase words joined by hyphens".to_string());
        }
        if !ids.insert(row.id.clone()) {
            say("its id is another row's".to_string());
        }
        if row.name.trim().is_empty() {
            say("it has no name".to_string());
        }
        if let Err(why) = parse_window(&row.window) {
            say(format!("its window doesn't parse: {why}"));
        }
        if row.region.is_empty() || row.region.iter().any(|r| !REGIONS.contains(&r.as_str())) {
            say(format!("its region isn't one or more of {REGIONS:?}"));
        }
        if !GROUPS.contains(&row.group.as_str()) {
            say(format!("its group `{}` isn't one of {GROUPS:?}", row.group));
        }
        if !row.source.starts_with("https://") || row.source.len() <= "https://".len() {
            say("it names no organizer's page (an https:// address) it was read on".to_string());
        }
        let page = row.link.ends_with(".html")
            && !row.link.contains("://")
            && !row.link.starts_with('/')
            && !row.link.contains("..");
        if !(page || row.link.starts_with("https://") && row.link.len() > "https://".len()) {
            say("its link is neither an https:// address nor a page of the site".to_string());
        }
        let checked = row.checked.to_string();
        match crate::evidence::day_number(&checked) {
            Some(day) if day > today => say(format!("it was checked on {checked}, after today")),
            Some(day) if today > day + STALE_AFTER_DAYS => say(format!(
                "it was checked on {checked}, more than a year ago: read its organizer's page again"
            )),
            Some(_) => {}
            None => say(format!("its checked date `{checked}` isn't a day")),
        }
        if let Some(banner) = &row.banner {
            let length = banner.chars().count();
            if length > BANNER_MAX {
                say(format!(
                    "its banner is {length} characters, over {BANNER_MAX}"
                ));
            }
            if banner.trim().is_empty() {
                say("its banner is empty: leave the key out for a footer line alone".to_string());
            }
        }
        let length = row.footer.chars().count();
        if length > FOOTER_MAX || row.footer.trim().is_empty() {
            say(format!(
                "its footer line is {length} characters, not 1 to {FOOTER_MAX}"
            ));
        }
        for text in row.banner.iter().chain([&row.footer]) {
            if text.contains('!') {
                say("its text has an exclamation mark (ADR-275 §2)".to_string());
            }
            if text.contains('<') || text.contains('>') {
                say("its text has markup: the script writes it as text".to_string());
            }
            if row.solemn && text.to_lowercase().contains("happy") {
                say("it is solemn, and its text says \"happy\" (ADR-275 §2)".to_string());
            }
        }
        if row.mark.as_deref().is_some_and(|mark| mark != "S") {
            say("its mark is neither left out (read on the organizer's page) nor `S`".to_string());
        }
    }
    found
}

/// Each row of `rows` that links a page of the site with no source under `docs` at `root`.
fn missing_pages(rows: &[Row], root: &Path) -> Vec<String> {
    rows.iter()
        .filter(|row| !row.link.contains("://"))
        .filter(|row| {
            let page = row.link.trim_end_matches(".html");
            !root.join("docs").join(format!("{page}.md")).is_file()
        })
        .map(|row| {
            format!(
                "row `{}`: it links `{}`, which docs/ has no page for",
                row.id, row.link
            )
        })
        .collect()
}

/// `window` as the script reads it: `day`, `from` and `to` as `[month, day]`, or `nth`,
/// `weekday` and `month`; with `year` for a row of one year only.
fn window_json(when: &When) -> Value {
    let mut value = match &when.window {
        Window::Day(m, d) => json!({ "day": [m, d] }),
        Window::Span((m0, d0), (m1, d1)) => json!({ "from": [m0, d0], "to": [m1, d1] }),
        Window::Nth { n, weekday, month } => {
            json!({ "nth": n, "weekday": weekday, "month": month })
        }
    };
    if let (Some(year), Some(map)) = (when.year, value.as_object_mut()) {
        map.insert("year".to_string(), json!(year));
    }
    value
}

/// The script's lines for `rows`, between [`BEGIN`] and [`END`]: `STALE_AFTER`, the day after
/// which the oldest row is stale, then `ROWS`, one row a line, as JSON.
fn script_rows(rows: &[Row]) -> Result<String, String> {
    let oldest = rows
        .iter()
        .filter_map(|row| crate::evidence::day_number(&row.checked.to_string()))
        .min()
        .ok_or("the table has no row with a checked date")?;
    let stale_after = u64::try_from(oldest + STALE_AFTER_DAYS)
        .map_err(|_| "a row was checked before 1970".to_string())?;
    let mut out = format!(
        "  var STALE_AFTER = '{}';\n  var ROWS = [\n",
        crate::refs::download::civil_date(stale_after)
    );
    for row in rows {
        let when = parse_window(&row.window).map_err(|why| format!("row `{}`: {why}", row.id))?;
        let line = json!({
            "id": row.id,
            "window": window_json(&when),
            "region": row.region,
            "group": row.group,
            "solemn": row.solemn,
            "banner": row.banner,
            "footer": row.footer,
            "link": row.link,
        });
        out.push_str("    ");
        out.push_str(&line.to_string());
        out.push_str(",\n");
    }
    out.push_str("  ];\n");
    Ok(out)
}

/// The table at `root`.
fn read_table(root: &Path) -> Result<Vec<Row>, String> {
    let path = root.join(TABLE);
    let text = fs::read_to_string(&path)
        .map_err(|err| format!("could not read {}: {err}", path.display()))?;
    toml::from_str::<Table>(&text)
        .map(|table| table.row)
        .map_err(|err| format!("{TABLE}: {err}"))
}

/// The script at `root` with its rows from `rows`, or why its rows can't be found.
fn with_rows(script: &str, rows: &[Row]) -> Result<String, String> {
    let begin = script
        .find(BEGIN)
        .map(|at| at + BEGIN.len() + 1)
        .ok_or_else(|| format!("{SCRIPT} has no line `{BEGIN}`"))?;
    let end = script[begin..]
        .find(END)
        .map(|at| begin + at)
        .ok_or_else(|| format!("{SCRIPT} has no line `{END}` after its rows"))?;
    Ok(format!(
        "{}{}{}",
        &script[..begin],
        script_rows(rows)?,
        &script[end..]
    ))
}

/// Today, as days since 1970-01-01.
fn today() -> Result<i64, String> {
    let today = crate::refs::download::today();
    crate::evidence::day_number(&today).ok_or_else(|| format!("today, `{today}`, isn't a day"))
}

/// What is wrong with the day `page`'s note names, from its `text`: `None` when the note names one
/// day, written as prose writes it (`December 14, 2026`), and it is in the year up to `today`. A
/// second day fails: rows read again in part would hide the age of the rest.
fn unread_page(page: &str, text: &str, today: i64) -> Option<String> {
    const NOTE: &str = "**How far to trust it.**";
    let text = text.replace("\r\n", "\n");
    let note = text
        .split("\n\n")
        .find(|block| block.contains(NOTE))
        .map(|block| {
            let lines = block
                .lines()
                .map(|line| line.trim_start_matches('>').trim());
            lines.collect::<Vec<_>>().join(" ")
        });
    let Some(note) = note else {
        return Some(format!("{page} has no note `{NOTE}`"));
    };
    let days = note.matches(", 20").count();
    if days != 1 {
        return Some(format!(
            "{page}: its note names {days} days, not the one day that all its rows were read"
        ));
    }
    let read = (today - STALE_AFTER_DAYS..=today)
        .filter_map(|day| u64::try_from(day).ok())
        .filter_map(|day| crate::evidence::prose_date(&crate::refs::download::civil_date(day)).ok())
        .any(|date| note.contains(&format!("on {date}.")));
    (!read).then(|| {
        format!(
            "{page}: its note names no day in the past year that its rows were read (`on December \
             14, 2026.`): read each row's own page again, then write the day"
        )
    })
}

/// [`unread_page`] over [`READ_PAGES`] at `root`.
fn unread_pages(root: &Path, today: i64) -> Vec<String> {
    let check = |page: &&str| match fs::read_to_string(root.join(page)) {
        Ok(text) => unread_page(page, &text, today),
        Err(err) => Some(format!("could not read {page}: {err}")),
    };
    READ_PAGES.iter().filter_map(check).collect()
}

/// `cargo xtask awareness`: check the table and write its rows into the script.
pub(crate) fn run(args: &[String]) -> Result<(), String> {
    if let Some(arg) = args.first() {
        return Err(format!("`awareness` takes no arguments, not `{arg}`"));
    }
    let root = crate::designs::root()?;
    let rows = read_table(&root)?;
    let mut found = problems(&rows, today()?);
    found.extend(missing_pages(&rows, &root));
    if !found.is_empty() {
        return Err(format!("{TABLE} isn't true:\n  {}", found.join("\n  ")));
    }
    let unread = unread_pages(&root, today()?);
    if !unread.is_empty() {
        return Err(unread.join("\n"));
    }
    let path = root.join(SCRIPT);
    let script = fs::read_to_string(&path)
        .map_err(|err| format!("could not read {}: {err}", path.display()))?;
    let written = with_rows(&script, &rows)?;
    if written != script {
        fs::write(&path, written)
            .map_err(|err| format!("could not write {}: {err}", path.display()))?;
        println!("wrote {} rows into {SCRIPT}", rows.len());
    } else {
        println!("{SCRIPT} already holds the {} rows", rows.len());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A row that is true on [`DAY`], to break one way at a time.
    fn row() -> Row {
        toml::from_str::<Table>(
            r#"
            [[row]]
            id = "a-day"
            name = "A day"
            window = "05-04"
            region = ["INTL"]
            group = "space"
            banner = "A line about a day."
            footer = "A shorter line."
            link = "https://example.org/day"
            source = "https://example.org/day"
            checked = 2026-12-12
            "#,
        )
        .map(|table| table.row[0].clone())
        .unwrap_or_else(|err| panic!("the test's row doesn't parse: {err}"))
    }

    /// The day the test's rows are checked on: 2026-12-21.
    const DAY: i64 = 20_808;

    #[test]
    fn the_test_day_is_the_twenty_first_of_december() {
        assert_eq!(crate::evidence::day_number("2026-12-21"), Some(DAY));
    }

    #[test]
    fn the_committed_table_is_true_today() {
        let root = crate::designs::root().unwrap_or_else(|err| panic!("{err}"));
        let rows = read_table(&root).unwrap_or_else(|err| panic!("{err}"));
        let mut found = problems(&rows, today().unwrap_or_else(|err| panic!("{err}")));
        found.extend(missing_pages(&rows, &root));
        assert!(
            found.is_empty(),
            "{TABLE} isn't true:\n  {}",
            found.join("\n  ")
        );
        assert!(rows.len() >= 12, "the table has {} rows", rows.len());
    }

    #[test]
    fn the_pages_of_outside_rows_were_read_this_year() {
        let root = crate::designs::root().unwrap_or_else(|err| panic!("{err}"));
        let today = today().unwrap_or_else(|err| panic!("{err}"));
        assert_eq!(unread_pages(&root, today), Vec::<String>::new());
    }

    #[test]
    fn a_page_goes_stale_a_year_after_its_rows_were_read() {
        // The date wraps over two quoted lines, as it does on the help page.
        let page = "# Rows\n\n> **How far to trust it.** Each row was read on December 21,\n> 2026. Go look.\n\nRead on December 21, 2027.\n";
        assert_eq!(unread_page("p", page, DAY), None);
        assert_eq!(unread_page("p", page, DAY + STALE_AFTER_DAYS), None);
        for day in [DAY + STALE_AFTER_DAYS + 1, DAY - 1] {
            let found = unread_page("p", page, day).unwrap_or_default();
            assert!(found.contains("no day in the past year"), "{day}: {found}");
        }
        // A note that names a second day fails, whatever that day is.
        for more in [
            "A row was read again on May 1, 2027.",
            "It is due on May 1, 2028.",
        ] {
            let page = page.replace("Go look.", more);
            let found = unread_page("p", &page, DAY).unwrap_or_default();
            assert!(found.contains("names 2 days"), "{more}: {found}");
        }
        // With Windows line endings the note still ends where its block does.
        let stale = page.replace('\n', "\r\n");
        let found = unread_page("p", &stale, DAY + STALE_AFTER_DAYS + 1).unwrap_or_default();
        assert!(found.contains("no day in the past year"), "{found}");
        let found = unread_page("p", "Read on December 21, 2026.\n", DAY).unwrap_or_default();
        assert!(found.contains("has no note"), "{found}");
    }

    #[test]
    fn the_script_holds_the_tables_rows() {
        let root = crate::designs::root().unwrap_or_else(|err| panic!("{err}"));
        let rows = read_table(&root).unwrap_or_else(|err| panic!("{err}"));
        let script = fs::read_to_string(root.join(SCRIPT)).unwrap_or_else(|err| panic!("{err}"));
        let written = with_rows(&script, &rows).unwrap_or_else(|err| panic!("{err}"));
        assert!(
            written == script,
            "{SCRIPT}'s rows aren't {TABLE}'s: run `cargo xtask awareness`"
        );
    }

    #[test]
    fn a_true_row_has_no_problems() {
        assert_eq!(problems(&[row()], DAY), Vec::<String>::new());
    }

    #[test]
    fn a_row_without_its_organizers_page_fails() {
        for source in ["", "https://", "http://example.org/day", "example.org"] {
            let mut bad = row();
            bad.source = source.to_string();
            let found = problems(&[bad], DAY);
            assert_eq!(found.len(), 1, "{source}: {found:?}");
            assert!(found[0].contains("organizer's page"), "{found:?}");
        }
    }

    #[test]
    fn a_row_past_its_stale_after_date_fails() {
        // Checked 2026-12-12: true through 2027-12-12, a year on, and stale the day after.
        let checked = crate::evidence::day_number("2026-12-12").unwrap_or(0);
        assert!(problems(&[row()], checked + STALE_AFTER_DAYS).is_empty());
        let found = problems(&[row()], checked + STALE_AFTER_DAYS + 1);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].contains("more than a year ago"), "{found:?}");
        let found = problems(&[row()], checked - 1);
        assert!(found[0].contains("after today"), "{found:?}");
    }

    #[test]
    fn a_window_that_doesnt_parse_fails() {
        for window in [
            "",
            "5-4",
            "13",
            "02-30",
            "04-31",
            "00-10",
            "5 mon 10",
            "2 mon 13",
            "2 monday 10",
            "last  mon 10",
            "01-01..",
            "..01-31",
            "01..12-31",
            "2027-02-29",
            "2027-03-02..2027-03-01",
            "2027-12-30..2029-01-02",
            "week 1",
            "10-0x",
            // Hostile: signs, zeros, huge and odd numbers, control characters, other scripts.
            "-1",
            "-01",
            "0",
            "00",
            "-0",
            "+05",
            "001",
            "1e+300",
            "1e-300",
            "NaN",
            "inf",
            "99999999999999999999",
            "0 mon 05",
            "-1 mon 05",
            "99999999999 mon 05",
            "1 mon -5",
            "\u{1b}[31m",
            "05-04\u{0}",
            "05\u{7}",
            "05-04 ",
            " 05-04",
            "🚀",
            "０５",
            "05-04..05-04..05-05",
            "2027-05-04..",
            "+2027-05-04",
            "-2027-05-04",
        ] {
            let mut bad = row();
            bad.window = window.to_string();
            let found = problems(&[bad], DAY);
            assert_eq!(found.len(), 1, "`{window}`: {found:?}");
            assert!(
                found[0].contains("window doesn't parse"),
                "`{window}`: {found:?}"
            );
        }
    }

    #[test]
    fn a_banner_over_90_characters_fails() {
        let mut ok = row();
        ok.banner = Some("é".repeat(BANNER_MAX));
        assert!(
            problems(&[ok], DAY).is_empty(),
            "90 characters, in 180 bytes, pass"
        );
        let mut bad = row();
        bad.banner = Some("a".repeat(BANNER_MAX + 1));
        let found = problems(&[bad], DAY);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].contains("91 characters, over 90"), "{found:?}");
    }

    /// A change that breaks a row one way.
    type Break = fn(&mut Row);

    #[test]
    fn the_wording_rules_fail_their_rows() {
        let cases: [(Break, &str); 6] = [
            (|r| r.banner = Some("Look up!".into()), "exclamation mark"),
            (|r| r.footer = "x".repeat(FOOTER_MAX + 1), "footer line"),
            (|r| r.footer = "A <b>bold</b> line.".into(), "markup"),
            (
                |r| {
                    r.solemn = true;
                    r.footer = "Happy day.".into();
                },
                "\"happy\"",
            ),
            (|r| r.link = "../help.html".into(), "its link"),
            (|r| r.group = "fun".into(), "its group"),
        ];
        for (break_it, said) in cases {
            let mut bad = row();
            break_it(&mut bad);
            let found = problems(&[bad], DAY);
            assert_eq!(found.len(), 1, "{said}: {found:?}");
            assert!(found[0].contains(said), "{said}: {found:?}");
        }
        let mut twin = row();
        twin.footer = "Another line.".into();
        let found = problems(&[row(), twin], DAY);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].contains("another row's"), "{found:?}");
    }

    #[test]
    fn every_window_form_parses_as_written() {
        let each = |window| When { year: None, window };
        let cases = [
            ("05-04", each(Window::Day(5, 4))),
            ("02-29", each(Window::Day(2, 29))),
            ("09", each(Window::Span((9, 1), (9, 30)))),
            ("09-15..10-15", each(Window::Span((9, 15), (10, 15)))),
            ("12-25..01-05", each(Window::Span((12, 25), (1, 5)))),
            ("06..07", each(Window::Span((6, 1), (7, 31)))),
            ("11..02", each(Window::Span((11, 1), (2, 29)))),
            (
                "2 tue 10",
                each(Window::Nth {
                    n: 2,
                    weekday: 2,
                    month: 10,
                }),
            ),
            (
                "last mon 05",
                each(Window::Nth {
                    n: -1,
                    weekday: 1,
                    month: 5,
                }),
            ),
            (
                "2027-10-16",
                When {
                    year: Some(2027),
                    window: Window::Day(10, 16),
                },
            ),
            (
                "2027-12-13..2028-01-02",
                When {
                    year: Some(2027),
                    window: Window::Span((12, 13), (1, 2)),
                },
            ),
        ];
        for (text, want) in cases {
            assert_eq!(parse_window(text), Ok(want), "{text}");
        }
    }

    #[test]
    fn the_script_reads_each_window_as_json() {
        let rows = [row()];
        let lines = script_rows(&rows).unwrap_or_else(|err| panic!("{err}"));
        assert_eq!(
            lines,
            "  var STALE_AFTER = '2027-12-12';\n  var ROWS = [\n    {\"banner\":\"A line about a day.\",\"footer\":\"A shorter line.\",\"group\":\"space\",\
             \"id\":\"a-day\",\"link\":\"https://example.org/day\",\"region\":[\"INTL\"],\
             \"solemn\":false,\"window\":{\"day\":[5,4]}},\n  ];\n"
        );
        let dated = parse_window("2027-03-01..2027-03-07").unwrap_or_else(|err| panic!("{err}"));
        assert_eq!(
            window_json(&dated).to_string(),
            "{\"from\":[3,1],\"to\":[3,7],\"year\":2027}"
        );
    }
}
