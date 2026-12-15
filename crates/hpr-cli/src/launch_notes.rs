//! The notes on the launch `hpr sim` and `hpr mc` fly that their launch line can't say alone
//! (#1251).
//!
//! - **A `--wind` is one speed at every height.** By day the wind aloft blows harder than at the
//!   field, so a ground reading flown so puts a descent's drift short
//!   ([`ONE_HEIGHT_WIND`]'s figures: `docs/research/launch-hour-wind-profiles-by-hour.md` §4 and
//!   `docs/research/playa-wind-step.md` §6).
//! - **A design's stored OpenRocket simulation can set another launch.** `hpr sim` flies its own
//!   options, never the file's stored launch (ADR-106 §2), so where the stored site's elevation,
//!   rod or wind differs from what is flown, a note names both ([`stored_launch`]).

use hpr::hpr_io::ork::LaunchConditions;

use crate::sim::FlightArgs;
use crate::units::{FOOT_M, bearing, feet, fixed, mph_figure, typed_bearing};

/// The note on a wind `--wind` gives. Measured medians of a dual-deploy descent's drift from a
/// reading flown at every height, against the measured profile's, from 12 to 16 h:
///
/// - a 2 m reading: 34–51% short over grass (four site groups, seven sites; morning 49–59%:
///   `launch-hour-wind-profiles-by-hour.md` §4), 45–48% over desert shrub (`playa-wind-step.md`
///   §6);
/// - a 10 m report: 22–37% short over grass, from R = 1.28–1.58 (the same note's summary).
///
/// A clay playa's figure, 15–40%, is lower and not quoted: said of grass or shrub, it is the
/// flattering side.
pub(crate) const ONE_HEIGHT_WIND: &str = "the wind is flown at one speed at every height, but by \
     day it blows harder aloft than at the field. Measured over grass and desert shrub, a handheld \
     reading near 2 m (6.6 ft) flown so puts a descent's drift 34% to 51% short at midday (the \
     sites' medians), and more in the morning. Over grass, an airport's 10 m (33 ft) report puts \
     it 22% to 37% short at midday. --weather flies a forecast's or a sounding's winds by height";

/// The notes on the launch: [`ONE_HEIGHT_WIND`] where `--wind` gives a wind, and
/// [`stored_launch`] where the design's stored simulations set a launch other than the one flown.
pub(crate) fn notes(
    stored: &[LaunchConditions],
    configuration: &str,
    flight: &FlightArgs,
) -> Vec<String> {
    let mut notes = Vec::new();
    if flight.wind.is_some_and(|speed| speed > 0.0) {
        notes.push(ONE_HEIGHT_WIND.to_owned());
    }
    notes.extend(stored_launch(stored, configuration, flight));
    notes
}

/// One part of a launch as the note prints it. Two settings are the same where their `key`s
/// are: the figures the note prints, so a difference finer than the print is none.
#[derive(Debug, Clone, PartialEq)]
struct Setting {
    key: String,
    text: String,
}

/// A part of the launch the note compares: how its sentence reads, and the options that set it.
struct Part {
    /// The stored simulation's part, singular and plural: `Its site is`, `Their sites are`.
    subject: (&'static str, &'static str),
    /// What follows the stored values, before the flown one: ` above sea level; this flight's is`.
    then: &'static str,
    options: &'static [&'static str],
    flown: Setting,
    stored: Vec<Setting>,
}

