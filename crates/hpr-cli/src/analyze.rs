//! `hpr analyze`: a flight log's readings, taken from the log alone, with no design file and no
//! simulation (ADR-046).
//!
//! It reads the log with `hpr_flightdata`'s reader for its format, whichever of the formats HPR
//! Sim reads it is (`hpr_flightdata::import`), and prints what `hpr_flightdata::readings` takes
//! from it: liftoff, apogee, the top speed, the top acceleration and landing, each with the track
//! it came from, how it was read, the bound its error stays within and, where the reading has one,
//! its 90% interval, or withheld with the reason the log can't support it. What the file states
//! about itself, such as the logger's own apogee, is printed beside them, never in place of them.
//! Below them come `hpr_flightdata::smoother`'s apogee and health card ([ADR-300][adr-300]).
//!
//! A flyer's own logger is read by a file that says how ([ADR-276][adr-276]): a table by a
//! column mapping (`--mapping`), binary records or a serial console's capture of them by a
//! record layout (`--layout`), each a JSON file read by `hpr_flightdata::custom`, as the Python
//! package reads it. `--print-mapping` prints what a table's header states as a mapping to
//! edit, and `--record` prints the record a log reads into, every channel, in place of the
//! readings.
//!
//! Given more logs of the same flight, it lays them on one timeline by a shared liftoff and reads
//! them side by side, never averaged (`hpr_flightdata::timeline`, the module `together`).
//!
//! [adr-300]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0300-the-smoother-and-its-check.md
//! [adr-276]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0276-the-2026-10-16-own-loggers-and-gpx-in-the-analyzer.md

pub(crate) mod ghost;
pub(crate) mod together;

use std::path::Path;

use hpr::hpr_flightdata::custom;
use hpr::hpr_flightdata::error::LogError;
use hpr::hpr_flightdata::import;
use hpr::hpr_flightdata::log::{FlightLog, Quantity};
use hpr::hpr_flightdata::readings::{
    self, AIR_TEMPERATURE_SPREAD_K, Clip, DayAir, Descent, Gravity, GravityBy, Method,
    PEAK_INTERVAL_S, PadHeightFrom, Part, Provenance, Reading, Readings, ReadingsIssue, Reason,
    Source, TEMPERATURE_SHARE,
};
use hpr::hpr_flightdata::smoother::{self, INTERVAL_Z, Options};

use crate::console::Level;
use crate::output::{
    AccelerometerGravity, Analyze, AnalyzeMethod, AnalyzedAccelerometer, AnalyzedChannel,
    AnalyzedLog, ApogeeReading, BurnoutReading, CorrectedReading, CorrectedValue, DayAirReading,
    DescentReading, FlightTimeReading, GravitySettledBy, HighestSample, KnownAirReading,
    LandingReading, LiftoffReading, LogReading, LoggerStated, MaxAccelerationReading,
    MaxSpeedReading, OpeningReading, PadAltitudeSource, PadHeightSource, ReadingClip,
    ReadingInterval, ReadingIssue, ReadingMethod, ReadingPart, ReadingProvenance, ReadingSource,
    SensorTemperatureReading, SmootherOutcome, SmootherReading, UncorrectedReading,
    UncorrectedReason, WithheldReading, WithheldReason,
};
use crate::units::{
    acceleration_bound, acceleration_interval, gravities, meters, meters_bound, meters_interval,
    rounded_down, rounded_up, seconds_bound, seconds_interval, speed_bound, speed_down,
    speed_interval, speed_up,
};
use crate::{Failure, Out};

/// The column mapping's schema, as the help lines name it.
const MAPPING_SCHEMA: &str = "schema/cli/analyze-mapping.schema.json";
/// The record layout's schema, as the help lines name it.
const LAYOUT_SCHEMA: &str = "schema/cli/analyze-layout.schema.json";
/// The FIP header file's schema, as the help lines name it.
const FIP_HEADER_SCHEMA: &str = "schema/cli/analyze-fip-header.schema.json";

/// `hpr analyze`'s arguments.
#[derive(Debug, clap::Args)]
pub struct AnalyzeArgs {
    /// The flight log: a file in any format HPR Sim reads, or another logger's file read by
    /// --mapping or --layout
    pub log: String,
    /// More logs of the same flight, each read by its format's own reader. All go on one timeline
    /// by a shared liftoff. They are read side by side and never averaged
    #[arg(
        value_name = "MORE_LOGS",
        num_args = 0..=7,
        conflicts_with_all = ["mapping", "layout", "sheet", "recording", "fip_header", "print_mapping", "record"]
    )]
    pub with: Vec<String>,
    /// The logs are of a staged flight, one logger to a stage, all leaving the pad together. No
    /// spread is reported: their readings are of different bodies
    #[arg(long, requires = "with")]
    pub stages: bool,
    /// Read the log as a table, by this column mapping: a JSON file, as --print-mapping prints
    /// one (schema/cli/analyze-mapping.schema.json)
    #[arg(long, value_name = "FILE", conflicts_with = "layout")]
    pub mapping: Option<String>,
    /// Read the log as binary records, or a serial console's capture of them, by this record
    /// layout: a JSON file (schema/cli/analyze-layout.schema.json)
    #[arg(long, value_name = "FILE")]
    pub layout: Option<String>,
    /// Which sheet of a workbook (.xlsx or .xls) to read, counting from 0. Without it, the one
    /// sheet that reads as a log is read. It works with the format's own reader and with
    /// --mapping, --print-mapping and --fip-header
    #[arg(
        long,
        value_name = "N",
        value_parser = crate::typed::number::<usize>(),
        conflicts_with = "layout"
    )]
    pub sheet: Option<usize>,
    /// Which recording to read from a file that holds several, such as an Entacore AIM raw dump,
    /// counting from 0
    #[arg(
        long,
        value_name = "N",
        value_parser = crate::typed::number::<usize>(),
        conflicts_with_all = ["mapping", "layout", "fip_header", "sheet"]
    )]
    pub recording: Option<usize>,
    /// Read a Featherweight Raven's FIP export pasted into a workbook without its header line.
    /// This JSON file states the missing header (schema/cli/analyze-fip-header.schema.json)
    #[arg(long, value_name = "FILE", conflicts_with_all = ["mapping", "layout"])]
    pub fip_header: Option<String>,
    /// Print what the table's header states, as a column mapping to edit and give back with
    /// --mapping, and read nothing more. The header must name a clock with a unit of time, such
    /// as `Time (s)`
    #[arg(long, conflicts_with_all = ["mapping", "layout", "record", "recording", "fip_header"])]
    pub print_mapping: bool,
    /// Print every channel of the log in SI units (degrees for angles), as one JSON document
    /// (schema/cli/analyze-record.schema.json), in place of the readings
    #[arg(long)]
    pub record: bool,
    /// Write a ghost file too: the logs' trajectories on one clock in a frame at the pad, for a
    /// viewer. The file's extension picks its format: .json (schema/cli/ghost.schema.json), .czml
    /// (Cesium) or .gltf (a 3D scene). Give it again for another format
    #[arg(long, value_name = "FILE", conflicts_with_all = ["record", "print_mapping"])]
    pub ghost: Vec<String>,
    /// The pad's place for a ghost file, as latitude,longitude in degrees, with its height in
    /// meters if you know it: 39.39,-8.29,120. Without it, the place comes from the log's GNSS
    /// fixes, and a log with none is drawn at 0N 0E, as the file says
    #[arg(
        long,
        value_name = "LAT,LON[,HEIGHT]",
        requires = "ghost",
        allow_hyphen_values = true
    )]
    pub pad: Option<String>,
    /// The simulated flight to lay beside the logs in the ghost file: `--design` and its launch.
    // Before --temperature and --pressure, which it reads too: clap hands each value out once.
    #[command(flatten)]
    pub beside: ghost::Beside,
    /// What the first log's height stands for, and so how the simulated one is read: a barometer's
    /// reading, or a height climbed. Without it, a log's main altitude, or a column you mapped, is
    /// taken as a barometer's
    #[arg(
        long,
        value_name = "WHAT",
        value_enum,
        requires = "design",
        help_heading = ghost::BESIDE_HEADING
    )]
    pub height_reads: Option<crate::compare::HeightReads>,
    /// The air's temperature at the pad on the launch day, °C, as you measured it: the apogee
    /// height, top speed and descent rate are corrected for it too, each with a 90% interval of
    /// its own. With --design, the simulated flight flies in it as well
    #[arg(
        long,
        value_name = "C",
        allow_hyphen_values = true,
        value_parser = crate::typed::number::<f64>(),
        conflicts_with_all = ["with", "record", "print_mapping"]
    )]
    pub temperature: Option<f64>,
    /// The air's pressure at the pad on the launch day, hPa: the station's own, not one reduced to
    /// sea level as a weather report's is. Needed with --temperature for a log with neither
    /// pressure nor an altitude above sea level; a log's own is taken over it
    #[arg(
        long,
        value_name = "HPA",
        allow_hyphen_values = true,
        value_parser = crate::typed::number::<f64>(),
        requires = "temperature"
    )]
    pub pressure: Option<f64>,
}

/// Runs `hpr analyze`.
pub(crate) fn run(args: &AnalyzeArgs, to: &mut Out<'_>) -> Result<(), Failure> {
    ghost::check_paths(args)?;
    if args.print_mapping {
        return print_mapping(args, to);
    }
    if !args.with.is_empty() {
        return together::run(args, to);
    }
    let log = read_log(args)?;
    if args.record {
        // The record is JSON with `--json` or without: a file a program reads, its schema
        // committed.
        to.json = true;
        return to.emit(&log, |_, _| Ok(()));
    }
    let read = readings::read(&log);
    let known = known_air(args, &read)?;
    let ghosts = ghost::write(args, &[(args.log.as_str(), &log, &read)])?;
    let mut document = document(args, &log, &read);
    document.known_air = known;
    // A column's name is the file's text: a control character in it, such as an escape, is
    // shown as `?` rather than reaching the terminal.
    let lines: Vec<String> = text_lines(&document)
        .iter()
        .map(|line| crate::printable(line))
        .collect();
    to.emit(&document, |out, diagnostics| {
        out.lines(&lines, &[])?;
        crate::sim_text::trust_lines(&document.trust, out)?;
        document
            .log
            .notes
            .iter()
            .try_for_each(|note| diagnostics.line(Level::Note, note))?;
        ghosts
            .lines
            .iter()
            .try_for_each(|line| diagnostics.line(Level::Note, line))?;
        let warned = issue_lines(&document, "", diagnostics)?;
        ghosts
            .warnings
            .iter()
            .try_for_each(|line| diagnostics.line(Level::Warning, line))?;
        issues_help_line(warned || !ghosts.warnings.is_empty(), diagnostics)
    })
}

