//! The known issues a smoothed track meets: where a smoothed height, a smoothed speed or one of
//! their intervals is known to lean, or isn't checked ([ADR-414][adr-414]).
//!
//! **What it is for.** A smoothed number is a claim, and twelve open issues bear on it. A flyer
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

use super::{Deweighted, Sensor, Smoothed};
use crate::log::LogFormat;
use crate::readings::{SYNTHETIC_PAD_S, TRANSONIC_SPEED_M_S};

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
/// | #717 | no hobby receiver's altitude lag in a boost has been measured against an independent height | a track that fuses a trusted receiver's fixes ([`super::Health::gnss_trusted_s`]) |
/// | #725 | the synthetic loggers' noise, which the intervals were judged on, was never compared with real logs of each family | every smoothed track |
/// | #875 | a supersonic Blue Raven's accelerometer reads its coast's speed high, an error the synthetic Blue Raven never draws | a track that may be a Blue Raven's ([`Smoothed::log_format`], [`LogFormat::may_be_blue_raven`]) that fuses its accelerometer and climbs to [`TRANSONIC_SPEED_M_S`] |
/// | #876 | the synthetic logs the intervals were judged on start [`SYNTHETIC_PAD_S`] or more before liftoff, where real files start closer | a track whose readings' pad, to liftoff's earliest time, is shorter than that ([`Smoothed::pad_s`]) |
/// | #958 | the synthetic barometers' noise isn't a real file's | every track that fuses a barometer |
/// | #981 | the 90% intervals are checked on synthetic flights alone; no real flight with a truth taken apart from its log has checked them | every smoothed track |
/// | #1041 | the day's air is held at a prior of 15 K either side of standard that no measurement of launch days backs; on a hotter day the true height lies above the interval | a track whose air rests on its prior |
/// | #1073 | the smoothed apogee lies past the reading's bound, for causes not all traced | a track whose health card says so |
/// | #1299 | the synthetic Blue Raven writes its barometer at 500 Hz, a real one at 50 Hz, and the synthetic Eggtimer its descent at 20 Hz, a real one at 2 Hz by default | a track that may be a Blue Raven's or an Eggtimer's: one, or one whose file can't show its logger |
/// | #1752 | the allowance for the barometer's gain falls short of the gain's error higher up | a track whose air rests on its prior that climbs past [`GAIN_ISSUE_HEIGHT_M`] |
/// | #1760 | the vertical speed at apogee leans low on the synthetic flights | every smoothed track, on its speeds |
/// | #1950 | on a public Blue Raven log the main charge's pressure pulse ran on past the barometer's [`super::CHARGE_WINDOW_S`] window, so it reaches the smoothed heights | a track that may be a Blue Raven's whose barometer was de-weighted for a charge ([`super::Deweighted::Charge`]) |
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
    /// [#717](https://github.com/nrdptel/fusionspace-eridanus/issues/717): no hobby receiver's
    /// altitude lag in a boost has been measured.
    GnssLag,
    /// [#725](https://github.com/nrdptel/fusionspace-eridanus/issues/725): no synthetic log was
    /// compared with real logs of its family.
    SyntheticNoise,
    /// [#875](https://github.com/nrdptel/fusionspace-eridanus/issues/875): a supersonic Blue
    /// Raven's accelerometer reads its coast's speed high.
    SupersonicCoast,
    /// [#876](https://github.com/nrdptel/fusionspace-eridanus/issues/876): the log holds less
    /// before liftoff than any synthetic log does.
    ShorterPad,
    /// [#958](https://github.com/nrdptel/fusionspace-eridanus/issues/958): the synthetic
    /// barometers' noise isn't a real file's.
    BarometerNoiseShape,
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
    /// [#1299](https://github.com/nrdptel/fusionspace-eridanus/issues/1299): the synthetic Blue
    /// Raven's barometer and the synthetic Eggtimer's descent are written at rates the makers'
    /// documents don't give.
    SyntheticRates,
    /// [#1752](https://github.com/nrdptel/fusionspace-eridanus/issues/1752): the prior's part
    /// for the barometer's gain falls short of the gain's error higher up.
    GainHigherUp,
    /// [#1760](https://github.com/nrdptel/fusionspace-eridanus/issues/1760): the smoothed speed
    /// at apogee leans low.
    SpeedAtApogee,
    /// [#1950](https://github.com/nrdptel/fusionspace-eridanus/issues/1950): a Blue Raven's
    /// charge can outlast the barometer's charge window. The smoother de-weights the barometer
    /// for [`super::CHARGE_WINDOW_S`] from each charge, opened at a Blue Raven `*_fired` event's
    /// time less 1.5 s (#1933). On the public Hyperion-II low-rate Blue Raven log the issue
    /// measures, the main's window runs from 47.80 to 48.30 s, while the barometer reads
    /// 1445.6 ft at 47.80 s, 4133.7 ft at 48.32 s, 2907.5 ft at 48.68 s and 1208.8 to 2247.3 ft
    /// from 48.84 to 49.20 s: the pulse reaches the smoothed heights and speeds near it. The
    /// issue gives no sign, and how long Blue Raven pulses last hasn't been measured. It warns,
    /// as #1299 does, on a log that may be a Blue Raven's, once a charge de-weighted its
    /// barometer.
    BlueRavenCharge,
}

