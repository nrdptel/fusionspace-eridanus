//! How far to trust a result: the note `hpr sim`, `hpr mc`, the plot, `hpr weather`,
//! `hpr analyze` and `hpr motors show` end with (ADR-211, ADR-213).
//!
//! The note has the three parts the design system's writing guide asks of every result someone
//! might fly on, in order: what kind of figure it is, what it was checked against with numbers,
//! and what to rely on instead. Its numbers are the committed report's:
//! `validation/reports/fixture-flights.json`, HPR Sim's apogee against 60 logged flights of
//! fliers' own designs, flown as drawn (M2.3c1, ADR-184; rechecked in M2.3c5, ADR-238). That is
//! the largest comparison with real flights the project has: on it the simulated apogee averages
//! 6.2% above the logged apogee, each the height climbed in the day's air. It is not the least
//! flattering on the low side, the side the note's advice is about: the public logged flights of
//! `validation/reports/real-flights.json` read low more often and further, so the note gives their
//! low side beside the 60's (issue #1871). A test holds each figure here to its report, so a
//! regenerated report that moves one fails until the note is updated.

use std::fmt::Write as _;

/// The site, where each note's page is.
pub(crate) const SITE: &str = "https://hpr.fusionspace.co/";

/// Where the comparisons are set out in full.
pub(crate) const ACCURACY_URL: &str = "https://hpr.fusionspace.co/accuracy.html";

/// What comes before the link at the note's end.
pub(crate) const MORE: &str = " More: ";

/// The note's label, as the site writes it.
pub(crate) const LABEL: &str = "How far to trust it.";

/// The flights the report compares: those HPR Sim flies of the collection's logged flights.
pub(crate) const FLIGHTS: usize = 60;
/// The mean of the apogee errors, percent, to a tenth: simulated less logged, over logged, so
/// positive is a simulated apogee above the logged one.
pub(crate) const MEAN_PERCENT: f64 = 6.2;
/// The flights whose error is strictly smaller than 10% either way.
pub(crate) const WITHIN_10: usize = 31;
/// The flights whose error is below zero: a simulated apogee under the logged one.
pub(crate) const LOW: usize = 16;
/// How far below the logged apogee the lowest simulated apogee read, at most, percent: the lower
/// edge of the lowest histogram bin holding a flight.
pub(crate) const LOW_AT_MOST_PERCENT: f64 = 20.0;

/// The public logged flights `validation/reports/real-flights.json` compares (issue #1871).
pub(crate) const PUBLIC_FLIGHTS: usize = 12;
/// Of those, the flights whose simulated apogee read below the logged one.
pub(crate) const PUBLIC_LOW: usize = 7;
/// How far below the logged apogee the lowest of them read, percent, rounded up to a tenth so the
/// figure is never less than the report's (the Macie XL's second flight, 29.68% low).
pub(crate) const PUBLIC_LOWEST_PERCENT: f64 = 29.7;

/// What kind of result a command printed: the kind every figure in it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum Kind {
    /// From a model of the flight, not measured.
    Simulated,
    /// Measured: an altimeter's log, or a weather balloon's sounding.
    Measured,
    /// A weather model's forecast.
    Forecast,
    /// A reanalysis: a weather model's fit to past observations, such as ERA5.
    Reanalysis,
    /// Copied from a data file, such as a motor's curve file, or computed from it.
    Copied,
    /// A measurement set against a model: a log against a simulation of it.
    Compared,
    /// A model fitted to a measurement: a simulation's inputs moved until it passes through a
    /// log.
    Fitted,
}

/// The air a run flew in, which decides whether its note may quote the report's low side as it
/// stands (#1256).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Air {
    /// A weather profile's air, from `--weather`: the day's, as the report's flights were flown.
    Day,
    /// The 1976 standard atmosphere shifted to pass through the pad's temperature, from
    /// `--temperature`, and its pressure, the one `--pressure` gives or the standard's. Above the
    /// pad it still cools at the standard's 6.5 K a kilometer. Where the day's air aloft is warmer
    /// than that, as under a cold morning's inversion, it is thinner than the air flown, and the
    /// real rocket climbs higher than the simulated apogee.
    Shifted {
        /// The height above sea level, m, above which no sounding backs the shifted air, for a
        /// flight from a pad warmer than the standard's that climbs past it
        /// ([`crate::sim::unchecked_above_m`]); none otherwise. The shift holds all the way up,
        /// which a real day's warmth does not (`docs/physics/atmosphere.md`, *Offsets and
        /// launch-site conditions*), so up there the air flown may be denser than the day's, and
        /// the real rocket can then climb higher than the simulated apogee.
        unchecked_above_m: Option<f64>,
    },
    /// The standard atmosphere's temperature, shifted only to pass through the pad's pressure,
    /// from `--pressure` alone. On a warm day the air is thinner than it, as in
    /// [`Air::Standard`].
    PadPressure,
    /// The 1976 standard atmosphere, flown without `--weather`, `--temperature` or `--pressure`.
    /// On a day whose air is thinner than it, as a warm day's or a low-pressure day's is, the real
    /// rocket meets less drag than the one simulated, so it climbs higher than the simulated
    /// apogee.
    Standard,
}

