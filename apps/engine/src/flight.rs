//! A flight of an open design, and the ranges beside its apogee.

use hpr::Error;
use hpr::hpr_analysis::montecarlo::Climb;
use hpr::hpr_design::checks::{Severity, check};
use hpr::hpr_design::{ReferenceDiameter, Rocket};
use hpr::hpr_sim::metrics::{Peak, Stability};
use hpr::hpr_sim::{EnvelopeFlag, KnownIssue, SimError};
use hpr::notes::MID_LENGTH_NOTE;
use hpr::ranges::{ApogeeRanges, ScatteredFlights};
use hpr::request::{
    DesignInput, FlightReport, FlightRequest, GravityInput, RailInput, RequestError, SiteInput,
    WindInput,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::open::sentence;
use crate::stored::OwnLaunch;
use crate::{Design, Problem};

/// Where a flight starts from. Left alone it is `hpr sim`'s own launch, so the app and the command
/// line give one answer for one file.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Launch {
    /// The rail's length, m.
    pub rail_length_m: f64,
    /// The rail's angle above the horizon, degrees.
    pub inclination_deg: f64,
    /// Where the rail leans, degrees clockwise from true north.
    pub heading_deg: f64,
    /// The wind's speed, m/s, the same at every height.
    pub wind_speed_m_s: f64,
    /// Where the wind blows from, degrees clockwise from true north.
    pub wind_from_deg: f64,
    /// The site's latitude, degrees north.
    pub latitude_deg: f64,
    /// The site's longitude, degrees east.
    pub longitude_deg: f64,
    /// The site's height above sea level, m.
    pub elevation_m: f64,
}

impl Default for Launch {
    fn default() -> Self {
        Self {
            rail_length_m: 1.5,
            inclination_deg: 90.0,
            heading_deg: 0.0,
            wind_speed_m_s: 0.0,
            wind_from_deg: 0.0,
            latitude_deg: 0.0,
            longitude_deg: 0.0,
            elevation_m: 0.0,
        }
    }
}

/// A flown flight, as the app shows it.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct Flown {
    /// Where it started from.
    pub launch: Launch,
    /// What the file's own simulations start from instead, where that differs. The app gives it
    /// above the figures it changes.
    pub own_launch: Option<OwnLaunch>,
    /// What it did, and where its figures deserve less trust.
    pub report: FlightReport,
    /// Whether the apogee is a prediction at all. It isn't for a rocket unstable under power, and
    /// then the app shows no number in its place.
    pub predicts: bool,
    /// Why the apogee gets no ranges, where it gets none.
    pub no_ranges: Option<String>,
    /// Why the ranges may be too narrow for a rocket of several stages, or with motors in several
    /// mounts, as `hpr sim` says beside them ([`hpr::ranges::drawn_apart`]).
    pub ranges_apart: Option<String>,
    /// Why the speed off the rail is at most what the report gives, where the engine takes the
    /// rocket to leave the rail later than it does. The app shows it beside the speed: a number
    /// that errs on the side that flatters never stands without its limit.
    pub rail_speed_at_most: Option<String>,
    /// Why the margins on the pad, off the rail and in flight may read high, a reason each, from
    /// the report's own low ends and cautions. The app shows them beside the margins, for the same
    /// reason.
    pub margin_reads_high: Vec<String>,
    /// Whether the top speed came in a fall from apogee with nothing open yet, where the flight is
    /// no prediction. The app says so beside it, as `hpr sim` does.
    pub top_speed_in_fall: bool,
    /// What a caliber of the margins is, where it isn't the widest body's diameter. The app shows
    /// it beside the margin: a smaller one reads every margin larger.
    pub caliber: Option<Caliber>,
}

/// A diameter the margins are counted in that isn't the widest body's, which is the one a caliber
/// means in the published stability rules (`docs/stability-for-certification.md`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, JsonSchema)]
pub struct Caliber {
    /// Whether it is the first nose cone's base. If not, the file gives the diameter itself.
    pub nose_base: bool,
    /// The diameter, m.
    pub diameter_m: f64,
    /// The widest body part's, m.
    pub widest_body_diameter_m: f64,
}

