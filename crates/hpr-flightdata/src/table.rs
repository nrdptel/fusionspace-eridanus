//! What the readers of one-clock tables share: an Eggtimer's or an RRC3's export, a header row
//! naming the columns and then one row per sample, every column on the row's time.
//!
//! Lines end in CR, LF or both. A cell is trimmed of spaces. A number is written with a point, or,
//! in a file whose cells are separated by something other than a comma, with a comma, as a
//! European locale writes `1,5` for 1.5: the comma can't be both a separator and a decimal mark.
//! Which it is, is settled once for the file ([`decimal_mark`]). A column of whole numbers that
//! also holds `1.234`, and none as long written with no mark, may mean 1234 by it: the file is
//! refused where nothing in it shows its mark, and otherwise read as 1.234 with a note
//! ([`DecimalMark::note`]).

use crate::error::LogError;

/// The most characters of the file an error or note quotes.
const QUOTED_CHARS: usize = 80;

/// The most notes about single lines a log keeps; past it, one more note counts the rest.
const MAX_NOTES: usize = 20;

/// The file's lines, numbered from 1, with any byte-order mark dropped and each line's end, CR, LF
/// or both, taken off.
pub(crate) fn numbered_lines(text: &str) -> impl Iterator<Item = (usize, &str)> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut rest = Some(text);
    let mut number = 0;
    std::iter::from_fn(move || {
        let current = rest?;
        number += 1;
        match current.find(['\r', '\n']) {
            Some(end) => {
                let skip = if current[end..].starts_with("\r\n") {
                    2
                } else {
                    1
                };
                rest = Some(&current[end + skip..]);
                Some((number, &current[..end]))
            }
            None => {
                rest = None;
                (!current.is_empty()).then_some((number, current))
            }
        }
    })
}

/// How many lines back [`unfinished`] looks for a line of the last one's kind.
const KIND_LINES: usize = 64;

/// A note on a text of rows that seems cut off in its last line: the line has no line end, and it
/// is shorter than the row before it, in cells or in its last cell's characters. A download or a
/// copy broken off leaves such a line, whose last number is only its first digits, `8` of `810`.
/// Many good files end without a line end, so that alone isn't noted. Nor is a last line that
/// starts with `#`, a comment, or that holds no digit, as it has no number to be wrong. A cut that
/// leaves the last cell as long as the row before's isn't seen.
///
/// Where a line starts with a word, as a logger with a line for each sensor writes them, it is
/// held to the last line that starts with the same one.
pub(crate) fn unfinished(text: &str) -> Option<String> {
    let mut lines = text.rsplit(['\r', '\n']);
    // The text after the last line end is the first of the split: there is none if it is blank.
    let end = lines.next()?.trim();
    if end.starts_with('#') || !end.contains(|c: char| c.is_ascii_digit()) {
        return None;
    }
    let last = row_cells(end);
    let before: Vec<Vec<&str>> = lines
        .filter(|line| !line.trim().is_empty())
        .take(KIND_LINES)
        .map(row_cells)
        .collect();
    let word = last.first().filter(|cell| number(cell, true).is_none());
    let row = before
        .iter()
        .find(|cells| word.is_some() && cells.first() == word)
        .or(before.first())?;
    let (last_cell, row_cell) = (last.last()?, row.last()?);
    // A header, or another line of words, says nothing of a row's length.
    if number(row_cell, true).is_none() && number(last_cell, true).is_some() {
        return None;
    }
    if last.len() >= row.len() && last_cell.len() >= row_cell.len() {
        return None;
    }
    let (line, written) = numbered_lines(text).last()?;
    Some(format!(
        "the file's last line, {line}, has no line end and is shorter than the row before it, so \
         the file may have been cut off there and its last number be wrong: {:?}",
        short(written.trim())
    ))
}

/// A row's cells, by whichever of a comma, a semicolon, a tab and `|` it holds, or by its spaces.
fn row_cells(line: &str) -> Vec<&str> {
    let line = line.trim();
    if line.contains([',', ';', '\t', '|']) {
        line.split([',', ';', '\t', '|']).map(str::trim).collect()
    } else {
        line.split_whitespace().collect()
    }
}

/// The refusal of a file whose header comes again among its rows: files joined end to end, whose
/// rows can't be told apart by time.
pub(crate) fn header_again(format: &'static str, line: usize) -> LogError {
    LogError::Syntax {
        format,
        line,
        message: "the header comes again, so a second log starts here. Save each log as a file of \
                  its own"
            .to_owned(),
    }
}

