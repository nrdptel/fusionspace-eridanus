//! The known issues a log's readings meet: where a reading off the height track or the
//! accelerometer, its bound or its 90% interval is known to lean, or isn't checked
//! ([ADR-414][adr-414], [ADR-417][adr-417], [ADR-418][adr-418]).
//!
//! **What it is for.** A reading is a claim. Twelve open issues bear on the height track's,
//! five on the accelerometer's top acceleration and burnout, and five on the synthetic logs the
//! bounds and intervals were judged on. A flyer reading an apogee, a top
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

use serde::{Deserialize, Serialize};

use super::{Reading, Readings, Reason, Source, TRANSONIC_SPEED_M_S};
use crate::log::LogFormat;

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
/// | #761 | a charge's transient that climbs into the top no faster than a coast reads as the apogee, and no synthetic logger writes one | every apogee, and each rate of descent measured from it: the mean rate, the drogue's, and the main's where the descent reads as one canopy's |
/// | #773 | the pad's check budgets half the pad noise its rise allows | liftoff, the apogee's height, landing, the mean descent rate, the flight time and the main's opening height of a log that holds too little of its pad ([`Readings::pad_noise_half_budgeted`]) |
/// | #774 | the top speed's fit cuts a peak, so a top near the speed the readings withhold one from may have passed it | a top speed whose bound reaches [`TRANSONIC_SPEED_M_S`] |
/// | #774 | the apogee time's bound counts the noise once, where the other bounds count it at both ends | every apogee time, and the mean descent rate, whose bound carries it |
/// | #779 | the main's opening bound leaves out the time a canopy takes to fill | every main's opening |
/// | #787 | burnout's bound takes its averaged noise as each sample's own | burnout from the accelerometer, and its interval |
/// | #789 | a burn is told from a shock by how long it holds past 2 g, a line no flight with a truth checks | the top acceleration and burnout, with their intervals and lower ends, where the accelerometer's trace rises past 2 g again before apogee after its running mean has fallen through zero: more than one of its [`Accelerometer::spans`](super::Accelerometer::spans) |
/// | #805 | a drogue no faster than the walk's mark reads as one canopy, and the rate given is then the whole descent's | the main's rate of a descent read as one canopy's |
/// | #872 | the top speed's bound carries the port's error at a tunnel's coefficient, under what flight logs show | every top speed |
/// | #876 | the synthetic logs the bounds were tuned on and the intervals judged on start [`SYNTHETIC_PAD_S`] or more before liftoff, where real files start closer | a log that holds less than that before liftoff ([`Readings::pad_s`]): every reading but the canopies' rates, and their intervals |
/// | #958 | the synthetic barometers' noise isn't a real file's: a Blue Raven's two-row hold over white 25 Hz noise, a fast correlated term fitted to it drawn on every logger, and real charges' dips past the synthetic one in about a quarter of logs | every interval of a reading off a barometric track |
/// | #1052 | the seven height-track readings' intervals were checked on synthetic flights alone | the intervals of liftoff, the apogee's height and time, the top speed, landing, the flight time and the mean descent rate |
/// | #1056 | the apogee time's 90% interval leans by logger | every apogee time's interval |
/// | #1062 | liftoff's, landing's and the flight time's 90% intervals lean by logger | each of those intervals |
/// | #1070 | the top acceleration's 90% interval leans by logger, and burnout's interval and the two lower ends lean too | every interval and lower end of the top acceleration and burnout |
/// | #1103 | bad first samples can pass for the pad or the climb | every apogee's height, and liftoff, landing, the mean descent rate, the flight time and the main's opening height, which rest on the same pad, and the top speed, whose first fits hold a log's first samples where it starts at launch |
/// | #1281 | whether a barometer's top speed reads high for its port or low for its bay's lag isn't read on the logs | every top speed |
/// | #1299 | the synthetic Blue Raven writes its barometer at 500 Hz, a real one at 50 Hz, and the synthetic Eggtimer its descent at 20 Hz, a real one at 2 Hz by default | on a log that may be a Blue Raven's ([`Readings::log_format`], [`LogFormat::may_be_blue_raven`]), every interval off its barometric track; on an Eggtimer's, the intervals from the apogee down |
/// | #1301 | the barometer's gain in the bounds is a reading of one datasheet's band at 0 to 50 °C | every height, speed and rate whose bound takes the gain |
/// | #1829 | the top acceleration's scale term, a tenth of the reading, covers a part reading up to 9.1% low, not 10% | every top acceleration |
/// | #1936 | where liftoff is withheld, the one span past 2 g before apogee is taken as the burn, and on a log that starts in the coast it can be a shock | the top acceleration and burnout, with their intervals and lower ends, on a log with liftoff withheld and one [`Accelerometer::spans`](super::Accelerometer::spans) |
///
/// A condition a log can't show warns wherever it may hold, as the day's-air warnings do
/// ([`super::KnownAirIssue`]): no log shows that its top held no charge's transient, so #761
/// warns on every apogee, nor that its first samples are good, so #1103 does too.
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
    /// [#876](https://github.com/nrdptel/fusionspace-eridanus/issues/876): the log holds less
    /// before liftoff than any synthetic log does.
    ShorterPad,
    /// [#958](https://github.com/nrdptel/fusionspace-eridanus/issues/958): the synthetic
    /// barometers' noise isn't a real file's.
    BarometerNoiseShape,
    /// [#1052](https://github.com/nrdptel/fusionspace-eridanus/issues/1052): no real flight with
    /// an independent truth has checked the height track's intervals.
    NoIndependentTruth,
    /// [#1056](https://github.com/nrdptel/fusionspace-eridanus/issues/1056): the apogee time's
    /// interval leans by logger.
    ApogeeTimeByLogger,
    /// [#1062](https://github.com/nrdptel/fusionspace-eridanus/issues/1062): liftoff's,
    /// landing's and the flight time's intervals lean by logger.
    TimesByLogger,
    /// [#1070](https://github.com/nrdptel/fusionspace-eridanus/issues/1070): the top
    /// acceleration's interval leans by logger, and burnout's and the lower ends lean too.
    AccelerationByLogger,
    /// [#1103](https://github.com/nrdptel/fusionspace-eridanus/issues/1103): bad first samples
    /// that pass for the pad or the climb.
    FirstSamples,
    /// [#1281](https://github.com/nrdptel/fusionspace-eridanus/issues/1281): a barometer's top
    /// speed reads high for its port or low for its bay's lag, and which isn't read.
    PortOrLag,
    /// [#1299](https://github.com/nrdptel/fusionspace-eridanus/issues/1299): the synthetic Blue
    /// Raven's barometer and the synthetic Eggtimer's descent are written at rates the makers'
    /// documents don't give.
    SyntheticRates,
    /// [#1301](https://github.com/nrdptel/fusionspace-eridanus/issues/1301): the barometer's
    /// gain in the bounds is a reading of one datasheet's band.
    GainBand,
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

