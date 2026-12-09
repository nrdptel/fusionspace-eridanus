//! The known issues a log's readings meet: where a reading off the height track, its bound or
//! its 90% interval is known to lean, or isn't checked ([ADR-414][adr-414], [ADR-417][adr-417]).
//!
//! **What it is for.** A reading is a claim, and twelve open issues bear on the height track's.
//! A flyer reading an apogee, a top speed or a descent rate should see which of them this log
//! meets, by number, beside the number itself: [`Readings::issues`] gives them, and
//! `hpr analyze`, `hpr compare`, `hpr fit` and Python's `FlightLog.readings()` print them.
//!
//! **How far to trust it.** A warning says which way a number may lean, not by how much on this
//! log. A lean no issue records still goes unsaid. The sign of each, from the issue's own
//! evidence, is in `docs/research/flattering-side-sort.toml`.
//!
//! [adr-414]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0414-m10-2b3-in-ten-the-warnings-by-where-their-numbers-print.md
//! [adr-417]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0417-m10-2b11-the-height-tracks-readings-warnings.md

use serde::{Deserialize, Serialize};

use super::{Reading, Readings, Reason, Source, TRANSONIC_SPEED_M_S};

/// The longest interval between a track's samples at which the apogee doesn't warn of
/// [`ReadingsIssue::FirstSamples`] (#1103), s: 10 samples a second. The issue's sweep of invented
/// flights ran 20, 10, 5, 2.5, 1.25 and 0.5 samples a second. Every case it lists of bad first
/// samples reading the apogee outside its bound is at 5 a second or slower, and it lists none at
/// 10 or 20. The rates between 5 and 10 weren't swept, so they warn. Not warning at 10 a second
/// and faster is a choice from that sweep's four rockets, not a bound: the issue says the band
/// reaches faster rates on a faster boost. A clock a part in a thousand slower, as a logger's rounding of
/// its own clock may be, still counts as 10 a second ([`super::MIN_INTERVAL_S`] is held so).
pub const FIRST_SAMPLES_ISSUE_INTERVAL_S: f64 = 0.1;

with_all! {
/// A part of a log's readings that a surface prints: what a known issue bears on
/// ([`Readings::meets`]). A time and its 90% interval are told apart where an issue bears on the
/// interval alone, so a surface that prints a time without its interval, as `hpr fit` does, can
/// leave that issue out.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum Part {
    /// Liftoff's time and its bound.
    Liftoff,
    /// Liftoff's 90% interval.
    LiftoffInterval,
    /// The apogee's height, its bound and its 90% interval.
    ApogeeHeight,
    /// The apogee's time and its bound.
    ApogeeTime,
    /// The apogee time's 90% interval.
    ApogeeTimeInterval,
    /// The top speed, its bound and its 90% interval.
    TopSpeed,
    /// Landing's time and its bound.
    Landing,
    /// Landing's 90% interval.
    LandingInterval,
    /// The mean descent rate from apogee to landing, its bound and its 90% interval.
    DescentRate,
    /// The flight time and its bound.
    FlightTime,
    /// The flight time's 90% interval.
    FlightTimeInterval,
    /// The drogue's descent rate, its bound and its 90% interval.
    DrogueRate,
    /// The main's opening: its time, its bound, its 90% interval and its height.
    MainOpening,
    /// The main's descent rate, its bound and its 90% interval.
    MainRate,
}
}

