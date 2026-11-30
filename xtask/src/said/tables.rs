//! The heads of the tables `hpr` prints and draws, held to the rule the site's tables are held
//! to (M0.9g3, decision record ADR-392; issue #973): a column of numbers has a head with a label
//! and a unit, as `crate::site`'s number check reads one (`plain_head_fault`, the function a
//! page's table goes through).
//!
//! A page's table is Markdown, which marks its head. These two aren't, so each has a reader:
//!
//! - **A table in a terminal** ([`printed`]). Its head is the line, or the lines one under the
//!   next, that `hpr` writes in the Heading role: bold on a terminal, as the product system's
//!   `cli.md` asks of a table's header row. An example is run with color on, so the role shows
//!   ([`styled`]), and the page gets the same text without it. The result's first line takes the
//!   role too and is no head. The rows are the lines after the head, up to a blank line or a
//!   line of prose ([`rows_under`]).
//! - **A table in a plot** ([`drawn`]). Its head is the line of text over a 2 px rule, as the
//!   product system's `data.md` draws a table, and each row is the text down to the next rule.
//!
//! What the readers can't see is said where each is: a terminal table whose head isn't in the
//! Heading role is found by its rows instead ([`unheaded`]), and a plot's table drawn without
//! the rule isn't found at all.

use roxmltree::{Document, Node};

use crate::site::{plain_head_fault, plain_number_column};

/// A table as read: each column's head, and each row's cell under it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Table {
    /// Where the head is: a line's number in an example's block, from 1, or 0 in a plot.
    pub(crate) line: usize,
    /// Each column's head. A head of two lines is its first line, a comma, then its second: the
    /// second line is where the column's unit goes.
    pub(crate) heads: Vec<String>,
    /// Each row's cells, one a column, empty where the row has none.
    pub(crate) rows: Vec<Vec<String>>,
}

impl Table {
    /// Each column of numbers whose head lacks a label or a unit, by the site's rule. A column
    /// of numbers is one whose every cell that holds something is a number, as the site reads a
    /// number: the columns a page must right-align.
    pub(crate) fn problems(&self) -> Vec<String> {
        let mut problems = Vec::new();
        for (column, head) in self.heads.iter().enumerate() {
            let cells: Vec<String> = self
                .rows
                .iter()
                .filter_map(|row| row.get(column).cloned())
                .collect();
            if !plain_number_column(&cells) {
                continue;
            }
            if let Some(fault) = plain_head_fault(head, &cells) {
                problems.push(format!(
                    "column {} (\"{head}\") {}",
                    column + 1,
                    fault.says()
                ));
            }
        }
        problems
    }

    /// How many of the columns are columns of numbers, which [`Table::problems`] reads.
    pub(crate) fn number_columns(&self) -> usize {
        (0..self.heads.len())
            .filter(|column| {
                let cells: Vec<String> = self
                    .rows
                    .iter()
                    .filter_map(|row| row.get(*column).cloned())
                    .collect();
                plain_number_column(&cells)
            })
            .count()
    }
}

/// The escape that opens the Heading role (`fs_style::HEADING`, bold) and the one that ends a
/// style, as `anstyle` writes them.
const HEADING: (&str, &str) = ("\u{1b}[1m", "\u{1b}[0m");

/// What a command printed with color on, as plain text, and which of its lines are a table's
/// head: each line that is in the Heading role from end to end, but the first such line, which
/// is the result's first line (`cli.md`, *Color*: the role is for "table headers, the result's
/// first line"). Line numbers are from 0.
///
/// A `note:` label is in the same bold, but its line isn't bold to its end, so it is no head.
pub(crate) fn styled(printed: &str) -> (String, Vec<usize>) {
    let mut plain = Vec::new();
    let mut heads = Vec::new();
    for (index, line) in printed.split('\n').enumerate() {
        let whole = line
            .strip_prefix(HEADING.0)
            .and_then(|rest| rest.strip_suffix(HEADING.1))
            .is_some_and(|inside| !inside.contains('\u{1b}') && !inside.trim().is_empty());
        if whole {
            heads.push(index);
        }
        plain.push(unstyled(line));
    }
    if !heads.is_empty() {
        heads.remove(0);
    }
    (plain.join("\n"), heads)
}

/// `text` without its style escapes: each `ESC [ … m`.
fn unstyled(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(at) = rest.find("\u{1b}[") {
        out.push_str(&rest[..at]);
        let after = &rest[at + 2..];
        let params = after
            .find(|c: char| !(c.is_ascii_digit() || c == ';'))
            .unwrap_or(after.len());
        if after[params..].starts_with('m') {
            rest = &after[params + 1..];
        } else {
            // Not a style: kept as it is, for the reader to see.
            out.push_str("\u{1b}[");
            rest = after;
        }
    }
    out.push_str(rest);
    out
}