/// Each known issue the log's readings meet, each its smoothed apogee meets, and each the
/// readings corrected for the day's air meet, as `warning:` lines that start with `before`
/// (`log 2, ` beside other logs), in the order their rows print. It answers whether it wrote a
/// warning: a log with no reading has none of the readings', one not smoothed none of the
/// smoother's, and one with nothing corrected none of the day's air's.
pub(crate) fn issue_lines(
    document: &Analyze,
    before: &str,
    diagnostics: &mut crate::console::Diagnostics<'_>,
) -> std::io::Result<bool> {
    let smoother: &[ReadingIssue] = match &document.smoother {
        SmootherOutcome::Read(read) => &read.issues,
        SmootherOutcome::Withheld(_) => &[],
    };
    let air: &[ReadingIssue] = document
        .known_air
        .as_ref()
        .map_or(&[], |air| air.issues.as_slice());
    let groups = [
        ("readings", document.reading_issues.as_slice()),
        ("smoother", smoother),
        ("day's air", air),
    ];
    for (about, issues) in groups {
        for issue in issues {
            diagnostics.line(
                Level::Warning,
                &format!("{before}{about}, {}", issue.message),
            )?;
        }
    }
    Ok(groups.iter().any(|(_, issues)| !issues.is_empty()))
}

/// The known issues a log's readings meet on the `parts` a surface prints
/// (`Readings::issues_on`), as a document holds them, each with those of `parts` it is met on.
pub(crate) fn readings_issues(
    read: &Readings,
    issues: &[ReadingsIssue],
    parts: &[Part],
) -> Vec<ReadingIssue> {
    issues
        .iter()
        .copied()
        .map(|issue| ReadingIssue {
            issue: issue.number(),
            message: issue.message().to_owned(),
            url: issue.url(),
            bears_on: read
                .parts_meeting(issue)
                .into_iter()
                .filter(|part| parts.contains(part))
                .map(reading_part)
                .collect(),
        })
        .collect()
}

/// A part of the readings as a document names it.
fn reading_part(part: Part) -> ReadingPart {
    match part {
        Part::Liftoff => ReadingPart::Liftoff,
        Part::LiftoffInterval => ReadingPart::LiftoffInterval,
        Part::ApogeeHeight => ReadingPart::ApogeeHeight,
        Part::ApogeeHeightInterval => ReadingPart::ApogeeHeightInterval,
        Part::ApogeeTime => ReadingPart::ApogeeTime,
        Part::ApogeeTimeInterval => ReadingPart::ApogeeTimeInterval,
        Part::TopSpeed => ReadingPart::TopSpeed,
        Part::TopAcceleration => ReadingPart::TopAcceleration,
        Part::TopAccelerationInterval => ReadingPart::TopAccelerationInterval,
        Part::TopAccelerationLowerEnd => ReadingPart::TopAccelerationLowerEnd,
        Part::Burnout => ReadingPart::Burnout,
        Part::BurnoutInterval => ReadingPart::BurnoutInterval,
        Part::BurnoutLowerEnd => ReadingPart::BurnoutLowerEnd,
        Part::Landing => ReadingPart::Landing,
        Part::LandingInterval => ReadingPart::LandingInterval,
        Part::DescentRate => ReadingPart::DescentRate,
        Part::FlightTime => ReadingPart::FlightTime,
        Part::FlightTimeInterval => ReadingPart::FlightTimeInterval,
        Part::DrogueRate => ReadingPart::DrogueRate,
        Part::MainOpening => ReadingPart::MainOpening,
        Part::MainRate => ReadingPart::MainRate,
        _ => ReadingPart::Other,
    }
}

/// One `help:` line saying where each issue's page is, as `hpr sim` prints after its flight's
/// warnings; none where no warning named an issue.
pub(crate) fn issues_help_line(
    warned: bool,
    diagnostics: &mut crate::console::Diagnostics<'_>,
) -> std::io::Result<()> {
    if !warned {
        return Ok(());
    }
    diagnostics.line(
        Level::Help,
        &format!("issues: {}<number>", crate::sim_text::ISSUES_URL),
    )
}

/// A known issue as the document holds it.
pub(crate) fn reading_issue(number: u32, message: &str, url: String) -> ReadingIssue {
    ReadingIssue {
        issue: number,
        message: message.to_owned(),
        url,
        bears_on: Vec::new(),
    }
}

/// Prints what the log's header states as a mapping to edit, unstamped so that it reads back as
/// a mapping file; without `--json`, a note on each column kept as written and what to do next
/// follow on standard error.
fn print_mapping(args: &AnalyzeArgs, to: &mut Out<'_>) -> Result<(), Failure> {
    let path = &args.log;
    refuse_a_design(path)?;
    let bytes = crate::read_file(path)?;
    let (mapping, notes) = custom::header_mapping(&bytes, args.sheet).map_err(|error| {
        Failure::helped(
            format!("{path}: {error}"),
            format!(
                "write the mapping by hand, its fields as {MAPPING_SCHEMA} lists them; the guide's \
                 page on reading your own logger shows one"
            ),
        )
    })?;
    let text = serde_json::to_string_pretty(&mapping)
        .map_err(|error| Failure::Output(std::io::Error::from(error)))?;
    to.emit_file(&hpr::hpr_sim::export::ascii(&text), |diagnostics| {
        for note in &notes {
            diagnostics.line(Level::Note, note)?;
        }
        diagnostics.line(
            Level::Help,
            "save it to a file and check each column's quantity and unit. Set \"primary\" to \
             the column, from 0, that is the barometric altitude above the pad, mapped to \
             altitude_above_ground. Then read the log with --mapping and that file",
        )
    })
}

/// A mapping's or a layout's file, read as its JSON.
fn read_description<T>(
    path: &str,
    parse: fn(&str) -> Result<T, hpr::hpr_flightdata::error::LogError>,
    schema: &str,
) -> Result<T, Failure> {
    let bytes = crate::read_file(path)?;
    let text = custom::json_text(&bytes).ok_or_else(|| {
        Failure::helped(
            format!("{path}: not UTF-8 or UTF-16 text, as a JSON file is"),
            "save the file as UTF-8",
        )
    })?;
    parse(&text).map_err(|error| {
        Failure::helped(
            format!("{path}: {error}"),
            format!("fix what it names; {schema} lists every field"),
        )
    })
}

/// Refuses a design given where the log goes, as when `hpr fit` or `hpr compare` has its two
/// files swapped, by the path's extension, before a reader or the mapping blames its contents.
fn refuse_a_design(path: &str) -> Result<(), Failure> {
    if crate::convert_design::is_design(path) {
        return Err(Failure::helped(
            format!("{path}: this is a design file, not a flight log"),
            "give the log first and the design after it, as hpr compare and hpr fit take them; \
             hpr analyze takes one only as --design, for a ghost file",
        ));
    }
    Ok(())
}

/// Reads the flight log: by the mapping, the layout or the FIP header given, or else by its
/// format's own reader, a workbook's sheet or a dump's recording as chosen.
pub(crate) fn read_log(args: &AnalyzeArgs) -> Result<FlightLog, Failure> {
    let path = args.log.as_str();
    refuse_a_design(path)?;
    if let Some(file) = &args.mapping {
        let mapping = read_description(file, custom::mapping_from_json, MAPPING_SCHEMA)?;
        let bytes = crate::read_file(path)?;
        return custom::read_by_mapping(&bytes, &mapping, args.sheet).map_err(|error| {
            Failure::helped(
                format!("{path}: {error}"),
                format!("check {file} against the log: the field or column the error names"),
            )
        });
    }
    if let Some(file) = &args.layout {
        let layout = read_description(file, custom::layout_from_json, LAYOUT_SCHEMA)?;
        let bytes = crate::read_file(path)?;
        return custom::read_by_layout(&bytes, &layout).map_err(|error| {
            Failure::helped(
                format!("{path}: {error}"),
                format!("check {file} against the logger's records: the field the error names"),
            )
        });
    }
    if let Some(file) = &args.fip_header {
        let stated = read_description(file, custom::fip_header_from_json, FIP_HEADER_SCHEMA)?;
        let bytes = crate::read_file(path)?;
        return custom::read_by_fip_header(&bytes, &stated, args.sheet).map_err(|error| {
            let help = match &error {
                LogError::Choice { .. } => {
                    "--sheet N, from 0, chooses the sheet the export is on, and only a \
                     workbook has sheets"
                        .to_owned()
                }
                _ => format!(
                    "check {file} against the export: the header line's columns, each channel's \
                     clock, value and status, and the pasted columns"
                ),
            };
            Failure::helped(format!("{path}: {error}"), help)
        });
    }
    let bytes = crate::read_file(path)?;
    import::read_one(&bytes, args.sheet, args.recording).map_err(|error| {
        let help = match &error {
            LogError::Choice { .. } => {
                "choose a workbook's sheet with --sheet N, or a dump's recording with \
                 --recording N, each from 0. A table on a sheet no reader takes is read by a \
                 column mapping (--mapping) and --sheet"
            }
            LogError::Unrecognized { .. } if bytes.iter().all(u8::is_ascii_whitespace) => {
                "download the log from the logger again with its maker's software: this file \
                 holds no readings"
            }
            LogError::Unrecognized { .. } => {
                "another logger's table is read by a column mapping (--mapping), and \
                 --print-mapping prints what its header states as one to edit. Another logger's \
                 binary records are read by a record layout (--layout). A Raven FIP export pasted \
                 below no header is read by the header you state (--fip-header)"
            }
            LogError::Archive { .. } => "unpack the archive and give the log inside it",
            LogError::Workbook { .. } => {
                "save the sheet as CSV and read that by a column mapping (--mapping)"
            }
            _ => {
                "if the message above says what to do, do that. Otherwise download the log from the \
                 logger again with its maker's software, and give that file as it was saved"
            }
        };
        Failure::helped(format!("{path}: {error}"), help)
    })
}