with_all! {
/// A known issue a log's readings meet, by its number on GitHub ([`Readings::issues`]).
///
/// | issue | what it says | where it warns |
/// |---|---|---|
/// | #701 | the heights are the altitude the log's record holds, not taken from a logged pressure, and public logs' height columns have read above their own pressure's height | a height, speed or rate off a track that is the record's own altitude or an altitude channel |
/// | #761 | a charge's transient that climbs into the top no faster than a coast reads as the apogee, and no synthetic logger writes one | every apogee |
/// | #773 | the pad's check budgets half the pad noise its rise allows | liftoff, the apogee's height, landing and the flight time of a log that holds too little of its pad ([`Readings::pad_noise_half_budgeted`]) |
/// | #774 | the top speed's fit cuts a peak, so a top near the speed the readings withhold one from may have passed it | a top speed whose bound reaches [`TRANSONIC_SPEED_M_S`] |
/// | #774 | the apogee time's bound counts the noise once, where the other bounds count it at both ends | every apogee time |
/// | #779 | the main's opening bound leaves out the time a canopy takes to fill | every main's opening |
/// | #805 | a drogue no faster than the walk's mark reads as one canopy, and the rate given is then the whole descent's | the main's rate of a descent read as one canopy's |
/// | #872 | the top speed's bound carries the port's error at a tunnel's coefficient, under what flight logs show | every top speed |
/// | #1056 | the apogee time's 90% interval leans by logger | every apogee time's interval |
/// | #1062 | liftoff's, landing's and the flight time's 90% intervals lean by logger | each of those intervals |
/// | #1103 | bad first samples can pass for the pad or the climb at slow sample rates | the apogee's height on a track sampled slower than [`FIRST_SAMPLES_ISSUE_INTERVAL_S`] |
/// | #1281 | whether a barometer's top speed reads high for its port or low for its bay's lag isn't read on the logs | every top speed |
/// | #1301 | the barometer's gain in the bounds is a reading of one datasheet's band at 0 to 50 °C | every height, speed and rate whose bound takes the gain |
///
/// A condition a log can't show warns wherever it may hold, as the day's-air warnings do
/// ([`super::KnownAirIssue`]): no log shows that its top held no charge's transient, so #761
/// warns on every apogee.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum ReadingsIssue {
    /// [#701](https://github.com/nrdptel/fusionspace-eridanus/issues/701): the heights are the
    /// altitude the log's record holds, unchecked against a logged pressure.
    OwnHeightColumn,
    /// [#761](https://github.com/nrdptel/fusionspace-eridanus/issues/761): the apogee's bounds
    /// were never held against a charge's transient.
    ChargeTransient,
    /// [#773](https://github.com/nrdptel/fusionspace-eridanus/issues/773): the pad's check
    /// budgets half the pad noise its rise allows.
    PadNoise,
    /// [#774](https://github.com/nrdptel/fusionspace-eridanus/issues/774), its first point: the
    /// top speed's fit cuts a peak, so a top near the transonic cut may have passed it.
    TopSpeedNearTheCut,
    /// [#774](https://github.com/nrdptel/fusionspace-eridanus/issues/774), its third point: the
    /// apogee time's bound counts the noise once.
    ApogeeTimeNoise,
    /// [#779](https://github.com/nrdptel/fusionspace-eridanus/issues/779): the main's opening
    /// bound leaves out a canopy's filling time.
    CanopyFilling,
    /// [#805](https://github.com/nrdptel/fusionspace-eridanus/issues/805): a drogue no faster
    /// than the walk's mark reads as one canopy.
    SlowDrogue,
    /// [#872](https://github.com/nrdptel/fusionspace-eridanus/issues/872): the top speed's bound
    /// carries the port's error at a tunnel's coefficient.
    PortCoefficient,
    /// [#1056](https://github.com/nrdptel/fusionspace-eridanus/issues/1056): the apogee time's
    /// interval leans by logger.
    ApogeeTimeByLogger,
    /// [#1062](https://github.com/nrdptel/fusionspace-eridanus/issues/1062): liftoff's,
    /// landing's and the flight time's intervals lean by logger.
    TimesByLogger,
    /// [#1103](https://github.com/nrdptel/fusionspace-eridanus/issues/1103): bad first samples
    /// at slow sample rates.
    FirstSamples,
    /// [#1281](https://github.com/nrdptel/fusionspace-eridanus/issues/1281): a barometer's top
    /// speed reads high for its port or low for its bay's lag, and which isn't read.
    PortOrLag,
    /// [#1301](https://github.com/nrdptel/fusionspace-eridanus/issues/1301): the barometer's
    /// gain in the bounds is a reading of one datasheet's band.
    GainBand,
}
}