/// The runs of `filled` positions, as (first, last): a run ends at two or more unfilled
/// positions, so the single space between two words of a cell doesn't part it.
fn runs(filled: &[bool]) -> Vec<(usize, usize)> {
    let mut found: Vec<(usize, usize)> = Vec::new();
    let mut open: Option<(usize, usize)> = None;
    for (at, filled) in filled.iter().enumerate() {
        if !filled {
            continue;
        }
        open = match open {
            Some((first, last)) if at - last <= 2 => Some((first, at)),
            Some(run) => {
                found.push(run);
                Some((at, at))
            }
            None => Some((at, at)),
        };
    }
    found.extend(open);
    found
}

/// The cells of `line`, as (first, last, text): its runs of text two or more spaces apart.
fn cells(line: &[char]) -> Vec<(usize, usize, String)> {
    let filled: Vec<bool> = line.iter().map(|c| !c.is_whitespace()).collect();
    runs(&filled)
        .into_iter()
        .map(|(first, last)| (first, last, line[first..=last].iter().collect()))
        .collect()
}

/// How many of `under`, the lines under a table's head, are its rows: the lines up to the first
/// that is blank, is a head itself (`is_head`, by its place in `under`), or is prose. A row has a
/// gap of two or more spaces after its first character. A line with no such gap is still a row
/// when it starts two or more spaces right of where the row above starts: the second line of
/// a row whose other cells are empty (`(0 ft/s)` under `0.0 m/s`). Prose under a table starts
/// where its rows do.
fn rows_under(under: &[&str], is_head: &dyn Fn(usize) -> bool) -> usize {
    let indent = |line: &str| line.chars().take_while(|c| c.is_whitespace()).count();
    let mut above: Option<usize> = None;
    for (at, line) in under.iter().enumerate() {
        let gapped = line.trim().contains("  ");
        let continues = above.is_some_and(|above| indent(line) >= above + 2);
        if line.trim().is_empty() || is_head(at) || !(gapped || continues) {
            return at;
        }
        if gapped {
            above = Some(above.map_or(indent(line), |above| above.min(indent(line))));
        }
    }
    under.len()
}

