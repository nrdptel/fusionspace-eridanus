//! The known issues a log's readings meet: where a reading off the height track or the
//! accelerometer, its bound or its 90% interval is known to lean, or isn't checked
//! ([ADR-414][adr-414], [ADR-417][adr-417], [ADR-418][adr-418]).
//!
//! **What it is for.** A reading is a claim. Eight open issues bear on the height track's,
//! five on the accelerometer's top acceleration and burnout, and three on the synthetic logs the
//! intervals were judged on. A flyer reading an apogee, a top
//! speed or a burnout should see which of them this log meets, by number, beside the number
//! itself: [`Readings::issues`] gives them, and `hpr analyze`, `hpr compare`, `hpr fit` and
//! Python's `FlightLog.readings()` print them.
//!
//! **How far to trust it.** A warning says which way a number may lean, not by how much on this
//! log. A lean no issue records still goes unsaid. The sign of each, from the issue's own
//! evidence, is in `docs/research/flattering-side-sort.toml`.
//!
//! [adr-414]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0414-m10-2b3-in-ten-the-warnings-by-where-their-numbers-print.md
//! [adr-417]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0417-m10-2b11-the-height-tracks-readings-warnings.md
//! [adr-418]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0418-m10-2b12-in-three-and-the-accelerometers-warnings.md

use serde::{Deserialize, Deserializer, Serialize};

use super::{Reading, Readings, Reason, Source, TRANSONIC_SPEED_M_S};