impl ReadingsIssue {
    /// The issue's number on GitHub. Two are [#774][i774]'s, each on its own condition.
    ///
    /// [i774]: https://github.com/nrdptel/fusionspace-eridanus/issues/774
    #[must_use]
    pub const fn number(self) -> u32 {
        match self {
            Self::OwnHeightColumn => 701,
            Self::SyntheticNoise => 725,
            Self::ChargeTransient => 761,
            Self::PadNoise => 773,
            Self::TopSpeedNearTheCut | Self::ApogeeTimeNoise => 774,
            Self::CanopyFilling => 779,
            Self::AveragedNoise => 787,
            Self::BurnOrShock => 789,
            Self::SlowDrogue => 805,
            Self::PortCoefficient => 872,
            Self::ShorterPad => 876,
            Self::BarometerNoiseShape => 958,
            Self::NoIndependentTruth => 1052,
            Self::ApogeeTimeByLogger => 1056,
            Self::TimesByLogger => 1062,
            Self::AccelerationByLogger => 1070,
            Self::FirstSamples => 1103,
            Self::PortOrLag => 1281,
            Self::SyntheticRates => 1299,
            Self::GainBand => 1301,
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
    /// on the log ([`Readings::meets`]). #761 bears on the main's rate only where the descent
    /// reads as one canopy's, the main's leg then being measured from the apogee.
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
            Self::ChargeTransient => &[
                Part::ApogeeHeight,
                Part::ApogeeHeightInterval,
                Part::ApogeeTime,
                Part::ApogeeTimeInterval,
                Part::DescentRate,
                Part::DrogueRate,
                Part::MainRate,
            ],
            Self::PadNoise => &[
                Part::Liftoff,
                Part::LiftoffInterval,
                Part::ApogeeHeight,
                Part::ApogeeHeightInterval,
                Part::Landing,
                Part::LandingInterval,
                Part::DescentRate,
                Part::FlightTime,
                Part::FlightTimeInterval,
                Part::MainOpening,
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
            Self::ShorterPad => &[
                Part::Liftoff,
                Part::LiftoffInterval,
                Part::ApogeeHeight,
                Part::ApogeeHeightInterval,
                Part::ApogeeTime,
                Part::ApogeeTimeInterval,
                Part::TopSpeed,
                Part::TopAcceleration,
                Part::TopAccelerationInterval,
                Part::TopAccelerationLowerEnd,
                Part::Burnout,
                Part::BurnoutInterval,
                Part::BurnoutLowerEnd,
                Part::Landing,
                Part::LandingInterval,
                Part::DescentRate,
                Part::FlightTime,
                Part::FlightTimeInterval,
                Part::MainOpening,
            ],
            // A reading's own source decides; the accelerometer's top never comes off a barometer.
            Self::BarometerNoiseShape | Self::SyntheticRates => &[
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
            Self::FirstSamples => &[
                Part::Liftoff,
                Part::LiftoffInterval,
                Part::ApogeeHeight,
                Part::ApogeeHeightInterval,
                Part::TopSpeed,
                Part::Landing,
                Part::LandingInterval,
                Part::DescentRate,
                Part::FlightTime,
                Part::FlightTimeInterval,
                Part::MainOpening,
            ],
            Self::GainBand => &[
                Part::ApogeeHeight,
                Part::ApogeeHeightInterval,
                Part::TopSpeed,
                Part::DescentRate,
                Part::DrogueRate,
                Part::MainRate,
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
            Self::ChargeTransient => {
                "issue #761: a charge's pressure transient that climbs into the track's top no \
                 faster than a coast can reads as the apogee, however high it stands; no \
                 synthetic logger writes one, so the apogee's height, its time, their bounds and \
                 the rates of descent measured from the apogee were never held against one"
            }
            Self::PadNoise => {
                "issue #773: the log holds less of the pad than rules out a climb already under \
                 way, and the check that bounds how far up the rocket then was budgets half the \
                 pad noise its rise allows (on a zero only a mapping's or a header's word \
                 vouches for, none of the first sample's); a pad that drifts within that noise \
                 can read liftoff outside its bound, as a synthetic climb showed, and the \
                 readings that carry the same pad error, the apogee's height, landing, the mean \
                 descent rate, the flight time and the main's opening height, were never \
                 checked against it"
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
            Self::ShorterPad => {
                "issue #876: the log holds less than 2 s before liftoff, or no liftoff was read to \
                 tell, and every synthetic log the bounds were tuned on and the intervals judged \
                 on starts 2 to 10 s before it; a shorter pad gives a poorer zero and a \
                 different start to the climb, so these bounds and intervals were never held to \
                 a log cut this close to launch"
            }
            Self::BarometerNoiseShape => {
                "issue #958: the synthetic barometers the intervals were judged on draw a noise \
                 unlike real files'. A real Blue Raven holds each value for two rows over white \
                 noise at 25 Hz, the fast correlated term fitted to it is drawn on every \
                 synthetic logger, and about a quarter of real logs dip deeper at a charge than \
                 the synthetic pulse; how that moves the intervals of readings off a barometer \
                 isn't measured"
            }
            Self::NoIndependentTruth => {
                "issue #1052: the 90% intervals of liftoff, the apogee's height and time, the top \
                 speed, landing, the flight time and the mean descent rate were fitted and \
                 checked on synthetic flights alone; no real flight with a truth taken apart \
                 from its log, such as a second logger's or a ground tracker's record, has \
                 checked them, and a real logger's port, noise or day's air may make them miss \
                 more often than they say"
            }
            Self::ApogeeTimeByLogger => {
                "issue #1056: the apogee time's 90% interval is fitted over the synthetic \
                 loggers together and leans by logger; on the synthetic AltOS logs, whose \
                 sample rate drops at apogee, the truth lay later than the interval more often \
                 than 1 time in 20, and on another synthetic logger's earlier, so the interval \
                 may hold less than it says"
            }
            Self::TimesByLogger => {
                "issue #1062: the 90% intervals of liftoff, landing and the flight time are \
                 fitted over the synthetic loggers together and lean by logger; a logger's \
                 sample rate and step move each reading in ways one share of its bound doesn't \
                 follow, so on some loggers an interval holds less than it says"
            }
            Self::AccelerationByLogger => {
                "issue #1070: the top acceleration's 90% interval is fitted over the two \
                 synthetic loggers with an accelerometer together and leans by logger; on the \
                 synthetic AltOS logs the truth lay above it more often than 1 time in 10, the \
                 flattering side for a load, and on the 500 Hz inertial logs never outside it. \
                 Burnout's interval, a clipped top's lower end and a burnout floor's lower end \
                 lean too, so on some loggers or designs each holds less than it says"
            }
            Self::FirstSamples => {
                "issue #1103: one or two bad samples at a log's start can pass for the pad or \
                 for the climb, and no log shows that its first samples are good; on invented \
                 flights, high ones the climb reaches read the apogee low and landing early, \
                 each by more than its bound, and low ones read the apogee high and, at 10 \
                 samples a second, the top speed high by more than its bound. Liftoff, the \
                 flight time, the mean descent rate and the main's opening height rest on the \
                 same pad and landing. No sample log is known to hold such samples"
            }
            Self::PortOrLag => {
                "issue #1281: a barometer's port error reads the top speed high and a vented \
                 bay's lag reads it low, and which of the two a log's climb shows hasn't been \
                 read on the logs that read low in the climb; which way this top speed leans \
                 isn't known"
            }
            Self::SyntheticRates => {
                "issue #1299: the synthetic flights the intervals were judged on write a Blue \
                 Raven's barometer at 500 Hz, where a real one logs it at 50 Hz, and an \
                 Eggtimer's descent at 20 Hz, where a real one logs 2 Hz after nose-over by \
                 default; if this log is of either family, an interval was judged on samples up \
                 to ten times as dense as its file's, and how that moves it isn't measured"
            }
            Self::GainBand => {
                "issue #1301: the bounds take the barometer's gain error as 0.25% of the \
                 pressure's change from the pad, a reading of the MS5607 datasheet's band for a \
                 sensor at 0 to 50 °C that the sheet doesn't state as a gain; for a colder or \
                 hotter sensor the sheet's band is wider than the bounds take, so the heights', \
                 the top speed's and the descent rates' bounds may be too narrow"
            }
            Self::ScaleShare => {
                "issue #1829: the top acceleration's bound takes the accelerometer's scale \
                 error as a tenth of the reading, the ADXL375's ±10% sensitivity, but that 10% is \
                 a share of the truth: a part 10% low errs by 0.111 of its reading, so the term \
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

/// The least time a synthetic log holds before liftoff, s: each draws its pad from 2 to 10 s
/// (`hpr_forensics::synthetic::logger`'s draw, which takes its lower end from here; the
/// synthetic-flights page, *The clock*). Those are the flights the readings' bounds were tuned on
/// and their intervals judged on. A log that holds less warns of [`ReadingsIssue::ShorterPad`]
/// (#876).
pub const SYNTHETIC_PAD_S: f64 = 2.0;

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

/// The intervals an Eggtimer's slower descent bears on ([`ReadingsIssue::SyntheticRates`]):
/// those of the apogee, which the descent's first samples place, and of every reading after it.
const FROM_APOGEE_DOWN: &[Part] = &[
    Part::ApogeeHeightInterval,
    Part::ApogeeTimeInterval,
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
            ReadingsIssue::PadNoise => self.pad_noise_half_budgeted,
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
            // A main read with no opening is the whole descent's leg, from the apogee's sample.
            ReadingsIssue::ChargeTransient => {
                part != Part::MainRate
                    || self
                        .main_descent
                        .value()
                        .is_some_and(|main| main.opening.is_none())
            }
            ReadingsIssue::SyntheticNoise | ReadingsIssue::NoIndependentTruth => {
                self.interval_stated(part)
            }
            // Written so that a pad that isn't a number, or none read, counts as short.
            ReadingsIssue::ShorterPad => !matches!(
                self.pad_s.and_then(|pad| pad.partial_cmp(&SYNTHETIC_PAD_S)),
                Some(std::cmp::Ordering::Greater | std::cmp::Ordering::Equal)
            ),
            ReadingsIssue::BarometerNoiseShape => {
                self.interval_stated(part)
                    && self.part_source(part).is_some_and(Source::is_barometric)
            }
            // A format that can't show its logger, or a record written before the format was
            // kept, may be either family's, so it warns as both.
            ReadingsIssue::SyntheticRates => {
                self.interval_stated(part)
                    && self.part_source(part).is_some_and(Source::is_barometric)
                    && (LogFormat::may_be_blue_raven(self.log_format)
                        || (LogFormat::may_be_eggtimer(self.log_format)
                            && FROM_APOGEE_DOWN.contains(&part)))
            }
            ReadingsIssue::ApogeeTimeNoise
            | ReadingsIssue::FirstSamples
            | ReadingsIssue::CanopyFilling
            | ReadingsIssue::PortCoefficient
            | ReadingsIssue::ApogeeTimeByLogger
            | ReadingsIssue::TimesByLogger
            | ReadingsIssue::AccelerationByLogger
            | ReadingsIssue::PortOrLag
            | ReadingsIssue::GainBand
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
        AccelerationByLogger, ApogeeTimeByLogger, ApogeeTimeNoise, AveragedNoise,
        BarometerNoiseShape, BurnOrShock, CanopyFilling, ChargeTransient, CoastStart, FirstSamples,
        GainBand, NoIndependentTruth, OwnHeightColumn, PadNoise, PortCoefficient, PortOrLag,
        ScaleShare, ShorterPad, SlowDrogue, SyntheticNoise, SyntheticRates, TimesByLogger,
        TopSpeedNearTheCut,
    };

    /// A whole flight under two canopies off a 5 s pad, longer than any synthetic log's least,
    /// at 20 samples a second: every issue whose condition no log can show, those of its
    /// barometric track, and none of those a log can show it is clear of. With no
    /// accelerometer, burnout is the speed's peak, a floor with a lower end, which #725 and #1070
    /// bear on.
    #[test]
    fn a_plain_flight_warns_of_what_no_log_can_show_and_nothing_else() {
        let read = read(&log(0.05, 120.0, flight(5.0, 4.0, 25.0, 150.0, 6.0)));
        assert!(read.main_descent.value().unwrap().opening.is_some());
        assert!(read.pad_s.unwrap() >= SYNTHETIC_PAD_S, "{:?}", read.pad_s);
        assert_eq!(
            read.issues(),
            [
                OwnHeightColumn,
                SyntheticNoise,
                ChargeTransient,
                ApogeeTimeNoise,
                CanopyFilling,
                PortCoefficient,
                BarometerNoiseShape,
                NoIndependentTruth,
                ApogeeTimeByLogger,
                TimesByLogger,
                AccelerationByLogger,
                FirstSamples,
                PortOrLag,
                GainBand,
            ]
        );
        assert!(!read.pad_noise_half_budgeted);
        assert!(read.accelerometer.is_none());
        assert_eq!(read.burnout.value().unwrap().source, Source::Barometer);
        // Each on the parts it bears on, all read here: but the main's leg starts at its
        // opening, not at the apogee a charge's transient would move, and with no
        // accelerometer the only interval or lower end of the top acceleration and burnout is
        // the burnout floor's lower end.
        for issue in read.issues() {
            let mut parts = issue.parts().to_vec();
            if issue == ChargeTransient {
                parts.retain(|part| *part != Part::MainRate);
            }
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
            PadNoise,
            TopSpeedNearTheCut,
            AveragedNoise,
            BurnOrShock,
            SlowDrogue,
            ShorterPad,
            SyntheticRates,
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
        // #761: the drogue's leg is measured from the apogee, the main's from its opening.
        assert!(two.meets(ChargeTransient, Part::DrogueRate));
        assert!(two.meets(ChargeTransient, Part::DescentRate));
        assert!(!two.meets(ChargeTransient, Part::MainRate));

        // A drogue at 9 m/s over a main at 6 m/s, the issue's own case.
        let one = read(&log(0.05, 120.0, flight(2.0, 4.0, 9.0, 150.0, 6.0)));
        assert_eq!(one.drogue_descent.reason(), Some(Reason::OneCanopy));
        assert!(one.main_descent.value().unwrap().opening.is_none());
        assert_eq!(one.parts_meeting(SlowDrogue), [Part::MainRate]);
        // The whole descent's leg is measured from the apogee.
        assert!(one.meets(ChargeTransient, Part::MainRate));
        assert!(!one.meets(ChargeTransient, Part::DrogueRate));
        assert!(!one.issues().contains(&CanopyFilling));
        assert!(!one.meets(OwnHeightColumn, Part::MainOpening));
        assert!(!one.meets(OwnHeightColumn, Part::DrogueRate));
        assert!(!one.meets(GainBand, Part::DrogueRate));
    }

    /// #1103 warns on every apogee, at any sample rate: no log shows that its first samples are
    /// good. A track too slow for the top speed's fit has no top speed to warn of.
    #[test]
    fn every_apogee_warns_of_bad_first_samples() {
        let climb = flight(2.0, 4.0, 25.0, 150.0, 6.0);
        for dt in [0.01, 0.05, 0.1, 0.2, 0.4] {
            let read = read(&log(dt, 120.0, &climb));
            assert!(read.apogee.value().is_some(), "{dt}");
            assert!(read.meets(FirstSamples, Part::ApogeeHeight), "{dt}");
        }
        let whole = read(&two_canopies());
        assert_eq!(whole.parts_meeting(FirstSamples), FirstSamples.parts());
        let five = read(&log(0.2, 120.0, &climb));
        assert!(five.max_speed.value().is_none());
        for issue in [PortCoefficient, PortOrLag, TopSpeedNearTheCut] {
            assert!(!five.issues().contains(&issue), "{issue:?}");
        }
    }

    /// A flight written from launch at 20 samples a second, with noise uniform in ±0.5 m the
    /// same every run, every `every`th sample of it: `boost` m/s² for `burn` s, a coast without
    /// drag, a fall to 15 m/s and down at that. With it, the true apogee's height, and the true
    /// times of liftoff and landing on its clock.
    fn from_launch(boost: f64, burn: f64, every: usize) -> (FlightLog, f64, f64, f64) {
        const LIFTOFF_S: f64 = 5.0;
        const DOWN_M_S: f64 = 15.0;
        let burnt_m_s = boost * burn;
        let top_m = 0.5 * boost * burn * burn + burnt_m_s * burnt_m_s / (2.0 * G);
        let apogee_s = LIFTOFF_S + burn + burnt_m_s / G;
        let fall_s = DOWN_M_S / G;
        let landing_s = apogee_s + fall_s + (top_m - 0.5 * G * fall_s * fall_s) / DOWN_M_S;
        let truth = |t: f64| {
            if t <= LIFTOFF_S {
                0.0
            } else if t <= LIFTOFF_S + burn {
                0.5 * boost * (t - LIFTOFF_S).powi(2)
            } else if t <= apogee_s {
                let c = t - LIFTOFF_S - burn;
                0.5 * boost * burn * burn + burnt_m_s * c - 0.5 * G * c * c
            } else if t - apogee_s < fall_s {
                top_m - 0.5 * G * (t - apogee_s).powi(2)
            } else {
                (top_m - 0.5 * G * fall_s * fall_s - DOWN_M_S * (t - apogee_s - fall_s)).max(0.0)
            }
        };
        // The noise runs from the clock's zero, as on a logger that drops its pad's samples.
        let mut state: u64 = 7;
        let mut noise = move || {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            #[expect(clippy::cast_precision_loss, reason = "53 bits, exact in an f64")]
            let unit = (state >> 11) as f64 / (1_u64 << 53) as f64;
            unit - 0.5
        };
        let mut written = log(0.05, landing_s + 20.0, truth);
        for height in &mut written.altitude_m {
            *height += noise();
        }
        let first = written.time_s.partition_point(|t| *t < LIFTOFF_S);
        written.time_s = written.time_s[first..]
            .iter()
            .copied()
            .step_by(every)
            .collect();
        written.altitude_m = written.altitude_m[first..]
            .iter()
            .copied()
            .step_by(every)
            .collect();
        (written, top_m, LIFTOFF_S, landing_s)
    }

    /// The misreading #1103 describes, pinned so the warning's reach rests on a measurement, at a
    /// rate and on readings the issue's own cases don't list: on a log written
    /// from launch, a first pair of samples at a level the climb reaches reads as the pad. At 10
    /// samples a second a flight to 86 m then reads its apogee low by more than its bound, and
    /// at 2.5 a second a flight to 514 m reads landing early and the flight time short, each by
    /// more than its bound. The clean logs hold theirs. This pins the misreading, not
    /// what the readings should do: its fix turns these assertions over, and the test goes with
    /// the warning.
    #[test]
    fn bad_first_samples_read_as_the_pad_at_ten_samples_a_second_and_slower() {
        // 200 m/s² for 0.2 s at 10 samples a second, the first two samples at 16 m.
        let (clean, top_m, _, _) = from_launch(200.0, 0.2, 2);
        let held = read(&clean);
        let apogee = held.apogee.value().unwrap();
        assert!((apogee.height_m - top_m).abs() <= apogee.bound_m);
        let mut bad = clean;
        bad.altitude_m[0] = 16.0;
        bad.altitude_m[1] = 16.0;
        let low = read(&bad);
        let apogee = low.apogee.value().unwrap();
        let short_m = top_m - apogee.height_m;
        assert!(
            short_m > apogee.bound_m + 3.0,
            "{short_m} against {}",
            apogee.bound_m
        );
        assert!(low.meets(FirstSamples, Part::ApogeeHeight));

        // 196 m/s² for 0.5 s at 2.5 samples a second, the first two samples at 95 m.
        let (clean, top_m, liftoff_s, landing_s) = from_launch(196.0, 0.5, 8);
        let held = read(&clean);
        let landing = held.landing.value().unwrap();
        assert!((landing.time_s - landing_s).abs() <= landing.bound_s);
        let mut bad = clean;
        bad.altitude_m[0] = 95.0;
        bad.altitude_m[1] = 95.0;
        let low = read(&bad);
        let apogee = low.apogee.value().unwrap();
        assert!(top_m - apogee.height_m > apogee.bound_m + 30.0);
        let landing = low.landing.value().unwrap();
        let early_s = landing_s - landing.time_s;
        assert!(early_s > landing.bound_s + 2.0, "{early_s}");
        let flight_time = low.flight_time.value().unwrap();
        let short_s = landing_s - liftoff_s - flight_time.time_s;
        assert!(short_s > flight_time.bound_s + 2.0, "{short_s}");
        for part in [Part::Landing, Part::FlightTime, Part::Liftoff] {
            assert!(low.meets(FirstSamples, part), "{part:?}");
        }
        // This fall is at one rate, so a landing marked early leaves the mean descent rate in its
        // bound. A fall that slows near the ground isn't pinned, so the warning bears on it too.
        let rate = landing.mean_descent_rate_m_s;
        let true_rate = top_m / (landing_s - (liftoff_s + 0.5 + 196.0 * 0.5 / G));
        assert!((rate - true_rate).abs() <= landing.mean_descent_rate_bound_m_s);
        assert!(low.meets(FirstSamples, Part::DescentRate));
    }

    /// #1103 on the top speed, pinned so its reach there rests on a measurement: the top speed is
    /// the fastest of the climb's fits over 0.5 s, centered on its samples from liftoff on, and on
    /// a log written from launch the first of them hold its first samples. At 10 samples a second
    /// a flight that tops out at 40 m/s, its first two samples set to -20 m, reads its top speed
    /// high by more than its bound: those fits take the step up to the real track as speed. The
    /// clean log holds its bound. This pins the misreading, not what the readings should do: its
    /// fix turns these assertions over, and the test goes with the warning.
    #[test]
    fn bad_first_samples_read_the_top_speed_high_at_ten_samples_a_second() {
        // 200 m/s² for 0.2 s at 10 samples a second, the first two samples at -20 m.
        let (clean, _, _, _) = from_launch(200.0, 0.2, 2);
        let true_m_s = 200.0 * 0.2;
        let held = read(&clean);
        let top = held.max_speed.value().unwrap();
        assert!((top.speed_m_s - true_m_s).abs() <= top.bound_m_s);
        let mut bad = clean;
        bad.altitude_m[0] = -20.0;
        bad.altitude_m[1] = -20.0;
        let low = read(&bad);
        let top = low.max_speed.value().unwrap();
        let high_m_s = top.speed_m_s - true_m_s;
        assert!(
            high_m_s > top.bound_m_s,
            "{high_m_s} against {}",
            top.bound_m_s
        );
        assert!(low.meets(FirstSamples, Part::TopSpeed));
    }

    /// Each issue bears on its own reading and on the readings built from it, pinned whole: the
    /// mean descent rate's bound carries the apogee's bounds and the pad's error, a leg from the
    /// apogee is measured from its sample, a height above the pad stands on the pad, and a
    /// time's interval is a share of its bound.
    #[test]
    fn each_issue_bears_on_its_reading_and_on_those_built_from_it() {
        use Part::{
            ApogeeHeight, ApogeeHeightInterval, ApogeeTime, ApogeeTimeInterval, Burnout,
            BurnoutInterval, BurnoutLowerEnd, DescentRate, DrogueRate, FlightTime,
            FlightTimeInterval, Landing, LandingInterval, Liftoff, LiftoffInterval, MainOpening,
            MainRate, TopAcceleration, TopAccelerationInterval, TopAccelerationLowerEnd, TopSpeed,
        };
        let on: [(ReadingsIssue, &[Part]); 23] = [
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
            (
                ChargeTransient,
                &[
                    ApogeeHeight,
                    ApogeeHeightInterval,
                    ApogeeTime,
                    ApogeeTimeInterval,
                    DescentRate,
                    DrogueRate,
                    MainRate,
                ],
            ),
            (
                PadNoise,
                &[
                    Liftoff,
                    LiftoffInterval,
                    ApogeeHeight,
                    ApogeeHeightInterval,
                    Landing,
                    LandingInterval,
                    DescentRate,
                    FlightTime,
                    FlightTimeInterval,
                    MainOpening,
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
                ShorterPad,
                &[
                    Liftoff,
                    LiftoffInterval,
                    ApogeeHeight,
                    ApogeeHeightInterval,
                    ApogeeTime,
                    ApogeeTimeInterval,
                    TopSpeed,
                    TopAcceleration,
                    TopAccelerationInterval,
                    TopAccelerationLowerEnd,
                    Burnout,
                    BurnoutInterval,
                    BurnoutLowerEnd,
                    Landing,
                    LandingInterval,
                    DescentRate,
                    FlightTime,
                    FlightTimeInterval,
                    MainOpening,
                ],
            ),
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
            (
                FirstSamples,
                &[
                    Liftoff,
                    LiftoffInterval,
                    ApogeeHeight,
                    ApogeeHeightInterval,
                    TopSpeed,
                    Landing,
                    LandingInterval,
                    DescentRate,
                    FlightTime,
                    FlightTimeInterval,
                    MainOpening,
                ],
            ),
            (PortOrLag, &[TopSpeed]),
            (
                SyntheticRates,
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
                GainBand,
                &[
                    ApogeeHeight,
                    ApogeeHeightInterval,
                    TopSpeed,
                    DescentRate,
                    DrogueRate,
                    MainRate,
                ],
            ),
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
        // The time and its bound are still given, and the height's issues with them: on the
        // time alone, with no interval stated and no landing to take a rate to.
        assert_eq!(cut.parts_meeting(ApogeeTimeNoise), [Part::ApogeeTime]);
        assert_eq!(
            cut.parts_meeting(ChargeTransient),
            [Part::ApogeeHeight, Part::ApogeeTime]
        );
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
        // Its 2 s pad, read to the earliest liftoff its bound allows, is short of the synthetic
        // logs' least (#876).
        assert_eq!(
            read.issues_on(&shown),
            [
                OwnHeightColumn,
                ChargeTransient,
                ApogeeTimeNoise,
                ShorterPad,
                FirstSamples,
                GainBand
            ]
        );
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
                701, 725, 761, 773, 774, 774, 779, 787, 789, 805, 872, 876, 958, 1052, 1056, 1062,
                1070, 1103, 1281, 1299, 1301, 1829, 1936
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
        assert!(
            ShorterPad
                .message()
                .contains("less than 2 s before liftoff")
        );
        assert!(ShorterPad.message().contains("2 to 10 s before it"));
        assert!((SYNTHETIC_PAD_S - 2.0).abs() < f64::EPSILON);
        assert!(TopSpeedNearTheCut.message().contains("227.7 m/s"));
        assert!((TRANSONIC_SPEED_M_S - 227.7).abs() < 0.05);
        assert!(GainBand.message().contains("0.25%"));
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

    /// #876 from both sides of the synthetic logs' least pad, read to the earliest liftoff its
    /// bound allows: at the line nothing, under it every reading but the canopies' rates, and a
    /// pad that isn't a number or wasn't read warns.
    #[test]
    fn a_pad_shorter_than_any_synthetic_logs_warns() {
        let mut read = read(&log(0.05, 120.0, flight(5.0, 4.0, 25.0, 150.0, 6.0)));
        let met = |read: &Readings| read.parts_meeting(ShorterPad);
        read.pad_s = Some(SYNTHETIC_PAD_S);
        assert!(met(&read).is_empty());
        let mut parts = ShorterPad.parts().to_vec();
        // No accelerometer: burnout is the speed's peak, a floor with a lower end only.
        parts.retain(|part| {
            !matches!(
                part,
                Part::TopAcceleration
                    | Part::TopAccelerationInterval
                    | Part::TopAccelerationLowerEnd
                    | Part::BurnoutInterval
            )
        });
        for pad in [
            Some(SYNTHETIC_PAD_S - 0.01),
            Some(0.0),
            Some(f64::NAN),
            None,
        ] {
            read.pad_s = pad;
            assert_eq!(met(&read), parts, "{pad:?}");
        }
        assert!(!parts.contains(&Part::DrogueRate) && !parts.contains(&Part::MainRate));
    }

    /// The pad is read to the earliest liftoff its bound allows: a log cut at the synthetic
    /// logs' least before launch holds less by that reading, and warns.
    #[test]
    fn a_pad_at_the_synthetic_least_is_read_short_by_liftoffs_bound() {
        let read = read(&two_canopies());
        let liftoff = read.liftoff.value().unwrap();
        let pad = read.pad_s.unwrap();
        assert!(
            (pad - (liftoff.time_s - liftoff.bound_s)).abs() < 1e-12,
            "{pad}"
        );
        assert!(pad < SYNTHETIC_PAD_S, "{pad}");
        assert!(read.issues().contains(&ShorterPad));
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

    /// #1299 on a Blue Raven's every barometric interval, on an Eggtimer's from the apogee down,
    /// on a record that can't show its logger everywhere, and on another logger's nowhere.
    #[test]
    fn the_synthetic_rates_warn_on_the_families_they_misdraw() {
        let mut read = read(&log(0.05, 120.0, flight(5.0, 4.0, 25.0, 150.0, 6.0)));
        let all = read.parts_meeting(BarometerNoiseShape);
        assert!(all.contains(&Part::LiftoffInterval) && all.contains(&Part::TopSpeed));
        for (format, want) in [
            (Some(LogFormat::BlueRavenCsv), all.clone()),
            (None, all.clone()),
            (
                Some(LogFormat::EggtimerCsv),
                all.iter()
                    .copied()
                    .filter(|part| FROM_APOGEE_DOWN.contains(part))
                    .collect(),
            ),
            (
                Some(LogFormat::EggtimerText),
                all.iter()
                    .copied()
                    .filter(|part| FROM_APOGEE_DOWN.contains(part))
                    .collect(),
            ),
            (
                Some(LogFormat::EggtimerRtf),
                all.iter()
                    .copied()
                    .filter(|part| FROM_APOGEE_DOWN.contains(part))
                    .collect(),
            ),
            (Some(LogFormat::BlueRavenUsb), all.clone()),
            // A table read by its header can't show its logger: it may be a Blue Raven's.
            (Some(LogFormat::GenericTable), all.clone()),
            (Some(LogFormat::AltosCsv), Vec::new()),
            (Some(LogFormat::PerfectFlitePf2), Vec::new()),
        ] {
            read.log_format = format;
            assert_eq!(read.parts_meeting(SyntheticRates), want, "{format:?}");
        }
        let eggtimer: Vec<Part> = {
            read.log_format = Some(LogFormat::EggtimerCsv);
            read.parts_meeting(SyntheticRates)
        };
        assert!(!eggtimer.contains(&Part::LiftoffInterval) && !eggtimer.contains(&Part::TopSpeed));
        assert!(eggtimer.contains(&Part::ApogeeTimeInterval));
    }
}
