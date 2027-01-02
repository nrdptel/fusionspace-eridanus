//! `hpr sim`: a design flown from a rail, its summary printed and its recording exported.
//!
//! The flight is the library's own: the design becomes an [`hpr::Rocket`] with
//! [`hpr::Rocket::from_design`], and [`hpr::Flight::builder`] flies it, so what this prints is
//! what a program calling the facade gets, number for number. A `.ork`'s parachutes and streamers
//! fly as [`hpr::ork::recovery`] maps them, as OpenRocket flies them (ADR-153). A `.ork`
//! configuration whose booster drops away under power flies that separation, and one that then
//! drops its middle stage flies both (ADR-160), each device on its part and a part with none
//! tumbling, as [`hpr::ork::separated_recovery`] maps them (ADR-159);
//! any other design flies its stack whole, which the output's notes say. What would make the
//! flight another rocket than the file's is refused (ADR-106).

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use hpr::hpr_atmos::SoundingProfile;
use hpr::hpr_design::{self, Configuration, Ignition, MountedMotor, ReferenceDiameter, checks};
use hpr::hpr_format::{self, container};
use hpr::hpr_io::ork;
use hpr::hpr_motor::text::{ParseWarning, WarningKind as ReadWarning};
use hpr::hpr_motor::{Catalog, Delay, eng, rse};
use hpr::hpr_net::on_demand::Wanted;
use hpr::hpr_sim::metrics::{self, FlightSummary};
use hpr::hpr_sim::{self, Channel, EnvelopeFlag, FlightSettings, Recorder, export};
use hpr::{Environment, Flight, FlightBuilder, Motor, Rocket};

use crate::choose::{self, Choice};
use crate::motors::MotorFile;
use crate::output::{
    Apogee, BodyPeak, CgSource, DesignConfiguration, DesignFormat, DeviceEvent, EventKind, Export,
    ExportFormat, ExportMeta, FileFormat, FlagKind, InputWarning, IssueKind, Landing, LateIgnition,
    Launch, LeastLowEnd, LeastMargin, LowEnd, Margin, Peak, PlotData, ReferenceKind,
    SimAirframeDrag, SimDelayBand, SimDesign, SimDevice, SimEvent, SimFlag, SimFlight, SimHeld,
    SimIssue, SimMotor, SimMotorSource, SimReference, Stability, Summary, Termination,
    ThrustCurveMotor, WarningKind,
};
use crate::typed::as_given;
use crate::{Failure, Out};

pub use hpr::notes::BRAKED_WITHIN_S;

/// The rail's length when `--rail-length` isn't given, m.
pub const DEFAULT_RAIL_LENGTH_M: f64 = 1.5;

/// The recording's interval when `--interval` isn't given, s.
pub const DEFAULT_INTERVAL_S: f64 = 0.01;

/// The finest recording interval `--interval` takes, s: a finer one fills memory on a long fall,
/// at a million rows every 17 minutes of flight.
pub const MIN_INTERVAL_S: f64 = 0.001;

/// `hpr sim`'s arguments.
#[derive(Debug, clap::Args)]
pub struct SimArgs {
    /// The design, its motor and the launch.
    #[command(flatten)]
    pub flight: FlightArgs,
    /// Write the flight's recording to this file: .csv, .json, .parquet, .geojson or .kml
    /// (repeat for several)
    #[arg(long, value_name = "FILE")]
    pub export: Vec<String>,
    /// Draw the flight's altitude, speed and acceleration against time, its events marked, into
    /// this .svg file
    #[arg(long, value_name = "FILE")]
    pub plot: Option<String>,
    /// The recording's interval, s, at least 0.001; a row is also recorded at every event
    #[arg(long, allow_hyphen_values = true, value_name = "S", default_value_t = DEFAULT_INTERVAL_S, value_parser = crate::typed::number::<f64>())]
    pub interval: f64,
    /// Leave out the apogee's two ranges, and with them the 1000 more flights they come from,
    /// each with the mass without motors, the drag, the motors' impulse and burn time and the
    /// rail's angles scattered. Use it where `hpr sim` runs many times, as in a script
    #[arg(long)]
    pub no_spread: bool,
}

/// What `hpr sim` and `hpr mc` fly: the design, its motor and the launch.
#[derive(Debug, Clone, clap::Args)]
pub struct FlightArgs {
    /// The design: an OpenRocket .ork file, an HPR design (.hpr, or .hprz with its attachments),
    /// or a rocket described in JSON (.json)
    pub design: String,
    /// The motor configuration to fly: its number in the list the output shows, its name, or its
    /// id. Without it, the design's default configuration flies, or its only one
    #[arg(long, value_name = "NAME")]
    pub config: Option<String>,
    /// Fly this motor in place of the configuration's, ignited at launch: a catalog designation or
    /// common name, or a .eng or .rse file
    #[arg(long, value_name = "NAME_OR_FILE")]
    pub motor: Option<String>,
    /// The motor mount that --motor goes in, by its name or its component id; it needs --motor.
    /// Without it, the motor goes in the configuration's mount, or the design's only one
    #[arg(long, value_name = "NAME", requires = "motor")]
    pub mount: Option<String>,
    /// The ejection delay of the motor --motor names: seconds from the end of the burn to the
    /// charge (0 fires it at burnout), or P for a plugged motor. It needs --motor. Without it, the
    /// motor fires no charge
    #[arg(long, allow_hyphen_values = true, value_name = "S_OR_P", requires = "motor", value_parser = DelayArg)]
    pub delay: Option<Delay>,
    /// The launch site's latitude, degrees north (south is negative)
    #[arg(
        long,
        value_name = "DEG",
        default_value_t = 0.0,
        allow_hyphen_values = true,
        value_parser = crate::typed::number::<f64>()
    )]
    pub latitude: f64,
    /// The launch site's longitude, degrees east (west is negative)
    #[arg(
        long,
        value_name = "DEG",
        default_value_t = 0.0,
        allow_hyphen_values = true,
        value_parser = crate::typed::number::<f64>()
    )]
    pub longitude: f64,
    /// The launch site's height above sea level, m
    #[arg(
        long,
        value_name = "M",
        default_value_t = 0.0,
        allow_hyphen_values = true,
        value_parser = crate::typed::number::<f64>()
    )]
    pub elevation: f64,
    /// The rail's length, m, from the rocket's aft end to the rail's top
    #[arg(long, allow_hyphen_values = true, value_name = "M", default_value_t = DEFAULT_RAIL_LENGTH_M, value_parser = crate::typed::number::<f64>())]
    pub rail_length: f64,
    /// The rail's angle above the horizon, degrees [default: 90, vertical]
    #[arg(long, allow_hyphen_values = true, value_name = "DEG", value_parser = crate::typed::number::<f64>())]
    pub inclination: Option<f64>,
    /// The direction the rail leans toward, degrees clockwise from true north [default: 0]
    #[arg(long, value_name = "DEG", allow_hyphen_values = true, value_parser = crate::typed::number::<f64>())]
    pub heading: Option<f64>,
    /// A wind of this speed at every height, m/s [default: calm]
    #[arg(long, allow_hyphen_values = true, value_name = "M_S", value_parser = crate::typed::number::<f64>())]
    pub wind: Option<f64>,
    /// The direction the wind blows from, degrees clockwise from true north
    #[arg(
        long,
        value_name = "DEG",
        default_value_t = 0.0,
        requires = "wind",
        allow_hyphen_values = true,
        value_parser = crate::typed::number::<f64>()
    )]
    pub wind_from: f64,
    /// Fly the air and winds of a weather profile, the JSON file `hpr weather` writes, in place
    /// of the standard atmosphere and --wind. The site's --elevation must lie within the
    /// profile's heights, and its levels must give winds
    #[arg(long, value_name = "FILE", conflicts_with_all = ["wind", "wind_from"])]
    pub weather: Option<String>,
    /// The air's temperature at the pad on the launch day, °C, as you measured it: the standard
    /// atmosphere is shifted to pass through it. Without it, the standard's at --elevation
    #[arg(
        long,
        value_name = "C",
        allow_hyphen_values = true,
        value_parser = crate::typed::number::<f64>(),
        conflicts_with = "weather"
    )]
    pub temperature: Option<f64>,
    /// The air's pressure at the pad on the launch day, hPa: the station's own, not one reduced to
    /// sea level as a weather report's is. Without it, the standard atmosphere's at --elevation
    #[arg(
        long,
        value_name = "HPA",
        allow_hyphen_values = true,
        value_parser = crate::typed::number::<f64>(),
        conflicts_with = "weather"
    )]
    pub pressure: Option<f64>,
    /// Fly a design whose checks find errors, such as a motor wider than its mount. The flight
    /// may not be physical
    #[arg(long)]
    pub accept_design_errors: bool,
    /// Guide the rocket to its last rail guide and free it with no turn. Use it to compare
    /// with a program that has no tip-off phase, such as OpenRocket.
    /// Without this, a design with two or more rail guides tips off: it turns about its last
    /// guide once the one ahead has left the rail
    #[arg(long)]
    pub no_tip_off: bool,
    /// Look up a motor the bundled catalog lacks in the cache of ThrustCurve.org files only,
    /// never on the network
    #[arg(long)]
    pub offline: bool,
}

/// Runs `hpr sim`.
pub(crate) fn run(args: &SimArgs, to: &mut Out<'_>) -> Result<(), Failure> {
    // Everything that can be refused is refused before the flight: the exports, the recording's
    // interval, the design, the motor, the site.
    let (exports, plot) = exports(args)?;
    if args.interval.is_nan() || args.interval < MIN_INTERVAL_S {
        return Err(Failure::helped(
            format!(
                "--interval {}: the recording's interval is at least {MIN_INTERVAL_S} s",
                args.interval
            ),
            interval_help(),
        ));
    }
    let mut recorder = Recorder::new(Channel::ALL.to_vec(), Some(args.interval))
        .map_err(|error| Failure::library(format!("--interval: {error}"), interval_help()))?;
    let setup = Setup::read(&args.flight)?;
    let builder = setup.builder(&args.flight);
    let mut trace = plot.map(|_| crate::plot::Trace::new(args.interval));
    let flight = match (&mut trace, exports.is_empty()) {
        (None, true) => builder.fly(),
        (None, false) => builder.fly_with(&mut recorder),
        (Some(trace), true) => builder.fly_with(trace),
        (Some(trace), false) => builder.fly_with(&mut (&mut recorder, trace)),
    }
    .map_err(|error| flight_refused(&error, &args.flight))?;
    let motors = setup.motors()?;
    let (reference, center_of_gravity) = reference_and_cg(&setup.rocket)?;
    let held = held(&builder, &motors);
    let airframe_drag = airframe_drag(&builder, &flight);
    // The apogee's ranges, from the same flight flown again with its inputs scattered
    // (ADR-387), unless there is no apogee to range, they weren't wanted, the apogee is itself
    // marked as no prediction, or it is only the first peak.
    let unstable = flags(flight.summary())
        .iter()
        .any(|flag| crate::sim_text::is_unstable(flag.flag));
    let (apogee_spread, apogee_spread_not_given, scattered_apogees_m) =
        if flight.summary().apogee.is_none() {
            (
                None,
                Some("the flight reached no apogee".to_owned()),
                Vec::new(),
            )
        } else if args.no_spread {
            (
                None,
                Some(crate::spread::Skipped::Asked.reason()),
                Vec::new(),
            )
        } else if unstable {
            (
                None,
                Some(crate::spread::Skipped::Unstable.reason()),
                Vec::new(),
            )
        } else if !flight.summary().late_ignitions.is_empty() {
            (
                None,
                Some(crate::spread::Skipped::MotorLitAfterApogee.reason()),
                Vec::new(),
            )
        } else {
            crate::spread::fly(&builder, to)
        };
    // The note says what the ranges were checked against only where they are shown.
    let air = crate::trust::Air::of(
        args.flight.weather.as_deref(),
        args.flight.temperature,
        args.flight.pressure,
        unchecked_above_m(
            &args.flight,
            flight
                .summary()
                .apogee
                .as_ref()
                .map(|apogee| args.flight.elevation + apogee.height_above_ground_m),
        ),
    );
    let ranges_shown = apogee_spread
        .as_ref()
        .is_some_and(|spread| !spread.ranges.is_empty());
    let stages = setup.read.rocket.stages.len();
    drop(builder);
    let Setup {
        mut read,
        configurations,
        configuration,
        configuration_name,
        configuration_label,
        flown_motors,
        motor_source: _,
        placed,
        names: _,
        design_name,
        rocket: _,
        environment,
        designed: _,
        devices,
        separations,
        added,
        separations_left_out,
    } = setup;
    read.notes.extend(crate::launch_notes::notes(
        &read.stored,
        &configuration,
        &args.flight,
    ));
    read.notes.extend(crate::motor_cg::note(&flown_motors));
    if ranges_shown {
        let mounts = flown_motors.iter().map(|motor| motor.mount.as_str());
        read.notes.extend(hpr::ranges::drawn_apart(stages, mounts));
        read.notes
            .extend(crate::spread::drops_a_burning_motor(&separations));
    }

    let recovery = recovery_flown(
        &devices,
        (devices.len() - added, &separations),
        flight.result(),
    );
    let held = held.map(|held| predicted(held, &devices, &recovery));
    // The stack's, or the part's that keeps the nose after a split with nothing left to burn.
    let apogee_s = flight.summary().apogee.map(|apogee| apogee.time_s);
    let braked = braked(&recovery, apogee_s);
    read.notes.extend(flight_notes(&recovery, &flight));
    read.notes.extend(hpr::notes::unheard_charges(
        &placed,
        &devices,
        &separations,
        &flight,
    ));
    read.warnings.extend(beyond_profile(
        args.flight.weather.as_deref(),
        flight.beyond_tables(),
        "the flight",
    ));
    read.warnings.extend(crate::spread::past_the_top(
        args.flight.weather.as_deref(),
        environment.sim(),
        hpr_sim::issues::highest_height_m(flight.result(), flight.summary()),
        &scattered_apogees_m,
    ));
    let mut written = Vec::new();
    let name = format!("{design_name}, {configuration_label}");
    let catalog_as_of = crate::motors::catalog_as_of()?;
    let about = About {
        design: file_name(&args.flight.design),
        configuration: configuration_label.clone(),
        catalog_as_of: catalog_as_of.clone(),
        kind: crate::trust::Kind::Simulated,
        trust: crate::trust::flight(air, false),
    };
    for (path, format, meta) in &exports {
        let contents = contents(
            *format,
            &recorder,
            &environment,
            flight.summary(),
            (&name, &about),
            braked,
        )
        .map_err(|error| {
            Failure::library(
                format!("{path}: {error}"),
                "export it in another format, such as .csv; if that fails too, report it with \
                 the command line at https://github.com/nrdptel/fusionspace-eridanus/issues",
            )
        })?;
        std::fs::write(path, contents).map_err(|error| crate::unwritable(path, &error))?;
        if let Some(meta) = meta {
            let document = ExportMeta {
                file: file_name(path),
                design: file_name(&args.flight.design),
                configuration: configuration_label.clone(),
                rows: recorder.rows().len(),
                catalog_as_of: catalog_as_of.clone(),
                kind: crate::trust::Kind::Simulated,
                trust: crate::trust::flight(air, false),
            };
            let mut text = Vec::new();
            crate::write_json(&mut text, &document)
                .and_then(|()| std::fs::write(meta, text))
                .map_err(|error| crate::unwritable(meta, &error))?;
        }
        written.push(Export {
            path: (*path).to_owned(),
            format: *format,
            rows: recorder.rows().len(),
            meta: meta.clone(),
        });
    }
    let mut plot_data = None;
    if let (Some(path), Some(trace)) = (plot, &trace) {
        let (data, meta) = plot_files(path);
        // The fall is hatched from apogee to the first opening, or the end, as the summary marks
        // its peaks there.
        let unpredicted = apogee_s.filter(|_| !braked).map(|apogee_s| {
            let end_s = trace.points().last().map_or(apogee_s, |p| p.time_s);
            let to_s = first_opened(&recovery)
                .map(|(_, opened_s)| opened_s)
                .filter(|opened_s| *opened_s > apogee_s)
                .unwrap_or(end_s);
            (apogee_s, to_s)
        });
        let devices: Vec<String> = recovery.iter().map(|d| d.name.clone()).collect();
        let configuration_line = format!(
            "{}, configuration {configuration_label}",
            file_name(&args.flight.design)
        );
        let trust = crate::trust::flight(air, ranges_shown);
        let figure = crate::plot::svg(&crate::plot::Figure {
            trust: &trust,
            title: &design_name,
            subtitle: &configuration_line,
            catalog_as_of: &catalog_as_of,
            points: trace.points(),
            events: &flight.result().events,
            devices: &devices,
            unpredicted,
            apogee: flight.summary().apogee.map(|apogee| crate::plot::Reading {
                value: apogee.height_above_ground_m,
                time_s: apogee.time_s,
                unpredicted: false,
            }),
            // Marked as the summary's line marks it.
            top_speed: flight.summary().max_speed_m_s.map(|speed| {
                let first_opened_s = first_opened(&recovery).map(|(_, opened_s)| opened_s);
                crate::plot::Reading {
                    value: speed.value,
                    time_s: speed.time_s,
                    unpredicted: !in_fall(&peak(speed, apogee_s), first_opened_s).is_empty(),
                }
            }),
            data_file: &file_name(&data),
            ranges: crate::plot::Ranges::of(
                apogee_spread.as_ref(),
                apogee_spread_not_given.as_deref(),
            ),
        });
        // The figure's data is made first, so a value the CSV refuses leaves no figure naming a
        // file that isn't there.
        // A value that isn't finite comes from the flight itself, which flew without one.
        let text = crate::plot::csv(trace.points())
            .map_err(|error| Failure::helped(format!("{data}: {error}"), crate::BUG_HELP))?;
        std::fs::write(path, figure).map_err(|error| crate::unwritable(path, &error))?;
        // The figure's data beside it, and the CSV's sidecar, as `--export`'s.
        std::fs::write(&data, text).map_err(|error| crate::unwritable(&data, &error))?;
        let document = ExportMeta {
            file: file_name(&data),
            design: file_name(&args.flight.design),
            configuration: configuration_label.clone(),
            rows: trace.points().len(),
            catalog_as_of: catalog_as_of.clone(),
            kind: crate::trust::Kind::Simulated,
            trust: crate::trust::flight(air, false),
        };
        let mut text = Vec::new();
        crate::write_json(&mut text, &document)
            .and_then(|()| std::fs::write(&meta, text))
            .map_err(|error| crate::unwritable(&meta, &error))?;
        plot_data = Some(PlotData {
            path: data,
            rows: trace.points().len(),
            meta,
        });
    }
    // The figure and the exports follow the stack, which ends where it comes apart with nothing
    // left to burn; the parts' descents keep only their events.
    if flight.result().termination == hpr_sim::Termination::Separated
        && (plot.is_some() || !exports.is_empty())
    {
        read.notes.push(format!(
            "the figure and the exported rows end at the split, at {:.3} s: after it, each part's \
             flight is in the events and landings only",
            flight.result().final_sample.time_s
        ));
    }

    let issues = issues(&flight);
    read.notes.extend(flutter_note(&issues, &read.rocket));

    let document = SimFlight {
        kind: crate::trust::Kind::Simulated,
        trust: crate::trust::flight(air, ranges_shown),
        design: SimDesign {
            file: file_name(&args.flight.design),
            format: read.format,
            name: design_name,
            configuration,
            configuration_name,
            configuration_label,
            configurations,
            reference,
            center_of_gravity,
        },
        motors,
        recovery,
        launch: launch(&args.flight),
        summary: summary(flight.summary()),
        events: events(flight.result()),
        exports: written,
        plot: plot.map(str::to_owned),
        plot_data,
        notes: read.notes,
        warnings: read.warnings,
        flags: flags(flight.summary()),
        issues,
        held,
        // A descent with nothing open soon after apogee is no prediction, with or without it.
        airframe_drag: airframe_drag.filter(|_| braked),
        apogee_spread,
        apogee_spread_not_given,
        separations_left_out,
    };
    to.emit(&document, |out, diagnostics| {
        crate::sim_text::print(&document, out, diagnostics)
    })
}

/// A design read and its configuration chosen, as `hpr sim` and `hpr mc` fly it: the rocket with
/// its devices, the launch site and what the output says about them.
pub(crate) struct Setup {
    pub(crate) read: Read,
    pub(crate) configurations: Vec<DesignConfiguration>,
    /// The flown configuration's id.
    pub(crate) configuration: String,
    pub(crate) configuration_name: String,
    /// The configuration as the output names it, with `--motor` and `--delay` where given.
    pub(crate) configuration_label: String,
    pub(crate) flown_motors: Vec<MountedMotor>,
    pub(crate) motor_source: SimMotorSource,
    /// Each motor as the assembly places it: a cluster's tubes and a pod set's pods each carry
    /// one.
    pub(crate) placed: Vec<hpr_design::PlacedMotor>,
    pub(crate) names: Vec<(String, String)>,
    pub(crate) design_name: String,
    pub(crate) rocket: Rocket,
    pub(crate) environment: Environment,
    /// The launch site's environment as the design flies with nothing said of the day: the
    /// standard atmosphere and no wind. `hpr compare` flies it as designed ([M7.3e][m7-3e]).
    ///
    /// [m7-3e]: https://hpr.fusionspace.co/decisions-and-roadmap.html#m7-3e
    pub(crate) designed: Environment,
    /// The devices flown, the last [`Setup::added`] of them HPR Sim's own (a separated flight's
    /// tumbles).
    pub(crate) devices: Vec<hpr::Device>,
    pub(crate) separations: Vec<hpr::Separation>,
    pub(crate) added: usize,
    /// The stages the file parts at or after apogee, by name, which the flight leaves on
    /// ([`late_separations`]).
    pub(crate) separations_left_out: Vec<String>,
}

impl Setup {
    /// What there is to say of the age of each motor fetched from ThrustCurve.org, and of one that
    /// couldn't be saved ([`crate::motor_fetch::age_words`]): for a command with no list of motors to
    /// say it in, as notes.
    pub(crate) fn fetched_notes(&self) -> Vec<String> {
        let given = match &self.motor_source {
            SimMotorSource::ThrustCurve(motor) => Some(&**motor),
            _ => None,
        };
        let of_the_file = self.read.fetched.iter().map(|fetched| &fetched.motor);
        let mut notes = Vec::new();
        for words in given
            .into_iter()
            .chain(of_the_file)
            .flat_map(crate::motor_fetch::age_words)
        {
            // Two mounts can share one fetched motor.
            if !notes.contains(&words) {
                notes.push(words);
            }
        }
        notes
    }

