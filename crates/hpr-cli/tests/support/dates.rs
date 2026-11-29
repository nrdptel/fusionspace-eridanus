//! A `YYYY-MM-DD` date in words, worked out apart from the command's own code, for the tests
//! that hold a line with the bundled catalog's date in it: `2026-10-04` is `October 4, 2026`.

/// `iso` as a sentence writes it. The tests give it the bundled catalog's date. It doesn't hold
/// the shape as the command's own function does: text with no month from `01` to `12` in its
/// second part, or without three parts and a number for the day, comes back as it is, so a test
/// that expected words fails on what it was given.
pub fn in_words(iso: &str) -> String {
    let parts: Vec<&str> = iso.split('-').collect();
    let month = match parts.get(1).copied() {
        Some("01") => "January",
        Some("02") => "February",
        Some("03") => "March",
        Some("04") => "April",
        Some("05") => "May",
        Some("06") => "June",
        Some("07") => "July",
        Some("08") => "August",
        Some("09") => "September",
        Some("10") => "October",
        Some("11") => "November",
        Some("12") => "December",
        _ => return iso.to_owned(),
    };
    match (parts.first(), parts.get(2).map(|day| day.parse::<u32>())) {
        (Some(year), Some(Ok(day))) if parts.len() == 3 => format!("{month} {day}, {year}"),
        _ => iso.to_owned(),
    }
}