/// A cell as a number, `None` if it isn't one: a finite decimal, with a point, or with a comma if
/// `decimal_comma`.
pub(crate) fn number(cell: &str, decimal_comma: bool) -> Option<f64> {
    let cell = cell.trim();
    let parsed = if decimal_comma && cell.contains(',') && !cell.contains('.') {
        cell.replacen(',', ".", 1).parse::<f64>()
    } else {
        cell.parse::<f64>()
    };
    parsed.ok().filter(|value| value.is_finite())
}

/// A cell as a number in a file's settled decimal mark, `None` if it isn't one. With a decimal
/// comma, a cell holding a point isn't a number; with a point, one holding a comma isn't: either
/// is a thousands separator or a mix that can't be settled, never a decimal mark.
pub(crate) fn number_in_mark(cell: &str, decimal_comma: bool) -> Option<f64> {
    if decimal_comma && cell.contains('.') {
        return None;
    }
    number(cell, decimal_comma)
}

/// A file's decimal mark, settled once for the file by [`decimal_mark`] from the cells below its
/// header.
#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct DecimalMark {
    /// Whether the mark is a comma; a point if not.
    pub(crate) comma: bool,
    /// Whether the file shows that its mark is a point: its separator is a comma, or a cell holds
    /// a point that can't mark thousands, such as `0.5`.
    points: bool,
    /// A cell whose point may mark thousands, in a column that doesn't show which.
    doubt: Option<Doubt>,
}

/// A number such as `1.234`, one to three digits and a point before exactly three, in a column
/// where no cell shows whether that is 1.234 or 1234.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Doubt {
    /// The cell's column, from 0.
    pub(crate) column: usize,
    /// The cell's line, from 1.
    pub(crate) line: usize,
    /// The cell, as an error or note quotes it.
    pub(crate) cell: String,
    /// Whether the column also holds whole numbers, each with fewer digits than the cell: what a
    /// column of whole numbers with their thousands grouped looks like. Some locales, Spanish among
    /// them, group five digits but not four, `9999` then `10.001`. A logger that writes three
    /// decimals writes them on every row, and one that drops closing zeros writes other counts.
    beside_whole: bool,
}

/// What one cell shows of its file's decimal mark.
enum Shown {
    /// A number whose point is a decimal mark: `0.5`, `0.125`, `1234.567`, `1,234.5`.
    Point,
    /// One whose comma is: `0,5`, `0,125`, `1.234,5`.
    Comma,
    /// One whose point may be either: `1.234`, with the digits before it, one to three.
    Either(usize),
    /// Thousands marked by points: `1.234.567`.
    Thousands,
    /// A whole number under 1000, which no thousands mark is due in.
    Small,
    /// A whole number from 1000 up, written without one, and how large it is.
    Large(f64),
    /// Nothing: not a number, or one such as `1,234`, whose comma may mark thousands.
    Nothing,
}

fn shown(cell: &str) -> Shown {
    let cell = cell.trim();
    if let Some(value) = number(cell, false) {
        return match cell.contains('.') {
            true if is_grouped(cell, '.') => {
                let whole = cell.split('.').next().unwrap_or_default();
                Shown::Either(whole.bytes().filter(u8::is_ascii_digit).count())
            }
            true => Shown::Point,
            false if value.abs() < 1000.0 => Shown::Small,
            false => Shown::Large(value.abs()),
        };
    }
    let comma_groups = is_grouped(cell, ',');
    if number(cell, true).is_some() {
        return if comma_groups {
            Shown::Nothing
        } else {
            Shown::Comma
        };
    }
    match is_grouped(cell, '.') {
        true if cell.contains(',') => Shown::Comma,
        true => Shown::Thousands,
        false if comma_groups && cell.contains('.') => Shown::Point,
        false => Shown::Nothing,
    }
}

/// Whether a cell is a number of 1000 or more with its thousands marked by `mark`: one to three
/// digits, the first not 0, then groups of the mark and three digits, as `1.234` or `1.234.567`;
/// with, or without, a decimal part after the other mark, as `1.234,5`.
fn is_grouped(cell: &str, mark: char) -> bool {
    let cell = cell.trim();
    let digits = |text: &str| !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit());
    let other = if mark == '.' { ',' } else { '.' };
    let (whole, decimals) = match cell.split_once(other) {
        Some((whole, decimals)) => (whole, Some(decimals)),
        None => (cell, None),
    };
    let mut groups = whole.strip_prefix(['-', '+']).unwrap_or(whole).split(mark);
    let first = groups.next().unwrap_or_default();
    let mut rest = groups.peekable();
    digits(first)
        && first.len() <= 3
        && !first.starts_with('0')
        && rest.peek().is_some()
        && rest.all(|group| digits(group) && group.len() == 3)
        && decimals.is_none_or(digits)
}