with_all! {
/// A part of a log's readings that a surface prints: what a known issue bears on
/// ([`Readings::meets`]). A time and its 90% interval are told apart where an issue bears on the
/// interval alone, so a surface that prints a time without its interval, as `hpr fit` does, can
/// leave that issue out; so are the apogee's height and its interval, which `hpr fit` prints
/// without it too. An issue that bears on a time bears on its interval too, which is a
/// share of the time's bound, and one that bears on a reading bears on the readings built from
/// it: the mean descent rate's bound carries the apogee's height and time bounds and the pad's
/// error, and a canopy's leg from the apogee is measured from the apogee's own sample.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum Part {
    /// Liftoff's time and its bound.
    Liftoff,
    /// Liftoff's 90% interval.
    LiftoffInterval,
    /// The apogee's height and its bound.
    ApogeeHeight,
    /// The apogee height's 90% interval.
    ApogeeHeightInterval,
    /// The apogee's time and its bound.
    ApogeeTime,
    /// The apogee time's 90% interval.
    ApogeeTimeInterval,
    /// The top speed, its bound and its 90% interval.
    TopSpeed,
    /// The top acceleration and its bound.
    TopAcceleration,
    /// The top acceleration's 90% interval.
    TopAccelerationInterval,
    /// A clipped top acceleration's lower end.
    TopAccelerationLowerEnd,
    /// Burnout's time and its bound, and the burn's length after liftoff.
    Burnout,
    /// Burnout's 90% interval.
    BurnoutInterval,
    /// A burnout floor's lower end.
    BurnoutLowerEnd,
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
/// | #725 | the synthetic loggers' noise, which the intervals were judged on, was never compared with real logs of each family | every interval and lower end |
/// | #774 | the top speed's fit cuts a peak, so a top near the speed the readings withhold one from may have passed it | a top speed whose bound reaches [`TRANSONIC_SPEED_M_S`] |
/// | #774 | the apogee time's bound counts the noise once, where the other bounds count it at both ends | every apogee time, and the mean descent rate, whose bound carries it |
/// | #779 | the main's opening bound leaves out the time a canopy takes to fill | every main's opening |
/// | #787 | burnout's bound takes its averaged noise as each sample's own | burnout from the accelerometer, and its interval |
/// | #789 | a burn is told from a shock by how long it holds past 2 g, a line no flight with a truth checks | the top acceleration and burnout, with their intervals and lower ends, where the accelerometer's trace rises past 2 g again before apogee after its running mean has fallen through zero: more than one of its [`Accelerometer::spans`](super::Accelerometer::spans) |
/// | #805 | a drogue no faster than the walk's mark reads as one canopy, and the rate given is then the whole descent's | the main's rate of a descent read as one canopy's |
/// | #872 | the top speed's bound carries the port's error at a tunnel's coefficient, under what flight logs show | every top speed |
/// | #958 | the synthetic barometers' noise isn't a real file's: a Blue Raven's two-row hold over white 25 Hz noise, and a fast correlated term fitted to it drawn on every logger | every interval of a reading off a barometric track |
/// | #1052 | the seven height-track readings' intervals were checked on synthetic flights alone | the intervals of liftoff, the apogee's height and time, the top speed, landing, the flight time and the mean descent rate |
/// | #1056 | the apogee time's 90% interval leans by logger | every apogee time's interval |
/// | #1062 | liftoff's, landing's and the flight time's 90% intervals lean by logger | each of those intervals |
/// | #1070 | the top acceleration's 90% interval is fitted on the AltOS-like part, whose scale is off by up to 10%, and burnout's interval and the two lower ends lean by logger or design | every interval and lower end of the top acceleration and burnout |
/// | #1281 | whether a barometer's top speed reads high for its port or low for its bay's lag isn't read on the logs | every top speed |
/// | #1829 | the top acceleration's scale term, a tenth of the reading, covers a part reading up to 9.1% low, not 10% | every top acceleration |
/// | #1936 | where liftoff is withheld, the one span past 2 g before apogee is taken as the burn, and on a log that starts in the coast it can be a shock | the top acceleration and burnout, with their intervals and lower ends, on a log with liftoff withheld and one [`Accelerometer::spans`](super::Accelerometer::spans) |
///
/// A condition a log can't show warns wherever it may hold, as the day's-air warnings do
/// ([`super::KnownAirIssue`]): no log shows how long its main took to fill, so #779 warns on
/// every main's opening.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum ReadingsIssue {
    /// [#701](https://github.com/nrdptel/fusionspace-eridanus/issues/701): the heights are the
    /// altitude the log's record holds, unchecked against a logged pressure.
    OwnHeightColumn,
    /// [#725](https://github.com/nrdptel/fusionspace-eridanus/issues/725): no synthetic log was
    /// compared with real logs of its family.
    SyntheticNoise,
    /// [#774](https://github.com/nrdptel/fusionspace-eridanus/issues/774), its first point: the
    /// top speed's fit cuts a peak, so a top near the transonic cut may have passed it.
    TopSpeedNearTheCut,
    /// [#774](https://github.com/nrdptel/fusionspace-eridanus/issues/774), its third point: the
    /// apogee time's bound counts the noise once.
    ApogeeTimeNoise,
    /// [#779](https://github.com/nrdptel/fusionspace-eridanus/issues/779): the main's opening
    /// bound leaves out a canopy's filling time.
    CanopyFilling,
    /// [#787](https://github.com/nrdptel/fusionspace-eridanus/issues/787): burnout's bound takes
    /// its averaged noise as each sample's own.
    AveragedNoise,
    /// [#789](https://github.com/nrdptel/fusionspace-eridanus/issues/789): a short second burn
    /// can be taken for a shock, or a long shock for a burn.
    BurnOrShock,
    /// [#805](https://github.com/nrdptel/fusionspace-eridanus/issues/805): a drogue no faster
    /// than the walk's mark reads as one canopy.
    SlowDrogue,
    /// [#872](https://github.com/nrdptel/fusionspace-eridanus/issues/872): the top speed's bound
    /// carries the port's error at a tunnel's coefficient.
    PortCoefficient,
    /// [#958](https://github.com/nrdptel/fusionspace-eridanus/issues/958): the synthetic
    /// barometers' noise isn't a real file's.
    BarometerNoiseShape,
    /// [#1052](https://github.com/nrdptel/fusionspace-eridanus/issues/1052): no real flight with
    /// an independent truth has checked the height track's intervals. Its message says too which way
    /// a warm day moves them, as the closed #1055 and #1061 measured.
    NoIndependentTruth,
    /// [#1056](https://github.com/nrdptel/fusionspace-eridanus/issues/1056): the apogee time's
    /// interval leans by logger.
    ApogeeTimeByLogger,
    /// [#1062](https://github.com/nrdptel/fusionspace-eridanus/issues/1062): liftoff's,
    /// landing's and the flight time's intervals lean by logger.
    TimesByLogger,
    /// [#1070](https://github.com/nrdptel/fusionspace-eridanus/issues/1070): the top
    /// acceleration's interval is fitted on the AltOS-like part, whose scale is off by up to 10%, and burnout's and the lower ends lean by
    /// logger or design.
    AccelerationByLogger,
    /// [#1281](https://github.com/nrdptel/fusionspace-eridanus/issues/1281): a barometer's top
    /// speed reads high for its port or low for its bay's lag, and which isn't read.
    PortOrLag,
    /// [#1829](https://github.com/nrdptel/fusionspace-eridanus/issues/1829): the top
    /// acceleration's bound takes the part's scale error as [`ACCEL_SCALE_SHARE`] of the
    /// reading, the ADXL375's ±10% sensitivity, but that ±10% is a share of the truth: a part 10%
    /// low reads `0.9 f` and errs by `0.1/0.9 = 0.111` of its reading, so the term covers a part
    /// up to 9.1% low (`0.10/1.10`). Reading low is the flattering side for a load, and the
    /// readings page offers the top plus its bound for one. The issue's hand estimate: a quiet
    /// part 10% low under a true 50 g top, 490.3 m/s², reads 441.3 m/s², and the reading plus
    /// its bound comes to about 488.6 m/s², 0.35% under the truth. The other terms have covered
    /// it so far: no flight has shown such a miss.
    ///
    /// [`ACCEL_SCALE_SHARE`]: super::ACCEL_SCALE_SHARE
    ScaleShare,
    /// [#1936](https://github.com/nrdptel/fusionspace-eridanus/issues/1936), its third point:
    /// with liftoff withheld, as on a log that starts in the climb or the coast, the
    /// accelerometer's search starts at the log's first sample, and where its trace passes 2 g
    /// in one span alone before apogee, that span is taken as the burn whether it holds 0.5 s or
    /// not. On a log that starts in the coast it can be a charge's or a canopy's shock, read as
    /// the top and the burn's end; [`Self::BurnOrShock`] (#789) doesn't warn, as it needs two
    /// spans. Which way the top and burnout lean isn't known, and no such log has been counted.
    CoastStart,
}
}

/// Known issues a record may have been saved with, since fixed.
#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Fixed {
    /// [#773](https://github.com/nrdptel/fusionspace-eridanus/issues/773).
    PadNoise,
    /// [#1103](https://github.com/nrdptel/fusionspace-eridanus/issues/1103).
    FirstSamples,
    /// [#761](https://github.com/nrdptel/fusionspace-eridanus/issues/761).
    ChargeTransient,
    /// [#876](https://github.com/nrdptel/fusionspace-eridanus/issues/876).
    ShorterPad,
    /// [#1299](https://github.com/nrdptel/fusionspace-eridanus/issues/1299).
    SyntheticRates,
    /// [#1301](https://github.com/nrdptel/fusionspace-eridanus/issues/1301).
    GainBand,
}