    /// Reads `flight`'s design, chooses its configuration and motor, checks the design, and
    /// makes the rocket, its devices and the launch site. Everything that can be refused before
    /// a flight is refused here.
    pub(crate) fn read(flight: &FlightArgs) -> Result<Self, Failure> {
        launch_checks(flight)?;
        // A `.ork` motor with no curve of its own is fetched for the configuration flown, unless
        // `--motor` replaces it.
        let fetching = flight.motor.is_none().then_some(Fetching {
            config: flight.config.as_deref(),
            offline: flight.offline,
        });
        let mut read = read_design(&flight.design, fetching)?;
        let configurations = read.configurations();
        let (configuration, motor_source) = match &flight.motor {
            Some(name) => {
                let (motor, source, warnings) = motor(name, flight.offline)?;
                let motor = match flight.delay {
                    Some(delay) => motor.with_delay(delay).map_err(|error| {
                        Failure::library(
                            format!("--delay: {error}"),
                            "give the seconds from the burn's end to the charge, such as \
                             `--delay 10`, or `--delay P` for a plugged motor",
                        )
                    })?,
                    None => motor,
                };
                let id = read.swap(flight.config.as_deref(), flight.mount.as_deref(), &motor)?;
                if let Some((mount, bore_m)) = flown_bore_m(&read.rocket, &id) {
                    // ADR-302 §1's guard, against the mount's bore: a common name another
                    // catalog motor shares, which the mount holds better, is ambiguous.
                    if matches!(source, SimMotorSource::Catalog { .. }) {
                        bore_guard(name, bore_m, crate::motors::catalog()?)?;
                    }
                    if let Some(note) = adapter_note(&read.rocket, &motor, &mount, bore_m) {
                        read.notes.push(note);
                    }
                }
                // No motor of the file's flies, so none of their catalog files' warnings stands.
                read.drop_unflown_catalog_warnings(None);
                read.warnings.extend(warnings);
                (id, source)
            }
            None => {
                let id = read.flown(flight.config.as_deref())?;
                read.drop_unflown_catalog_warnings(Some(&id));
                (id, SimMotorSource::Design)
            }
        };
        if matches!(motor_source, SimMotorSource::ThrustCurve(_)) || !read.fetched.is_empty() {
            read.notes
                .push(hpr::hpr_net::thrustcurve::ATTRIBUTION.to_owned());
        }
        let configuration_name = configurations
            .iter()
            .find(|c| c.id == configuration)
            .map(|c| c.name.clone())
            .unwrap_or_default();
        // As flown: after `--motor`, the file's configuration and the motor that replaced its own.
        let flown_label = read
            .rocket
            .configuration(&configuration)
            .map_or_else(|| configuration.clone(), hpr_label);
        let configuration_label = match (
            configurations.iter().find(|c| c.id == configuration),
            flight.motor.is_some(),
        ) {
            (Some(file), false) => file.label.clone(),
            (Some(file), true) => format!(
                "{} with --motor {}{}",
                file.label,
                flight
                    .motor
                    .as_deref()
                    .map_or_else(String::new, crate::printable),
                flight.delay.map_or_else(String::new, |delay| format!(
                    " --delay {}",
                    choose::delay_label(delay)
                ))
            ),
            (None, _) => flown_label,
        };
        // Only the configuration flown: the design's checks look at every configuration, and
        // another's error isn't this flight's.
        read.rocket.configurations.retain(|c| c.id == configuration);
        let flown_motors = read
            .rocket
            .configurations
            .first()
            .map(|flown| flown.motors.clone())
            .unwrap_or_default();
        // A `.ork` configuration's powered separations, flown as the file has them; `--motor` flies
        // none, as a motor of the user's own can't be told when to separate (`Read::swap` refuses a
        // staged configuration).
        let stagings: Vec<ork::Staging> = read
            .ork
            .as_ref()
            .filter(|_| flight.motor.is_none())
            .and_then(|motors| motors.configurations.iter().find(|c| c.id == configuration))
            .map(|chosen| chosen.stagings().cloned().collect())
            .unwrap_or_default();
        // Otherwise the stack flies whole, so a motor lit by its stage's separation would never light.
        if let Some(motor) = flown_motors
            .iter()
            .find(|motor| matches!(motor.ignition, Ignition::Separation { .. }))
            .filter(|_| stagings.is_empty())
        {
            return Err(Failure::helped(
                format!(
                    "configuration {configuration_label} lights {} at its stage's separation, \
                     which hpr sim doesn't fly yet; the library does, as its two-stage examples \
                     show",
                    motor.designation
                ),
                "choose a configuration whose motors all light at launch with --config",
            ));
        }
        let named = names(
            &read.rocket,
            &configurations,
            (&configuration, &configuration_label),
        );
        let (errors, findings): (Vec<_>, Vec<_>) = checks::check(&read.rocket)
            .map_err(|error| unheld(&error, &named))?
            .into_iter()
            .partition(|finding| finding.severity() == checks::Severity::Error);
        if !errors.is_empty() {
            if !flight.accept_design_errors {
                return Err(Failure::helped(
                    format!(
                        "the design's checks found {}: {}",
                        count(errors.len(), "error"),
                        findings_text(&errors, &named)
                    ),
                    "--accept-design-errors flies it anyway, and says so in a note",
                ));
            }
            read.notes.push(format!(
                "flown with --accept-design-errors past {}, so its numbers are not a buildable \
                 rocket's: {}",
                count(errors.len(), "error"),
                findings_text(&errors, &named)
            ));
        }
        read.warnings
            .extend(findings.iter().map(|finding| InputWarning {
                at: "design checks".to_owned(),
                kind: WarningKind::Unusual,
                message: format!(
                    "{}{}",
                    finding.describe(&named),
                    stopped_case_margin(&read.rocket, &configuration, finding).unwrap_or_default()
                ),
            }));
        let assembly = read
            .rocket
            .assemble(&configuration)
            .map_err(|error| unheld(&error, &named))?;
        // The devices, and how many at the end of the list hpr added (a separated flight's tumbles).
        let mut separations_left_out = Vec::new();
        let (devices, separations, added) = if stagings.is_empty() {
            separations_left_out = late_separations(&read, &configuration);
            let devices = flown_recovery(&mut read, &assembly);
            if !separations_left_out.is_empty() {
                read.notes.push(late_separation_note(
                    &separations_left_out,
                    !devices.is_empty(),
                ));
            }
            (devices, Vec::new(), 0)
        } else {
            flown_separation(&mut read, &assembly, &stagings)?
        };
        // How many of each motor fly: a cluster's tubes and a pod set's pods each carry one.
        let placed = assembly.motors;
        let names = component_names(&read.rocket);
        let design_name = read.rocket.name.clone();

        let mut rocket = Rocket::from_design(read.rocket.clone(), &configuration).map_err(input)?;
        for device in &devices {
            rocket.add_parachute(device.clone());
        }
        let mut environment = Environment::new(flight.latitude, flight.longitude, flight.elevation)
            .map_err(|error| {
                Failure::library(
                    format!("the launch site: {error}"),
                    "give the site in degrees and meters, such as `--latitude 32.9 --longitude \
                     -106.9 --elevation 1400`",
                )
            })?;
        let designed = environment.clone();
        if let Some(speed) = flight.wind {
            environment = environment
                .with_constant_wind(speed, flight.wind_from)
                .map_err(|error| {
                    Failure::library(
                        format!("the wind: {error}"),
                        "give the wind's speed in m/s and the direction it blows from in degrees, \
                         such as `--wind 4.5 --wind-from 270`",
                    )
                })?;
        }
        if let Some(path) = &flight.weather {
            let profile = weather_profile(path, flight.elevation)?;
            read.warnings
                .extend(profile_far_from_site(&profile, flight, path));
            read.warnings.extend(profile_unlikely(&profile, path));
            read.warnings.push(profile_time_unchecked(path));
            // `weather_profile` refuses a profile with no winds.
            if let Some(wind) = profile.wind() {
                environment = environment.with_wind(wind.clone());
            }
            environment = environment.with_atmosphere(profile);
        }
        if let Some((air, _)) = pad_air(flight)? {
            environment = environment.with_atmosphere(air);
        }
        Ok(Self {
            read,
            configurations,
            configuration,
            configuration_name,
            configuration_label,
            flown_motors,
            motor_source,
            placed,
            names,
            design_name,
            rocket,
            environment,
            designed,
            devices,
            separations,
            added,
            separations_left_out,
        })
    }

    /// The flight's builder, from `flight`'s rail. The builder's own rail unless an angle is
    /// given, so a vertical launch is the library's default to the bit.
    pub(crate) fn builder(&self, flight: &FlightArgs) -> FlightBuilder<'_> {
        self.builder_in(&self.environment, flight)
    }

    /// [`Setup::builder`] in `environment` in place of the setup's own.
    pub(crate) fn builder_in<'a>(
        &'a self,
        environment: &'a Environment,
        flight: &FlightArgs,
    ) -> FlightBuilder<'a> {
        let mut builder = Flight::builder(&self.rocket, environment, flight.rail_length);
        if let Some(inclination) = flight.inclination {
            builder = builder.inclination_deg(inclination);
        }
        if let Some(heading) = flight.heading {
            builder = builder.heading_deg(heading);
        }
        if !self.separations.is_empty() {
            builder = builder.separations(self.separations.clone());
        }
        if flight.accept_design_errors {
            builder = builder.settings(FlightSettings {
                accept_design_errors: true,
                ..FlightSettings::default()
            });
        }
        builder.tip_off(!flight.no_tip_off)
    }

    /// The motors flown, as the output lists them.
    pub(crate) fn motors(&self) -> Result<Vec<SimMotor>, Failure> {
        // A `.ork` motor with no curve in the file that the reader found in the bundled catalog
        // is dated as one named with `--motor` is: the catalog's as-of date (ADR-214).
        // Its ThrustCurve.org motor and file ids, where it is one.
        let from_catalog = |flown: &MountedMotor| -> Option<(String, String)> {
            if !matches!(self.motor_source, SimMotorSource::Design) {
                return None;
            }
            self.read.ork.as_ref().and_then(|ork| {
                ork.configurations
                    .iter()
                    .filter(|c| c.id == self.configuration)
                    .flat_map(|c| &c.motors)
                    .filter(|motor| {
                        motor.mount == flown.mount && motor.designation == flown.designation
                    })
                    .find_map(|motor| match &motor.curve {
                        ork::Curve::Catalog {
                            motor_id,
                            simfile_id,
                            ..
                        } => Some((motor_id.clone(), simfile_id.clone())),
                        _ => None,
                    })
            })
        };
        let catalog_as_of = if self
            .flown_motors
            .iter()
            .any(|flown| from_catalog(flown).is_some())
        {
            Some(crate::motors::catalog_as_of()?)
        } else {
            None
        };
        self.flown_motors
            .iter()
            .map(|flown| {
                let mine = self.placed.iter().filter(|p| {
                    p.mount == flown.mount && p.mounted.designation == flown.designation
                });
                Ok(SimMotor {
                    designation: flown.designation.clone(),
                    mount: flown.mount.clone(),
                    mount_name: self
                        .names
                        .iter()
                        .find(|(id, _)| *id == flown.mount)
                        .map(|(_, name)| name.clone())
                        .unwrap_or_default(),
                    count: mine.clone().count(),
                    unlit: mine.filter(|p| p.fails).count(),
                    source: self
                        .read
                        .fetched
                        .iter()
                        .find(|fetched| {
                            fetched.mount == flown.mount && fetched.designation == flown.designation
                        })
                        .map_or_else(
                            || match (&catalog_as_of, from_catalog(flown)) {
                                (Some(as_of), Some((motor_id, simfile_id))) => {
                                    SimMotorSource::Catalog {
                                        as_of: as_of.clone(),
                                        motor_id,
                                        simfile_id,
                                    }
                                }
                                _ => self.motor_source.clone(),
                            },
                            |fetched| SimMotorSource::ThrustCurve(Box::new(fetched.motor.clone())),
                        ),
                    ignition: ignition(&flown.ignition, &self.names),
                    delay: flown.delay.map(crate::motors::delay_out).transpose()?,
                })
            })
            .collect::<Result<_, Failure>>()
    }
}

/// What to give `--interval` when it is refused.
fn interval_help() -> String {
    format!("give seconds, at least {MIN_INTERVAL_S}, such as `--interval {DEFAULT_INTERVAL_S}`")
}

/// The launch, as the output states it.
pub(crate) fn launch(flight: &FlightArgs) -> Launch {
    // `Setup::read` refused the pad's air already if it isn't a pad's.
    let pad = pad_air(flight)
        .ok()
        .flatten()
        .and_then(|(air, _)| air.sample(flight.elevation).ok())
        .map(|sample| sample.air);
    Launch {
        latitude_deg: flight.latitude,
        longitude_deg: flight.longitude,
        elevation_m: flight.elevation,
        rail_length_m: flight.rail_length,
        inclination_deg: flight.inclination.unwrap_or(90.0),
        heading_deg: flight.heading.unwrap_or(0.0),
        wind_speed_m_s: flight.weather.is_none().then(|| flight.wind.unwrap_or(0.0)),
        wind_from_deg: flight.weather.is_none().then_some(flight.wind_from),
        atmosphere: match &flight.weather {
            Some(path) => format!("profile {}", file_name(path)),
            None if pad.is_some() => "standard shifted".to_owned(),
            None => "standard".to_owned(),
        },
        pad_temperature_k: pad.map(|air| air.temperature_k),
        pad_pressure_pa: pad.map(|air| air.pressure_pa),
        tip_off: !flight.no_tip_off,
    }
}

/// The air `--temperature` and `--pressure` give at the pad, either one the standard's where it
/// isn't given: the 1976 standard shifted to pass through it ([`hpr::hpr_atmos::Ussa76::anchored`]), with its
/// words; none when neither is given. A value no pad's air takes is refused.
pub(crate) fn pad_air(
    flight: &FlightArgs,
) -> Result<Option<(hpr::hpr_atmos::Ussa76, String)>, Failure> {
    if flight.temperature.is_none() && flight.pressure.is_none() {
        return Ok(None);
    }
    crate::compare::entered(flight.temperature, flight.pressure, flight.elevation).map(Some)
}

/// How far above a field, m, balloon soundings have checked the standard shifted to its air: on
/// hot afternoons the shifted air stays thinner than the day's all the way to 10 km above the
/// field, which leans the apogee high, the safe side
/// (`docs/research/hot-day-lapse-above-3km.md`).
const CHECKED_ABOVE_PAD_M: f64 = 10_000.0;

/// The height above sea level, m, past which that check is not taken to hold: the standard's
/// first layer ends 11 km up, the shifted air stops cooling there, and the note finds the
/// profile "not [checked] above 11 km MSL" (`docs/research/hot-day-lapse-above-3km.md`, *What
/// this suggests*).
const CHECKED_TO_MSL_M: f64 = 11_000.0;

/// The height above sea level, m, above which no sounding backs the air of a flight given
/// `--temperature` that tops out `top_m` above sea level: 10 km above the pad, or 11 km above
/// sea level if that is lower; none unless the pad is warmer than the standard's and the flight
/// climbs past that height.
///
/// The shift adds the pad's offset to the temperature at every height
/// ([`hpr::hpr_atmos::Ussa76::anchored`]), which a real hot day's warmth does not hold to
/// (`docs/physics/atmosphere.md`, *Offsets and launch-site conditions*: +20 K anchored at a
/// 1,400 m field is 14% denser than the standard at 20 km). Up to the height given, soundings
/// find the shifted air too thin; above it the real air stops cooling at its tropopause while
/// the shifted air's pressure excess grows, so the shifted air may turn denser than the day's
/// (the research note's inference, not measured). Air flown denser than the day's makes the
/// apogee read low: the side that flatters a ceiling (decision record ADR-188).
pub(crate) fn unchecked_above_m(flight: &FlightArgs, top_m: Option<f64>) -> Option<f64> {
    let celsius = flight.temperature?;
    let standard = hpr::hpr_atmos::Ussa76::standard()
        .sample(flight.elevation)
        .ok()?
        .air;
    // The soundings are hot afternoons': a pad no warmer than the standard's gets no height.
    if celsius + 273.15 <= standard.temperature_k {
        return None;
    }
    let checked_to_m = (flight.elevation + CHECKED_ABOVE_PAD_M).min(CHECKED_TO_MSL_M);
    // A top that is no number is above nothing.
    (top_m? > checked_to_m).then_some(checked_to_m)
}

/// The weather profile at `path`, the JSON `hpr weather` writes, read with
/// [`SoundingProfile`]'s own checks; refused when the site's elevation, `elevation_m` above sea
/// level, lies outside the profile's levels, where its air would be the standard atmosphere's
/// shape stretched past the soundings rather than the day's.
fn weather_profile(path: &str, elevation_m: f64) -> Result<SoundingProfile, Failure> {
    let shown = crate::printable(path);
    let help = "give the JSON file `hpr weather` writes with --output, such as `hpr weather \
                open-meteo --latitude 32.99 --longitude -106.97 --time 2026-06-21T15:00Z \
                --output profile.json`";
    let bytes = crate::read_file(path)?;
    let profile: SoundingProfile = serde_json::from_slice(&bytes).map_err(|error| {
        Failure::helped(format!("{shown} is not a weather profile: {error}"), help)
    })?;
    flyable_profile(profile, elevation_m, &shown, help)
}

/// `profile`, named `shown` in a refusal, if it can be flown from a site `elevation_m` above sea
/// level: it has levels, it gives winds, and the site lies within its heights. `help` says where
/// a profile comes from.
pub(crate) fn flyable_profile(
    profile: SoundingProfile,
    elevation_m: f64,
    shown: &str,
    help: &str,
) -> Result<SoundingProfile, Failure> {
    // A profile holds at least one level, its heights increasing: `SoundingProfile`'s checks
    // refuse any other.
    let (Some(lowest), Some(highest)) = (profile.levels().first(), profile.levels().last()) else {
        return Err(Failure::helped(
            format!("{shown}: the profile has no levels"),
            help,
        ));
    };
    // The output says the profile's winds were flown, so a profile with none is refused rather
    // than flown in calm air under that name.
    if profile.wind().is_none() {
        return Err(Failure::helped(
            format!("{shown}: the profile gives no winds, and `--weather` flies its air and winds"),
            "give a profile whose levels hold `wind_speed_m_s` and `wind_direction_from_rad`, as \
             `hpr weather` writes, or fly the standard atmosphere with --wind",
        ));
    }
    let (low_m, high_m) = (lowest.height_msl_m, highest.height_msl_m);
    if !(low_m..=high_m).contains(&elevation_m) {
        // The range shown to 0.1 m, rounded inward so any height typed from it is inside.
        let (low_shown, high_shown) = if high_m - low_m < 0.2 {
            (low_m, high_m)
        } else {
            ((low_m * 10.0).ceil() / 10.0, (high_m * 10.0).floor() / 10.0)
        };
        return Err(Failure::helped(
            format!(
                "--elevation {elevation_m}: the site lies outside the heights of {shown}, \
                 {low_shown} to {high_shown} m above sea level"
            ),
            format!(
                "give the site's elevation within them, such as its lowest level, \
                 `--elevation {low_m}`, or a profile fetched for this site"
            ),
        ));
    }
    Ok(profile)
}

/// How far a `--weather` profile's position may lie from the site, m, before `hpr sim` and
/// `hpr mc` warn (#1222): 100 km, a judgment, not a measured limit. `hpr weather`'s GFS, RAP and
/// ERA5 profiles are interpolated to the site itself. Open-Meteo answers for a grid point of its
/// model near the site: by default one on land at a like height, not always the nearest
/// (<https://open-meteo.com/en/docs>, `cell_selection`). The nearest on a 0.25° grid is at most
/// half a cell's diagonal away, 19.6 km at the equator, about a fifth of the threshold. A balloon
/// sounding is measured at its station, which may be farther: the warning then says how far.
pub const PROFILE_DISTANCE_WARNING_M: f64 = 100_000.0;

/// A warning, at the profile's file, when the site lies more than [`PROFILE_DISTANCE_WARNING_M`]
/// from where `profile` was measured, along the WGS 84 ellipsoid (Karney's geodesic). A profile
/// that keeps no longitude, as files written before #1222 don't, is measured on the site's
/// meridian, so only the latitudes' difference counts; the warning then says so.
fn profile_far_from_site(
    profile: &SoundingProfile,
    flight: &FlightArgs,
    path: &str,
) -> Option<InputWarning> {
    use hpr::hpr_core::geodesy::{Ellipsoid, Geodetic};
    let site_latitude_rad = flight.latitude.to_radians();
    let site_longitude_rad = flight.longitude.to_radians();
    let profile_longitude_rad = profile.longitude_rad().unwrap_or(site_longitude_rad);
    let point = |latitude_rad, longitude_rad| Geodetic {
        latitude_rad,
        longitude_rad,
        height_m: 0.0,
    };
    // Both places passed their checks: the site's on the command line, the profile's when read.
    let distance_m = Ellipsoid::WGS84
        .geodesic_inverse(
            point(profile.latitude_rad(), profile_longitude_rad),
            point(site_latitude_rad, site_longitude_rad),
        )
        .map_or(f64::NAN, |geodesic| geodesic.distance_m);
    if distance_m <= PROFILE_DISTANCE_WARNING_M {
        return None;
    }
    let position = match profile.longitude_rad() {
        Some(longitude_rad) => format!(
            "{:.2}° latitude, {:.2}° longitude",
            profile.latitude_rad().to_degrees(),
            longitude_rad.to_degrees()
        ),
        None => format!(
            "{:.2}° latitude (it keeps no longitude, as files an older `hpr weather` wrote \
             don't, so only the latitudes are compared)",
            profile.latitude_rad().to_degrees()
        ),
    };
    Some(InputWarning {
        at: file_name(path),
        kind: WarningKind::Unusual,
        message: format!(
            "the profile was measured at {position}, {:.0} km from the site at {:.2}°, {:.2}°: \
             more than {:.0} km away, its air and winds may not be the site's. Give the site's \
             --latitude and --longitude, or a profile fetched for the site",
            distance_m / 1000.0,
            flight.latitude,
            flight.longitude,
            PROFILE_DISTANCE_WARNING_M / 1000.0,
        ),
    })
}

/// Warnings, at the profile's file, for numbers no air on Earth has: levels that couldn't be one
/// column of it, by the check every weather reader holds its own to
/// ([`check_column`](hpr::hpr_atmos::column::check_column)), and a direction past a full turn. A
/// profile edited or made by hand can hold pressures in hPa, heights in feet or directions in
/// degrees under names that say Pa, m and rad, and each of those is a number [`SoundingProfile`]
/// takes. The flight goes on: the limits are for gross errors.
///
/// A profile keeps no word of what measured it. So it passes where its levels hold either as a
/// balloon's, with pressures rounded to 1 hPa, or as a model's, whose ground may lie further from
/// the level above.
fn profile_unlikely(profile: &SoundingProfile, path: &str) -> Vec<InputWarning> {
    use hpr::hpr_atmos::column::{ColumnLevel, ColumnSource, check_column};
    use hpr::hpr_atmos::profile::wmo_geopotential_from_geometric_m;

    let mut messages = Vec::new();
    let levels = profile.levels();
    let column: Vec<ColumnLevel> = levels
        .iter()
        .zip(profile.pressures_pa())
        .map(|(level, &pressure_pa)| ColumnLevel {
            pressure_pa,
            // A height the conversion refuses is out of range, as NaN is.
            geopotential_height_m: wmo_geopotential_from_geometric_m(
                level.height_msl_m,
                profile.latitude_rad(),
            )
            .unwrap_or(f64::NAN),
            temperature_k: level.temperature_k,
            relative_humidity: level.relative_humidity,
            wind_speed_m_s: level.wind_speed_m_s,
        })
        .collect();
    let balloon = check_column(&column, ColumnSource::Balloon { whole_hpa: true });
    if !balloon.is_ok_and(|faults| faults.iter().all(Option::is_none)) {
        match check_column(&column, ColumnSource::Model { ground: true }) {
            Err(error) => messages.push(format!(
                "the profile's levels can't be one column of the Earth's air: {error}"
            )),
            Ok(faults) => {
                let mut wrong = column
                    .iter()
                    .zip(&faults)
                    .filter_map(|(level, fault)| fault.map(|fault| level.said(fault)));
                if let Some(first) = wrong.next() {
                    messages.push(format!(
                        "{} of the profile's {} levels can't be the Earth's air: {first}",
                        1 + wrong.count(),
                        column.len()
                    ));
                }
            }
        }
    }
    let turned = levels.iter().find_map(|level| {
        let from_rad = level.wind_direction_from_rad?;
        (from_rad.abs() > std::f64::consts::TAU).then_some((level.height_msl_m, from_rad))
    });
    if let Some((height_m, from_rad)) = turned {
        messages.push(format!(
            "the profile's level at {height_m:.0} m above sea level gives a wind from {from_rad} \
             rad, more than a full turn, so it flies as {:.0}°: check that the directions are in \
             radians, not degrees",
            from_rad.to_degrees().rem_euclid(360.0)
        ));
    }
    messages
        .into_iter()
        .map(|message| InputWarning {
            at: file_name(path),
            kind: WarningKind::Unusual,
            message,
        })
        .collect()
}

/// The address of [issue #1263](https://github.com/nrdptel/fusionspace-eridanus/issues/1263),
/// which [`profile_time_unchecked`]'s warning names.
pub const PROFILE_TIME_ISSUE_URL: &str =
    "https://github.com/nrdptel/fusionspace-eridanus/issues/1263";

/// The warning, at the profile's file, that every `--weather` flight carries (#1263, ADR-443):
/// the profile keeps no time, so nothing checks it against the launch's. `hpr weather`'s Wyoming
/// sounding is the latest at or before the time asked for, which need not be the nearest, and its
/// ERA5 profile blends the file's two times around it however far apart they are. Air from
/// another hour may differ either way. Cooler air reads the apogee low, and so does windier air,
/// which turns a stable rocket further into the wind; calmer air reads the drift short. Warmer air
/// errs the safe way, so the sign is mixed. The warning holds whenever a profile is flown, since
/// nothing in it tells the hours apart.
fn profile_time_unchecked(path: &str) -> InputWarning {
    InputWarning {
        at: file_name(path),
        kind: WarningKind::Unusual,
        message: format!(
            "the profile keeps no time of its own, so HPR Sim can't check it against the \
             launch's (issue #1263, {PROFILE_TIME_ISSUE_URL}). A sounding `hpr weather` fetches \
             is the latest at or before the time asked for, and an ERA5 profile blends the \
             file's two times around it, however far apart. Air from another hour may differ: \
             cooler or windier air reads the apogee low, and calmer air the drift short. It \
             shows on every profile, as none keeps its time: fetch yours for the launch's hour"
        ),
    }
}

/// The warnings for where a flight, `named` so in the message, went past an end of its
/// `--weather` profile's levels (#1222), each at the profile's file `weather`; none without
/// `--weather`, where the wind and the air are given at every height.
pub(crate) fn beyond_profile(
    weather: Option<&str>,
    beyond: &[hpr_sim::BeyondTable],
    named: &str,
) -> Vec<InputWarning> {
    let Some(path) = weather else {
        return Vec::new();
    };
    hpr_sim::beyond_table_messages(beyond, named)
        .into_iter()
        .map(|message| InputWarning {
            at: file_name(path),
            kind: WarningKind::Unusual,
            message,
        })
        .collect()
}

/// A library error, as the command reports it: the design passed its checks, so what the
/// library still refuses is a part or a number of the design's.
pub(crate) fn input(error: hpr::Error) -> Failure {
    Failure::library(
        error.to_string(),
        "change what it names in the design, in OpenRocket for a .ork file. If the design is \
         sound, report it with the command line at \
         https://github.com/nrdptel/fusionspace-eridanus/issues",
    )
}

/// How far an ejection delay may fire from its label by NFPA 1125 (2019, §8.1.7 and §8.2.7): "1.5
/// seconds or 20 percent (whichever is greater, but not to exceed 3 seconds)", quoted in
/// `docs/monte-carlo.md`.
pub(crate) fn delay_tolerance_s(delay_s: f64) -> f64 {
    (0.2 * delay_s).clamp(1.5, 3.0)
}

/// The steady-descent ratio ([`hpr_sim::descent_time_ratio`]) from which `hpr sim` says what the
/// airframe's own drag could do to the landing: a stretch of the descent that would take a tenth
/// longer with the airframe hanging level, which is an open drag area up to about 5.7 times the
/// airframe's side area (`1.2 / (1.1² − 1)`).
///
/// Where to draw the line is a judgment. Issue #1252 proposed an open drag area below 2 times the
/// side area; flown, a drogue at 2.5 times still moved the landing by a quarter
/// (`docs/physics/recovery.md`), so the line is drawn wider.
pub const AIRFRAME_DRAG_FROM_RATIO: f64 = 1.1;