/// The least whole number with as many digits as a cell that may be either, by the digits before
/// its point: `1.234` against 1000, `12.345` against 10,000.
const AS_LONG: [f64; 3] = [1e3, 1e4, 1e5];

/// What a column shows: the first cell that may be either, by the digits before its point, the
/// largest whole number from 1000 up without a thousands mark, 0 if there is none, and whether it
/// holds a point that is a decimal mark, small whole numbers, and thousands marked by points.
#[derive(Default)]
struct ColumnShows {
    either: [Option<(usize, String)>; 3],
    point: bool,
    small: bool,
    large: f64,
    thousands: bool,
}

/// The decimal mark of a file from the cells below its header, each row's under its line: a
/// comma only if the separator isn't one, no cell shows a point, and one shows a comma, which
/// `1,234` doesn't, as its comma may mark thousands.
///
/// A cell such as `1.234` shows neither. It is a doubt unless its own column shows a point, or
/// writes a whole number of as many digits or more without a mark, as `1500` does for `1.234`.
/// `9999` says nothing of `10.001`, as some locales group five digits but not four. Another
/// column's points say nothing of this one's, as a spreadsheet groups the columns it is told to. A column with three decimals on every row is a
/// doubt only where nothing in the file shows a point, as loggers write such columns. Of several
/// doubts, the first column's whose other cells are whole numbers, or else the first's. Only
/// the first `width` cells of a row are looked at.
pub(crate) fn decimal_mark<S: AsRef<str>, R: IntoIterator<Item = S>>(
    rows: impl IntoIterator<Item = (usize, R)>,
    width: usize,
    separator: char,
) -> DecimalMark {
    let mut comma = false;
    let mut points = separator == ',';
    let mut columns: Vec<ColumnShows> = Vec::new();
    for (line, cells) in rows {
        for (index, cell) in cells.into_iter().take(width).enumerate() {
            let cell = cell.as_ref();
            if columns.len() <= index {
                columns.push(ColumnShows::default());
            }
            let column = &mut columns[index];
            // A point settles its column, and that the file's mark isn't a comma.
            if column.point {
                continue;
            }
            match shown(cell) {
                Shown::Point => {
                    column.point = true;
                    points = true;
                }
                Shown::Comma => comma = true,
                Shown::Either(before) => {
                    if let Some(first) = column.either.get_mut(before.saturating_sub(1))
                        && first.is_none()
                    {
                        *first = Some((line, short(cell.trim())));
                    }
                }
                Shown::Thousands => column.thousands = true,
                Shown::Small => column.small = true,
                Shown::Large(value) => column.large = column.large.max(value),
                Shown::Nothing => {}
            }
        }
    }
    let mut doubt: Option<Doubt> = None;
    for (index, shows) in columns.into_iter().enumerate() {
        let beside_whole = shows.thousands || shows.small || shows.large > 0.0;
        let unsettled = shows
            .either
            .into_iter()
            .zip(AS_LONG)
            .filter(|(_, as_long)| !shows.point && (shows.thousands || shows.large < *as_long));
        let Some((line, cell)) = unsettled.filter_map(|(cell, _)| cell).min() else {
            continue;
        };
        if points && !beside_whole {
            continue;
        }
        if doubt
            .as_ref()
            .is_none_or(|first| beside_whole && !first.beside_whole)
        {
            doubt = Some(Doubt {
                column: index,
                line,
                cell,
                beside_whole,
            });
        }
    }
    DecimalMark {
        comma: comma && !points,
        points,
        doubt,
    }
}

impl DecimalMark {
    /// The doubt a file with no stated mark is refused for: a column of whole numbers that also
    /// holds a cell such as `1.234`, and none as long with no mark, where nothing in the file shows that its mark
    /// is a point. `None` if a comma is the mark, as that cell then isn't a number.
    pub(crate) fn refused(&self) -> Option<&Doubt> {
        self.doubt
            .as_ref()
            .filter(|doubt| doubt.beside_whole && !self.comma && !self.points)
    }