/// The note on a design's stored OpenRocket simulations whose launch differs from the one
/// flown: the stored site's elevation, the rod's length, its tilt and heading, and the wind,
/// each named beside the flight's. The simulations of the configuration flown are compared, or
/// every one where none names it (a configuration `--motor` made); none, where the design stores
/// none. With `--weather` the wind isn't compared: the profile's winds are the ones asked for.
/// OpenRocket's turbulence, atmosphere and site coordinates aren't compared.
pub(crate) fn stored_launch(
    stored: &[LaunchConditions],
    configuration: &str,
    flight: &FlightArgs,
) -> Option<String> {
    let of_configuration: Vec<&LaunchConditions> = stored
        .iter()
        .filter(|conditions| conditions.configuration.as_deref() == Some(configuration))
        .collect();
    let (chosen, whose) = if of_configuration.is_empty() {
        (stored.iter().collect::<Vec<_>>(), "")
    } else {
        (of_configuration, " of this configuration")
    };
    if chosen.is_empty() {
        return None;
    }
    let parts = [
        Part {
            subject: ("Its site is", "Their sites are"),
            then: " above sea level; this flight's is",
            options: &["--elevation"],
            flown: site(flight.elevation, &flight.elevation.to_string()),
            stored: chosen
                .iter()
                .filter_map(|conditions| conditions.launch_altitude_m)
                .map(|elevation_m| site(elevation_m, &fixed(elevation_m, 0)))
                .collect(),
        },
        Part {
            subject: ("Its rod is", "Their rods are"),
            then: " long; this flight's rail is",
            options: &["--rail-length"],
            flown: length(flight.rail_length, &flight.rail_length.to_string()),
            stored: chosen
                .iter()
                .filter_map(|conditions| conditions.rod_length_m)
                .map(|length_m| length(length_m, &trimmed(length_m, 2)))
                .collect(),
        },
        Part {
            subject: ("Its rod stands", "Their rods stand"),
            then: "; this flight's rail stands",
            options: &["--inclination", "--heading"],
            flown: flown_tilt(flight),
            stored: chosen
                .iter()
                .filter_map(|conditions| {
                    Some(stored_tilt(
                        conditions.rod_angle_rad?,
                        conditions.rod_direction_rad.unwrap_or(0.0),
                    ))
                })
                .collect(),
        },
        Part {
            subject: ("It flies", "They fly"),
            then: "; this flight flies",
            options: &["--wind", "--wind-from"],
            flown: flown_wind(flight),
            // The profile's winds are the ones asked for.
            stored: if flight.weather.is_some() {
                Vec::new()
            } else {
                chosen
                    .iter()
                    .filter_map(|conditions| stored_wind(conditions))
                    .collect()
            },
        },
    ];
    let mut sentences = Vec::new();
    let mut options = Vec::new();
    for part in parts {
        let mut stored: Vec<Setting> = Vec::new();
        for setting in part.stored {
            if !stored.iter().any(|kept| kept.key == setting.key) {
                stored.push(setting);
            }
        }
        if stored.iter().all(|setting| setting.key == part.flown.key) {
            continue;
        }
        let subject = if chosen.len() == 1 {
            part.subject.0
        } else {
            part.subject.1
        };
        let options_here: &[&str] = if stored.iter().any(|setting| setting.key.starts_with(LEVELS))
        {
            &["--weather"]
        } else {
            part.options
        };
        sentences.push(format!(
            "{subject} {}{} {}.",
            alternatives(&stored),
            part.then,
            part.flown.text
        ));
        options.extend_from_slice(options_here);
    }
    if sentences.is_empty() {
        return None;
    }
    let simulations = if chosen.len() == 1 {
        "stored OpenRocket simulation".to_owned()
    } else {
        format!("{} stored OpenRocket simulations", chosen.len())
    };
    let sets = if chosen.len() == 1 { "sets" } else { "set" };
    Some(format!(
        "the design's {simulations}{whose} {sets} a launch HPR Sim doesn't fly. {} Give {} to \
         fly it",
        sentences.join(" "),
        and_list(&options)
    ))
}

/// The settings named one after another: `A`, `A or B`, or `A, B or 3 others`.
fn alternatives(settings: &[Setting]) -> String {
    match settings {
        [] => String::new(),
        [one] => one.text.clone(),
        [one, two] => format!("{} or {}", one.text, two.text),
        [one, two, rest @ ..] => format!("{}, {} or {} others", one.text, two.text, rest.len()),
    }
}

