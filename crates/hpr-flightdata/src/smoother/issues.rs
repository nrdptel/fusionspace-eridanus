//! The known issues a smoothed track meets: where a smoothed height, a smoothed speed or one of
//! their intervals is known to lean, or isn't checked ([ADR-414][adr-414]).
//!
//! **What it is for.** A smoothed number is a claim, and five open issues bear on it. A flyer
//! reading a smoothed apogee or a smoothed speed should see which of them this log meets, by
//! number, beside the number itself: [`Smoothed::issues`] gives them, and `hpr analyze`,
//! `hpr compare` and Python's `FlightLog.smoothed()` print them.
//!
//! **How far to trust it.** A warning says which way a number may lean, not by how much on this
//! log. A lean no issue records still goes unsaid. The sign of each, from the issue's own
//! evidence, is in `docs/research/flattering-side-sort.toml`.
//!
//! [adr-414]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0414-m10-2b3-in-ten-the-warnings-by-where-their-numbers-print.md

use serde::{Deserialize, Serialize};

use super::Smoothed;

/// The height above the pad past which a track whose air rests on its prior warns of
/// [`SmootherIssue::GainHigherUp`] (#1752), m: the highest apogee in the synthetic flights'
/// census, 4,810 m on set B (`validation/reports/synthetic-flights.md`, the sets' apogees, to
/// three figures), taken down to the 100 m below. `cargo test -p xtask` holds it to that report.
///
/// The prior's shortfall grows with the height (`the_gains_part_of_the_air_prior_falls_short_higher_up`
/// in the smoother's tests prints it), and the issue records what it costs the intervals as
/// untested where no synthetic flight climbs. The line is HPR Sim's choice of where that begins.
pub const GAIN_ISSUE_HEIGHT_M: f64 = 4_800.0;

/// The share of its prior's standard deviation the day's air must end the log under
/// ([`super::Health::air_sd_over_prior`]) for the track's air to count as measured: a half, HPR
/// Sim's choice. The prior then holds a quarter of what the log knows of the air, the rest a
/// trusted receiver's fixes. At or over it the heights still rest on the prior, and the track
/// warns of [`SmootherIssue::DaysAirPrior`] and, high enough, of [`SmootherIssue::GainHigherUp`].
pub const AIR_ON_PRIOR_SHARE: f64 = 0.5;

/// A known issue a smoothed track meets, by its number on GitHub ([`Smoothed::issues`]).
///
/// | issue | what it says | where it warns |
/// |---|---|---|
/// | #981 | the 90% intervals are checked on synthetic flights alone; no real flight with a truth taken apart from its log has checked them | every smoothed track |
/// | #1041 | the day's air is held at a prior of 15 K either side of standard that no measurement of launch days backs; on a hotter day the true height lies above the interval | a track whose air rests on its prior |
/// | #1073 | the smoothed apogee lies past the reading's bound, for causes not all traced | a track whose health card says so |
/// | #1752 | the allowance for the barometer's gain falls short of the gain's error higher up | a track whose air rests on its prior that climbs past [`GAIN_ISSUE_HEIGHT_M`] |
/// | #1760 | the vertical speed at apogee leans low on the synthetic flights | every smoothed track, on its speeds |
///
/// A track's air rests on its prior unless a trusted receiver's fixes brought its spread under
/// [`AIR_ON_PRIOR_SHARE`] of the prior's: with no receiver, with one never trusted, and with one
/// trusted over too little of the flight's heights to tell the air.
///
/// A condition a log can't show warns wherever it may hold, as the day's-air warnings do
/// ([`crate::readings::KnownAirIssue`]): nothing in a log says the day was hot, so #1041 warns on
/// every track whose air rests on the prior.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum SmootherIssue {
    /// [#981](https://github.com/nrdptel/fusionspace-eridanus/issues/981): no real flight with
    /// an independent truth has checked the smoother's intervals.
    NoRealFlight,
    /// [#1041](https://github.com/nrdptel/fusionspace-eridanus/issues/1041): no measurement of
    /// launch days backs the day's-air prior, and on a hotter day the true height lies above
    /// the interval.
    DaysAirPrior,
    /// [#1073](https://github.com/nrdptel/fusionspace-eridanus/issues/1073): the smoothed apogee
    /// lies past the reading's bound.
    ApogeePastReadingBound,
    /// [#1752](https://github.com/nrdptel/fusionspace-eridanus/issues/1752): the prior's part
    /// for the barometer's gain falls short of the gain's error higher up.
    GainHigherUp,
    /// [#1760](https://github.com/nrdptel/fusionspace-eridanus/issues/1760): the smoothed speed
    /// at apogee leans low.
    SpeedAtApogee,
}

