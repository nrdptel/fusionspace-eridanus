//! `hpr analyze --ghost`: the logs' trajectories written as JSON, CZML or glTF
//! (`hpr_flightdata::ghost`), and with `--design` the simulated flight beside them
//! (`hpr_forensics::ghost`, [ADR-480][adr-480]).
//!
//! [adr-480]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0480-a-simulated-track-in-a-ghost-file.md

use std::path::{Component, Path};

use hpr::compare::{self as library, GhostRefused, Said};
use hpr::hpr_flightdata::ghost::{self, Ghost, Input, StatedPad, UpFrom};
use hpr::hpr_flightdata::log::FlightLog;
use hpr::hpr_flightdata::readings::Readings;
use hpr::hpr_forensics::ghost::{BesideError, receivers_first_height_m};
use hpr::hpr_forensics::residuals::HeightKind;

use super::AnalyzeArgs;
use crate::Failure;
use crate::compare::{self, CompareArgs, HeightReads};
use crate::output::SiteFrom;
use crate::sim::{FlightArgs, Setup, file_name, flight_refused, same_file};
use crate::typed::as_given;
use crate::units::fixed;

/// What `hpr analyze --help` puts the simulated flight's options under.
pub(crate) const BESIDE_HEADING: &str = "The simulated flight in the ghost file";

/// What a refusal says where the day's air or its profile needs the field's height.
const GIVE_THE_HEIGHT: &str = "give the field's height above sea level in meters with --elevation";

/// The options of a launch that `hpr analyze` has already, for the log's own readings: the day's
/// air at the pad. They fly the simulated flight too.
const SHARED: [&str; 2] = ["temperature", "pressure"];

/// The flight `--design` lays beside the logs in a ghost file: the design and the launch as `hpr
/// sim` takes them, but the design by its option, since the places after `hpr analyze` are the
/// logs'. Every other option needs `--design`.
#[derive(Debug, Clone, Default)]
pub struct Beside {
    /// The flight; `None` without `--design`.
    pub flight: Option<FlightArgs>,
    /// Whether `--latitude` and `--longitude` give it a site, so that it isn't the pad's.
    site_given: bool,
    /// Whether `--elevation` gives the site's height, so that it isn't the pad's.
    elevation_given: bool,
}

impl clap::Args for Beside {
    fn augment_args(command: clap::Command) -> clap::Command {
        let launch = FlightArgs::augment_args(clap::Command::new("launch"));
        let options: Vec<clap::Arg> = launch
            .get_arguments()
            .filter(|option| !SHARED.contains(&option.get_id().as_str()))
            .cloned()
            .enumerate()
            .map(|(place, option)| {
                // The design first, then the rest as `hpr sim --help` lists them.
                let place = if option.get_id() == "design" {
                    0
                } else {
                    place + 1
                };
                let option = option.help_heading(BESIDE_HEADING).display_order(place);
                match option.get_id().as_str() {
                    "design" => option
                        .long("design")
                        .value_name("FILE")
                        .required(false)
                        .requires("ghost")
                        .conflicts_with_all(["stages", "record", "print_mapping"])
                        .help(
                            "Lay this design's simulated flight beside the logs in the ghost \
                             file, as one more track, marked as simulated: an OpenRocket .ork \
                             file, an HPR design (.hpr, or .hprz with its attachments), or a \
                             rocket described in JSON (.json). Its launch takes the options below",
                        ),
                    // The pad --pad states is the flight's launch site as well. One of the two alone
                    // would leave the other at 0, thousands of kilometers off, and not say so.
                    // Without it the flight launches from the pad, which 0 wouldn't say.
                    "latitude" => option
                        .requires("design")
                        .requires("longitude")
                        .conflicts_with("pad")
                        .hide_default_value(true)
                        .help(
                            "The launch site's latitude, degrees north (south is negative), with \
                             --longitude. Without them, the pad's",
                        ),
                    "longitude" => option
                        .requires("design")
                        .requires("latitude")
                        .conflicts_with("pad")
                        .hide_default_value(true)
                        .help(
                            "The launch site's longitude, degrees east (west is negative), with \
                             --latitude. Without them, the pad's",
                        ),
                    "elevation" => option.requires("design").hide_default_value(true).help(
                        "The launch site's height above sea level, m. Without it, the height --pad \
                             states, or else sea level. A log's own height isn't taken, as it may be \
                             one in flight",
                    ),
                    "weather" => option.requires("design").conflicts_with_all(SHARED),
                    _ => option.requires("design"),
                }
            })
            .collect();
        command.args(options)
    }