/// The tables in `block`, an example's output, whose head lines are `heads` (line numbers from
/// 0, as [`styled`] gives them, in order).
///
/// - **The head.** Head lines one under the next are one head. Its columns are the runs of text
///   in them two or more spaces apart, a run in either line: `height` over `m MSL (ft)` is one
///   column. A column's head is its first line's words, a comma, then its second's, so a second
///   line is read as where a unit goes.
/// - **A row's cells.** A cell is a run of text two or more spaces apart. It belongs to the
///   column whose head it stands under, the one it shares the most characters' width with. A
///   cell under no head belongs to the next column on its right, since a number is set against
///   the right of its column and can start left of its head (`0.4 m` and `(1 ft)` under
///   `height`); past the last column, to the last. Two cells of a row in one column are read as
///   one, a space between.
/// - **The rows' labels.** Left of the first head, a column with no head whose cells hold a
///   word in any row is the rows' labels, and is no part of the first column. It is read as a
///   column with an empty head.
/// - **A row on two lines.** A row with nothing in the table's first column continues the row
///   above: each of its cells joins the cell above it, a space between (`0.0 m/s` over
///   `(0 ft/s)`).
pub(crate) fn printed(block: &str, heads: &[usize]) -> Vec<Table> {
    let lines: Vec<&str> = block.lines().collect();
    let mut tables = Vec::new();
    let mut at = 0;
    while at < heads.len() {
        // The head's lines: this one and each head line right under it.
        let first = heads[at];
        let mut last = first;
        while at + 1 < heads.len() && heads[at + 1] == last + 1 {
            at += 1;
            last = heads[at];
        }
        at += 1;
        if last >= lines.len() {
            break;
        }
        let head: Vec<Vec<char>> = lines[first..=last]
            .iter()
            .map(|line| line.chars().collect())
            .collect();
        let width = head.iter().map(Vec::len).max().unwrap_or(0);
        let filled: Vec<bool> = (0..width)
            .map(|at| {
                head.iter()
                    .any(|line| line.get(at).is_some_and(|c| !c.is_whitespace()))
            })
            .collect();
        let spans = runs(&filled);
        if spans.is_empty() {
            continue;
        }
        let named: Vec<String> = spans
            .iter()
            .map(|(from, to)| {
                head.iter()
                    .map(|line| {
                        let to = (*to + 1).min(line.len());
                        let from = (*from).min(to);
                        line[from..to].iter().collect::<String>().trim().to_owned()
                    })
                    .filter(|part| !part.is_empty())
                    .collect::<Vec<_>>()
                    .join(", ")
            })
            .collect();
        // The body: the lines under the head that can be rows, up to the next head.
        let under = &lines[last + 1..];
        let rows_end = rows_under(under, &|at| heads.contains(&(last + 1 + at)));
        let body: Vec<Vec<(usize, usize, String)>> = under[..rows_end]
            .iter()
            .map(|line| cells(&line.chars().collect::<Vec<_>>()))
            .collect();
        // A cell left of the first head, sharing no width with it: the rows' labels if any such
        // cell in the table holds a word, else part of the first column.
        let left_of_heads = |cell: &(usize, usize, String)| cell.1 < spans[0].0;
        let labeled = body
            .iter()
            .flatten()
            .filter(|cell| left_of_heads(cell))
            .any(|cell| !plain_number_column(std::slice::from_ref(&cell.2)));
        let columns = spans.len() + usize::from(labeled);
        let column_of = |cell: &(usize, usize, String)| -> usize {
            if labeled && left_of_heads(cell) {
                return 0;
            }
            let shared =
                |span: &(usize, usize)| (cell.1.min(span.1) + 1).saturating_sub(cell.0.max(span.0));
            let under = spans
                .iter()
                .enumerate()
                .filter(|(_, span)| shared(span) > 0)
                // The first of the widest: `max_by_key` alone keeps the last of equals.
                .rev()
                .max_by_key(|(_, span)| shared(span))
                .map(|(index, _)| index);
            let index = under
                .or_else(|| spans.iter().position(|span| span.0 > cell.1))
                .unwrap_or(spans.len() - 1);
            index + usize::from(labeled)
        };
        let mut rows: Vec<Vec<String>> = Vec::new();
        for line in &body {
            let mut row = vec![String::new(); columns];
            for cell in line {
                let held = &mut row[column_of(cell)];
                if !held.is_empty() {
                    held.push(' ');
                }
                held.push_str(&cell.2);
            }
            match rows.last_mut() {
                Some(above) if row[0].is_empty() => {
                    for (above, more) in above.iter_mut().zip(row) {
                        if !more.is_empty() {
                            if !above.is_empty() {
                                above.push(' ');
                            }
                            above.push_str(&more);
                        }
                    }
                }
                _ => rows.push(row),
            }
        }
        let mut table_heads = named;
        if labeled {
            table_heads.insert(0, String::new());
        }
        tables.push(Table {
            line: first + 1,
            heads: table_heads,
            rows,
        });
    }
    tables
}

/// The fewest cells that make a line a table's row with no head over it.
const ROW_CELLS: usize = 3;

/// Each line of `block` that reads as a table's row with no head in the Heading role over it:
/// one of [`ROW_CELLS`] or more runs of text two or more spaces apart that is neither a head
/// line in `heads` nor a row of a table under one. `hpr`'s readouts are a label and a value,
/// two runs, so they don't count. This is what finds a table whose head [`printed`] can't see.
pub(crate) fn unheaded(block: &str, heads: &[usize]) -> Vec<String> {
    let lines: Vec<&str> = block.lines().collect();
    // The lines a head covers: itself and its rows.
    let mut covered = vec![false; lines.len()];
    for head in heads {
        let Some(slot) = covered.get_mut(*head) else {
            continue;
        };
        *slot = true;
        // A head of two lines: the rows start under its last, and the first covers the second.
        if heads.contains(&(head + 1)) {
            continue;
        }
        let under = &lines[head + 1..];
        let rows = rows_under(under, &|at| heads.contains(&(head + 1 + at)));
        for slot in &mut covered[head + 1..head + 1 + rows] {
            *slot = true;
        }
    }
    lines
        .iter()
        .enumerate()
        .filter(|(index, line)| !covered[*index] && !line.starts_with("$ "))
        .filter(|(_, line)| cells(&line.chars().collect::<Vec<_>>()).len() >= ROW_CELLS)
        .map(|(index, line)| {
            format!(
                "line {}: \"{}\" reads as a table's row, but no head in the Heading role stands \
                 over it: write the table's header row with `Text::heading` (cli.md, Output: \
                 tables have a header row in bold), so its heads are read",
                index + 1,
                line.trim()
            )
        })
        .collect()
}

/// A plot's text: where it is, how it is set against that place, and its words.
struct Drawn {
    x: f64,
    y: f64,
    end: bool,
    words: String,
}