/// The output document.
fn document(args: &AnalyzeArgs, log: &FlightLog, read: &Readings) -> Analyze {
    Analyze {
        kind: crate::trust::Kind::Measured,
        // A log read by the flyer's own description may hold no barometer at all, such as a GPS
        // tracker's table, and none of HPR Sim's readings.
        trust: if args.mapping.is_some() || args.layout.is_some() || args.fip_header.is_some() {
            crate::trust::own_log()
        } else {
            crate::trust::log()
        },
        log: AnalyzedLog {
            path: args.log.clone(),
            format: log.format,
            mapping: args.mapping.clone(),
            layout: args.layout.clone(),
            fip_header: args.fip_header.clone(),
            sheet: args.sheet,
            recording: args.recording,
            logger: log.logger.clone(),
            serial_number: log.serial_number.clone(),
            firmware: log.firmware.clone(),
            flight_number: log.flight_number,
            samples: log.time_s.len(),
            first_time_s: log.time_s.first().copied().unwrap_or(0.0),
            last_time_s: log.time_s.last().copied().unwrap_or(0.0),
            channels: log
                .channels
                .iter()
                .map(|channel| AnalyzedChannel {
                    column: channel.column.clone(),
                    quantity: channel.quantity,
                    samples: channel.values.len(),
                })
                .collect(),
            notes: log.notes.clone(),
        },
        stated: LoggerStated {
            apogee_m: log.stated.apogee_m,
            ground_elevation_msl_m: log.stated.ground_elevation_msl_m,
        },
        method: AnalyzeMethod {
            source: read.source.map(source),
            sample_interval_s: read.sample_interval_s,
            step_m: read.step_m,
            median_window_s: read.median_window_s,
            peak_bound_m: read.peak_bound_m,
            altitude_resolution_m: log.format.altitude_resolution_m(),
            pad_altitude_m: read.pad_altitude_m,
            pad_bound_m: read.pad_bound_m,
            accelerometer: read
                .accelerometer
                .as_ref()
                .map(|accelerometer| AnalyzedAccelerometer {
                    column: accelerometer.column.clone(),
                    gravity: gravity(accelerometer.gravity),
                    gravity_by: gravity_by(accelerometer.gravity_by),
                    turned_over: accelerometer.turned_over,
                    sample_interval_s: accelerometer.sample_interval_s,
                    step_m_s2: accelerometer.step_m_s2,
                    spans: accelerometer.spans,
                }),
        },
        liftoff: reading(&read.liftoff, |liftoff| LiftoffReading {
            time_s: liftoff.time_s,
            bound_s: liftoff.bound_s,
            unfitted_s: liftoff.unfitted_s,
            interval_s: liftoff.interval_s.map(interval),
            source: source(liftoff.source),
            provenance: provenance(liftoff.provenance),
            method: method(liftoff.method),
        }),
        apogee: reading(&read.apogee, |apogee| ApogeeReading {
            time_s: apogee.time_s,
            time_after_liftoff_s: apogee.time_after_liftoff_s,
            time_bound_s: apogee.time_bound_s,
            time_interval_s: apogee.time_interval_s.map(interval),
            height_m: apogee.height_m,
            bound_m: apogee.bound_m,
            height_interval_m: apogee.height_interval_m.map(interval),
            altitude_m: apogee.altitude_m,
            is_floor: apogee.is_floor,
            highest_sample: HighestSample {
                time_s: apogee.highest_sample.time_s,
                altitude_m: apogee.highest_sample.altitude_m,
            },
            source: source(apogee.source),
            provenance: provenance(apogee.provenance),
            method: method(apogee.method),
        }),
        max_speed: reading(&read.max_speed, |speed| MaxSpeedReading {
            speed_m_s: speed.speed_m_s,
            bound_m_s: speed.bound_m_s,
            interval_m_s: speed.interval_m_s.map(interval),
            is_floor: speed.is_floor,
            time_s: speed.time_s,
            height_m: speed.height_m,
            source: source(speed.source),
            provenance: provenance(speed.provenance),
            method: method(speed.method),
        }),
        max_acceleration: reading(&read.max_acceleration, |acceleration| {
            MaxAccelerationReading {
                acceleration_m_s2: acceleration.acceleration_m_s2,
                bound_m_s2: acceleration.bound_m_s2,
                interval_m_s2: acceleration.interval_m_s2.map(interval),
                lower_end_m_s2: acceleration.lower_end_m_s2,
                time_s: acceleration.time_s,
                range_m_s2: acceleration.range_m_s2,
                is_floor: acceleration.is_floor,
                thrust_in_part: acceleration.thrust_in_part,
                burn_interval_s: acceleration.burn_interval_s,
                clip: acceleration.clip.map(clip),
                source: source(acceleration.source),
                provenance: provenance(acceleration.provenance),
                method: method(acceleration.method),
            }
        }),
        burnout: reading(&read.burnout, |burnout| BurnoutReading {
            time_s: burnout.time_s,
            bound_s: burnout.bound_s,
            interval_s: burnout.interval_s.map(interval),
            lower_end_s: burnout.lower_end_s,
            time_after_liftoff_s: burnout.time_after_liftoff_s,
            is_floor: burnout.is_floor,
            source: source(burnout.source),
            provenance: provenance(burnout.provenance),
            method: method(burnout.method),
        }),
        landing: reading(&read.landing, |landing| LandingReading {
            time_s: landing.time_s,
            bound_s: landing.bound_s,
            interval_s: landing.interval_s.map(interval),
            descent_time_s: landing.descent_time_s,
            mean_descent_rate_m_s: landing.mean_descent_rate_m_s,
            mean_descent_rate_bound_m_s: landing.mean_descent_rate_bound_m_s,
            mean_descent_rate_interval_m_s: landing.mean_descent_rate_interval_m_s.map(interval),
            source: source(landing.source),
            provenance: provenance(landing.provenance),
            method: method(landing.method),
        }),
        flight_time: reading(&read.flight_time, |flight| FlightTimeReading {
            time_s: flight.time_s,
            bound_s: flight.bound_s,
            unfitted_s: flight.unfitted_s,
            interval_s: flight.interval_s.map(interval),
            source: source(flight.source),
            provenance: provenance(flight.provenance),
            method: method(flight.method),
        }),
        drogue_descent: reading(&read.drogue_descent, descent),
        main_descent: reading(&read.main_descent, descent),
        day_air: read.day_air.as_ref().map(day_air),
        known_air: None,
        sensor_temperature: read.sensor_temperature.as_ref().map(|sensor| {
            SensorTemperatureReading {
                column: sensor.column.clone(),
                pad_k: sensor.pad_k,
                largest_move_k: sensor.largest_move_k,
                largest_move_time_s: sensor.largest_move_time_s,
                fastest_rate_k_per_s: sensor.fastest_rate_k_per_s,
                past_the_lines: sensor.past_the_lines,
                note: sensor.note(),
            }
        }),
        reading_issues: readings_issues(read, &read.issues(), Part::ALL),
        smoother: smoother_outcome(log, read),
    }
}

/// The readings corrected for the day's air `--temperature` and `--pressure` give; `None`
/// without `--temperature`.
fn known_air(args: &AnalyzeArgs, read: &Readings) -> Result<Option<KnownAirReading>, Failure> {
    let Some(celsius) = args.temperature else {
        return Ok(None);
    };
    // −100 °C plus 273.15 rounds just under the library's 173.15 K: a temperature typed within
    // the range stays in it.
    let kelvin = celsius + 273.15;
    let pad_temperature_k = if (-100.0..=100.0).contains(&celsius) {
        kelvin.clamp(173.15, 373.15)
    } else {
        kelvin
    };
    let given = readings::GivenAir {
        pad_temperature_k,
        pad_pressure_pa: args.pressure.map(|hpa| hpa * 100.0),
    };
    let air = readings::known_air(read, given).map_err(|error| {
        // The refusal in the units the flyer typed, to two decimals or in exponent form, so a
        // hostile `1e300` prints in a few characters.
        let shown = |value: f64| {
            if value.is_finite() && value.abs() < 1e6 {
                format!("{}", (value * 100.0).round() / 100.0)
            } else {
                format!("{value:.3e}")
            }
        };
        let why = match error {
            readings::KnownAirError::PadTemperature(_) => format!(
                "--temperature {} °C isn't a number from −100 to 100 °C",
                shown(celsius)
            ),
            readings::KnownAirError::PadPressure(_) => format!(
                "--pressure {} hPa isn't a number from 226.33 to 1,100 hPa",
                shown(args.pressure.unwrap_or(f64::NAN))
            ),
            readings::KnownAirError::GivenPressureOffGround {
                pressure_altitude_m,
                ground_elevation_m,
                ..
            } => {
                // A height the log states may be hostile too: past a million meters it prints
                // in exponent form.
                let height = |value: f64| {
                    if value.abs() < 1e6 {
                        meters(value)
                    } else {
                        format!("{value:.3e} m")
                    }
                };
                let (from_sea_level, side) = if pressure_altitude_m < 0.0 {
                    (-pressure_altitude_m, "below")
                } else {
                    (pressure_altitude_m, "above")
                };
                format!(
                    "--pressure {} hPa is the standard atmosphere's at {} {side} sea level, but \
                     the log states a ground elevation of {}, more than {} away",
                    shown(args.pressure.unwrap_or(f64::NAN)),
                    height(from_sea_level),
                    height(ground_elevation_m),
                    meters(readings::known_air::GIVEN_PRESSURE_GROUND_REACH_M)
                )
            }
            _ => error.to_string(),
        };
        Failure::helped(
            format!("can't correct the readings for the day's air: {why}"),
            match error {
                readings::KnownAirError::NoPadAltitude
                | readings::KnownAirError::LogPadAltitude(_) => {
                    "give the pad's pressure on the day with --pressure, in hPa: the station's \
                     own, as a phone's barometer or a field station reads it"
                }
                readings::KnownAirError::GivenPressureOffGround {
                    pressure_altitude_m,
                    ground_elevation_m,
                    ..
                } if pressure_altitude_m < ground_elevation_m => {
                    "give the station's own pressure, as a phone's barometer or a field station \
                     reads it: a weather report's is reduced to sea level, which makes a high \
                     field's corrected heights read low"
                }
                readings::KnownAirError::GivenPressureOffGround { .. } => {
                    "check the pressure, in hPa, as a phone's barometer or a field station reads \
                     it at the pad, and the ground elevation the log states"
                }
                _ => "give the pad's temperature in °C and its pressure in hPa, as measured on the day",
            },
        )
    })?;
    let corrected = |c: readings::Corrected| match c {
        readings::Corrected::Read { value, interval: i } => {
            CorrectedReading::Read(CorrectedValue {
                value,
                interval: interval(i),
            })
        }
        readings::Corrected::Uncorrected(why) => {
            CorrectedReading::Uncorrected(UncorrectedReading {
                reason: match why {
                    readings::Uncorrected::AboveTropopause => UncorrectedReason::AboveTropopause,
                    readings::Uncorrected::Transonic => UncorrectedReason::Transonic,
                    _ => UncorrectedReason::NotRead,
                },
            })
        }
    };
    Ok(Some(KnownAirReading {
        pad_temperature_k: air.pad_temperature_k,
        pad_pressure_altitude_m: air.pad_pressure_altitude_m,
        pad_altitude_from: match air.pad_altitude_from {
            readings::known_air::PadAltitudeFrom::LogAltitudeMsl => {
                PadAltitudeSource::LogAltitudeMsl
            }
            readings::known_air::PadAltitudeFrom::GivenPressure => PadAltitudeSource::GivenPressure,
            _ => PadAltitudeSource::LogPressure,
        },
        pad_standard_temperature_k: air.pad_standard_temperature_k,
        offset_k: air.offset_k,
        factor: air.factor,
        apogee_height_m: corrected(air.apogee_height_m),
        top_speed_m_s: corrected(air.top_speed_m_s),
        descent_rate_m_s: corrected(air.descent_rate_m_s),
        issues: air
            .issues()
            .into_iter()
            .map(|issue| reading_issue(issue.number(), issue.message(), issue.url()))
            .collect(),
    }))
}