    fn augment_args_for_update(command: clap::Command) -> clap::Command {
        Self::augment_args(command)
    }
}

impl clap::FromArgMatches for Beside {
    fn from_arg_matches(matches: &clap::ArgMatches) -> Result<Self, clap::Error> {
        let given = |option: &str| {
            matches.value_source(option) == Some(clap::parser::ValueSource::CommandLine)
        };
        Ok(Self {
            site_given: given("latitude") && given("longitude"),
            elevation_given: given("elevation"),
            flight: matches
                .contains_id("design")
                .then(|| FlightArgs::from_arg_matches(matches))
                .transpose()?,
        })
    }

    fn update_from_arg_matches(&mut self, matches: &clap::ArgMatches) -> Result<(), clap::Error> {
        *self = Self::from_arg_matches(matches)?;
        Ok(())
    }
}

/// A ghost file's format.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Format {
    Json,
    Czml,
    Gltf,
}

impl Format {
    /// The format the path's extension names.
    fn of(path: &str) -> Option<Self> {
        let extension = Path::new(path).extension()?.to_str()?.to_ascii_lowercase();
        match extension.as_str() {
            "json" => Some(Self::Json),
            "czml" => Some(Self::Czml),
            "gltf" => Some(Self::Gltf),
            _ => None,
        }
    }

    /// How a person calls it.
    fn name(self) -> &'static str {
        match self {
            Self::Json => "JSON",
            Self::Czml => "CZML",
            Self::Gltf => "glTF",
        }
    }
}

/// Refuses a ghost path no format matches, or one this run reads, or a pad that isn't one, before
/// any log is read.
pub(super) fn check_paths(args: &AnalyzeArgs) -> Result<(), Failure> {
    let read: Vec<_> = std::iter::once(&args.log)
        .chain(&args.with)
        .chain(&args.mapping)
        .chain(&args.layout)
        .chain(&args.fip_header)
        .map(|path| same_file(path))
        .chain(args.beside.flight.iter().flat_map(crate::sim::read_files))
        .collect();
    for path in &args.ghost {
        let shown = crate::printable(path);
        if Format::of(path).is_none() {
            return Err(Failure::helped(
                format!("{shown}: a ghost file's extension picks its format"),
                "name it .json, .czml or .gltf".to_owned(),
            ));
        }
        if read.contains(&same_file(path)) {
            return Err(Failure::helped(
                format!("{shown}: this run reads that file, and --ghost would write over it"),
                "give --ghost a file of its own".to_owned(),
            ));
        }
    }
    stated_pad(args).map(|_| ())
}

/// The pad `--pad` states.
fn stated_pad(args: &AnalyzeArgs) -> Result<Option<StatedPad>, Failure> {
    let Some(text) = &args.pad else {
        return Ok(None);
    };
    let refused = || {
        Failure::helped(
            format!("--pad {}: not a place", crate::printable(text)),
            "give latitude,longitude in degrees, then the height in meters if you know it, as \
             39.39,-8.29,120"
                .to_owned(),
        )
    };
    let numbers = text
        .split(',')
        .map(|part| part.trim().parse::<f64>().map_err(|_| refused()))
        .collect::<Result<Vec<f64>, Failure>>()?;
    let (latitude_deg, longitude_deg, height_m) = match numbers.as_slice() {
        [lat, lon] => (*lat, *lon, None),
        [lat, lon, height] => (*lat, *lon, Some(*height)),
        _ => return Err(refused()),
    };
    if !(latitude_deg.abs() <= 90.0 && longitude_deg.abs() <= 180.0)
        || height_m
            .is_some_and(|height| height.is_nan() || height.abs() > ghost::PAD_HEIGHT_LIMIT_M)
    {
        return Err(refused());
    }
    Ok(Some(StatedPad {
        latitude_deg,
        longitude_deg,
        height_m,
    }))
}

/// A ghost that can't be laid out or drawn, as the caller reads it.
fn refused(error: ghost::GhostError) -> Failure {
    Failure::helped(
        crate::printable(&error.to_string()),
        "a ghost file needs a height or a GNSS track, and logs that share a liftoff; lay a log \
         with none out alone"
            .to_owned(),
    )
}

/// The bytes of `ghost` in `format`.
fn written(ghost: &Ghost, format: Format) -> Result<String, Failure> {
    match format {
        Format::Json => {
            let mut bytes = Vec::new();
            crate::write_json(&mut bytes, ghost).map_err(Failure::Output)?;
            String::from_utf8(bytes).map_err(|error| Failure::Output(std::io::Error::other(error)))
        }
        Format::Czml => ghost.to_czml().map_err(refused),
        Format::Gltf => ghost.to_gltf().map_err(refused),
    }
}