impl Caliber {
    /// `rocket`'s, as `hpr sim` names it: `None` where it is the widest body's, to the tenth of a
    /// millimeter the app gives, or where the rocket has no widest body to compare it with.
    fn of(rocket: &Rocket) -> Option<Self> {
        let nose_base = match rocket.reference_diameter {
            ReferenceDiameter::Maximum {} => return None,
            ReferenceDiameter::NoseBase {} => true,
            // One added later is compared with the widest body too.
            _ => false,
        };
        let diameter_m = rocket.layout().ok()?.reference_diameter_m;
        let mut widest = rocket.clone();
        widest.reference_diameter = ReferenceDiameter::Maximum {};
        let widest_body_diameter_m = widest.layout().ok()?.reference_diameter_m;
        // A NaN diameter is named, so a broken one can't pass for the widest body's.
        if (1000.0 * (diameter_m - widest_body_diameter_m)).abs() < 0.05 {
            return None;
        }
        Some(Self {
            nose_base,
            diameter_m,
            widest_body_diameter_m,
        })
    }
}

/// Why `report`'s speed off the rail is an upper bound, from the known issues it met.
fn at_most(report: &FlightReport) -> Option<&'static str> {
    let met = Some(KnownIssue::NoRailGuides.number());
    let mut warnings = report.warnings.iter();
    warnings
        .any(|warning| warning.issue == met)
        .then_some("no rail button or launch lug given")
}

/// The low ends of the margins the app shows, and why they are lower, for a rocket with one fin set
/// behind another (#730): each margin counts every fin set as if it flew alone, so it reads high,
/// the side that flatters. `None` where every low end reads as its margin does, to the hundredth
/// shown, as where the sustainer's own margin is the least.
///
/// A low end that can't be given is said so. Where one is below zero, or can't be given, the rocket
/// may be unstable: that is said here too, as `hpr sim` does, unless the report already says the
/// rocket is unstable under power.
fn low_ends(report: &FlightReport) -> Option<String> {
    let summary = &report.summary;
    let at = |stability: &Option<Stability>| {
        let margin = stability.as_ref()?.static_margin;
        Some((margin.margin_cal?, margin.low_end?.margin_cal))
    };
    let least = summary.min_static_margin_cal;
    let least = least.and_then(|least| Some((least.value, least.low_end?.value)));
    let lower: Vec<(Option<f64>, &str)> = [
        (at(&summary.pad_stability), "on the pad"),
        (at(&summary.rail_exit_stability), "off the rail"),
        (least, "at its least in flight"),
    ]
    .into_iter()
    .filter_map(|(margin, place)| {
        let (margin_cal, low_cal) = margin?;
        let low_cal = low_cal.filter(|low| !low.is_nan()).map(hundredths_down);
        low_cal
            .is_none_or(|low| low < hundredths_down(margin_cal))
            .then_some((low_cal, place))
    })
    .collect();
    if lower.is_empty() {
        return None;
    }
    let given: Vec<String> = lower
        .iter()
        .map(|(low_cal, place)| match low_cal {
            Some(low) => format!("{low:.2} cal {place}"),
            None => format!("none can be given {place}"),
        })
        .collect();
    let flagged = summary.envelope_flags().iter().any(|flag| {
        matches!(
            flag,
            EnvelopeFlag::UnstableUnderPower { .. } | EnvelopeFlag::UnstableWithoutMargin { .. }
        )
    });
    let unstable = if flagged {
        ""
    } else if lower
        .iter()
        .any(|(low, _)| low.is_some_and(|low| low < 0.0))
    {
        ". Below zero, the rocket may be unstable, and its apogee is then not a prediction"
    } else if lower.iter().any(|(low, _)| low.is_none()) {
        ". Without one, the rocket may be unstable, and its apogee is then not a prediction"
    } else {
        ""
    };
    Some(format!(
        "Reads high: one fin set flies behind another, and each counts as if alone. Low end: \
         {}{unstable}",
        given.join(", ")
    ))
}