/// Loads a saved list of known issues, for `#[serde(deserialize_with)]`: those fixed since the record was saved are left
/// out, so it still loads. A name that never was one is still an error.
pub fn saved_issues<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Vec<ReadingsIssue>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Saved {
        Open(ReadingsIssue),
        Fixed(Fixed),
    }
    let saved = Vec::<Saved>::deserialize(deserializer)?;
    Ok(saved
        .into_iter()
        .filter_map(|issue| match issue {
            Saved::Open(issue) => Some(issue),
            Saved::Fixed(
                Fixed::PadNoise
                | Fixed::FirstSamples
                | Fixed::ChargeTransient
                | Fixed::ShorterPad
                | Fixed::SyntheticRates
                | Fixed::GainBand,
            ) => None,
        })
        .collect())
}

impl ReadingsIssue {
    /// The issue's number on GitHub. Two are [#774][i774]'s, each on its own condition.
    ///
    /// [i774]: https://github.com/nrdptel/fusionspace-eridanus/issues/774
    #[must_use]
    pub const fn number(self) -> u32 {
        match self {
            Self::OwnHeightColumn => 701,
            Self::SyntheticNoise => 725,
            Self::TopSpeedNearTheCut | Self::ApogeeTimeNoise => 774,
            Self::CanopyFilling => 779,
            Self::AveragedNoise => 787,
            Self::BurnOrShock => 789,
            Self::SlowDrogue => 805,
            Self::PortCoefficient => 872,
            Self::BarometerNoiseShape => 958,
            Self::NoIndependentTruth => 1052,
            Self::ApogeeTimeByLogger => 1056,
            Self::TimesByLogger => 1062,
            Self::AccelerationByLogger => 1070,
            Self::PortOrLag => 1281,
            Self::ScaleShare => 1829,
            Self::CoastStart => 1936,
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
                Part::ApogeeHeightInterval,
                Part::TopSpeed,
                Part::DescentRate,
                Part::DrogueRate,
                Part::MainOpening,
                Part::MainRate,
            ],
            Self::TopSpeedNearTheCut | Self::PortCoefficient | Self::PortOrLag => &[Part::TopSpeed],
            Self::ApogeeTimeNoise => &[
                Part::ApogeeTime,
                Part::ApogeeTimeInterval,
                Part::DescentRate,
            ],
            Self::CanopyFilling => &[Part::MainOpening],
            Self::ScaleShare => &[Part::TopAcceleration],
            Self::AveragedNoise => &[Part::Burnout, Part::BurnoutInterval],
            Self::BurnOrShock | Self::CoastStart => &[
                Part::TopAcceleration,
                Part::TopAccelerationInterval,
                Part::TopAccelerationLowerEnd,
                Part::Burnout,
                Part::BurnoutInterval,
                Part::BurnoutLowerEnd,
            ],
            Self::AccelerationByLogger => &[
                Part::TopAccelerationInterval,
                Part::TopAccelerationLowerEnd,
                Part::BurnoutInterval,
                Part::BurnoutLowerEnd,
            ],
            Self::SlowDrogue => &[Part::MainRate],
            Self::SyntheticNoise => INTERVALS,
            // A reading's own source decides; the accelerometer's top never comes off a barometer.
            Self::BarometerNoiseShape => &[
                Part::LiftoffInterval,
                Part::ApogeeHeightInterval,
                Part::ApogeeTimeInterval,
                Part::TopSpeed,
                Part::BurnoutInterval,
                Part::BurnoutLowerEnd,
                Part::LandingInterval,
                Part::DescentRate,
                Part::FlightTimeInterval,
                Part::DrogueRate,
                Part::MainOpening,
                Part::MainRate,
            ],
            Self::NoIndependentTruth => &[
                Part::LiftoffInterval,
                Part::ApogeeHeightInterval,
                Part::ApogeeTimeInterval,
                Part::TopSpeed,
                Part::LandingInterval,
                Part::DescentRate,
                Part::FlightTimeInterval,
            ],
            Self::ApogeeTimeByLogger => &[Part::ApogeeTimeInterval],
            Self::TimesByLogger => &[
                Part::LiftoffInterval,
                Part::LandingInterval,
                Part::FlightTimeInterval,
            ],
        }
    }

    /// What the issue means for the readings, in words that start with its number.
    #[must_use]
    pub const fn message(self) -> &'static str {
        match self {
            Self::OwnHeightColumn => {
                "issue #701: the heights are the altitude the log's record holds, for most \
                 loggers the logger's own height column, and nothing here checks it against the \
                 height a logged pressure gives; public logs' height columns have read above \
                 their own pressure's height, and a pad reading taken off inside the logger can \
                 carry a step, so a height, speed or rate off the track may be off by more than \
                 its bound"
            }
            Self::SyntheticNoise => {
                "issue #725: the 90% intervals and lower ends were fitted and judged on synthetic \
                 flights whose loggers' noise was drawn from datasheets and from a few public \
                 logs, and no synthetic log has been compared as a whole with real logs of its \
                 family; a real logger whose noise is louder, runs on longer from sample to \
                 sample, or dips deeper at a charge can make an interval hold less than it says"
            }
            Self::TopSpeedNearTheCut => {
                "issue #774: the top speed lies within its bound of 227.7 m/s, the speed from \
                 which the readings withhold one for the barometer's port; the fit cuts a peak, \
                 by more the harder the boost and the drag, so the true top may have passed \
                 that speed with the reading still given"
            }
            Self::ApogeeTimeNoise => {
                "issue #774: the apogee time's bound counts the track's noise once where the \
                 other bounds count it at both ends, so it may be too narrow, and the mean \
                 descent rate's bound, which carries it, with it; it held on the synthetic \
                 flights it was tuned on"
            }
            Self::CanopyFilling => {
                "issue #779: the main's opening is read where the descent slows, and its bound \
                 takes the canopy as full the moment it opens; a real canopy takes time to \
                 stretch its lines and fill, so the main may have opened earlier than the bound \
                 allows, and higher"
            }
            Self::AveragedNoise => {
                "issue #787: burnout's bound from the accelerometer takes the noise of its \
                 averaged trace as the samples' noise over the square root of the samples \
                 averaged, which holds only where each sample's noise is its own; a part whose \
                 noise runs from sample to sample, through its own filter or a slow drift, keeps \
                 more of it through the average, so burnout's bound and its interval may be too \
                 narrow, and the synthetic flights, which draw each sample's noise apart, can't \
                 show it"
            }
            Self::BurnOrShock => {
                "issue #789: the accelerometer's cleaned trace rises past 2 g again before apogee \
                 after its running mean has fallen through zero, and the readings tell a burn \
                 from a shock by whether it holds there for 0.5 s in all, a line set on logs with no truth; a sustainer's or an \
                 air start's burn that holds there for less is taken for a shock, its top missed \
                 and burnout read at the first burn's end, and a shock that holds there longer \
                 reads as a burn, can be taken for the top, and sends burnout to the speed's \
                 peak; the synthetic flights burn once, so neither is checked"
            }
            Self::SlowDrogue => {
                "issue #805: the descent reads as one canopy's, and so does one under a drogue \
                 no faster than the walk's mark, 1.6 times the rate near the ground or 3 m/s \
                 more, whichever is more; if the rocket fell under a drogue first, the rate \
                 given is the whole descent's, higher than the main's own, and its bound may \
                 not reach the main's true rate"
            }
            Self::PortCoefficient => {
                "issue #872: the top speed's bound carries the barometer's port error at a wind \
                 tunnel's coefficient of 0.02; flight logs show steady port errors several \
                 times that, and on public flights with an accelerometer to check against, the \
                 barometer's top read high, on some by more than the bound holds"
            }
            Self::BarometerNoiseShape => {
                "issue #958: the synthetic barometers the intervals were judged on draw a noise \
                 unlike real files'. A real Blue Raven holds each value for two rows over white \
                 noise at 25 Hz, and the fast correlated term fitted to it is drawn on every \
                 synthetic logger; how that moves the intervals of readings off a barometer \
                 isn't measured"
            }
            Self::NoIndependentTruth => {
                "issue #1052: the 90% intervals of liftoff, the apogee's height and time, the top \
                 speed, landing, the flight time and the mean descent rate were fitted and \
                 checked on synthetic flights alone; no real flight with a truth taken apart \
                 from its log, such as a second logger's or a ground tracker's record, has \
                 checked them, and a real logger's port, noise or day's air may make them miss \
                 more often than they say. A warm day does: on the synthetic flights flown more \
                 than 10 K warmer than the standard atmosphere, above about 25 °C at sea level, \
                 the apogee's height, the top speed and the rates of descent lay above their \
                 intervals about 1 time in 5 or more. Give hpr analyze the day's \
                 --temperature: without it their bounds allow for 15 K, about 30 °C at sea \
                 level, and a hotter day can pass even those"
            }
            Self::ApogeeTimeByLogger => {
                "issue #1056: the apogee time's 90% interval is fitted over the synthetic \
                 loggers together and leans by logger; on the synthetic Eggtimer and AltOS logs, \
                 whose sample rate drops at apogee, the truth lay later than the interval more \
                 often than 1 time in 20, and on another synthetic logger's earlier, so the \
                 interval may hold less than it says"
            }
            Self::TimesByLogger => {
                "issue #1062: the 90% intervals of liftoff, landing and the flight time are \
                 fitted over the synthetic loggers together and lean by logger; a logger's \
                 sample rate and step move each reading in ways one share of its bound doesn't \
                 follow, so on some loggers an interval holds less than it says"
            }
            Self::AccelerationByLogger => {
                "issue #1070: the top acceleration's 90% interval is fitted on the synthetic \
                 AltOS logs, whose accelerometer's scale is off by up to 10%, so on a closer \
                 part, such as the synthetic 500 Hz inertial one, it is wider than it needs to \
                 be, and on a part further off it is too narrow. \
                 Burnout's interval, a clipped top's lower end and a burnout floor's lower end \
                 lean by logger or design, so on some each holds less than it says"
            }
            Self::PortOrLag => {
                "issue #1281: a barometer's port error reads the top speed high and a vented \
                 bay's lag reads it low, and which of the two a log's climb shows hasn't been \
                 read on the logs that read low in the climb; which way this top speed leans \
                 isn't known. A logger that smooths its heights before it logs them reads it low \
                 too, and no log says it was smoothed"
            }
            Self::ScaleShare => {
                "issue #1829: the top acceleration's bound takes the accelerometer's scale \
                 error as a tenth of the reading, the ADXL375's ±10% sensitivity, but that 10% is \
                 a share of the truth. A part 10% low errs by 0.111 of its reading, so the term \
                 covers a part up to 9.1% low. By the issue's hand estimate, a quiet part 10% \
                 low under a true 50 g top reads 441.3 m/s², and the reading plus its bound \
                 comes to about 488.6 m/s², 0.35% under the truth, the flattering side for a load; \
                 the other terms have covered it so far, and no flight has shown such a miss"
            }
            Self::CoastStart => {
                "issue #1936: liftoff is withheld, as on a log that starts in the climb or the \
                 coast, and the accelerometer's cleaned trace passes 2 g before apogee in one \
                 span alone, which the readings take as the burn; on a log that starts in the \
                 coast that span can be a charge's or a canopy's shock, read as the top \
                 acceleration and the burn's end, and which way they lean isn't known"
            }
        }
    }
}