/// Each log's track name: its file's name, or, where logs share it, as many of the folders above
/// it as tell it apart from the others, joined by `/` (#1093). Only a path's named parts count, so
/// paths whose folders match (one given twice, or `x.csv` and `../x.csv`) are numbered in the
/// order given: `x.csv (1)`, `x.csv (2)`.
fn track_names(paths: &[&str]) -> Vec<String> {
    let parts: Vec<Vec<String>> = paths
        .iter()
        .map(|path| {
            Path::new(path)
                .components()
                .filter_map(|part| match part {
                    Component::Normal(part) => Some(part.to_string_lossy().into_owned()),
                    _ => None,
                })
                .collect()
        })
        .collect();
    let name = |index: usize, depth: usize| -> String {
        let part = &parts[index];
        if part.is_empty() {
            paths[index].to_owned()
        } else {
            part[part.len().saturating_sub(depth)..].join("/")
        }
    };
    let mut depth = vec![1; paths.len()];
    loop {
        let names: Vec<String> = (0..paths.len()).map(|i| name(i, depth[i])).collect();
        let clashes = |i: usize| (0..names.len()).any(|j| j != i && names[j] == names[i]);
        let mut grew = false;
        for (i, depth) in depth.iter_mut().enumerate() {
            if clashes(i) && *depth < parts[i].len() {
                *depth += 1;
                grew = true;
            }
        }
        if grew {
            continue;
        }
        // What still clashes is paths whose named parts match.
        return names
            .iter()
            .enumerate()
            .map(|(i, name)| {
                if clashes(i) {
                    let order = names[..=i].iter().filter(|n| *n == name).count();
                    format!("{name} ({order})")
                } else {
                    name.clone()
                }
            })
            .collect();
    }
}

/// What writing the `--ghost` files tells the caller.
#[derive(Debug, Default)]
pub(super) struct Written {
    /// One note a file written.
    pub(super) lines: Vec<String>,
    /// The known issues the files' tracks meet ([`ghost::issues`]), one warning each, after
    /// `ghost, ` (and `log n, ` before it where several logs are written together), in the order
    /// of the logs.
    pub(super) warnings: Vec<String>,
}

/// The logs laid out with the simulated flight `--design` asks for, and what to tell the caller
/// of it: notes, then warnings.
struct Laid {
    ghost: Ghost,
    notes: Vec<String>,
    warnings: Vec<String>,
}