fn day_air(air: &DayAir) -> DayAirReading {
    DayAirReading {
        pad_temperature_k: air.pad_temperature_k,
        temperature_column: air.temperature_column.clone(),
        pad_height_msl_m: air.pad_height_msl_m,
        pad_height_from: pad_height_from(air.pad_height_from),
        pad_standard_temperature_k: air.pad_standard_temperature_k,
        offset_k: air.offset_k,
        covered: air.covered,
        top_standard_temperature_k: air.top_standard_temperature_k,
        share: air.share,
    }
}

fn pad_height_from(from: PadHeightFrom) -> PadHeightSource {
    match from {
        PadHeightFrom::Pressure => PadHeightSource::Pressure,
        PadHeightFrom::AltitudeMsl => PadHeightSource::AltitudeMsl,
        PadHeightFrom::StatedGroundElevation => PadHeightSource::StatedGroundElevation,
        _ => PadHeightSource::Other,
    }
}

fn gravity(gravity: Gravity) -> AccelerometerGravity {
    match gravity {
        Gravity::In => AccelerometerGravity::In,
        Gravity::Out => AccelerometerGravity::Out,
        _ => AccelerometerGravity::Other,
    }
}

fn gravity_by(by: GravityBy) -> GravitySettledBy {
    match by {
        GravityBy::Family => GravitySettledBy::Family,
        GravityBy::Pad => GravitySettledBy::Pad,
        GravityBy::Coast => GravitySettledBy::Coast,
        _ => GravitySettledBy::Other,
    }
}

fn descent(descent: &Descent) -> DescentReading {
    DescentReading {
        rate_m_s: descent.rate_m_s,
        bound_m_s: descent.bound_m_s,
        interval_m_s: descent.interval_m_s.map(interval),
        from_s: descent.from_s,
        to_s: descent.to_s,
        from_height_m: descent.from_height_m,
        to_height_m: descent.to_height_m,
        opening: descent.opening.map(|opening| OpeningReading {
            time_s: opening.time_s,
            bound_s: opening.bound_s,
            interval_s: opening.interval_s.map(interval),
            height_m: opening.height_m,
            height_is_floor: opening.height_is_floor,
        }),
        source: source(descent.source),
        provenance: provenance(descent.provenance),
        method: method(descent.method),
    }
}

fn reading<A, B>(reading: &Reading<A>, value: impl FnOnce(&A) -> B) -> LogReading<B> {
    match reading {
        Reading::Read(read) => LogReading::Read(value(read)),
        Reading::Withheld(withheld) => LogReading::Withheld(WithheldReading {
            reason: match withheld.reason {
                Reason::TooShort => WithheldReason::TooShort,
                Reason::NoClimb => WithheldReason::NoClimb,
                Reason::StartsOffThePad => WithheldReason::StartsOffThePad,
                Reason::EndsBeforeLanding => WithheldReason::EndsBeforeLanding,
                Reason::FasterThanFreeFall => WithheldReason::FasterThanFreeFall,
                Reason::ImplausibleSpeed => WithheldReason::ImplausibleSpeed,
                Reason::NoisySpeed => WithheldReason::NoisySpeed,
                Reason::NoAccelerometer => WithheldReason::NoAccelerometer,
                Reason::Needs => WithheldReason::Needs,
                Reason::BadRecord => WithheldReason::BadRecord,
                Reason::SampledTooFast => WithheldReason::SampledTooFast,
                Reason::NoHeightTrack => WithheldReason::NoHeightTrack,
                Reason::UnstatedSensor => WithheldReason::UnstatedSensor,
                Reason::SampledTooSlowly => WithheldReason::SampledTooSlowly,
                Reason::StepTooCoarse => WithheldReason::StepTooCoarse,
                Reason::Transonic => WithheldReason::Transonic,
                Reason::ReceiverLag => WithheldReason::ReceiverLag,
                Reason::ReceiverDropout => WithheldReason::ReceiverDropout,
                Reason::SlowerThanFreeCoast => WithheldReason::SlowerThanFreeCoast,
                Reason::ShortPad => WithheldReason::ShortPad,
                Reason::ClockOutOfOrder => WithheldReason::ClockOutOfOrder,
                Reason::DisturbedTop => WithheldReason::DisturbedTop,
                Reason::DisturbedPad => WithheldReason::DisturbedPad,
                Reason::AxisUnstated => WithheldReason::AxisUnstated,
                Reason::GravityUnstated => WithheldReason::GravityUnstated,
                Reason::DirectionUnstated => WithheldReason::DirectionUnstated,
                Reason::OneCanopy => WithheldReason::OneCanopy,
                Reason::ShortLeg => WithheldReason::ShortLeg,
                Reason::TrackGap => WithheldReason::TrackGap,
                Reason::DownAboveThePad => WithheldReason::DownAboveThePad,
                Reason::LandsFaster => WithheldReason::LandsFaster,
                _ => WithheldReason::Other,
            },
            detail: withheld.detail.clone(),
        }),
    }
}

/// A reading's 90% interval as the command writes it.
fn interval(interval: readings::Interval) -> ReadingInterval {
    ReadingInterval {
        low: interval.low,
        high: interval.high,
    }
}

pub(crate) fn source(source: Source) -> ReadingSource {
    match source {
        Source::Barometer => ReadingSource::Barometer,
        Source::Pressure => ReadingSource::Pressure,
        Source::AltitudeChannel => ReadingSource::AltitudeChannel,
        Source::Gnss => ReadingSource::Gnss,
        Source::Accelerometer => ReadingSource::Accelerometer,
        _ => ReadingSource::Other,
    }
}

pub(crate) fn provenance(provenance: Provenance) -> ReadingProvenance {
    match provenance {
        Provenance::Measured => ReadingProvenance::Measured,
        Provenance::Derived => ReadingProvenance::Derived,
        Provenance::Clipped => ReadingProvenance::Clipped,
        _ => ReadingProvenance::Other,
    }
}

fn clip(clip: Clip) -> ReadingClip {
    match clip {
        Clip::Range => ReadingClip::Range,
        Clip::Flat => ReadingClip::Flat,
        _ => ReadingClip::Other,
    }
}

fn method(method: Method) -> ReadingMethod {
    match method {
        Method::LastOnThePad => ReadingMethod::LastOnThePad,
        Method::HighestFiltered => ReadingMethod::HighestFiltered,
        Method::SteepestSlope => ReadingMethod::SteepestSlope,
        Method::BackOnThePad => ReadingMethod::BackOnThePad,
        Method::HighestReading => ReadingMethod::HighestReading,
        Method::LeastAfterThrust => ReadingMethod::LeastAfterThrust,
        Method::SpeedPeak => ReadingMethod::SpeedPeak,
        Method::LiftoffToLanding => ReadingMethod::LiftoffToLanding,
        Method::LegChord => ReadingMethod::LegChord,
        _ => ReadingMethod::Other,
    }
}

/// The track a reading came from, in words.
pub(crate) fn source_words(source: ReadingSource) -> &'static str {
    match source {
        ReadingSource::Barometer => "the logger's barometric altitude",
        ReadingSource::Pressure => "the pressure, by the 1976 standard atmosphere",
        ReadingSource::AltitudeChannel => "the barometric altitude channel",
        ReadingSource::Gnss => "the GNSS altitude",
        ReadingSource::Accelerometer => "the accelerometer",
        ReadingSource::Other => "another track",
    }
}