impl Air {
    /// Every kind of air, for the tests.
    #[cfg(test)]
    const ALL: [Self; 5] = [
        Self::Day,
        Self::Shifted {
            unchecked_above_m: None,
        },
        Self::Shifted {
            unchecked_above_m: Some(11_000.0),
        },
        Self::PadPressure,
        Self::Standard,
    ];

    /// The air a run with `weather`, its `--weather` file if any, `temperature`, its
    /// `--temperature` if any, and `pressure`, its `--pressure` if any, flies in. A pressure
    /// alone leaves the standard's temperature, so the warm day's caveat stands.
    /// `unchecked_above_m` is [`crate::sim::unchecked_above_m`]'s height for the flight, read
    /// only with a temperature.
    pub(crate) fn of(
        weather: Option<&str>,
        temperature: Option<f64>,
        pressure: Option<f64>,
        unchecked_above_m: Option<f64>,
    ) -> Self {
        if weather.is_some() {
            Self::Day
        } else if temperature.is_some() {
            Self::Shifted { unchecked_above_m }
        } else if pressure.is_some() {
            Self::PadPressure
        } else {
            Self::Standard
        }
    }
}

/// The note's second and third parts: what the apogee was checked against, with the report's
/// numbers and the air its flights were flown in; `ranges`, what the apogee's ranges shown with
/// it were checked against, or nothing; in any air but a profile's, the air `flown` (this flight,
/// or these flights) was flown in instead, and which way that leans, with the height `reaches`
/// (which this flight reaches, or the highest of these flights does) above which no sounding
/// backs shifted air; then what to rely on instead, with where to read more.
fn checked_and_instead(air: Air, flown: &str, reaches: &str, ranges: &str) -> String {
    let standard = match air {
        Air::Day => String::new(),
        Air::Shifted {
            unchecked_above_m: None,
        } => format!(
            "{flown} in the standard atmosphere shifted to the pad's air, cooling above it as the \
             standard does. Where the air aloft is warmer than that, as under a cold morning's \
             inversion, the rocket can climb higher than this apogee; --weather flies the day's \
             air. "
        ),
        Air::Shifted {
            unchecked_above_m: Some(above_m),
        } => format!(
            "{flown} in the standard atmosphere shifted to the pad's air, cooling above it as the \
             standard does. Where the air aloft is warmer than that, as under a cold morning's \
             inversion, the rocket can climb higher than this apogee. Above {} m ({}) above sea \
             level, {reaches}, no sounding backs the shifted air: the shift holds all the way \
             up, which a real day's warmth does not, so the air flown there may be denser than \
             the day's, and the rocket can then climb higher than this apogee too. --weather \
             flies the day's air. ",
            crate::units::fixed(above_m, 0),
            crate::units::feet(above_m),
        ),
        Air::PadPressure => format!(
            "{flown} at the standard atmosphere's temperature. On a day warmer than it at the \
             site, the rocket can climb higher than this apogee; --temperature gives the pad's. "
        ),
        Air::Standard => format!(
            "{flown} in the standard atmosphere. On a day warmer than it at the site, the rocket \
             can climb higher than this apogee; --weather flies the day's air. "
        ),
    };
    format!(
        "Against {FLIGHTS} logged flights of fliers' own designs, the simulated apogee averaged \
         {MEAN_PERCENT:.1}% above the logged one. HPR Sim flew each in its day's air from ERA5, a \
         weather reanalysis, and each logged apogee is the height climbed in it. The simulated apogee was within 10% on \
         {WITHIN_10} and read low on {LOW}, by at most {LOW_AT_MOST_PERCENT:.0}%. On a \
         separate set, {PUBLIC_FLIGHTS} public logged flights, it read low on {PUBLIC_LOW}, the lowest by \
         {PUBLIC_LOWEST_PERCENT:.1}%. {ranges}{standard}Plan \
         a waiver or a field's ceiling with room above this apogee; the altimeter's reading is \
         the one to log, and the range safety officer decides.{MORE}{ACCURACY_URL}"
    )
}