impl ReadingsIssue {
    /// The issue's number on GitHub. Two are [#774][i774]'s, each on its own condition.
    ///
    /// [i774]: https://github.com/nrdptel/fusionspace-eridanus/issues/774
    #[must_use]
    pub const fn number(self) -> u32 {
        match self {
            Self::OwnHeightColumn => 701,
            Self::ChargeTransient => 761,
            Self::PadNoise => 773,
            Self::TopSpeedNearTheCut | Self::ApogeeTimeNoise => 774,
            Self::CanopyFilling => 779,
            Self::SlowDrogue => 805,
            Self::PortCoefficient => 872,
            Self::ApogeeTimeByLogger => 1056,
            Self::TimesByLogger => 1062,
            Self::FirstSamples => 1103,
            Self::PortOrLag => 1281,
            Self::GainBand => 1301,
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

    /// The parts of the readings the issue bears on: where it warns once its own condition holds
    /// on the log ([`Readings::meets`]).
    #[must_use]
    pub const fn parts(self) -> &'static [Part] {
        match self {
            Self::OwnHeightColumn => &[
                Part::ApogeeHeight,
                Part::TopSpeed,
                Part::DescentRate,
                Part::DrogueRate,
                Part::MainOpening,
                Part::MainRate,
            ],
            Self::ChargeTransient => &[Part::ApogeeHeight, Part::ApogeeTime],
            Self::PadNoise => &[
                Part::Liftoff,
                Part::ApogeeHeight,
                Part::Landing,
                Part::FlightTime,
            ],
            Self::TopSpeedNearTheCut | Self::PortCoefficient | Self::PortOrLag => &[Part::TopSpeed],
            Self::ApogeeTimeNoise => &[Part::ApogeeTime],
            Self::CanopyFilling => &[Part::MainOpening],
            Self::SlowDrogue => &[Part::MainRate],
            Self::ApogeeTimeByLogger => &[Part::ApogeeTimeInterval],
            Self::TimesByLogger => &[
                Part::LiftoffInterval,
                Part::LandingInterval,
                Part::FlightTimeInterval,
            ],
            Self::FirstSamples => &[Part::ApogeeHeight],
            Self::GainBand => &[
                Part::ApogeeHeight,
                Part::TopSpeed,
                Part::DescentRate,
                Part::DrogueRate,
                Part::MainRate,
            ],
        }
    }

    /// What the issue means for the readings, in a sentence that starts with its number.
    #[must_use]
    pub const fn message(self) -> &'static str {
        match self {
            Self::OwnHeightColumn => {
                "issue #701: the heights are the altitude the log's record holds, for most \
                 loggers the logger's own height column, and nothing here checks it against the \
                 height a logged pressure gives; public logs' height columns have read above \
                 their own pressure's height where the logger filters or integrates, and a pad \
                 reading taken off inside the logger can carry a step, so a height, speed or \
                 rate off the track may be off by more than its bound"
            }
            Self::ChargeTransient => {
                "issue #761: a charge's pressure transient that climbs into the track's top no \
                 faster than a coast can reads as the apogee, however high it stands; no \
                 synthetic logger writes one, so the apogee's height, its time and their bounds \
                 were never held against one"
            }
            Self::PadNoise => {
                "issue #773: the log holds less of the pad than rules out a climb already under \
                 way, and the check that bounds how far up the rocket then was budgets half the \
                 pad noise its rise allows (on a zero only a mapping's or a header's word \
                 vouches for, none of the first sample's); liftoff may lie outside its bound, \
                 and the apogee height's, landing's and the flight time's bounds may be too \
                 narrow"
            }
            Self::TopSpeedNearTheCut => {
                "issue #774: the top speed lies within its bound of 227.7 m/s, the speed from \
                 which the readings withhold one for the barometer's port; the fit cuts a peak, \
                 by more the harder the boost and the drag, so the true top may have passed \
                 that speed with the reading still given"
            }
            Self::ApogeeTimeNoise => {
                "issue #774: the apogee time's bound counts the track's noise once where the \
                 other bounds count it at both ends, so it may be too narrow; it held on the \
                 synthetic flights it was tuned on"
            }
            Self::CanopyFilling => {
                "issue #779: the main's opening is read where the descent slows, and its bound \
                 takes the canopy as full the moment it opens; a real canopy takes time to \
                 stretch its lines and fill, so the main may have opened earlier than the bound \
                 allows, and higher"
            }
            Self::SlowDrogue => {
                "issue #805: the descent reads as one canopy's, and so does one under a drogue \
                 no faster than the walk's mark, 1.6 times the rate near the ground or 3 m/s \
                 more; if the rocket fell under a drogue first, the rate given is the whole \
                 descent's, higher than the main's own, and its bound may not reach the main's \
                 true rate"
            }
            Self::PortCoefficient => {
                "issue #872: the top speed's bound carries the barometer's port error at a wind \
                 tunnel's coefficient of 0.02; flight logs show steady port errors several \
                 times that, and on public flights with an accelerometer to check against, the \
                 barometer's top read high, on some by more than the bound holds"
            }
            Self::ApogeeTimeByLogger => {
                "issue #1056: the apogee time's 90% interval is fitted over the synthetic \
                 loggers together and leans by logger; on logs whose sample rate drops at \
                 apogee, as an AltOS logger's does, the truth lay later than the interval more \
                 often than 1 time in 20, and on another logger's earlier, so the interval may \
                 hold less than it says"
            }
            Self::TimesByLogger => {
                "issue #1062: the 90% intervals of liftoff, landing and the flight time are \
                 fitted over the synthetic loggers together and lean by logger; a logger's \
                 sample rate and step move each reading in ways one share of its bound doesn't \
                 follow, so on some loggers an interval holds less than it says"
            }
            Self::FirstSamples => {
                "issue #1103: the track is sampled slower than 10 times a second, where one or \
                 two bad first samples can pass for the pad or for the climb; high ones the \
                 climb reaches read the apogee low by more than its bound, and low ones read it \
                 high. No sample log is known to hold such samples, and none could be told on \
                 this one"
            }
            Self::PortOrLag => {
                "issue #1281: a barometer's port error reads the top speed high and a vented \
                 bay's lag reads it low, and which of the two a log's climb shows hasn't been \
                 read on the logs that read low in the climb; which way this top speed leans \
                 isn't known"
            }
            Self::GainBand => {
                "issue #1301: the bounds take the barometer's gain error as 0.25% of the \
                 pressure's change from the pad, a reading of the MS5607 datasheet's band for a \
                 sensor at 0 to 50 °C that the sheet doesn't state as a gain; for a colder or \
                 hotter sensor the sheet's band is wider than the bounds take, so the heights', \
                 the top speed's and the descent rates' bounds may be too narrow"
            }
        }
    }
}