/// What `hpr analyze` prints on standard output without `--json`; the log's notes go to
/// standard error after it, as `note:` lines.
fn text_lines(document: &Analyze) -> Vec<String> {
    let log = &document.log;
    let mut about = vec![log.logger.clone()];
    if let Some(serial) = &log.serial_number {
        about.push(format!("serial {serial}"));
    }
    if let Some(flight) = log.flight_number {
        about.push(format!("flight {flight}"));
    }
    // The file's name, as `hpr convert` prints it: the folder adds nothing a reader needs.
    let name = Path::new(&log.path).file_name().map_or_else(
        || log.path.clone(),
        |name| name.to_string_lossy().into_owned(),
    );
    let by = |file: &str| {
        Path::new(file).file_name().map_or_else(
            || file.to_owned(),
            |name| name.to_string_lossy().into_owned(),
        )
    };
    if let Some(file) = &log.mapping {
        about = vec![format!("read by the mapping {}", by(file))];
    } else if let Some(file) = &log.layout {
        about = vec![format!("read by the layout {}", by(file))];
    }
    let mut lines = vec![format!("{name}: {}", about.join(", "))];
    let method = &document.method;
    lines.push(if log.samples == 0 {
        "no primary track: each channel on its own clock".to_owned()
    } else {
        format!(
            "{} samples, from {:.2} s to {:.2} s",
            log.samples, log.first_time_s, log.last_time_s
        )
    });
    if let (Some(source), Some(interval), Some(window)) = (
        method.source,
        method.sample_interval_s,
        method.median_window_s,
    ) {
        let step = match method.step_m {
            Some(step) if step > 0.0 => format!(" in steps of {step:.3} m"),
            _ => String::new(),
        };
        lines.push(format!(
            "readings from {}, sampled every {interval:.3} s{step}, after a {window:.2} s \
             running median",
            source_words(source)
        ));
    }
    let channels: Vec<String> = log
        .channels
        .iter()
        .map(|channel| format!("{} ({})", channel.column, quantity_words(channel.quantity)))
        .collect();
    lines.push(match channels.len() {
        0 => "no channels".to_owned(),
        1 => format!("1 channel: {}", channels.join(", ")),
        n => format!("{n} channels: {}", channels.join(", ")),
    });
    let mut stated = Vec::new();
    if let Some(apogee) = document.stated.apogee_m {
        stated.push(format!("apogee {}", meters(apogee)));
    }
    if let Some(ground) = document.stated.ground_elevation_msl_m {
        stated.push(format!(
            "ground elevation {} above sea level",
            meters(ground)
        ));
    }
    if !stated.is_empty() {
        lines.push(format!("the logger states: {}", stated.join("; ")));
    }
    if let Some(air) = uncovered_air(document) {
        lines.push(day_air_line(air));
    }
    lines.push(String::new());

    let row = |name: &str, value: String| format!("{name:<18}{value}");
    let withheld = |reading: &WithheldReading| format!("withheld: {}", reading.detail);
    // The four readings of the height track withheld for one reason, as a log with no height
    // track is: said once.
    let heights = [
        withheld_of(&document.liftoff),
        withheld_of(&document.apogee),
        withheld_of(&document.max_speed),
        withheld_of(&document.landing),
    ];
    // The flight time and each canopy's descent come from the heights alone, so they go unsaid
    // with them; burnout from the speed's peak too, unless the accelerometer gives another reason.
    let collapsed = match heights {
        [Some(first), ..] if heights.iter().all(|reading| reading == &Some(first)) => Some(first),
        _ => None,
    };
    if let Some(first) = collapsed {
        lines.push(row("readings", withheld(first)));
    } else {
        lines.extend(reading_rows(document, &row));
    }
    lines.push(row(
        "top acceleration",
        match &document.max_acceleration {
            LogReading::Read(top) => {
                let held = top
                    .interval_m_s2
                    .map(|i| format!(", 90% interval {}", acceleration_interval(i.low, i.high)))
                    .unwrap_or_default();
                let mut value = format!(
                    "{:.1} m/s² ({}), within {} m/s²{held}, at {:.2} s",
                    top.acceleration_m_s2,
                    gravities(top.acceleration_m_s2),
                    acceleration_bound(top.bound_m_s2),
                    top.time_s
                );
                // Why the top is a floor: each cause in its own words.
                value.push_str(&match (top.clip, top.range_m_s2) {
                    (Some(ReadingClip::Range), Some(range)) => format!(
                        "; clipped at the part's range of {}, so the top may have been higher",
                        gravities(range)
                    ),
                    (Some(ReadingClip::Flat), _) => "; held flat at its top, so it may have been \
                                                     clipped, and the top may have been higher"
                        .to_owned(),
                    (Some(_), _) => "; clipped, so the top may have been higher".to_owned(),
                    // The other two can hold at once.
                    (None, _) => {
                        let slow = (top.burn_interval_s > PEAK_INTERVAL_S).then(|| {
                            format!(
                                "sampled as seldom as every {:.3} s in the burn, too seldom to be \
                                 sure of the motor's peak",
                                top.burn_interval_s
                            )
                        });
                        let in_part = "; the accelerometer holds the thrust only in part, with no \
                                       start to it, no end or a gap in it, so the top may have been \
                                       higher";
                        match (top.thrust_in_part, slow) {
                            (true, Some(slow)) => format!("{in_part}. It was also {slow}"),
                            (true, None) => in_part.to_owned(),
                            (false, Some(slow)) => {
                                format!("; {slow}, so the top may have been higher")
                            }
                            (false, None) => String::new(),
                        }
                    }
                });
                if let Some(lower) = top.lower_end_m_s2 {
                    let lower = rounded_down(lower, 1);
                    value.push_str(&format!("; {LOWER_END} {lower:.1} m/s²"));
                }
                value
            }
            LogReading::Withheld(reading) => withheld(reading),
        },
    ));
    match (&document.burnout, collapsed) {
        (LogReading::Withheld(burnout), Some(first)) if burnout.reason == first.reason => {}
        (burnout, _) => lines.push(row(
            "burnout",
            match burnout {
                LogReading::Read(burnout) => {
                    if burnout.is_floor {
                        // A floor: no sooner than the time less its bound, rounded down so the
                        // printed time is as early as the bound allows; later by any amount.
                        let earliest = ((burnout.time_s - burnout.bound_s) * 100.0).floor() / 100.0;
                        let after = burnout
                            .time_after_liftoff_s
                            .map(|after| format!(" ({after:.2} s after liftoff)"))
                            .unwrap_or_default();
                        let lower = burnout
                            .lower_end_s
                            .map(|lower| format!("; {LOWER_END} {:.2} s", rounded_down(lower, 2)))
                            .unwrap_or_default();
                        format!(
                            "no sooner than {earliest:.2} s: the top speed's time, {:.2} s{after}, \
                             less its bound, {} s. Derived from the heights, burnout may have come \
                             later by any amount{lower}",
                            burnout.time_s,
                            seconds_bound(burnout.bound_s)
                        )
                    } else {
                        let after = burnout
                            .time_after_liftoff_s
                            .map(|after| format!(", {after:.2} s after liftoff"))
                            .unwrap_or_default();
                        format!(
                            "{:.2} s, within {} s{}{after}: from the accelerometer",
                            burnout.time_s,
                            seconds_bound(burnout.bound_s),
                            time_interval(burnout.interval_s)
                        )
                    }
                }
                LogReading::Withheld(reading) => withheld_after(
                    reading,
                    &[
                        (
                            "the top acceleration",
                            withheld_of(&document.max_acceleration),
                        ),
                        ("the top speed", withheld_of(&document.max_speed)),
                    ],
                ),
            },
        )),
    }
    match &document.smoother {
        SmootherOutcome::Read(read) => {
            lines.push(row(
                "smoothed apogee",
                match read.apogee_height_interval_m {
                    Some(stated) => format!(
                        "{}, 90% interval {}, at {:.2} s",
                        meters(read.apogee_height_m),
                        meters_interval(stated.low, stated.high),
                        read.apogee_time_s
                    ),
                    None => format!(
                        "{}, at {:.2} s; the log ends at its peak, so the rocket may have gone \
                         higher",
                        meters(read.apogee_height_m),
                        read.apogee_time_s
                    ),
                },
            ));
            for (k, line) in read.card.iter().enumerate() {
                lines.push(row(if k == 0 { "health card" } else { "" }, line.clone()));
            }
        }
        // With no reading of the track at all, its row has said why.
        SmootherOutcome::Withheld(_) if collapsed.is_some() => {}
        SmootherOutcome::Withheld(withheld) => {
            lines.push(row("smoother", format!("withheld: {}", withheld.detail)));
        }
    }
    if let Some(air) = &document.known_air {
        lines.extend(known_air_lines(air, &row));
    }
    lines
}

/// The rows of the readings corrected for the day's air given, after a line saying what air.
fn known_air_lines(air: &KnownAirReading, row: &dyn Fn(&str, String) -> String) -> Vec<String> {
    let from = match air.pad_altitude_from {
        PadAltitudeSource::LogPressure => "from the log's pressure",
        PadAltitudeSource::LogAltitudeMsl => "from the log's altitude above sea level",
        PadAltitudeSource::GivenPressure => "from --pressure",
    };
    let side = if air.offset_k >= 0.0 { "over" } else { "under" };
    let mut lines = vec![
        String::new(),
        format!(
            "with the day's air: the pad at {:.1} °C, {:.1} K {side} the standard's at its \
             pressure altitude, {} ({from}); each height times {:.4}, then a 90% interval \
             fitted with the air's errors drawn",
            air.pad_temperature_k - 273.15,
            air.offset_k.abs(),
            meters(air.pad_pressure_altitude_m),
            air.factor
        ),
    ];
    if air.offset_k.abs() > AIR_TEMPERATURE_SPREAD_K {
        lines.push(format!(
            "note: the intervals were fitted on days within {AIR_TEMPERATURE_SPREAD_K:.0} K of \
             standard; on this day, {:.1} K off, they are less sure than 90%",
            air.offset_k.abs()
        ));
    }
    let uncorrected = |reason: UncorrectedReason| match reason {
        UncorrectedReason::NotRead => "not corrected: no reading with an interval to correct",
        UncorrectedReason::AboveTropopause => {
            "not corrected: the flight passes 11 km of pressure altitude, where the standard's \
             lapse ends"
        }
        UncorrectedReason::Transonic => {
            "withheld: corrected, the top speed reaches 227.7 m/s, where the barometer's port may \
             read the transonic flow over the nose"
        }
    };
    let text = |reading: &CorrectedReading, value: &dyn Fn(&CorrectedValue) -> String| match reading
    {
        CorrectedReading::Read(read) => value(read),
        CorrectedReading::Uncorrected(why) => uncorrected(why.reason).to_owned(),
    };
    lines.push(row(
        "apogee",
        text(&air.apogee_height_m, &|read| {
            format!(
                "{} above the pad, 90% interval {}",
                meters(read.value),
                meters_interval(read.interval.low, read.interval.high)
            )
        }),
    ));
    lines.push(row(
        "top speed",
        text(&air.top_speed_m_s, &|read| {
            format!(
                "{} up, 90% interval {}",
                speed_down(read.value),
                speed_interval(read.interval.low, read.interval.high)
            )
        }),
    ));
    lines.push(row(
        "descent rate",
        text(&air.descent_rate_m_s, &|read| {
            format!(
                "{} mean, 90% interval {}",
                speed_up(read.value),
                speed_interval(read.interval.low, read.interval.high)
            )
        }),
    ));
    lines
}

/// The day's air, where the log's temperature at the pad lies past the bounds' allowance for it.
fn uncovered_air(document: &Analyze) -> Option<&DayAirReading> {
    document.day_air.as_ref().filter(|air| !air.covered)
}

/// The day's air past the bounds' allowance, said once above the readings: the log's temperature
/// at the pad, its offset from the standard and where the pad's height came from. The column is
/// named in backticks, as the file names it, so a `Temperature (F)` beside a figure in kelvin reads
/// as the column's name, not the figure's unit.
fn day_air_line(air: &DayAirReading) -> String {
    let side = if air.offset_k > 0.0 { "over" } else { "under" };
    let height = meters(air.pad_height_msl_m);
    let at = match air.pad_height_from {
        PadHeightSource::Pressure => format!("at the pad's pressure altitude, {height}"),
        PadHeightSource::AltitudeMsl => {
            format!("at {height} above sea level (from its altitude above sea level)")
        }
        PadHeightSource::StatedGroundElevation => {
            format!("at {height} above sea level (from the logger's stated ground elevation)")
        }
        PadHeightSource::Other => format!("at {height} above sea level"),
    };
    format!(
        "the day's air: the log's `{}` column reads {:.1} K at the pad, {} K {side} standard {at}, \
         past the {AIR_TEMPERATURE_SPREAD_K} K the bounds allow; a logger's sensor in a warm bay \
         can read above the air",
        air.temperature_column,
        air.pad_temperature_k,
        fixed_up(air.offset_k.abs()),
    )
}