    /// The note on the doubt of a file read with a point as its mark, its column named by `name`
    /// from the column's place, and its line by `file_line` from the line in the text.
    pub(crate) fn note<'a>(
        &self,
        name: impl FnOnce(usize) -> Option<&'a str>,
        file_line: impl FnOnce(usize) -> usize,
    ) -> Option<String> {
        let doubt = self.doubt.as_ref()?;
        Some(format!(
            "the column {:?} holds {:?}, on line {}. Its point is read as the decimal mark, and \
             may mark thousands: nothing in the column shows which. If it marks thousands, the \
             column's numbers written so are read a thousand times too small",
            short(name(doubt.column).unwrap_or_default()),
            doubt.cell,
            file_line(doubt.line)
        ))
    }
}

/// Whether a cell is a number with its thousands marked, by points or commas ([`is_grouped`]).
pub(crate) fn marks_thousands(cell: &str) -> bool {
    is_grouped(cell, '.') || is_grouped(cell, ',')
}

/// The mark between the groups of a cell that [`marks_thousands`], as a message names it.
pub(crate) fn group_mark(cell: &str) -> &'static str {
    if is_grouped(cell, '.') {
        "point"
    } else {
        "comma"
    }
}

/// Why a file is refused for a [`DecimalMark::refused`] doubt.
pub(crate) fn doubted(doubt: &Doubt, column: &str) -> String {
    format!(
        "the column {:?} holds {:?} beside whole numbers. Its point may mark \
         thousands or a decimal, and nothing in the file shows which. Save the file again with no \
         thousands separator",
        short(column),
        doubt.cell
    )
}

/// A value after its unit conversion, refused if the conversion made it infinite: a finite cell
/// near the largest `f64`, such as `1.7e308` g, overflows when it is scaled to SI, and a channel
/// holds SI values or `NaN` gaps, nothing else ([ADR-258][adr-258] §3). `NaN`, a gap, passes.
/// The error names the row's line, or the line of the figure for a value a file states once.
///
/// Only a conversion that can grow a value can overflow, and the readers check each of those:
/// g to m/s² (× 9.806 65), thousandths of a g (multiplied by 9.806 65 before the division by
/// 1,000), atmospheres, hectopascals, kilopascals and inches of mercury to pascals, degrees
/// Fahrenheit to kelvins (`(v − 32) × 5 / 9`, whose `× 5` overflows first), radians per second
/// to degrees per second (× 180/π) and thousands of feet to meters (× 304.8). A shrinking one can't
/// overflow and isn't checked: feet to meters, milliseconds to seconds, knots to m/s, and
/// degrees Celsius to kelvins, whose `+ 273.15` keeps a finite value finite.
///
/// [adr-258]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0258-aerospacenus-board-and-a-phone-apps-csv-before-the-rest.md
pub(crate) fn finite(
    value: f64,
    format: &'static str,
    line: usize,
    column: &str,
) -> Result<f64, LogError> {
    if value.is_infinite() {
        Err(LogError::Syntax {
            format,
            line,
            message: format!(
                "the column {} holds a value too large for its unit's conversion to SI",
                short(column)
            ),
        })
    } else {
        Ok(value)
    }
}

/// Text from the file as an error or note quotes it: cut to [`QUOTED_CHARS`] characters, so a
/// binary file's "first line" doesn't fill the message.
pub(crate) fn short(text: &str) -> String {
    if text.chars().count() <= QUOTED_CHARS {
        text.to_owned()
    } else {
        let mut cut: String = text.chars().take(QUOTED_CHARS - 1).collect();
        cut.push('…');
        cut
    }
}

/// Notes about single lines as the reader meets them: the first [`MAX_NOTES`] kept, the rest
/// only counted, so a file of many broken lines can't fill memory with them.
#[derive(Default)]
pub(crate) struct Notes {
    kept: Vec<String>,
    left_out: usize,
}

impl Notes {
    pub(crate) fn push(&mut self, note: String) {
        if self.kept.len() < MAX_NOTES {
            self.kept.push(note);
        } else {
            self.left_out += 1;
        }
    }