impl SmootherIssue {
    /// Every issue, in the order of their numbers.
    pub const ALL: [Self; 5] = [
        Self::NoRealFlight,
        Self::DaysAirPrior,
        Self::ApogeePastReadingBound,
        Self::GainHigherUp,
        Self::SpeedAtApogee,
    ];

    /// The issue's number on GitHub.
    #[must_use]
    pub const fn number(self) -> u32 {
        match self {
            Self::NoRealFlight => 981,
            Self::DaysAirPrior => 1041,
            Self::ApogeePastReadingBound => 1073,
            Self::GainHigherUp => 1752,
            Self::SpeedAtApogee => 1760,
        }
    }

    /// The issue's page.
    #[must_use]
    pub fn url(self) -> String {
        format!(
            "https://github.com/nrdptel/fusionspace-eridanus/issues/{}",
            self.number()
        )
    }

    /// Whether the issue bears on a smoothed height or its interval: what `hpr analyze` prints
    /// of a smoothed track, its apogee.
    #[must_use]
    pub const fn bears_on_height(self) -> bool {
        !matches!(self, Self::SpeedAtApogee)
    }

    /// Whether the issue bears on a smoothed speed or its standard error: what `hpr compare`
    /// takes from a smoothed track, its speed residuals. A smoothed speed is taken off the
    /// barometer's scale by the day's air as a height is, and carries the air's spread, so the
    /// prior's two issues bear on it too. The apogee's place past a reading's bound is a height's.
    #[must_use]
    pub const fn bears_on_speed(self) -> bool {
        !matches!(self, Self::ApogeePastReadingBound)
    }

    /// What the issue means for the smoothed numbers, in a sentence that starts with its number.
    #[must_use]
    pub const fn message(self) -> &'static str {
        match self {
            Self::NoRealFlight => {
                "issue #981: the smoother's 90% intervals are checked on synthetic flights alone; \
                 no real flight with a truth taken apart from its log has checked them, and a \
                 real logger's port, noise or charges may make them miss more often than they say"
            }
            Self::DaysAirPrior => {
                "issue #1041: with no trusted GNSS track across the flight's heights, the \
                 smoothed heights and speeds hold the day's air at a prior of 15 K either side of \
                 the standard atmosphere, which no measurement of launch days backs; on a day \
                 hotter than that the truth lies outside the interval, the heights and speeds \
                 reading too small, and on a colder day too large"
            }
            Self::ApogeePastReadingBound => {
                "issue #1073: the smoothed apogee lies past the reading's bound, so the track has \
                 gone wrong around its top, for causes not all traced; go by the reading"
            }
            Self::GainHigherUp => {
                "issue #1752: the track climbs past 4,800 m above its pad, near the top of the \
                 synthetic flights the intervals were tested on; with no trusted GNSS track \
                 across the flight's heights, the allowance for the barometer's gain falls short \
                 of the gain's error by more the higher the track, and what that costs is \
                 untested up there, so the intervals may be too narrow"
            }
            Self::SpeedAtApogee => {
                "issue #1760: the smoothed vertical speed at apogee leans low on the synthetic \
                 flights, the truth above its 90% interval more often than below, cause not \
                 found; near apogee a climb may read slower than it was and a fall faster"
            }
        }
    }
}

