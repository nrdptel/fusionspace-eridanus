//! The open issues a validation report warns of, beside the numbers they bear on ([ADR-414]
//! decision 1's first outcome; [ADR-420]).
//!
//! A report that prints a number one of these issues bears on lists the issue in a *Known
//! issues* section: one line an issue, naming it, saying what it may do to the number, and
//! naming the flights or cells it covers. The section is written from the report's own data,
//! so it moves no number. Each report decides which issues its numbers meet:
//!
//! - [`ASSUMED_ALTIMETER`] (#674): a flight compared first whose altimeter is taken as
//!   barometric without evidence, on its apogee error and on any mean that includes it.
//! - [`ASSUMED_ALTIMETER_PREDICTED_FIRST`] (#1403): the same, for a flight predicted first.
//! - [`NOT_HELD_OUT`] (#676): every real flight's apogee error, and every mean of them.
//! - [`PORT_AND_VENT`] (#1344): the climb's RMS, or its residuals, against a barometric log.
//! - [`BOOST_CUT_LONG_RUN`] (#1774) and [`BOOST_CUT_SHORT_BURN`] (#1979): every apogee
//!   predicted from the boost cut, and every mean of them.
//!
//! [ADR-414]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0414-m10-2b3-in-ten-the-warnings-by-where-their-numbers-print.md
//! [ADR-420]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0420-m10-2b20-the-reports-warnings.md

use std::fmt::Write as _;

use serde::Serialize;

/// Where an issue's page is, less its number.
pub const ISSUE_URL: &str = "https://github.com/nrdptel/fusionspace-eridanus/issues/";

/// An open issue a report warns of, and the warning it prints. Serialized only: a report's
/// warnings are written from its data, never read back ([ADR-420], the decision on the reports'
/// warnings).
///
/// [ADR-420]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0420-m10-2b20-the-reports-warnings.md
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct ReportIssue {
    /// The issue's number.
    pub number: u32,
    /// The warning as the report prints it: `issue #<number>: ` and what the issue may do to the
    /// number.
    pub text: &'static str,
}

/// [#674](https://github.com/nrdptel/fusionspace-eridanus/issues/674), evidence row G21: a flight
/// compared first whose altimeter is taken as barometric without evidence of how it made its
/// height.
pub const ASSUMED_ALTIMETER: ReportIssue = ReportIssue {
    number: 674,
    text: "issue #674: the altimeter is taken as barometric without evidence of how it made its \
           height, none is calibrated, and the design's fin edges are guesses (evidence row \
           [G21](../../docs/evidence.md#g21)). If the log gives a height climbed, HPR Sim's \
           heights must be read as heights too. On a day warmer than the standard atmosphere, \
           HPR Sim's heights then rise: a high apogee error grows and a low one shrinks. A \
           colder day does the reverse, and a climb's RMS may move either way",
};

/// [#1403](https://github.com/nrdptel/fusionspace-eridanus/issues/1403), evidence row G39: a
/// flight predicted first whose altimeter is taken as barometric without evidence of its make
/// or sensor.
pub const ASSUMED_ALTIMETER_PREDICTED_FIRST: ReportIssue = ReportIssue {
    number: 1403,
    text: "issue #1403: the altimeter is taken as barometric without evidence of its make or \
           sensor, and the prediction is read the same way (evidence row \
           [G39](../../docs/evidence.md#g39)). If the log gives a height climbed, HPR Sim's \
           heights must be read as heights too. On a day warmer than the standard atmosphere, \
           HPR Sim's heights then rise: a high apogee error grows and a low one shrinks. A \
           colder day does the reverse",
};

/// [#676](https://github.com/nrdptel/fusionspace-eridanus/issues/676), evidence row G24: no real
/// flight is held out from every choice of model and fit with its prediction written before its
/// log is read.
pub const NOT_HELD_OUT: ReportIssue = ReportIssue {
    number: 676,
    text: "issue #676: no flight here is held out from every choice of model and every fit with \
           its prediction written before its log is read (evidence row \
           [G24](../../docs/evidence.md#g24)). A flight predicted first had its prediction \
           written first, but the model has changed since. So these errors don't yet measure a \
           flight the model has never seen, and which way that moves them is not measured",
};

/// [#1344](https://github.com/nrdptel/fusionspace-eridanus/issues/1344): a barometer's port or
/// vent error during the climb, beside a climb's RMS or residuals.
pub const PORT_AND_VENT: ReportIssue = ReportIssue {
    number: 1344,
    text: "issue #1344: a barometer's port or vent can make its trace read tens to hundreds of \
           meters off during the climb, on documented flights the issue cites. A trace read low \
           makes a simulation that climbs too slowly look closer, so a climb's RMS and residuals \
           may flatter it. They carry no band for it",
};