/// What the airframe's own drag could do to `flight`'s landing ([`SimAirframeDrag`]), `builder`
/// being the builder that flew it: the flight again with a device of the airframe's drag area,
/// hanging level, beside its devices from the first opening on, or from the apogee where that
/// opening came on the way up ([`hpr_sim::airframe_stand_in`]).
///
/// The airframe is the vehicle that came down: the stack, or after a powered separation the
/// sustainer. `None` where the flight didn't end on the ground as one vehicle under a device
/// (`hpr_sim::descent_stretches`), where its first device
/// opened later than [`BRAKED_WITHIN_S`] after its apogee (the landing is then no prediction),
/// where no stretch of its descent reaches [`AIRFRAME_DRAG_FROM_RATIO`], or where the models
/// can't be built again.
fn airframe_drag(builder: &FlightBuilder<'_>, flight: &Flight) -> Option<SimAirframeDrag> {
    let simulation = builder.simulation().ok()?;
    let stretches = hpr_sim::descent_stretches(simulation.recovery(), flight.result());
    let first_opened_s = stretches.first()?.from_s;
    if flight
        .summary()
        .apogee
        .is_some_and(|apogee| first_opened_s > apogee.time_s + BRAKED_WITHIN_S)
    {
        return None;
    }
    // The stretch with the least open is the one the airframe's drag bears on most.
    let least = stretches
        .iter()
        .min_by(|a, b| a.drag_area_m2.total_cmp(&b.drag_area_m2))?;
    let side_area_m2 = {
        let vehicles = simulation.flown_vehicles(flight.result()).ok()?;
        let aero = &vehicles.last()?.aero;
        // The length over the fineness is the largest body diameter.
        aero.length_m() * aero.length_m() / aero.fineness()
    };
    let drag_area_m2 = hpr_sim::LEVEL_AIRFRAME_DRAG_COEFFICIENT * side_area_m2;
    let descent_time_ratio = hpr_sim::descent_time_ratio(least.drag_area_m2, drag_area_m2);
    // A ratio that isn't a number says nothing.
    if descent_time_ratio.is_nan() || descent_time_ratio < AIRFRAME_DRAG_FROM_RATIO {
        return None;
    }
    let mut devices = simulation.recovery().to_vec();
    let under = devices.get(least.opened)?.name.clone();
    devices.push(hpr_sim::airframe_stand_in(
        &devices,
        flight.result(),
        drag_area_m2,
    )?);
    // A flight that fails with the airframe's drag added still has its ratio to give.
    let landing = simulation
        .with_recovery(devices)
        .ok()
        .and_then(|simulation| {
            let mut flown = metrics::FlightMetrics::new();
            let result = simulation.run(&mut flown).ok()?;
            let summary = flown.summary(&result, simulation.environment()).ok()?;
            summary.landing.as_ref().map(landing)
        });
    Some(SimAirframeDrag {
        side_area_m2,
        drag_area_m2,
        under,
        open_drag_area_m2: least.drag_area_m2,
        descent_time_ratio,
        landing,
    })
}

/// The flight with every recovery charge held, which the `delay` line reads (Loft lesson L94,
/// [`metrics::optimum_delays`]): its apogee, the coast to it from the last burnout, the delay that
/// would fire there and, for a single motor lit at launch with a delay in seconds, how fast the rocket climbs or falls at
/// either end of the delay's tolerance. Until a device opens, the held flight is the one flown;
/// [`predicted`] keeps the speeds only where no device off the charge has opened. `None` where the
/// held flight can't be flown, reaches no apogee, or no motor burns out before it: the line then
/// gives no coast rather than one cut short by a charge.
fn held(builder: &FlightBuilder<'_>, motors: &[SimMotor]) -> Option<SimHeld> {
    let simulation = builder.simulation().ok()?;
    let band = match motors {
        [motor] if motor.ignition == "at launch" => match motor.delay {
            Some(crate::output::Delay::Seconds(delay_s)) if delay_s > 0.0 => {
                Some((delay_s, delay_tolerance_s(delay_s)))
            }
            _ => None,
        },
        _ => None,
    };
    let flown = fly_held(&simulation, band)?;
    let last = flown.last;
    let delay_band = band.map(|(delay_s, tolerance_s)| {
        let [shortest_s, longest_s] = band_times_s(Burn::of(&last), delay_s, tolerance_s);
        SimDelayBand {
            delay_s,
            tolerance_s,
            shortest_s,
            longest_s,
            speeds_until_s: last.apogee_s + BRAKED_WITHIN_S,
            until_opens: None,
            shortest_vertical_speed_m_s: flown.speeds_m_s[0].map(|at| at.vertical_m_s),
            longest_vertical_speed_m_s: flown.speeds_m_s[1].map(|at| at.vertical_m_s),
            shortest_airspeed_m_s: flown.speeds_m_s[0].map(|at| at.airspeed_m_s),
            longest_airspeed_m_s: flown.speeds_m_s[1].map(|at| at.airspeed_m_s),
        }
    });
    Some(SimHeld {
        apogee_s: last.apogee_s,
        coast_s: last.apogee_s - last.burnout_s,
        optimum_delay_s: flown.delay_s,
        delay_band,
    })
}

/// When a motor's burn ends on the flight's clock, as its delay counts it and at its thrust
/// curve's last point ([`metrics::OptimumDelay`]).
#[derive(Debug, Clone, Copy, PartialEq)]
struct Burn {
    /// Where its thrust falls to 5% of its peak, s: a delay's clock starts there.
    end_s: f64,
    /// Its burnout, s: no charge fires before it.
    burnout_s: f64,
}

impl Burn {
    fn of(motor: &metrics::OptimumDelay) -> Self {
        Self {
            end_s: motor.burn_end_s,
            burnout_s: motor.burnout_s,
        }
    }
}

/// The two ends of a delay's band on the flight's clock, s: the end of the last burn plus the
/// delay, less its tolerance and plus it, neither before the burnout.
fn band_times_s(burn: Burn, delay_s: f64, tolerance_s: f64) -> [f64; 2] {
    [delay_s - tolerance_s, delay_s + tolerance_s]
        .map(|delay_s| (burn.end_s + delay_s).max(burn.burnout_s))
}

/// The last burn the held flight should give, from what is known before it flies: the latest to
/// burn out, over the motors whose ignition the design fixes beforehand
/// ([`hpr_design::Assembly::ignition_times_s`] with no separation yet), of that ignition plus the
/// motor's own times. `None` where no motor's ignition is known beforehand. It is only a guess, which
/// [`fly_held_watching`] checks against the flight. It leaves out a motor lit by a separation,
/// whose time only the flight gives; and it counts a motor that burns out after the held apogee
/// and one in a body that drops away, which [`metrics::optimum_delays`] leaves out.
fn expected_last_burn(simulation: &hpr_sim::Simulation) -> Option<Burn> {
    let assembly = simulation.assembly();
    assembly
        .ignition_times_s(|_| None)
        .into_iter()
        .zip(&assembly.motors)
        .filter_map(|(ignition_s, placed)| {
            let (lit_s, motor) = (ignition_s?, &placed.mounted.motor);
            Some(Burn {
                end_s: lit_s + motor.burn_end_s(),
                burnout_s: lit_s + motor.burnout_time_s(),
            })
        })
        .reduce(|a, b| if b.burnout_s > a.burnout_s { b } else { a })
}

/// What [`fly_held`] reads from the held flight.
struct HeldFlight {
    /// The last motor to burn out before the held apogee.
    last: metrics::OptimumDelay,
    /// The delay that would fire at that apogee from the end of the last burn to end, s. In a
    /// cluster that can be another motor's than `last`, whose thrust tails off for longer.
    delay_s: f64,
    /// The speeds at each end of the band ([`band_times_s`]); `None` twice where no band was asked
    /// for.
    speeds_m_s: [Option<Moving>; 2],
    /// How many times the held flight was flown.
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "read by the test that pins one flight")
    )]
    flights: u8,
}

/// Of the motors that burn out before the held apogee, the last to do so, and the delay that would
/// fire there from the end of the last burn to end, s. A thrust that tails off for longer can make
/// those two motors.
fn last_burn(optimum: &[metrics::OptimumDelay]) -> Option<(metrics::OptimumDelay, f64)> {
    let last = optimum
        .iter()
        .copied()
        .reduce(|a, b| if b.burnout_s > a.burnout_s { b } else { a })?;
    let delays_s = optimum.iter().map(|motor| motor.delay_s);
    Some((last, delays_s.fold(last.delay_s, f64::min)))
}

/// Flies the held flight ([`metrics::optimum_delays`]) and reads its last burnout and, for
/// `band` (a delay and its tolerance, s), the vertical speed and the airspeed at each end of the band.
///
/// The band's times count from the last burn's end, which only the flight gives. So the flight is
/// watched at the times [`expected_last_burn`] puts them at, and [`fly_held_watching`]
/// keeps those speeds only where the flight's own burn puts the band at the very same times.
fn fly_held(simulation: &hpr_sim::Simulation, band: Option<(f64, f64)>) -> Option<HeldFlight> {
    let watch_s = band
        .zip(expected_last_burn(simulation))
        .map(|((delay_s, tolerance_s), burn)| band_times_s(burn, delay_s, tolerance_s));
    fly_held_watching(simulation, band, watch_s)
}

/// [`fly_held`], with the first held flight watched at `watch_s`, two times on the flight's
/// clock, where there is a band and a guess of them.
///
/// Where the flight's own last burn puts both ends of the band at those very times, to the
/// bit, the watched speeds are the band's and the held flight has been flown once (#1343). With
/// a band and any other `watch_s`, or none, the held flight is flown again and watched at the
/// right times, as it was before, so the speeds never depend on the guess. With no band it is
/// flown once and gives no speed.
fn fly_held_watching(
    simulation: &hpr_sim::Simulation,
    band: Option<(f64, f64)>,
    watch_s: Option<[f64; 2]>,
) -> Option<HeldFlight> {
    let mut watched = band.and(watch_s).map(|times_s| SpeedsAt {
        times_s,
        speeds_m_s: [None, None],
    });
    let optimum = match watched.as_mut() {
        Some(at) => metrics::optimum_delays_observed(simulation, at),
        None => metrics::optimum_delays(simulation),
    }
    .ok()??;
    let (last, delay_s) = last_burn(&optimum)?;
    let mut flights = 1;
    let speeds_m_s = match band {
        None => [None, None],
        Some((delay_s, tolerance_s)) => {
            let times_s = band_times_s(Burn::of(&last), delay_s, tolerance_s);
            match watched {
                Some(at) if at.times_s.map(f64::to_bits) == times_s.map(f64::to_bits) => {
                    at.speeds_m_s
                }
                _ => {
                    flights += 1;
                    let mut at = SpeedsAt {
                        times_s,
                        speeds_m_s: [None, None],
                    };
                    // A second flight that fails costs the band its speeds, not the coast.
                    if metrics::optimum_delays_observed(simulation, &mut at).is_err() {
                        at.speeds_m_s = [None, None];
                    }
                    at.speeds_m_s
                }
            }
        }
    };
    Some(HeldFlight {
        last,
        delay_s,
        speeds_m_s,
        flights,
    })
}

/// The held flight's band (see [`held`]) with its speeds kept only where it is a prediction of what
/// a charge firing then meets: before the flown flight's first opening of a stack device that isn't
/// on a motor's charge (on the apogee, a height, the launch or a split), which the held flight
/// leaves shut, and no later than [`BRAKED_WITHIN_S`] after the held apogee, past which the held
/// flight falls tail first with nothing open, a fall the aerodynamics don't hold for. A split set
/// to the charge is read as one a time after burnout, so a device it opens counts too: the
/// band then gives no speed past it, which errs toward saying less. `recovery` is
/// [`recovery_flown`]'s, one entry for each of `devices`.
fn predicted(mut held: SimHeld, devices: &[hpr::Device], recovery: &[SimDevice]) -> SimHeld {
    if let Some(band) = held.delay_band.as_mut() {
        let first_other = devices
            .iter()
            .zip(recovery)
            .filter(|(device, _)| !matches!(device.trigger, hpr::Trigger::MotorDelay { .. }))
            .map(|(_, flown)| flown)
            .filter(|device| device.body.is_none() && !device.added)
            .filter_map(|device| Some((device.name.as_str(), device.opened_s?)))
            .min_by(|a, b| a.1.total_cmp(&b.1));
        if let Some((name, opened_s)) = first_other
            && opened_s < band.speeds_until_s
        {
            band.speeds_until_s = opened_s;
            band.until_opens = Some(name.to_owned());
        }
        for (time_s, speeds) in [band.shortest_s, band.longest_s].into_iter().zip([
            [
                &mut band.shortest_vertical_speed_m_s,
                &mut band.shortest_airspeed_m_s,
            ],
            [
                &mut band.longest_vertical_speed_m_s,
                &mut band.longest_airspeed_m_s,
            ],
        ]) {
            if time_s > band.speeds_until_s {
                for speed in speeds {
                    *speed = None;
                }
            }
        }
    }
    held
}

/// How fast the center of gravity moves at a time: up and down, and through the air. A canopy opens
/// at the airspeed, and near the apogee of a flight that leans most of that is sideways.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Moving {
    vertical_m_s: f64,
    airspeed_m_s: f64,
}

/// The speeds of the center of gravity at each of two times, as a flight passes them; `None` for a
/// time the flight doesn't reach or can't sample.
struct SpeedsAt {
    times_s: [f64; 2],
    speeds_m_s: [Option<Moving>; 2],
}

impl hpr_sim::Observer for SpeedsAt {
    fn step(&mut self, step: &dyn hpr_sim::FlightStep) -> Result<(), hpr_sim::SimError> {
        for (time_s, speed) in self.times_s.iter().zip(&mut self.speeds_m_s) {
            if speed.is_none() && (step.start_s()..=step.end_s()).contains(time_s) {
                *speed = step.sample(*time_s).ok().map(|state| Moving {
                    vertical_m_s: state.vertical_speed_m_s,
                    airspeed_m_s: state.airspeed_m_s,
                });
            }
        }
        Ok(())
    }
}

/// A refusal raised by the flight's builder, as the command reports it (#405): a Mach number
/// past the aerodynamics' range in words of its own, anything else said of the simulator in the
/// library's words, each long number rounded ([`rounded`]) and a library's hint split off; then
/// a `help:` line naming what shaped the flight: the launch options typed, or else the design. The product system's `cli.md` and
/// `writing.md` (*Errors*) ask for what happened, then what to do, naming things as typed.
pub(crate) fn flight_refused(error: &hpr::Error, flight: &FlightArgs) -> Failure {
    // A library's own hint, split off as `lib.rs` does for every refusal, goes before ours.
    let (message, mut help) = match past_mach(error) {
        Some((mach, limit, model)) => (
            format!(
                "the flight stopped: it reached Mach {}; the aerodynamics stop at Mach {} \
                 ({model}'s range)",
                rounded(&mach.to_string()),
                rounded(&limit.to_string())
            ),
            Vec::new(),
        ),
        // Said of the simulator, as the refusal may come before the rocket leaves the rail.
        None => {
            let (words, hint) = crate::library_hint(library_words(error));
            (
                format!("the simulator refused the flight: {}", rounded(&words)),
                hint,
            )
        }
    };
    let typed = typed_options(flight);
    let next = if typed.is_empty() {
        format!(
            "the flight is the design's own: check its motor, masses and parts in {}",
            file_name(&flight.design)
        )
    } else {
        format!(
            "the flight came from {} with `{}`: check those values, or fly it without them",
            file_name(&flight.design),
            typed.join(" ")
        )
    };
    help.push(next);
    Failure::Helped { message, help }
}

/// The Mach number, the range's top and the model's name of an aerodynamics refusal for a Mach
/// number past its range, wherever in the flight's error it is.
fn past_mach(error: &hpr::Error) -> Option<(f64, f64, &'static str)> {
    fn aero(error: &hpr::hpr_aero::AeroError) -> Option<(f64, f64, &'static str)> {
        use hpr::hpr_aero::AeroError;
        match error {
            AeroError::Mach { mach, limit, model } => Some((*mach, *limit, *model)),
            AeroError::InComponent { source, .. } | AeroError::DragModel { source } => aero(source),
            _ => None,
        }
    }
    match error {
        hpr::Error::Sim(hpr_sim::SimError::Aero(error)) => aero(error),
        _ => None,
    }
}

/// An error's words with those of each error under it that it doesn't already end with, joined
/// by `": "`: "the integration failed" says nothing alone.
fn library_words(error: &hpr::Error) -> String {
    let mut words = error.to_string();
    let mut source = std::error::Error::source(error);
    while let Some(cause) = source {
        let said = cause.to_string();
        if !words.ends_with(&said) {
            words = format!("{words}: {said}");
        }
        source = cause.source();
    }
    words
}

/// `text` with each number of seven or more significant digits, as a computed `f64` prints,
/// rounded to four, or to a whole number when it has more digits before its point: a reader
/// can't use `5.835028905481599`, and a value typed by hand has fewer digits.
pub(crate) fn rounded(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find(|c: char| c.is_ascii_digit()) {
        // A digit inside a word, such as a component's id, isn't a number.
        let inside_word = rest[..start]
            .chars()
            .last()
            .is_some_and(|c| c.is_alphanumeric() || c == '_');
        let end = start
            + rest[start..]
                .find(|c: char| !(c.is_ascii_digit() || c == '.'))
                .unwrap_or(rest.len() - start);
        let mut end = end;
        // An exponent, such as e-12, belongs to the number.
        if let Some(exponent) = rest[end..].strip_prefix(['e', 'E']) {
            let signed = exponent.strip_prefix(['-', '+']).unwrap_or(exponent);
            let digits = signed
                .find(|c: char| !c.is_ascii_digit())
                .unwrap_or(signed.len());
            if digits > 0 {
                end += 1 + (exponent.len() - signed.len()) + digits;
            }
        }
        let number = rest[start..end].trim_end_matches('.');
        let end = start + number.len();
        out.push_str(&rest[..start]);
        let significant = number
            .split(['e', 'E'])
            .next()
            .unwrap_or("")
            .trim_start_matches(['0', '.'])
            .chars()
            .filter(char::is_ascii_digit)
            .count();
        match number.parse::<f64>() {
            // A zero or a subnormal written out has no magnitude to round to.
            Ok(value) if !inside_word && significant >= 7 && value.is_normal() => {
                let magnitude = value.abs().log10().floor();
                // A number written with an exponent keeps one when it is far from 1, and one
                // written out keeps its form unless it is too far to write out.
                let far = if number.contains(['e', 'E']) {
                    !(-4.0..6.0).contains(&magnitude)
                } else {
                    !(-16.0..16.0).contains(&magnitude)
                };
                if far {
                    out.push_str(&format!("{value:.3e}"));
                } else {
                    let decimals = (3.0 - magnitude).max(0.0) as usize;
                    out.push_str(&format!("{value:.decimals$}"));
                }
            }
            _ => out.push_str(number),
        }
        rest = &rest[end..];
    }
    out.push_str(rest);
    out
}

/// The launch options typed on the command line, as `--name value`: each that isn't its
/// default, the flight's own inputs beside the design's.
fn typed_options(flight: &FlightArgs) -> Vec<String> {
    let mut typed = Vec::new();
    let mut option = |name: &str, value: Option<String>| {
        if let Some(value) = value {
            typed.push(format!("--{name} {value}"));
        }
    };
    // A name as a shell takes it back, quoted when it holds a space or another shell character.
    let word = |value: &Option<String>| {
        value.as_ref().map(|value| {
            crate::motor_fetch::shell_word(value)
                .unwrap_or_else(|| format!("'{}'", value.replace('\'', r"'\''")))
        })
    };
    option("config", word(&flight.config));
    option("motor", word(&flight.motor));
    option("mount", word(&flight.mount));
    // A number as typed at an everyday size, else in exponent form (#1630): `--wind 1e300` comes
    // back as it was typed, not as 301 digits.
    option(
        "delay",
        flight.delay.map(|delay| match delay {
            Delay::Seconds(seconds) => as_given(seconds),
            _ => "P".to_owned(),
        }),
    );
    let unless = |value: f64, default: f64| (value != default).then(|| as_given(value));
    option("latitude", unless(flight.latitude, 0.0));
    option("longitude", unless(flight.longitude, 0.0));
    option("elevation", unless(flight.elevation, 0.0));
    option(
        "rail-length",
        unless(flight.rail_length, DEFAULT_RAIL_LENGTH_M),
    );
    option("inclination", flight.inclination.map(as_given));
    option("heading", flight.heading.map(as_given));
    option("wind", flight.wind.map(as_given));
    option("wind-from", unless(flight.wind_from, 0.0));
    option("weather", word(&flight.weather));
    option("temperature", flight.temperature.map(as_given));
    option("pressure", flight.pressure.map(as_given));
    if flight.no_tip_off {
        typed.push("--no-tip-off".to_owned());
    }
    typed
}

/// The refusal of a design that doesn't hold together, its parts by name. The error comes first
/// and the refusal after a comma, since an error such as an out-of-domain value holds a colon of
/// its own (ADR-390 §3).
fn unheld(error: &hpr_design::DesignError, name: &dyn Fn(&str) -> String) -> Failure {
    Failure::helped(
        format!(
            "{}, so the design doesn't hold together",
            design_error(error, name)
        ),
        "open the design in the program that made it, such as OpenRocket for a .ork file, and \
         fix the part it names",
    )
}

/// A design error in words, the part at fault by `name` rather than its id, in a bracket at the
/// end as the library's own errors put it (ADR-390 §3).
fn design_error(error: &hpr_design::DesignError, name: &dyn Fn(&str) -> String) -> String {
    match error {
        hpr_design::DesignError::Tree { id, message } => format!("{message} (in {})", name(id)),
        hpr_design::DesignError::InComponent { id, source } => {
            format!("{} (in {})", design_error(source, name), name(id))
        }
        other => other.to_string(),
    }
}

/// Findings as sentences, one after another ([`checks::Finding::describe`]).
fn findings_text(findings: &[checks::Finding], name: &dyn Fn(&str) -> String) -> String {
    findings
        .iter()
        .map(|finding| finding.describe(name))
        .collect::<Vec<_>>()
        .join("; ")
}

/// What the output calls a part, stage or configuration of `rocket` by its id: a part's or
/// stage's name, quoted, or a configuration's label, the one `flown` as flown; an id it doesn't
/// know, as it is.
fn names(
    rocket: &hpr_design::Rocket,
    configurations: &[DesignConfiguration],
    flown: (&str, &str),
) -> impl Fn(&str) -> String + use<> {
    let mut known: Vec<(String, String)> = vec![(flown.0.to_owned(), flown.1.to_owned())];
    known.extend(component_names(rocket).into_iter().map(|(id, name)| {
        let label = choose::part_label(&id, &name);
        (id, format!("`{label}`"))
    }));
    known.extend(rocket.stages.iter().map(|stage| {
        (
            stage.id.clone(),
            format!("`{}`", choose::part_label(&stage.id, &stage.name)),
        )
    }));
    known.extend(
        configurations
            .iter()
            .map(|c| (c.id.clone(), c.label.clone())),
    );
    move |id: &str| {
        known
            .iter()
            .find(|(known, _)| known == id)
            .map_or_else(|| crate::printable(id), |(_, label)| label.clone())
    }
}

/// `n` things, in words: `1 error`, `2 errors`.
fn count(n: usize, thing: &str) -> String {
    if n == 1 {
        format!("1 {thing}")
    } else {
        format!("{n} {thing}s")
    }
}

/// Refuses a launch option outside the range the library flies, naming the option, the value
/// as given and its unit, with what it takes, as the product system's `cli.md` asks (*Errors*).
/// Each range is the library's own: [`Environment::new`]'s site (a latitude within ±90°, a
/// finite height; a longitude within ±180°, narrower than the library's finite one, which it
/// wraps), [`Environment::with_constant_wind`]'s wind (a finite speed of
/// at least 0, a finite direction), [`FlightBuilder::inputs`]'s rail (an inclination in
/// `(0°, 90°]`, a finite heading) and [`hpr_sim::Rail`]'s finite, positive length. The library would
/// refuse the same values in its own terms, a latitude in radians among them.
fn launch_checks(flight: &FlightArgs) -> Result<(), Failure> {
    let refuse = |flag: &str, value: f64, takes: &str, example: &str| {
        Err(Failure::helped(
            format!("--{flag} {value}: {takes}"),
            format!("for example `--{flag} {example}`"),
        ))
    };
    if flight.latitude.is_nan() || flight.latitude.abs() > 90.0 {
        return refuse(
            "latitude",
            flight.latitude,
            "the site's latitude is in degrees, from -90 to 90, north positive and south negative",
            "-33.9",
        );
    }
    // The library takes any finite longitude and wraps it, but past ±180° none is meant: a
    // decimal comma read as thousands (`-106,970`) lands there.
    if flight.longitude.is_nan() || flight.longitude.abs() > 180.0 {
        return refuse(
            "longitude",
            flight.longitude,
            "the site's longitude is in degrees, from -180 to 180, east positive and west \
             negative",
            "-106.9",
        );
    }
    if !flight.elevation.is_finite() {
        return refuse(
            "elevation",
            flight.elevation,
            "the site's height above sea level is a number, in meters",
            "1400",
        );
    }
    if !(flight.rail_length > 0.0 && flight.rail_length.is_finite()) {
        return refuse(
            "rail-length",
            flight.rail_length,
            "the rail's length is a number greater than 0, in meters",
            "1.5",
        );
    }
    if let Some(inclination) = flight.inclination
        && !(inclination > 0.0 && inclination <= 90.0)
    {
        return refuse(
            "inclination",
            inclination,
            "the rail's angle above the horizon is in degrees, more than 0 and at most 90 \
             (vertical)",
            "85",
        );
    }
    if let Some(heading) = flight.heading
        && !heading.is_finite()
    {
        return refuse(
            "heading",
            heading,
            "the rail's heading is a number, in degrees clockwise from true north",
            "270",
        );
    }
    if let Some(wind) = flight.wind
        && !(wind >= 0.0 && wind.is_finite())
    {
        return refuse(
            "wind",
            wind,
            "the wind's speed is a number, at least 0, in m/s",
            "4.5",
        );
    }
    if !flight.wind_from.is_finite() {
        return refuse(
            "wind-from",
            flight.wind_from,
            "the direction the wind blows from is a number, in degrees clockwise from north",
            "270",
        );
    }
    Ok(())
}

/// The file name of a path, for the output: the path's folder depends on where it was run from.
pub(crate) fn file_name(path: &str) -> String {
    Path::new(path).file_name().map_or_else(
        || path.to_owned(),
        |name| name.to_string_lossy().into_owned(),
    )
}

/// `--delay`: seconds from the burn's end to the charge, at least 0, or `P` (either case) for a plugged
/// motor. `-0` is read as 0. Spaces around it are trimmed and a comma read, as [`crate::typed`]
/// reads numbers. The error is the hint to give: [`crate::typed::plain`]'s question about a comma,
/// or what the option takes.
fn delay_arg(text: &str) -> Result<Delay, String> {
    let text = crate::typed::plain(text)?;
    if text.eq_ignore_ascii_case("p") {
        return Ok(Delay::Plugged);
    }
    match text.parse::<f64>() {
        Ok(delay_s) if delay_s.is_finite() && delay_s >= 0.0 => Ok(Delay::Seconds(delay_s + 0.0)),
        _ => Err(
            "give the seconds from the burn's end to the charge, such as 10, or P for a plugged \
                  motor"
                .to_owned(),
        ),
    }
}

