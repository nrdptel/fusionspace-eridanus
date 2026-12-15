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

/// The note on a wind `--wind` gives. Medians of one dual-deploy descent's drift from a reading
/// flown at every height, against the drift in the measured profile, by site group, at open-land
/// sites; hours are local daylight time, each named by its start:
///
/// - a 2 m reading: 34–51% short from 12 to 16 h and 49–59% at 9 h
///   (`docs/research/launch-hour-wind-profiles-by-hour.md` §4);
/// - a 10 m reading: 22–37% short from 12 to 16 h, 1 − 1/R for the drift ratio R = 1.28–1.58
///   (the same note's summary).
///
/// Each is for April to September with 3 m/s or more at 10 m (the note's method). Desert shrub
/// falls inside the first range (`docs/research/playa-wind-step.md` §6). A clay
/// playa's figure, 15–40%, is lower and not quoted: said of other fields, it understates the
/// shortfall.
pub(crate) const ONE_HEIGHT_WIND: &str = "the wind is flown at one speed at every height, but by \
     day it blows harder aloft than at the field. Measured over open land, a handheld reading near \
     2 m (6.6 ft) flown so puts a dual-deploy descent's drift 34% to 51% short from noon to 5 p.m. \
     From 9 to 10 a.m. it is 49% to 59% short. A 10 m (33 ft) reading, as airports report, puts it \
     22% to 37% short from noon to 5 p.m. These are the sites' medians from April to September, \
     with 3 m/s (7 mph) or more at 10 m (33 ft). --weather flies a forecast's or a sounding's winds \
     by height, as hpr weather writes them";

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

/// One part of a launch as the note prints it. Its `key` holds the figures the note prints, so a
/// difference finer than the print is none ([`same`]).
#[derive(Debug, Clone, PartialEq)]
struct Setting {
    key: String,
    text: String,
}

/// The end of a stored setting's key whose direction the file doesn't give: the rest is
/// compared, the direction isn't.
const NO_DIRECTION: &str = " ?";

/// Whether a stored setting is the flown one, as far as the file gives it: the same key, or,
/// where the file gives no direction, the same figures before it.
fn same(stored: &Setting, flown: &Setting) -> bool {
    stored.key == flown.key
        || stored
            .key
            .strip_suffix(NO_DIRECTION)
            .is_some_and(|given| flown.key.starts_with(&format!("{given} ")))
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
/// every one where none names it (a configuration `--motor` made, or one the file stored no
/// simulation of); none, where the design stores none. A direction the file doesn't give is
/// said so and not compared. With `--weather` the wind isn't compared: the profile's winds are
/// the ones asked for. OpenRocket's turbulence, atmosphere and site coordinates aren't compared.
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
                        conditions.rod_direction_rad,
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
        if stored.iter().all(|setting| same(setting, &part.flown)) {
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
        "the design's {simulations}{whose} {sets} a launch HPR Sim doesn't fly. {} {} {} {}",
        sentences.join(" "),
        and_list(&options),
        if options.len() == 1 { "sets" } else { "set" },
        if sentences.len() == 1 { "it" } else { "them" }
    ))
}