/// Flies `flight` from the pad the logs or `--pad` give, unless --latitude and --longitude give
/// another site or --elevation another height, and lays it beside the logs `inputs`.
fn beside(
    args: &AnalyzeArgs,
    flight: &FlightArgs,
    inputs: &[Input<'_>],
    pad: Option<StatedPad>,
) -> Result<Laid, Failure> {
    let mut flight = flight.clone();
    let mut notes = Vec::new();
    // As `hpr compare` places its flight (`compare::sited`), but from every log's fixes or --pad.
    let alone = ghost::build(inputs, pad).map_err(refused)?;
    if !args.beside.site_given {
        flight.latitude = alone.pad.latitude_deg.unwrap_or(0.0);
        flight.longitude = alone.pad.longitude_deg.unwrap_or(0.0);
    }
    let stated_m = pad.and_then(|pad| pad.height_m);
    let height_given = args.beside.elevation_given || stated_m.is_some();
    if !args.beside.elevation_given {
        if let Some(height_m) = stated_m {
            flight.elevation = height_m;
            notes.push(format!(
                "ghost: the simulated flight is launched from {} m, the pad's height as --pad states \
                 it, taken as above sea level. --elevation gives another",
                fixed(height_m, 0)
            ));
        } else {
            // A pressure that isn't sea level's says that the field is high, and its refusal would
            // blame a height no one gave.
            if let Some(hpa) = flight.pressure
                && compare::entered(None, Some(hpa), 0.0).is_err()
            {
                return Err(Failure::helped(
                    format!(
                        "--pressure {}: the field's height isn't given, and that isn't the air's \
                         pressure at sea level",
                        as_given(hpa)
                    ),
                    GIVE_THE_HEIGHT,
                ));
            }
            // No height of a log's is flown from, as it may be one in flight: whoever was there can
            // say (`receivers_first_height_m`). With the pad's own pressure the air is nearly right.
            let reads_low = if flight.pressure.is_none() {
                ", so from a high field its apogee reads low"
            } else {
                ""
            };
            let give = receivers_first_height_m(inputs, &alone).map_or_else(
                || "Give it with --elevation".to_owned(),
                |read_m| {
                    let read_m = fixed(read_m, 0);
                    format!(
                        "The receiver's first height is {read_m} m. If the rocket stood on the pad \
                         there, give --elevation={read_m}"
                    )
                },
            );
            notes.push(format!(
                "ghost: the simulated flight is launched from sea level, as the field's height isn't \
                 given{reads_low}. {give}"
            ));
        }
    }
    let setup = Setup::read(&flight).map_err(|failure| match failure {
        Failure::Helped { message, help } => {
            // Without a height given, the 0 that a profile's refusal blames is no one's.
            match message.strip_prefix("--elevation 0: the site") {
                Some(rest) if !height_given => Failure::helped(
                    format!("--weather: sea level{rest}, and the field's height isn't given"),
                    GIVE_THE_HEIGHT,
                ),
                _ => Failure::Helped { message, help },
            }
        }
        other => other,
    })?;
    let given = CompareArgs {
        log: args.log.clone(),
        flight: flight.clone(),
        mapping: None,
        layout: None,
        sheet: None,
        height_reads: args.height_reads,
        recording: None,
        plot: None,
        launch_time: None,
    };
    let Some(first) = inputs.first() else {
        return Err(refused(ghost::GhostError::NoLogs));
    };
    let site = compare::Site {
        from: SiteFrom::Given,
    };
    let day = compare::launch_day(&given, (first.log, first.read), &flight, &setup, &site)?;
    let (environment, air) = day.as_ref().map_or(
        (&setup.designed, "the 1976 standard atmosphere and no wind"),
        |day| (&day.environment, day.said.as_str()),
    );
    let shown = crate::printable(&flight.design);
    let flown =
        library::fly(&setup.builder_in(environment, &flight)).map_err(|error| match error {
            library::Refused::Flight(error) => flight_refused(&error, &flight),
            other => Failure::helped(
                format!("{shown}: {other}"),
                "`hpr sim` with the same options shows what it flew",
            ),
        })?;
    let name = file_name(&flight.design);
    // What the launch was let off, which the file alone couldn't show.
    let let_off: Vec<&str> = [
        (flight.accept_design_errors, "--accept-design-errors"),
        (flight.no_tip_off, "--no-tip-off"),
    ]
    .into_iter()
    .filter_map(|(given, option)| given.then_some(option))
    .collect();
    let mut design = format!("{name}, {}", setup.configuration_label);
    if !let_off.is_empty() {
        design = format!("{design}, flown with {}", let_off.join(" and "));
    }
    let said = Said {
        name: &name,
        design: &design,
        air,
    };
    let stated = args.height_reads.map(|reads| match reads {
        HeightReads::Barometer => HeightKind::Barometric,
        HeightReads::HeightClimbed => HeightKind::Geometric,
    });
    let ghost = flown
        .ghost(inputs, pad, &said, stated)
        .map_err(|error| match error {
            GhostRefused::Beside(BesideError::Ghost(error)) => refused(error),
            GhostRefused::Unstable => Failure::helped(
                format!("{shown}: {error}"),
                "`hpr sim` with the same options gives its stability; without --design, the ghost \
                 file holds the logs alone",
            ),
            other => Failure::helped(
                format!("{shown}: {other}"),
                "`hpr sim` with the same options shows what it flew; the flight must leave the pad",
            ),
        })?;
    let simulated = ghost.tracks.last().and_then(|track| {
        let simulated = track.simulated.as_ref()?;
        Some((&track.name, track.up_from, simulated))
    });
    let mut cautions = Vec::new();
    if let Some((name, up_from, simulated)) = simulated {
        notes.push(format!(
            "ghost: the track {name} is HPR Sim's model of the flight, not a measurement ({})",
            crate::trust::ACCURACY_URL
        ));
        notes.extend(
            simulated
                .assumed
                .iter()
                .map(|assumed| format!("ghost: {assumed}")),
        );
        if args.height_reads.is_none() && up_from == UpFrom::SimulatedBarometer {
            notes.push(
                "ghost: the log's main altitude, or a column you mapped, is taken as a \
                 barometer's. Give --height-reads height-climbed for a GPS receiver's"
                    .to_owned(),
            );
        }
        cautions.extend(
            simulated
                .cautions
                .iter()
                .map(|caution| format!("ghost: {caution}")),
        );
    }
    if flight.wind.is_some_and(|speed| speed > 0.0) {
        notes.push(format!(
            "ghost, simulated flight: {}",
            crate::launch_notes::one_height_wind()
        ));
    }
    let of_the_flight = |words: &String| format!("ghost, simulated flight: {words}");
    notes.extend(setup.read.notes.iter().map(of_the_flight));
    let beyond = crate::sim::beyond_profile(
        flight.weather.as_deref(),
        flown.flight().beyond_tables(),
        "the simulated flight",
    );
    let warnings = setup
        .read
        .warnings
        .iter()
        .chain(&beyond)
        .map(|warning| {
            format!(
                "ghost, simulated flight, {}, {}",
                warning.at, warning.message
            )
        })
        .chain(cautions)
        .chain(
            crate::sim::issue_documents(
                flown.flight().issue_warnings(),
                flown.flight().apogee_time_s(),
            )
            .iter()
            .map(|issue| {
                format!(
                    "ghost, simulated flight, {}",
                    crate::sim_text::issue_words(issue)
                )
            }),
        )
        .collect();
    Ok(Laid {
        ghost,
        notes,
        warnings,
    })
}

/// Writes each `--ghost` file; the lines to tell the caller, one a file, and the warnings of
/// the known issues its tracks meet.
pub(super) fn write(
    args: &AnalyzeArgs,
    logs: &[(&str, &FlightLog, &Readings)],
) -> Result<Written, Failure> {
    if args.ghost.is_empty() {
        return Ok(Written::default());
    }
    let paths: Vec<&str> = logs.iter().map(|(path, _, _)| *path).collect();
    let names = track_names(&paths);
    let inputs: Vec<Input<'_>> = logs
        .iter()
        .zip(&names)
        .map(|((_, log, read), name)| Input {
            name: name.as_str(),
            log,
            read,
        })
        .collect();
    let pad = stated_pad(args)?;
    let Laid {
        ghost: built,
        notes,
        warnings: of_the_flight,
    } = match &args.beside.flight {
        Some(flight) => beside(args, flight, &inputs, pad)?,
        None => Laid {
            ghost: ghost::build(&inputs, pad).map_err(refused)?,
            notes: Vec::new(),
            warnings: Vec::new(),
        },
    };
    // Every path passed `check_paths` on the way in. Each file's text is made before any is
    // written, so one that can't be leaves none.
    let files = args
        .ghost
        .iter()
        .filter_map(|path| Some((path, Format::of(path)?)))
        .map(|(path, format)| Ok((path, format, written(&built, format)?)))
        .collect::<Result<Vec<_>, Failure>>()?;
    let mut lines = Vec::with_capacity(files.len());
    for (path, format, text) in files {
        std::fs::write(path, text).map_err(|error| crate::unwritable(path, &error))?;
        lines.push(format!(
            "wrote {}: a {} ghost file",
            crate::printable(path),
            format.name()
        ));
    }
    lines.extend(notes.iter().map(|note| crate::printable(note)));
    let several = logs.len() > 1;
    let warnings = logs
        .iter()
        .enumerate()
        .flat_map(|(index, (_, log, _))| {
            ghost::issues(log).into_iter().map(move |issue| {
                let before = if several {
                    format!("log {}, ", index + 1)
                } else {
                    String::new()
                };
                format!("{before}ghost, {}", issue.message())
            })
        })
        .chain(of_the_flight.iter().map(|line| crate::printable(line)))
        .collect();
    Ok(Written { lines, warnings })
}

#[cfg(test)]
mod tests {
    use super::track_names;

    /// Two logs of one file name in two folders are told apart by their folders; any other name
    /// stays the file's, and the same path twice is numbered (#1093).
    #[test]
    fn two_logs_of_one_file_name_get_two_track_names() {
        let names = |paths: &[&str]| track_names(paths);
        assert_eq!(names(&["d1/x.csv", "d2/x.csv"]), ["d1/x.csv", "d2/x.csv"]);
        assert_eq!(names(&["d1/a.csv", "d2/b.csv"]), ["a.csv", "b.csv"]);
        assert_eq!(
            names(&["flights/a/x.csv", "flights/b/a/x.csv", "y.csv"]),
            ["flights/a/x.csv", "b/a/x.csv", "y.csv"]
        );
        assert_eq!(names(&["x.csv", "./x.csv"]), ["x.csv (1)", "x.csv (2)"]);
        assert_eq!(names(&["../x.csv", "x.csv"]), ["x.csv (1)", "x.csv (2)"]);
        assert_eq!(names(&["one.csv"]), ["one.csv"]);
    }
}