/// How far a day past the bounds' allowance may move every barometric reading at once, for a result
/// that gives the readings without [`day_air_note`] beside each.
fn day_air_reach(air: &DayAirReading) -> String {
    let way = if air.offset_k > 0.0 { "above" } else { "below" };
    let share = fixed_up(100.0 * air.share);
    let allowed = 100.0 * TEMPERATURE_SHARE;
    let true_values = "the true heights, speeds and descent rates";
    if air.share <= TEMPERATURE_SHARE {
        // Rounded up the two could print as 7.0% within 6.9%, so the share is left to the bounds.
        return format!(
            "At this flight's height that puts {true_values} no further {way} the barometer's \
             readings than the {allowed:.1}% their bounds allow"
        );
    }
    format!(
        "That may put {true_values} up to {share}% {way} the barometer's readings, where their \
         bounds allow {allowed:.1}%"
    )
}

/// The note on a log whose temperature at the pad lies past the bounds' allowance, as one line for
/// `hpr compare` and `hpr fit`, whose rows print the log's readings with the same bounds as
/// `hpr analyze`'s.
pub(crate) fn day_air_notes(read: &Readings) -> Option<String> {
    let air = day_air(read.day_air.as_ref().filter(|air| !air.covered)?);
    Some(format!("{}. {}", day_air_line(&air), day_air_reach(&air)))
}

/// The note beside a barometric reading on a day past the bounds' allowance: how far the true
/// value may lie from the reading, `share × value`, rounded up, and which way. A day just past
/// 15 K over a low flight, whose standard air is warmer, can move a reading by less than the
/// bound's own share, [`TEMPERATURE_SHARE`]; the note then says the day is past 15 K but within
/// that share here.
fn day_air_note(air: &DayAirReading, what: &str, size: &str) -> String {
    let way = if air.offset_k > 0.0 { "above" } else { "below" };
    if air.share <= TEMPERATURE_SHARE {
        return format!(
            "the day is past {AIR_TEMPERATURE_SPREAD_K} K, but at this flight's height the day's \
             air may put the true {what} only {size} {way} the reading, within the bound's {:.1}% \
             for the day's air",
            100.0 * TEMPERATURE_SHARE
        );
    }
    format!(
        "the day's air may put the true {what} up to {size} {way} the reading, {}%, where the \
         bound allows {:.1}% for the day's air",
        fixed_up(100.0 * air.share),
        100.0 * TEMPERATURE_SHARE
    )
}

/// A figure rounded up to a tenth, as a size the reader shouldn't take for less than it is.
fn fixed_up(value: f64) -> String {
    format!("{:.1}", rounded_up(value, 1))
}

/// How a floor's lower end is named in the text: on the synthetic flights, about 95% of truths lay
/// above it.
const LOWER_END: &str = "95% lower end";

/// A 90% interval on a time, after its reading's bound; nothing without one.
fn time_interval(interval: Option<ReadingInterval>) -> String {
    interval
        .map(|i| format!(", 90% interval {}", seconds_interval(i.low, i.high)))
        .unwrap_or_default()
}

/// A 90% interval on a height, after its reading's bound; nothing without one.
fn height_interval(interval: Option<ReadingInterval>) -> String {
    interval
        .map(|i| format!(", 90% interval {}", meters_interval(i.low, i.high)))
        .unwrap_or_default()
}

/// A 90% interval on a speed, after its reading's bound; nothing without one.
fn rate_interval(interval: Option<ReadingInterval>) -> String {
    interval
        .map(|i| format!(", 90% interval {}", speed_interval(i.low, i.high)))
        .unwrap_or_default()
}

/// The smoother's outcome as the document holds it.
fn smoother_outcome(log: &FlightLog, read: &Readings) -> SmootherOutcome {
    let smoothed = match smoother::smooth_with(log, read, Options::default()) {
        Ok(smoothed) => smoothed,
        Err(withheld) => return SmootherOutcome::Withheld(withheld),
    };
    let Some(state) = smoothed.at(smoothed.apogee_time_s) else {
        return SmootherOutcome::Withheld(smoother::Withheld {
            reason: smoother::Reason::Diverged,
            detail: "the smoothed track holds no apogee".to_owned(),
        });
    };
    let half = INTERVAL_Z * state.height_sd_m;
    let card = smoothed.health.card();
    SmootherOutcome::Read(Box::new(SmootherReading {
        apogee_time_s: smoothed.apogee_time_s,
        apogee_height_m: state.height_m,
        apogee_height_sd_m: state.height_sd_m,
        apogee_height_interval_m: (!smoothed.apogee_is_floor).then_some(ReadingInterval {
            low: state.height_m - half,
            high: state.height_m + half,
        }),
        apogee_is_floor: smoothed.apogee_is_floor,
        liftoff: smoothed.liftoff,
        card: card.lines().map(str::to_owned).collect(),
        // The document holds the track's apogee height alone, so the speed's issue isn't its.
        issues: smoothed
            .issues()
            .into_iter()
            .filter(|issue| issue.bears_on_height())
            .map(|issue| reading_issue(issue.number(), issue.message(), issue.url()))
            .collect(),
        health: smoothed.health,
    }))
}

/// A withheld reading's words, with what a row above already says left to it: a detail the
/// same as one above's is that reading's, and one that ends or starts with it points up.
fn withheld_after(reading: &WithheldReading, above: &[(&str, Option<&WithheldReading>)]) -> String {
    let mut detail = reading.detail.clone();
    for (name, earlier) in above {
        let Some(earlier) = earlier else { continue };
        if detail == earlier.detail {
            return format!("withheld, as {name} is");
        }
        if let Some(head) = detail.strip_suffix(&format!("withheld ({})", earlier.detail)) {
            detail = format!("{head}withheld above");
        }
        if let Some(tail) = detail.strip_prefix(&format!("{}; and ", earlier.detail)) {
            detail = format!("as for {name}; and {tail}");
        }
    }
    format!("withheld: {detail}")
}

/// A canopy's descent: its rate and the leg it was read over, from apogee or the main's opening
/// (found back from landing, so with its own bound) to the main's opening or landing. A leg from
/// apogee is the mean rate from there, the height lost over the time taken, so it takes in the
/// fall from rest at apogee and reads slower than the canopy's steady rate (#1259).
fn descent_row(leg: &DescentReading, to: &str) -> String {
    let from = match &leg.opening {
        Some(opening) => format!(
            "the main's opening at {:.2} s, within {} s{},",
            opening.time_s,
            seconds_bound(opening.bound_s),
            time_interval(opening.interval_s)
        ),
        None => format!("apogee at {:.2} s", leg.from_s),
    };
    let note = match &leg.opening {
        None => {
            "; the mean rate from apogee: height lost over time taken, so the fall from rest there \
             is included"
        }
        Some(opening) if opening.height_is_floor => {
            "; a gap may hide the opening, or it was slow, so the main may have opened higher"
        }
        Some(_) => "",
    };
    format!(
        "{}, within {}{}, from {from} to {to} at {:.2} s, {} to {} up{note}",
        speed_up(leg.rate_m_s),
        speed_bound(leg.bound_m_s),
        rate_interval(leg.interval_m_s),
        leg.to_s,
        meters(leg.from_height_m),
        meters(leg.to_height_m)
    )
}

/// The rows of liftoff, apogee, the top speed and landing, each with the bound its error stays
/// within, rounded up.
fn reading_rows(document: &Analyze, row: &dyn Fn(&str, String) -> String) -> Vec<String> {
    let method = &document.method;
    let air = uncovered_air(document);
    let rate_note = |rate_m_s: f64, what: &str| {
        air.map(|air| {
            row(
                "",
                day_air_note(air, what, &speed_bound(air.share * rate_m_s.abs())),
            )
        })
    };
    let withheld = |reading: &WithheldReading| format!("withheld: {}", reading.detail);
    let mut lines = vec![row(
        "liftoff",
        match &document.liftoff {
            LogReading::Read(liftoff) => {
                format!(
                    "{:.2} s, within {} s{}",
                    liftoff.time_s,
                    seconds_bound(liftoff.bound_s),
                    time_interval(liftoff.interval_s)
                )
            }
            LogReading::Withheld(reading) => withheld(reading),
        },
    )];
    match &document.apogee {
        LogReading::Read(apogee) => {
            let mut value = format!(
                "{} above the pad, within {}{}; at {:.2} s, within {} s{}",
                meters(apogee.height_m),
                meters_bound(apogee.bound_m),
                height_interval(apogee.height_interval_m),
                apogee.time_s,
                seconds_bound(apogee.time_bound_s),
                time_interval(apogee.time_interval_s),
            );
            if let Some(after) = apogee.time_after_liftoff_s {
                value.push_str(&format!(", {after:.2} s after liftoff"));
            }
            if apogee.is_floor {
                value.push_str("; the log ends at its peak, so the rocket may have gone higher");
            }
            lines.push(row("apogee", value));
            if let Some(air) = air {
                let size = meters_bound(air.share * apogee.height_m.abs());
                lines.push(row("", day_air_note(air, "height", &size)));
            }
            // The altimeter's own temperature moved past a line (#871): said beside the apogee.
            if let Some(note) = document
                .sensor_temperature
                .as_ref()
                .and_then(|sensor| sensor.note.as_deref())
            {
                lines.push(row("", note.to_owned()));
            }
            // Above what the median's own rounding of the peak, the track's step and its noise
            // explain, the median set a pulse aside.
            let highest = &apogee.highest_sample;
            let explained = method.peak_bound_m.unwrap_or(0.0)
                + method
                    .step_m
                    .unwrap_or(0.0)
                    .max(method.altitude_resolution_m)
                + readings::NOISE_M;
            if highest.altitude_m - apogee.altitude_m > explained {
                lines.push(row(
                    "",
                    format!(
                        "highest sample {} above the pad at {:.2} s, set aside by the median",
                        meters(highest.altitude_m - method.pad_altitude_m.unwrap_or(0.0)),
                        highest.time_s
                    ),
                ));
            }
        }
        LogReading::Withheld(reading) => lines.push(row("apogee", withheld(reading))),
    }
    lines.push(row(
        "top speed",
        match &document.max_speed {
            LogReading::Read(top) => format!(
                "{}, within {}{}, at {:.2} s, {} up: derived from the heights{}",
                speed_down(top.speed_m_s),
                speed_bound(top.bound_m_s),
                rate_interval(top.interval_m_s),
                top.time_s,
                meters(top.height_m),
                if top.is_floor {
                    "; the log ends at its peak, so the rocket may have gone faster"
                } else {
                    ""
                }
            ),
            LogReading::Withheld(reading) => withheld(reading),
        },
    ));
    if let LogReading::Read(top) = &document.max_speed {
        lines.extend(rate_note(top.speed_m_s, "speed"));
    }
    lines.push(row(
        "landing",
        match &document.landing {
            LogReading::Read(landing) => {
                let mut value = format!(
                    "{:.2} s, within {} s{}",
                    landing.time_s,
                    seconds_bound(landing.bound_s),
                    time_interval(landing.interval_s)
                );
                value.push_str(&format!(
                    "; {:.2} s from apogee, at {} on average, within {}{}",
                    landing.descent_time_s,
                    speed_up(landing.mean_descent_rate_m_s),
                    speed_bound(landing.mean_descent_rate_bound_m_s),
                    rate_interval(landing.mean_descent_rate_interval_m_s)
                ));
                value
            }
            LogReading::Withheld(reading) => withheld(reading),
        },
    ));
    if let LogReading::Read(landing) = &document.landing {
        lines.extend(rate_note(landing.mean_descent_rate_m_s, "mean rate"));
    }
    let above = [
        ("liftoff", withheld_of(&document.liftoff)),
        ("landing", withheld_of(&document.landing)),
    ];
    lines.push(row(
        "flight time",
        match &document.flight_time {
            LogReading::Read(flight) => format!(
                "{:.2} s, within {} s{}",
                flight.time_s,
                seconds_bound(flight.bound_s),
                time_interval(flight.interval_s)
            ),
            LogReading::Withheld(reading) => withheld_after(reading, &above),
        },
    ));
    lines.push(row(
        "drogue descent",
        match &document.drogue_descent {
            LogReading::Read(leg) => descent_row(leg, "the main's opening"),
            LogReading::Withheld(reading) => withheld_after(reading, &above),
        },
    ));
    if let LogReading::Read(leg) = &document.drogue_descent {
        lines.extend(rate_note(leg.rate_m_s, "rate"));
    }
    lines.push(row(
        "main descent",
        match &document.main_descent {
            LogReading::Read(leg) => descent_row(leg, "landing"),
            LogReading::Withheld(reading) => withheld_after(reading, &above),
        },
    ));
    if let LogReading::Read(leg) = &document.main_descent {
        lines.extend(rate_note(leg.rate_m_s, "rate"));
    }
    lines
}