/// `A`, `A and B`, or `A, B and C`.
fn and_list(items: &[&str]) -> String {
    match items {
        [] => String::new(),
        [one] => (*one).to_owned(),
        [head @ .., last] => format!("{} and {last}", head.join(", ")),
    }
}

/// `value` to at most `decimals` places, its trailing zeros dropped: `1.20` is `1.2`, `2.00` is
/// `2`.
fn trimmed(value: f64, decimals: usize) -> String {
    let text = fixed(value, decimals);
    if text.contains('.') {
        text.trim_end_matches('0').trim_end_matches('.').to_owned()
    } else {
        text
    }
}

/// A site's height above sea level, compared to the meter, `shown` as given.
fn site(elevation_m: f64, shown: &str) -> Setting {
    Setting {
        key: fixed(elevation_m, 0),
        text: format!("{shown} m ({})", feet(elevation_m)),
    }
}

/// A rail's or a rod's length, compared to the centimeter, `shown` as given; the feet to a
/// tenth, as the launch line gives them.
fn length(length_m: f64, shown: &str) -> Setting {
    Setting {
        key: fixed(length_m, 2),
        text: format!("{shown} m ({} ft)", fixed(length_m / FOOT_M, 1)),
    }
}

/// A rail's tilt, compared by its angle above the horizon to a tenth of a degree and, unless it
/// stands vertical, the whole degree it leans toward.
fn tilt(inclination_deg: f64, heading_deg: f64, shown: (&str, &str)) -> Setting {
    let angle = fixed(inclination_deg, 1);
    if angle == "90.0" {
        return Setting {
            key: angle,
            text: "vertical".to_owned(),
        };
    }
    Setting {
        key: format!("{angle} {}", fixed(whole_bearing(heading_deg), 0)),
        text: format!("{}° above the horizon, leaning toward {}", shown.0, shown.1),
    }
}

/// The flight's rail: `--inclination` and `--heading`, as the launch line prints them.
fn flown_tilt(flight: &FlightArgs) -> Setting {
    let inclination = flight.inclination.unwrap_or(90.0);
    let heading = flight.heading.unwrap_or(0.0);
    tilt(
        inclination,
        heading,
        (&inclination.to_string(), &typed_bearing(heading)),
    )
}

/// A stored rod: OpenRocket's angle from the vertical, rad, toward a compass bearing, rad. A
/// negative angle leans the other way.
fn stored_tilt(angle_rad: f64, direction_rad: f64) -> Setting {
    let (angle_deg, toward_deg) = if angle_rad < 0.0 {
        (-angle_rad.to_degrees(), direction_rad.to_degrees() + 180.0)
    } else {
        (angle_rad.to_degrees(), direction_rad.to_degrees())
    };
    let inclination = 90.0 - angle_deg;
    tilt(
        inclination,
        toward_deg,
        (
            &trimmed(inclination, 1),
            &bearing(whole_bearing(toward_deg), 0),
        ),
    )
}

/// A bearing to the whole degree, in `[0, 360)`: 359.6° is 0°.
fn whole_bearing(degrees: f64) -> f64 {
    let rounded = degrees.rem_euclid(360.0).round();
    if rounded >= 360.0 { 0.0 } else { rounded }
}

/// The key a wind given at several heights takes, so the note's options can name `--weather`.
const LEVELS: &str = "levels";

/// A steady wind, compared to a tenth of a meter per second and, unless calm, the whole degree
/// it blows from.
fn steady_wind(speed_m_s: f64, from_deg: f64, shown: (&str, &str)) -> Setting {
    let speed = fixed(speed_m_s, 1);
    if speed == "0.0" {
        return Setting {
            key: "calm".to_owned(),
            text: "calm air".to_owned(),
        };
    }
    Setting {
        key: format!("{speed} {}", fixed(whole_bearing(from_deg), 0)),
        text: format!(
            "a {} m/s ({} mph) wind from {}",
            shown.0,
            mph_figure(speed_m_s),
            shown.1
        ),
    }
}

