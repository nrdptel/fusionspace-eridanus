//! The apogee's 50% and 90% ranges, from the flight flown a thousand times more with its inputs
//! scattered. Beside them goes how many real flights such ranges held ([how they were
//! counted][adr-386], [where they show][adr-387]).
//!
//! `hpr sim` prints them under the apogee and the app shows them beside it, from here, so the two
//! can't disagree. Each scattered flight goes only as far as its apogee
//! ([`MonteCarlo::sample_apogee_m`]). They come one at a time ([`ScatteredFlights::apogee_m`]), so
//! a caller spreads them over the threads it has, shows its progress or stops early.
//! [`ApogeeRanges::of`] then reads the ranges off the heights.
//!
//! > **How far to trust it.** A "90% range" here is the middle nine tenths of the scattered
//! > flights, not of real ones. Of 60 logged flights, 50 had their logged apogee inside such a
//! > range and 18 inside the 50% one ([`LOGS_HELD`], from
//! > `validation/reports/apogee-ranges.json`). Show the count beside the range, always.
//!
//! A scattered flight that reaches no apogee widens a range and never narrows it: it counts beyond
//! both ends of each. Where an edge would fall on such a flight, neither range is given. A range a
//! flier plans by must not look tighter than the flights allow.
//!
//! [adr-386]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0386-m2-8-in-two-the-ranges-coverage-measured-first.md
//! [adr-387]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0387-the-apogees-ranges-on-the-readout-and-the-plot.md

use hpr_analysis::AnalysisError;
use hpr_analysis::montecarlo::{DESIGN_FILE_SAMPLES, Dispersion, MonteCarlo};
use hpr_analysis::statistics::Distribution;
use hpr_sim::EnvelopeFlag;
use schemars::JsonSchema;
use serde::Serialize;

use crate::flight::{Flight, FlightBuilder};

/// The logged flights the ranges were counted against: those the collection's report compares.
pub const LOGS: usize = 60;

/// Each range's level and, of [`LOGS`] logged flights, how many had their logged apogee inside
/// their run's range at that level.
pub const LOGS_HELD: [(f64, usize); 2] = [(0.5, 18), (0.9, 50)];

/// The run's seed: `hpr mc`'s default, so that `hpr mc --runs 1000` with the design file's six
/// standard deviations flies the same flights, on to the ground.
pub const SEED: u64 = 0;

/// The most integrator steps, tried or taken, a scattered flight may use before it stops, counted
/// as one that reached no apogee: 50,000. A flight alone may use [`hpr_sim::FlightSettings`]'s
/// million, and a weather profile whose numbers no air has can make it: 1,000 such flights would
/// hold a caller for minutes. Where the flight itself needs more, none is flown
/// ([`past_step_limit`]).
pub const STEP_LIMIT: u64 = 50_000;

/// The most a scattered flight's steps, times its parts and motors, may come to, as each step works
/// out every part's drag and lift and every motor's thrust and mass: 1,000,000. It holds a design to
/// fewer steps than [`STEP_LIMIT`] from 21 parts and motors on.
pub const PART_STEP_LIMIT: u64 = 1_000_000;

/// The most parts and motors a design may fly and have its scattered flights flown: 256. A climb of
/// few steps is stopped by no [`PART_STEP_LIMIT`], and 1,000 of them still take time by the part. A
/// part in a pod set or a clustered tube counts once for each copy.
/// The largest `.ork` design at hand counts 72.
pub const MAX_PARTS_AND_MOTORS: usize = 256;

/// The steps a scattered flight of a design of `parts` parts and motors may use.
#[must_use]
pub fn step_limit(parts: usize) -> u64 {
    // Cast: at most [`MAX_PARTS_AND_MOTORS`].
    STEP_LIMIT.min(PART_STEP_LIMIT / (parts as u64).max(1))
}

/// The same flight with its inputs scattered, ready to fly: [`Self::RUNS`] flights on the spreads
/// of a rocket known only by its design file ([`Dispersion::design_file`]).
#[derive(Debug, Clone)]
pub struct ScatteredFlights(MonteCarlo);

impl ScatteredFlights {
    /// How many flights a range is read from: the size of the runs counted against logged flights.
    pub const RUNS: u64 = DESIGN_FILE_SAMPLES;

    /// The scattered flights of the flight `builder` flies.
    ///
    /// # Errors
    ///
    /// Why they can't be set up, in words to show in place of the ranges.
    pub fn of(builder: &FlightBuilder<'_>) -> Result<Self, String> {
        let run = set_up(builder)?;
        match past_step_limit(&run) {
            Some(why) => Err(why),
            None => Ok(Self(run)),
        }
    }