/// `hpr sim`'s note, and the plot's: one flight, flown in `air`; with `ranges`, the apogee's
/// ranges are shown beside it, and the note says what they are and how often such ranges held
/// the logs ([`crate::spread::checked`], decision record ADR-387).
pub(crate) fn flight(air: Air, ranges: bool) -> String {
    format!(
        "{LABEL} Simulated from the design file, not measured. {}",
        checked_and_instead(
            air,
            "This flight was flown",
            "which this flight reaches",
            &if ranges {
                crate::spread::checked()
            } else {
                String::new()
            }
        )
    )
}

/// `hpr mc`'s note: the spread it prints is its inputs', not the model's error; its flights
/// flown in `air`.
pub(crate) fn runs(air: Air) -> String {
    format!(
        "{LABEL} Simulated from the design file, not measured; the spread above comes from the \
         inputs' scatter alone, not from the model's error. {}",
        checked_and_instead(
            air,
            "This run's flights were flown",
            "which the highest of this run's flights reaches",
            ""
        )
    )
}

/// What `hpr weather`'s notes say to go by instead: the same for every source.
const WEATHER_INSTEAD: &str = "On launch day, go by the latest forecast and the wind measured at \
                               the field; the range safety officer decides.";

/// Not checked yet, for every weather source: what its figures would need to be compared with.
const WEATHER_UNCHECKED: &str = "not yet checked here against measured winds or a flight's log";

/// `hpr weather`'s note on a weather model's forecast, Open-Meteo's: its profile gives back the
/// answer's levels, checked on recorded answers (`docs/weather.md`).
pub(crate) fn open_meteo() -> String {
    format!(
        "{LABEL} A weather model's forecast, not a measurement. HPR Sim's profile gives back \
         every level it keeps of Open-Meteo's answer to rounding error, checked on recorded \
         answers; the \
         forecast itself is {WEATHER_UNCHECKED}. {WEATHER_INSTEAD}{MORE}{SITE}weather.html"
    )
}

/// `hpr weather`'s note on GFS and RAP, decoded from NOAA's files: the decoder is checked
/// against ecCodes on recorded files (`docs/nomads.md`).
pub(crate) fn nomads() -> String {
    format!(
        "{LABEL} A weather model's forecast, not a measurement. HPR Sim decodes the model's file \
         as ecCodes, the European weather center's reference decoder, does, checked on recorded \
         files. It interpolates the file to the site. The forecast itself is {WEATHER_UNCHECKED}. \
         {WEATHER_INSTEAD}{MORE}{SITE}nomads.html"
    )
}

/// `hpr weather`'s note on a University of Wyoming balloon sounding (`docs/soundings.md`).
pub(crate) fn sounding() -> String {
    format!(
        "{LABEL} A weather balloon's measurement, at its station and its time, not at the launch \
         site. HPR Sim's profile gives back every level it keeps of the archive's answer to \
         rounding error, checked on recorded soundings. How much the distance to the station and the \
         hours between change a flight is not yet checked. {WEATHER_INSTEAD}\
         {MORE}{SITE}soundings.html"
    )
}

/// The public flights flown in ERA5 weather and compared with their logs: the committed report
/// `validation/reports/real-flights.json`'s `era5_weather` means (M2.3b; M2.3d2 added three).
/// The report's other two flights are flown as stored simulations, in no weather of their day.
pub(crate) const ERA5_FLIGHTS: usize = 10;
/// Their mean absolute apogee error, percent, to a hundredth, as the report's summary gives it.
pub(crate) const ERA5_MEAN_ABSOLUTE_PERCENT: f64 = 6.58;