impl SmootherIssue {
    /// Every issue, in the order of their numbers.
    pub const ALL: [Self; 12] = [
        Self::GnssLag,
        Self::SyntheticNoise,
        Self::SupersonicCoast,
        Self::ShorterPad,
        Self::BarometerNoiseShape,
        Self::NoRealFlight,
        Self::DaysAirPrior,
        Self::ApogeePastReadingBound,
        Self::SyntheticRates,
        Self::GainHigherUp,
        Self::SpeedAtApogee,
        Self::BlueRavenCharge,
    ];

    /// The issue's number on GitHub.
    #[must_use]
    pub const fn number(self) -> u32 {
        match self {
            Self::GnssLag => 717,
            Self::SyntheticNoise => 725,
            Self::SupersonicCoast => 875,
            Self::ShorterPad => 876,
            Self::BarometerNoiseShape => 958,
            Self::NoRealFlight => 981,
            Self::DaysAirPrior => 1041,
            Self::ApogeePastReadingBound => 1073,
            Self::SyntheticRates => 1299,
            Self::GainHigherUp => 1752,
            Self::SpeedAtApogee => 1760,
            Self::BlueRavenCharge => 1950,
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

    /// What the issue means for the smoothed numbers, in words that start with its number.
    #[must_use]
    pub const fn message(self) -> &'static str {
        match self {
            Self::GnssLag => {
                "issue #717: the track fuses a GNSS receiver's altitude once the smoother trusts \
                 it, and no hobby receiver's altitude lag in a boost has been measured against \
                 an independent height; one flyer reports a receiver up to 440 m behind under a \
                 valid fix, and the lag's size and sign where the smoother fuses it are unknown"
            }
            Self::SyntheticNoise => {
                "issue #725: the smoother's 90% intervals were judged on synthetic flights whose \
                 loggers' noise was drawn from datasheets and from a few public logs, and no \
                 synthetic log has been compared as a whole with real logs of its family; a real \
                 logger whose noise is louder or runs on longer from sample to sample can make \
                 them hold less than they say"
            }
            Self::SupersonicCoast => {
                "issue #875: the track fuses an accelerometer that may be a Blue Raven's, on a \
                 climb that may have passed Mach 1. On four of five supersonic Blue Raven logs \
                 the accelerometer's speed, scale-corrected, read 3.7 to 4.6% of the top speed \
                 above the barometer's near apogee. The synthetic Blue Raven never draws that \
                 error, so the heights and speeds after burnout may lean with their intervals \
                 not showing it"
            }
            Self::ShorterPad => {
                "issue #876: the log holds less than 2 s before liftoff, and every synthetic log \
                 the smoother's intervals were judged on starts 2 to 10 s before it; a shorter \
                 pad gives a poorer zero for the barometer and the accelerometer, so the \
                 intervals were never held to a log cut this close to launch"
            }
            Self::BarometerNoiseShape => {
                "issue #958: the synthetic barometers the smoother's intervals were judged on \
                 draw a noise unlike real files'. A real Blue Raven holds each value for two rows \
                 over white noise at 25 Hz, the fast correlated term fitted to it is drawn on \
                 every synthetic logger, and about a quarter of real logs dip deeper at a charge \
                 than the synthetic pulse; how that moves the intervals isn't measured"
            }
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
            Self::SyntheticRates => {
                "issue #1299: the synthetic flights the smoother's intervals were judged on write \
                 a Blue Raven's barometer at 500 Hz, where a real one logs it at 50 Hz, and an \
                 Eggtimer's descent at 20 Hz, where a real one logs 2 Hz after nose-over by \
                 default; if this log is of either family, the intervals were judged on samples \
                 up to ten times as dense as its file's, and how that moves them isn't measured"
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
            Self::BlueRavenCharge => {
                "issue #1950: the log may be a Blue Raven's, and the smoother de-weights its \
                 barometer for 0.5 s from each charge; on a public Blue Raven log the main \
                 charge's window ran from 47.80 to 48.30 s, and its pulse ran on past it, the \
                 barometer reading 1445.6 ft at 47.80 s, 4133.7 ft at 48.32 s and 1208.8 to \
                 2247.3 ft from 48.84 to 49.20 s, so a charge's pressure can reach the smoothed \
                 heights and speeds near it; how long Blue Raven pulses last, and which way \
                 they move the track, isn't measured"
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
        let fused = |sensor: Sensor| self.health.sensors.iter().any(|s| s.sensor == sensor);
        // A format that can't show its logger, or a record saved before the format was kept,
        // may be either family's.
        let blue_raven = LogFormat::may_be_blue_raven(self.log_format);
        let eggtimer = LogFormat::may_be_eggtimer(self.log_format);
        // Written so that a speed that isn't a number counts as fast.
        let fast = self
            .speed_m_s
            .iter()
            .any(|speed| speed.is_nan() || *speed >= TRANSONIC_SPEED_M_S);
        // The readings' pad, to liftoff's earliest time. Written so that a pad that isn't a
        // number, or none read, counts as short.
        let short_pad = !matches!(
            self.pad_s.and_then(|pad| pad.partial_cmp(&SYNTHETIC_PAD_S)),
            Some(std::cmp::Ordering::Greater | std::cmp::Ordering::Equal)
        );
        SmootherIssue::ALL
            .into_iter()
            .filter(|issue| match issue {
                SmootherIssue::NoRealFlight
                | SmootherIssue::SpeedAtApogee
                | SmootherIssue::SyntheticNoise => true,
                SmootherIssue::GnssLag => self.health.gnss_trusted_s.is_some(),
                SmootherIssue::SupersonicCoast => {
                    blue_raven && fused(Sensor::Accelerometer) && fast
                }
                SmootherIssue::ShorterPad => short_pad,
                SmootherIssue::BarometerNoiseShape => fused(Sensor::Barometer),
                SmootherIssue::SyntheticRates => blue_raven || eggtimer,
                SmootherIssue::DaysAirPrior => air_on_its_prior,
                SmootherIssue::ApogeePastReadingBound => self.health.apogee_past_reading_bound,
                SmootherIssue::GainHigherUp => air_on_its_prior && past_the_tested,
                SmootherIssue::BlueRavenCharge => {
                    blue_raven
                        && self
                            .health
                            .deweighted
                            .iter()
                            .any(|span| span.why == Deweighted::Charge)
                }
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Health, Liftoff, LiftoffFrom, SensorHealth};
    use super::*;

    /// A track of three moments that tops out at `top_m`, its air ending at `air_share` of its
    /// prior's spread and its apogee past the reading's bound or not: what [`Smoothed::issues`]
    /// reads.
    fn track(top_m: f64, air_share: f64, past_bound: bool) -> Smoothed {
        Smoothed {
            // Five seconds of pad, more than any synthetic log's least.
            time_s: vec![-5.0, 10.0, 20.0],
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
            log_format: Some(LogFormat::AltosCsv),
            pad_s: Some(5.0),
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
        assert_eq!(numbers(&track(1_500.0, 1.0, false)), [725, 981, 1041, 1760]);
        // The same with a receiver's fixes across its heights: the air is measured, and the
        // receiver's lag in the boost is fused.
        assert_eq!(numbers(&track(1_500.0, 0.1, false)), [717, 725, 981, 1760]);
        // The apogee past the reading's bound, with the air measured or not.
        assert_eq!(
            numbers(&track(1_500.0, 0.1, true)),
            [717, 725, 981, 1073, 1760]
        );
        assert_eq!(
            numbers(&track(1_500.0, 1.0, true)),
            [725, 981, 1041, 1073, 1760]
        );
        // The gain's line: at it nothing, a meter past it the warning, and none with the air
        // measured however high.
        assert_eq!(
            numbers(&track(GAIN_ISSUE_HEIGHT_M, 1.0, false)),
            [725, 981, 1041, 1760]
        );
        assert_eq!(
            numbers(&track(GAIN_ISSUE_HEIGHT_M + 1.0, 1.0, false)),
            [725, 981, 1041, 1752, 1760]
        );
        assert_eq!(numbers(&track(9_000.0, 0.1, false)), [717, 725, 981, 1760]);
    }

    /// A receiver trusted at some moment isn't an air measured: the share its fixes left decides,
    /// from both sides of the line and at it.
    #[test]
    fn a_receiver_that_told_the_air_little_leaves_it_on_its_prior() {
        let just_under = AIR_ON_PRIOR_SHARE - 1e-9;
        assert_eq!(
            numbers(&track(9_000.0, just_under, false)),
            [717, 725, 981, 1760]
        );
        for share in [AIR_ON_PRIOR_SHARE, 0.9, 0.999] {
            let warned = track(9_000.0, share, false);
            assert!(warned.health.gnss_trusted_s.is_some());
            assert_eq!(
                numbers(&warned),
                [717, 725, 981, 1041, 1752, 1760],
                "{share}"
            );
        }
        // A share that isn't a number can't be shown to lie under the line.
        assert_eq!(
            numbers(&track(1_500.0, f64::NAN, false)),
            [725, 981, 1041, 1760]
        );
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
        assert_eq!(
            numbers,
            [
                717, 725, 875, 876, 958, 981, 1041, 1073, 1299, 1752, 1760, 1950
            ]
        );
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
        assert_eq!(
            on_height,
            [717, 725, 875, 876, 958, 981, 1041, 1073, 1299, 1752, 1950]
        );
        let on_speed: Vec<u32> = SmootherIssue::ALL
            .into_iter()
            .filter(|i| i.bears_on_speed())
            .map(SmootherIssue::number)
            .collect();
        assert_eq!(
            on_speed,
            [717, 725, 875, 876, 958, 981, 1041, 1299, 1752, 1760, 1950]
        );
    }

    /// `track` with these sensors fused.
    fn fusing(mut smoothed: Smoothed, sensors: &[Sensor]) -> Smoothed {
        smoothed.health.sensors = sensors
            .iter()
            .map(|&sensor| SensorHealth {
                sensor,
                samples: 100,
                used: 100,
                rejected: 0,
                unweighed: 0,
                resets: 0,
                inside_gate_share: Some(1.0),
                largest: None,
                mean_nis: Some(1.0),
            })
            .collect();
        smoothed
    }

    fn warns(smoothed: &Smoothed, issue: SmootherIssue) -> bool {
        smoothed.issues().contains(&issue)
    }

    /// #717 where a receiver's fixes are fused, and not where none was trusted.
    #[test]
    fn a_trusted_receiver_warns_of_its_lag() {
        let mut smoothed = track(1_500.0, 1.0, false);
        assert!(!warns(&smoothed, SmootherIssue::GnssLag));
        smoothed.health.gnss_trusted_s = Some(30.0);
        assert!(warns(&smoothed, SmootherIssue::GnssLag));
    }

    /// #875 only on a Blue Raven's track, or one that can't show its logger, that fuses its
    /// accelerometer and reaches the transonic line; each condition missing leaves it out.
    #[test]
    fn a_fast_blue_raven_with_its_accelerometer_warns_of_the_coast() {
        let fast = |format: Option<LogFormat>, top: f64, sensors: &[Sensor]| {
            let mut smoothed = fusing(track(1_500.0, 1.0, false), sensors);
            smoothed.speed_m_s = vec![0.0, top, -20.0];
            smoothed.log_format = format;
            warns(&smoothed, SmootherIssue::SupersonicCoast)
        };
        let both = [Sensor::Barometer, Sensor::Accelerometer];
        let blue = Some(LogFormat::BlueRavenCsv);
        assert!(fast(blue, TRANSONIC_SPEED_M_S, &both));
        assert!(fast(None, 400.0, &both));
        assert!(fast(blue, f64::NAN, &both));
        assert!(!fast(blue, TRANSONIC_SPEED_M_S - 0.01, &both));
        assert!(!fast(blue, 400.0, &[Sensor::Barometer]));
        assert!(!fast(Some(LogFormat::AltosCsv), 400.0, &both));
        // Each of the family's formats, and one that can't show its logger.
        assert!(fast(Some(LogFormat::BlueRavenUsb), 400.0, &both));
        assert!(fast(Some(LogFormat::GenericTable), 400.0, &both));
        assert!(!fast(Some(LogFormat::EggtimerCsv), 400.0, &both));
    }

    /// #876 on a track whose readings' pad, to liftoff's earliest time, is under the synthetic
    /// logs' least; at the line not; and with a pad that isn't a number or none read.
    #[test]
    fn a_short_pad_warns_and_the_synthetic_least_does_not() {
        let padded = |pad_s: Option<f64>| {
            let mut smoothed = track(1_500.0, 1.0, false);
            smoothed.pad_s = pad_s;
            warns(&smoothed, SmootherIssue::ShorterPad)
        };
        assert!(!padded(Some(SYNTHETIC_PAD_S)));
        assert!(!padded(Some(5.0)));
        assert!(padded(Some(SYNTHETIC_PAD_S - 0.01)));
        assert!(padded(Some(0.0)));
        assert!(padded(Some(f64::NAN)));
        assert!(padded(None));
    }

    /// #958 on a track that fuses a barometer, #1299 on a Blue Raven's or an Eggtimer's, or on
    /// one that can't show its logger, and #725 on every track.
    #[test]
    fn the_barometers_noise_and_the_loggers_rates_warn_where_they_bear() {
        let base = track(1_500.0, 1.0, false);
        assert!(!warns(&base, SmootherIssue::BarometerNoiseShape));
        assert!(warns(
            &fusing(base.clone(), &[Sensor::Barometer]),
            SmootherIssue::BarometerNoiseShape
        ));
        assert!(warns(&base, SmootherIssue::SyntheticNoise));
        for (format, rates) in [
            (Some(LogFormat::BlueRavenCsv), true),
            (Some(LogFormat::EggtimerCsv), true),
            (Some(LogFormat::EggtimerText), true),
            (Some(LogFormat::EggtimerRtf), true),
            (Some(LogFormat::BlueRavenUsb), true),
            (Some(LogFormat::GenericTable), true),
            (None, true),
            (Some(LogFormat::AltosCsv), false),
            (Some(LogFormat::Rrc3Csv), false),
        ] {
            let mut smoothed = base.clone();
            smoothed.log_format = format;
            assert_eq!(
                warns(&smoothed, SmootherIssue::SyntheticRates),
                rates,
                "{format:?}"
            );
        }
    }

    /// #1950 on a track that may be a Blue Raven's whose barometer was de-weighted for a charge:
    /// not on another logger's with a charge, nor on a Blue Raven's with none, nor for a
    /// transonic span alone. A format that can't show its logger warns as a Blue Raven's.
    #[test]
    fn a_blue_ravens_charge_warns_that_its_pulse_may_outlast_the_window() {
        use super::super::Span;
        let with = |format: Option<LogFormat>, why: Option<Deweighted>| {
            let mut smoothed = track(1_500.0, 1.0, false);
            smoothed.log_format = format;
            smoothed.health.deweighted = why
                .map(|why| Span {
                    start_s: 9.5,
                    end_s: 10.0,
                    why,
                })
                .into_iter()
                .collect();
            warns(&smoothed, SmootherIssue::BlueRavenCharge)
        };
        let charge = Some(Deweighted::Charge);
        assert!(with(Some(LogFormat::BlueRavenCsv), charge));
        assert!(with(Some(LogFormat::BlueRavenUsb), charge));
        assert!(with(Some(LogFormat::GenericTable), charge));
        assert!(with(None, charge));
        assert!(!with(Some(LogFormat::BlueRavenCsv), None));
        assert!(!with(
            Some(LogFormat::BlueRavenCsv),
            Some(Deweighted::Transonic)
        ));
        assert!(!with(Some(LogFormat::AltosCsv), charge));
        assert!(!with(Some(LogFormat::PerfectFlitePf2), charge));
        let message = SmootherIssue::BlueRavenCharge.message();
        for figure in ["0.5 s", "47.80 to 48.30 s", "4133.7 ft at 48.32 s"] {
            assert!(message.contains(figure), "{figure}: {message}");
        }
        assert!(SmootherIssue::BlueRavenCharge.bears_on_height());
        assert!(SmootherIssue::BlueRavenCharge.bears_on_speed());
    }
}