/// `value` rounded down to a hundredth, as the app's own margins and `hpr sim`'s are, so a margin
/// shown is never above the model's (#1223). A part in 10⁹ is let go, the noise of a stored value.
fn hundredths_down(value: f64) -> f64 {
    let scaled = value * 100.0;
    (scaled + scaled.abs() * 1e-9).floor() / 100.0
}

/// Why `report`'s margin on the pad may read high, from the report's own cautions.
///
/// - **A motor's center of mass taken at its middle** ([`MID_LENGTH_NOTE`]). The two figures are the
///   least and the most that note gives for the families that read high, central values and not
///   bounds. A full Cesaroni case reads a little low, and no motor under 54 mm has been sized
///   (`docs/physics/motor.md`, *Which way the mid-length center errs*).
/// - **A motor drawn past its mount's top, or into a block.** A real case stops further aft, and
///   the caution says how far.
fn reads_high(report: &FlightReport) -> Vec<&'static str> {
    let says = |said: fn(&str) -> bool| {
        let mut messages = report.warnings.iter().map(|warning| &*warning.message);
        messages.any(said)
    };
    [
        (
            says(|message| message == MID_LENGTH_NOTE),
            "May read high: on 54 to 98 mm motors a model puts most 0.01 to 0.30 cal high, and no \
             smaller motor has been sized",
        ),
        (
            says(|message| message.contains(MOTOR_FURTHER_AFT)),
            "Reads high if the motor stops further aft than it is drawn, as a caution below says",
        ),
    ]
    .into_iter()
    .filter_map(|(met, why)| met.then_some(why))
    .collect()
}

/// How the report ends its caution on a motor drawn past its mount's top or into a block.
const MOTOR_FURTHER_AFT: &str = "would make the real static margin lower than this report's";

/// Whether `peak` came after the apogee with no parachute open yet, as `hpr sim` marks it.
fn in_fall(report: &FlightReport, peak: Option<&Peak>) -> bool {
    let first = |kind: &str| {
        let of_kind = report.events.iter().filter(|event| event.kind == kind);
        of_kind.map(|event| event.time_s).reduce(f64::min)
    };
    peak.is_some_and(|peak| {
        first("apogee").is_some_and(|apogee_s| peak.time_s > apogee_s)
            && first("deployment").is_none_or(|opened_s| peak.time_s < opened_s)
    })
}

/// The flights an apogee's ranges are read from, to fly one at a time in any order.
#[derive(Debug, Clone)]
pub struct RangeRun(ScatteredFlights);

impl RangeRun {
    /// How many there are.
    pub const FLIGHTS: u64 = ScatteredFlights::RUNS;

    /// Flight `index` as far as its apogee, or `None` for one that failed.
    #[must_use]
    pub fn climb(&self, index: u64) -> Option<Climb> {
        self.0.climb(index)
    }

    /// The ranges over every flight's apogee, in the flights' order.
    #[must_use]
    pub fn ranges(climbs: &[Option<Climb>]) -> ApogeeRanges {
        ApogeeRanges::of(climbs)
    }
}

impl Design {
    /// Flies the configuration with the id `configuration` from `launch`.
    ///
    /// # Errors
    ///
    /// A [`Problem`] for a configuration the engine doesn't fly, with its reason.
    pub fn fly(&self, configuration: &str, launch: Launch) -> Result<Flown, Problem> {
        let flown = self
            .request(configuration, launch)
            .fly()
            .map_err(|error| self.not_flown(configuration, &self.why(configuration, &error)))?;
        Ok(Flown {
            launch,
            own_launch: OwnLaunch::of(&self.file().simulations, configuration, &launch),
            predicts: flown.no_ranges != Some(hpr::ranges::UNSTABLE),
            no_ranges: flown.no_ranges.map(str::to_owned),
            ranges_apart: self.drawn_apart(configuration),
            rail_speed_at_most: at_most(&flown.report).map(str::to_owned),
            margin_reads_high: low_ends(&flown.report)
                .into_iter()
                .chain(reads_high(&flown.report).into_iter().map(str::to_owned))
                .collect(),
            top_speed_in_fall: in_fall(&flown.report, flown.report.summary.max_speed_m_s.as_ref()),
            caliber: Caliber::of(&self.file().rocket),
            report: flown.report,
        })
    }