    /// The apogee of flight `index`, from 0 to [`Self::RUNS`] less 1, m above the ground: `None`
    /// for one that failed or reached none. The same `index` gives the same height, in any order
    /// and on any thread.
    #[must_use]
    pub fn apogee_m(&self, index: u64) -> Option<f64> {
        self.0.sample_apogee_m(SEED, index)
    }
}

/// The run of scattered flights of the flight `builder` flies, on the design-file spreads, each held
/// to [`step_limit`]'s steps. [`ScatteredFlights::of`] also asks whether any can reach its apogee in
/// those ([`past_step_limit`]).
///
/// # Errors
///
/// Why it can't be set up, in words: the inputs can't be scattered, or the design flies more than
/// [`MAX_PARTS_AND_MOTORS`].
pub fn set_up(builder: &FlightBuilder<'_>) -> Result<MonteCarlo, String> {
    // The nominal flight flew, so its inputs build; a refusal here is said, not hidden.
    let mut inputs = builder
        .inputs()
        .map_err(|error| format!("the scattered flights couldn't be set up ({error})"))?;
    let not_laid_out = |error| format!("the scattered flights couldn't be set up ({error})");
    let layout = inputs.rocket.layout().map_err(not_laid_out)?;
    let configurations = &inputs.rocket.configurations;
    let flown = configurations
        .iter()
        .find(|configuration| configuration.id == inputs.configuration_id);
    let motors = match flown {
        Some(configuration) => layout
            .place_motors(configuration)
            .map_err(not_laid_out)?
            .len(),
        None => 0,
    };
    let parts = motors
        + layout
            .components
            .iter()
            .map(|component| component.copies.len())
            .sum::<usize>();
    if parts > MAX_PARTS_AND_MOTORS {
        return Err(format!(
            "the design flies {parts} parts and motors, counting those in a pod set or a \
             clustered tube once for each copy, and past {MAX_PARTS_AND_MOTORS} the 1,000 \
             scattered flights could take many minutes, so they weren't flown"
        ));
    }
    let limit = step_limit(parts);
    inputs.settings.step_limit = inputs.settings.step_limit.min(limit);
    MonteCarlo::new(inputs, Dispersion::design_file()).map_err(|error| not_set_up(&error))
}

/// Why the scattered flights aren't flown, when the flight they scatter, which reached its apogee
/// with a million steps to use, doesn't reach it within theirs ([`step_limit`]): they wouldn't
/// either, and 1,000 flights stopped there would give no range after all their steps.
#[must_use]
pub fn past_step_limit(monte_carlo: &MonteCarlo) -> Option<String> {
    let nominal = monte_carlo.nominal();
    if !matches!(nominal.apogee_height_m(), Ok(None)) {
        return None;
    }
    Some(format!(
        "the flight takes over {} integrator steps to its apogee, so 1,000 scattered ones weren't \
         flown; look for a wrong number in the design or \
         the weather profile, or a thrust curve of thousands of points",
        nominal.settings.step_limit
    ))
}

/// Why a run of scattered flights wasn't set up, in words.
#[must_use]
pub fn not_set_up(error: &AnalysisError) -> String {
    match error {
        AnalysisError::Unsupported(_) => "this motor's propellant model can't have its impulse \
                                          scaled, so its impulse and burn time can't be scattered"
            .to_owned(),
        error => format!("the scattered flights couldn't be set up ({error})"),
    }
}

/// Why `flight`'s apogee gets no ranges, in words: it reached none, or the apogee is itself no
/// prediction, the rocket being unstable under power. `None` where it can have them.
#[must_use]
pub fn not_for(flight: &Flight) -> Option<&'static str> {
    if flight.summary().apogee.is_none() {
        return Some(NO_APOGEE);
    }
    unstable(flight).then_some(UNSTABLE)
}

/// What stands in the ranges' place for a flight with no apogee.
pub const NO_APOGEE: &str = "the flight reached no apogee";

/// What stands in the ranges' place for a rocket unstable under power.
pub const UNSTABLE: &str = "the apogee is not a prediction, so a range of it would be none either";

/// Whether the rocket is unstable under power, by its static margin or, where it has none, by its
/// pitching moment. Its apogee is then not a prediction, and is never shown as one.
#[must_use]
pub fn unstable(flight: &Flight) -> bool {
    flight.envelope_flags().iter().any(|flag| {
        matches!(
            flag,
            EnvelopeFlag::UnstableUnderPower { .. } | EnvelopeFlag::UnstableWithoutMargin { .. }
        )
    })
}

