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
//! - [`NO_HOBBY_FIN_MEASURED`] (#675): every measured fin's flutter error, and the largest.
//! - [`NOT_HELD_OUT`] (#676): every real flight's apogee error, and every mean of them.
//! - [`BASE_UNDER_POWER`] (#667): HPR Sim's apogee error on a scoreboard or a benchmark.
//! - [`PORT_AND_VENT`] (#1344): the climb's RMS, or its residuals, against a barometric log.
//! - [`BOOST_CUT_LONG_RUN`] (#1774): every apogee predicted from the boost cut, and every mean
//!   of them.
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

/// [#667](https://github.com/nrdptel/fusionspace-eridanus/issues/667): HPR Sim's base drag while a
/// motor burns, beside HPR Sim's apogee errors on the scoreboard and in the open benchmark.
pub const BASE_UNDER_POWER: ReportIssue = ReportIssue {
    number: 667,
    text: "issue #667: while a motor burns, HPR Sim keeps the whole base's coasting drag. Tests with \
           a jet put that off either way, and none is a hobby motor's, so HPR Sim's apogees may \
           read low or high for it",
};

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

/// [#1774](https://github.com/nrdptel/fusionspace-eridanus/issues/1774): long runs of bad
/// readings near ignition move the boost cut. Its figures are what the boost cut's test
/// `a_moved_cut_moves_the_predicted_apogee_little_and_the_bad_readings_more` in `hpr-forensics`
/// prints and pins, rounded outward: the cut moved by −1.10 to +1.40 s, the apogee by −2.1% to
/// +2.6% for the moved cut alone, by −12.0% to +13.1% for runs of bad readings past ignition, and by
/// −27.5% to +6.5% for a barometer's stalls.
///
/// It names [#2059](https://github.com/nrdptel/fusionspace-eridanus/issues/2059) beside it, on
/// the same predictions: the fit of the log up to the cut reads the bad readings near ignition
/// as they were logged, though the cut's own rules pass over them, so a run that reaches past
/// ignition moves the fitted impulse and the predicted apogee, from −12.0% to +13.1% on the
/// issue's synthetic logs; low readings put it high and high readings low, and the low side
/// flatters a waiver.
pub const BOOST_CUT_LONG_RUN: ReportIssue = ReportIssue {
    number: 1774,
    text: "issue #1774: bad readings that run past ignition, and a barometer that stalls in the \
           coast, still move the boost cut on synthetic logs, by 1.1 s early to 1.4 s late, \
           each cut after burnout. The moved cut alone shifts those logs' predicted apogees by \
           3% at most. The fit reads the bad readings too (issue #2059, which the cut's rules \
           don't stop): the runs shift it from 12% low to 14% high, the stalls from 28% low to \
           7% high, and some logs get no prediction",
};

/// [#675](https://github.com/nrdptel/fusionspace-eridanus/issues/675), evidence row G22: no measured
/// flutter onset of a hobby rocket's fin checks the criterion.
pub const NO_HOBBY_FIN_MEASURED: ReportIssue = ReportIssue {
    number: 675,
    text: "issue #675: no measured flutter onset of a hobby rocket's fin is among these (evidence \
           row [G22](../../docs/evidence.md#g22)). They are plates and wings tested in wind tunnels, \
           on rockets and on a dropped bomb, and none was glued to a tube. A fin that is may flutter \
           further below the speed HPR Sim gives than any of them did, so the largest error isn't a \
           bound",
};

/// Every issue a report warns of, in issue order.
pub const ALL: [ReportIssue; 7] = [
    BASE_UNDER_POWER,
    ASSUMED_ALTIMETER,
    NO_HOBBY_FIN_MEASURED,
    NOT_HELD_OUT,
    PORT_AND_VENT,
    ASSUMED_ALTIMETER_PREDICTED_FIRST,
    BOOST_CUT_LONG_RUN,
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

    /// The boost cut's warning names #2059, the fit that reads the bad readings the cut's rules
    /// pass over, with the sizes its issue gives, rounded outward.
    #[test]
    fn the_boost_cuts_warning_names_the_fits_bad_readings() {
        let text = BOOST_CUT_LONG_RUN.text;
        assert!(text.starts_with("issue #1774: "), "{text}");
        assert!(text.contains("(issue #2059, "), "{text}");
        assert!(text.contains("from 12% low to 14% high"), "{text}");
        assert!(
            BOOST_CUT_LONG_RUN.what().starts_with("bad readings"),
            "{text}"
        );
    }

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
            page.contains("and some logs get no prediction. **Covers:** every prediction.\n"),
            "{page}"
        );
        assert!(!page.contains("#676"), "{page}");
    }

    #[test]
    fn names_join_in_words() {
        assert_eq!(joined(&[]), "");
        assert_eq!(joined(&["a"]), "a");
        assert_eq!(joined(&["a", "b"]), "a and b");
        assert_eq!(joined(&["a", "b", "c"]), "a, b and c");
    }
}