    /// The same flight with its inputs scattered, for the ranges beside the apogee. Only for a
    /// flight whose [`Flown::no_ranges`] is empty.
    ///
    /// # Errors
    ///
    /// Why there are no ranges, in words to show in their place.
    pub fn range_run(&self, configuration: &str, launch: Launch) -> Result<RangeRun, Problem> {
        self.request(configuration, launch)
            .scattered()
            .map(RangeRun)
            .map_err(|error| {
                Problem::new(
                    "No range for this apogee",
                    self.why(configuration, &error),
                    String::new(),
                )
            })
    }

    /// The note beside the ranges where stages or mounts are scattered on their own.
    fn drawn_apart(&self, configuration: &str) -> Option<String> {
        let rocket = &self.file().rocket;
        let mut flown = rocket.configurations.iter();
        let motors = flown.find(|each| each.id == configuration)?.motors.iter();
        hpr::ranges::drawn_apart(rocket.stages.len(), motors.map(|motor| &*motor.mount))
    }

    fn request(&self, configuration: &str, launch: Launch) -> FlightRequest {
        FlightRequest {
            design: DesignInput::Document(Box::new(self.file().clone())),
            configuration: Some(configuration.to_owned()),
            site: SiteInput {
                latitude_deg: launch.latitude_deg,
                longitude_deg: launch.longitude_deg,
                elevation_m: launch.elevation_m,
                gravity: GravityInput::default(),
            },
            // No wind is no wind, not a wind of 0 m/s with a caution about its profile.
            wind: (launch.wind_speed_m_s != 0.0).then_some(WindInput {
                speed_m_s: launch.wind_speed_m_s,
                from_deg: launch.wind_from_deg,
            }),
            rail: RailInput {
                length_m: launch.rail_length_m,
                inclination_deg: launch.inclination_deg,
                heading_deg: launch.heading_deg,
                tip_off: true,
            },
            parachutes: None,
            drag_table: None,
            record: None,
        }
    }

    /// Why the library refused `configuration`, in words. What its design checks found names each
    /// part and each configuration as the app's lists do, where the error itself gives an id.
    fn why(&self, configuration: &str, error: &RequestError) -> String {
        let findings = match error {
            RequestError::Flight(Error::DesignChecks(findings))
            | RequestError::Flight(Error::Sim(SimError::DesignChecks(findings))) => {
                findings.clone()
            }
            // The request makes these checks itself, and keeps only the words.
            RequestError::Refused(_) => {
                let mut rocket = self.file().rocket.clone();
                rocket
                    .configurations
                    .retain(|kept| kept.id == configuration);
                check(&rocket).unwrap_or_default()
            }
            _ => Vec::new(),
        };
        let parts = self.drawing(None).map(|drawing| drawing.parts);
        let name = |id: &str| {
            let choices = self.opened().choices.iter();
            let choice = choices.clone().find(|choice| choice.id == id);
            let part = parts.iter().flatten().find(|part| part.id == id);
            match (choice, part) {
                (Some(choice), _) => choice.label.clone(),
                (None, Some(part)) => part.name.clone(),
                (None, None) => id.to_owned(),
            }
        };
        let wrong: Vec<String> = findings
            .iter()
            .filter(|finding| finding.severity() == Severity::Error)
            .map(|finding| sentence(&finding.describe(&name)))
            .collect();
        if wrong.is_empty() {
            return sentence(&error.to_string());
        }
        wrong.join(". ")
    }