/// Whether a track's heights are the record's own altitude or an altitude channel's, as a logger
/// or a file's reader converted them, not a logged pressure turned into a height here.
const fn own_column(source: Source) -> bool {
    matches!(source, Source::Barometer | Source::AltitudeChannel)
}

impl Readings {
    /// The known issues these readings meet, in the order of their numbers ([`ReadingsIssue`]):
    /// each on a reading that was read, where the issue's own condition holds.
    ///
    /// They are worked out from the readings as they stand: a reading changed by hand changes
    /// them. A number a condition is measured on that isn't a number warns, so a broken number
    /// can't hide an issue.
    #[must_use]
    pub fn issues(&self) -> Vec<ReadingsIssue> {
        self.issues_on(Part::ALL)
    }

    /// The known issues these readings meet on any of `parts`, in the order of their numbers:
    /// what a surface that prints only those parts warns of.
    #[must_use]
    pub fn issues_on(&self, parts: &[Part]) -> Vec<ReadingsIssue> {
        ReadingsIssue::ALL
            .iter()
            .copied()
            .filter(|issue| parts.iter().any(|part| self.meets(*issue, *part)))
            .collect()
    }

    /// The parts of these readings that meet `issue`, in [`Part::ALL`]'s order.
    #[must_use]
    pub fn parts_meeting(&self, issue: ReadingsIssue) -> Vec<Part> {
        issue
            .parts()
            .iter()
            .copied()
            .filter(|part| self.meets(issue, *part))
            .collect()
    }

    /// Whether `part` of these readings was read and meets `issue`'s condition.
    #[must_use]
    pub fn meets(&self, issue: ReadingsIssue, part: Part) -> bool {
        if !issue.parts().contains(&part) || !self.read(part) {
            return false;
        }
        match issue {
            ReadingsIssue::OwnHeightColumn => self.source.is_some_and(own_column),
            ReadingsIssue::PadNoise => self.pad_noise_half_budgeted,
            // Written so that a speed or a bound that isn't a number counts as reaching the cut.
            ReadingsIssue::TopSpeedNearTheCut => self.max_speed.value().is_some_and(|top| {
                !matches!(
                    (top.speed_m_s + top.bound_m_s).partial_cmp(&TRANSONIC_SPEED_M_S),
                    Some(std::cmp::Ordering::Less)
                )
            }),
            ReadingsIssue::SlowDrogue => self.drogue_descent.reason() == Some(Reason::OneCanopy),
            // Written so that an interval that isn't a number, or none stated, counts as slow.
            ReadingsIssue::FirstSamples => !self
                .sample_interval_s
                .is_some_and(|interval| interval <= FIRST_SAMPLES_ISSUE_INTERVAL_S * (1.0 + 1e-3)),
            ReadingsIssue::ChargeTransient
            | ReadingsIssue::ApogeeTimeNoise
            | ReadingsIssue::CanopyFilling
            | ReadingsIssue::PortCoefficient
            | ReadingsIssue::ApogeeTimeByLogger
            | ReadingsIssue::TimesByLogger
            | ReadingsIssue::PortOrLag
            | ReadingsIssue::GainBand => true,
        }
    }