/// `--delay`'s parser: [`delay_arg`], refusing anything else as clap refuses a value, with what
/// to give as a hint, which `hpr` writes as a `help:` line.
#[derive(Debug, Clone, Copy)]
struct DelayArg;

impl clap::builder::TypedValueParser for DelayArg {
    type Value = Delay;

    fn parse_ref(
        &self,
        command: &clap::Command,
        arg: Option<&clap::Arg>,
        value: &std::ffi::OsStr,
    ) -> Result<Delay, clap::Error> {
        use clap::error::{ContextKind, ContextValue, ErrorKind};
        let text = value.to_string_lossy();
        delay_arg(&text).map_err(|hint| {
            let mut error = clap::Error::new(ErrorKind::InvalidValue).with_cmd(command);
            if let Some(arg) = arg {
                error.insert(
                    ContextKind::InvalidArg,
                    ContextValue::String(arg.to_string()),
                );
            }
            error.insert(
                ContextKind::InvalidValue,
                ContextValue::String(text.into_owned()),
            );
            error.insert(
                ContextKind::Suggested,
                ContextValue::StyledStrs(vec![hint.into()]),
            );
            error
        })
    }
}

/// The files a run writes: the `--export` files with their formats and, for a CSV file, its
/// sidecar ([`sidecar`]); and the `--plot` file.
type Written<'a> = (
    Vec<(&'a str, ExportFormat, Option<String>)>,
    Option<&'a str>,
);

/// Where the `--plot` figure's data go, and the sidecar of that CSV: beside the figure,
/// `flight.plot.csv` and `flight.plot.meta.json` for `flight.svg`, apart from a `--export
/// flight.csv` beside it.
pub(crate) fn plot_files(path: &str) -> (String, String) {
    let data = Path::new(path)
        .with_extension("plot.csv")
        .to_string_lossy()
        .into_owned();
    let meta = sidecar(&data);
    (data, meta)
}

/// Where the sidecar of a CSV recording goes: beside it, `.meta.json` for `.csv`, as
/// `flight.meta.json` for `flight.csv`. A CSV opens in a spreadsheet only without comment lines,
/// so the program that wrote it is named there (the product system's `data.md`, ADR-174).
pub(crate) fn sidecar(path: &str) -> String {
    Path::new(path)
        .with_extension("meta.json")
        .to_string_lossy()
        .into_owned()
}

/// The files a flight reads: the design, `--motor`'s where it names a file, and `--weather`'s.
pub(crate) fn read_files(flight: &FlightArgs) -> Vec<PathBuf> {
    std::iter::once(flight.design.as_str())
        .chain(
            flight
                .motor
                .as_deref()
                .filter(|motor| MotorFile::of(motor).is_some()),
        )
        .chain(flight.weather.as_deref())
        .map(same_file)
        .collect()
}

/// The `--export` files and their formats, and the `--plot` file, refused before the flight if a
/// format is unknown, a file's folder is missing, a file is given twice, or a file is one this run
/// reads.
fn exports(args: &SimArgs) -> Result<Written<'_>, Failure> {
    let inputs = read_files(&args.flight);
    let mut seen = Vec::new();
    let mut exports = Vec::new();
    let plot = args.plot.as_deref();
    let sidecars: Vec<(String, &str)> = args
        .export
        .iter()
        .filter(|path| matches!(export_format(path), Ok(ExportFormat::Csv)))
        .map(|path| (sidecar(path), path.as_str()))
        .collect();
    let written = args
        .export
        .iter()
        .map(|path| (path.as_str(), "--export"))
        .chain(plot.map(|path| (path, "--plot")));
    for (path, option) in written {
        let format = if option == "--plot" {
            let svg = Path::new(path)
                .extension()
                .and_then(|extension| extension.to_str())
                .is_some_and(|extension| extension.eq_ignore_ascii_case("svg"));
            if !svg {
                return Err(Failure::helped(
                    format!("{path}: --plot writes an .svg file"),
                    format!(
                        "name the figure's file .svg, such as `--plot {}`",
                        crate::printable(&with_extension(path, "svg"))
                    ),
                ));
            }
            None
        } else {
            Some(export_format(path)?)
        };
        let file = same_file(path);
        if inputs.contains(&file) {
            return Err(Failure::helped(
                format!("{path}: this run reads that file, and {option} would write over it"),
                format!(
                    "give {option} a file of its own, such as `{option} {}`",
                    crate::printable(&renamed(path))
                ),
            ));
        }
        if seen.contains(&file) {
            return Err(Failure::helped(
                format!("{path}: {option} names a file twice"),
                "give each --export and --plot a file of its own",
            ));
        }
        if let Some(folder) = Path::new(path).parent()
            && !folder.as_os_str().is_empty()
            && !folder.is_dir()
        {
            return Err(Failure::helped(
                format!("{path}: there is no folder {}", folder.display()),
                format!(
                    "make the folder {} first, or write the file somewhere else",
                    crate::printable(&folder.to_string_lossy())
                ),
            ));
        }
        seen.push(file);
        if let Some(format) = format {
            let meta = (format == ExportFormat::Csv).then(|| sidecar(path));
            exports.push((path, format, meta));
        }
    }
    // A CSV file's sidecar is written too, so it may not be a file this run reads or writes.
    for (meta, csv) in &sidecars {
        let file = same_file(meta);
        if inputs.contains(&file) || seen.contains(&file) {
            return Err(Failure::helped(
                format!(
                    "{csv}: --export writes its sidecar {meta} beside it, and this run reads or \
                     writes that file too"
                ),
                format!(
                    "name the .csv file otherwise, such as `--export {}`, and its sidecar is \
                     named after it",
                    crate::printable(&renamed(csv))
                ),
            ));
        }
        seen.push(file);
    }
    // So are the figure's data and its sidecar.
    if let Some(path) = plot {
        let (data, meta) = plot_files(path);
        for written in [&data, &meta] {
            let file = same_file(written);
            if inputs.contains(&file) || seen.contains(&file) {
                return Err(Failure::helped(
                    format!(
                        "{path}: --plot writes its data {data} and their sidecar {meta} beside \
                         it, and this run reads or writes {written} too"
                    ),
                    format!(
                        "name the figure otherwise, such as `--plot {}`, and its data and sidecar \
                         are named after it",
                        crate::printable(&renamed(path))
                    ),
                ));
            }
            seen.push(file);
        }
    }
    Ok((exports, plot))
}

/// `path` with its extension `extension` in place of its own, or added where it has none.
fn with_extension(path: &str, extension: &str) -> String {
    Path::new(path)
        .with_extension(extension)
        .to_string_lossy()
        .into_owned()
}

/// Another name for the file `path` names, to suggest in place of one taken: `-flight` after its
/// stem, as `rocket-flight.csv` for `rocket.csv`.
fn renamed(path: &str) -> String {
    let file = Path::new(path);
    let stem = file
        .file_stem()
        .map_or_else(String::new, |stem| stem.to_string_lossy().into_owned());
    let name = match file.extension() {
        Some(extension) => format!("{stem}-flight.{}", extension.to_string_lossy()),
        None => format!("{stem}-flight"),
    };
    file.with_file_name(name).to_string_lossy().into_owned()
}

/// Of `known` extensions, the one sharing the longest start with `path`'s, ignoring case, the
/// first of those tied: the one to suggest for an extension refused; `None` where none shares a
/// first letter.
fn closest_extension<'a>(path: &str, known: &[&'a str]) -> Option<&'a str> {
    let typed = Path::new(path)
        .extension()
        .map(|extension| extension.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();
    let shared = |extension: &str| {
        typed
            .chars()
            .zip(extension.chars())
            .take_while(|(a, b)| a == b)
            .count()
    };
    let mut best = None;
    let mut longest = 0;
    for &extension in known {
        let length = shared(extension);
        if length > longest {
            best = Some(extension);
            longest = length;
        }
    }
    best
}

/// A path as the file system knows it, to compare two: the file's canonical path if it exists,
/// or its folder's with its name.
pub(crate) fn same_file(path: &str) -> PathBuf {
    let path = Path::new(path);
    if let Ok(canonical) = path.canonicalize() {
        return canonical;
    }
    let folder = match path.parent() {
        Some(folder) if !folder.as_os_str().is_empty() => folder,
        _ => Path::new("."),
    };
    match (folder.canonicalize(), path.file_name()) {
        (Ok(folder), Some(name)) => folder.join(name),
        _ => path.to_path_buf(),
    }
}

/// A design read, with the configurations it could fly and what the reader said.
pub(crate) struct Read {
    pub(crate) format: DesignFormat,
    pub(crate) rocket: hpr_design::Rocket,
    /// The `.ork` file's own motor configurations, flyable or not; `None` for an HPR design.
    ork: Option<ork::Motors>,
    /// Why a `.ork` rocket wasn't read exactly as written, if it wasn't
    /// ([`ork::airframe_not_as_written`]).
    airframe: Option<String>,
    /// Why a design whose stored simulation flies on whole-rocket aerodynamic tables can't be
    /// flown, if one does ([`ork::aerodynamic_tables`]): no configuration flies, nor `--motor`.
    tables: Option<String>,
    /// The file's recovery settings, where it has any to read.
    recovery: Option<ork::Recovery>,
    /// The launch conditions of the simulations OpenRocket stored with the design, which aren't
    /// flown ([`crate::launch_notes::stored_launch`] names those that differ).
    pub(crate) stored: Vec<ork::LaunchConditions>,
    pub(crate) notes: Vec<String>,
    pub(crate) warnings: Vec<InputWarning>,
    /// The `.ork` motors whose curves were fetched from ThrustCurve.org.
    fetched: Vec<FetchedMotor>,
    /// Why a `.ork` motor with no curve wasn't fetched, each a sentence for the refusal.
    unfetched: Vec<String>,
    /// What fetches them, each a `help:` line for the refusal.
    fetch_help: Vec<String>,
}

/// A `.ork` motor that flies a curve fetched from ThrustCurve.org.
struct FetchedMotor {
    /// The motor's mount, by its component id.
    mount: String,
    /// The motor's designation, as the file writes it.
    designation: String,
    /// The digest the file records, which the curve was supplied for.
    digest: String,
    /// What was fetched.
    motor: ThrustCurveMotor,
    /// Whether the file is the one holding OpenRocket's curve for the digest
    /// ([`crate::openrocket_curves`]).
    openrocket: bool,
}

/// The curves [`fetch_missing`] fetched, and why any wasn't.
#[derive(Default)]
struct Missing {
    supplied: ork::SuppliedCurves,
    fetched: Vec<FetchedMotor>,
    unfetched: Vec<String>,
    fetch_help: Vec<String>,
    /// The fetched files' warnings, such as a propellant mass too far below ThrustCurve.org's
    /// record ([`crate::motor_fetch::fetch`]).
    warnings: Vec<InputWarning>,
}

/// Fetches each motor of the configuration `fetching` names (or the file's default) that has no
/// curve in the file or the bundled catalog, by its manufacturer and designation, and supplies it
/// for the digest the file records. A motor with no digest can't be supplied, and one that can't
/// be fetched isn't: each says why in [`Missing::unfetched`], and the configuration's refusal
/// carries it.
fn fetch_missing(motors: &ork::Motors, fetching: Fetching<'_>) -> Result<Missing, Failure> {
    let mut missing = Missing {
        supplied: ork::SuppliedCurves::new(FETCHED_CURVES),
        ..Missing::default()
    };
    let Some(chosen) = ork_configuration(motors, fetching.config)? else {
        return Ok(missing);
    };
    // One client for every motor, made at the first that needs it: a server that refuses the first
    // isn't asked for the rest.
    let mut client = None;
    for motor in &chosen.motors {
        if !matches!(
            motor.curve,
            ork::Curve::Unresolved {
                why: ork::NoCurve::NotFound,
                ..
            }
        ) {
            continue;
        }
        let Some(digest) = &motor.digest else {
            missing.unfetched.push(format!(
                "The file records no curve digest for {}, so its curve can't be fetched",
                motor.designation
            ));
            continue;
        };
        // A digest fetched for one motor supplies every motor that records it, whatever its
        // designation: each flies, and is named as flying, that curve.
        if let Some(earlier) = missing.fetched.iter().find(|f| f.digest == *digest) {
            let shared = FetchedMotor {
                mount: motor.mount.clone(),
                designation: motor.designation.clone(),
                digest: digest.clone(),
                motor: earlier.motor.clone(),
                openrocket: earlier.openrocket,
            };
            missing.fetched.push(shared);
            continue;
        }
        let mut wanted = Wanted::by(&motor.manufacturer, &motor.designation);
        // The bundled catalog has no motor of this name, so where the digest names two files, each
        // is another motor's, and neither is this one's more than the other.
        let openrocket = hpr::hpr_motor::openrocket_curves::files_for(digest).first();
        if let Some(file) = openrocket {
            wanted = wanted.preferring(file);
        }
        let answer = match &client {
            Some(client) => crate::motor_fetch::fetch_with(client, &wanted),
            None => crate::weather::client(fetching.offline, "hpr sim")
                .and_then(|new| crate::motor_fetch::fetch_with(client.insert(new), &wanted)),
        };
        match answer {
            Ok((fetched, described, warnings)) => {
                // Two mounts with one motor under different digests fetch one file: one warning.
                for warning in warnings {
                    if !missing.warnings.contains(&warning) {
                        missing.warnings.push(warning);
                    }
                }
                let case = ork::CaseSize {
                    diameter_m: fetched.diameter_m(),
                    length_m: fetched.length_m(),
                };
                missing
                    .supplied
                    .insert(digest.clone(), case, fetched.solid_motor().clone())
                    .map_err(|error| {
                        Failure::library(
                            format!("{}: {error}", wanted.words()),
                            "give the motor yourself with --motor, as a .eng or .rse file or a \
                             catalog designation",
                        )
                    })?;
                missing.fetched.push(FetchedMotor {
                    mount: motor.mount.clone(),
                    designation: motor.designation.clone(),
                    digest: digest.clone(),
                    openrocket: openrocket == Some(&described.file_id),
                    motor: described,
                });
            }
            Err(Failure::Helped { message, help }) => {
                missing.unfetched.push(message);
                // Two motors refused for one reason say what to do once.
                for line in help {
                    if !missing.fetch_help.contains(&line) {
                        missing.fetch_help.push(line);
                    }
                }
            }
            Err(other) => return Err(other),
        }
    }
    Ok(missing)
}

/// Why `hpr sim --offline --config CONFIG PATH` refuses to fly a `.ork`'s configuration as the
/// file has it: the reader's reason ([`ork::NotFlown`]) for the configuration as `hpr sim` reads
/// it, with the curves it would fetch taken from the cache; `None` when the reader left nothing
/// out, and an error when the file can't be read or names no such configuration. For
/// `cargo xtask ork-cli`'s count of what `hpr sim` flies (M4.5j); the refusal a person reads is
/// [`run`]'s.
pub fn left_out(path: &str, config: &str) -> Result<Option<ork::NotFlown>, String> {
    let message = |failure: Failure| match failure {
        Failure::Helped { message, help } => format!("{message}; {}", help.join("; ")),
        _ => format!("{path}: not read"),
    };
    let fetching = Fetching {
        config: Some(config),
        offline: true,
    };
    let read = read_design(path, Some(fetching)).map_err(message)?;
    let motors = read
        .ork
        .as_ref()
        .ok_or_else(|| format!("{path}: not a .ork file"))?;
    let chosen = ork_configuration(motors, Some(config))
        .map_err(message)?
        .ok_or_else(|| format!("{path}: no configuration {config}"))?;
    Ok(chosen.left_out.as_ref().map(|left_out| left_out.why))
}

/// The recovery devices of `read`'s file for the configuration `assembly` assembled, as
/// [`hpr::ork::recovery`] maps them, with the notes on what flies and what doesn't. A refused
/// mapping flies none, and says why.
fn flown_recovery(read: &mut Read, assembly: &hpr_design::Assembly) -> Vec<hpr::Device> {
    let Some(recovery) = read
        .recovery
        .as_ref()
        .filter(|r| !r.devices.is_empty() || !r.unread.is_empty())
    else {
        return Vec::new();
    };
    match hpr::ork::recovery(recovery, &read.rocket, assembly) {
        Ok(recovered) => {
            for (name, why) in &recovered.not_deployed {
                read.notes
                    .push(format!("`{name}` never opens: {}", why.reason()));
            }
            read.notes.push(if recovered.devices.is_empty() {
                hpr::fall::unbraked_note(
                    "no recovery device of the file opens in this configuration",
                )
            } else {
                let one = recovered.devices.len() == 1;
                format!(
                    "the file's {} as OpenRocket flies {}. Each opens fully at its event, with \
                     the file's drag coefficient or OpenRocket's own. Once one opens, the \
                     rocket descends as a point under the open devices' drag alone",
                    if one {
                        "1 recovery device flies".to_owned()
                    } else {
                        format!("{} recovery devices fly", recovered.devices.len())
                    },
                    if one { "it" } else { "them" },
                )
            });
            recovered.devices
        }
        Err(refused) => {
            read.notes.push(hpr::fall::unbraked_note(&format!(
                "the file's recovery is not flown ({refused})"
            )));
            Vec::new()
        }
    }
}

/// The stages of `read`'s file that its `configuration` parts at apogee or at a height on the way
/// down, each as the file names it. A configuration that flies none of its separations leaves
/// such a stage on, to the ground. The first stage has none forward of it to part from.
fn late_separations(read: &Read, configuration: &str) -> Vec<String> {
    let separations = read.recovery.iter().flat_map(|r| &r.separations);
    separations
        .filter(|stage| {
            stage.stage > 0
                && matches!(
                    stage.separation_in(configuration).event,
                    Some(ork::SeparationEvent::Apogee | ork::SeparationEvent::AltitudeDescending)
                )
        })
        .map(|stage| {
            let name = read.rocket.stages.get(stage.stage).map_or("", |s| &s.name);
            if name.trim().is_empty() {
                format!("stage {}", stage.stage + 1)
            } else {
                format!("`{name}`")
            }
        })
        .collect()
}

/// The note on [`late_separations`]: which way the landing's numbers lean, where a device flies.
/// With every device open on one body the descent rate is `v² = 2 Σmg / (ρ Σ C_D S)`, which lies
/// between the parts' own `2mg / (ρ C_D S)`. So where each has a device, the fastest lands faster
/// and the slowest is longer in the wind. With none flown the stack falls on its airframe, a landing
/// that is no prediction, faster than parts under their devices would come down.
fn late_separation_note(stages: &[String], devices_fly: bool) -> String {
    format!(
        "{} set to come away at or after apogee, which hpr sim doesn't fly: the stages come down \
         as one stack{}",
        if let [one] = stages {
            format!("{one} is")
        } else {
            format!("{} are", list(stages))
        },
        if devices_fly {
            ", under every device that opens. Apart, each part falls under its own. So one can land \
             faster than the stack does, and another can drift farther"
        } else {
            ", with no device open"
        }
    )
}

/// What to do about a part that would coast with no drag from a split
/// ([`hpr::ork::RecoveryRefused::Coasts`]).
const COASTS_HELP: &str = "in OpenRocket, set a recovery device of the part that keeps the nose \
                           to deploy at the lower stage's separation. Otherwise fly a configuration \
                           that drops no stage with --config";

/// The stage after which the first misplaced boundary of `separations` falls: the first at or
/// aft of the one before it, or of the last of `stage_count` stages
/// ([`hpr_sim::Separation::stages_of_body`]'s rule); the first's when none is.
fn misplaced(separations: &[hpr::Separation], stage_count: usize) -> usize {
    let mut last = stage_count.checked_sub(1);
    separations
        .iter()
        .find(|separation| {
            let misplaced = last.is_none_or(|last| separation.after_stage >= last);
            last = Some(separation.after_stage);
            misplaced
        })
        .or(separations.first())
        .map_or(0, |separation| separation.after_stage)
}

/// The separations of a `.ork` configuration that drops its booster under power (and, for three
/// stages, its middle stage after it), and the devices [`hpr::ork::separated_recovery`] puts on
/// each part, with the notes on what flies, and how many devices at the end of the list HPR Sim added
/// (the tumbles). A refused mapping flies the tumbles alone ([`hpr::ork::tumbling`]), and says
/// why.
///
/// # Errors
///
/// A refusal with help when a separation can't be timed from the configuration's motors, has no
/// stage aft of it, or a part can't tumble.
fn flown_separation(
    read: &mut Read,
    assembly: &hpr_design::Assembly,
    stagings: &[ork::Staging],
) -> Result<(Vec<hpr::Device>, Vec<hpr::Separation>, usize), Failure> {
    let separations = hpr::ork::separations(stagings, assembly).map_err(|error| {
        Failure::library(
            format!("the file's separation: {error}"),
            "in OpenRocket, time the stage's separation from a motor this configuration \
                 lights, or fly another configuration with --config",
        )
    })?;
    // A hand-edited `.hpr` can name a boundary at or past the last stage, or out of order.
    let stage_count = assembly.layout.stages.len();
    let parts = (1..=separations.len())
        .map(|body| {
            hpr_sim::Separation::stages_of_body(&separations, body, stage_count).ok_or_else(|| {
                Failure::helped(
                    format!(
                        "the file's separation: no stage is aft of the boundary after stage {}, \
                         or it is not forward of the one before",
                        misplaced(&separations, stage_count).saturating_add(1)
                    ),
                    "write the design again from its .ork with `hpr convert`, or in the file \
                     give each separation a stage forward of the one before it",
                )
            })
        })
        .collect::<Result<Vec<_>, _>>()?;
    let refused = |error: hpr::ork::RecoveryRefused| {
        let help = match error {
            hpr::ork::RecoveryRefused::Coasts { .. } => COASTS_HELP,
            _ => {
                "open the design in OpenRocket and fix the part it names, or fly a configuration \
                 that drops no stage with --config"
            }
        };
        Failure::library(error.to_string(), help)
    };
    let tumbles = || hpr::ork::tumbling(Vec::new(), &read.rocket, assembly, &separations);
    let mapped = match &read.recovery {
        Some(recovery) => {
            hpr::ork::separated_recovery(recovery, &read.rocket, assembly, &separations)
                .map(|recovered| (recovered.devices, recovered.not_deployed, recovered.added))
        }
        None => tumbles().map(|devices| {
            let added = devices.len();
            (devices, Vec::new(), added)
        }),
    };
    let (devices, added) = match mapped {
        Ok((devices, not_deployed, added)) => {
            for (name, why) in &not_deployed {
                read.notes
                    .push(format!("`{name}` never opens: {}", why.reason()));
            }
            (devices, added)
        }
        Err(
            error @ (hpr::ork::RecoveryRefused::Tumbling { .. }
            | hpr::ork::RecoveryRefused::Coasts { .. }),
        ) => return Err(refused(error)),
        Err(error) => {
            // A part that keeps the nose with nothing to burn and no device can't tumble from
            // its apogee in place of one: it would coast from the split with no drag.
            let devices = tumbles().map_err(|tumbling| match tumbling {
                hpr::ork::RecoveryRefused::Coasts { .. } => Failure::helped(
                    format!("{tumbling}, as the file's recovery is not flown ({error})"),
                    COASTS_HELP,
                ),
                other => refused(other),
            })?;
            read.notes.push(format!(
                "the file's recovery is not flown ({error}), so each part tumbles: {} from {} \
                 split, the sustainer from its apogee",
                if parts.len() == 1 {
                    "the booster"
                } else {
                    "each dropped part"
                },
                if parts.len() == 1 { "the" } else { "its" },
            ));
            let added = devices.len();
            (devices, added)
        }
    };
    // The stack doesn't fly whole, and a part with no device of the file's tumbles.
    let unrecovered = hpr::fall::unbraked_note("the file has no recovery device");
    read.notes
        .retain(|note| note != WHOLE_STACK && note != ORK_WHOLE_STACK && *note != unrecovered);
    // Each dropped part's stages by name, as the file writes them.
    let named = |(first, last): (usize, usize)| -> String {
        let names: Vec<String> = read
            .rocket
            .stages
            .get(first..=last)
            .unwrap_or_default()
            .iter()
            .enumerate()
            .map(|(offset, stage)| {
                if stage.name.trim().is_empty() {
                    format!("stage {}", first + offset + 1)
                } else {
                    format!("`{}`", stage.name)
                }
            })
            .collect();
        list(&names)
    };
    // When each split fires in the flight, from its trigger: the `time_s` beside it in a
    // hand-edited `.hpr` can be anything, and the flight doesn't read it.
    let splits_s: Vec<f64> = separations
        .iter()
        .zip(stagings)
        .map(|(separation, staging)| {
            let known = separation.trigger.known_time_s(assembly);
            known.ok().flatten().unwrap_or(staging.time_s)
        })
        .collect();
    // A lone split with nothing ahead of it left to burn hands the flight on to no sustainer.
    let unpowered = match separations.as_slice() {
        [separation] => !separation.powered_at(assembly, splits_s[0]),
        _ => false,
    };
    let note = match parts.as_slice() {
        [part] if unpowered => format!(
            "the stack comes apart at {:.3} s with nothing left to burn: part 1, {}, drops away. \
             From the split each part flies as a point with only its own devices' drag, as \
             OpenRocket flies a descent. Part 1 tumbles side-on until a device of its own opens, \
             where a real booster flies nose-first for a while. Its landing is not pinned on \
             a map",
            splits_s[0],
            named(*part),
        ),
        [part] => format!(
            "the stack comes apart under power at {:.3} s: part 1, {}, drops away, and the \
             sustainer, part 0, flies on. Part 1 flies as a point with only its devices' drag, \
             tumbling side-on from the split until a device of its own opens. A real \
             booster flies nose-first for a while, so its peak and landing are rough, likely too \
             low and too close to the pad. Its landing is not pinned on a map",
            splits_s[0],
            named(*part),
        ),
        _ => {
            let drops: Vec<String> = parts
                .iter()
                .zip(&splits_s)
                .enumerate()
                .map(|(index, (part, split_s))| {
                    format!(
                        "at {split_s:.3} s part {}, {}, drops away",
                        index + 1,
                        named(*part)
                    )
                })
                .collect();
            format!(
                "the stack comes apart under power {} times: {}. The sustainer, part 0, flies \
                 on. Each dropped part flies as a point with only its devices' drag, tumbling \
                 side-on from its split until a device of its own opens. A real stage \
                 flies nose-first for a while, so their peaks and landings are rough, likely too \
                 low and too close to the pad. Their landings are not pinned on a map",
                parts.len(),
                list(&drops),
            )
        }
    };
    read.notes.push(note);
    // A part dropped at its stage's first burnout may take a motor still burning, whose thrust
    // its flight as a point leaves out (ADR-172).
    let lit = assembly.ignition_times_s(|_| None);
    for (index, (&(first, last), &split_s)) in parts.iter().zip(&splits_s).enumerate() {
        let (mut left_n_s, mut total_n_s) = (0.0, 0.0);
        let mut burning: Vec<String> = Vec::new();
        for (motor, lit_s) in assembly.motors.iter().zip(&lit) {
            if let Some(lit_s) = *lit_s
                && (first..=last).contains(&motor.stage)
                && lit_s <= split_s
                && lit_s + motor.mounted.motor.burnout_time_s() > split_s
            {
                let curve = motor.mounted.motor.curve();
                left_n_s += curve.total_impulse_ns() - curve.impulse_ns(split_s - lit_s);
                total_n_s += curve.total_impulse_ns();
                burning.push(format!("`{}`", motor.mounted.designation));
            }
        }
        if !burning.is_empty() {
            read.notes.push(format!(
                "part {} drops at {split_s:.3} s with {} still burning, as OpenRocket drops a stage's \
                 other motors at its first burnout. Its flight as a point leaves out the {:.3} \
                 N·s they had left, of {:.3} N·s in all",
                index + 1,
                list(&burning),
                left_n_s,
                total_n_s,
            ));
        }
    }
    let from_file = &devices[..devices.len() - added];
    if from_file.iter().all(|device| device.body != 0) {
        read.notes.push(
            "the sustainer has no device of the file's that opens, so HPR Sim tumbles it side-on \
             from its apogee. Its landing time, speed and place are not a prediction"
                .to_owned(),
        );
    }
    if !from_file.is_empty() {
        read.notes.push(
            "each of the file's devices opens fully at its event, its part's own (a part's \
             apogee is its own). It opens with the file's drag coefficient or OpenRocket's own. \
             Once one opens, its part descends as a point under the open devices' drag alone"
                .to_owned(),
        );
    }
    Ok((devices, separations, added))
}