    fn not_flown(&self, configuration: &str, why: &str) -> Problem {
        let choices = &self.opened().choices;
        let label = choices
            .iter()
            .find(|choice| choice.id == configuration)
            .map_or(configuration, |choice| choice.label.as_str());
        // Another motor is offered only where there is one, and never as the sure way out: the
        // reason may hold for it too.
        let fix = if choices.len() > 1 {
            "The drawing is still the file’s. Change what the reason names in the program that made \
             the file, then open it again. Another motor configuration may fly as it is."
        } else {
            "The drawing is still the file’s. Change what the reason names in the program that made \
             the file, then open it again."
        };
        Problem::new(format!("{label} didn’t fly"), why, fix)
    }
}

#[cfg(test)]
#[allow(clippy::panic_in_result_fn, reason = "a test fails by panicking")]
mod tests {
    use hpr::hpr_design::Part;
    use serde_json::{Value, json};

    use super::*;

    const LEVEL_1: &[u8] = include_bytes!("../../../validation/fixtures/ork/guides/level-1.ork");

    fn flown(file: &[u8]) -> Result<Flown, Problem> {
        flown_as("level-1.ork", file)
    }

    fn flown_as(name: &str, file: &[u8]) -> Result<Flown, Problem> {
        let design = Design::open(name, file)?;
        let first = design.opened().first.clone().unwrap_or_default();
        design.fly(&first, Launch::default())
    }

    /// The guides' two-stage rocket with its booster's motor alone and nothing that separates, as a
    /// request flies no rocket that comes apart: one fin set still flies behind the other.
    fn two_stage_as_one_stack() -> Result<Vec<u8>, Problem> {
        let file = include_str!("../../../validation/fixtures/ork/guides/two-stage.hpr");
        let unread = |error: serde_json::Error| Problem::new("The guide", error.to_string(), "");
        let mut file: Value = serde_json::from_str(file).map_err(unread)?;
        file["recovery"]["separations"] = json!([]);
        file["motors"]["configurations"][0]["staging"] = Value::Null;
        for part in ["rocket", "motors"] {
            let motors = &mut file[part]["configurations"][0]["motors"];
            if let Some(motors) = motors.as_array_mut() {
                motors.retain(|motor| motor["designation"] == "H170M");
            }
        }
        serde_json::to_vec(&file).map_err(unread)
    }

    /// A caliber is named only where it isn't the widest body's diameter, and as the nose base's
    /// where the file counts by that: here a nose base narrowed to 50 mm on a 66 mm tube.
    #[test]
    fn a_nose_base_narrower_than_the_body_is_named_as_the_caliber() -> Result<(), Problem> {
        let mut rocket = Design::open("level-1.ork", LEVEL_1)?.file().rocket.clone();
        assert_eq!(Caliber::of(&rocket), None);
        rocket.reference_diameter = ReferenceDiameter::NoseBase {};
        assert_eq!(
            Caliber::of(&rocket),
            None,
            "the nose is as wide as the tube"
        );
        let mut parts = rocket.stages.iter_mut().flat_map(|s| &mut s.components);
        let nose = parts.find_map(|component| match &mut component.part {
            Part::NoseCone(nose) => Some(nose),
            _ => None,
        });
        if let Some(nose) = nose {
            nose.base_radius_m = 0.025;
        }
        let named = Caliber {
            nose_base: true,
            diameter_m: 0.05,
            widest_body_diameter_m: 0.066,
        };
        assert_eq!(Caliber::of(&rocket), Some(named));
        Ok(())
    }

