//! A date as a sentence writes it.
//!
//! The writing rules (`docs/writing.md`, from the design system's *On screens*) put a date in
//! words in prose, `October 4, 2026`, and keep the ISO form, `2026-10-04`, for tables, file
//! names, title blocks and data. So a message, a note or a readout line that names a day goes
//! through [`in_words`]; a JSON field, the plot's title block and an exported file keep the date
//! as it is stored. A time of day with its zone (`2025-06-21T15:30:00Z`) is not a date alone and
//! stays in the form `--time` takes, so it can be pasted back (decision record ADR-389).

/// The months, as prose names them.
const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

/// `iso`, a `YYYY-MM-DD` date, as prose writes it: `2026-10-04` is `October 4, 2026`.
///
/// Text that isn't such a date (another shape, a month of 0 or past 12, a day of 0 or past its
/// month's end) comes back as it is, each control character shown as `?` as
/// [`crate::printable`] shows it: the date is read from a catalog file, and a wrong one should
/// read as what it is. A day is held to its month's length in its year ([`days_in`]), so
/// `2026-02-31` and `2026-02-29` come back as they are, and `2024-02-29` reads `February 29,
/// 2024`.
pub(crate) fn in_words(iso: &str) -> String {
    let shaped = iso.len() == 10
        && iso.char_indices().all(|(i, c)| match i {
            4 | 7 => c == '-',
            _ => c.is_ascii_digit(),
        });
    if !shaped {
        return crate::printable(iso);
    }
    // The shape is ten ASCII characters, so these slices fall on character boundaries.
    let (year, month, day) = (&iso[..4], &iso[5..7], &iso[8..]);
    let name = month
        .parse::<usize>()
        .ok()
        .and_then(|month| month.checked_sub(1))
        .and_then(|index| MONTHS.get(index));
    let days = match (month.parse::<u32>(), year.parse::<u32>()) {
        (Ok(month), Ok(year)) => days_in(month, year),
        _ => 0,
    };
    match (name, day.parse::<u32>()) {
        (Some(name), Ok(day)) if (1..=days).contains(&day) => format!("{name} {day}, {year}"),
        _ => iso.to_owned(),
    }
}

/// How many days `month` (1 to 12) has in `year` of the Gregorian calendar, and 0 for a month
/// that isn't one. February has 29 in a leap year: a year that 4 divides, but for a century
/// year that 400 doesn't (1900 had 28, 2000 had 29).
fn days_in(month: u32, year: u32) -> u32 {
    let leap = year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::in_words;

    #[test]
    fn a_date_is_written_in_words() {
        assert_eq!(in_words("2026-10-04"), "October 4, 2026");
        assert_eq!(in_words("2026-01-31"), "January 31, 2026");
        assert_eq!(in_words("1999-12-01"), "December 1, 1999");
    }

    /// Each month's last day in 2026 is a date and the day after isn't, and February 29 is a
    /// date in a leap year alone (#1682).
    #[test]
    fn a_day_is_held_to_its_month_s_length() {
        let lengths = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
        for (index, last) in lengths.into_iter().enumerate() {
            let month = index + 1;
            let name = super::MONTHS[index];
            assert_eq!(
                in_words(&format!("2026-{month:02}-{last:02}")),
                format!("{name} {last}, 2026")
            );
            let past = format!("2026-{month:02}-{:02}", last + 1);
            assert_eq!(in_words(&past), past);
        }
        assert_eq!(in_words("2024-02-29"), "February 29, 2024");
        assert_eq!(in_words("2000-02-29"), "February 29, 2000");
        assert_eq!(in_words("2024-02-30"), "2024-02-30");
        assert_eq!(in_words("2100-02-29"), "2100-02-29");
    }

    #[test]
    fn text_that_is_not_a_date_comes_back_as_it_is() {
        for text in [
            "",
            "2026-13-04",
            "2026-00-04",
            "2026-10-00",
            "2026-10-32",
            // A day past its month's end (#1682).
            "2026-02-31",
            "2026-02-30",
            "2026-02-29",
            "1900-02-29",
            "2026-04-31",
            "2026-06-31",
            "2026-09-31",
            "2026-11-31",
            "2026-10-4",
            "2026/10/04",
            "2026-10-04T07:07:29Z",
            "last Tuesday",
            "２０２６-10-04",
        ] {
            assert_eq!(in_words(text), text, "{text:?}");
        }
    }

    #[test]
    fn a_control_character_is_shown_not_sent() {
        assert_eq!(in_words("2026-10\u{1b}[31m"), "2026-10?[31m");
    }
}
