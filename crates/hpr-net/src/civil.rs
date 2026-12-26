//! UTC calendar dates for URLs and answers: Hinnant's `civil_from_days` and `days_from_civil`
//! (<https://howardhinnant.github.io/date_algorithms.html>, public domain).

/// Seconds in a day.
const DAY_S: i64 = 86_400;

/// The UTC date and hour of `unix_s`, seconds since the Unix epoch: `(year, month, day, hour)`.
pub(crate) fn date_hour(unix_s: i64) -> (i64, i64, i64, i64) {
    let days = unix_s.div_euclid(DAY_S);
    let hour = unix_s.rem_euclid(DAY_S) / 3_600;
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    (year, month, day, hour)
}

/// Seconds since the Unix epoch at the start of a UTC date, or `None` for a month outside 1 to
/// 12 or a day outside the month.
pub(crate) fn unix_day_start(year: i64, month: i64, day: i64) -> Option<i64> {
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let month_days = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return None,
    };
    if !(1..=month_days).contains(&day) {
        return None;
    }
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = if month > 2 { month - 3 } else { month + 9 };
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Some((era * 146_097 + doe - 719_468) * DAY_S)
}

/// The moment an HTTP date names, in seconds since the Unix epoch, in the three forms
/// [RFC 9110 §5.6.7](https://www.rfc-editor.org/rfc/rfc9110#section-5.6.7) has a reader accept:
/// `Sun, 06 Nov 1994 08:49:37 GMT`, and the obsolete `Sunday, 06-Nov-94 08:49:37 GMT` and
/// `Sun Nov  6 08:49:37 1994`. `None` for anything else, or a date before 1970.
///
/// The RFC reads a two-digit year against today's date. This reads no clock: 70 to 99 are 1970 to
/// 1999 and the rest 2000 to 2069, the same year for any date within 40 years of 2026. The weekday
/// isn't held to the date.
pub(crate) fn http_date(text: &str) -> Option<u64> {
    let words: Vec<&str> = text
        .split([' ', ',', '-'])
        .filter(|word| !word.is_empty())
        .collect();
    let (day, month, year, time) = match words[..] {
        [_, day, month, year, time, "GMT"] => (day, month, year, time),
        [_, month, day, time, year] => (day, month, year, time),
        _ => return None,
    };
    let month = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ]
    .iter()
    .position(|name| *name == month)?;
    let year = match (year.len(), digits(year)?) {
        (2, short @ 70..) => 1_900 + short,
        (2, short) => 2_000 + short,
        (4, year) => year,
        _ => return None,
    };
    let clock: Vec<&str> = time.split(':').collect();
    let [hour, minute, second] = clock[..] else {
        return None;
    };
    let (hour, minute, second) = (digits(hour)?, digits(minute)?, digits(second)?);
    // A second of 60 is a leap second's.
    if hour > 23 || minute > 59 || second > 60 {
        return None;
    }
    let day_start = unix_day_start(year, i64::try_from(month).ok()? + 1, digits(day)?)?;
    u64::try_from(day_start + hour * 3_600 + minute * 60 + second).ok()
}

/// A number of one to four digits and nothing else, so no sign.
fn digits(text: &str) -> Option<i64> {
    let plain = (1..=4).contains(&text.len()) && text.bytes().all(|b| b.is_ascii_digit());
    plain.then(|| text.parse().ok()).flatten()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// RFC 9110 §5.6.7's own examples, one moment in its three forms, and each kind of text that
    /// is no HTTP date.
    #[test]
    fn an_http_date_reads_in_its_three_forms() {
        for text in [
            "Sun, 06 Nov 1994 08:49:37 GMT",
            "Sunday, 06-Nov-94 08:49:37 GMT",
            "Sun Nov  6 08:49:37 1994",
        ] {
            assert_eq!(http_date(text), Some(784_111_777), "{text}");
        }
        // 2026-10-24 12:00 UTC, with a two-digit year of this century.
        assert_eq!(
            http_date("Saturday, 24-Oct-26 12:00:00 GMT"),
            Some(1_792_843_200)
        );
        for text in [
            "",
            "Sun, 06 Nov 1994 08:49:37",
            "Sun, 06 Nov 1994 08:49:37 EST",
            "Sun, 06 nov 1994 08:49:37 GMT",
            "Sun, 31 Nov 1994 08:49:37 GMT",
            "Sun, 06 Nov 1994 24:49:37 GMT",
            "Sun, 06 Nov 1994 08:49 GMT",
            "Sun, 06 Nov 1994 08:+9:37 GMT",
            "Sun, 06 Nov 194 08:49:37 GMT",
            "Wed, 31 Dec 1969 23:59:59 GMT",
        ] {
            assert_eq!(http_date(text), None, "{text:?}");
        }
    }

    #[test]
    fn dates_match_known_days_both_ways() {
        // (seconds, year, month, day, hour): the epoch, a leap day, the last hour of a century
        // that is a leap year, and the recordings' days.
        for (unix_s, y, m, d, h) in [
            (0, 1970, 1, 1, 0),
            (951_782_400, 2000, 2, 29, 0),
            (978_303_600, 2000, 12, 31, 23),
            (1_750_507_200, 2025, 6, 21, 12),
            (1_736_942_400, 2025, 1, 15, 12),
        ] {
            assert_eq!(date_hour(unix_s), (y, m, d, h));
            assert_eq!(unix_day_start(y, m, d), Some(unix_s - h * 3_600));
        }
    }

    #[test]
    fn every_day_of_four_centuries_round_trips() {
        // 1970 to 2370: every leap rule, and each day's start maps back to its own date.
        let mut unix_s = 0;
        while unix_s < 146_097 * DAY_S {
            let (y, m, d, h) = date_hour(unix_s);
            assert_eq!(h, 0);
            assert_eq!(unix_day_start(y, m, d), Some(unix_s));
            unix_s += DAY_S;
        }
    }

    #[test]
    fn impossible_dates_are_refused() {
        assert_eq!(unix_day_start(2025, 2, 29), None);
        assert_eq!(unix_day_start(1900, 2, 29), None);
        assert!(unix_day_start(2000, 2, 29).is_some());
        assert_eq!(unix_day_start(2025, 4, 31), None);
        assert_eq!(unix_day_start(2025, 13, 1), None);
        assert_eq!(unix_day_start(2025, 0, 1), None);
        assert_eq!(unix_day_start(2025, 1, 0), None);
    }
}