/// The flight's wind: `--wind` and `--wind-from`, calm without them.
fn flown_wind(flight: &FlightArgs) -> Setting {
    let speed = flight.wind.unwrap_or(0.0);
    steady_wind(
        speed,
        flight.wind_from,
        (&speed.to_string(), &typed_bearing(flight.wind_from)),
    )
}

/// A stored simulation's wind: the multilevel one where the run flew it, else the average one;
/// none where the file gives no speed.
fn stored_wind(conditions: &LaunchConditions) -> Option<Setting> {
    let multilevel = conditions
        .wind_model
        .as_deref()
        .is_some_and(|model| !model.eq_ignore_ascii_case("average"))
        && !conditions.wind_levels.is_empty();
    if multilevel {
        let speeds: Vec<f64> = conditions
            .wind_levels
            .iter()
            .filter_map(|level| level.speed_m_s)
            .collect();
        let heights = conditions.wind_levels.len();
        let low = speeds.iter().copied().fold(f64::INFINITY, f64::min);
        let high = speeds.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let text = if speeds.is_empty() {
            format!("winds given at {heights} heights")
        } else {
            format!(
                "winds given at {heights} heights, {} to {} m/s ({} to {} mph)",
                trimmed(low, 1),
                trimmed(high, 1),
                mph_figure(low),
                mph_figure(high)
            )
        };
        return Some(Setting {
            key: format!("{LEVELS} {heights} {}", text),
            text,
        });
    }
    let speed = conditions.wind_speed_m_s?;
    let from_deg = conditions.wind_from_rad.unwrap_or(0.0).to_degrees();
    Some(steady_wind(
        speed,
        from_deg,
        (&trimmed(speed, 1), &bearing(whole_bearing(from_deg), 0)),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::Parser;

    /// `hpr sim`'s flight options, as typed after the design.
    fn flight(options: &[&str]) -> FlightArgs {
        #[derive(Parser)]
        struct Command {
            #[command(flatten)]
            flight: FlightArgs,
        }
        let mut argv = vec!["hpr", "rocket.ork"];
        argv.extend_from_slice(options);
        Command::try_parse_from(argv).unwrap().flight
    }

    /// OpenRocket's defaults as a 24.12 file stores them: a 1 m vertical rod, 2 m/s from north,
    /// at sea level, for configuration `c1`.
    fn openrocket_default() -> LaunchConditions {
        stored_with(&serde_json::json!({}))
    }

    /// [`openrocket_default`] with `changes`, as the reader's JSON names them: the type is
    /// non-exhaustive, so it is built as a document would give it.
    fn stored_with(changes: &serde_json::Value) -> LaunchConditions {
        let mut conditions = serde_json::json!({
            "configuration": "c1",
            "rod_length_m": 1.0,
            "rod_angle_rad": 0.0,
            "rod_direction_rad": std::f64::consts::FRAC_PI_2,
            "wind_speed_m_s": 2.0,
            "wind_from_rad": 0.0,
            "wind_model": "Average",
            "wind_levels": [],
            "launch_altitude_m": 0.0,
        });
        for (key, value) in changes.as_object().unwrap() {
            conditions[key] = value.clone();
        }
        serde_json::from_value(conditions).unwrap()
    }

    /// Each sentence of `text` with more than 40 words, as `writing.md`'s *Voice* allows a
    /// warning's.
    fn long_sentences(text: &str) -> Vec<String> {
        text.split(". ")
            .filter(|sentence| sentence.split_whitespace().count() > 40)
            .map(str::to_owned)
            .collect()
    }

    #[test]
    fn a_given_wind_is_said_to_be_the_same_at_every_height() {
        let windy = notes(&[], "c1", &flight(&["--wind", "5", "--wind-from", "270"]));
        assert_eq!(windy, vec![ONE_HEIGHT_WIND.to_owned()]);
        // The figures are the notes' medians, and the note points to the profile option.
        assert!(ONE_HEIGHT_WIND.contains("34% to 51% short at midday"));
        assert!(ONE_HEIGHT_WIND.contains("22% to 37% short at midday"));
        assert!(ONE_HEIGHT_WIND.contains("--weather"));
        assert_eq!(long_sentences(ONE_HEIGHT_WIND), Vec::<String>::new());
        // Calm air, given or not, blows at no height: no note.
        assert!(notes(&[], "c1", &flight(&[])).is_empty());
        assert!(notes(&[], "c1", &flight(&["--wind", "0"])).is_empty());
    }

    #[test]
    fn a_stored_launch_other_than_the_flown_one_is_named_beside_it() {
        let stored = stored_with(&serde_json::json!({
            "launch_altitude_m": 1400.0,
            "rod_angle_rad": 5f64.to_radians(),
        }));
        let note = stored_launch(&[stored], "c1", &flight(&[])).unwrap();
        assert_eq!(
            note,
            "the design's stored OpenRocket simulation of this configuration sets a launch HPR \
             Sim doesn't fly. Its site is 1400 m (4593 ft) above sea level; this flight's is 0 m \
             (0 ft). Its rod is 1 m (3.3 ft) long; this flight's rail is 1.5 m (4.9 ft). Its rod \
             stands 85° above the horizon, leaning toward 090° T; this flight's rail stands \
             vertical. It flies a 2 m/s (4 mph) wind from 000° T; this flight flies calm air. \
             Give --elevation, --rail-length, --inclination, --heading, --wind and --wind-from \
             to fly it"
        );
        assert_eq!(long_sentences(&note), Vec::<String>::new());
    }

    #[test]
    fn a_stored_launch_flown_as_stored_has_no_note() {
        let stored = stored_with(&serde_json::json!({
            "launch_altitude_m": 1219.2,
            "rod_length_m": 2.4384,
            "rod_angle_rad": 5f64.to_radians(),
            "rod_direction_rad": 270f64.to_radians(),
            "wind_speed_m_s": 4.0,
            "wind_from_rad": 270f64.to_radians(),
        }));
        // Each part as the note would print it: the meter, the centimeter, the tenth of a
        // degree, the tenth of a meter per second and the whole degree.
        let flown = flight(&[
            "--elevation",
            "1219",
            "--rail-length",
            "2.44",
            "--inclination",
            "85",
            "--heading",
            "270.2",
            "--wind",
            "4.04",
            "--wind-from",
            "269.6",
        ]);
        assert_eq!(
            stored_launch(std::slice::from_ref(&stored), "c1", &flown),
            None
        );
        // One step past the print is a difference.
        let off = flight(&[
            "--elevation",
            "1219",
            "--rail-length",
            "2.44",
            "--inclination",
            "85",
            "--heading",
            "270.2",
            "--wind",
            "4.06",
            "--wind-from",
            "269.6",
        ]);
        let note = stored_launch(std::slice::from_ref(&stored), "c1", &off).unwrap();
        assert!(
            note.contains(
                "It flies a 4 m/s (9 mph) wind from 270° T; this flight flies a 4.06 m/s (9 mph) \
                 wind from 269.6° T."
            ),
            "{note}"
        );
        assert!(!note.contains("site"), "{note}");
        assert!(
            note.ends_with("Give --wind and --wind-from to fly it"),
            "{note}"
        );
        // A rail leaning the same angle another way is a difference too.
        let turned = flight(&[
            "--elevation",
            "1219",
            "--rail-length",
            "2.44",
            "--inclination",
            "85",
            "--heading",
            "250",
            "--wind",
            "4.04",
            "--wind-from",
            "269.6",
        ]);
        let note = stored_launch(&[stored], "c1", &turned).unwrap();
        assert!(
            note.contains(
                "Its rod stands 85° above the horizon, leaning toward 270° T; this flight's rail \
                 stands 85° above the horizon, leaning toward 250° T."
            ),
            "{note}"
        );
        assert!(
            note.ends_with("Give --inclination and --heading to fly it"),
            "{note}"
        );
    }

    #[test]
    fn the_configuration_flown_picks_the_simulations_compared() {
        let here = stored_with(&serde_json::json!({ "launch_altitude_m": 1400.0 }));
        let other = stored_with(&serde_json::json!({
            "configuration": "c2",
            "launch_altitude_m": 600.0,
        }));
        let flown = flight(&["--rail-length", "1", "--wind", "2"]);
        let note = stored_launch(&[here.clone(), other.clone()], "c1", &flown).unwrap();
        assert!(note.contains("1400 m"), "{note}");
        assert!(!note.contains("600 m"), "{note}");
        // A configuration none names, as `--motor` makes on a design with none: every one.
        let note = stored_launch(&[here, other], "made", &flown).unwrap();
        assert!(
            note.starts_with("the design's 2 stored OpenRocket simulations set a launch"),
            "{note}"
        );
        assert!(
            note.contains("Their sites are 1400 m (4593 ft) or 600 m (1969 ft) above sea level"),
            "{note}"
        );
        // A design with none stored has nothing to name.
        assert_eq!(stored_launch(&[], "c1", &flown), None);
    }

    #[test]
    fn a_weather_profile_takes_the_wind_out_of_the_comparison() {
        let flown = flight(&["--weather", "day.json", "--rail-length", "1"]);
        assert_eq!(stored_launch(&[openrocket_default()], "c1", &flown), None);
        // Its wind note is the profile's: none is given with `--wind`.
        assert!(notes(&[openrocket_default()], "c1", &flown).is_empty());
    }

    #[test]
    fn a_stored_wind_by_height_asks_for_a_profile() {
        let level = |altitude_m: f64, speed_m_s: f64| {
            serde_json::json!({
                "altitude_m": altitude_m,
                "speed_m_s": speed_m_s,
                "from_rad": 0.0,
                "standard_deviation_m_s": null,
            })
        };
        let stored = stored_with(&serde_json::json!({
            "wind_model": "MultiLevel",
            "wind_levels": [level(0.0, 2.0), level(500.0, 6.5), level(1000.0, 9.0)],
        }));
        let note = stored_launch(&[stored], "c1", &flight(&["--rail-length", "1"])).unwrap();
        assert!(
            note.contains(
                "It flies winds given at 3 heights, 2 to 9 m/s (4 to 20 mph); this flight flies \
                 calm air."
            ),
            "{note}"
        );
        assert!(note.ends_with("Give --weather to fly it"), "{note}");
    }

    #[test]
    fn a_rod_leaning_back_is_named_by_where_it_leans() {
        let stored = stored_with(&serde_json::json!({
            "rod_angle_rad": -(10f64.to_radians()),
            "rod_direction_rad": 90f64.to_radians(),
        }));
        let note = stored_launch(
            &[stored],
            "c1",
            &flight(&["--rail-length", "1", "--wind", "2"]),
        )
        .unwrap();
        assert!(
            note.contains("Its rod stands 80° above the horizon, leaning toward 270° T"),
            "{note}"
        );
    }

    #[test]
    fn many_stored_values_stay_within_a_sentence() {
        let stored: Vec<LaunchConditions> = (0..5)
            .map(|i| {
                let i = f64::from(i);
                stored_with(&serde_json::json!({
                    "launch_altitude_m": 1000.0 + 111.0 * i,
                    "rod_length_m": 1.0 + 0.37 * i,
                    "rod_angle_rad": (3.3 + i).to_radians(),
                    "rod_direction_rad": (123.0 + 20.0 * i).to_radians(),
                    "wind_speed_m_s": 2.25 + i,
                    "wind_from_rad": (211.0 + i).to_radians(),
                }))
            })
            .collect();
        let flown = flight(&[
            "--elevation",
            "1399.5",
            "--rail-length",
            "2.4384",
            "--inclination",
            "84.5",
            "--heading",
            "247.5",
            "--wind",
            "12.25",
            "--wind-from",
            "292.5",
        ]);
        let note = stored_launch(&stored, "c1", &flown).unwrap();
        assert!(note.contains("or 3 others"), "{note}");
        assert_eq!(long_sentences(&note), Vec::<String>::new(), "{note}");
    }
}