/// `hpr weather`'s note on an ERA5 file (`docs/format/era5.md`). The flights it quotes test the
/// simulation and the weather together, so they bound neither alone.
pub(crate) fn reanalysis() -> String {
    format!(
        "{LABEL} A reanalysis: a weather model's fit to past observations, on its grid and at its \
         hours, not a measurement at the site. HPR Sim reads the file as RocketPy, an open-source \
         simulator, does, checked on two real launch days. It reads no humidity, so the air is \
         taken as dry. {ERA5_FLIGHTS} public flights flown in ERA5 weather missed their logged \
         apogees by {ERA5_MEAN_ABSOLUTE_PERCENT:.2}% on average, the simulation's error and the \
         weather's together. The winds themselves are not yet checked against measured winds. \
         For a flight flown, the altimeter's log is the measurement. \
         {WEATHER_INSTEAD}{MORE}{SITE}format/era5.html"
    )
}

/// What `hpr analyze`'s notes say the readings' bounds were checked on, from the readings' own
/// limits (`hpr_flightdata::readings`).
fn readings_checked() -> String {
    use hpr::hpr_flightdata::readings::{
        AIR_TEMPERATURE_SPREAD_K, MAX_INTERVAL_S, MAX_PRESSURE_STEP_PA, MAX_STEP_M, TRANSONIC_MACH,
    };
    format!(
        "Each reading states the bound its error stayed within on HPR Sim's synthetic flights. \
         They cover rates from 500 to {} samples a second, steps up to {MAX_STEP_M} m or \
         {MAX_PRESSURE_STEP_PA} Pa, and air within {AIR_TEMPERATURE_SPREAD_K} K of standard. \
         A reading the log can't support is withheld, with the reason. The top speed is derived \
         from the heights, and withheld from Mach {TRANSONIC_MACH}, where a barometer's port \
         may read the flow over the nose.",
        1.0 / MAX_INTERVAL_S
    )
}

/// `hpr analyze`'s note: readings of a logger's log (`docs/reading-a-flight-log.md`).
pub(crate) fn log() -> String {
    format!(
        "{LABEL} Measured by the logger, read by HPR Sim from its log, not simulated. {} For a \
         record or a certification, the altimeter's own reading is the one to log, and the range safety officer \
         decides.{MORE}{SITE}reading-a-flight-log.html",
        readings_checked()
    )
}

/// `hpr analyze`'s note on two or more logs of one flight, on one timeline by a shared liftoff.
pub(crate) fn logs_together() -> String {
    format!(
        "{LABEL} Measured by the loggers, read by HPR Sim from their logs, not simulated, and never \
         averaged. A spread says how far apart the logs lie, not which is right: two boards can \
         agree and both be off by the day's air. The clocks are lined up by each log's liftoff; \
         that the logs are of one flight is your word, not checked. {} For a record or a \
         certification, the altimeter's own reading is the one to log, and the range safety officer \
         decides.{MORE}{SITE}reading-a-flight-log.html",
        readings_checked()
    )
}

/// `hpr compare`'s note: residuals, and what they can't say.
pub(crate) fn compared() -> String {
    format!(
        "{LABEL} A log, measured, against a simulation of it, on the inputs you gave. A residual \
         is the logged value less the simulated one, the sum of what the logger, the simulation \
         and the lining up of their clocks each got wrong: it can't tell them apart, and it says \
         neither is right. The \
         simulated numbers state no error here. {} For a record or a certification, the \
         altimeter's own reading is the one to log, and the range safety officer decides.{MORE}{SITE}\
         comparing-a-flight.html",
        readings_checked()
    )
}

/// `hpr fit`'s note: what a fitted scale is, what its intervals were tested on, and what to rely
/// on instead.
pub(crate) fn fitted() -> String {
    format!(
        "{LABEL} Fitted: the simulation's drag, impulse, wind and mass moved until it passes \
         through the log, on the inputs you gave. A scale is the factor that best fits this one \
         flight, not the rocket's drag at every speed, and the simulation's own errors go into \
         the scales with nothing to say so. The 90% intervals were tested on synthetic flights \
         only: no real flight has checked them. Don't size a flight to a waiver or a field's \
         ceiling from a fitted scale alone; the altimeter's own reading is the one to log, and \
         the range safety officer decides.{MORE}{SITE}fitting-a-flight.html"
    )
}

/// `hpr analyze`'s note on a log read by the flyer's own column mapping, record layout or FIP
/// header (`docs/your-own-logger.md`): the logger's samples in the units the file states, so the
/// readings' bounds hold only if those are right.
pub(crate) fn own_log() -> String {
    format!(
        "{LABEL} The logger's own samples, read by HPR Sim in the units your mapping, layout or \
         FIP header states, not simulated. They are as right as those units are. {} Those bounds \
         hold only if the units are right. Check a unit against a known height, such as the \
         launch site's elevation from a GPS altitude. For a record, go by the logger's own \
         figures.{MORE}{SITE}your-own-logger.html",
        readings_checked()
    )
}