/// [#1979](https://github.com/nrdptel/fusionspace-eridanus/issues/1979): bad readings just before a
/// 0.125 s burn still move the boost cut early on synthetic logs sampled every 0.07 or 0.1 s, and
/// on one at 20 Hz. It follows
/// [#1767](https://github.com/nrdptel/fusionspace-eridanus/issues/1767), whose fix refuses most
/// such logs at 20 Hz and keeps a step down that stays from cutting late on the logs it swept.
pub const BOOST_CUT_SHORT_BURN: ReportIssue = ReportIssue {
    number: 1979,
    text: "issue #1979: bad readings just before a 0.125 s burn still move the \
           [boost cut](https://hpr.fusionspace.co/physics/flight-fit.html#apogee-from-the-boost) \
           early on synthetic logs sampled every 0.07 or 0.1 s, and on one at 20 Hz. What that \
           does to the predicted apogee is not measured",
};

/// [#1774](https://github.com/nrdptel/fusionspace-eridanus/issues/1774): long runs of bad
/// readings near ignition move the boost cut.
pub const BOOST_CUT_LONG_RUN: ReportIssue = ReportIssue {
    number: 1774,
    text: "issue #1774: bad readings near ignition, from one sample to long runs, and a \
           barometer that stalls in the coast after a short burn still move the boost cut early \
           or late on synthetic logs. The cut has no rule that tells such a log from a clean \
           one, and what that does to the predicted apogee is not measured",
};

/// Every issue a report warns of, in issue order.
pub const ALL: [ReportIssue; 6] = [
    ASSUMED_ALTIMETER,
    NOT_HELD_OUT,
    PORT_AND_VENT,
    ASSUMED_ALTIMETER_PREDICTED_FIRST,
    BOOST_CUT_LONG_RUN,
    BOOST_CUT_SHORT_BURN,
];

impl ReportIssue {
    /// The issue's page.
    #[must_use]
    pub fn url(self) -> String {
        format!("{ISSUE_URL}{}", self.number)
    }

    /// The warning less its leading `issue #<number>: `.
    #[must_use]
    pub fn what(self) -> &'static str {
        self.text
            .split_once(": ")
            .map_or(self.text, |(_, rest)| rest)
    }
}

/// One warning a report prints: the issue, and what of the report it covers. Serialized only,
/// as [`ReportIssue`] is.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Warning {
    /// The issue.
    pub issue: ReportIssue,
    /// What it covers, as a phrase: the flights and the numbers, such as `Bella Lui and Cavour:
    /// their apogee errors`.
    pub on: String,
}

impl Warning {
    /// A warning of `issue` on `on`.
    #[must_use]
    pub fn new(issue: ReportIssue, on: impl Into<String>) -> Self {
        Self {
            issue,
            on: on.into(),
        }
    }
}

/// The *Known issues* section: a heading, a sentence and one line a warning, each naming its
/// issue and what it covers. Empty when there is no warning, so a report none of whose numbers
/// meets a condition prints none.
#[must_use]
pub fn section(warnings: &[Warning]) -> String {
    if warnings.is_empty() {
        return String::new();
    }
    let mut page = String::from(
        "## Known issues\n\nOpen issues that bear on numbers in this report, each with what it \
         covers. None of them changes a number here. Each says which way it may err, or that \
         the way is not measured.\n\n",
    );
    for warning in warnings {
        let issue = warning.issue;
        let _ = writeln!(
            page,
            "- [issue #{}]({}): {}. **Covers:** {}.",
            issue.number,
            issue.url(),
            issue.what(),
            warning.on
        );
    }
    page.push('\n');
    page
}

/// `names` joined as a list in words: `A`, `A and B`, `A, B and C`.
#[must_use]
pub fn joined(names: &[&str]) -> String {
    match names {
        [] => String::new(),
        [one] => (*one).to_owned(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_warning_names_its_own_issue_first() {
        let mut numbers: Vec<u32> = ALL.iter().map(|issue| issue.number).collect();
        assert!(
            numbers.windows(2).all(|pair| pair[0] < pair[1]),
            "{numbers:?}: issue order"
        );
        for issue in ALL {
            assert!(
                issue
                    .text
                    .starts_with(&format!("issue #{}: ", issue.number)),
                "{issue:?}"
            );
            assert!(!issue.what().starts_with("issue #"), "{issue:?}");
            assert!(!issue.what().ends_with('.'), "{issue:?}");
        }
        numbers.sort_unstable();
        numbers.dedup();
        assert_eq!(numbers.len(), ALL.len());
    }

    #[test]
    fn no_warning_prints_no_section_and_each_one_prints_its_line() {
        assert_eq!(section(&[]), "");
        let page = section(&[
            Warning::new(ASSUMED_ALTIMETER, "Bella Lui: its apogee error"),
            Warning::new(BOOST_CUT_LONG_RUN, "every prediction"),
        ]);
        assert!(page.starts_with("## Known issues\n\n"), "{page}");
        assert!(
            page.contains(
                "- [issue #674](https://github.com/nrdptel/fusionspace-eridanus/issues/674): the \
                 altimeter is taken as barometric"
            ),
            "{page}"
        );
        assert!(
            page.contains("is not measured. **Covers:** every prediction.\n"),
            "{page}"
        );
        assert!(!page.contains("#1979"), "{page}");
    }

    #[test]
    fn names_join_in_words() {
        assert_eq!(joined(&[]), "");
        assert_eq!(joined(&["a"]), "a");
        assert_eq!(joined(&["a", "b"]), "a and b");
        assert_eq!(joined(&["a", "b", "c"]), "a, b and c");
    }
}