impl Smoothed {
    /// The known issues this track meets, in the order of their numbers ([`SmootherIssue`]).
    ///
    /// A track's air rests on its prior unless the log ends with the air's spread under
    /// [`AIR_ON_PRIOR_SHARE`] of the prior's ([`super::Health::air_sd_over_prior`]). Only a
    /// trusted receiver's fixes narrow it, and only by the heights they span: one trusted for a
    /// few seconds leaves the air where the prior put it. A share or a height that isn't a number
    /// warns, so a broken number can't hide an issue.
    #[must_use]
    pub fn issues(&self) -> Vec<SmootherIssue> {
        // Written so that a share that isn't a number counts as on the prior.
        let air_on_its_prior = !matches!(
            self.health
                .air_sd_over_prior
                .partial_cmp(&AIR_ON_PRIOR_SHARE),
            Some(std::cmp::Ordering::Less)
        );
        let past_the_tested = self
            .height_m
            .iter()
            .any(|height| height.is_nan() || *height > GAIN_ISSUE_HEIGHT_M);
        SmootherIssue::ALL
            .into_iter()
            .filter(|issue| match issue {
                SmootherIssue::NoRealFlight | SmootherIssue::SpeedAtApogee => true,
                SmootherIssue::DaysAirPrior => air_on_its_prior,
                SmootherIssue::ApogeePastReadingBound => self.health.apogee_past_reading_bound,
                SmootherIssue::GainHigherUp => air_on_its_prior && past_the_tested,
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Health, Liftoff, LiftoffFrom};
    use super::*;

    /// A track of three moments that tops out at `top_m`, its air ending at `air_share` of its
    /// prior's spread and its apogee past the reading's bound or not: what [`Smoothed::issues`]
    /// reads.
    fn track(top_m: f64, air_share: f64, past_bound: bool) -> Smoothed {
        Smoothed {
            time_s: vec![0.0, 10.0, 20.0],
            height_m: vec![0.0, top_m, 0.0],
            height_sd_m: vec![1.0; 3],
            speed_m_s: vec![0.0; 3],
            speed_sd_m_s: vec![1.0; 3],
            liftoff: Liftoff {
                time_s: 0.0,
                bound_s: 0.1,
                from: LiftoffFrom::Barometer,
            },
            apogee_time_s: 10.0,
            apogee_is_floor: false,
            health: Health {
                sensors: Vec::new(),
                deweighted: Vec::new(),
                rejected: Vec::new(),
                // Whether a receiver was trusted at all isn't the condition: its share is.
                gnss_trusted_s: (air_share < 1.0).then_some(12.0),
                air_sd_over_prior: air_share,
                baro_minus_inertial_at_apogee_m: None,
                unsmoothed_steps: 0,
                assumed_pad: false,
                accelerometer_set_aside: false,
                apogee_less_reading_m: past_bound.then_some(-400.0),
                apogee_past_reading_bound: past_bound,
            },
        }
    }

    fn numbers(track: &Smoothed) -> Vec<u32> {
        track
            .issues()
            .into_iter()
            .map(SmootherIssue::number)
            .collect()
    }

    /// Each issue's own condition, from both sides: the interval's and the speed's two warn on
    /// every track; the day's air only where the air rests on its prior; the apogee's only on the
    /// card's flag; the gain's only past the line with the air on its prior.
    #[test]
    fn a_track_warns_of_each_issue_only_where_its_condition_holds() {
        // A low barometric track, its apogee within the reading's bound.
        assert_eq!(numbers(&track(1_500.0, 1.0, false)), [981, 1041, 1760]);
        // The same with a receiver's fixes across its heights: the air is measured.
        assert_eq!(numbers(&track(1_500.0, 0.1, false)), [981, 1760]);
        // The apogee past the reading's bound, with the air measured or not.
        assert_eq!(numbers(&track(1_500.0, 0.1, true)), [981, 1073, 1760]);
        assert_eq!(numbers(&track(1_500.0, 1.0, true)), [981, 1041, 1073, 1760]);
        // The gain's line: at it nothing, a meter past it the warning, and none with the air
        // measured however high.
        assert_eq!(
            numbers(&track(GAIN_ISSUE_HEIGHT_M, 1.0, false)),
            [981, 1041, 1760]
        );
        assert_eq!(
            numbers(&track(GAIN_ISSUE_HEIGHT_M + 1.0, 1.0, false)),
            [981, 1041, 1752, 1760]
        );
        assert_eq!(numbers(&track(9_000.0, 0.1, false)), [981, 1760]);
    }

    /// A receiver trusted at some moment isn't an air measured: the share its fixes left decides,
    /// from both sides of the line and at it.
    #[test]
    fn a_receiver_that_told_the_air_little_leaves_it_on_its_prior() {
        let just_under = AIR_ON_PRIOR_SHARE - 1e-9;
        assert_eq!(numbers(&track(9_000.0, just_under, false)), [981, 1760]);
        for share in [AIR_ON_PRIOR_SHARE, 0.9, 0.999] {
            let warned = track(9_000.0, share, false);
            assert!(warned.health.gnss_trusted_s.is_some());
            assert_eq!(numbers(&warned), [981, 1041, 1752, 1760], "{share}");
        }
        // A share that isn't a number can't be shown to lie under the line.
        assert_eq!(numbers(&track(1_500.0, f64::NAN, false)), [981, 1041, 1760]);
    }

    /// A height that isn't a number can't be shown to lie under the line, so it warns.
    #[test]
    fn a_height_that_isnt_a_number_warns_of_the_gain() {
        assert!(
            track(f64::NAN, 1.0, false)
                .issues()
                .contains(&SmootherIssue::GainHigherUp)
        );
        // With the air measured the gain's part isn't the prior's to fall short of.
        assert!(
            !track(f64::NAN, 0.1, false)
                .issues()
                .contains(&SmootherIssue::GainHigherUp)
        );
    }

    /// The numbers rise, each message starts with its own, and each page is the issue's.
    #[test]
    fn each_issue_names_its_number_in_its_message_and_its_page() {
        let numbers: Vec<u32> = SmootherIssue::ALL.iter().map(|i| i.number()).collect();
        assert_eq!(numbers, [981, 1041, 1073, 1752, 1760]);
        for issue in SmootherIssue::ALL {
            let number = issue.number();
            assert!(
                issue.message().starts_with(&format!("issue #{number}: ")),
                "{}",
                issue.message()
            );
            assert!(issue.url().ends_with(&format!("/issues/{number}")));
            // Every issue bears on something a surface prints.
            assert!(issue.bears_on_height() || issue.bears_on_speed());
        }
        // The line the gain's message states is the constant's.
        assert!(
            SmootherIssue::GainHigherUp
                .message()
                .contains("past 4,800 m")
        );
        assert!((GAIN_ISSUE_HEIGHT_M - 4_800.0).abs() < f64::EPSILON);
    }

    /// What each surface prints: the speed's issue isn't a height's, and the apogee's place past
    /// its reading's bound isn't a speed's.
    #[test]
    fn the_heights_and_the_speeds_issues_are_told_apart() {
        let on_height: Vec<u32> = SmootherIssue::ALL
            .into_iter()
            .filter(|i| i.bears_on_height())
            .map(SmootherIssue::number)
            .collect();
        assert_eq!(on_height, [981, 1041, 1073, 1752]);
        let on_speed: Vec<u32> = SmootherIssue::ALL
            .into_iter()
            .filter(|i| i.bears_on_speed())
            .map(SmootherIssue::number)
            .collect();
        assert_eq!(on_speed, [981, 1041, 1752, 1760]);
    }
}
