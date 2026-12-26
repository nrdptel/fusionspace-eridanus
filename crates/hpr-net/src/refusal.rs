//! Why a fetch brought nothing back, typed: a failure in the transport's words, or the server's
//! refusal by its HTTP status and `Retry-After`, so no caller reads a status out of a message.

use serde::{Deserialize, Serialize};

use crate::civil;

/// Why a [`Transport`](crate::Transport) fetched nothing. A plain reason converts into one:
/// `Err("no route to host".into())`.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum TransportError {
    /// An answer that can't be used (too long, cut off): a short reason. It is about the one URL,
    /// so the next is asked for.
    #[error("{0}")]
    Failed(String),
    /// The server couldn't be reached, or stopped answering (no connection, a certificate refused, a
    /// timeout): a short reason. It is about every URL of that server, so a
    /// [`Client`](crate::Client) leaves it alone for [`UNREACHED_S`](crate::UNREACHED_S).
    #[error("{0}")]
    Unreached(String),
    /// The server answered with an HTTP status other than a success, 2xx
    /// ([RFC 9110 §15](https://www.rfc-editor.org/rfc/rfc9110#section-15)).
    #[error("http status: {status}")]
    Status {
        /// The status, such as 403 or 429.
        status: u16,
        /// The answer's `Retry-After`, when it has one that reads.
        retry_after: Option<RetryAfter>,
    },
}

impl From<String> for TransportError {
    fn from(reason: String) -> Self {
        Self::Failed(reason)
    }
}

impl From<&str> for TransportError {
    fn from(reason: &str) -> Self {
        Self::Failed(reason.to_owned())
    }
}

/// An answer's `Retry-After` header: how long the server asks to be left alone, in either form
/// [RFC 9110 §10.2.3](https://www.rfc-editor.org/rfc/rfc9110#section-10.2.3) allows. A 429 (too
/// many requests, [RFC 6585 §4](https://www.rfc-editor.org/rfc/rfc6585#section-4)) or a 503
/// (service unavailable) may carry one, and need not.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RetryAfter {
    /// A wait from when the answer came, s.
    Seconds(u64),
    /// A moment, in seconds since the Unix epoch.
    At(u64),
}

impl RetryAfter {
    /// Reads the header's value: a whole number of seconds (`120`), or an HTTP date in any of the
    /// three forms [RFC 9110 §5.6.7](https://www.rfc-editor.org/rfc/rfc9110#section-5.6.7) has a
    /// reader accept (`Fri, 31 Dec 1999 23:59:59 GMT`). `None` for anything else, which counts as
    /// no `Retry-After` at all.
    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        let value = value.trim();
        if !value.is_empty() && value.bytes().all(|b| b.is_ascii_digit()) {
            return value.parse().ok().map(Self::Seconds);
        }
        civil::http_date(value).map(Self::At)
    }

    /// The wait it asks for from `now_s` (seconds since the Unix epoch), s: 0 for a moment
    /// already past.
    #[must_use]
    pub fn wait_s(self, now_s: u64) -> u64 {
        match self {
            Self::Seconds(wait_s) => wait_s,
            Self::At(unix_s) => unix_s.saturating_sub(now_s),
        }
    }
}

/// A server's refusal: the HTTP status it answered with, and the wait it asks for.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ServerRefusal {
    /// The HTTP status: any but a success, 2xx.
    pub status: u16,
    /// How much longer the server asks to be left alone, s, from its [`RetryAfter`]; `None` when
    /// it gave none that reads.
    pub retry_after_s: Option<u64>,
}

impl ServerRefusal {
    /// A refusal by `status`, asking for a wait of `retry_after_s` seconds if it asked for one.
    #[must_use]
    pub fn new(status: u16, retry_after_s: Option<u64>) -> Self {
        Self {
            status,
            retry_after_s,
        }
    }

    /// Whether the refusal is a passing one, too many requests (429) or a fault on the server's
    /// side (5xx), so the same request may be answered later.
    #[must_use]
    pub fn passes(&self) -> bool {
        matches!(self.status, 429 | 500..=599)
    }