/// The tables `svg`, a figure `hpr` draws, holds: each group with a 2 px rule under a line of
/// text, as the product system's `data.md` draws a table ("A 2 px ink rule under the head, 1 px
/// rules between rows").
///
/// - **The head** is the group's line of text nearest above the 2 px rule. Text above that is
///   the table's caption.
/// - **A row** is the text between one rule and the next under it.
/// - **A cell** belongs to the column whose head is set at its x: text set by its end
///   (`text-anchor="end"`, a column of numbers) to the head set by its end at the same x, and
///   text set by its start to the head at the nearest x at or left of it, so a wrapped line's
///   indent stays in its column. A cell's lines are read as one, a space between.
///
/// A figure that isn't XML reads as no tables, as it reads as no words in `super::figure`; a
/// table drawn without the rule isn't found.
pub(crate) fn drawn(svg: &str) -> Vec<Table> {
    let Ok(doc) = Document::parse(svg) else {
        return Vec::new();
    };
    let number = |node: Node<'_, '_>, name: &str| -> Option<f64> {
        node.attribute(name).and_then(|value| value.parse().ok())
    };
    let mut tables = Vec::new();
    for group in doc.descendants().filter(|node| node.has_tag_name("g")) {
        // The rules: each level line of the group's own, with its stroke's width.
        let mut rules: Vec<(f64, f64)> = group
            .children()
            .filter(|node| node.has_tag_name("line"))
            .filter_map(|line| {
                let (y1, y2) = (number(line, "y1")?, number(line, "y2")?);
                (y1 == y2).then_some((y1, number(line, "stroke-width").unwrap_or(1.0)))
            })
            .collect();
        rules.sort_by(|a, b| a.0.total_cmp(&b.0));
        let Some(head_rule) = rules
            .iter()
            .find(|(_, width)| *width == 2.0)
            .map(|rule| rule.0)
        else {
            continue;
        };
        let texts: Vec<Drawn> = group
            .children()
            .filter(|node| node.has_tag_name("text"))
            .filter_map(|text| {
                let words: String = text
                    .descendants()
                    .filter(Node::is_text)
                    .filter_map(|part| part.text())
                    .collect();
                Some(Drawn {
                    x: number(text, "x")?,
                    y: number(text, "y")?,
                    end: text.attribute("text-anchor") == Some("end"),
                    words: words.trim().to_owned(),
                })
            })
            .collect();
        let Some(head_y) = texts
            .iter()
            .filter(|text| text.y < head_rule)
            .map(|text| text.y)
            .max_by(f64::total_cmp)
        else {
            continue;
        };
        let mut heads: Vec<&Drawn> = texts.iter().filter(|text| text.y == head_y).collect();
        heads.sort_by(|a, b| a.x.total_cmp(&b.x));
        let column_of = |text: &Drawn| -> Option<usize> {
            if text.end {
                heads.iter().position(|head| head.end && head.x == text.x)
            } else {
                heads.iter().rposition(|head| !head.end && head.x <= text.x)
            }
        };
        let mut rows = Vec::new();
        let mut above = head_rule;
        for (rule, _) in rules.iter().filter(|(y, _)| *y > head_rule) {
            let mut inside: Vec<&Drawn> = texts
                .iter()
                .filter(|text| text.y > above && text.y <= *rule)
                .collect();
            inside.sort_by(|a, b| a.y.total_cmp(&b.y));
            let mut row = vec![String::new(); heads.len()];
            for text in inside {
                if let Some(column) = column_of(text) {
                    if !row[column].is_empty() {
                        row[column].push(' ');
                    }
                    row[column].push_str(&text.words);
                }
            }
            rows.push(row);
            above = *rule;
        }
        tables.push(Table {
            line: 0,
            heads: heads.iter().map(|head| head.words.clone()).collect(),
            rows,
        });
    }
    tables
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `text` as a terminal shows a table's header row: in the Heading role.
    fn bold(text: &str) -> String {
        format!("{}{text}{}", HEADING.0, HEADING.1)
    }

    /// The tables of `printed`, a command's output with its styles, and what is wrong with
    /// them: the reading an example's output gets.
    fn read(printed: &str) -> (Vec<Table>, Vec<String>) {
        let (plain, heads) = styled(printed);
        let tables = super::printed(&plain, &heads);
        let mut problems: Vec<String> = tables.iter().flat_map(Table::problems).collect();
        problems.extend(unheaded(&plain, &heads));
        (tables, problems)
    }

    /// The done-when's test (M0.9g3): a column of numbers whose head lacks a label or a unit
    /// fails in a table `hpr` prints, and the same head with one passes.
    #[test]
    fn a_column_head_without_a_label_or_a_unit_fails_in_a_table_hpr_prints() {
        let table = |head: &str, cells: [&str; 2]| {
            format!(
                "{}\n\n{}\nH128W    {:>12}\nJ350     {:>12}\n",
                bold("2 motors"),
                bold(&format!("motor    {head:>12}")),
                cells[0],
                cells[1]
            )
        };
        for (head, cells, lacks) in [
            // A label and no unit, the unit a word after it with nothing to set it off.
            ("avg N", ["378.7", "791.1"], "gives no unit"),
            ("burn s", ["2.60", "1.45"], "gives no unit"),
            ("each $", ["94.99", "282.74"], "gives no unit"),
            ("nominal", ["813.9", "2670"], "gives no unit"),
            ("mean", ["813.9", "2670"], "gives no unit"),
            ("std dev", ["41.5", "136"], "gives no unit"),
            ("median", ["813.9", "2670"], "gives no unit"),
            // A count whose head doesn't name what is counted.
            ("pack", ["1", "2"], "gives no unit"),
            // No label: a figure alone, a unit alone.
            ("5%", ["765.0", "2510"], "has no label"),
            ("95%", ["851.1", "2792"], "has no label"),
            ("(kg)", ["1.2", "0.4"], "has no label"),
        ] {
            let (tables, problems) = read(&table(head, cells));
            assert_eq!(tables.len(), 1, "{head}");
            assert_eq!(problems.len(), 1, "{head}: {problems:?}");
            assert!(
                problems[0].contains(&format!("column 2 (\"{head}\") {lacks}")),
                "{head}: {problems:?}"
            );
        }
        for (head, cells) in [
            // The unit where a unit goes in the head.
            ("avg, N", ["378.7", "791.1"]),
            ("burn (s)", ["2.60", "1.45"]),
            // The unit beside every value.
            ("time", ["0.12 s", "11.62 s"]),
            ("height", ["0.4 m (1 ft)", "1065.1 m (3494 ft)"]),
            // A pure number's kind, and a count that names what it counts.
            ("top Mach number", ["0.84", "1.20"]),
            ("flights", ["60", "1,000"]),
            // A column with a word in a cell is text, and its head isn't read.
            ("delays", ["P", "0"]),
        ] {
            let (tables, problems) = read(&table(head, cells));
            assert_eq!(tables.len(), 1, "{head}");
            assert!(problems.is_empty(), "{head}: {problems:?}");
        }
    }

    /// A head of two lines is a name over its unit, read as one head with the second line
    /// where a unit goes; a second line that gives none fails as a head of one line does.
    #[test]
    fn a_second_head_line_is_where_the_unit_goes() {
        let table = |units: &str| {
            format!(
                "{}\n{}\n{}\nJ350     54 (2.13)    986.5  2.60  0\nJ820     54 (2.13)   1144.5  1.45  P\n",
                bold("2 motors"),
                bold("motor     diameter  impulse  burn  delays"),
                bold(units),
            )
        };
        let (tables, problems) = read(&table("           mm (in)      N·s     s  s"));
        assert!(problems.is_empty(), "{problems:?}");
        assert_eq!(
            tables[0].heads,
            [
                "motor",
                "diameter, mm (in)",
                "impulse, N·s",
                "burn, s",
                "delays, s"
            ]
        );
        assert_eq!(
            tables[0].rows[1],
            ["J820", "54 (2.13)", "1144.5", "1.45", "P"]
        );
        assert_eq!(tables[0].number_columns(), 3);
        // The burn time's unit left off, and the diameter's a word that is no unit.
        let (tables, problems) = read(&table("            across      N·s        s"));
        assert_eq!(
            tables[0].heads,
            [
                "motor",
                "diameter, across",
                "impulse, N·s",
                "burn",
                "delays, s"
            ]
        );
        assert_eq!(problems.len(), 2, "{problems:?}");
        assert!(problems[0].contains("column 2 (\"diameter, across\") gives no unit"));
        assert!(problems[1].contains("column 4 (\"burn\") gives no unit"));
    }

    /// A head is a line in the Heading role from end to end, but the result's first line; a
    /// label in the same bold isn't one, and the page's text loses the styles and nothing else.
    #[test]
    fn a_head_is_a_whole_line_in_the_heading_role() {
        let printed = format!(
            "{}\n{} one flight\n\n{}\nliftoff  0.00 s\n{}\n",
            bold("Level 1 guide rocket (level-1.ork)"),
            bold("note:"),
            bold("event     time"),
            "\u{1b}[1m\u{1b}[33mwarning:\u{1b}[0m drag reads high",
        );
        let (plain, heads) = styled(&printed);
        assert_eq!(
            plain,
            "Level 1 guide rocket (level-1.ork)\nnote: one flight\n\nevent     time\nliftoff  0.00 s\n\
             warning: drag reads high\n"
        );
        assert_eq!(heads, [3]);
        // Nothing styled: no head, and the text as it is.
        assert_eq!(styled("a  b  c\n"), ("a  b  c\n".to_owned(), Vec::new()));
        // A result of one bold line has no table.
        assert_eq!(styled(&bold("3 motors")).1, Vec::<usize>::new());
    }

    /// A row's cells go under their heads: a number that starts left of its head, two cells
    /// under one head, the rows' labels under no head, and a row that continues on a second
    /// line.
    #[test]
    fn a_row_s_cells_fall_under_their_heads() {
        // `hpr sim`'s events: `height` stands over the feet, and the meters are left of it.
        let events = format!(
            "{}\n\n{}\nliftoff               0.00 s      0.4 m      (1 ft)     0.0 m/s     (0 ft/s)\n\
             deployment           12.14 s   1063.7 m   (3490 ft)     5.1 m/s    (17 ft/s), airspeed 5.1 m/s (17 ft/s)\n\
             (heights are above the site)\n",
            bold("a flight"),
            bold("event                   time                 height                    speed"),
        );
        let (tables, problems) = read(&events);
        assert!(problems.is_empty(), "{problems:?}");
        assert_eq!(tables[0].heads, ["event", "time", "height", "speed"]);
        assert_eq!(
            tables[0].rows,
            [
                ["liftoff", "0.00 s", "0.4 m (1 ft)", "0.0 m/s (0 ft/s)"],
                [
                    "deployment",
                    "12.14 s",
                    "1063.7 m (3490 ft)",
                    "5.1 m/s (17 ft/s), airspeed 5.1 m/s (17 ft/s)"
                ],
            ]
        );
        // The time and the height are columns of numbers; the speed holds a word, so it is text.
        assert_eq!(tables[0].number_columns(), 2);

        // `hpr mc`'s spreads: no head over the statistics' names, which are the rows' labels,
        // `5%` among them.
        let spreads = format!(
            "{}\n{}\n{}\nnominal  1065.1 (3494)           0.7 (2)\n5%       1006.2 (3301)           0.7 (2)\n\
             95/95 upper bounds (at least 95% of flights below)\n",
            bold("200 flights"),
            bold("                apogee  landing distance"),
            bold("            m AGL (ft)            m (ft)"),
        );
        let (tables, problems) = read(&spreads);
        assert!(problems.is_empty(), "{problems:?}");
        assert_eq!(
            tables[0].heads,
            ["", "apogee, m AGL (ft)", "landing distance, m (ft)"]
        );
        assert_eq!(
            tables[0].rows,
            [
                ["nominal", "1065.1 (3494)", "0.7 (2)"],
                ["5%", "1006.2 (3301)", "0.7 (2)"]
            ]
        );
        assert_eq!(tables[0].number_columns(), 2);

        // `hpr weather`'s levels: no labels, and the first number starts left of its head.
        let levels = format!(
            "{}\n{}\n{}\n 1400.0  (4593)     859.5\n16716.8 (54845)     100.0\n",
            bold("a profile"),
            bold("         height  pressure"),
            bold("     m MSL (ft)       hPa"),
        );
        let (tables, problems) = read(&levels);
        assert!(problems.is_empty(), "{problems:?}");
        assert_eq!(tables[0].heads, ["height, m MSL (ft)", "pressure, hPa"]);
        assert_eq!(tables[0].rows[0], ["1400.0 (4593)", "859.5"]);

        // `hpr fit`'s parameters: a wind's second line, feet a second, joins the row above.
        let fitted = format!(
            "{}\n{}\n{}\n  drag scale            1.036       0.981 to 1.086 *\n\
             \x20 wind toward the east  0.0 m/s     none\n\
             \x20                       (0 ft/s)\n\
             \x20 * This interval fails its test.\n",
            bold("a fit"),
            bold("                        fitted      90% interval"),
            bold("                        factor      factor"),
        );
        let (tables, problems) = read(&fitted);
        assert!(problems.is_empty(), "{problems:?}");
        assert_eq!(
            tables[0].heads,
            ["", "fitted, factor", "90% interval, factor"]
        );
        assert_eq!(
            tables[0].rows,
            [
                ["drag scale", "1.036", "0.981 to 1.086 *"],
                ["wind toward the east", "0.0 m/s (0 ft/s)", "none"]
            ]
        );
    }

    /// A table whose head isn't in the Heading role is found by its rows: `hpr fit`'s table as
    /// it was before this check. A readout's label and value, two cells, are no row.
    #[test]
    fn a_table_s_row_with_no_head_over_it_fails() {
        let unmarked = format!(
            "{}\n\nFitted by least squares\n                         fitted      90% interval      told before the log\n\
             \x20 drag scale             1.036       0.981 to 1.086 *  1.000 ± 0.109\n\
             \x20 * This interval fails its test.\n\napogee                1065.1 m (3494 ft)\n",
            bold("a fit"),
        );
        let (tables, problems) = read(&unmarked);
        assert!(tables.is_empty());
        assert_eq!(problems.len(), 2, "{problems:?}");
        assert!(problems[0].starts_with("line 4: \"fitted      90% interval"));
        assert!(problems[1].starts_with("line 5: \"drag scale"));
        assert!(problems[1].contains("no head in the Heading role stands over it"));
        // The command as typed isn't `hpr`'s words, whatever its spacing.
        assert!(unheaded("$ hpr sim  a.ork  --wind  4\n", &[]).is_empty());
    }

    /// A plot's table: a head over a 2 px rule and a row to each rule under it, as `hpr sim
    /// --plot` draws its events.
    fn events(number_head: &str) -> String {
        format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\"><g id=\"events\">\n\
             <text x=\"76\" y=\"400.0\">EVENTS · SIMULATED BY FUSIONSPACE HPR</text>\n\
             <text x=\"120\" y=\"424.0\" text-anchor=\"end\">{number_head}</text>\
             <text x=\"226\" y=\"424.0\" text-anchor=\"end\">TIME · s</text>\
             <text x=\"376\" y=\"424.0\" text-anchor=\"end\">ALTITUDE · m AGL</text>\
             <text x=\"540\" y=\"424.0\">EVENT</text>\n\
             <line x1=\"76\" y1=\"432.0\" x2=\"936\" y2=\"432.0\" stroke=\"#000\" stroke-width=\"2\"/>\n\
             <text x=\"120\" y=\"450.0\" text-anchor=\"end\">1</text>\
             <text x=\"226\" y=\"450.0\" text-anchor=\"end\">0.00</text>\
             <text x=\"376\" y=\"450.0\" text-anchor=\"end\">0.6</text>\
             <text x=\"540\" y=\"450.0\">liftoff, and the rail's</text>\
             <text x=\"552\" y=\"468.0\">end</text>\n\
             <line x1=\"76\" y1=\"476.0\" x2=\"936\" y2=\"476.0\" stroke=\"#ccc\" stroke-width=\"1\"/>\n\
             <text x=\"120\" y=\"494.0\" text-anchor=\"end\">2</text>\
             <text x=\"226\" y=\"494.0\" text-anchor=\"end\">11.62</text>\
             <text x=\"376\" y=\"494.0\" text-anchor=\"end\">1065.1</text>\
             <text x=\"540\" y=\"494.0\">apogee</text>\n\
             <line x1=\"76\" y1=\"502.0\" x2=\"936\" y2=\"502.0\" stroke=\"#ccc\" stroke-width=\"1\"/>\n\
             </g><g><text x=\"76\" y=\"30\">ALTITUDE · m AGL</text>\
             <line x1=\"76\" y1=\"40\" x2=\"76\" y2=\"300\" stroke-width=\"2\"/></g></svg>"
        )
    }

    #[test]
    fn a_plot_s_table_is_read_by_its_rules() {
        let tables = drawn(&events("NUMBER"));
        // The second group's 2 px line stands upright: an axis, not a head's rule.
        assert_eq!(tables.len(), 1);
        assert_eq!(
            tables[0].heads,
            ["NUMBER", "TIME · s", "ALTITUDE · m AGL", "EVENT"]
        );
        assert_eq!(
            tables[0].rows,
            [
                ["1", "0.00", "0.6", "liftoff, and the rail's end"],
                ["2", "11.62", "1065.1", "apogee"]
            ]
        );
        assert_eq!(tables[0].number_columns(), 3);
        assert!(tables[0].problems().is_empty());
        // The head this check found on the plot: a number's short form names no kind.
        let problems = drawn(&events("NO."))[0].problems();
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(problems[0].contains("column 1 (\"NO.\") gives no unit"));
        // A unit alone, and a column of numbers with no unit in its head.
        let unlabeled = events("NUMBER").replace("TIME · s", "· s");
        assert!(drawn(&unlabeled)[0].problems()[0].contains("column 2 (\"· s\") has no label"));
        let unitless = events("NUMBER").replace("ALTITUDE · m AGL", "ALTITUDE");
        assert!(
            drawn(&unitless)[0].problems()[0].contains("column 3 (\"ALTITUDE\") gives no unit")
        );
        assert!(drawn("not a figure").is_empty());
    }

    /// What the reading misplaces or leaves unread today: four cases in no table `hpr` prints,
    /// and a cell `unbounded`, which no example prints (the decision record's *What the check
    /// can't see*; #1693). A case that starts to fail here has been mended: move it to the test
    /// of what it now does.
    #[test]
    fn the_reading_s_known_holes_are_these() {
        let head = bold("motor    avg N");
        let rows = "H128W    378.7\nJ350     791.1\n";
        // The table as the reader should find it: one problem.
        let (_, problems) = read(&format!("{}\n\n{head}\n{rows}", bold("2 motors")));
        assert_eq!(problems.len(), 1, "{problems:?}");
        // A line of prose right under the rows, with a gap of two spaces: its words turn the
        // column to text.
        let (tables, problems) = read(&format!(
            "{}\n\n{head}\n{rows}note:  see the catalog\n",
            bold("2 motors")
        ));
        assert_eq!(tables[0].rows.len(), 3);
        assert!(problems.is_empty(), "{problems:?}");
        // A cell that reads `unbounded` turns its column to text, as any word does.
        let (tables, problems) = read(&format!(
            "{}\n\n{head}\nH128W    378.7\nJ350     unbounded\n",
            bold("2 motors")
        ));
        assert_eq!(tables[0].number_columns(), 0);
        assert!(problems.is_empty(), "{problems:?}");
        // A row of one cell ends a table of two columns: the row after it isn't read.
        let (tables, _) = read(&format!(
            "{}\n\n{head}\nH128W    378.7\nJ350\nK400     800.2\n",
            bold("3 motors")
        ));
        assert_eq!(tables[0].rows, [["H128W", "378.7"]]);
        // A number set right of a head set to the left, before the next head, goes to the next
        // column.
        let (tables, _) = read(&format!(
            "{}\n\n{}\nliftoff  12.5           0.4 m\n",
            bold("1 event"),
            bold("event  t            height")
        ));
        assert_eq!(tables[0].rows, [["liftoff", "", "12.5 0.4 m"]]);
        // A result whose first line isn't bold: the first bold line, the table's head, is taken
        // for it, and a table of two columns goes unread.
        let (tables, problems) = read(&format!("2 motors\n\n{head}\n{rows}"));
        assert!(tables.is_empty() && problems.is_empty(), "{problems:?}");
    }

    /// Text no command prints: stray and half-written escapes, tabs, wide characters, lines of
    /// spaces, numbers at a float's ends.
    const ODD: &str = "[\u{1b}\\[\\]01m; \n\t\rAz·²%(),.+-eE\u{1F680}\u{4E2D}\u{301}]{0,120}";

    proptest::proptest! {
        /// The readers take any text and say something of it: no slice out of range, no
        /// endless loop, whatever a line holds and wherever a head is said to be.
        #[test]
        fn the_readers_take_any_text(text in ODD, heads in proptest::collection::vec(0usize..12, 0..4)) {
            let (plain, found) = styled(&text);
            for heads in [found, heads] {
                let mut heads = heads;
                heads.sort_unstable();
                heads.dedup();
                for table in printed(&plain, &heads) {
                    let _ = (table.problems(), table.number_columns());
                }
                let _ = unheaded(&plain, &heads);
            }
            // Taking the styles out keeps every line: a head's number is its line's on the page.
            proptest::prop_assert_eq!(plain.split('\n').count(), text.split('\n').count());
        }

        /// A plot's reader takes any coordinates and widths a figure could state.
        #[test]
        fn the_plot_s_reader_takes_any_numbers(
            numbers in proptest::collection::vec("(NaN|inf|-inf|-0|1e300|1e-300|007|2|2\\.0|[0-9]{1,3}|)", 12),
            words in ODD,
        ) {
            let words = words.replace(['<', '&'], "").replace(|c: char| c.is_control(), " ");
            let n = |at: usize| numbers[at].as_str();
            let svg = format!(
                "<svg xmlns=\"http://www.w3.org/2000/svg\"><g>\
                 <text x=\"{}\" y=\"{}\">{words}</text>\
                 <text x=\"{}\" y=\"{}\" text-anchor=\"end\">{words}</text>\
                 <line x1=\"0\" y1=\"{}\" x2=\"9\" y2=\"{}\" stroke-width=\"{}\"/>\
                 <text x=\"{}\" y=\"{}\">7</text>\
                 <line x1=\"0\" y1=\"{}\" x2=\"9\" y2=\"{}\" stroke-width=\"{}\"/>\
                 </g></svg>",
                n(0), n(1), n(2), n(3), n(4), n(4), n(5), n(6), n(7), n(8), n(8), n(9),
            );
            for table in drawn(&svg) {
                let _ = (table.problems(), table.number_columns());
            }
        }
    }
}