/// Every interval and lower end the readings state, and the readings that carry theirs with
/// them: what [`ReadingsIssue::SyntheticNoise`] bears on.
const INTERVALS: &[Part] = &[
    Part::LiftoffInterval,
    Part::ApogeeHeightInterval,
    Part::ApogeeTimeInterval,
    Part::TopSpeed,
    Part::TopAccelerationInterval,
    Part::TopAccelerationLowerEnd,
    Part::BurnoutInterval,
    Part::BurnoutLowerEnd,
    Part::LandingInterval,
    Part::DescentRate,
    Part::FlightTimeInterval,
    Part::DrogueRate,
    Part::MainOpening,
    Part::MainRate,
];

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
            // Written so that a speed or a bound that isn't a number counts as reaching the cut.
            ReadingsIssue::TopSpeedNearTheCut => self.max_speed.value().is_some_and(|top| {
                !matches!(
                    (top.speed_m_s + top.bound_m_s).partial_cmp(&TRANSONIC_SPEED_M_S),
                    Some(std::cmp::Ordering::Less)
                )
            }),
            ReadingsIssue::SlowDrogue => self.drogue_descent.reason() == Some(Reason::OneCanopy),
            ReadingsIssue::AveragedNoise => self
                .burnout
                .value()
                .is_some_and(|burnout| burnout.source == Source::Accelerometer),
            // A read gives one span or more; 0 is a record written before the count was, which
            // can't say there was only one.
            ReadingsIssue::BurnOrShock => self
                .accelerometer
                .as_ref()
                .is_some_and(|accelerometer| accelerometer.spans != 1),
            // One span with liftoff withheld; 0, a record written before the count was, can't
            // say there was more than one, so it warns here as it does of #789.
            ReadingsIssue::CoastStart => {
                self.liftoff.value().is_none()
                    && self
                        .accelerometer
                        .as_ref()
                        .is_some_and(|accelerometer| accelerometer.spans <= 1)
            }
            ReadingsIssue::SyntheticNoise | ReadingsIssue::NoIndependentTruth => {
                self.interval_stated(part)
            }
            ReadingsIssue::BarometerNoiseShape => {
                self.interval_stated(part)
                    && self.part_source(part).is_some_and(Source::is_barometric)
            }
            ReadingsIssue::ApogeeTimeNoise
            | ReadingsIssue::CanopyFilling
            | ReadingsIssue::PortCoefficient
            | ReadingsIssue::ApogeeTimeByLogger
            | ReadingsIssue::TimesByLogger
            | ReadingsIssue::AccelerationByLogger
            | ReadingsIssue::PortOrLag
            | ReadingsIssue::ScaleShare => true,
        }
    }

    /// Whether a part was read: its reading given, and for an interval, stated.
    fn read(&self, part: Part) -> bool {
        match part {
            Part::Liftoff => given(&self.liftoff, |_| true),
            Part::LiftoffInterval => given(&self.liftoff, |l| l.interval_s.is_some()),
            Part::ApogeeHeight | Part::ApogeeTime => given(&self.apogee, |_| true),
            Part::ApogeeHeightInterval => given(&self.apogee, |a| a.height_interval_m.is_some()),
            Part::ApogeeTimeInterval => given(&self.apogee, |a| a.time_interval_s.is_some()),
            Part::TopSpeed => given(&self.max_speed, |_| true),
            Part::TopAcceleration => given(&self.max_acceleration, |_| true),
            Part::TopAccelerationInterval => {
                given(&self.max_acceleration, |a| a.interval_m_s2.is_some())
            }
            Part::TopAccelerationLowerEnd => {
                given(&self.max_acceleration, |a| a.lower_end_m_s2.is_some())
            }
            Part::Burnout => given(&self.burnout, |_| true),
            Part::BurnoutInterval => given(&self.burnout, |b| b.interval_s.is_some()),
            Part::BurnoutLowerEnd => given(&self.burnout, |b| b.lower_end_s.is_some()),
            Part::Landing | Part::DescentRate => given(&self.landing, |_| true),
            Part::LandingInterval => given(&self.landing, |l| l.interval_s.is_some()),
            Part::FlightTime => given(&self.flight_time, |_| true),
            Part::FlightTimeInterval => given(&self.flight_time, |f| f.interval_s.is_some()),
            Part::DrogueRate => given(&self.drogue_descent, |_| true),
            Part::MainOpening => given(&self.main_descent, |m| m.opening.is_some()),
            Part::MainRate => given(&self.main_descent, |_| true),
        }
    }

    /// Whether a part that was read states its 90% interval: a part that is an interval or a
    /// lower end states it by being read; the top speed, the mean descent rate, the canopies'
    /// rates and the main's opening carry theirs with them, and may not state one.
    fn interval_stated(&self, part: Part) -> bool {
        match part {
            Part::TopSpeed => given(&self.max_speed, |s| s.interval_m_s.is_some()),
            Part::DescentRate => given(&self.landing, |l| {
                l.mean_descent_rate_interval_m_s.is_some()
            }),
            Part::DrogueRate => given(&self.drogue_descent, |d| d.interval_m_s.is_some()),
            Part::MainRate => given(&self.main_descent, |d| d.interval_m_s.is_some()),
            Part::MainOpening => given(&self.main_descent, |d| {
                d.opening.as_ref().is_some_and(|o| o.interval_s.is_some())
            }),
            _ => self.read(part),
        }
    }

    /// The track the reading a part belongs to was read off; `None` where it wasn't read.
    fn part_source(&self, part: Part) -> Option<Source> {
        fn of<T>(reading: &Reading<T>, source: impl Fn(&T) -> Source) -> Option<Source> {
            reading.value().map(source)
        }
        match part {
            Part::Liftoff | Part::LiftoffInterval => of(&self.liftoff, |l| l.source),
            Part::ApogeeHeight
            | Part::ApogeeHeightInterval
            | Part::ApogeeTime
            | Part::ApogeeTimeInterval => of(&self.apogee, |a| a.source),
            Part::TopSpeed => of(&self.max_speed, |s| s.source),
            Part::TopAcceleration
            | Part::TopAccelerationInterval
            | Part::TopAccelerationLowerEnd => of(&self.max_acceleration, |a| a.source),
            Part::Burnout | Part::BurnoutInterval | Part::BurnoutLowerEnd => {
                of(&self.burnout, |b| b.source)
            }
            Part::Landing | Part::LandingInterval | Part::DescentRate => {
                of(&self.landing, |l| l.source)
            }
            Part::FlightTime | Part::FlightTimeInterval => of(&self.flight_time, |f| f.source),
            Part::DrogueRate => of(&self.drogue_descent, |d| d.source),
            Part::MainOpening | Part::MainRate => of(&self.main_descent, |d| d.source),
        }
    }
}