    /// The notes kept, then one counting those left out, if any.
    pub(crate) fn into_vec(self) -> Vec<String> {
        let mut notes = self.kept;
        if self.left_out > 0 {
            notes.push(format!(
                "and {} more notes about single lines, left out so that a broken file's list \
                 stays short",
                self.left_out
            ));
        }
        notes
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_end_in_cr_lf_or_both() {
        let lines: Vec<(usize, &str)> = numbered_lines("\u{feff}a\r\nb\rc\n\nd").collect();
        assert_eq!(lines, [(1, "a"), (2, "b"), (3, "c"), (4, ""), (5, "d")]);
        assert_eq!(numbered_lines("a\n").count(), 1);
        assert_eq!(numbered_lines("").count(), 0);
    }

    #[test]
    fn a_last_line_cut_short_is_noted() {
        for (text, cut) in [
            // Fewer cells, a shorter last cell, an empty one, and a number a line.
            ("0,100,9.0\n1,810,9.0\n2,8", true),
            ("0,100,9.0\n1,810,9.0\n2,820,9.", true),
            ("0,100,9.0\r1,810,9.0\r2,820,", true),
            ("00024\n00023\n0002", true),
            ("0.6  512  257\n0.7  511  25", true),
            // By the last line of its own kind.
            (
                "ICM, t, 1, zg, 0.00\nMS5, t, 1, P, 94998\nICM, t, 2, zg, 0.00\nMS5, t, 2, P, 9499",
                true,
            ),
            ("A\t1\t0.28\nMS5\t1\t94998\nA\t2\t0.29", false),
            // A whole last line, with or without a line end.
            ("0,100,9.0\n1,810,9.0\n2,820,9.1", false),
            ("0,100,9.0\n1,810,9.0\n2,8\n", false),
            ("0,100,9.0\n1,810,9.0\n2,8\r\n\r\n", false),
            // Nothing to hold it to: one row, or one line.
            ("Time (s),Alt (ft)\n0,1", false),
            ("0,1", false),
            ("", false),
            // No number to be wrong: a comment, a row of empty cells, a word.
            ("0,100,9.0\n1,810,9.0\n# end 1", false),
            ("0,100,9.0\n1,810,9.0\n,,", false),
            ("0,100,9.0\n1,810,9.0\nEND", false),
            ("0,100,9.0\n1,810,9.0\n,,1", true),
        ] {
            assert_eq!(unfinished(text).is_some(), cut, "{text:?}");
        }
        let note = unfinished("\u{feff}0,100\r\n\r\n1,810\r\n2,8").unwrap();
        assert!(
            note.starts_with("the file's last line, 4, has no line end")
                && note.ends_with(": \"2,8\""),
            "{note}"
        );
    }

    #[test]
    fn numbers_take_a_comma_only_where_it_isnt_the_separator() {
        assert_eq!(number(" 1.5 ", false), Some(1.5));
        assert_eq!(number("1,5", true), Some(1.5));
        assert_eq!(number("-0,25", true), Some(-0.25));
        assert_eq!(number("1,5", false), None);
        assert_eq!(number("1,000.5", true), None);
        assert_eq!(number("1,2,3", true), None);
        for cell in ["", "-", "NaN", "inf", "1e999", "12:30"] {
            assert_eq!(number(cell, true), None, "{cell:?}");
        }
    }

    #[test]
    fn one_to_three_digits_and_a_mark_before_three_may_mark_thousands() {
        for cell in ["1.234", "-12.345", " +999.000 ", "1.234.567", "1.234,5"] {
            assert!(is_grouped(cell, '.') && marks_thousands(cell), "{cell:?}");
        }
        for cell in [
            "0.234", "1.2345", "1.23", "1234.567", ".234", "1.234.5", "1.234e2", "1.234,",
        ] {
            assert!(!is_grouped(cell, '.'), "{cell:?}");
        }
        assert!(marks_thousands("1,234") && marks_thousands("1,234.5"));
        for cell in ["", "1234", "12,34", "1,234,56", "a,123", "1,,234"] {
            assert!(!marks_thousands(cell), "{cell:?}");
        }
    }

    /// The mark of a one-column file, and the doubt's line, if there is one.
    fn mark(cells: &[&str]) -> (bool, Option<(usize, bool)>) {
        let rows = cells.iter().enumerate().map(|(i, cell)| (i + 1, [*cell]));
        let mark = decimal_mark(rows, 1, ';');
        (mark.comma, mark.doubt.map(|d| (d.line, d.beside_whole)))
    }

    #[test]
    fn one_cell_that_shows_the_mark_settles_the_file() {
        // A cell written with a decimal point leaves no doubt of the others.
        for shows in ["0.5", "0.125", "1234.567", "12.50", "1,234.5", "-.5"] {
            assert_eq!(mark(&["0", "1.234", shows]), (false, None), "{shows}");
        }
        // One written with a decimal comma settles on commas, unless a point is shown too.
        for shows in ["0,5", "0,125", "1234,567", "12,50", "1.234,5"] {
            assert!(mark(&["0", shows]).0, "{shows}");
            assert!(!mark(&["0", shows, "0.5"]).0, "{shows}");
        }
        // `1,234` may mark thousands, so it shows nothing.
        assert_eq!(mark(&["0", "1,234"]), (false, None));
    }

    #[test]
    fn a_point_before_three_digits_beside_whole_numbers_is_a_doubt() {
        assert_eq!(mark(&["0", "999", "1.001"]), (false, Some((3, true))));
        // Three decimals on every row are a logger's own, but nothing shows it.
        assert_eq!(mark(&["3.987", "3.986"]), (false, Some((1, false))));
        // Thousands in millions leave none; a column that writes 1000 without a mark has none.
        assert_eq!(mark(&["1.234", "1.234.567"]), (false, Some((1, true))));
        assert_eq!(mark(&["1", "1.234", "1500"]), (false, None));
        // The column of whole numbers is named before one of decimals.
        let rows = [(1, ["3.987", "999"]), (2, ["3.986", "1.001"])];
        let doubt = decimal_mark(rows, 2, ';').doubt.unwrap();
        assert_eq!((doubt.column, doubt.line, doubt.beside_whole), (1, 2, true));
        // Only a column the header names is looked at.
        assert_eq!(decimal_mark(rows, 1, ';').doubt.unwrap().column, 0);
    }

    /// A column's doubt is its own: a comma as the separator, or a point in another column, keeps
    /// the file from being refused, not the doubt from being noted.
    #[test]
    fn a_columns_doubt_depends_on_that_column_alone() {
        let doubt = |separator: char, rows: &[(usize, [&str; 2])]| {
            let mark = decimal_mark(rows.iter().copied(), 2, separator);
            assert!(!mark.comma);
            let noted = mark.note(|index| Some(["A", "B"][index]), |line| line + 10);
            (mark.refused().is_some(), noted)
        };
        let whole = [(2, ["0", "999"]), (3, ["1", "1.001"])];
        let (refused, noted) = doubt(',', &whole);
        assert!(!refused);
        assert_eq!(
            noted.unwrap(),
            "the column \"B\" holds \"1.001\", on line 13. Its point is read as the decimal mark, \
             and may mark thousands: nothing in the column shows which. If it marks thousands, the \
             column's numbers written so are read a thousand times too small"
        );
        assert!(doubt(';', &whole).0);
        // Four digits with no mark say nothing of five, which some locales alone group. Five do.
        let five = |own| [(2, ["0", "9950"]), (3, ["1", "10.250"]), (4, ["2", own])];
        for own in ["900", "9990"] {
            assert!(doubt(';', &five(own)).0, "{own}");
            let (refused, noted) = doubt(',', &five(own));
            assert!(!refused && noted.unwrap().contains("\"10.250\", on line 13"));
        }
        for own in ["10500", "9990.5"] {
            assert_eq!(doubt(';', &five(own)), (false, None), "{own}");
        }
        for point in ["0.5", "1.2", "0.000"] {
            let (refused, noted) = doubt(';', &[(2, [point, "999"]), (3, ["1", "1.001"])]);
            assert!(!refused && noted.is_some(), "{point}");
        }
        // The column's own point, or its own 1000 with no mark, settles it.
        for own in ["0.5", "1500"] {
            for separator in [',', ';'] {
                let rows = [(2, ["0", "999"]), (3, ["1", "1.001"]), (4, ["2", own])];
                assert_eq!(doubt(separator, &rows), (false, None), "{own} {separator}");
            }
        }
        // Three decimals on every row are a logger's own, noted only where nothing shows a point.
        assert_eq!(doubt(',', &[(2, ["0", "3.987"])]), (false, None));
        assert_eq!(doubt(';', &[(2, ["0.5", "3.987"])]), (false, None));
        assert!(doubt(';', &[(2, ["0", "3.987"])]).1.is_some());
    }

    #[test]
    fn notes_stay_few() {
        let mut notes = Notes::default();
        for index in 0..25 {
            notes.push(format!("note {index}"));
        }
        let notes = notes.into_vec();
        assert_eq!(notes.len(), MAX_NOTES + 1);
        assert!(notes[MAX_NOTES].starts_with("and 5 more"));
        assert_eq!(short(&"x".repeat(200)).chars().count(), QUOTED_CHARS);
    }
}