    /// The margin on the pad likely reads high for a motor known by its catalog data alone, the
    /// side that flatters: the app says so with the least and the most of the library's own note,
    /// says which motors they are for, and only where the report has that note.
    #[test]
    fn a_margin_that_likely_reads_high_says_so_and_by_how_much() -> Result<(), Problem> {
        let mut flown = flown(LEVEL_1)?;
        let figures: Vec<&str> = MID_LENGTH_NOTE
            .split(|c: char| !(c.is_ascii_digit() || c == '.'))
            .map(|word| word.trim_end_matches('.'))
            .filter(|word| word.len() == 4 && word.starts_with("0."))
            .collect();
        assert_eq!(figures.iter().min(), Some(&"0.01"));
        assert_eq!(figures.iter().max(), Some(&"0.30"));
        assert_eq!(flown.margin_reads_high.len(), 1);
        let said = &flown.margin_reads_high[0];
        for part in ["54 to 98 mm", "0.01 to 0.30 cal high", "no smaller motor"] {
            assert!(said.contains(part), "{said}");
        }
        flown
            .report
            .warnings
            .retain(|warning| warning.message != MID_LENGTH_NOTE);
        assert_eq!(reads_high(&flown.report), Vec::<&str>::new());
        Ok(())
    }

    /// On a rocket with one fin set behind another every margin reads high (#730), so the app says
    /// beside them what each comes down to: the report's own low ends, rounded down.
    #[test]
    fn a_margin_with_a_lower_low_end_says_so_and_how_low() -> Result<(), Problem> {
        let mut flown = flown_as("two-stage.hpr", &two_stage_as_one_stack()?)?;
        let summary = &flown.report.summary;
        let at = |stability: &Option<Stability>| {
            let low_end = stability.as_ref()?.static_margin.low_end;
            low_end?.margin_cal
        };
        let lows = [
            at(&summary.pad_stability),
            at(&summary.rail_exit_stability),
            summary
                .min_static_margin_cal
                .and_then(|least| least.low_end?.value),
        ];
        let places = ["on the pad", "off the rail", "at its least in flight"];
        let said = flown.margin_reads_high.first().cloned().unwrap_or_default();
        for (low, place) in lows.into_iter().zip(places) {
            let low = low.unwrap_or(f64::NAN);
            assert!(low < 0.0, "{place}: {low}");
            let (_, from) = said.split_once("Low end: ").unwrap_or_default();
            let given = from.split(", ").find_map(|part| {
                part.split_once(" cal ")
                    .filter(|(_, at)| at.starts_with(place))
            });
            let shown: f64 = given.map_or(f64::NAN, |(cal, _)| cal.parse().unwrap_or(f64::NAN));
            assert!(shown <= low && low - shown < 0.01, "{low}: {said}");
        }
        assert!(said.starts_with("Reads high: one fin set flies behind another"));
        assert!(said.contains("the rocket may be unstable"), "{said}");

        // One that can't be given is said so, and one that reads as its margin does is left out.
        let set = |report: &mut FlightReport, low: [Option<f64>; 3]| {
            let summary = &mut report.summary;
            let stations = [&mut summary.pad_stability, &mut summary.rail_exit_stability];
            for (stability, low) in stations.into_iter().zip(low) {
                let low_end = stability
                    .as_mut()
                    .and_then(|at| at.static_margin.low_end.as_mut());
                if let Some(low_end) = low_end {
                    low_end.margin_cal = low;
                }
            }
            let least = summary.min_static_margin_cal.as_mut();
            if let Some(low_end) = least.and_then(|least| least.low_end.as_mut()) {
                low_end.value = low[2];
            }
        };
        let why = "Reads high: one fin set flies behind another, and each counts as if alone. Low \
                   end: ";
        let may_be = "the rocket may be unstable, and its apogee is then not a prediction";
        for (low, rest) in [
            (
                [Some(0.5), None, Some(9.0)],
                format!(
                    "0.50 cal on the pad, none can be given off the rail. Without one, {may_be}"
                ),
            ),
            (
                [Some(9.0), Some(0.999), Some(9.0)],
                "0.99 cal off the rail".to_owned(),
            ),
            (
                [Some(9.0), Some(9.0), Some(-0.001)],
                format!("-0.01 cal at its least in flight. Below zero, {may_be}"),
            ),
        ] {
            set(&mut flown.report, low);
            assert_eq!(low_ends(&flown.report), Some(format!("{why}{rest}")));
        }
        // A rocket the report already calls unstable isn't said to be one that may be.
        set(&mut flown.report, [Some(-0.5), Some(9.0), Some(9.0)]);
        let mut unstable = flown.report.clone();
        if let Some(least) = &mut unstable.summary.min_powered_static_margin_cal {
            least.value = -0.1;
        }
        assert_eq!(
            low_ends(&unstable),
            Some(format!("{why}-0.50 cal on the pad"))
        );
        set(&mut flown.report, [Some(9.0); 3]);
        assert_eq!(low_ends(&flown.report), None);

        // No fin set behind another, no low end.
        assert_eq!(low_ends(&self::flown(LEVEL_1)?.report), None);
        Ok(())
    }