/// One range of the apogee over the scattered flights, with the count of logged flights such a
/// range held.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, JsonSchema)]
pub struct ApogeeRange {
    /// The least share of the scattered flights inside: 0.5 or 0.9. The share of real flights is
    /// `logs_held` of `logs`.
    pub level: f64,
    /// The low edge, m above the site.
    pub low_m: f64,
    /// The high edge, m above the site.
    pub high_m: f64,
    /// Of `logs` logged flights, how many had their logged apogee inside such a range.
    pub logs_held: usize,
    /// The logged flights the count is over.
    pub logs: usize,
}

/// The apogee's ranges, or why there are none.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct ApogeeRanges {
    /// The scattered flights flown or tried.
    pub runs: u64,
    /// Of those, the ones that failed or reached no apogee.
    pub without_apogee: u64,
    /// The median apogee of the flights that reached one, m above the site.
    pub median_m: Option<f64>,
    /// The 50% range, then the 90% range, or neither.
    pub ranges: Vec<ApogeeRange>,
    /// Why neither range is given, where neither is.
    pub not_given: Option<String>,
    /// The known issues the ranges and the counts beside them meet; none where no range is given.
    pub issues: Vec<RangeCaution>,
}

/// A known issue the ranges meet, in words to show beside them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct RangeCaution {
    /// The issue's number on GitHub.
    pub issue: u32,
    /// What it means for the ranges, starting `issue #<number>: `.
    pub message: String,
}

impl ApogeeRanges {
    /// The ranges over a run's apogees, each flight's height above the ground, m, or `None`.
    #[must_use]
    pub fn of(heights_m: &[Option<f64>]) -> Self {
        match distribution(heights_m) {
            Ok(apogees) => Self::over(&apogees),
            Err(error) => Self {
                // A cast: a count of flights, far below 2⁶⁴.
                runs: heights_m.len() as u64,
                without_apogee: heights_m.iter().filter(|height| height.is_none()).count() as u64,
                median_m: None,
                ranges: Vec::new(),
                not_given: Some(format!(
                    "the scattered flights' apogees can't be ranked ({error})"
                )),
                issues: Vec::new(),
            },
        }
    }

    /// The ranges of a run's `apogees`, m above the site, a flight with no apogee counted as tried
    /// with no value. Each end of a range is as far out as the flights with no apogee could have
    /// put it ([`Distribution::widest_range`]).
    #[must_use]
    pub fn over(apogees: &Distribution) -> Self {
        let ranges: Vec<ApogeeRange> = LOGS_HELD
            .iter()
            .filter_map(|&(level, logs_held)| {
                // The levels are inside (0, 1), so a refusal can't come; no range is `None` either
                // way.
                let (low_m, high_m) = apogees.widest_range(level).ok().flatten()?;
                Some(ApogeeRange {
                    level,
                    low_m,
                    high_m,
                    logs_held,
                    logs: LOGS,
                })
            })
            .collect();
        // Casts: counts of flights, far below 2⁶⁴.
        let without_apogee = apogees.missing() as u64;
        let runs = apogees.attempted() as u64;
        // Both ranges or neither: a 50% range alone would read as the whole answer.
        let whole = ranges.len() == LOGS_HELD.len();
        let ranges = if whole { ranges } else { Vec::new() };
        Self {
            runs,
            without_apogee,
            // The probability is inside [0, 1], so a refusal can't come.
            median_m: apogees.quantile(0.5).ok().flatten(),
            not_given: (!whole).then(|| too_many(&without_apogee.to_string(), &runs.to_string())),
            issues: if whole {
                RangesIssue::ALL.iter().map(|&issue| issue.into()).collect()
            } else {
                Vec::new()
            },
            ranges,
        }
    }
}

/// The distribution of a run's apogees, each flight's height in m or `None`. A flight that
/// failed, reached no apogee, or gave one that isn't a finite number has no height to place in a
/// range: it is counted as tried, with no value.
///
/// # Errors
///
/// [`AnalysisError`] for a run of no flights.
pub fn distribution(heights_m: &[Option<f64>]) -> Result<Distribution, AnalysisError> {
    let finite = heights_m
        .iter()
        .flatten()
        .copied()
        .filter(|height_m| height_m.is_finite())
        .collect();
    Distribution::new(finite, heights_m.len())
}

/// Why neither range is given when too many scattered flights reached no apogee: an edge of a
/// range falls on one of them. The counts come as the place shows them, plain or with their digits
/// grouped.
#[must_use]
pub fn too_many(without_apogee: &str, runs: &str) -> String {
    format!(
        "{without_apogee} of the {runs} scattered flights reached no apogee, too many to bound \
         both ranges"
    )
}