/// What a flown flight's own numbers add to its notes: a fall from apogee before the first device
/// opened, a device set to open above the apogee of the part that carries it (#1274), and a
/// dropped part that climbs above the flight's apogee. `recovery` is [`recovery_flown`]'s.
///
/// A separated part's highest point is its own apogee or, for one that never climbed after it
/// came apart, where it started; a device set above it opens there, as the stack's opens at its
/// apogee.
pub(crate) fn flight_notes(recovery: &[SimDevice], flight: &Flight) -> Vec<String> {
    let mut notes = Vec::new();
    let apogee_s = flight.summary().apogee.map(|apogee| apogee.time_s);
    let braked = braked(recovery, apogee_s);
    if let (Some((first, opened_s)), Some(apogee_s)) = (first_opened(recovery), apogee_s)
        && !braked
    {
        notes.push(hpr::fall::late_note(first, opened_s - apogee_s));
    }
    for device in recovery {
        let Some(height_m) = device.height_above_ground_m else {
            continue;
        };
        match device.body {
            None => {
                if flight
                    .apogee_m()
                    .is_some_and(|apogee_m| height_m > apogee_m)
                {
                    notes.push(format!(
                        "`{}` is set to open {height_m} m ({}) above the site, above the apogee, \
                         so it opened at apogee. OpenRocket's flight of such a file never \
                         opens it. {ABOVE_APOGEE}",
                        device.name,
                        crate::units::feet(height_m)
                    ));
                }
            }
            Some(part) => {
                let Some(body) = flight.result().bodies.iter().find(|body| body.body == part)
                else {
                    continue;
                };
                let (top_m, at) = match body.event(hpr_sim::EventKind::Apogee) {
                    Some(apogee) => (apogee.sample.height_above_ground_m, "its apogee"),
                    None => (
                        body.start_sample.height_above_ground_m,
                        "the split, falling",
                    ),
                };
                if height_m > top_m {
                    notes.push(format!(
                        "`{}` is set to open {height_m} m ({}) above the site, above the highest \
                         point of part {part}, which carries it, {}, so it opened at {at}. \
                         {ABOVE_APOGEE}",
                        device.name,
                        crate::units::feet(height_m),
                        crate::units::meters(top_m)
                    ));
                }
            }
        }
    }
    // The flight's apogee is the part's that keeps the nose; a dropped part that climbs higher
    // is said, as a waiver's height is the highest any part reaches.
    if let Some(apogee) = flight
        .summary()
        .apogee
        .filter(|_| flight.result().termination == hpr_sim::Termination::Separated)
    {
        for body in flight.result().bodies.iter().filter(|body| body.body > 0) {
            if let Some(peak) = body
                .event(hpr_sim::EventKind::Apogee)
                .filter(|peak| peak.sample.height_above_ground_m > apogee.height_above_ground_m)
            {
                notes.push(format!(
                    "part {} peaks at {} above the site at {:.2} s, above the flight's apogee, \
                     which is part 0's",
                    body.body,
                    crate::units::meters(peak.sample.height_above_ground_m),
                    peak.sample.time_s
                ));
            }
        }
    }
    notes
}

/// What an altimeter does with a main set above its apogee, where its maker says (#1274): the
/// Altus Metrum manual, v1.9.22.2, §12.6.1 (printed p. 39), and the Jolly Logic Chute Release's
/// guide (`docs/research/altimeter-deploy-logic.md` §3).
const ABOVE_APOGEE: &str = "An Altus Metrum altimeter fires its main 2 s after its apogee charge \
                            in that case, and a Jolly Logic Chute Release lets go at once; other \
                            makers' manuals don't say";

/// The device of the rocket, or the sustainer that keeps its nose, that opened first, by name,
/// and when: a separated part's devices are its own descent's, and a tumble HPR Sim added brakes no
/// fall it can predict.
pub(crate) fn first_opened(recovery: &[SimDevice]) -> Option<(&str, f64)> {
    recovery
        .iter()
        .filter(|device| device.body.is_none() && !device.added)
        .filter_map(|device| Some((device.name.as_str(), device.opened_s?)))
        .min_by(|a, b| a.1.total_cmp(&b.1))
}

/// Whether the descent counts as braked, by the library's rule ([`hpr::fall::braked`]).
pub(crate) fn braked(recovery: &[SimDevice], apogee_s: Option<f64>) -> bool {
    hpr::fall::braked(
        first_opened(recovery).map(|(_, opened_s)| opened_s),
        apogee_s,
    )
}

/// The devices flown, for the output, with when each opened in `result` and how fast its part
/// flew through the air then; those from index
/// `from_file` on are HPR Sim's own, added for `separations`.
pub(crate) fn recovery_flown(
    devices: &[hpr::Device],
    (from_file, separations): (usize, &[hpr::Separation]),
    result: &hpr_sim::FlightResult,
) -> Vec<SimDevice> {
    // Each separation's time, in the order they fired: separation `k` drops body `k + 1`.
    let separated_s: Vec<f64> = result
        .events
        .iter()
        .filter(|event| event.kind == hpr_sim::EventKind::Separation)
        .map(|event| event.sample.time_s)
        .collect();
    devices
        .iter()
        .enumerate()
        .map(|(index, device)| {
            // A separated part's devices act once it flies alone: one timed before then opens as
            // it does.
            let at_split = device.body > 0
                && matches!(device.trigger, hpr::Trigger::Time { time_s }
                    if separated_s
                        .get(device.body - 1)
                        .is_some_and(|&separated_s| time_s <= separated_s));
            // One on the part that keeps the nose with a split's own trigger is
            // `hpr::ork::separated_recovery`'s `lowerstageseparation`, its delay its lag.
            let on_split = device.body == 0
                && separations
                    .iter()
                    .any(|separation| separation.trigger == device.trigger);
            let (opens_at, height_above_ground_m) = match device.trigger {
                _ if at_split || on_split => (DeviceEvent::Separation, None),
                hpr::Trigger::Apogee => (DeviceEvent::Apogee, None),
                hpr::Trigger::Altitude {
                    height_above_ground_m,
                } => (DeviceEvent::Altitude, Some(height_above_ground_m)),
                hpr::Trigger::MotorDelay { .. } => (DeviceEvent::Ejection, None),
                _ => (DeviceEvent::Launch, None),
            };
            let delay_s = match device.trigger {
                _ if at_split || on_split => device.lag_s,
                hpr::Trigger::Time { time_s } => time_s,
                _ => device.lag_s,
            };
            let deployed = hpr_sim::EventKind::Deployment(index);
            // When it opened, and its part's airspeed then. A device of the part that keeps the
            // nose opens on the stack, or after a split with nothing left to burn on that part
            // flying alone.
            let opened = result
                .events
                .iter()
                .filter(|_| device.body == 0)
                .find(|event| event.kind == deployed)
                .map(|event| (event.sample.time_s, event.sample.airspeed_m_s))
                .or_else(|| {
                    result
                        .bodies
                        .iter()
                        .filter(|body| body.body == device.body)
                        .find_map(|body| body.event(deployed))
                        .map(|event| (event.sample.time_s, event.sample.airspeed_m_s))
                });
            SimDevice {
                name: device.name.clone(),
                body: (device.body > 0).then_some(device.body),
                added: index >= from_file,
                opens_at,
                height_above_ground_m,
                delay_s,
                drag_area_m2: device.drag.drag_area_m2(),
                opened_s: opened.map(|(time_s, _)| time_s),
                opened_airspeed_m_s: opened.map(|(_, airspeed_m_s)| airspeed_m_s),
            }
        })
        .collect()
}

/// The note on a flight of a rocket with fins whose warnings, `issues`, say which way the flutter
/// margin leans, as no command works one out. The *Level 1 guide rocket* reaches 285.6 m/s, and at
/// its largest dynamic pressure its fins' flutter speed is 0.62 times its airspeed
/// (`validation/reports/guide-rocket-flutter.json`). Its output said nothing of them.
pub(crate) fn flutter_note(issues: &[SimIssue], rocket: &hpr_design::Rocket) -> Option<String> {
    let mut fins = false;
    walk(rocket, &mut |component| {
        fins |= matches!(
            component.part,
            hpr_design::Part::FinSet(_) | hpr_design::Part::TubeFinSet(_)
        );
    });
    let spoken_of = issues
        .iter()
        .any(|issue| issue.message.contains("flutter margin"));
    (fins && spoken_of).then(|| {
        "the fins are not checked for flutter: no flutter margin is given, and a flight's top speed \
         may be past what they can take. How to check: \
         https://hpr.fusionspace.co/when-fins-flutter.html"
            .to_owned()
    })
}

/// The note for a design of more than one stage that flies no powered separation.
const WHOLE_STACK: &str = "the stages fly as one stack: hpr sim flies a .ork file's powered \
                           separations only, so none comes apart";

/// The note for a `.ork` configuration whose stages all stay on, for the reasons the reader's
/// staging leaves a separation out of a configuration it flies.
const ORK_WHOLE_STACK: &str = "the stages fly as one stack: none of the file's separations comes \
                               apart in this configuration before apogee. Each is set to never \
                               happen, waits on a motor its stage doesn't hold or never lights, \
                               or comes at or after apogee. OpenRocket keeps a stage on when its \
                               separation waits on such a motor";

/// Which `.ork` configuration's missing curves to fetch, and whether from the cache alone.
#[derive(Debug, Clone, Copy)]
struct Fetching<'a> {
    /// The `--config` asked for, if any.
    config: Option<&'a str>,
    /// `--offline`.
    offline: bool,
}

/// What [`SuppliedCurves`](ork::SuppliedCurves) are named as where a fetched curve flies.
const FETCHED_CURVES: &str = "ThrustCurve.org, found by the motor's manufacturer and designation";

/// Reads a `.ork`, an HPR design (`.hpr` or `.hprz`) or a rocket's JSON, by its extension. For a
/// `.ork`, a motor of the configuration `fetching` names that has no curve in the file or the
/// bundled catalog is fetched from ThrustCurve.org by its manufacturer and designation
/// ([`crate::motor_fetch`]), and supplied for the digest the file records.
fn read_design(path: &str, fetching: Option<Fetching<'_>>) -> Result<Read, Failure> {
    let extension = Path::new(path)
        .extension()
        .and_then(|extension| extension.to_str())
        .map(str::to_ascii_lowercase);
    let bytes = || crate::read_file(path);
    let refused = |error: &dyn std::fmt::Display, help: &str| {
        Failure::library(format!("{path}: {error}"), help)
    };
    // An HPR design is written by `hpr convert`, from the `.ork` it came from.
    let rewrite = format!(
        "write it again from its .ork, such as `hpr convert rocket.ork {}`",
        crate::printable(&file_name(path))
    );
    match extension.as_deref() {
        Some("ork") => {
            let file = ork::read(&bytes()?).map_err(|e| {
                refused(
                    &e,
                    "open it in OpenRocket and save it again; if OpenRocket opens it and HPR Sim \
                     still can't, report it at https://github.com/nrdptel/fusionspace-eridanus/issues",
                )
            })?;
            let mut design = ork::design(&file.value);
            let missing = match fetching {
                Some(fetching) => fetch_missing(&design.value.motors, fetching)?,
                None => Missing::default(),
            };
            if !missing.supplied.is_empty() {
                design = ork::design_with(&file.value, &missing.supplied);
            }
            let mut warnings = file.warnings;
            warnings.extend(design.warnings);
            let mut notes: Vec<String> = Vec::new();
            for fetched in &missing.fetched {
                // Two sentences, so neither passes the 40 words a warning's sentence may hold.
                let whose = if fetched.openrocket {
                    "It is the one OpenRocket flies for the curve digest the file records, by HPR \
                     Sim's table of the motors in OpenRocket's database"
                } else {
                    "It was found by the motor's manufacturer and designation, so it may not be \
                     the curve OpenRocket flies"
                };
                let note = format!(
                    "`{}` has no curve in the file or the bundled catalog, so it flies \
                     ThrustCurve.org's {} {}, file {}. {whose}",
                    fetched.designation,
                    crate::printable(&fetched.motor.manufacturer),
                    crate::printable(&fetched.motor.designation),
                    crate::motor_fetch::file_words(&fetched.motor)
                );
                if !notes.contains(&note) {
                    notes.push(note);
                }
            }
            let mut read = Read::of(
                DesignFormat::Ork,
                design.value,
                ork::airframe_not_as_written(&file.value),
                notes,
                warnings
                    .iter()
                    .map(ork_warning)
                    .chain(missing.warnings)
                    .collect(),
            );
            read.fetched = missing.fetched;
            read.unfetched = missing.unfetched;
            read.fetch_help = missing.fetch_help;
            Ok(read)
        }
        Some(kind @ ("hpr" | "hprz")) => {
            let (document, written_as, attachments, format) = if kind == "hpr" {
                let text = String::from_utf8(bytes()?).map_err(|_| {
                    Failure::helped(format!("{path}: an .hpr file is UTF-8 text"), &rewrite)
                })?;
                let opened = hpr_format::read_json(&text)
                    .map_err(|e| refused(&e, &crate::convert_design::read_help(&e)))?;
                (opened.value, opened.written_as, 0, DesignFormat::Hpr)
            } else {
                let opened = container::read(&bytes()?)
                    .map_err(|e| refused(&e, &crate::convert_design::read_help(&e)))?;
                let attachments = opened.value.attachments.len();
                (
                    opened.value.design,
                    opened.written_as,
                    attachments,
                    DesignFormat::Hprz,
                )
            };
            let mut notes = Vec::new();
            if written_as != hpr_format::VERSION {
                notes.push(format!(
                    "the design is version {written_as} of the HPR design format, read as version \
                     {}",
                    hpr_format::VERSION
                ));
            }
            if attachments > 0 {
                notes.push(format!(
                    "the container's {} {} not read",
                    count(attachments, "attachment"),
                    if attachments == 1 { "is" } else { "are" },
                ));
            }
            let airframe = document
                .provenance
                .source
                .as_ref()
                .and_then(|source| source.airframe_not_as_written.clone());
            Ok(Read::of(
                format,
                document.design(),
                airframe,
                notes,
                Vec::new(),
            ))
        }
        Some("json") => {
            let rocket: hpr_design::Rocket = serde_json::from_slice(&bytes()?).map_err(|error| {
                Failure::helped(
                    format!("{path} is not a rocket's JSON: {error}"),
                    "a .json design is a rocket as the library writes it; give an HPR design its \
                     .hpr name, or give the design's .ork",
                )
            })?;
            let mut notes = vec![hpr::fall::unbraked_note(
                "a rocket's JSON holds no recovery devices",
            )];
            if rocket.stages.len() > 1 {
                notes.push(WHOLE_STACK.to_owned());
            }
            Ok(Read {
                format: DesignFormat::HprJson,
                rocket,
                ork: None,
                airframe: None,
                tables: None,
                recovery: None,
                stored: Vec::new(),
                notes,
                warnings: Vec::new(),
                fetched: Vec::new(),
                unfetched: Vec::new(),
                fetch_help: Vec::new(),
            })
        }
        _ => Err(Failure::helped(
            format!(
                "{path}: hpr sim reads an OpenRocket .ork file, an HPR design (.hpr or .hprz), or \
                 a rocket's JSON (.json)"
            ),
            // A motor file given as the design, a typo'd extension, or another program's
            // design, which OpenRocket may open.
            match closest_extension(path, &["ork", "hpr", "hprz", "json"]) {
                _ if is_motor_file(path) => format!(
                    "{} is a motor file: give it with --motor, after the design's file",
                    crate::printable(path)
                ),
                Some(extension) => format!(
                    "is it {}? hpr sim reads a design by its file's extension",
                    crate::printable(&with_extension(path, extension))
                ),
                None => format!(
                    "open the design in OpenRocket and save it as {}",
                    crate::printable(&with_extension(path, "ork"))
                ),
            },
        )),
    }
}

/// Whether `path` names a motor file by its extension, `.eng` or `.rse` in any case.
fn is_motor_file(path: &str) -> bool {
    std::path::Path::new(path)
        .extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| {
            extension.eq_ignore_ascii_case("eng") || extension.eq_ignore_ascii_case("rse")
        })
}

impl Read {
    /// A design read as HPR Sim's `.ork` reader models it, with the notes on what `hpr sim` doesn't
    /// fly after `notes`.
    fn of(
        format: DesignFormat,
        design: ork::Design,
        airframe: Option<String>,
        mut notes: Vec<String>,
        warnings: Vec<InputWarning>,
    ) -> Self {
        // A file with devices gets its note once the configuration's are mapped.
        if design.recovery.devices.is_empty() && design.recovery.unread.is_empty() {
            notes.push(hpr::fall::unbraked_note("the file has no recovery device"));
        }
        if design.rocket.stages.len() > 1 {
            notes.push(ORK_WHOLE_STACK.to_owned());
        }
        if design.is_reduced() {
            notes.push(hpr::notes::KEPT_ASIDE.to_owned());
        }
        let tables = ork::aerodynamic_tables(&design.simulations);
        Self {
            format,
            rocket: design.rocket,
            ork: Some(design.motors),
            airframe,
            tables,
            recovery: Some(design.recovery),
            stored: design
                .simulations
                .into_iter()
                .filter_map(|simulation| simulation.conditions)
                .collect(),
            notes,
            warnings,
            fetched: Vec::new(),
            unfetched: Vec::new(),
            fetch_help: Vec::new(),
        }
    }

    /// Every configuration of the file, and whether it flies as the file has it.
    fn configurations(&self) -> Vec<DesignConfiguration> {
        match &self.ork {
            Some(motors) => {
                // Looked up, not searched for: a file may hold 100,000 configurations.
                let flown: BTreeSet<&str> = self
                    .rocket
                    .configurations
                    .iter()
                    .map(|c| c.id.as_str())
                    .collect();
                motors
                    .configurations
                    .iter()
                    .map(|c| {
                        let not_flown = not_flown(c, flown.contains(c.id.as_str()));
                        DesignConfiguration {
                            id: c.id.clone(),
                            name: c.name.clone(),
                            label: ork_label(c),
                            flies: not_flown.is_none(),
                            not_flown,
                        }
                    })
                    .collect()
            }
            None => self
                .rocket
                .configurations
                .iter()
                .map(|c| {
                    let not_flown = c
                        .motors
                        .iter()
                        .any(|m| matches!(m.ignition, Ignition::Separation { .. }))
                        .then(|| "a motor lit at a separation".to_owned());
                    DesignConfiguration {
                        id: c.id.clone(),
                        name: c.name.clone(),
                        label: hpr_label(c),
                        flies: not_flown.is_none(),
                        not_flown,
                    }
                })
                .collect(),
        }
    }

    /// Drops the warnings a `.ork` motor's bundled catalog file draws when flown
    /// ([`hpr::hpr_motor::catalog::DesignCurve::warnings`]: a digest no bundled file is matched to, a
    /// file whose own case length is 1 mm or more from the catalog's (#2067), a failing 1% check, a light propellant mass, a loaded mass or burnout mass far from the
    /// record's, and a propellant share outside the records' span) for each motor that doesn't fly: every motor of a configuration other than `flown`,
    /// and with `None`, as when `--motor` replaces the file's, every one. A warning a flown motor
    /// draws too is kept.
    fn drop_unflown_catalog_warnings(&mut self, flown: Option<&str>) {
        // With nothing to drop, the catalog needn't be read (#1021).
        if self.warnings.is_empty() {
            return;
        }
        let Some(motors) = &self.ork else {
            return;
        };
        let ids = motors
            .configurations
            .iter()
            .flat_map(|configuration| &configuration.motors)
            .filter_map(|motor| match &motor.curve {
                ork::Curve::Catalog { motor_id, .. } => Some(motor_id.as_str()),
                _ => None,
            });
        let Ok(catalog) = hpr::hpr_motor::Catalog::bundled_with_ids(ids) else {
            return;
        };
        let drawn = |motor: &ork::OrkMotor| -> Vec<String> {
            let ork::Curve::Catalog { motor_id, .. } = &motor.curve else {
                return Vec::new();
            };
            catalog
                .motors
                .iter()
                .find(|m| &m.motor_id == motor_id)
                .and_then(|m| m.curve_for_digest(motor.digest.as_deref()))
                .map(|flown| flown.warnings())
                .unwrap_or_default()
        };
        let mut kept: BTreeSet<String> = BTreeSet::new();
        let mut dropped: BTreeSet<String> = BTreeSet::new();
        for configuration in &motors.configurations {
            let flies = flown == Some(configuration.id.as_str());
            for motor in &configuration.motors {
                let into = if flies { &mut kept } else { &mut dropped };
                into.extend(drawn(motor));
            }
        }
        self.warnings.retain(|warning| {
            !dropped.contains(&warning.message) || kept.contains(&warning.message)
        });
    }

    /// The configuration flown as the design has it: `--config`, or the default or only one.
    fn flown(&self, wanted: Option<&str>) -> Result<String, Failure> {
        let id = match &self.ork {
            Some(motors) => {
                let chosen = ork_configuration(motors, wanted)?.ok_or_else(|| {
                    unchosen(&ork_choices(motors), "the file", self.no_motor_flies(None))
                })?;
                if let Some(left_out) = &chosen.left_out {
                    // One sentence a reason: the file's, each fetch's, then `--motor`'s.
                    let mut said = vec![
                        format!(
                            "configuration {} can't be flown as the file has it",
                            ork_label(chosen)
                        ),
                        capitalized(&left_out.message),
                    ];
                    said.extend(self.unfetched.iter().map(|why| capitalized(why)));
                    let mut help = self.fetch_help.clone();
                    match self.no_motor_flies(Some(chosen)) {
                        None => help.push("give a motor with --motor".to_owned()),
                        Some(blocked) if blocked == left_out.message => {
                            said.push("Nor can it fly with --motor, for that reason".to_owned());
                        }
                        Some(blocked) => {
                            said.push("Nor can it fly with --motor".to_owned());
                            said.push(capitalized(&blocked));
                        }
                    }
                    help.extend(self.flying_help());
                    // No fetch, motor or other configuration flies it: the file must change.
                    if help.is_empty() {
                        help.push(
                            "open the design in OpenRocket, change what the message names, and \
                             save it"
                                .to_owned(),
                        );
                    }
                    return Err(Failure::Helped {
                        message: said.join(". "),
                        help,
                    });
                }
                chosen.id.clone()
            }
            None => self
                .hpr_configuration(wanted)?
                .ok_or_else(|| unchosen(&hpr_choices(&self.rocket), "the design", None))?
                .id
                .clone(),
        };
        // A configuration the reader didn't leave out is among the rocket's; this is its check.
        if self.rocket.configuration(&id).is_none() {
            let label = self
                .configurations()
                .into_iter()
                .find(|c| c.id == id)
                .map_or(id, |c| c.label);
            return Err(Failure::Helped {
                message: format!("configuration {label} can't be flown as the file has it"),
                help: vec![self.flying_help().unwrap_or_else(|| {
                    "give a motor with --motor, or open the design in OpenRocket and give it a \
                     configuration that flies"
                        .to_owned()
                })],
            });
        }
        Ok(id)
    }

    /// The `help:` line naming the file's configurations that fly as written, by number and
    /// label, for `--config`; `None` when none does.
    fn flying_help(&self) -> Option<String> {
        let flying: Vec<String> = self
            .configurations()
            .into_iter()
            .enumerate()
            .filter(|(_, c)| c.flies)
            .map(|(index, c)| format!("{} {}", index + 1, c.label))
            .collect();
        (!flying.is_empty()).then(|| {
            format!(
                "--config flies one of the file's configurations that fly as written: {}",
                list(&flying)
            )
        })
    }