    /// A motor drawn past its mount's top has its mass, and the margin, further forward than a real
    /// case that stops there: the side that flatters, so it is said beside the margin too.
    #[test]
    fn a_motor_drawn_past_its_mounts_top_says_the_margin_reads_high() -> Result<(), Problem> {
        let text = String::from_utf8_lossy(LEVEL_1);
        let deep = text.replacen("<overhang>0.01</overhang>", "<overhang>-0.1</overhang>", 1);
        assert_ne!(deep, text);
        let said = flown(deep.as_bytes())?.margin_reads_high;
        assert!(
            said.iter().any(|why| why.contains("further aft")),
            "{said:?}"
        );
        assert!(
            !flown(LEVEL_1)?
                .margin_reads_high
                .iter()
                .any(|why| why.contains("further aft")),
            "only where the report has that caution"
        );
        Ok(())
    }

    /// Every caution of the engine's report reaches the page, and nothing else is in its place.
    #[test]
    fn the_report_is_the_engines_own_whole() -> Result<(), Problem> {
        let design = Design::open("level-1.ork", LEVEL_1)?;
        let first = design.opened().first.clone().unwrap_or_default();
        let engines = design.request(&first, Launch::default()).fly();
        let Ok(engines) = engines else {
            return Err(Problem::new("the engine refused it", "", ""));
        };
        let shown = design.fly(&first, Launch::default())?.report;
        assert_eq!(shown, engines.report);
        assert!(shown.warnings.len() > 10, "{}", shown.warnings.len());
        Ok(())
    }

    /// The reason a speed off the rail is only an upper bound is found by its issue.
    #[test]
    fn the_reason_a_rail_speed_reads_high_is_given() -> Result<(), Problem> {
        let mut report = flown(LEVEL_1)?.report;
        assert_eq!(at_most(&report), Some("no rail button or launch lug given"));
        report.warnings.clear();
        assert_eq!(at_most(&report), None);
        Ok(())
    }

    /// A top speed in a fall from apogee with nothing open is no prediction; one on the way up, or
    /// under a parachute, isn't marked.
    #[test]
    fn a_top_speed_set_in_an_unbraked_fall_is_marked() -> Result<(), Problem> {
        let flown = flown(LEVEL_1)?;
        assert!(!flown.top_speed_in_fall);
        let mut report = flown.report;
        let time = |report: &FlightReport, kind: &str| {
            let event = report.events.iter().find(|event| event.kind == kind);
            event.map_or(f64::NAN, |event| event.time_s)
        };
        let (apogee_s, opened_s) = (time(&report, "apogee"), time(&report, "deployment"));
        assert!(opened_s > apogee_s, "{apogee_s} s, {opened_s} s");
        let Some(mut peak) = report.summary.max_speed_m_s else {
            return Err(Problem::new("no top speed", "", ""));
        };
        peak.time_s = 0.5 * (apogee_s + opened_s);
        assert!(in_fall(&report, Some(&peak)));
        peak.time_s = opened_s + 1.0;
        assert!(!in_fall(&report, Some(&peak)));
        report.events.retain(|event| event.kind != "deployment");
        assert!(in_fall(&report, Some(&peak)));
        assert!(!in_fall(&report, None));
        Ok(())
    }
}