    /// Whether a part was read: its reading given, and for an interval, stated.
    fn read(&self, part: Part) -> bool {
        fn given<T>(reading: &Reading<T>, has: impl Fn(&T) -> bool) -> bool {
            reading.value().is_some_and(has)
        }
        match part {
            Part::Liftoff => given(&self.liftoff, |_| true),
            Part::LiftoffInterval => given(&self.liftoff, |l| l.interval_s.is_some()),
            Part::ApogeeHeight | Part::ApogeeTime => given(&self.apogee, |_| true),
            Part::ApogeeTimeInterval => given(&self.apogee, |a| a.time_interval_s.is_some()),
            Part::TopSpeed => given(&self.max_speed, |_| true),
            Part::Landing | Part::DescentRate => given(&self.landing, |_| true),
            Part::LandingInterval => given(&self.landing, |l| l.interval_s.is_some()),
            Part::FlightTime => given(&self.flight_time, |_| true),
            Part::FlightTimeInterval => given(&self.flight_time, |f| f.interval_s.is_some()),
            Part::DrogueRate => given(&self.drogue_descent, |_| true),
            Part::MainOpening => given(&self.main_descent, |m| m.opening.is_some()),
            Part::MainRate => given(&self.main_descent, |_| true),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::log::{Channel, FlightLog, LogFormat, Quantity, Stated};
    use crate::readings::{LIFTOFF_ACCELERATION_M_S2, LIFTOFF_ALLOWANCE_M, MaxSpeed, read};
    use hpr_atmos::Ussa76;
    use hpr_core::gravity::STANDARD_GRAVITY_MPS2 as G;

    /// A pad for `pad_s`, a climb at `boost_g` more than gravity for 2 s, a vacuum coast to
    /// apogee, then down at `drogue` m/s to `main_m` and at `main` m/s to the pad.
    fn flight(
        pad_s: f64,
        boost_g: f64,
        drogue: f64,
        main_m: f64,
        main: f64,
    ) -> impl Fn(f64) -> f64 {
        move |t| {
            let burnt_m_s = 2.0 * boost_g * G;
            let coast_s = burnt_m_s / G;
            let top = boost_g * G * 2.0 + 0.5 * burnt_m_s * coast_s;
            let t = t - pad_s;
            if t <= 0.0 {
                0.0
            } else if t < 2.0 {
                0.5 * boost_g * G * t * t
            } else if t < 2.0 + coast_s {
                let c = t - 2.0;
                boost_g * G * 2.0 + burnt_m_s * c - 0.5 * G * c * c
            } else {
                let fallen = t - 2.0 - coast_s;
                let opened = (top - main_m) / drogue;
                let h = if fallen < opened {
                    top - drogue * fallen
                } else {
                    main_m - main * (fallen - opened)
                };
                h.max(0.0)
            }
        }
    }

    /// A log of `flight` every `dt` s to `end_s`, as a PerfectFlite's reader gives it.
    fn log(dt: f64, end_s: f64, flight: impl Fn(f64) -> f64) -> FlightLog {
        let time_s: Vec<f64> = (0..)
            .map(|i| f64::from(i) * dt)
            .take_while(|t| *t <= end_s + 1e-9)
            .collect();
        let altitude_m = time_s.iter().map(|t| flight(*t)).collect();
        FlightLog {
            format: LogFormat::PerfectFlitePf2,
            logger: "PerfectFlite Pnut".to_owned(),
            serial_number: None,
            firmware: None,
            flight_number: None,
            stated: Stated::default(),
            time_s,
            altitude_m,
            vertical_speed_m_s: None,
            temperature_k: None,
            battery_v: None,
            channels: Vec::new(),
            events: Vec::new(),
            notes: Vec::new(),
        }
    }

    /// A 4 g climb off a 2 s pad to 392 m, a drogue at 25 m/s to 150 m and a main at 6 m/s,
    /// every 0.05 s.
    fn two_canopies() -> FlightLog {
        log(0.05, 120.0, flight(2.0, 4.0, 25.0, 150.0, 6.0))
    }

    use ReadingsIssue::{
        ApogeeTimeByLogger, ApogeeTimeNoise, CanopyFilling, ChargeTransient, FirstSamples,
        GainBand, OwnHeightColumn, PadNoise, PortCoefficient, PortOrLag, SlowDrogue, TimesByLogger,
        TopSpeedNearTheCut,
    };

    /// A whole flight under two canopies off a long pad, at 20 samples a second: every issue
    /// whose condition no log can show, and none of those a log can.
    #[test]
    fn a_plain_flight_warns_of_what_no_log_can_show_and_nothing_else() {
        let read = read(&two_canopies());
        assert!(read.main_descent.value().unwrap().opening.is_some());
        assert_eq!(
            read.issues(),
            [
                OwnHeightColumn,
                ChargeTransient,
                ApogeeTimeNoise,
                CanopyFilling,
                PortCoefficient,
                ApogeeTimeByLogger,
                TimesByLogger,
                PortOrLag,
                GainBand,
            ]
        );
        assert!(!read.pad_noise_half_budgeted);
        // Each on the parts it bears on, all read here.
        for issue in read.issues() {
            assert_eq!(read.parts_meeting(issue), issue.parts(), "{issue:?}");
        }
        for issue in [PadNoise, TopSpeedNearTheCut, SlowDrogue, FirstSamples] {
            assert!(read.parts_meeting(issue).is_empty(), "{issue:?}");
        }
    }

    /// A log with nothing read meets nothing: a track that never climbs.
    #[test]
    fn a_log_with_no_reading_warns_of_nothing() {
        let flat = read(&log(0.05, 20.0, |_| 0.5));
        assert!(flat.apogee.value().is_none());
        assert_eq!(flat.issues(), []);
    }

    /// #701: a track that is the record's own altitude or an altitude channel warns; one taken
    /// here from a logged pressure by the standard atmosphere doesn't.
    #[test]
    fn heights_from_a_logged_pressure_dont_warn_of_the_height_column() {
        let own = two_canopies();
        let moved = |quantity: Quantity, value: &dyn Fn(f64) -> f64| {
            let mut moved = own.clone();
            moved.format = LogFormat::GenericTable;
            moved.channels = vec![Channel::new(
                "track",
                quantity,
                own.time_s.clone(),
                own.altitude_m.iter().map(|h| value(*h)).collect(),
            )];
            moved.time_s.clear();
            moved.altitude_m.clear();
            read(&moved)
        };
        let air = Ussa76::standard();
        let pressure = moved(Quantity::Pressure, &|h| {
            air.sample(h + 300.0).unwrap().air.pressure_pa
        });
        assert_eq!(pressure.source, Some(Source::Pressure));
        assert!(pressure.apogee.value().is_some());
        assert!(!pressure.issues().contains(&OwnHeightColumn));
        // The other issues of the apogee still hold on it.
        assert!(pressure.issues().contains(&ChargeTransient));
        assert!(pressure.issues().contains(&GainBand));

        let channel = moved(Quantity::AltitudeMsl, &|h| h + 300.0);
        assert_eq!(channel.source, Some(Source::AltitudeChannel));
        assert!(channel.apogee.value().is_some());
        assert!(channel.issues().contains(&OwnHeightColumn));
        assert!(read(&own).issues().contains(&OwnHeightColumn));
    }

    /// #773: the flag follows the stay against `√(3 rise/A)`, from both sides, on logs read;
    /// a short pad warns only on a zero that is the pad's by a word.
    #[test]
    fn a_pad_too_short_for_its_noise_warns_and_a_longer_one_doesnt() {
        let climb = |pad_s: f64| flight(pad_s, 4.0, 25.0, 150.0, 6.0);
        // At 500 samples a second the stay ends within 2 ms of where the climb passes half the
        // rise; the median of a rising track is its sample.
        let stay_of = |pad_s: f64, rise: f64| {
            (0..)
                .map(|k| f64::from(k) * 0.002)
                .take_while(|t| climb(pad_s)(*t) <= 0.5 * rise)
                .last()
                .unwrap()
        };
        let mut sides = [false, false];
        for pad_s in [0.30, 0.40, 0.49, 0.506, 0.60, 0.70] {
            let read = read(&log(0.002, 120.0, climb(pad_s)));
            let rise = 2.0 * (LIFTOFF_ALLOWANCE_M + read.step_m.unwrap());
            let stay = stay_of(pad_s, rise);
            let line = (3.0 * rise / LIFTOFF_ACCELERATION_M_S2).sqrt();
            // No stay sits within a sample of the line.
            assert!((stay - line).abs() > 0.004, "{stay} against {line}");
            let short = stay < line;
            sides[usize::from(short)] = true;
            assert_eq!(read.pad_noise_half_budgeted, short, "pad {pad_s} s");
            assert!(read.liftoff.value().is_some(), "pad {pad_s} s");
            assert_eq!(read.issues().contains(&PadNoise), short, "pad {pad_s} s");
            if short {
                assert_eq!(read.parts_meeting(PadNoise), PadNoise.parts());
            }
        }
        assert_eq!(sides, [true, true], "both sides of the line are read");

        // From launch, on the logger's own zero: the pad is the zero's, no noise budgeted.
        let from_launch = log(0.05, 120.0, climb(0.0));
        let own_zero = read(&from_launch);
        assert_eq!(own_zero.pad_altitude_m, Some(0.0));
        assert!(own_zero.apogee.value().is_some());
        assert!(!own_zero.pad_noise_half_budgeted);
        assert!(!own_zero.issues().contains(&PadNoise));
        // The same in a mapped table, its zero the pad's only by the mapping's word.
        let mut by_word = from_launch;
        by_word.format = LogFormat::GenericTable;
        let by_word = read(&by_word);
        assert!(by_word.apogee.value().is_some());
        assert!(by_word.pad_noise_half_budgeted);
        assert!(by_word.meets(PadNoise, Part::ApogeeHeight));
        // And a mapped table that holds its pad doesn't.
        let mut held = two_canopies();
        held.format = LogFormat::GenericTable;
        assert!(!read(&held).issues().contains(&PadNoise));
    }

    /// #774's first point: a top speed whose bound reaches the cut warns, one short of it
    /// doesn't, on flights read and at the line itself by hand.
    #[test]
    fn a_top_speed_within_its_bound_of_the_cut_warns() {
        let slow = read(&two_canopies());
        let top = *slow.max_speed.value().unwrap();
        assert!(top.speed_m_s + top.bound_m_s < 0.6 * TRANSONIC_SPEED_M_S);
        assert!(!slow.meets(TopSpeedNearTheCut, Part::TopSpeed));

        // 10.5 g for 2 s: 206 m/s, under the cut, with a bound that reaches it.
        let fast = read(&log(0.05, 400.0, flight(2.0, 10.5, 60.0, 300.0, 8.0)));
        let top = *fast.max_speed.value().unwrap();
        assert!(top.speed_m_s < TRANSONIC_SPEED_M_S, "{}", top.speed_m_s);
        assert!(top.speed_m_s + top.bound_m_s > TRANSONIC_SPEED_M_S);
        assert!(fast.issues().contains(&TopSpeedNearTheCut));

        let with = |speed_m_s: f64, bound_m_s: f64| {
            let mut set = slow.clone();
            set.max_speed = Reading::Read(MaxSpeed {
                speed_m_s,
                bound_m_s,
                ..top
            });
            set.meets(TopSpeedNearTheCut, Part::TopSpeed)
        };
        assert!(!with(200.0, TRANSONIC_SPEED_M_S - 200.0 - 1e-9));
        assert!(with(200.0, TRANSONIC_SPEED_M_S - 200.0));
        assert!(with(200.0, 40.0));
        // A speed or a bound that isn't a number can't be shown to lie short of the cut.
        assert!(with(f64::NAN, 10.0));
        assert!(with(200.0, f64::NAN));
        // It bears on the top speed alone.
        assert!(!fast.meets(TopSpeedNearTheCut, Part::ApogeeHeight));
    }

    /// #779 and #805: two canopies read warn of the main's opening and not of a slow drogue;
    /// a descent read as one canopy's warns of the drogue and has no opening to warn of.
    #[test]
    fn the_canopies_issues_follow_what_the_descent_reads_as() {
        let two = read(&two_canopies());
        assert_eq!(two.parts_meeting(CanopyFilling), [Part::MainOpening]);
        assert!(!two.issues().contains(&SlowDrogue));
        // #701 bears on the opening's height too.
        assert!(two.meets(OwnHeightColumn, Part::MainOpening));

        // A drogue at 9 m/s over a main at 6 m/s, the issue's own case.
        let one = read(&log(0.05, 120.0, flight(2.0, 4.0, 9.0, 150.0, 6.0)));
        assert_eq!(one.drogue_descent.reason(), Some(Reason::OneCanopy));
        assert!(one.main_descent.value().unwrap().opening.is_none());
        assert_eq!(one.parts_meeting(SlowDrogue), [Part::MainRate]);
        assert!(!one.issues().contains(&CanopyFilling));
        assert!(!one.meets(OwnHeightColumn, Part::MainOpening));
        assert!(!one.meets(OwnHeightColumn, Part::DrogueRate));
        assert!(!one.meets(GainBand, Part::DrogueRate));
    }

    /// #1103: a track sampled slower than 10 times a second warns on its apogee; at 10 a second
    /// it doesn't. A track too slow for the top speed's fit has none to warn of.
    #[test]
    fn a_slow_track_warns_of_bad_first_samples() {
        let climb = flight(2.0, 4.0, 25.0, 150.0, 6.0);
        let at = |dt: f64| read(&log(dt, 120.0, &climb));
        let ten = at(0.1);
        // The interval is the median of the clock's differences, a rounding off a tenth.
        assert!((ten.sample_interval_s.unwrap() - 0.1).abs() < 1e-12);
        assert!(ten.apogee.value().is_some());
        assert!(!ten.issues().contains(&FirstSamples));
        let five = at(0.2);
        assert!(five.apogee.value().is_some());
        assert_eq!(five.parts_meeting(FirstSamples), [Part::ApogeeHeight]);
        assert!(five.max_speed.value().is_none());
        for issue in [PortCoefficient, PortOrLag, TopSpeedNearTheCut] {
            assert!(!five.issues().contains(&issue), "{issue:?}");
        }
        // The line itself, and an interval that isn't a number or isn't stated.
        let with = |interval: Option<f64>| {
            let mut set = ten.clone();
            set.sample_interval_s = interval;
            set.meets(FirstSamples, Part::ApogeeHeight)
        };
        // The line is 10 a second, with a part in a thousand for a clock's rounding.
        assert!(!with(Some(FIRST_SAMPLES_ISSUE_INTERVAL_S)));
        assert!(!with(Some(FIRST_SAMPLES_ISSUE_INTERVAL_S * (1.0 + 1e-3))));
        assert!(with(Some(FIRST_SAMPLES_ISSUE_INTERVAL_S * (1.0 + 2e-3))));
        assert!(with(Some(1.0 / 9.0)));
        assert!(with(Some(f64::NAN)));
        assert!(with(None));
    }

    /// #1056 and #1062 bear on the intervals alone: a log cut on the climb states no apogee
    /// time interval, and one that ends before landing none of landing's or the flight time's.
    #[test]
    fn the_intervals_issues_warn_only_where_an_interval_is_stated() {
        let climb = flight(2.0, 4.0, 25.0, 150.0, 6.0);
        let whole = read(&two_canopies());
        assert_eq!(whole.parts_meeting(TimesByLogger), TimesByLogger.parts());
        assert_eq!(
            whole.parts_meeting(ApogeeTimeByLogger),
            [Part::ApogeeTimeInterval]
        );

        // Cut 3 s into a 10 s climb: the apogee is a floor.
        let cut = read(&log(0.05, 5.0, &climb));
        let apogee = cut.apogee.value().unwrap();
        assert!(apogee.is_floor && apogee.time_interval_s.is_none());
        assert!(!cut.issues().contains(&ApogeeTimeByLogger));
        // The time and its bound are still given, and the height's issues with them.
        assert!(cut.issues().contains(&ApogeeTimeNoise));
        assert!(cut.issues().contains(&ChargeTransient));
        assert_eq!(cut.parts_meeting(TimesByLogger), [Part::LiftoffInterval]);

        // Ended under the drogue: no landing, no flight time.
        let aloft = read(&log(0.05, 16.0, &climb));
        assert!(aloft.landing.value().is_none() && aloft.flight_time.value().is_none());
        assert!(aloft.apogee.value().unwrap().time_interval_s.is_some());
        assert!(aloft.issues().contains(&ApogeeTimeByLogger));
        assert_eq!(aloft.parts_meeting(TimesByLogger), [Part::LiftoffInterval]);
        assert_eq!(
            aloft.issues_on(&[Part::LandingInterval, Part::FlightTimeInterval]),
            []
        );
        assert!(!aloft.meets(GainBand, Part::DescentRate));
        assert!(!aloft.meets(OwnHeightColumn, Part::MainRate));
    }

    /// A surface warns of the issues of the parts it prints: liftoff and the apogee with their
    /// bounds, as a fit shows what it read, leave out the intervals', the speed's and the
    /// canopies'.
    #[test]
    fn a_surface_that_prints_some_parts_warns_of_their_issues_alone() {
        let read = read(&two_canopies());
        let shown = [Part::Liftoff, Part::ApogeeHeight, Part::ApogeeTime];
        assert_eq!(
            read.issues_on(&shown),
            [OwnHeightColumn, ChargeTransient, ApogeeTimeNoise, GainBand]
        );
        assert_eq!(read.issues_on(&[]), []);
        assert_eq!(read.issues_on(Part::ALL), read.issues());
        // An issue is met only on a part it bears on.
        for issue in ReadingsIssue::ALL {
            for part in Part::ALL {
                if !issue.parts().contains(part) {
                    assert!(!read.meets(*issue, *part), "{issue:?} on {part:?}");
                }
            }
        }
    }

    /// The numbers rise, each message starts with its own, each page is the issue's, and each
    /// bears on a part.
    #[test]
    fn each_issue_names_its_number_in_its_message_and_its_page() {
        let numbers: Vec<u32> = ReadingsIssue::ALL.iter().map(|i| i.number()).collect();
        assert_eq!(
            numbers,
            [
                701, 761, 773, 774, 774, 779, 805, 872, 1056, 1062, 1103, 1281, 1301
            ]
        );
        for issue in ReadingsIssue::ALL {
            let number = issue.number();
            assert!(
                issue.message().starts_with(&format!("issue #{number}: ")),
                "{}",
                issue.message()
            );
            assert!(issue.url().ends_with(&format!("/issues/{number}")));
            assert!(!issue.parts().is_empty());
            let mut parts = issue.parts().to_vec();
            parts.sort();
            parts.dedup();
            assert_eq!(parts, issue.parts(), "{issue:?}: in order, each once");
        }
        // The lines the messages state are the constants'.
        assert!(TopSpeedNearTheCut.message().contains("227.7 m/s"));
        assert!((TRANSONIC_SPEED_M_S - 227.7).abs() < 0.05);
        assert!(
            FirstSamples
                .message()
                .contains("slower than 10 times a second")
        );
        assert!((1.0 / FIRST_SAMPLES_ISSUE_INTERVAL_S - 10.0).abs() < 1e-12);
        assert!(GainBand.message().contains("0.25%"));
        assert!((crate::readings::BAROMETER_GAIN - 0.0025).abs() < 1e-15);
        assert!(PortCoefficient.message().contains("coefficient of 0.02"));
        assert!((crate::readings::PORT_PRESSURE_COEFFICIENT - 0.02).abs() < 1e-15);
        let slow = SlowDrogue.message();
        assert!(slow.contains("1.6 times") && slow.contains("3 m/s more"));
        assert!((crate::readings::MAIN_TOLERANCE_SHARE - 1.6).abs() < 1e-15);
        assert!((crate::readings::MAIN_TOLERANCE_M_S - 3.0).abs() < 1e-15);
    }
}