    /// Why no motor of the user's own flies the `.ork` rocket in `chosen` (or, with none, in a
    /// configuration of its own), if none does: its airframe or stages aren't what `hpr sim` flies
    /// whole, or the configuration is left out for more than its motor. A configuration's
    /// `LeftOut` names only its first reason, so each is asked of the file directly.
    fn no_motor_flies(&self, chosen: Option<&ork::MotorConfiguration>) -> Option<String> {
        if let Some(why) = &self.airframe {
            return Some(if why == hpr_format::migrate::UNKNOWN {
                format!("whether the airframe was read exactly as written is {why}")
            } else {
                format!("the airframe was not read exactly as written: {why}")
            });
        }
        // The same words as each configuration's own reason, which it leaves out of flight.
        if let Some(why) = &self.tables {
            return Some(why.clone());
        }
        if let Some(chosen) = chosen {
            if let Some(staging) = chosen.stagings().next() {
                return Some(separation_text(staging));
            }
            if !chosen.inactive_stages.is_empty() {
                return Some(format!(
                    "configuration {} switches a stage off, and HPR Sim flies every stage",
                    ork_label(chosen)
                ));
            }
            if !chosen.unread.is_empty() {
                return Some(format!(
                    "a motor of configuration {} is in a part HPR Sim doesn't read",
                    ork_label(chosen)
                ));
            }
        }
        let stages = self.rocket.stages.len();
        if stages > 1 {
            return Some(format!(
                "the rocket has {stages} stages, and hpr sim can't yet tell when they would \
                 separate with a motor of your own"
            ));
        }
        match chosen.and_then(|chosen| chosen.left_out.as_ref()) {
            Some(left_out) if !motor_fixes(left_out.why) => Some(left_out.message.clone()),
            _ => None,
        }
    }

    /// Puts `motor`, lit at launch, in the configuration `--config` names, or the default or
    /// only one, or where there is none to choose, in a configuration named after the motor; and
    /// returns that configuration's id. A `.ork` rocket that no motor of the user's flies as the
    /// file's is refused ([`Read::no_motor_flies`]).
    fn swap(
        &mut self,
        wanted: Option<&str>,
        mount: Option<&str>,
        motor: &Motor,
    ) -> Result<String, Failure> {
        let chosen: Option<(String, String, Vec<String>)> = match &self.ork {
            Some(motors) => {
                let chosen = ork_configuration(motors, wanted)?;
                if let Some(why) = self.no_motor_flies(chosen) {
                    let what = chosen.map_or_else(
                        || "the rocket".to_owned(),
                        |c| format!("configuration {}", ork_label(c)),
                    );
                    // Where the file's own motors can't fly it either, the file must change.
                    let help = if chosen.is_some_and(|c| c.left_out.is_some()) {
                        "open the design in OpenRocket, change what the message names, and save \
                         it: neither the file's motors nor --motor can fly it as it is"
                    } else {
                        "run it again without --motor to fly the file's own motors"
                    };
                    return Err(Failure::helped(
                        format!("{what} can't be flown with a motor of your own: {why}"),
                        help,
                    ));
                }
                chosen.map(|c| {
                    (
                        c.id.clone(),
                        ork_label(c),
                        owned(c.motors.iter().map(|m| &m.mount)),
                    )
                })
            }
            None => self.hpr_configuration(wanted)?.map(|c| {
                (
                    c.id.clone(),
                    hpr_label(c),
                    owned(c.motors.iter().map(|m| &m.mount)),
                )
            }),
        };
        let (id, label, configured) = chosen.unwrap_or_else(|| {
            let designation = motor.designation().to_owned();
            (designation.clone(), designation, Vec::new())
        });
        let mount = self.mount(mount, &label, &configured)?;
        self.fit(&id, &mount, motor);
        Ok(id)
    }

    /// The mount `--motor` goes in, by its id: `--mount`, by its name or id, or the
    /// configuration's one motor's, or the design's only mount. `label` names the configuration.
    fn mount(
        &self,
        given: Option<&str>,
        label: &str,
        configured: &[String],
    ) -> Result<String, Failure> {
        let mounts = mounts(&self.rocket);
        let names = component_names(&self.rocket);
        let named = |id: &str| {
            let name = names.iter().find(|(i, _)| i == id).map_or("", |(_, n)| n);
            choose::part_label(id, name)
        };
        let choices: Vec<Choice<'_>> = mounts
            .iter()
            .map(|id| Choice {
                id,
                label: named(id),
            })
            .collect();
        if configured.len() > 1 {
            let configured: Vec<String> = configured.iter().map(|id| named(id)).collect();
            return Err(Failure::helped(
                format!(
                    "configuration {label} has {} motors, in {}; --motor flies one motor in \
                     place of them all, so it takes a configuration of one",
                    configured.len(),
                    list(&configured)
                ),
                "choose a configuration of one motor with --config, or run it again without \
                 --motor to fly the file's own motors",
            ));
        }
        match (given, configured, &mounts[..]) {
            (Some(given), _, _) => {
                let index = choose::pick(&choices, given, false, "motor mount", "the design")?;
                Ok(mounts[index].clone())
            }
            (None, [mount], _) | (None, [], [mount]) => Ok(mount.clone()),
            (None, [], []) => Err(Failure::helped(
                "the design has no motor mount for --motor to go in",
                "open the design in OpenRocket and make a body tube or inner tube a motor mount",
            )),
            (None, _, _) => Err(Failure::helped(
                format!("the design has {} motor mounts", mounts.len()),
                format!(
                    "say which with --mount: {}",
                    choose::listed(&choices, false)
                ),
            )),
        }
    }

    /// Puts `motor` in `mount`, lit at launch, as configuration `id`'s only motor.
    fn fit(&mut self, id: &str, mount: &str, motor: &Motor) {
        let motors = vec![MountedMotor {
            mount: mount.to_owned(),
            designation: motor.designation().to_owned(),
            diameter_m: motor.diameter_m(),
            length_m: motor.length_m(),
            motor: motor.solid_motor().clone(),
            delay: motor.delay(),
            ignition: Ignition::Launch,
            failed_tubes: Vec::new(),
        }];
        let configurations = &mut self.rocket.configurations;
        match configurations.iter_mut().find(|c| c.id == id) {
            Some(existing) => existing.motors = motors,
            None => configurations.push(Configuration {
                id: id.to_owned(),
                name: String::new(),
                motors,
            }),
        }
    }

    /// An HPR design's configuration: `--config`, or its only one; `None` if it has none, or
    /// several and none was named.
    fn hpr_configuration(&self, wanted: Option<&str>) -> Result<Option<&Configuration>, Failure> {
        let configurations = &self.rocket.configurations;
        match (wanted, &configurations[..]) {
            (Some(wanted), _) => {
                let choices = hpr_choices(&self.rocket);
                let index =
                    choose::pick(&choices, wanted, true, "motor configuration", "the design")?;
                Ok(configurations.get(index))
            }
            (None, [only]) => Ok(Some(only)),
            (None, _) => Ok(None),
        }
    }
}

/// Why `hpr sim` doesn't fly a `.ork` configuration as read, in a few words, or `None` if it
/// does; `read`, whether the rocket holds it.
fn not_flown(configuration: &ork::MotorConfiguration, read: bool) -> Option<String> {
    let Some(left_out) = &configuration.left_out else {
        return (!read).then(|| "not read".to_owned());
    };
    Some(
        match left_out.why {
            ork::NotFlown::NoCurve => {
                // A motor the bundled catalog lacks is fetched by the digest the file records.
                let unfetchable = configuration.motors.iter().any(|m| {
                    matches!(
                        m.curve,
                        ork::Curve::Unresolved {
                            why: ork::NoCurve::NotFound,
                            ..
                        }
                    ) && m.digest.is_none()
                        || matches!(m.curve, ork::Curve::Unresolved { why, .. } if why != ork::NoCurve::NotFound)
                });
                if unfetchable {
                    "a motor with no curve"
                } else {
                    "its motor's curve to fetch"
                }
            }
            ork::NotFlown::UnreadMotor => "a motor in a part HPR Sim doesn't read",
            ork::NotFlown::NoMotor => "no motor",
            ork::NotFlown::InactiveStage => "a stage switched off",
            ork::NotFlown::NoSize => "a motor of no stated size",
            ork::NotFlown::IgnitionNotFlown => "an ignition HPR Sim doesn't fly",
            ork::NotFlown::AirframeNotAsWritten => "the airframe not read as written",
            ork::NotFlown::SeparationNotFlown => "a separation HPR Sim doesn't fly",
            ork::NotFlown::AerodynamicTables => "a simulation on aerodynamic tables",
            _ => "not flown",
        }
        .to_owned(),
    )
}

/// Whether a motor of the user's own flies a configuration HPR Sim left out for this reason: it
/// does when the reason is the file's motor, and not when it is the airframe, a stage or a
/// separation.
fn motor_fixes(why: ork::NotFlown) -> bool {
    matches!(
        why,
        ork::NotFlown::NoMotor
            | ork::NotFlown::NoCurve
            | ork::NotFlown::NoSize
            | ork::NotFlown::IgnitionNotFlown
    )
}

/// `text` with its first letter in upper case, to start a sentence of a message after its first.
/// A text that opens with a name from the file (a motor's designation, a part's name) is left as
/// it is: only a first word of lower-case letters is the program's own.
fn capitalized(text: &str) -> String {
    let first_word = text.split([' ', ',', ':']).next().unwrap_or_default();
    if first_word.is_empty()
        || !first_word
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b == b'\'')
    {
        return text.to_owned();
    }
    let mut chars = text.chars();
    chars
        .next()
        .map(|first| first.to_uppercase().chain(chars).collect())
        .unwrap_or_default()
}

/// The refusal when no configuration was named and none can be taken as the one; `blocked`,
/// why no motor of the user's own flies the rocket either, if none does.
fn unchosen(choices: &[Choice<'_>], what: &str, blocked: Option<String>) -> Failure {
    if choices.is_empty() {
        match blocked {
            None => Failure::helped(
                format!("{what} has no motor configuration"),
                "give a motor with --motor",
            ),
            Some(why) => Failure::helped(
                format!("{what} has no motor configuration, nor can it fly with --motor: {why}"),
                "open the design in OpenRocket, give it a motor configuration, and save it",
            ),
        }
    } else {
        Failure::helped(
            format!(
                "{what} has {} configurations and names none the default",
                choices.len()
            ),
            format!(
                "say which with --config, by number or name: {}",
                choose::listed(choices, true)
            ),
        )
    }
}

/// A `.ork` file's configuration: `--config`, by number, name or id ([`choose::pick`]; an id's
/// case ignored, as OpenRocket's ids are UUIDs), or the file's default, or its only one; `None`
/// if it has none, or several, none of them the default, and none was named.
fn ork_configuration<'a>(
    motors: &'a ork::Motors,
    wanted: Option<&str>,
) -> Result<Option<&'a ork::MotorConfiguration>, Failure> {
    let configurations = &motors.configurations;
    match wanted {
        Some(wanted) => {
            let index = choose::pick(
                &ork_choices(motors),
                wanted,
                true,
                "motor configuration",
                "the file",
            )?;
            Ok(configurations.get(index))
        }
        None => Ok(
            match (motors.default_configuration(), &configurations[..]) {
                (Some(default), _) | (None, [default]) => Some(default),
                (None, _) => None,
            },
        ),
    }
}

/// Why a motor of the user's own can't fly a configuration that separates.
fn separation_text(staging: &ork::Staging) -> String {
    format!(
        "stage {} drops away at {:.3} s, a time set by the file's motors, so hpr sim \
         can't tell when it would with your motor",
        staging.after_stage.saturating_add(1),
        staging.time_s
    )
}

/// A `.ork` configuration's name for the output ([`choose::configuration_label`]).
fn ork_label(configuration: &ork::MotorConfiguration) -> String {
    choose::configuration_label(
        &configuration.name,
        configuration
            .motors
            .iter()
            .map(|m| (m.designation.as_str(), m.delay)),
    )
}

/// An HPR design's configuration's name for the output ([`choose::configuration_label`]).
fn hpr_label(configuration: &Configuration) -> String {
    choose::configuration_label(
        &configuration.name,
        configuration
            .motors
            .iter()
            .map(|m| (m.designation.as_str(), m.delay)),
    )
}

/// A `.ork` file's configurations to choose from, in the file's order.
fn ork_choices(motors: &ork::Motors) -> Vec<Choice<'_>> {
    motors
        .configurations
        .iter()
        .map(|c| Choice {
            id: &c.id,
            label: ork_label(c),
        })
        .collect()
}

/// An HPR design's configurations to choose from, in the design's order.
fn hpr_choices(rocket: &hpr_design::Rocket) -> Vec<Choice<'_>> {
    rocket
        .configurations
        .iter()
        .map(|c| Choice {
            id: &c.id,
            label: hpr_label(c),
        })
        .collect()
}

/// Every motor mount's component id, in the design's order.
fn mounts(rocket: &hpr_design::Rocket) -> Vec<String> {
    let mut mounts = Vec::new();
    walk(rocket, &mut |component| {
        if component.motor_mount.is_some() {
            mounts.push(component.id.clone());
        }
    });
    mounts
}

/// Every component's id and name.
fn component_names(rocket: &hpr_design::Rocket) -> Vec<(String, String)> {
    let mut names = Vec::new();
    walk(rocket, &mut |component| {
        names.push((component.id.clone(), component.name.clone()));
    });
    names
}

/// The flown configuration `id`'s one motor's mount and that mount's bore, m: `None` for a
/// configuration of several motors, or a mount with no bore.
fn flown_bore_m(rocket: &hpr_design::Rocket, id: &str) -> Option<(String, f64)> {
    let configuration = rocket.configurations.iter().find(|c| c.id == id)?;
    let [motor] = &configuration.motors[..] else {
        return None;
    };
    let layout = rocket.layout().ok()?;
    let (_, mount) = layout.find(&motor.mount)?;
    Some((motor.mount.clone(), 2.0 * mount.part.inner_radius_m()?))
}

/// Refuses `name` as ambiguous where it names a catalog motor by a common name another catalog
/// motor shares, and that other motor fits a mount of `bore_m` more closely
/// ([`Catalog::find_for_bore`], after [ADR-302][adr-302] §1) and flies there, by the design
/// checks' fit ([`checks::motor_fit_slack_m`]): Cesaroni's 38 mm `J360` in a 54 mm mount, where
/// `J360` is also the 54 mm `1016J360-15A`'s common name. The help offers only names that fly in
/// the bore and that this guard doesn't refuse in turn.
///
/// [adr-302]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0302-every-motor-by-name.md
fn bore_guard(name: &str, bore_m: f64, catalog: &Catalog) -> Result<(), Failure> {
    let bore_mm = bore_m * 1000.0;
    let fits = catalog.find_for_bore(name, bore_mm);
    // A motor flies in the bore when the design checks don't refuse it as wider than the mount.
    let flies = |motor: &&hpr::hpr_motor::CatalogMotor| {
        let diameter_m = motor.diameter_mm / 1000.0;
        diameter_m
            <= bore_m + checks::motor_fit_slack_m(diameter_m) + hpr_design::tree::LENGTH_TOLERANCE_M
    };
    // The name stands unless a motor it doesn't name alone, one that flies in this bore, is the
    // reason it is ambiguous.
    let named: Vec<_> = catalog.find(name).collect();
    let rival_flies = fits
        .iter()
        .filter(|motor| !named.iter().any(|kept| std::ptr::eq(*kept, **motor)))
        .any(&flies);
    if fits.len() < 2 || !rival_flies {
        return Ok(());
    }
    let name = crate::printable(name);
    let listed: Vec<String> = fits
        .iter()
        .map(|motor| format!("{} ({:.0} mm)", catalog.selector(motor), motor.diameter_mm))
        .collect();
    // The names to offer: each of those motors that flies in the bore and whose name this guard
    // doesn't refuse in turn, so the refusal never sends the user back to itself.
    let offered: Vec<String> = fits
        .iter()
        .filter(|motor| flies(motor))
        .map(|motor| catalog.selector(motor))
        .filter(|selector| catalog.find_for_bore(selector, bore_mm).len() < 2)
        .map(|selector| {
            let quoted = if selector.contains(' ') {
                format!("\"{selector}\"")
            } else {
                selector
            };
            format!("`--motor {}`", crate::printable(&quoted))
        })
        .collect();
    let give = if offered.is_empty() {
        "no catalog name picks one of them alone in this mount".to_owned()
    } else {
        format!("give {} for the closest fit", offered.join(" or "))
    };
    Err(Failure::helped(
        format!(
            "in a mount of {bore_mm:.1} mm bore, `{name}` matches several motors: {}",
            listed.join(", ")
        ),
        format!(
            "{give}; a narrower one of them, flown in an adapter, can be given only by its .eng or \
             .rse file, by its path"
        ),
    ))
}

/// The share of a mount's bore by which a motor narrower than it needs an adapter: more than the
/// 1.6% a 3.00 in (76.2 mm) bore leaves a 75 mm case, and less than the 17% between 24 and
/// 29 mm, the smallest step between the sizes 13, 18, 24, 29, 38, 54, 75 and 98 mm.
const ADAPTER_GAP_SHARE: f64 = 0.05;

/// A note that `motor`, narrower than `mount`'s `bore_m` by more than [`ADAPTER_GAP_SHARE`] of
/// it, flies centered with no adapter, whose mass is left out; `None` for a motor that fills its
/// mount.
fn adapter_note(
    rocket: &hpr_design::Rocket,
    motor: &Motor,
    mount: &str,
    bore_m: f64,
) -> Option<String> {
    let gap_m = bore_m - motor.diameter_m();
    (gap_m > ADAPTER_GAP_SHARE * bore_m).then(|| {
        let name = component_names(rocket)
            .into_iter()
            .find(|(id, _)| id == mount)
            .map_or_else(String::new, |(_, name)| name);
        format!(
            "the {} is {:.1} mm across, {:.1} mm narrower than the {:.1} mm bore of `{}`, and \
             flies centered there with no adapter. An adapter's mass isn't included: it would \
             move the apogee, up or down, and for an adapter aft of the center of gravity the \
             margin reads high without it",
            crate::printable(motor.designation()),
            motor.diameter_m() * 1000.0,
            gap_m * 1000.0,
            bore_m * 1000.0,
            choose::part_label(mount, &name)
        )
    })
}

/// For a design check's finding that the flown configuration's motor case runs forward past where
/// a real one would stop (past its mount's forward end, or into an engine block inside it), the
/// static margin at ignition as drawn and with the case that much further aft, as a clause to end
/// the finding's sentence; `None` for any other finding, or a design that can't be flown.
fn stopped_case_margin(
    rocket: &hpr_design::Rocket,
    configuration: &str,
    finding: &checks::Finding,
) -> Option<String> {
    let (checks::Finding::MotorPastMountTop {
        configuration: of,
        mount,
        excess_m,
    }
    | checks::Finding::MotorIntoBlock {
        configuration: of,
        mount,
        excess_m,
        ..
    }) = finding
    else {
        return None;
    };
    if of != configuration {
        return None;
    }
    let margin = |design: hpr_design::Rocket, unit: &str| {
        Rocket::from_design(design, configuration)
            .and_then(|rocket| rocket.margin(0.0, metrics::STATIC_MARGIN_MACH))
            .ok()
            .and_then(|margin| {
                let low_end = margin.low_end.map(|low| low.margin_cal);
                Some(crate::units::calibers_from(
                    low_end,
                    margin.margin_cal?,
                    unit,
                ))
            })
    };
    let mut moved = rocket.clone();
    let mut found = false;
    walk_mut(&mut moved, &mut |component| {
        if component.id == *mount
            && let Some(held) = &mut component.motor_mount
        {
            held.overhang_m += excess_m;
            found = true;
        }
    });
    if !found {
        return None;
    }
    let drawn = margin(rocket.clone(), " calibers")?;
    let stopped = margin(moved, "")?;
    Some(format!(
        ". At ignition the static margin is {} as drawn, and {} with the case {:.1} mm \
         further aft",
        drawn,
        stopped,
        excess_m * 1000.0
    ))
}

/// As [`walk`], able to change each component.
fn walk_mut(rocket: &mut hpr_design::Rocket, visit: &mut dyn FnMut(&mut hpr_design::Component)) {
    fn each(
        components: &mut [hpr_design::Component],
        visit: &mut dyn FnMut(&mut hpr_design::Component),
    ) {
        for component in components {
            visit(component);
            each(&mut component.children, visit);
        }
    }
    for stage in &mut rocket.stages {
        each(&mut stage.components, visit);
    }
}

/// Calls `visit` on every component, attached parts after their parent's.
fn walk(rocket: &hpr_design::Rocket, visit: &mut dyn FnMut(&hpr_design::Component)) {
    fn each(components: &[hpr_design::Component], visit: &mut dyn FnMut(&hpr_design::Component)) {
        for component in components {
            visit(component);
            each(&component.children, visit);
        }
    }
    for stage in &rocket.stages {
        each(&stage.components, visit);
    }
}

/// Owned copies of ids, for a message or a comparison.
fn owned<'a>(ids: impl Iterator<Item = &'a String>) -> Vec<String> {
    ids.cloned().collect()
}

fn list(items: &[String]) -> String {
    if items.is_empty() {
        "none".to_owned()
    } else {
        items.join(", ")
    }
}

/// A `--motor`: a `.eng` or `.rse` file by its extension, with the reader's warnings, or a
/// catalog name; a name the bundled catalog lacks is fetched from ThrustCurve.org, or with
/// `offline` taken from the cache alone ([`crate::motor_fetch`]).
fn motor(name: &str, offline: bool) -> Result<(Motor, SimMotorSource, Vec<InputWarning>), Failure> {
    // A file's motor refused: fix the file, or fly the catalog's curve of it.
    let refused = |error: hpr::Error| {
        Failure::library(
            format!("{name}: {error}"),
            "fix the file where the message says, or give --motor the motor's designation, \
             such as `--motor H128W`, to fly the catalog's curve",
        )
    };
    let Some(format) = MotorFile::of(name) else {
        return catalog_or_fetched(name, offline, crate::motors::catalog()?);
    };
    let bytes = crate::read_file(name)?;
    let text = String::from_utf8(bytes).map_err(|_| {
        Failure::helped(
            format!("{name}: not a text file in UTF-8"),
            "a .eng or .rse file is plain text: save it as UTF-8, or give --motor the \
                 motor's designation to fly the catalog's curve",
        )
    })?;
    let (motor, format, warnings) = match format {
        MotorFile::Eng => (
            Motor::from_eng(&text).map_err(refused)?,
            FileFormat::Eng,
            eng::parse(&text).map(|parsed| parsed.warnings),
        ),
        MotorFile::Rse => (
            Motor::from_rse(&text).map_err(refused)?,
            FileFormat::Rse,
            rse::parse(&text).map(|parsed| parsed.warnings),
        ),
    };
    let file = file_name(name);
    let warnings = warnings
        .unwrap_or_default()
        .iter()
        .map(|warning| motor_warning(&file, warning))
        .collect();
    Ok((motor, SimMotorSource::File { file, format }, warnings))
}

/// A `--motor` name that isn't a file: the motor `catalog` has for it, with the warning when its
/// default file fails its 1% check (decision record ADR-298 §6), or one fetched from
/// ThrustCurve.org when the catalog lacks it. A name that is a catalog motor's with a delay after
/// it (`G12-5`) is refused, not fetched: ThrustCurve.org's search drops the delay and answers with
/// the motor, which would then fly with no charge (ADR-464).
pub(crate) fn catalog_or_fetched(
    name: &str,
    offline: bool,
    catalog: &Catalog,
) -> Result<(Motor, SimMotorSource, Vec<InputWarning>), Failure> {
    match Motor::from_catalog_in(catalog, name) {
        Ok(motor) => {
            // `from_catalog_in` flies the one motor `find` gives, with its default curve.
            let found = catalog.find(name).collect::<Vec<_>>();
            let (Some(entry), [_]) = (found.first(), &found[..]) else {
                return Err(Failure::library(
                    format!("{name}: flown, but the catalog doesn't find it alone"),
                    crate::BUG_HELP,
                ));
            };
            let Some(curve) = entry.default_curve() else {
                return Err(Failure::library(
                    format!("{name}: flown, but the catalog has no curve of it"),
                    crate::BUG_HELP,
                ));
            };
            Ok((
                motor,
                SimMotorSource::Catalog {
                    as_of: catalog.snapshot.captured.clone(),
                    motor_id: entry.motor_id.clone(),
                    simfile_id: curve.simfile_id.clone(),
                },
                crate::motors::check_warnings(entry, curve),
            ))
        }
        Err(error @ hpr::Error::NoCurve(_)) => Err(Failure::helped(
            format!("{name}: {error}"),
            "give a .eng or .rse file of it by its path",
        )),
        Err(hpr::Error::NoSuchMotor(_)) => {
            let (motor, fetched, warnings) =
                crate::motor_fetch::fetch(&Wanted::named(name), offline, "hpr sim")?;
            Ok((
                motor,
                SimMotorSource::ThrustCurve(Box::new(fetched)),
                warnings,
            ))
        }
        // The error names the motor itself, so no `{name}: ` goes before it: one colon to a
        // sentence (ADR-390).
        Err(error @ (hpr::Error::AmbiguousMotor { .. } | hpr::Error::DelayInName { .. })) => {
            let candidates = match &error {
                hpr::Error::AmbiguousMotor { candidates, .. }
                | hpr::Error::DelayInName { candidates, .. } => &candidates[..],
                _ => &[],
            };
            // `A8-3` is ambiguous and may hold a delay; `C-6`, a C6, holds none.
            let less = catalog.find_less_delay(name);
            let delay = less.as_ref().map(|(_, delay)| *delay);
            let mut help = vec![crate::printable(&names_to_give(candidates, delay))];
            // The command it gives fires a charge, which a plugged motor hasn't got.
            if let Some((motors, delay)) = &less
                && delay.parse::<u8>().is_ok()
                && !motors.iter().any(|motor| motor.is_listed_with(delay))
            {
                let them = if motors.len() == 1 {
                    "it"
                } else {
                    "any of them"
                };
                help.push(format!(
                    "the catalog lists no {delay} s delay for {them}: check the motor you have, as \
                     `hpr sim` fires a charge after any delay you give"
                ));
            }
            Err(Failure::Helped {
                message: crate::printable(&error.to_string()),
                help,
            })
        }
        // The bundled catalog's curves are each read by its tests.
        Err(error) => Err(Failure::library(
            format!("{name}: {error}"),
            crate::BUG_HELP,
        )),
    }
}