/// Whether a reading is given and `has` holds of it.
fn given<T>(reading: &Reading<T>, has: impl Fn(&T) -> bool) -> bool {
    reading.value().is_some_and(has)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::log::{Channel, FlightLog, LogFormat, Quantity, Stated};
    use crate::readings::{MaxSpeed, read};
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
        AccelerationByLogger, ApogeeTimeByLogger, ApogeeTimeNoise, AveragedNoise,
        BarometerNoiseShape, BurnOrShock, CanopyFilling, CoastStart, NoIndependentTruth,
        OwnHeightColumn, PortCoefficient, PortOrLag, ScaleShare, SlowDrogue, SyntheticNoise,
        TimesByLogger, TopSpeedNearTheCut,
    };

    /// A whole flight under two canopies off a 5 s pad, at 20 samples a second: every issue whose
    /// condition no log can show, those of its barometric track, and none of those a log can show it
    /// is clear of. With no accelerometer, burnout is the speed's peak, a floor with a lower end,
    /// which #725 and #1070 bear on.
    #[test]
    fn a_plain_flight_warns_of_what_no_log_can_show_and_nothing_else() {
        let read = read(&log(0.05, 120.0, flight(5.0, 4.0, 25.0, 150.0, 6.0)));
        assert!(read.main_descent.value().unwrap().opening.is_some());
        assert_eq!(
            read.issues(),
            [
                OwnHeightColumn,
                SyntheticNoise,
                ApogeeTimeNoise,
                CanopyFilling,
                PortCoefficient,
                BarometerNoiseShape,
                NoIndependentTruth,
                ApogeeTimeByLogger,
                TimesByLogger,
                AccelerationByLogger,
                PortOrLag,
            ]
        );
        assert!(read.accelerometer.is_none());
        assert_eq!(read.burnout.value().unwrap().source, Source::Barometer);
        // Each on the parts it bears on, all read here: but with no accelerometer the only
        // interval or lower end of the top acceleration and burnout is the burnout floor's
        // lower end.
        for issue in read.issues() {
            let mut parts = issue.parts().to_vec();
            if issue == AccelerationByLogger {
                parts.retain(|part| *part == Part::BurnoutLowerEnd);
            }
            if matches!(issue, SyntheticNoise | BarometerNoiseShape) {
                parts.retain(|part| {
                    !matches!(
                        part,
                        Part::TopAccelerationInterval
                            | Part::TopAccelerationLowerEnd
                            | Part::BurnoutInterval
                    )
                });
            }
            assert_eq!(read.parts_meeting(issue), parts, "{issue:?}");
        }
        for issue in [
            TopSpeedNearTheCut,
            AveragedNoise,
            BurnOrShock,
            SlowDrogue,
            ScaleShare,
            CoastStart,
        ] {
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
        assert!(pressure.issues().contains(&ApogeeTimeNoise));

        let channel = moved(Quantity::AltitudeMsl, &|h| h + 300.0);
        assert_eq!(channel.source, Some(Source::AltitudeChannel));
        assert!(channel.apogee.value().is_some());
        assert!(channel.issues().contains(&OwnHeightColumn));
        assert!(read(&own).issues().contains(&OwnHeightColumn));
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
    }

    /// Each issue bears on its own reading and on the readings built from it, pinned whole: the
    /// mean descent rate's bound carries the apogee's bounds and the pad's error, a leg from the
    /// apogee is measured from its sample, a height above the pad stands on the pad, and a
    /// time's interval is a share of its bound.
    #[test]
    fn each_issue_bears_on_its_reading_and_on_those_built_from_it() {
        use Part::{
            ApogeeHeight, ApogeeHeightInterval, ApogeeTime, ApogeeTimeInterval, Burnout,
            BurnoutInterval, BurnoutLowerEnd, DescentRate, DrogueRate, FlightTimeInterval,
            LandingInterval, LiftoffInterval, MainOpening, MainRate, TopAcceleration,
            TopAccelerationInterval, TopAccelerationLowerEnd, TopSpeed,
        };
        let on: [(ReadingsIssue, &[Part]); 17] = [
            (
                OwnHeightColumn,
                &[
                    ApogeeHeight,
                    ApogeeHeightInterval,
                    TopSpeed,
                    DescentRate,
                    DrogueRate,
                    MainOpening,
                    MainRate,
                ],
            ),
            (
                SyntheticNoise,
                &[
                    LiftoffInterval,
                    ApogeeHeightInterval,
                    ApogeeTimeInterval,
                    TopSpeed,
                    TopAccelerationInterval,
                    TopAccelerationLowerEnd,
                    BurnoutInterval,
                    BurnoutLowerEnd,
                    LandingInterval,
                    DescentRate,
                    FlightTimeInterval,
                    DrogueRate,
                    MainOpening,
                    MainRate,
                ],
            ),
            (TopSpeedNearTheCut, &[TopSpeed]),
            (
                ApogeeTimeNoise,
                &[ApogeeTime, ApogeeTimeInterval, DescentRate],
            ),
            (CanopyFilling, &[MainOpening]),
            (AveragedNoise, &[Burnout, BurnoutInterval]),
            (
                BurnOrShock,
                &[
                    TopAcceleration,
                    TopAccelerationInterval,
                    TopAccelerationLowerEnd,
                    Burnout,
                    BurnoutInterval,
                    BurnoutLowerEnd,
                ],
            ),
            (SlowDrogue, &[MainRate]),
            (PortCoefficient, &[TopSpeed]),
            (
                BarometerNoiseShape,
                &[
                    LiftoffInterval,
                    ApogeeHeightInterval,
                    ApogeeTimeInterval,
                    TopSpeed,
                    BurnoutInterval,
                    BurnoutLowerEnd,
                    LandingInterval,
                    DescentRate,
                    FlightTimeInterval,
                    DrogueRate,
                    MainOpening,
                    MainRate,
                ],
            ),
            (
                NoIndependentTruth,
                &[
                    LiftoffInterval,
                    ApogeeHeightInterval,
                    ApogeeTimeInterval,
                    TopSpeed,
                    LandingInterval,
                    DescentRate,
                    FlightTimeInterval,
                ],
            ),
            (ApogeeTimeByLogger, &[ApogeeTimeInterval]),
            (
                TimesByLogger,
                &[LiftoffInterval, LandingInterval, FlightTimeInterval],
            ),
            (
                AccelerationByLogger,
                &[
                    TopAccelerationInterval,
                    TopAccelerationLowerEnd,
                    BurnoutInterval,
                    BurnoutLowerEnd,
                ],
            ),
            (PortOrLag, &[TopSpeed]),
            (ScaleShare, &[TopAcceleration]),
            (
                CoastStart,
                &[
                    TopAcceleration,
                    TopAccelerationInterval,
                    TopAccelerationLowerEnd,
                    Burnout,
                    BurnoutInterval,
                    BurnoutLowerEnd,
                ],
            ),
        ];
        assert_eq!(on.map(|(issue, _)| issue), *ReadingsIssue::ALL);
        for (issue, parts) in on {
            assert_eq!(issue.parts(), parts, "{issue:?}");
        }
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
        // The height, the time and their bounds are still given, and their issues with them:
        // the time's on the time alone, with no interval stated and no landing to take a rate to.
        assert_eq!(cut.parts_meeting(ApogeeTimeNoise), [Part::ApogeeTime]);
        assert!(cut.meets(OwnHeightColumn, Part::ApogeeHeight));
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
        assert!(!aloft.meets(OwnHeightColumn, Part::DescentRate));
        assert!(!aloft.meets(OwnHeightColumn, Part::MainRate));
    }

    /// A surface warns of the issues of the parts it prints: liftoff and the apogee with their
    /// bounds, as a fit shows what it read, leave out the intervals', the speed's and the
    /// canopies'.
    #[test]
    fn a_surface_that_prints_some_parts_warns_of_their_issues_alone() {
        let read = read(&two_canopies());
        let shown = [Part::Liftoff, Part::ApogeeHeight, Part::ApogeeTime];
        assert_eq!(read.issues_on(&shown), [OwnHeightColumn, ApogeeTimeNoise]);
        // An issue of the intervals alone isn't met on the apogee's height without its interval,
        // as `hpr fit` prints it, and is on the interval.
        for issue in [SyntheticNoise, BarometerNoiseShape, NoIndependentTruth] {
            assert!(!read.issues_on(&shown).contains(&issue), "{issue:?}");
            assert!(read.meets(issue, Part::ApogeeHeightInterval), "{issue:?}");
        }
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
                701, 725, 774, 774, 779, 787, 789, 805, 872, 958, 1052, 1056, 1062, 1070, 1281,
                1829, 1936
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
        assert!((crate::readings::BAROMETER_GAIN - 0.0025).abs() < 1e-15);
        assert!(PortCoefficient.message().contains("coefficient of 0.02"));
        let burn = BurnOrShock.message();
        assert!(burn.contains("past 2 g") && burn.contains("for 0.5 s in all"));
        assert!(
            (crate::readings::LIFTOFF_ACCELERATION_M_S2
                - 2.0 * hpr_core::gravity::STANDARD_GRAVITY_MPS2)
                .abs()
                < 1e-12
        );
        assert!((crate::readings::BURN_LEAST_S - 0.5).abs() < 1e-15);
        assert!((crate::readings::PORT_PRESSURE_COEFFICIENT - 0.02).abs() < 1e-15);
        let slow = SlowDrogue.message();
        assert!(slow.contains("1.6 times") && slow.contains("3 m/s more"));
        assert!((crate::readings::MAIN_TOLERANCE_SHARE - 1.6).abs() < 1e-15);
        assert!((crate::readings::MAIN_TOLERANCE_M_S - 3.0).abs() < 1e-15);
    }

    /// #1052's message says that on a warm day about 1 truth in 5 or more lay above its interval, for
    /// the height, the top speed and each rate of descent: so it is in the committed report, sets A
    /// and B together, each at 19 in 100 or more.
    #[test]
    fn a_warm_days_misses_are_as_the_message_says() {
        let page = include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../validation/reports/synthetic-flights.md"
        ));
        // Each set's table by the day's air has a row of these, a cell a reading,
        // `below / inside / above`, in bold where the group fails.
        let named: Vec<&str> = page
            .lines()
            .find(|line| line.starts_with("| The day's air | liftoff |"))
            .unwrap()
            .trim_matches('|')
            .split('|')
            .map(str::trim)
            .collect();
        let rows: Vec<Vec<&str>> = page
            .lines()
            .filter(|line| line.starts_with("| warmer than +10 K |"))
            .map(|line| line.trim_matches('|').split('|').collect())
            .filter(|cells: &Vec<&str>| cells.len() == named.len())
            .collect();
        assert_eq!(rows.len(), 2, "{rows:?}");
        for reading in [
            "apogee height",
            "top speed",
            "descent rate",
            "drogue rate",
            "main rate",
        ] {
            let column = named.iter().position(|name| *name == reading).unwrap();
            let [mut above, mut all] = [0_u32; 2];
            for row in &rows {
                let counts: Vec<u32> = row[column]
                    .trim()
                    .trim_matches('*')
                    .split(" / ")
                    .map(|count| count.parse().unwrap())
                    .collect();
                above += counts[2];
                all += counts.iter().sum::<u32>();
            }
            assert!(100 * above >= 19 * all, "{reading}: {above} of {all}");
        }
        let message = ReadingsIssue::NoIndependentTruth.message();
        assert!(message.contains("about 1 time in 5 or more"), "{message}");
    }

    /// The pad is read to the earliest liftoff its bound allows on a pad that holds still: a log cut 2 s before
    /// launch holds less than that by this reading.
    #[test]
    fn the_pad_is_read_to_the_earliest_liftoff_its_bound_allows() {
        let read = read(&two_canopies());
        let liftoff = read.liftoff.value().unwrap();
        let pad = read.pad_s.unwrap();
        assert!(
            (pad - (liftoff.time_s - (liftoff.bound_s - liftoff.unfitted_s))).abs() < 1e-12,
            "{pad}"
        );
        assert!(pad < 2.0, "{pad}");
    }

    /// #725 and #1052 only on an interval that is stated, #958 only off a barometer: a top
    /// speed with no interval, or one from the accelerometer, leaves its part out.
    #[test]
    fn the_interval_issues_need_an_interval_and_the_barometers_a_barometer() {
        let mut read = read(&log(0.05, 120.0, flight(5.0, 4.0, 25.0, 150.0, 6.0)));
        for issue in [SyntheticNoise, NoIndependentTruth, BarometerNoiseShape] {
            assert!(read.meets(issue, Part::TopSpeed), "{issue:?}");
        }
        if let Reading::Read(top) = &mut read.max_speed {
            top.source = Source::Accelerometer;
        }
        assert!(read.meets(SyntheticNoise, Part::TopSpeed));
        assert!(read.meets(NoIndependentTruth, Part::TopSpeed));
        assert!(!read.meets(BarometerNoiseShape, Part::TopSpeed));
        if let Reading::Read(top) = &mut read.max_speed {
            top.source = Source::Barometer;
            top.interval_m_s = None;
        }
        for issue in [SyntheticNoise, NoIndependentTruth, BarometerNoiseShape] {
            assert!(!read.meets(issue, Part::TopSpeed), "{issue:?}");
        }
        // A part no issue lists stays out whatever its condition.
        assert!(!read.meets(NoIndependentTruth, Part::DrogueRate));
    }

    #[test]
    fn a_record_saved_with_an_issue_since_fixed_still_loads() {
        #[derive(Deserialize)]
        struct Record {
            #[serde(default, deserialize_with = "saved_issues")]
            issues: Vec<ReadingsIssue>,
        }
        let load = |json: &str| serde_json::from_str::<Record>(json).map(|record| record.issues);
        let saved = r#"{"issues": ["charge_transient", "pad_noise", "canopy_filling", "first_samples",
            "shorter_pad", "synthetic_rates", "gain_band", "port_or_lag"]}"#;
        assert_eq!(load(saved).unwrap(), [CanopyFilling, PortOrLag]);
        assert!(load("{}").unwrap().is_empty());
        assert!(load(r#"{"issues": ["no_such_issue"]}"#).is_err());
        for &issue in ReadingsIssue::ALL {
            let json = serde_json::to_string(&issue).unwrap();
            assert_eq!(
                load(&format!(r#"{{"issues": [{json}]}}"#)).unwrap(),
                [issue]
            );
        }
    }
}