/// What `hpr motors show`'s notes say about the figures and what to go by instead.
const MOTOR_FIGURES: &str = "the size, masses and delays from the file's header, the impulse, \
                             thrusts and burn time from its curve, which can differ from the \
                             maker's rated figures";

/// What `hpr motors show`'s notes say to go by instead.
const MOTOR_INSTEAD: &str = "The motor's printed data and its maker's instructions come first, \
                             and the range safety officer decides.";

/// `hpr motors show`'s note on the bundled catalog, its files downloaded on `captured`: each
/// file is checked against ThrustCurve.org's record of its motor (decision record ADR-298), and
/// the total impulse and peak thrust are held to OpenRocket's on every bundled curve
/// (`hpr_motor::catalog`'s `openrocket_s_total_impulse_matches_every_bundled_curve`).
pub(crate) fn catalog_motor(captured: &str) -> String {
    let captured = crate::dates::in_words(captured);
    format!(
        "{LABEL} Copied from ThrustCurve.org's curve file, downloaded {captured}, not measured \
         by HPR Sim: {MOTOR_FIGURES}. Each file is checked against ThrustCurve.org's \
         figures and OpenRocket's reading of its impulse and peak thrust, not against the maker's \
         data: checks of the file, not of the motor. {MOTOR_INSTEAD}{MORE}{SITE}pick-a-motor.html"
    )
}

/// `hpr motors show`'s note on a motor file the user named.
pub(crate) fn motor_file() -> String {
    format!(
        "{LABEL} Read from the motor file named above, not measured by HPR Sim: {MOTOR_FIGURES}. \
         HPR Sim doesn't check a motor file against the maker's or the certifying bodies' data. \
         {MOTOR_INSTEAD}{MORE}{SITE}pick-a-motor.html"
    )
}