/// What to type for a `--motor` name that is refused with `candidates`, each a name that finds one
/// motor alone (ADR-302). A name that holds a `delay` (`G12-5`, `A8-3`) is answered with the delay
/// apart, as no name sets it (ADR-464).
fn names_to_give(candidates: &[String], delay: Option<&str>) -> String {
    let first = candidates.first().map(String::as_str).unwrap_or_default();
    let quoted = if first.contains(' ') {
        format!("\"{first}\"")
    } else {
        first.to_owned()
    };
    let one_of = "give --motor one of those names, each of which names one motor alone";
    let alone = candidates.len() == 1;
    match delay {
        None => format!("{one_of}, such as `--motor {quoted}`"),
        // `S`, `M` and `L` say no seconds.
        Some(delay) if delay_arg(delay).is_err() && alone => {
            format!("give `--motor {quoted}`, and its delay in seconds with --delay")
        }
        Some(delay) if delay_arg(delay).is_err() => {
            format!("{one_of}, such as `--motor {quoted}`, and its delay in seconds with --delay")
        }
        Some(delay) if alone => {
            format!("give the delay apart, `--motor {quoted} --delay {delay}`")
        }
        Some(delay) => {
            format!("{one_of}, and the delay apart, such as `--motor {quoted} --delay {delay}`")
        }
    }
}

fn motor_warning(file: &str, warning: &ParseWarning) -> InputWarning {
    InputWarning {
        at: format!("{file}, line {}", warning.line),
        kind: match warning.kind {
            ReadWarning::Skipped => WarningKind::Skipped,
            ReadWarning::Dropped => WarningKind::Dropped,
            _ => WarningKind::Unusual,
        },
        message: warning.message.clone(),
    }
}

pub(crate) fn ork_warning(warning: &ork::Warning) -> InputWarning {
    InputWarning {
        at: warning.at.clone(),
        kind: match warning.kind {
            ork::WarningKind::Skipped => WarningKind::Skipped,
            ork::WarningKind::Dropped => WarningKind::Dropped,
            _ => WarningKind::Unusual,
        },
        message: warning.message.clone(),
    }
}

/// An export's format, from its path's extension.
fn export_format(path: &str) -> Result<ExportFormat, Failure> {
    let extension = Path::new(path)
        .extension()
        .and_then(|extension| extension.to_str())
        .map(str::to_ascii_lowercase);
    match extension.as_deref() {
        Some("csv") => Ok(ExportFormat::Csv),
        Some("json") => Ok(ExportFormat::Json),
        Some("parquet") => Ok(ExportFormat::Parquet),
        Some("geojson") => Ok(ExportFormat::Geojson),
        Some("kml") => Ok(ExportFormat::Kml),
        _ => Err(Failure::helped(
            format!("{path}: --export writes .csv, .json, .parquet, .geojson or .kml"),
            format!(
                "name the file for its format, such as `--export {}`",
                crate::printable(&with_extension(
                    path,
                    closest_extension(path, &["csv", "json", "parquet", "geojson", "kml"])
                        .unwrap_or("csv")
                ))
            ),
        )),
    }
}

/// A caveat for a peak the fall from apogee set before the first recovery device opened
/// (`first_opened_s`, `None` if none did): not a prediction.
pub(crate) fn in_fall(peak: &Peak, first_opened_s: Option<f64>) -> &'static str {
    if peak.after_apogee && first_opened_s.is_none_or(|opened_s| peak.time_s < opened_s) {
        ", in the fall: not a prediction"
    } else {
        ""
    }
}

/// What a JSON recording carries beside its rows, as a CSV's sidecar does ([`ExportMeta`]): the
/// design and configuration flown, the bundled catalog's as-of date and how far to trust it.
#[derive(serde::Serialize)]
struct About {
    design: String,
    configuration: String,
    catalog_as_of: String,
    kind: crate::trust::Kind,
    trust: String,
}