/// The reading's withholding, if it was withheld.
fn withheld_of<T>(reading: &LogReading<T>) -> Option<&WithheldReading> {
    match reading {
        LogReading::Read(_) => None,
        LogReading::Withheld(withheld) => Some(withheld),
    }
}

/// What a channel measures, in words: its JSON name, its words spaced.
fn quantity_words(quantity: Quantity) -> String {
    match quantity {
        Quantity::GnssAltitude => "GNSS altitude".to_owned(),
        Quantity::AltitudeMsl => "altitude above sea level".to_owned(),
        _ => serde_json::to_value(quantity)
            .ok()
            .and_then(|value| value.as_str().map(|name| name.replace('_', " ")))
            .unwrap_or_default(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A reading withheld for want of one above it points up: the library gives the earlier
    /// reading's detail in brackets at the end (ADR-390 §3), and that bracket becomes "withheld
    /// above". A detail the same as one above's is that reading's.
    #[test]
    fn a_withheld_reading_points_up_to_the_one_it_needs() {
        let reading = |detail: &str| WithheldReading {
            reason: WithheldReason::EndsBeforeLanding,
            detail: detail.to_owned(),
        };
        let landing = reading("the log ends at 40.00 s, 280.8 m above the pad");
        let time = reading(
            "the flight time needs landing, which is withheld (the log ends at 40.00 s, 280.8 m \
             above the pad)",
        );
        assert_eq!(
            withheld_after(&time, &[("landing", Some(&landing))]),
            "withheld: the flight time needs landing, which is withheld above"
        );
        assert_eq!(
            withheld_after(&landing, &[("landing", Some(&landing))]),
            "withheld, as landing is"
        );
        assert_eq!(
            withheld_after(&time, &[]),
            format!("withheld: {}", time.detail)
        );
    }

    /// A top acceleration reads in g too, standard gravity, in brackets after the m/s² (issue
    /// #392), and its bound rounded up. The reading is set by hand on a log with no
    /// accelerometer, at a value where a rounded 9.81 m/s² would print another tenth and a bound
    /// rounded to the nearest a tenth less.
    #[test]
    fn a_top_acceleration_gives_g() {
        let text = include_str!("../../../validation/fixtures/logs/synthetic-pnut.pf2");
        let log = hpr::hpr_flightdata::perfectflite::read(text).unwrap();
        let args = AnalyzeArgs {
            log: "synthetic-pnut.pf2".to_owned(),
            with: Vec::new(),
            stages: false,
            mapping: None,
            layout: None,
            sheet: None,
            recording: None,
            fip_header: None,
            print_mapping: false,
            record: false,
            ghost: Vec::new(),
            pad: None,
            beside: ghost::Beside::default(),
            height_reads: None,
            temperature: None,
            pressure: None,
        };
        let mut document = document(&args, &log, &readings::read(&log));
        document.max_acceleration = LogReading::Read(MaxAccelerationReading {
            acceleration_m_s2: 1000.0,
            bound_m_s2: 101.04,
            interval_m_s2: None,
            lower_end_m_s2: None,
            time_s: 0.75,
            range_m_s2: None,
            is_floor: false,
            thrust_in_part: false,
            burn_interval_s: 0.01,
            clip: None,
            source: ReadingSource::Accelerometer,
            provenance: ReadingProvenance::Measured,
            method: ReadingMethod::HighestReading,
        });
        let lines = text_lines(&document);
        assert!(
            lines.iter().any(|line| line
                == "top acceleration  1000.0 m/s² (102.0 g), within 101.1 m/s², at 0.75 s"),
            "{lines:#?}"
        );
    }

    /// The synthetic Pnut log, its temperature channel set to `temperature_k` on the pad and half
    /// a kelvin less from 5 s on, so that it varies as a sensor's does, and its text. With `None`,
    /// the fixture's own channel, 70 °F throughout.
    fn pnut_at(temperature_k: Option<f64>) -> (Analyze, Vec<String>) {
        pnut_with(temperature_k, 0.5)
    }

    /// [`pnut_at`], the channel `drop_k` less from 5 s on: 0 for one value throughout.
    fn pnut_with(temperature_k: Option<f64>, drop_k: f64) -> (Analyze, Vec<String>) {
        pnut_as(|log| {
            for channel in &mut log.channels {
                if let Some(temperature_k) = temperature_k
                    && channel.quantity == Quantity::Temperature
                {
                    for (value, t) in channel.values.iter_mut().zip(&channel.time_s) {
                        *value = temperature_k - if *t >= 5.0 { drop_k } else { 0.0 };
                    }
                }
            }
        })
    }

    /// The synthetic Pnut log, changed by `change`, and its text.
    fn pnut_as(change: impl FnOnce(&mut FlightLog)) -> (Analyze, Vec<String>) {
        let text = include_str!("../../../validation/fixtures/logs/synthetic-pnut.pf2");
        let mut log = hpr::hpr_flightdata::perfectflite::read(text).unwrap();
        change(&mut log);
        let args = AnalyzeArgs {
            log: "synthetic-pnut.pf2".to_owned(),
            with: Vec::new(),
            stages: false,
            mapping: None,
            layout: None,
            sheet: None,
            recording: None,
            fip_header: None,
            print_mapping: false,
            record: false,
            ghost: Vec::new(),
            pad: None,
            beside: ghost::Beside::default(),
            height_reads: None,
            temperature: None,
            pressure: None,
        };
        let document = document(&args, &log, &readings::read(&log));
        let lines = text_lines(&document);
        (document, lines)
    }

    /// The line below each barometric reading the day's air moves, worked here from the document:
    /// `note(what, size)`, the size the reading's share rounded up, as a height or a speed.
    fn expected_notes(
        document: &Analyze,
        note: &dyn Fn(&str, String) -> String,
    ) -> Vec<(&'static str, String)> {
        let share = document.day_air.as_ref().expect("the day's air").share;
        let LogReading::Read(apogee) = &document.apogee else {
            panic!("{:?}", document.apogee);
        };
        let LogReading::Read(top) = &document.max_speed else {
            panic!("{:?}", document.max_speed);
        };
        let LogReading::Read(landing) = &document.landing else {
            panic!("{:?}", document.landing);
        };
        let LogReading::Read(drogue) = &document.drogue_descent else {
            panic!("{:?}", document.drogue_descent);
        };
        let LogReading::Read(main) = &document.main_descent else {
            panic!("{:?}", document.main_descent);
        };
        let rate = |rate_m_s: f64| speed_bound(share * rate_m_s.abs());
        [
            (
                "apogee ",
                note("height", meters_bound(share * apogee.height_m)),
            ),
            ("top speed ", note("speed", rate(top.speed_m_s))),
            (
                "landing ",
                note("mean rate", rate(landing.mean_descent_rate_m_s)),
            ),
            ("drogue descent ", note("rate", rate(drogue.rate_m_s))),
            ("main descent ", note("rate", rate(main.rate_m_s))),
        ]
        .into_iter()
        .map(|(name, line)| (name, format!("{:<18}{line}", "")))
        .collect()
    }

    /// Each expected note sits on the line below its reading's row.
    fn assert_notes(lines: &[String], notes: &[(&str, String)]) {
        for (name, note) in notes {
            let at = lines
                .iter()
                .position(|line| line.starts_with(name))
                .unwrap_or_else(|| panic!("{name}: {lines:#?}"));
            assert_eq!(&lines[at + 1], note, "{name}: {lines:#?}");
        }
    }

    /// A pad 45 °C at a field the logger states 600 ft up, 31.2 K over standard (#1259): a line
    /// above the readings says so, and each barometric reading the day's air moves carries a note
    /// below it, its size the share of the reading rounded up, the true value above the reading.
    /// At 70 °F, 7.3 K over, the bounds cover the day: no note. The fixture's own 70 °F, one value
    /// throughout but not a unit's zero, is read the same: covered, no note. Its 0 °F, one value
    /// throughout, is a logger with no sensor: no day's air.
    #[test]
    fn a_hot_day_notes_each_barometric_reading() {
        let (document, lines) = pnut_at(Some(318.15));
        let air = document.day_air.as_ref().expect("the day's air");
        assert!(!air.covered && air.offset_k > 31.0, "{air:?}");
        assert!(air.share > TEMPERATURE_SHARE, "{air:?}");
        assert_eq!(air.pad_height_from, PadHeightSource::StatedGroundElevation);
        assert!(
            lines.contains(
                &"the day's air: the log's `Temperature (F)` column reads 318.1 K at the pad, \
                  31.2 K over standard at 182.9 m (600 ft) above sea level (from the logger's \
                  stated ground elevation), past the 15 K the bounds allow; a logger's sensor in a \
                  warm bay can read above the air"
                    .to_owned()
            ),
            "{lines:#?}"
        );
        let percent = rounded_up(100.0 * air.share, 1);
        let notes = expected_notes(&document, &|what, size| {
            format!(
                "the day's air may put the true {what} up to {size} above the reading, \
                 {percent:.1}%, where the bound allows 6.9% for the day's air"
            )
        });
        assert_notes(&lines, &notes);

        let (document, lines) = pnut_at(Some(294.261));
        assert!(document.day_air.is_some_and(|air| air.covered));
        assert!(
            !lines.iter().any(|line| line.contains("day's air")),
            "{lines:#?}"
        );
        let (document, lines) = pnut_at(None);
        assert!(document.day_air.is_some_and(|air| air.covered));
        assert!(
            !lines.iter().any(|line| line.contains("day's air")),
            "{lines:#?}"
        );
        let (document, lines) = pnut_with(Some((0.0 - 32.0) * 5.0 / 9.0 + 273.15), 0.0);
        assert_eq!(document.day_air, None);
        assert!(
            !lines.iter().any(|line| line.contains("day's air")),
            "{lines:#?}"
        );
    }

    /// A logger quantized to a degree can read one value over a short log: a constant 318.15 K
    /// (113 °F) isn't a unit's zero, so it is read, and the hot notes fire as on a varying channel.
    #[test]
    fn a_constant_hot_reading_is_noted() {
        let (document, lines) = pnut_with(Some(318.15), 0.0);
        let air = document.day_air.as_ref().expect("the day's air");
        assert!(!air.covered && air.offset_k > 31.0, "{air:?}");
        let percent = rounded_up(100.0 * air.share, 1);
        let notes = expected_notes(&document, &|what, size| {
            format!(
                "the day's air may put the true {what} up to {size} above the reading, \
                 {percent:.1}%, where the bound allows 6.9% for the day's air"
            )
        });
        assert_notes(&lines, &notes);
    }

    /// A pad 250 K, 37.0 K under standard: the line says under, and each note puts the true value
    /// below the reading, with its size.
    #[test]
    fn a_cold_day_notes_each_reading_the_other_way() {
        let (document, lines) = pnut_at(Some(250.0));
        let air = document.day_air.as_ref().expect("the day's air");
        assert!(!air.covered && air.offset_k < -36.0, "{air:?}");
        assert!(air.share > TEMPERATURE_SHARE, "{air:?}");
        assert!(
            lines.contains(
                &"the day's air: the log's `Temperature (F)` column reads 250.0 K at the pad, \
                  37.0 K under standard at 182.9 m (600 ft) above sea level (from the logger's \
                  stated ground elevation), past the 15 K the bounds allow; a logger's sensor in a \
                  warm bay can read above the air"
                    .to_owned()
            ),
            "{lines:#?}"
        );
        let percent = rounded_up(100.0 * air.share, 1);
        let notes = expected_notes(&document, &|what, size| {
            format!(
                "the day's air may put the true {what} up to {size} below the reading, \
                 {percent:.1}%, where the bound allows 6.9% for the day's air"
            )
        });
        assert_notes(&lines, &notes);
    }

    /// A pad 16 K over standard, past the 15 K, under a flight low enough that its share stays
    /// within the bound's 6.92%: the notes still fire, and say the day's air is within the bound's
    /// share here rather than set a larger figure beside a smaller one.
    #[test]
    fn a_day_just_past_15_k_says_its_share_is_within_the_bound() {
        let (document, lines) = pnut_at(Some(288.15 - 0.0065 * 600.0 * 0.3048 + 16.0));
        let air = document.day_air.as_ref().expect("the day's air");
        assert!(!air.covered, "{air:?}");
        assert!(air.share <= TEMPERATURE_SHARE, "{air:?}");
        let notes = expected_notes(&document, &|what, size| {
            format!(
                "the day is past 15 K, but at this flight's height the day's air may put the true \
                 {what} only {size} above the reading, within the bound's 6.9% for the day's air"
            )
        });
        assert_notes(&lines, &notes);
    }

    /// A pad height from a pressure channel is named as the pad's pressure altitude, not a height
    /// above sea level.
    #[test]
    fn a_pad_height_from_pressure_is_called_its_pressure_altitude() {
        let air = DayAirReading {
            pad_temperature_k: 307.41,
            temperature_column: "Temperature (C)".to_owned(),
            pad_height_msl_m: 1_088.0,
            pad_height_from: PadHeightSource::Pressure,
            pad_standard_temperature_k: 281.078,
            offset_k: 26.332,
            covered: false,
            top_standard_temperature_k: 270.0,
            share: 0.0975,
        };
        assert_eq!(
            day_air_line(&air),
            "the day's air: the log's `Temperature (C)` column reads 307.4 K at the pad, 26.4 K \
             over standard at the pad's pressure altitude, 1088.0 m (3570 ft), past the 15 K the \
             bounds allow; a logger's sensor in a warm bay can read above the air"
        );
    }

    /// The drogue's rate, a leg from apogee, says it is the mean rate from there, the fall from
    /// rest included (#1259); the main's, from its opening, doesn't.
    #[test]
    fn a_leg_from_apogee_says_it_is_the_mean_rate_from_there() {
        let (_, lines) = pnut_at(None);
        let mean = "; the mean rate from apogee: height lost over time taken, so the fall from \
                    rest there is included";
        let line = |name: &str| lines.iter().find(|line| line.starts_with(name)).unwrap();
        assert!(line("drogue descent ").ends_with(mean), "{lines:#?}");
        assert!(!line("main descent ").contains(mean), "{lines:#?}");
    }

    /// The main opened at 21.14 s, 150 m up. With the heights from 21.6 s to 26 s blank, the first one known to be
    /// under it is some 30 m lower, and the row and the JSON say the main may have opened higher.
    #[test]
    fn an_opening_a_gap_may_hide_says_the_main_may_have_opened_higher() {
        let higher =
            "; a gap may hide the opening, or it was slow, so the main may have opened higher";
        for (lost, floor) in [(0.0..0.0, false), (21.6..26.0, true)] {
            let (document, lines) = pnut_as(|log| {
                for (t, height) in log.time_s.iter().zip(&mut log.altitude_m) {
                    if lost.contains(t) {
                        *height = f64::NAN;
                    }
                }
            });
            let row = lines.iter().find(|line| line.starts_with("main descent "));
            assert_eq!(row.unwrap().ends_with(higher), floor, "{lines:#?}");
            let LogReading::Read(main) = &document.main_descent else {
                panic!("{:?}", document.main_descent);
            };
            let opening = main.opening.unwrap();
            assert_eq!(opening.height_is_floor, floor, "{opening:?}");
            assert_eq!(opening.height_m < 140.0, floor, "{opening:?}");
        }
    }

    /// Every reason, source, provenance and method the library has maps to the command's own, of
    /// the same name: a library variant added without a mapping would reach the JSON as `other`.
    #[test]
    fn every_library_reason_and_source_has_its_own_name() {
        for reason in Reason::ALL.iter().copied() {
            let withheld = Reading::<()>::Withheld(readings::Withheld {
                reason,
                detail: String::new(),
            });
            let LogReading::Withheld(mapped) = reading(&withheld, |()| ()) else {
                panic!("{reason:?} read");
            };
            assert_ne!(mapped.reason, WithheldReason::Other, "{reason:?}");
            assert_eq!(
                serde_json::to_value(mapped.reason).unwrap(),
                serde_json::to_value(reason).unwrap()
            );
        }
        for from in Source::ALL.iter().copied() {
            let mapped = source(from);
            assert_ne!(mapped, ReadingSource::Other, "{from:?}");
            assert_eq!(
                serde_json::to_value(mapped).unwrap(),
                serde_json::to_value(from).unwrap()
            );
        }
        for from in Part::ALL.iter().copied() {
            let mapped = reading_part(from);
            assert_ne!(mapped, ReadingPart::Other, "{from:?}");
            assert_eq!(
                serde_json::to_value(mapped).unwrap(),
                serde_json::to_value(from).unwrap()
            );
        }
        for from in Provenance::ALL.iter().copied() {
            let mapped = provenance(from);
            assert_ne!(mapped, ReadingProvenance::Other, "{from:?}");
            assert_eq!(
                serde_json::to_value(mapped).unwrap(),
                serde_json::to_value(from).unwrap()
            );
        }
        for from in Method::ALL.iter().copied() {
            let mapped = method(from);
            assert_ne!(mapped, ReadingMethod::Other, "{from:?}");
            assert_eq!(
                serde_json::to_value(mapped).unwrap(),
                serde_json::to_value(from).unwrap()
            );
        }
        for from in Gravity::ALL.iter().copied() {
            let mapped = gravity(from);
            assert_ne!(mapped, AccelerometerGravity::Other, "{from:?}");
            assert_eq!(
                serde_json::to_value(mapped).unwrap(),
                serde_json::to_value(from).unwrap()
            );
        }
        for from in GravityBy::ALL.iter().copied() {
            let mapped = gravity_by(from);
            assert_ne!(mapped, GravitySettledBy::Other, "{from:?}");
            assert_eq!(
                serde_json::to_value(mapped).unwrap(),
                serde_json::to_value(from).unwrap()
            );
        }
        for from in PadHeightFrom::ALL.iter().copied() {
            let mapped = pad_height_from(from);
            assert_ne!(mapped, PadHeightSource::Other, "{from:?}");
            assert_eq!(
                serde_json::to_value(mapped).unwrap(),
                serde_json::to_value(from).unwrap()
            );
        }
        for from in Clip::ALL.iter().copied() {
            let mapped = clip(from);
            assert_ne!(mapped, ReadingClip::Other, "{from:?}");
            assert_eq!(
                serde_json::to_value(mapped).unwrap(),
                serde_json::to_value(from).unwrap()
            );
        }
    }
}