/// A known issue the apogee's ranges, or the counts of logged flights beside them, meet. Each
/// holds wherever a range is given, since each bears on every run of the design-file spreads
/// and on the one count of logged flights: [`ApogeeRanges::issues`] holds all three beside
/// the ranges, and none where no range is given.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RangesIssue {
    /// [#1814](https://github.com/nrdptel/fusionspace-eridanus/issues/1814): the counts of
    /// logged flights a range held ([`LOGS_HELD`]) and the two-sided 95% Clopper–Pearson bounds
    /// on them in `validation/reports/apogee-ranges.md` are exact only for independent flights
    /// with one common share. Flights of one design or one owner share its errors
    /// ([the held-out flights' record][adr-332] says the same), so the share a range holds is known less
    /// closely than the count reads: the bounds are too narrow, the flattering side. The issue's exact binomial sums: the 90% range's 50 of 60
    /// has bounds of 71.47% to 91.71%, which widen to 65.2% to 94.4% at 30 independent flights.
    ///
    /// [adr-332]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0332-m2-7-in-two-the-halves-and-the-fits-guard-then-predictions-first.md
    CountsTakeFlightsAsIndependent,
    /// [#1815](https://github.com/nrdptel/fusionspace-eridanus/issues/1815): the burn time is
    /// scattered at 9.2% (`Dispersion::design_file`), one test's spread about its motor's mean.
    /// By [the model of a flown motor against its file][adr-376] a flown motor differs from its file by 9.2% (all stand
    /// error) to 9.2 × √2 = 13.0% (all motor to motor), and the impulse's spread is taken at its
    /// range's top, so this one is at the bottom: the ranges read narrow, the flattering side.
    /// The issue's point-mass check (H to M motors, burns of 1 to 4 s) puts the apogee's
    /// elasticity to burn time at a fixed impulse at about 0 to −0.19, largest for slow burns,
    /// so the ranges would widen only a little.
    ///
    /// [adr-376]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0376-m1-14b18-the-inputs-part-and-the-band.md
    BurnTimeSpreadAtItsLowEnd,
    /// [#1878](https://github.com/nrdptel/fusionspace-eridanus/issues/1878): the mass without
    /// motors is scattered at 10.75% (`Dispersion::design_file`), the first reading of
    /// `docs/research/as-built-mass-growth.md` over 24 rockets. Its re-check (#1876) gives 10.4%
    /// over 23, so on this count the ranges err a little wide, not narrow; the issue leaves which
    /// reading to draw open, and the median growth it also moves bears on the validation's
    /// report, not on these ranges.
    MassSpreadFromTheFirstReading,
}

impl RangesIssue {
    /// Every issue, in the order the readout gives them.
    pub const ALL: [Self; 3] = [
        Self::CountsTakeFlightsAsIndependent,
        Self::BurnTimeSpreadAtItsLowEnd,
        Self::MassSpreadFromTheFirstReading,
    ];

    /// The issue's number on GitHub.
    pub const fn number(self) -> u32 {
        match self {
            Self::CountsTakeFlightsAsIndependent => 1814,
            Self::BurnTimeSpreadAtItsLowEnd => 1815,
            Self::MassSpreadFromTheFirstReading => 1878,
        }
    }

    /// The warning's text, which names the issue first.
    pub const fn message(self) -> &'static str {
        match self {
            Self::CountsTakeFlightsAsIndependent => {
                "issue #1814: the counts of logged flights such a range held treat the 60 \
                 flights as independent, but flights of one design or one owner share their \
                 errors, so how often such a range holds is known less closely than the count \
                 reads. For the 90% range's 50 of 60, the 95% bounds of 71.47% to 91.71% widen \
                 to 65.2% to 94.4% if the flights count as 30 independent ones"
            }
            Self::BurnTimeSpreadAtItsLowEnd => {
                "issue #1815: the motors' burn time is scattered by 9.2%, the low end of the \
                 9.2% to 13.0% a flown motor's burn time can differ from its file's by, so the \
                 ranges may read a little narrow; the apogee moves little with burn time at a \
                 fixed impulse, so they would widen only a little"
            }
            Self::MassSpreadFromTheFirstReading => {
                "issue #1878: the mass without motors is scattered by 10.75%, the first reading \
                 of 24 rockets' design-file and as-built masses; a re-check of those pairs gives \
                 10.4% over 23, so on this count the ranges err a little wide, not narrow"
            }
        }
    }
}

impl From<RangesIssue> for RangeCaution {
    fn from(issue: RangesIssue) -> Self {
        Self {
            issue: issue.number(),
            message: issue.message().to_owned(),
        }
    }
}