/// The settings named one after another: `A`, `A or B`, or `A, B or 3 more`, so that a
/// sentence of them stays short.
fn alternatives(settings: &[Setting]) -> String {
    match settings {
        [] => String::new(),
        [one] => one.text.clone(),
        [one, two] => format!("{} or {}", one.text, two.text),
        [one, two, rest @ ..] => format!("{}, {} or {} more", one.text, two.text, rest.len()),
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
/// stands vertical, the whole degree it leans toward; `heading_deg` is `None` where the file
/// doesn't give it.
fn tilt(inclination_deg: f64, heading_deg: Option<f64>, shown: (&str, &str)) -> Setting {
    let angle = fixed(inclination_deg, 1);
    if angle == "90.0" {
        return Setting {
            key: angle,
            text: "vertical".to_owned(),
        };
    }
    match heading_deg {
        Some(heading) => Setting {
            key: format!("{angle} {}", fixed(whole_bearing(heading), 0)),
            text: format!("{}° above the horizon, leaning toward {}", shown.0, shown.1),
        },
        None => Setting {
            key: format!("{angle}{NO_DIRECTION}"),
            text: format!("{}° above the horizon, heading not given", shown.0),
        },
    }
}

/// The flight's rail: `--inclination` and `--heading`, as the launch line prints them.
fn flown_tilt(flight: &FlightArgs) -> Setting {
    let inclination = flight.inclination.unwrap_or(90.0);
    let heading = flight.heading.unwrap_or(0.0);
    tilt(
        inclination,
        Some(heading),
        (&inclination.to_string(), &typed_bearing(heading)),
    )
}

/// A stored rod: OpenRocket's angle from the vertical, rad, toward a compass bearing, rad, where
/// the file gives one. A negative angle leans the other way.
fn stored_tilt(angle_rad: f64, direction_rad: Option<f64>) -> Setting {
    let (angle_deg, turn_deg) = if angle_rad < 0.0 {
        (-angle_rad.to_degrees(), 180.0)
    } else {
        (angle_rad.to_degrees(), 0.0)
    };
    let toward_deg =
        direction_rad.map(|direction| whole_bearing(direction.to_degrees() + turn_deg));
    let inclination = 90.0 - angle_deg;
    tilt(
        inclination,
        toward_deg,
        (
            &trimmed(inclination, 1),
            &toward_deg.map_or_else(String::new, |toward| bearing(toward, 0)),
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

/// The key of calm air.
const CALM: &str = "calm";

/// A steady wind, compared to a tenth of a meter per second and, unless calm, the whole degree
/// it blows from; `from_deg` is `None` where the file doesn't give it.
fn steady_wind(speed_m_s: f64, from_deg: Option<f64>, shown: (&str, &str)) -> Setting {
    let speed = fixed(speed_m_s, 1);
    if speed == "0.0" {
        return Setting {
            key: CALM.to_owned(),
            text: "calm air".to_owned(),
        };
    }
    let wind = format!("a {} m/s ({} mph) wind", shown.0, mph_figure(speed_m_s));
    match from_deg {
        Some(from) => Setting {
            key: format!("{speed} {}", fixed(whole_bearing(from), 0)),
            text: format!("{wind} from {}", shown.1),
        },
        None => Setting {
            key: format!("{speed}{NO_DIRECTION}"),
            text: format!("{wind}, direction not given"),
        },
    }
}

/// The flight's wind: `--wind` and `--wind-from`, calm without them. A wind given is named as
/// typed even where it rounds to calm, as the launch line names it.
fn flown_wind(flight: &FlightArgs) -> Setting {
    let speed = flight.wind.unwrap_or(0.0);
    let shown = (speed.to_string(), typed_bearing(flight.wind_from));
    let mut setting = steady_wind(speed, Some(flight.wind_from), (&shown.0, &shown.1));
    if speed > 0.0 && setting.key == CALM {
        setting.text = format!(
            "a {} m/s ({} mph) wind from {}",
            shown.0,
            mph_figure(speed),
            shown.1
        );
    }
    setting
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
        // Calm at every level is calm air, whichever wind holds it.
        if !speeds.is_empty() && fixed(high, 1) == "0.0" {
            return Some(steady_wind(0.0, None, ("0", "")));
        }
        let text = if speeds.is_empty() {
            "winds by height".to_owned()
        } else {
            format!(
                "winds by height, {} to {} m/s ({} to {} mph)",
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
    let from_deg = conditions
        .wind_from_rad
        .map(|from| whole_bearing(from.to_degrees()));
    Some(steady_wind(
        speed,
        from_deg,
        (
            &trimmed(speed, 1),
            &from_deg.map_or_else(String::new, |from| bearing(from, 0)),
        ),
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

    /// A stored simulation of configuration `c1`: a 1 m vertical rod, toward the east were it
    /// tilted, and a 2 m/s wind from the north, at sea level.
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
        assert!(ONE_HEIGHT_WIND.contains("34% to 51% short from noon to 5 p.m."));
        assert!(ONE_HEIGHT_WIND.contains("From 9 to 10 a.m. it is 49% to 59% short."));
        assert!(ONE_HEIGHT_WIND.contains("22% to 37% short from noon to 5 p.m."));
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
             --elevation, --rail-length, --inclination, --heading, --wind and --wind-from set \
             them"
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
        assert!(note.ends_with("--wind and --wind-from set it"), "{note}");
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
            note.ends_with("--inclination and --heading set it"),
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
                "It flies winds by height, 2 to 9 m/s (4 to 20 mph); this flight flies calm air."
            ),
            "{note}"
        );
        assert!(note.ends_with("--weather sets it"), "{note}");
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
        assert!(note.contains("or 3 more"), "{note}");
        assert_eq!(long_sentences(&note), Vec::<String>::new(), "{note}");
    }

    #[test]
    fn a_direction_the_file_doesnt_give_is_said_so_and_not_compared() {
        let stored = stored_with(&serde_json::json!({
            "rod_angle_rad": 5f64.to_radians(),
            "rod_direction_rad": null,
            "wind_speed_m_s": 3.0,
            "wind_from_rad": null,
        }));
        // The same angle and speed, any direction: nothing the file gives differs.
        let flown = flight(&[
            "--rail-length",
            "1",
            "--inclination",
            "85",
            "--heading",
            "123",
            "--wind",
            "3",
            "--wind-from",
            "321",
        ]);
        assert_eq!(
            stored_launch(std::slice::from_ref(&stored), "c1", &flown),
            None
        );
        // Another angle and speed: named, with no direction made up for the file.
        let note = stored_launch(&[stored], "c1", &flight(&["--rail-length", "1"])).unwrap();
        assert!(
            note.contains(
                "Its rod stands 85° above the horizon, heading not given; this flight's rail \
                 stands vertical."
            ),
            "{note}"
        );
        assert!(
            note.contains(
                "It flies a 3 m/s (7 mph) wind, direction not given; this flight flies calm air."
            ),
            "{note}"
        );
        assert!(!note.contains("000°"), "{note}");
    }

    #[test]
    fn winds_by_height_stay_within_a_sentence_and_calm_ones_are_calm() {
        let level = |altitude_m: f64, speed_m_s: f64| {
            serde_json::json!({
                "altitude_m": altitude_m,
                "speed_m_s": speed_m_s,
                "from_rad": 0.0,
                "standard_deviation_m_s": null,
            })
        };
        let by_height = |top_m_s: f64| {
            stored_with(&serde_json::json!({
                "wind_model": "MultiLevel",
                "wind_levels": [level(0.0, 1.25), level(500.0, 6.5), level(1000.0, top_m_s)],
            }))
        };
        let stored: Vec<LaunchConditions> = [9.75, 12.25, 17.75, 23.25]
            .into_iter()
            .map(by_height)
            .collect();
        let flown = flight(&[
            "--rail-length",
            "1",
            "--wind",
            "12.25",
            "--wind-from",
            "292.5",
        ]);
        for count in 2..=4 {
            let note = stored_launch(&stored[..count], "c1", &flown).unwrap();
            assert_eq!(long_sentences(&note), Vec::<String>::new(), "{note}");
        }
        // Three: the third is counted, in the singular.
        let note = stored_launch(&stored[..3], "c1", &flown).unwrap();
        assert!(note.contains(" or 1 more; this flight flies"), "{note}");
        // Calm at every level is calm air: flown calm, nothing differs.
        let calm = stored_with(&serde_json::json!({
            "wind_model": "MultiLevel",
            "wind_levels": [level(0.0, 0.0), level(800.0, 0.0)],
        }));
        assert_eq!(
            stored_launch(&[calm], "c1", &flight(&["--rail-length", "1"])),
            None
        );
    }

    #[test]
    fn a_light_wind_given_is_named_as_typed() {
        let stored = stored_with(&serde_json::json!({ "wind_speed_m_s": 0.0 }));
        let note = stored_launch(
            &[stored],
            "c1",
            &flight(&["--wind", "0.04", "--wind-from", "90", "--elevation", "100"]),
        )
        .unwrap();
        // Compared, it rounds to the file's calm; named, it is the wind the launch line names.
        assert!(!note.contains("It flies"), "{note}");
        let flown = flown_wind(&flight(&["--wind", "0.04", "--wind-from", "90"]));
        assert_eq!(flown.text, "a 0.04 m/s (0 mph) wind from 090° T");
        assert_eq!(flown.key, CALM);
    }
}