    /// The refusal in plain words, `service` being who refused: `ThrustCurve.org refused to
    /// answer, as it has had too many requests (HTTP status 429), and asks for a wait of 2
    /// minutes`. The statuses' meanings are RFC 9110 §15's, and RFC 6585 §4's for 429.
    #[must_use]
    pub fn words(&self, service: &str) -> String {
        let status = self.status;
        let said = match status {
            400 => "refused to answer, as it can't use this request",
            401 => "refused to answer, as it wants a key HPR Sim doesn't have",
            403 => "refused to answer, as it doesn't allow this request",
            404 => "refused to answer, as it has nothing at this address",
            410 => "refused to answer, as it has taken this address away for good",
            429 => "refused to answer, as it has had too many requests",
            503 => "couldn't answer, as it is out of service for now",
            _ if status / 100 == 5 => "couldn't answer, as something is wrong on its side",
            _ if status / 100 == 4 => "refused to answer",
            _ => "answered without the data",
        };
        let wait = match self.retry_after_s {
            None | Some(0) => String::new(),
            Some(wait_s) => format!(", and asks for a wait of {}", wait_words(wait_s)),
        };
        format!("{service} {said} (HTTP status {status}){wait}")
    }
}

/// A wait in words, in the largest unit that has two of it, rounded up so that it's never short:
/// `1 second`, `90 seconds`, `2 minutes`, `24 hours`, `3 days`.
fn wait_words(wait_s: u64) -> String {
    let (count, unit) = match wait_s {
        0..120 => (wait_s, "second"),
        120..7_200 => (wait_s.div_ceil(60), "minute"),
        7_200..172_800 => (wait_s.div_ceil(3_600), "hour"),
        _ => (wait_s.div_ceil(86_400), "day"),
    };
    let plural = if count == 1 { "" } else { "s" };
    format!("{count} {unit}{plural}")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 1999-12-31 23:59:59 UTC, the date of RFC 9110's own `Retry-After` example.
    const RFC_EXAMPLE_S: u64 = 946_684_799;

    #[test]
    fn a_retry_after_reads_in_both_forms() {
        assert_eq!(RetryAfter::parse("120"), Some(RetryAfter::Seconds(120)));
        assert_eq!(RetryAfter::parse(" 0 "), Some(RetryAfter::Seconds(0)));
        let date = RetryAfter::parse("Fri, 31 Dec 1999 23:59:59 GMT").unwrap();
        assert_eq!(date, RetryAfter::At(RFC_EXAMPLE_S));
        assert_eq!(date.wait_s(RFC_EXAMPLE_S - 90), 90);
        // A moment already past asks for no wait.
        assert_eq!(date.wait_s(RFC_EXAMPLE_S + 90), 0);
        assert_eq!(RetryAfter::Seconds(5).wait_s(RFC_EXAMPLE_S), 5);
    }

    #[test]
    fn an_unreadable_retry_after_is_none() {
        for value in [
            "",
            "soon",
            "-5",
            "+5",
            "1.5",
            "120 s",
            "99999999999999999999999",
            "Fri, 31 Dec 1999 23:59:59 CET",
            "Fri, 32 Dec 1999 23:59:59 GMT",
        ] {
            assert_eq!(RetryAfter::parse(value), None, "{value:?}");
        }
    }

    /// Every wait reads in words, and never as less than was asked.
    #[test]
    fn a_wait_reads_in_words_rounded_up() {
        for (wait_s, words) in [
            (1, "1 second"),
            (119, "119 seconds"),
            (120, "2 minutes"),
            (121, "3 minutes"),
            (3_600, "60 minutes"),
            (7_200, "2 hours"),
            (86_400, "24 hours"),
            (172_801, "3 days"),
        ] {
            assert_eq!(wait_words(wait_s), words, "{wait_s}");
        }
    }

    #[test]
    fn a_refusal_says_why_and_for_how_long() {
        let words = |status, wait_s| ServerRefusal::new(status, wait_s).words("Example");
        assert_eq!(
            words(429, Some(120)),
            "Example refused to answer, as it has had too many requests (HTTP status 429), and \
             asks for a wait of 2 minutes"
        );
        assert_eq!(
            words(429, Some(0)),
            "Example refused to answer, as it has had too many requests (HTTP status 429)"
        );
        assert_eq!(
            words(418, None),
            "Example refused to answer (HTTP status 418)"
        );
        assert_eq!(
            words(304, None),
            "Example answered without the data (HTTP status 304)"
        );
    }
}