/// `text` in lines of at most `width` characters, broken at spaces; a word longer than `width`
/// gets a line of its own.
pub(crate) fn wrap(text: &str, width: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut line = String::new();
    for word in text.split_whitespace() {
        if !line.is_empty() && line.chars().count() + 1 + word.chars().count() > width {
            lines.push(std::mem::take(&mut line));
        }
        if !line.is_empty() {
            line.push(' ');
        }
        // Writing to a String can't fail.
        let _ = write!(line, "{word}");
    }
    if !line.is_empty() {
        lines.push(line);
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The committed report, read from the repository.
    fn report() -> serde_json::Value {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../validation/reports/fixture-flights.json"
        );
        let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"));
        serde_json::from_str(&text).unwrap_or_else(|e| panic!("{path}: {e}"))
    }

    /// The bounds of the report's histogram bins, percent, each bin closed below, as its
    /// Markdown form states them.
    const BINS: [f64; 13] = [
        -30.0, -25.0, -20.0, -15.0, -10.0, -5.0, 0.0, 5.0, 10.0, 15.0, 20.0, 25.0, 30.0,
    ];

    #[test]
    fn the_notes_numbers_are_the_committed_reports() {
        let report = report();
        let set = &report["sets"][0];
        assert_eq!(set["name"], "every flight compared");
        let hpr = &set["hpr"];
        assert_eq!(hpr["n"].as_u64(), Some(FLIGHTS as u64));
        let mean = hpr["mean_percent"].as_f64().unwrap_or(f64::NAN);
        assert_eq!(format!("{mean:.1}"), format!("{MEAN_PERCENT:.1}"));
        assert_eq!(hpr["within_10_percent"].as_u64(), Some(WITHIN_10 as u64));
        let histogram: Vec<u64> = hpr["histogram"]
            .as_array()
            .map(|bins| bins.iter().filter_map(serde_json::Value::as_u64).collect())
            .unwrap_or_default();
        assert_eq!(histogram.len(), BINS.len() + 1);
        assert_eq!(histogram.iter().sum::<u64>(), FLIGHTS as u64);
        // Bin i holds errors from BINS[i - 1] up to BINS[i]; the first is open below.
        let zero = BINS.iter().position(|&b| b == 0.0).unwrap_or(BINS.len());
        let low: u64 = histogram[..=zero].iter().sum();
        assert_eq!(low, LOW as u64);
        let lowest = histogram.iter().position(|&n| n > 0).unwrap_or(0);
        assert!(
            lowest > 0,
            "a flight below the lowest bound has no edge to quote"
        );
        assert_eq!(-BINS[lowest - 1], LOW_AT_MOST_PERCENT);
    }

    /// A flight request's report ([`hpr::request::TRUST`]) quotes these figures too, in the standard
    /// atmosphere every request flies, so a report that moves one moves both.
    #[test]
    fn a_flight_requests_trust_quotes_the_same_figures() {
        let trust = hpr::request::TRUST;
        for said in [
            format!(
                "Against {FLIGHTS} logged flights of fliers' own designs, each flown in its day's \
                 air"
            ),
            format!("averaged {MEAN_PERCENT:.1}% above the logged one"),
            format!("read low on {LOW}, by at most {LOW_AT_MOST_PERCENT:.0}%"),
            format!(
                "{PUBLIC_FLIGHTS} public logged flights, it read low on {PUBLIC_LOW}, the lowest \
                 by {PUBLIC_LOWEST_PERCENT:.1}%"
            ),
            "On a day warmer than it at the site, the rocket can climb higher than this apogee"
                .to_owned(),
            "Plan a waiver or a field's ceiling with room above this apogee".to_owned(),
            format!("{MORE}{ACCURACY_URL}"),
        ] {
            assert!(trust.contains(&said), "{said}\n{trust}");
        }
    }

    /// The public flights' low side, issue #1871: their count, how many read low and how far the
    /// lowest did, held to `validation/reports/real-flights.json`. The lowest is printed rounded
    /// up, never below the report's.
    #[test]
    fn the_public_flights_low_side_is_the_committed_reports() {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../validation/reports/real-flights.json"
        );
        let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"));
        let report: serde_json::Value =
            serde_json::from_str(&text).unwrap_or_else(|e| panic!("{path}: {e}"));
        let errors: Vec<f64> = ["flights", "predicted_first"]
            .iter()
            .flat_map(|set| report[set].as_array().cloned().unwrap_or_default())
            .map(|flight| flight["apogee_error_percent"].as_f64().unwrap_or(f64::NAN))
            .collect();
        assert_eq!(
            report["summary"]["flights"].as_u64(),
            Some(PUBLIC_FLIGHTS as u64)
        );
        assert_eq!(errors.len(), PUBLIC_FLIGHTS);
        assert!(errors.iter().all(|e| e.is_finite()), "{errors:?}");
        assert_eq!(errors.iter().filter(|&&e| e < 0.0).count(), PUBLIC_LOW);
        let lowest = -errors.iter().copied().fold(f64::INFINITY, f64::min);
        assert!(
            (lowest..lowest + 0.1).contains(&PUBLIC_LOWEST_PERCENT),
            "{lowest} against {PUBLIC_LOWEST_PERCENT}"
        );
        // The note prints them.
        let note = flight(Air::Standard, false);
        assert!(
            note.contains("On a separate set, 12 public logged flights, it read low on 7, the lowest by 29.7%. "),
            "{note}"
        );
        // So the guide can't say that the note leaves that flight out, nor that a real flight read
        // lower than the note's lowest.
        let guide = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../docs/trusting-a-simulation.md"
        );
        let guide = std::fs::read_to_string(guide).unwrap_or_else(|e| panic!("{guide}: {e}"));
        let guide = guide.split_whitespace().collect::<Vec<_>>().join(" ");
        for stale in ["the note's lowest", "lowest miss isn't the furthest"] {
            assert!(!guide.contains(stale), "{stale:?} is in the trust guide");
        }
        assert!(
            guide.contains(
                "it adds the public flights. They read low more often, and their lowest, which \
                 the note gives too,"
            ),
            "the trust guide no longer says the note gives the public flights' lowest"
        );
    }

    #[test]
    fn the_bins_are_the_reports() {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../validation/reports/fixture-flights.md"
        );
        let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"));
        let bounds = BINS
            .iter()
            .map(|b| {
                if *b >= 0.0 {
                    format!("+{b}")
                } else {
                    format!("{b}")
                }
            })
            .collect::<Vec<_>>()
            .join(", ");
        assert!(
            text.contains(&format!("bounded at {bounds}%, each closed below")),
            "{bounds}"
        );
    }

    #[test]
    fn each_note_has_its_three_parts_in_order() {
        for air in Air::ALL {
            for note in [flight(air, false), flight(air, true), runs(air)] {
                let kind = note.find("not measured").unwrap_or(usize::MAX);
                let checked = note.find("logged flights").unwrap_or(usize::MAX);
                let instead = note.find("the one to log").unwrap_or(usize::MAX);
                assert!(note.starts_with(LABEL), "{note}");
                assert!(kind < checked && checked < instead, "{note}");
                assert!(note.ends_with(ACCURACY_URL), "{note}");
            }
            assert!(runs(air).contains("not from the model's error"));
        }
    }

    /// Every note says the report's flights were flown in each day's real air. A run in the
    /// standard atmosphere says so, which way that leans on a warm day, and how to fly the day's
    /// air, after the low side it qualifies and before the advice that rests on it; a run in the
    /// standard shifted to the pad's air, or at the standard's temperature through the pad's
    /// pressure, says which of those it flew and which way that leans; a shifted run that climbs
    /// past what soundings checked of its air says above what height and that the rocket can
    /// then climb higher there too, and a lower one doesn't; a run with
    /// `--weather` says none of it (#1256, #1199).
    #[test]
    fn a_standard_air_note_says_its_air_reads_lower_on_a_warm_day() {
        let flown = "HPR Sim flew each in its day's air from ERA5, a weather reanalysis, and each \
                     logged apogee is the height climbed in it.";
        let caveat = "in the standard atmosphere. On a day warmer than it at the site, the rocket \
                      can climb higher than this apogee; --weather flies the day's air.";
        for (note, subject) in [
            (flight(Air::Standard, false), "This flight was flown "),
            (flight(Air::Standard, true), "This flight was flown "),
            (runs(Air::Standard), "This run's flights were flown "),
        ] {
            let low = note.find("by at most 20%.").unwrap_or(usize::MAX);
            let said = note
                .find(&format!("{subject}{caveat}"))
                .unwrap_or_else(|| panic!("{note}"));
            let plan = note.find("Plan a waiver").unwrap_or(usize::MAX);
            assert!(note.contains(flown), "{note}");
            assert!(low < said && said < plan, "{note}");
        }
        for note in [
            flight(Air::Day, false),
            flight(Air::Day, true),
            runs(Air::Day),
        ] {
            assert!(note.contains(flown), "{note}");
            assert!(!note.contains("standard atmosphere"), "{note}");
            assert!(!note.contains("--weather"), "{note}");
        }
        let shifted = "in the standard atmosphere shifted to the pad's air, cooling above it as \
                       the standard does. Where the air aloft is warmer than that, as under a \
                       cold morning's inversion, the rocket can climb higher than this apogee; \
                       --weather flies the day's air.";
        let pressure = "at the standard atmosphere's temperature. On a day warmer than it at the \
                        site, the rocket can climb higher than this apogee; --temperature gives \
                        the pad's.";
        let low_flight = Air::Shifted {
            unchecked_above_m: None,
        };
        for (air, caveat) in [(low_flight, shifted), (Air::PadPressure, pressure)] {
            for (note, subject) in [
                (flight(air, false), "This flight was flown "),
                (flight(air, true), "This flight was flown "),
                (runs(air), "This run's flights were flown "),
            ] {
                let low = note.find("by at most 20%.").unwrap_or(usize::MAX);
                let said = note
                    .find(&format!("{subject}{caveat}"))
                    .unwrap_or_else(|| panic!("{note}"));
                let plan = note.find("Plan a waiver").unwrap_or(usize::MAX);
                assert!(note.contains(flown), "{note}");
                assert!(low < said && said < plan, "{note}");
            }
        }
        // A flight that climbs past what the soundings checked says so, with the height,
        // between the inversion's caveat and `--weather`; no other note does.
        let high_flight = Air::Shifted {
            unchecked_above_m: Some(11_000.0),
        };
        let lead = "in the standard atmosphere shifted to the pad's air, cooling above it as the \
                    standard does. Where the air aloft is warmer than that, as under a cold \
                    morning's inversion, the rocket can climb higher than this apogee. Above \
                    11000 m (36089 ft) above sea level, ";
        let tail = ", no sounding backs the shifted air: the shift holds all the way up, which a \
                    real day's warmth does not, so the air flown there may be denser than the \
                    day's, and the rocket can then climb higher than this apogee too. --weather \
                    flies the day's air.";
        for (note, subject, reaches) in [
            (
                flight(high_flight, false),
                "This flight was flown ",
                "which this flight reaches",
            ),
            (
                flight(high_flight, true),
                "This flight was flown ",
                "which this flight reaches",
            ),
            (
                runs(high_flight),
                "This run's flights were flown ",
                "which the highest of this run's flights reaches",
            ),
        ] {
            let low = note.find("by at most 20%.").unwrap_or(usize::MAX);
            let said = note
                .find(&format!("{subject}{lead}{reaches}{tail}"))
                .unwrap_or_else(|| panic!("{note}"));
            let plan = note.find("Plan a waiver").unwrap_or(usize::MAX);
            assert!(low < said && said < plan, "{note}");
        }
        for air in [low_flight, Air::PadPressure, Air::Standard, Air::Day] {
            for note in [flight(air, false), flight(air, true), runs(air)] {
                assert!(!note.contains("no sounding backs"), "{note}");
                assert!(!note.contains("denser"), "{note}");
            }
        }
        assert_eq!(Air::of(None, None, None, None), Air::Standard);
        assert_eq!(Air::of(None, Some(35.0), None, None), low_flight);
        assert_eq!(Air::of(None, Some(35.0), Some(850.0), None), low_flight);
        assert_eq!(Air::of(None, Some(35.0), None, Some(11_000.0)), high_flight);
        // The height is the shifted air's alone: no other air takes it.
        assert_eq!(
            Air::of(None, None, Some(850.0), Some(11_000.0)),
            Air::PadPressure
        );
        assert_eq!(Air::of(None, None, None, Some(11_000.0)), Air::Standard);
        assert_eq!(
            Air::of(Some("profile.json"), None, None, Some(11_000.0)),
            Air::Day
        );
    }

    /// With the ranges shown, the note says what they were checked against after the apogee's
    /// own check and before what to rely on instead; without them it says nothing of ranges.
    #[test]
    fn the_ranges_sentence_sits_with_what_was_checked() {
        for air in Air::ALL {
            let note = flight(air, true);
            let low = note.find("by at most 20%.").unwrap_or(usize::MAX);
            let ranges = note
                .find("The apogee's ranges are from this flight flown many times more")
                .unwrap_or_else(|| panic!("{note}"));
            let plan = note.find("Plan a waiver").unwrap_or(usize::MAX);
            assert!(low < ranges && ranges < plan, "{note}");
            assert!(note.contains("on 51 and such a 50% range on 23, under the 30"));
            // "range safety officer" names a role, not a range.
            assert!(
                !flight(air, false)
                    .replace("range safety officer", "")
                    .contains("range"),
                "{}",
                flight(air, false)
            );
            assert!(!runs(air).contains("ranges are from"));
        }
    }

    /// The ERA5 note's flights and their mean error are the committed report's.
    #[test]
    fn the_era5_notes_numbers_are_the_committed_reports() {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../validation/reports/real-flights.json"
        );
        let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"));
        let report: serde_json::Value =
            serde_json::from_str(&text).unwrap_or_else(|e| panic!("{path}: {e}"));
        let summary = &report["summary"]["era5_weather"];
        assert_eq!(summary["flights"].as_u64(), Some(ERA5_FLIGHTS as u64));
        let mean = summary["mean_absolute_apogee_error_percent"]
            .as_f64()
            .unwrap_or(f64::NAN);
        // The flights it counts are the ones the report says flew in ERA5 weather.
        let era5 = report["flights"].as_array().map_or(0, Vec::len)
            + report["predicted_first"].as_array().map_or(0, |rows| {
                rows.iter()
                    .filter(|row| row["era5_weather"].as_bool() == Some(true))
                    .count()
            });
        assert_eq!(era5, ERA5_FLIGHTS);
        assert_eq!(
            format!("{mean:.2}"),
            format!("{ERA5_MEAN_ABSOLUTE_PERCENT:.2}")
        );
        assert!(reanalysis().contains("10 public flights flown in ERA5 weather missed"));
        assert!(reanalysis().contains("by 6.58% on average"));
    }

    #[test]
    fn wrapping_keeps_every_word_within_the_width() {
        let note = flight(Air::Standard, false);
        let lines = wrap(&note, 60);
        assert!(lines.len() > 1);
        assert_eq!(lines.join(" "), note);
        for line in &lines {
            assert!(line.chars().count() <= 60 || !line.contains(' '), "{line}");
        }
        assert_eq!(wrap("", 10), Vec::<String>::new());
        assert_eq!(wrap("abcdefghijkl x", 5), ["abcdefghijkl", "x"]);
    }
}