impl About {
    /// The fields as text in the struct's order, for a Parquet file's key-value metadata, `kind`
    /// as JSON names it.
    fn pairs(&self) -> [(&'static str, String); 5] {
        // A `Kind` serializes to its snake-case name, a JSON string, so the text is never empty.
        let kind = serde_json::to_value(self.kind)
            .ok()
            .and_then(|kind| kind.as_str().map(str::to_owned))
            .unwrap_or_default();
        [
            ("design", self.design.clone()),
            ("configuration", self.configuration.clone()),
            ("catalog_as_of", self.catalog_as_of.clone()),
            ("kind", kind),
            ("trust", self.trust.clone()),
        ]
    }
}

/// A recording file's contents in `format`; `name` titles a KML file, and `about` is what a JSON
/// one carries beside its rows, a GeoJSON one beside its features and a Parquet one in its
/// footer's key-value metadata; a KML one has the catalog's date and the trust note as its
/// description. Unless a recovery device opened (`braked`), the maps draw no landing point: where
/// the rocket came down is not a prediction, and a pin on a map reads as one.
/// Nor do they draw a separated part's, which is rough whatever opened (ADR-159).
fn contents(
    format: ExportFormat,
    recorder: &Recorder,
    environment: &Environment,
    summary: &FlightSummary,
    (name, about): (&str, &About),
    braked: bool,
) -> Result<Vec<u8>, hpr_sim::SimError> {
    // A separated part's landing is never pinned: it flies as a point with only its devices'
    // drag, tumbling from the split, so where it lands is rough (ADR-159).
    let pinned = FlightSummary {
        body_landings: Vec::new(),
        ..summary.clone()
    };
    let unpinned = FlightSummary {
        landing: None,
        ..pinned.clone()
    };
    let summary = if braked { &pinned } else { &unpinned };
    Ok(match format {
        ExportFormat::Csv => export::csv(recorder)?.into_bytes(),
        ExportFormat::Json => export::json_with(recorder, about)?.into_bytes(),
        ExportFormat::Parquet => {
            let pairs = about.pairs();
            let pairs: Vec<(&str, &str)> = pairs.iter().map(|(k, v)| (*k, v.as_str())).collect();
            export::parquet_with(recorder, &pairs)?
        }
        ExportFormat::Geojson => {
            export::geojson_with(&export::track(recorder, environment.sim())?, summary, about)?
                .into_bytes()
        }
        ExportFormat::Kml => export::kml_with(
            &export::track(recorder, environment.sim())?,
            summary,
            name,
            &format!(
                "Motor catalog as of {}. {}",
                about.catalog_as_of, about.trust
            ),
        )?
        .into_bytes(),
    })
}

/// A time to the millisecond, s. One worked out from an ejection charge is the delay less the tail of
/// the motor's burn, which has as many digits as the thrust curve gives it.
fn to_ms(time_s: f64) -> f64 {
    (time_s * 1e3).round() / 1e3
}

/// When a motor lights, in words.
fn ignition(ignition: &Ignition, names: &[(String, String)]) -> String {
    match ignition {
        Ignition::Launch => "at launch".to_owned(),
        Ignition::Time { time_s } => format!("{time_s} s after launch"),
        Ignition::Burnout { mount, delay_s } => {
            // The mount by its name, as the file writes it, or its id where it has none.
            let mount = names
                .iter()
                .find(|(id, name)| id == mount && !name.trim().is_empty())
                .map_or(mount, |(_, name)| name);
            format!(
                "{} s after the motor in `{mount}` burns out",
                to_ms(*delay_s)
            )
        }
        Ignition::Separation { delay_s } => {
            format!("{} s after its stage separates", to_ms(*delay_s))
        }
        Ignition::Never => "never".to_owned(),
        other => format!("{other:?}"),
    }
}

/// The library's summary, field for field, each peak marked if it came after apogee.
fn summary(summary: &FlightSummary) -> Summary {
    let apogee_s = summary.apogee.map(|apogee| apogee.time_s);
    let mark = |p: metrics::Peak| peak(p, apogee_s);
    let least = |least: metrics::LeastMargin| least_margin(least, apogee_s);
    Summary {
        termination: match summary.termination {
            hpr_sim::Termination::GroundHit => Termination::GroundHit,
            hpr_sim::Termination::NoLiftoff => Termination::NoLiftoff,
            hpr_sim::Termination::StalledOnRail => Termination::StalledOnRail,
            hpr_sim::Termination::TimeCap => Termination::TimeCap,
            hpr_sim::Termination::StepLimit => Termination::StepLimit,
            hpr_sim::Termination::Separated => Termination::Separated,
            _ => Termination::Other,
        },
        launch_height_m: summary.launch_height_m,
        rail_exit_speed_m_s: summary.rail_exit_speed_m_s.map(mark),
        tip_off_speed_m_s: summary.tip_off_speed_m_s.map(mark),
        apogee: summary.apogee.map(|apogee| Apogee {
            time_s: apogee.time_s,
            height_above_ground_m: apogee.height_above_ground_m,
            gain_m: apogee.gain_m,
        }),
        max_speed_m_s: summary.max_speed_m_s.map(mark),
        max_mach: summary.max_mach.map(mark),
        max_dynamic_pressure_pa: summary.max_dynamic_pressure_pa.map(mark),
        max_acceleration_m_s2: summary.max_acceleration_m_s2.map(mark),
        max_descent_acceleration_m_s2: summary.max_descent_acceleration_m_s2.map(mark),
        body_max_descent_acceleration_m_s2: summary
            .body_max_descent_acceleration_m_s2
            .iter()
            .map(|peak| BodyPeak {
                body: peak.body,
                value: peak.value,
                time_s: peak.time_s,
                height_above_ground_m: peak.height_above_ground_m,
            })
            .collect(),
        max_deployment_airspeed_m_s: summary.max_deployment_airspeed_m_s.map(mark),
        min_static_margin_cal: summary.min_static_margin_cal.map(least),
        min_flight_margin_cal: summary.min_flight_margin_cal.map(least),
        min_powered_static_margin_cal: summary.min_powered_static_margin_cal.map(least),
        min_powered_flight_margin_cal: summary.min_powered_flight_margin_cal.map(least),
        max_powered_moment_slope_per_rad: summary.max_powered_moment_slope_per_rad.map(mark),
        pad_stability: summary.pad_stability.as_ref().map(stability),
        rail_exit_stability: summary.rail_exit_stability.as_ref().map(stability),
        max_angle_of_attack_rad: summary.max_angle_of_attack_rad.map(mark),
        max_angle_of_attack_off_rail_rad: summary.max_angle_of_attack_off_rail_rad.map(mark),
        min_sustainer_static_margin_cal: summary.min_sustainer_static_margin_cal.map(least),
        min_sustainer_flight_margin_cal: summary.min_sustainer_flight_margin_cal.map(least),
        max_sustainer_moment_slope_per_rad: summary.max_sustainer_moment_slope_per_rad.map(mark),
        late_ignitions: summary
            .late_ignitions
            .iter()
            .map(|late| LateIgnition {
                motor: late.motor,
                time_s: late.time_s,
                after_apogee_s: late.after_apogee_s,
            })
            .collect(),
        max_height_after_late_ignition_m: summary.max_height_after_late_ignition_m.map(mark),
        landing: summary.landing.as_ref().map(landing),
        body_landings: summary.body_landings.iter().map(landing).collect(),
    }
}

/// The library's stability at one instant, field for field.
fn stability(stability: &metrics::Stability) -> Stability {
    Stability {
        time_s: stability.time_s,
        height_above_ground_m: stability.height_above_ground_m,
        dynamic_pressure_pa: stability.dynamic_pressure_pa,
        cg_station_m: stability.cg_station_m,
        reference_diameter_m: stability.reference_diameter_m,
        static_margin: margin(&stability.static_margin),
        flight_margin: margin(&stability.flight_margin),
    }
}

/// The design's reference diameter and how it was chosen (#1249), and where its center of
/// gravity comes from (#1354), as `hpr sim` and `hpr mc` give them.
///
/// # Errors
///
/// A design whose layout can't be made, which the flight would have refused already.
pub(crate) fn reference_and_cg(rocket: &Rocket) -> Result<(SimReference, CgSource), Failure> {
    let design = rocket.design();
    let layout = |design: &hpr_design::Rocket| {
        design
            .layout()
            .map_err(|error| Failure::library(format!("the design: {error}"), crate::BUG_HELP))
    };
    let diameter_m = layout(design)?.reference_diameter_m;
    let kind = match design.reference_diameter {
        ReferenceDiameter::NoseBase {} => ReferenceKind::NoseBase,
        ReferenceDiameter::Maximum {} => ReferenceKind::WidestBody,
        // A kind added later is compared with the widest body and named where it differs.
        _ => ReferenceKind::Custom,
    };
    let widest_body_diameter_m = if kind == ReferenceKind::WidestBody {
        diameter_m
    } else {
        // A design the flight lays out may still have no widest body to lay out with, as when no
        // top-level body part has a radius. With no widest body there is none to compare the
        // caliber with, so it takes the flight's own and the text names nothing.
        let mut widest = design.clone();
        widest.reference_diameter = ReferenceDiameter::Maximum {};
        widest
            .layout()
            .map_or(diameter_m, |layout| layout.reference_diameter_m)
    };
    let name = |stage: &hpr_design::Stage| {
        if stage.name.trim().is_empty() {
            stage.id.clone()
        } else {
            stage.name.clone()
        }
    };
    let (stated, drawn): (Vec<_>, Vec<_>) = design
        .stages
        .iter()
        .partition(|stage| stage.overrides.cg_aft_m.is_some());
    // Every part of a drawn stage, nested, that states its own center of gravity.
    fn stating(components: &[hpr_design::Component]) -> usize {
        components
            .iter()
            .map(|component| {
                usize::from(component.overrides.cg_aft_m.is_some()) + stating(&component.children)
            })
            .sum()
    }
    Ok((
        SimReference {
            kind,
            diameter_m,
            widest_body_diameter_m,
        },
        CgSource {
            stated: stated.iter().map(|stage| name(stage)).collect(),
            parts_stated: drawn.iter().map(|stage| stating(&stage.components)).sum(),
            drawn: drawn.iter().map(|stage| name(stage)).collect(),
        },
    ))
}

/// The flight's envelope flags, each peak marked as [`summary`] marks them.
pub(crate) fn flags(summary: &FlightSummary) -> Vec<SimFlag> {
    let apogee_s = summary.apogee.map(|apogee| apogee.time_s);
    summary
        .envelope_flags()
        .iter()
        .map(|flag| SimFlag {
            flag: flag_kind(flag),
            low_end: match flag {
                EnvelopeFlag::UnstableUnderPower { low_end, .. } => low_end.map(least_low_end),
                _ => None,
            },
            peak: peak(flag.peak(), apogee_s),
            message: flag.message(),
        })
        .collect()
}

/// The warnings that `named`, the flight a comparison or a fit is against, is unstable while a motor
/// burns, so its apogee is not a prediction. `hpr sim` raises the same as a flag.
pub(crate) fn unstable_warnings(
    flags: &[EnvelopeFlag],
    named: &str,
) -> impl Iterator<Item = InputWarning> {
    flags
        .iter()
        .filter(|flag| flag.is_unstable())
        .map(move |flag| InputWarning {
            at: named.to_owned(),
            kind: WarningKind::Unusual,
            message: flag.message(),
        })
}

/// The known drag issues the flight meets, each peak marked as [`summary`] marks them.
pub(crate) fn issues(flight: &Flight) -> Vec<SimIssue> {
    let apogee_s = flight.summary().apogee.map(|apogee| apogee.time_s);
    issue_documents(flight.issue_warnings(), apogee_s)
}

/// `warnings` as the output holds them, each peak marked by whether it came after `apogee_s`:
/// the one mapping `hpr sim`, `hpr fit` and `hpr compare` share.
pub(crate) fn issue_documents(
    warnings: &[hpr_sim::IssueWarning],
    apogee_s: Option<f64>,
) -> Vec<SimIssue> {
    warnings
        .iter()
        .map(|warning| issue_document(warning, apogee_s))
        .collect()
}

/// One of [`issue_documents`]'.
pub(crate) fn issue_document(warning: &hpr_sim::IssueWarning, apogee_s: Option<f64>) -> SimIssue {
    SimIssue {
        issue: warning.number(),
        kind: IssueKind::from(warning.issue.kind()),
        url: warning.issue.url(),
        max_mach: peak(warning.max_mach, apogee_s),
        parts: warning.parts.clone(),
        message: warning.message(),
    }
}

/// The output's name for a flag.
pub(crate) fn flag_kind(flag: &EnvelopeFlag) -> FlagKind {
    match flag {
        EnvelopeFlag::UnstableUnderPower { .. } => FlagKind::UnstableUnderPower,
        EnvelopeFlag::UnstableWithoutMargin { .. } => FlagKind::UnstableWithoutMargin,
        EnvelopeFlag::BeyondValidatedRange { .. } => FlagKind::BeyondValidatedRange,
        EnvelopeFlag::HighAngleOfAttack { .. } => FlagKind::HighAngleOfAttack,
        EnvelopeFlag::OutsideCoreBand { .. } => FlagKind::OutsideCoreBand,
        EnvelopeFlag::BeyondEnvelope { .. } => FlagKind::BeyondEnvelope,
    }
}

pub(crate) fn peak(peak: metrics::Peak, apogee_s: Option<f64>) -> Peak {
    Peak {
        value: peak.value,
        time_s: peak.time_s,
        height_above_ground_m: peak.height_above_ground_m,
        after_apogee: apogee_s.is_some_and(|apogee| peak.time_s > apogee),
    }
}

/// The library's least low end, field for field.
fn least_low_end(low: metrics::LeastLowEnd) -> LeastLowEnd {
    LeastLowEnd {
        value: low.value,
        time_s: low.time_s,
        height_above_ground_m: low.height_above_ground_m,
    }
}

/// The library's least margin with its low end, field for field.
fn least_margin(least: metrics::LeastMargin, apogee_s: Option<f64>) -> LeastMargin {
    LeastMargin {
        low_end: least.low_end.map(least_low_end),
        value: least.value,
        time_s: least.time_s,
        height_above_ground_m: least.height_above_ground_m,
        after_apogee: apogee_s.is_some_and(|apogee| least.time_s > apogee),
    }
}

fn margin(margin: &metrics::Margin) -> Margin {
    Margin {
        mach: margin.mach,
        angle_of_attack_rad: margin.angle_of_attack_rad,
        roll_rad: margin.roll_rad,
        low_end: margin.low_end.map(|low| LowEnd {
            roll_rad: low.roll_rad,
            normal_force_slope_per_rad: low.normal_force_slope_per_rad,
            pitch_moment_slope_per_rad: low.pitch_moment_slope_per_rad,
            cp_station_m: low.cp_station_m,
            margin_cal: low.margin_cal,
        }),
        normal_force_slope_per_rad: margin.normal_force_slope_per_rad,
        slope_magnitude_sum_per_rad: margin.slope_magnitude_sum_per_rad,
        pitch_moment_slope_per_rad: margin.pitch_moment_slope_per_rad,
        cp_station_m: margin.cp_station_m,
        margin_cal: margin.margin_cal,
    }
}

fn landing(landing: &metrics::Landing) -> Landing {
    Landing {
        body: landing.body,
        time_s: landing.time_s,
        latitude_deg: landing.latitude_deg,
        longitude_deg: landing.longitude_deg,
        east_m: landing.east_m,
        north_m: landing.north_m,
        distance_m: landing.distance_m,
        ground_hit_speed_m_s: landing.ground_hit_speed_m_s,
        descent_rate_m_s: landing.descent_rate_m_s,
    }
}

/// The flight's events, in order: the stack's, then, when the stack came apart with nothing left
/// to burn ([`hpr_sim::Termination::Separated`]), those of the part that keeps the nose, part 0,
/// which flies on as a point: its devices, its apogee and its landing.
fn events(result: &hpr_sim::FlightResult) -> Vec<SimEvent> {
    let mut events: Vec<SimEvent> = result.events.iter().map(event).collect();
    if result.termination == hpr_sim::Termination::Separated {
        let nose = result.bodies.iter().filter(|body| body.body == 0);
        events.extend(nose.flat_map(|body| &body.events).map(|event| {
            let velocity = event.sample.cg_velocity_enu_m_s;
            sim_event(
                event.kind,
                [
                    event.sample.time_s,
                    event.sample.height_above_ground_m,
                    velocity.length(),
                    velocity.z,
                    event.sample.airspeed_m_s,
                ],
            )
        }));
    }
    events
}

fn event(event: &hpr_sim::FlightEvent) -> SimEvent {
    let velocity = event.sample.cg_velocity_enu_m_s;
    sim_event(
        event.kind,
        [
            event.sample.time_s,
            event.sample.height_above_ground_m,
            velocity.length(),
            velocity.z,
            event.sample.airspeed_m_s,
        ],
    )
}

/// An event of `kind` at a time, s, a height above the site, m, a speed over the ground, m/s,
/// a vertical velocity, m/s, up, and an airspeed, m/s.
fn sim_event(
    kind: hpr_sim::EventKind,
    [
        time_s,
        height_above_ground_m,
        speed_m_s,
        vertical_velocity_m_s,
        airspeed_m_s,
    ]: [f64; 5],
) -> SimEvent {
    use hpr_sim::EventKind as Kind;
    let (kind, index) = match kind {
        Kind::Liftoff => (EventKind::Liftoff, None),
        Kind::RailExit => (EventKind::RailExit, None),
        Kind::Burnout => (EventKind::Burnout, None),
        Kind::Apogee => (EventKind::Apogee, None),
        Kind::GroundHit => (EventKind::GroundHit, None),
        Kind::Separation => (EventKind::Separation, None),
        Kind::Trigger(i) => (EventKind::Trigger, Some(i)),
        Kind::Deployment(i) => (EventKind::Deployment, Some(i)),
        Kind::Release(i) => (EventKind::Release, Some(i)),
        Kind::Ejection(i) => (EventKind::Ejection, Some(i)),
        Kind::Shift(i) => (EventKind::Shift, Some(i)),
        Kind::MassRelease(i) => (EventKind::MassRelease, Some(i)),
        Kind::User(i) => (EventKind::User, Some(i)),
        Kind::Ignition(i) => (EventKind::Ignition, Some(i)),
        _ => (EventKind::Other, None),
    };
    SimEvent {
        kind,
        index,
        time_s,
        height_above_ground_m,
        speed_m_s,
        vertical_velocity_m_s,
        airspeed_m_s,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each configuration of a file is looked up among those that fly, not searched for: a file of
    /// 636 kB with 83,000 that fly took 41 s to read. Eight times the time at a quarter of them is
    /// allowed, where the square takes sixteen, and one second more, for a busy machine.
    #[test]
    #[allow(
        clippy::disallowed_types,
        reason = "the clock times this alone, and nothing it reads reaches a result"
    )]
    fn many_configurations_that_fly_are_listed_in_linear_time() {
        const FLYING: usize = 80_000;
        let file = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../validation/fixtures/ork/loft-demo/demo-multi-config.ork"
        );
        let design = ork::design(&ork::read(&std::fs::read(file).unwrap()).unwrap().value).value;
        let least_s = |n: usize| {
            let mut design = design.clone();
            let flown = design.rocket.configurations[0].clone();
            let mut listed = design.motors.configurations[0].clone();
            listed.left_out = None;
            let id = |i: usize| format!("{i:0>200}");
            design.rocket.configurations = (0..n)
                .map(|i| Configuration {
                    id: id(i),
                    ..flown.clone()
                })
                .collect();
            // One more in the file than flies.
            design.motors.configurations = (0..=n)
                .map(|i| {
                    let mut configuration = listed.clone();
                    configuration.id = id(i);
                    configuration
                })
                .collect();
            let read = Read::of(DesignFormat::Ork, design, None, Vec::new(), Vec::new());
            (0..3)
                .map(|_| {
                    let start = std::time::Instant::now();
                    let listed = read.configurations();
                    let elapsed_s = start.elapsed().as_secs_f64();
                    assert_eq!(listed.len(), n + 1);
                    assert!(listed[..n].iter().all(|configuration| configuration.flies));
                    assert!(!listed[n].flies, "the one the rocket doesn't hold");
                    elapsed_s
                })
                .fold(f64::INFINITY, f64::min)
        };
        let (quarter_s, whole_s) = (least_s(FLYING / 4), least_s(FLYING));
        assert!(
            whole_s < 8.0 * quarter_s + 1.0,
            "{whole_s:.2} s at {FLYING}, {quarter_s:.2} s at a quarter of it"
        );
    }

    /// [`PROFILE_DISTANCE_WARNING_M`]'s margin (#1222): the farthest a 0.25° grid's nearest
    /// point lies from a site, half a cell's diagonal, is widest at the equator, 19.6 km along
    /// WGS 84, about a fifth of the threshold.
    #[test]
    fn a_grids_nearest_point_lies_well_inside_the_profile_distance() {
        use hpr::hpr_core::geodesy::{Ellipsoid, Geodetic};
        let snap_m = Ellipsoid::WGS84
            .geodesic_inverse(
                Geodetic::from_degrees(0.0, 0.0, 0.0).unwrap(),
                Geodetic::from_degrees(0.125, 0.125, 0.0).unwrap(),
            )
            .unwrap()
            .distance_m;
        assert!((snap_m - 19_613.0).abs() < 1.0, "{snap_m}");
        assert!(snap_m * 5.0 < PROFILE_DISTANCE_WARNING_M, "{snap_m}");
        // Farther from the equator a degree of longitude is shorter, so the snap is too.
        let north = Ellipsoid::WGS84
            .geodesic_inverse(
                Geodetic::from_degrees(45.0, 0.0, 0.0).unwrap(),
                Geodetic::from_degrees(45.125, 0.125, 0.0).unwrap(),
            )
            .unwrap()
            .distance_m;
        assert!(north < snap_m, "{north} {snap_m}");
    }

    /// In a cluster the last motor to burn out isn't always the last whose burn ends, where a
    /// delay's clock starts: AeroTech's L400W ends its burn at 12.29 s and its curve at 15.94 s
    /// (#1813). The coast runs from the last burnout, and the delay from the last burn's end.
    #[test]
    fn a_clusters_delay_runs_from_the_last_burn_to_end_not_the_last_burnouts() {
        let motor = |motor, burn_end_s: f64, burnout_s| metrics::OptimumDelay {
            motor,
            burnout_s,
            burn_end_s,
            apogee_s: 30.0,
            apogee_height_above_ground_m: 3_000.0,
            delay_s: 30.0 - burn_end_s,
        };
        let (long_tail, other) = (motor(0, 12.25, 16.0), motor(1, 14.0, 14.5));
        for cluster in [[long_tail, other], [other, long_tail]] {
            assert_eq!(last_burn(&cluster), Some((long_tail, 16.0)));
        }
        assert_eq!(last_burn(&[other]), Some((other, 16.0)));
        assert_eq!(last_burn(&[]), None);
    }

    /// The held flight is flown once where the last burnout is known beforehand, a motor lit at
    /// launch (#1343), and the band's two speeds are, to the bit, those of flying it twice: once
    /// for the burnout, once watched at the band's times. A guess that is wrong at either end of
    /// the band, or no guess, still flies it twice.
    #[test]
    fn the_held_flight_is_flown_once_and_gives_the_speeds_of_flying_it_twice() {
        use clap::Parser;
        let design = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../validation/fixtures/ork/guides/level-1.ork"
        );
        let cli = crate::Cli::parse_from(["hpr", "sim", design]);
        let crate::Command::Sim(args) = cli.command else {
            unreachable!("a sim command line")
        };
        let setup = Setup::read(&args.flight).expect("the guide's design reads");
        let simulation = setup
            .builder(&args.flight)
            .simulation()
            .expect("the guide's design flies");
        let expected = expected_last_burn(&simulation).expect("a motor lit at launch");
        assert!(expected.end_s < expected.burnout_s, "{expected:?}");
        let bits = |speeds: [Option<Moving>; 2]| {
            speeds.map(|at| at.map(|at| [at.vertical_m_s, at.airspeed_m_s].map(f64::to_bits)))
        };
        for delay_s in [2.0, 7.0, 14.0] {
            let tolerance_s = delay_tolerance_s(delay_s);
            let band = Some((delay_s, tolerance_s));
            let once = fly_held(&simulation, band).expect("an apogee");
            assert_eq!(once.flights, 1, "{delay_s} s");
            assert_eq!(Burn::of(&once.last), expected);
            assert!(
                once.speeds_m_s.iter().all(Option::is_some),
                "{delay_s} s: both ends of the band are flown: {:?}",
                once.speeds_m_s
            );
            // No guess; a guess a quarter second late; one wrong at the short end alone; one
            // wrong at the long end alone: each flies it twice, to the same speeds.
            let [short_s, long_s] = band_times_s(expected, delay_s, tolerance_s);
            let late = Burn {
                end_s: expected.end_s + 0.25,
                burnout_s: expected.burnout_s + 0.25,
            };
            for watch_s in [
                None,
                Some(band_times_s(late, delay_s, tolerance_s)),
                Some([short_s + 0.25, long_s]),
                Some([short_s, long_s + 0.25]),
            ] {
                let twice = fly_held_watching(&simulation, band, watch_s).expect("an apogee");
                assert_eq!(twice.flights, 2, "{delay_s} s, {watch_s:?}");
                assert_eq!(bits(twice.speeds_m_s), bits(once.speeds_m_s), "{delay_s} s");
                assert_eq!(twice.last, once.last);
            }
        }
        // With no band asked for, one flight and no speeds, whatever is watched.
        for watch_s in [None, Some([1.0, 2.0])] {
            let coast = fly_held_watching(&simulation, None, watch_s).expect("an apogee");
            assert_eq!((coast.flights, coast.speeds_m_s), (1, [None, None]));
        }
    }

    /// NFPA 1125's delay tolerance: 1.5 s up to a 7.5 s delay, 20% of it from there, and never
    /// more than 3 s, reached at 15 s. A band too narrow would flatter the delay, so each regime
    /// and both corners are pinned.
    #[test]
    fn a_delays_tolerance_is_nfpa_1125s() {
        for (delay_s, tolerance_s) in [
            (1.0, 1.5),
            (6.0, 1.5),
            (7.5, 1.5),
            (10.0, 2.0),
            (14.0, 2.8),
            (15.0, 3.0),
            (20.0, 3.0),
        ] {
            assert!(
                (delay_tolerance_s(delay_s) - tolerance_s).abs() < 1e-12,
                "{delay_s} s: {}",
                delay_tolerance_s(delay_s)
            );
        }
    }

    /// A computed number, seven significant digits or more, is rounded to four, or to a whole
    /// number past 1000; a number typed by hand, an id's digits and a range's ends are left.
    #[test]
    fn long_numbers_in_library_words_are_rounded() {
        for (text, expected) in [
            (
                "Mach 5.835028905481599 is outside the normal force's range [0, 5)",
                "Mach 5.835 is outside the normal force's range [0, 5)",
            ),
            (
                "geodetic latitude (rad) is outside its domain: 1.6580627893946132",
                "geodetic latitude (rad) is outside its domain: 1.658",
            ),
            ("t = 0.000123456789 s", "t = 0.0001235 s"),
            ("at 123456.7890123 m", "at 123457 m"),
            (
                "the step fell to 1.234567891e-12 s",
                "the step fell to 1.235e-12 s",
            ),
            (
                "the step fell to 1e-12 s at t = 3.25 s",
                "the step fell to 1e-12 s at t = 3.25 s",
            ),
            ("-2.718281828459045 below", "-2.718 below"),
            ("part ab1234567890: 12 m.", "part ab1234567890: 12 m."),
            ("count 1234567 runs", "count 1234567 runs"),
            ("ends at 5.", "ends at 5."),
            ("zero 0.0000000 here", "zero 0.0000000 here"),
            ("tiny 0.00000000001234567 m", "tiny 0.00000000001235 m"),
        ] {
            assert_eq!(rounded(text), expected, "{text}");
        }
        // Past f64's smallest, written out: read as 0, so left as written, with no panic.
        let underflow = format!("x 0.{}1234567 y", "0".repeat(330));
        assert_eq!(rounded(&underflow), underflow);
        let small = format!("x 0.{}1234567 y", "0".repeat(300));
        assert_eq!(rounded(&small), "x 1.235e-301 y");
        let large = format!("x 1234567{}.5 y", "0".repeat(20));
        assert_eq!(rounded(&large), "x 1.235e26 y");
    }

    /// A flight from a pad warmer than the standard's that tops out above what the soundings
    /// checked gets that height from [`unchecked_above_m`]: 10 km above the pad, or 11 km above
    /// sea level where that is lower. A flight that tops out at or below it, a pad no warmer than
    /// the standard's, a pressure alone, standard air and a weather profile get none. The
    /// atmosphere page's figure ties the reason to the oracle: +20 K anchored at a 1,400 m field
    /// is 14% denser than the standard at 20 km
    /// (`validation/oracles/atmosphere/conventions.py`).
    #[test]
    fn a_warm_pads_flight_past_the_soundings_gets_the_height_they_reach() {
        use clap::Parser;
        use hpr::hpr_atmos::Ussa76;
        let flight = |options: &[&str]| {
            let mut line = vec!["hpr", "sim", "a.ork"];
            line.extend(options);
            match crate::Cli::parse_from(line).command {
                crate::Command::Sim(args) => args.flight,
                _ => unreachable!("a sim command line"),
            }
        };
        let hot = flight(&["--elevation", "1400", "--temperature", "35"]);
        // From a 1,400 m pad, 11 km above sea level is the lower of the two.
        assert_eq!(unchecked_above_m(&hot, Some(25_000.0)), Some(11_000.0));
        assert_eq!(unchecked_above_m(&hot, Some(11_000.5)), Some(11_000.0));
        // At the height itself the flight has not passed it; and no apogee, no height.
        assert_eq!(unchecked_above_m(&hot, Some(11_000.0)), None);
        assert_eq!(unchecked_above_m(&hot, Some(1_400.0)), None);
        assert_eq!(unchecked_above_m(&hot, None), None);
        assert_eq!(unchecked_above_m(&hot, Some(f64::NAN)), None);
        assert_eq!(unchecked_above_m(&hot, Some(f64::INFINITY)), Some(11_000.0));
        // From a pad below 1,000 m, 10 km above the pad is the lower.
        let low_pad = flight(&["--elevation", "300", "--temperature", "40"]);
        assert_eq!(unchecked_above_m(&low_pad, Some(10_300.5)), Some(10_300.0));
        assert_eq!(unchecked_above_m(&low_pad, Some(10_300.0)), None);
        let sea = flight(&["--temperature", "40"]);
        assert_eq!(unchecked_above_m(&sea, Some(10_500.0)), Some(10_000.0));
        // The pad's pressure doesn't move it; a pad a little warmer than the standard's 5.9 °C
        // at 1,400 m gets it, one a little colder doesn't.
        for (options, said) in [
            (
                &[
                    "--elevation",
                    "1400",
                    "--temperature",
                    "35",
                    "--pressure",
                    "800",
                ][..],
                Some(11_000.0),
            ),
            (
                &["--elevation", "1400", "--temperature", "6.5"],
                Some(11_000.0),
            ),
            (&["--elevation", "1400", "--temperature", "5.5"], None),
            (&["--elevation", "1400", "--temperature", "-20"], None),
            (&["--elevation", "1400", "--pressure", "800"], None),
            (&["--elevation", "1400"], None),
            (&["--elevation", "1400", "--weather", "day.json"], None),
        ] {
            assert_eq!(
                unchecked_above_m(&flight(options), Some(40_000.0)),
                said,
                "{options:?}"
            );
        }
        // The atmosphere page's row, from the oracle: +20 K at a 1,400 m field, 20 km up.
        let standard = Ussa76::standard();
        let density = |air: &Ussa76| air.sample(20_000.0).unwrap().air.density_kg_m3;
        let pad = standard.sample(1400.0).unwrap().air;
        let anchored = Ussa76::anchored(1400.0, pad.temperature_k + 20.0, pad.pressure_pa).unwrap();
        let excess = density(&anchored) / density(&standard) - 1.0;
        assert!((0.135..0.145).contains(&excess), "{excess}");
    }

    /// A refusal that isn't a Mach number is said of the simulator, its number rounded; with no
    /// launch option typed, the `help:` line points at the design, by its file's name.
    #[test]
    fn a_flight_refusal_with_no_option_points_at_the_design() {
        use clap::Parser;
        let cli = crate::Cli::parse_from(["hpr", "sim", "rockets/a.ork"]);
        let crate::Command::Sim(args) = cli.command else {
            unreachable!("a sim command line")
        };
        let error = hpr::Error::Domain {
            what: "the drag",
            value: 1.234_567_89,
            allowed: "finite and above 0",
        };
        let Failure::Helped { message, help } = flight_refused(&error, &args.flight) else {
            panic!("a refusal with help")
        };
        assert_eq!(
            message,
            "the simulator refused the flight: the drag is 1.235, but it must be finite and above 0"
        );
        assert_eq!(
            help,
            ["the flight is the design's own: check its motor, masses and parts in a.ork"]
        );
    }

    /// The options a refusal names are the ones typed: each launch option off its default, as
    /// `--name value`, in the order the help lists them; none for a bare command line.
    #[test]
    fn a_flight_refusal_names_the_options_typed() {
        use clap::Parser;
        let typed = |line: &[&str]| {
            let cli = crate::Cli::parse_from(line);
            match cli.command {
                crate::Command::Sim(args) => typed_options(&args.flight),
                _ => unreachable!("a sim command line"),
            }
        };
        assert!(typed(&["hpr", "sim", "a.ork"]).is_empty());
        assert_eq!(
            typed(&[
                "hpr",
                "sim",
                "a.ork",
                "--config",
                "Big motor",
                "--motor",
                "it's.eng"
            ]),
            ["--config \"Big motor\"", "--motor 'it'\\''s.eng'"]
        );
        assert_eq!(
            typed(&[
                "hpr",
                "sim",
                "a.ork",
                "--elevation",
                "1e9",
                "--motor",
                "H54",
                "--delay",
                "P",
                "--wind",
                "4",
                "--wind-from",
                "270",
                "--heading",
                "-10",
            ]),
            [
                "--motor H54",
                "--delay P",
                "--elevation 1e9",
                "--heading -10",
                "--wind 4",
                "--wind-from 270",
            ]
        );
        // A hostile value comes back as typed, in exponent form, not as hundreds of digits
        // (#1630); every number an option takes is written so.
        assert_eq!(
            typed(&["hpr", "sim", "a.ork", "--wind", "1e300"]),
            ["--wind 1e300"]
        );
        let hostile = typed(&[
            "hpr",
            "sim",
            "a.ork",
            "--motor",
            "H54",
            "--delay",
            "1e300",
            "--latitude",
            "-1e300",
            "--longitude",
            "1e300",
            "--elevation",
            "1e300",
            "--rail-length",
            "1e300",
            "--inclination",
            "1e300",
            "--heading",
            "1e-300",
            "--wind",
            "1e300",
            "--wind-from",
            "1e300",
        ]);
        assert_eq!(
            hostile,
            [
                "--motor H54",
                "--delay 1e300",
                "--latitude -1e300",
                "--longitude 1e300",
                "--elevation 1e300",
                "--rail-length 1e300",
                "--inclination 1e300",
                "--heading 1e-300",
                "--wind 1e300",
                "--wind-from 1e300",
            ]
        );
    }

    /// Each of the library's issue kinds prints under its own name, the library's: none falls
    /// into another (M10.1d6).
    #[test]
    fn each_issue_kind_prints_as_the_librarys_name() {
        for kind in hpr_sim::issues::IssueKind::ALL {
            assert_eq!(
                serde_json::to_value(IssueKind::from(kind)).unwrap(),
                serde_json::Value::from(kind.name())
            );
        }
    }

    /// The boundary a refusal names is the first that breaks the order, not the first of all:
    /// in four stages, boundaries after stages 2, 1 and 1 name the third; after 3, the last
    /// stage, the first; in order, the first, as when the design has no stage at all.
    #[test]
    fn the_misplaced_boundary_is_the_first_out_of_order() {
        let at = |stages: &[usize]| -> Vec<hpr::Separation> {
            stages
                .iter()
                .map(|&after| hpr::Separation::new(hpr::Trigger::Apogee, after))
                .collect()
        };
        assert_eq!(misplaced(&at(&[2, 2]), 4), 2);
        assert_eq!(misplaced(&at(&[2, 1, 1]), 4), 1);
        assert_eq!(misplaced(&at(&[3, 1]), 4), 3);
        assert_eq!(misplaced(&at(&[2, 0]), 4), 2);
        assert_eq!(misplaced(&at(&[1]), 0), 1);
        assert_eq!(misplaced(&[], 4), 0);
    }

    /// A design error names the part at fault, at any depth, and leaves an id it doesn't know.
    #[test]
    fn a_design_error_names_its_part() {
        let name = |id: &str| match id {
            "a1" => "`Booster`".to_owned(),
            "b2" => "`Fin set`".to_owned(),
            other => other.to_owned(),
        };
        let error = hpr_design::DesignError::InComponent {
            id: "a1".to_owned(),
            source: Box::new(hpr_design::DesignError::Tree {
                id: "b2".to_owned(),
                message: "fins attached to an inner tube".to_owned(),
            }),
        };
        assert_eq!(
            design_error(&error, &name),
            "fins attached to an inner tube (in `Fin set`) (in `Booster`)"
        );
        let unknown = hpr_design::DesignError::Tree {
            id: "c3".to_owned(),
            message: "no radius".to_owned(),
        };
        assert_eq!(design_error(&unknown, &name), "no radius (in c3)");
    }

    /// The refusal of a design holds one colon when its error holds one, as an out-of-domain
    /// value's does: the error comes first, the refusal after a comma (ADR-390 §3).
    #[test]
    fn a_design_refusal_holds_one_colon() {
        let name = |id: &str| match id {
            "a1" => "`Booster`".to_owned(),
            other => other.to_owned(),
        };
        let error = hpr_design::DesignError::InComponent {
            id: "a1".to_owned(),
            source: Box::new(hpr_design::DesignError::Domain {
                what: "mass override (kg)",
                value: -0.5,
            }),
        };
        let Failure::Helped { message, .. } = unheld(&error, &name) else {
            panic!("a design refusal is a helped failure");
        };
        assert_eq!(
            message,
            "mass override (kg) is outside its domain: -0.5 (in `Booster`), so the design \
             doesn't hold together"
        );
        assert_eq!(message.matches(':').count(), 1, "{message}");
    }

    /// Each flag has the library's name in the JSON: a flight at Mach 4 and 0.5 rad, with a
    /// margin of −1 caliber under power, raises five; with no margin and a moment slope of +2 per
    /// radian under power instead, the sixth.
    #[test]
    fn each_flag_keeps_the_librarys_name() {
        let at = |value: f64| {
            Some(metrics::Peak {
                value,
                time_s: 2.0,
                height_above_ground_m: 300.0,
            })
        };
        let mut flags = hpr_sim::envelope::flags(at(4.0), at(0.5), at(-1.0), None, None);
        assert_eq!(flags.len(), 5);
        flags.extend(hpr_sim::envelope::flags(None, None, None, None, at(2.0)));
        assert_eq!(flags.len(), 6);
        for flag in &flags {
            assert_eq!(
                serde_json::to_value(flag_kind(flag)).unwrap(),
                flag.name(),
                "{flag:?}"
            );
        }
    }

    /// The times the delay band's two speeds are read at, by hand: a 14 s delay after a burn that
    /// ends at 2 s fires at 16 s, or 2.8 s, 20% of it, either side. A short end read later than that
    /// would show a slower climb than the canopy may open at. A 1 s delay can't fire before the
    /// burnout, here the tail's end at 2.3 s.
    #[test]
    fn a_delay_band_is_read_at_both_its_ends() {
        let burn = Burn {
            end_s: 2.0,
            burnout_s: 2.3,
        };
        for (delay_s, want_s) in [(14.0, [13.2, 18.8]), (1.0, [2.3, 4.5])] {
            let got_s = band_times_s(burn, delay_s, delay_tolerance_s(delay_s));
            for (got_s, want_s) in got_s.into_iter().zip(want_s) {
                assert!((got_s - want_s).abs() < 1e-12, "{got_s} against {want_s}");
            }
        }
    }

    /// The rocket's own `Main`, opened at `opened_s`.
    fn main_opened(opened_s: f64) -> SimDevice {
        SimDevice {
            name: "Main".to_owned(),
            body: None,
            added: false,
            opens_at: DeviceEvent::Altitude,
            height_above_ground_m: None,
            delay_s: 0.0,
            drag_area_m2: 1.0,
            opened_s: Some(opened_s),
            opened_airspeed_m_s: Some(10.0),
        }
    }

    /// The guide's level 1 design, flown calm off its default rail, with its motor's placing.
    fn level_1() -> (Flight, Vec<hpr_design::PlacedMotor>) {
        use clap::Parser;
        let design = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../validation/fixtures/ork/guides/level-1.ork"
        );
        let cli = crate::Cli::parse_from(["hpr", "sim", design]);
        let crate::Command::Sim(args) = cli.command else {
            unreachable!("a sim command line")
        };
        let setup = Setup::read(&args.flight).expect("the guide's design reads");
        let builder = setup.builder(&args.flight);
        let motors = builder
            .simulation()
            .expect("the guide's design flies")
            .assembly()
            .motors
            .clone();
        let flight = setup
            .builder(&args.flight)
            .fly()
            .expect("the guide's design flies");
        (flight, motors)
    }

    /// Every number in `value` changed for one no other has: 1, 2, 3 and so on.
    fn count_up(value: &mut serde_json::Value, last: &mut u32) {
        match value {
            serde_json::Value::Number(_) => {
                *last += 1;
                *value = (*last).into();
            }
            serde_json::Value::Array(items) => {
                items.iter_mut().for_each(|item| count_up(item, last));
            }
            serde_json::Value::Object(fields) => {
                fields.values_mut().for_each(|field| count_up(field, last));
            }
            _ => {}
        }
    }

    /// Each figure of `hpr sim`'s summary is the library's own of that name, unscaled. A real
    /// flight can't show it, as several are equal on most: the least margin in flight and the
    /// least under power, say. Here every number the library gives differs, and every figure is
    /// there, a late motor's and a dropped part's too.
    #[test]
    fn each_figure_of_the_summary_is_the_librarys_of_its_name() {
        let (flight, _) = level_1();
        let mut given = serde_json::to_value(flight.summary()).unwrap();
        let (peak, mut landing) = (given["max_mach"].clone(), given["landing"].clone());
        for (_, figure) in given.as_object_mut().unwrap() {
            if figure.is_null() {
                *figure = peak.clone();
            }
        }
        let mut of_part = peak;
        of_part["body"] = 0.into();
        given["body_max_descent_acceleration_m_s2"] = vec![of_part.clone(), of_part].into();
        given["late_ignitions"] =
            serde_json::json!([{ "motor": 0, "time_s": 0, "after_apogee_s": 0 }]);
        landing["body"] = 0.into();
        given["body_landings"] = vec![landing.clone(), landing].into();
        count_up(&mut given, &mut 0);
        // An apogee with some of the peaks before it and some after.
        let apogee_s = 80.5;
        given["apogee"]["time_s"] = apogee_s.into();
        let library: FlightSummary = serde_json::from_value(given).unwrap();
        let want = serde_json::to_value(&library).unwrap();
        let mut got = serde_json::to_value(summary(&library)).unwrap();
        let (mut before, mut after) = (0, 0);
        for (name, want) in want.as_object().unwrap() {
            // The one thing a peak gains.
            if let Some(marked) = got[name]
                .as_object_mut()
                .and_then(|peak| peak.remove("after_apogee"))
            {
                let is_after = want["time_s"].as_f64().unwrap() > apogee_s;
                assert_eq!(marked, is_after, "{name}");
                *(if is_after { &mut after } else { &mut before }) += 1;
            }
            assert_eq!(&got[name], want, "{name}");
        }
        assert!(before > 3 && after > 3, "{before} {after}");
    }

    /// A descent counts as braked when a device of the rocket's own opens within a second of its
    /// apogee, here at 10 s. A dropped part's parachute, or a tumble HPR Sim added, brakes the
    /// rocket no more than one that opens later, whatever time it opens.
    #[test]
    fn only_the_rockets_own_device_within_a_second_of_apogee_brakes_its_fall() {
        let apogee_s = Some(10.0);
        for (opened_s, brakes) in [(9.0, true), (11.0, true), (11.01, false), (12.4, false)] {
            assert_eq!(
                braked(&[main_opened(opened_s)], apogee_s),
                brakes,
                "{opened_s}"
            );
        }
        let on_booster = SimDevice {
            name: "Booster chute".to_owned(),
            body: Some(1),
            ..main_opened(10.0)
        };
        let tumble = SimDevice {
            name: "Sustainer, tumbling".to_owned(),
            added: true,
            ..main_opened(10.0)
        };
        let recovery = [on_booster, tumble, main_opened(15.0)];
        assert!(!braked(&recovery, apogee_s));
        assert_eq!(first_opened(&recovery), Some(("Main", 15.0)));
        assert!(!braked(&recovery[..2], apogee_s));
    }

    /// A fall of a second and a half before the first device opens is said, as a longer one is: by
    /// then it is 15 m/s fast. So is a main set only 10 m above the apogee, as a swap to a
    /// smaller motor leaves it. A device open 0.9 s after apogee, or set 10 m below it, is not.
    #[test]
    fn a_short_fall_and_a_main_set_just_above_the_apogee_are_noted() {
        let (flight, _) = level_1();
        let (apogee_s, apogee_m) = (flight.apogee_time_s().unwrap(), flight.apogee_m().unwrap());
        let notes = |after_s: f64, above_m: Option<f64>| {
            let device = SimDevice {
                height_above_ground_m: above_m.map(|above_m| (apogee_m + above_m).round()),
                ..main_opened(apogee_s + after_s)
            };
            flight_notes(&[device], &flight)
        };
        let fell = notes(1.5, None);
        assert_eq!(fell.len(), 1, "{fell:?}");
        assert!(
            fell[0].starts_with("the rocket fell 1.5 s from apogee before `Main` opened"),
            "{fell:?}"
        );
        let high = notes(0.0, Some(10.0));
        assert_eq!(high.len(), 1, "{high:?}");
        assert!(
            high[0].contains("above the apogee, so it opened at apogee"),
            "{high:?}"
        );
        assert_eq!(notes(0.9, Some(-10.0)), Vec::<String>::new());
    }

    /// #1274: a charge nothing is set to is told apart from one at apogee: 3 s before it, the
    /// rocket still climbs at some 30 m/s and the charge can part it there; 3 s after it, it falls.
    #[test]
    fn a_charge_seconds_from_apogee_is_not_said_to_be_at_it() {
        let (flight, mut motors) = level_1();
        let apogee_s = flight.apogee_time_s().unwrap();
        let burn_end_s = motors[0].mounted.motor.burn_end_s();
        for (from_apogee_s, against, climbs) in [
            (-3.0, "3.00 s before apogee", true),
            (0.0, "at apogee", false),
            (3.0, "3.00 s after apogee", false),
        ] {
            let delay_s = apogee_s + from_apogee_s - burn_end_s;
            motors[0].mounted.delay = Some(Delay::Seconds(delay_s));
            let notes = hpr::notes::unheard_charges(&motors, &[], &[], &flight);
            assert_eq!(notes.len(), 1, "{notes:?}");
            assert!(notes[0].contains(against), "{against}: {notes:?}");
            assert_eq!(
                notes[0].contains("can part the rocket while it climbs"),
                climbs,
                "{notes:?}"
            );
        }
    }

    /// A peak in the fall before the first device opens is not a prediction, whether one opens
    /// later or none ever does; one under an open canopy, or in the climb, carries no mark.
    #[test]
    fn a_peak_is_marked_until_a_device_opens() {
        let peak = |time_s: f64, after_apogee: bool| Peak {
            value: 80.0,
            time_s,
            height_above_ground_m: 200.0,
            after_apogee,
        };
        let marked = ", in the fall: not a prediction";
        assert_eq!(in_fall(&peak(15.0, true), Some(20.0)), marked);
        assert_eq!(in_fall(&peak(15.0, true), None), marked);
        assert_eq!(in_fall(&peak(15.0, true), Some(12.0)), "");
        assert_eq!(in_fall(&peak(5.0, false), Some(20.0)), "");
    }
}
