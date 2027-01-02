//! `hpr mc`: a design flown many times, each flight's inputs scattered at random about the
//! nominal flight's, and how far its apogee and landing spread.
//!
//! The run is the library's own: the design, motor and launch are read as `hpr sim` reads them
//! ([`crate::sim::Setup`]), [`hpr::FlightBuilder::inputs`] gives the nominal flight, a `.ork`'s
//! separations included, and [`MonteCarlo`] flies the samples, each input drawn from a normal
//! distribution about its nominal value ([`hpr::hpr_analysis::montecarlo`]). What this prints and
//! writes is what a program calling `MonteCarlo::run` with the same seed gets, number for number:
//! the samples are spread over the machine's threads, and a sample's numbers don't depend on
//! which thread flies it. A failed sample is counted and its reason printed, never dropped.

use std::path::Path;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use hpr::hpr_analysis::ellipse::{Ellipse, Scatter, gaussian_scale, prediction_level};
use hpr::hpr_analysis::montecarlo::{self, Dispersion, FailedAt, IdleScatter, MonteCarlo, Run};
use hpr::hpr_analysis::statistics::{CountedQuantile, Distribution, Share};
use hpr::hpr_analysis::table::RunTable;
use hpr::issue_counts::{IssueCount, IssueTally};
use rayon::iter::{IntoParallelIterator, ParallelIterator};

use crate::output::{
    EllipseKind, Export, ExportFormat, FlagKind, InputWarning, McCountedQuantile, McDispersion,
    McEllipse, McExportMeta, McFailed, McFailedAt, McFailure, McFlag, McIssueCount, McLanding,
    McNeverLeftTheRail, McNominal, McRun, McSpread, WarningKind,
};
use crate::sim::{self, FlightArgs, Setup};
use crate::{Failure, Out};

/// The flights `--runs` flies when it isn't given.
pub const DEFAULT_RUNS: u64 = 100;

/// The most flights `--runs` takes: a run keeps every flight's summary, about a kilobyte each,
/// and 100,000 take minutes on a laptop.
pub const MAX_RUNS: u64 = 100_000;

/// `hpr mc`'s arguments.
#[derive(Debug, clap::Args)]
pub struct McArgs {
    /// The design, its motor and the nominal launch.
    #[command(flatten)]
    pub flight: FlightArgs,
    /// How many flights to fly, 1 to 100,000
    #[arg(long, value_name = "N", default_value_t = DEFAULT_RUNS, value_parser = crate::typed::number::<u64>())]
    pub runs: u64,
    /// The random seed: the same seed, design and options fly the same flights, to the bit, on
    /// one platform
    #[arg(long, value_name = "N", default_value_t = 0, value_parser = crate::typed::number::<u64>())]
    pub seed: u64,
    /// One standard deviation of each stage's mass without motors, as a fraction of it
    #[arg(long, allow_hyphen_values = true, value_name = "FRACTION", default_value_t = 0.0, value_parser = crate::typed::number::<f64>())]
    pub mass_sd: f64,
    /// One standard deviation of each stage's center of mass along the axis, m
    #[arg(long, allow_hyphen_values = true, value_name = "M", default_value_t = 0.0, value_parser = crate::typed::number::<f64>())]
    pub cg_sd: f64,
    /// One standard deviation of the rocket's zero-lift drag coefficient, as a fraction of it
    #[arg(long, allow_hyphen_values = true, value_name = "FRACTION", default_value_t = 0.0, value_parser = crate::typed::number::<f64>())]
    pub drag_sd: f64,
    /// One standard deviation of each motor's total impulse, as a fraction of it; its propellant
    /// mass scales with it
    #[arg(long, allow_hyphen_values = true, value_name = "FRACTION", default_value_t = 0.0, value_parser = crate::typed::number::<f64>())]
    pub impulse_sd: f64,
    /// One standard deviation of each motor's burn time, as a fraction of it, at the same impulse
    #[arg(long, allow_hyphen_values = true, value_name = "FRACTION", default_value_t = 0.0, value_parser = crate::typed::number::<f64>())]
    pub burn_time_sd: f64,
    /// One standard deviation of each motor's ejection delay, s
    #[arg(long, allow_hyphen_values = true, value_name = "S", default_value_t = 0.0, value_parser = crate::typed::number::<f64>())]
    pub delay_sd: f64,
    /// One standard deviation of the wind's speed at every height, as a fraction of it
    #[arg(long, allow_hyphen_values = true, value_name = "FRACTION", default_value_t = 0.0, value_parser = crate::typed::number::<f64>())]
    pub wind_sd: f64,
    /// One standard deviation of the wind's direction, degrees, about --wind-from or the
    /// --weather profile's
    #[arg(long, allow_hyphen_values = true, value_name = "DEG", default_value_t = 0.0, value_parser = crate::typed::number::<f64>())]
    pub wind_from_sd: f64,
    /// One standard deviation of the rail's angle above the horizon, degrees
    #[arg(long, allow_hyphen_values = true, value_name = "DEG", default_value_t = 0.0, value_parser = crate::typed::number::<f64>())]
    pub inclination_sd: f64,
    /// One standard deviation of the rail's heading, degrees
    #[arg(long, allow_hyphen_values = true, value_name = "DEG", default_value_t = 0.0, value_parser = crate::typed::number::<f64>())]
    pub heading_sd: f64,
    /// One standard deviation of each recovery device's lag after its trigger, s
    #[arg(long, allow_hyphen_values = true, value_name = "S", default_value_t = 0.0, value_parser = crate::typed::number::<f64>())]
    pub deployment_lag_sd: f64,
    /// One standard deviation of each stage's center of mass off the axis, m, along each of two
    /// directions across it
    #[arg(long, allow_hyphen_values = true, value_name = "M", default_value_t = 0.0, value_parser = crate::typed::number::<f64>())]
    pub cg_lateral_sd: f64,
    /// One standard deviation of each motor's thrust off the axis, degrees, in each of two
    /// directions across it
    #[arg(long, allow_hyphen_values = true, value_name = "DEG", default_value_t = 0.0, value_parser = crate::typed::number::<f64>())]
    pub thrust_tilt_sd: f64,
    /// One standard deviation of each motor's thrust line at the nozzle, m, along each of two
    /// directions across the axis
    #[arg(long, allow_hyphen_values = true, value_name = "M", default_value_t = 0.0, value_parser = crate::typed::number::<f64>())]
    pub thrust_offset_sd: f64,
    /// One standard deviation of each flat fin's angle to the airframe, degrees, about its set's
    /// cant; a pod's fins and tube fins take none
    #[arg(long, allow_hyphen_values = true, value_name = "DEG", default_value_t = 0.0, value_parser = crate::typed::number::<f64>())]
    pub fin_angle_sd: f64,
    /// Write each flight's drawn inputs and outcome to this .csv file, one row a flight, and a
    /// .meta.json sidecar beside it
    #[arg(long, value_name = "FILE")]
    pub export: Option<String>,
}

impl McArgs {
    /// The dispersion as given, each standard deviation checked.
    fn given(&self) -> Result<McDispersion, Failure> {
        let given = McDispersion {
            mass_sd_fraction: self.mass_sd,
            cg_sd_m: self.cg_sd,
            drag_sd_fraction: self.drag_sd,
            impulse_sd_fraction: self.impulse_sd,
            burn_time_sd_fraction: self.burn_time_sd,
            delay_sd_s: self.delay_sd,
            wind_sd_fraction: self.wind_sd,
            wind_from_sd_deg: self.wind_from_sd,
            inclination_sd_deg: self.inclination_sd,
            heading_sd_deg: self.heading_sd,
            deployment_lag_sd_s: self.deployment_lag_sd,
            cg_lateral_sd_m: self.cg_lateral_sd,
            thrust_tilt_sd_deg: self.thrust_tilt_sd,
            thrust_offset_sd_m: self.thrust_offset_sd,
            fin_angle_sd_deg: self.fin_angle_sd,
        };
        for (option, value) in given.options() {
            if !(value.is_finite() && value >= 0.0) {
                return Err(Failure::helped(
                    format!(
                        "{option} {value}: a standard deviation is a finite number, at least 0"
                    ),
                    format!("give {option} 0 or more, or leave it out for none"),
                ));
            }
        }
        Ok(given)
    }
}

/// The library's dispersion for `given`: the angles in radians.
pub fn dispersion(given: &McDispersion) -> Dispersion {
    Dispersion {
        dry_mass_sd_fraction: given.mass_sd_fraction,
        cg_sd_m: given.cg_sd_m,
        drag_sd_fraction: given.drag_sd_fraction,
        impulse_sd_fraction: given.impulse_sd_fraction,
        burn_time_sd_fraction: given.burn_time_sd_fraction,
        ejection_delay_sd_s: given.delay_sd_s,
        wind_speed_sd_fraction: given.wind_sd_fraction,
        wind_heading_sd_rad: given.wind_from_sd_deg.to_radians(),
        rail_elevation_sd_rad: given.inclination_sd_deg.to_radians(),
        rail_azimuth_sd_rad: given.heading_sd_deg.to_radians(),
        deployment_lag_sd_s: given.deployment_lag_sd_s,
        cg_lateral_sd_m: given.cg_lateral_sd_m,
        thrust_tilt_sd_rad: given.thrust_tilt_sd_deg.to_radians(),
        thrust_offset_sd_m: given.thrust_offset_sd_m,
        fin_incidence_sd_rad: given.fin_angle_sd_deg.to_radians(),
    }
}

/// Runs `hpr mc`.
pub(crate) fn run(args: &McArgs, to: &mut Out<'_>) -> Result<(), Failure> {
    // Everything that can be refused is refused before the flights: the export, the run's size,
    // the dispersion, the design, the motor, the site.
    let export = args.export.as_deref().map(export_paths).transpose()?;
    if let Some((csv, meta)) = &export {
        let inputs = sim::read_files(&args.flight);
        for path in [csv.as_str(), meta.as_str()] {
            if inputs.contains(&sim::same_file(path)) {
                return Err(Failure::helped(
                    format!("{path}: this run reads that file, and --export would write over it"),
                    "give --export another file's name",
                ));
            }
        }
    }
    if !(1..=MAX_RUNS).contains(&args.runs) {
        return Err(Failure::helped(
            format!("--runs {}: a run flies 1 to {MAX_RUNS} flights", args.runs),
            format!("give --runs a whole number from 1 to {MAX_RUNS}"),
        ));
    }
    let given = args.given()?;
    let setup = Setup::read(&args.flight)?;
    let builder = setup.builder(&args.flight);
    // The nominal flight, as `hpr sim` flies it: its figures and the issues it meets.
    let nominal = builder
        .fly()
        .map_err(|error| sim::flight_refused(&error, &args.flight))?;
    let (reference, center_of_gravity) = sim::reference_and_cg(&setup.rocket)?;
    let monte_carlo = MonteCarlo::new(builder.inputs().map_err(sim::input)?, dispersion(&given))
        .map_err(|error| {
            // The standard deviations were checked above and the nominal flight flew, so only a
            // motor the scatter can't scale is left to refuse.
            let help = match error {
                hpr::hpr_analysis::AnalysisError::Unsupported(_) => {
                    "leave out --impulse-sd and --burn-time-sd for this motor"
                }
                _ => crate::BUG_HELP,
            };
            Failure::helped(error.to_string(), help)
        })?;
    let tally = IssueTally::default();
    let from_file = setup.devices.len() - setup.added;
    let (run, unbraked) = fly(&monte_carlo, &tally, from_file, args.seed, args.runs, to);
    let motors = setup.motors()?;
    drop(builder);

    // The flights' figures are finite, as each flight checks its own: a refusal here is a bug.
    let analysis = |error: hpr::hpr_analysis::AnalysisError| {
        Failure::helped(error.to_string(), crate::BUG_HELP)
    };
    let apogee = run.apogee().map_err(analysis)?;
    let distance = run
        .distribution(|flight| flight.nose_landing().map(|landing| landing.distance_m))
        .map_err(analysis)?;
    let shock = run
        .distribution(|flight| flight.max_descent_acceleration_m_s2.map(|peak| peak.value))
        .map_err(analysis)?;
    let opening = run
        .distribution(|flight| flight.max_deployment_airspeed_m_s.map(|peak| peak.value))
        .map_err(analysis)?;
    // The static margins (#1249): on the pad, off the rail and the least in flight; and the least
    // at each flight's own Mach number.
    let static_margin = |stability: Option<&hpr::hpr_sim::metrics::Stability>| {
        stability.and_then(|stability| stability.static_margin.margin_cal)
    };
    // Their low ends, on a rocket with one fin set behind another (#730).
    let static_low_end = |stability: Option<&hpr::hpr_sim::metrics::Stability>| {
        stability.and_then(|stability| stability.static_margin.low_end?.margin_cal)
    };
    let fins_in_line = nominal
        .summary()
        .pad_stability
        .is_some_and(|stability| stability.static_margin.low_end.is_some());
    let pad_low_end = run
        .distribution(|flight| static_low_end(flight.pad_stability.as_ref()))
        .map_err(analysis)?;
    let rail_low_end = run
        .distribution(|flight| static_low_end(flight.rail_exit_stability.as_ref()))
        .map_err(analysis)?;
    let least_low_end = run
        .distribution(|flight| flight.min_static_margin_cal?.low_end?.value)
        .map_err(analysis)?;
    let least_flight_low_end = run
        .distribution(|flight| flight.min_flight_margin_cal?.low_end?.value)
        .map_err(analysis)?;
    let pad_margin = run
        .distribution(|flight| static_margin(flight.pad_stability.as_ref()))
        .map_err(analysis)?;
    let rail_margin = run
        .distribution(|flight| static_margin(flight.rail_exit_stability.as_ref()))
        .map_err(analysis)?;
    let least_margin = run
        .distribution(|flight| flight.min_static_margin_cal.map(|peak| peak.value))
        .map_err(analysis)?;
    let least_flight_margin = run
        .distribution(|flight| flight.min_flight_margin_cal.map(|peak| peak.value))
        .map_err(analysis)?;
    let separates = !monte_carlo.nominal().separations.is_empty();
    let landing = landing(&run, separates, unbraked).map_err(analysis)?;
    let mut read = setup.read;
    read.notes.extend(crate::launch_notes::notes(
        &read.stored,
        &setup.configuration,
        &args.flight,
    ));
    read.notes
        .extend(crate::motor_cg::note(&setup.flown_motors));
    if given.burn_time_sd_fraction > 0.0 {
        read.notes
            .extend(crate::spread::drops_a_burning_motor(&setup.separations));
    }
    // `hpr sim`'s notes on the flight's own numbers, said of the nominal flight; a scattered
    // flight may differ, and its figures are in the export.
    let recovery = sim::recovery_flown(
        &setup.devices,
        (from_file, &setup.separations),
        nominal.result(),
    );
    read.notes.extend(
        sim::flight_notes(&recovery, &nominal)
            .into_iter()
            .chain(hpr::notes::unheard_charges(
                &setup.placed,
                &setup.devices,
                &setup.separations,
                &nominal,
            ))
            .map(|note| format!("the nominal flight: {note}")),
    );
    let issues = sim::issues(&nominal);
    read.notes.extend(sim::flutter_note(&issues, &read.rocket));
    read.warnings.extend(beyond_profile(
        &args.flight,
        &setup.environment,
        &nominal,
        &run,
    ));
    let idle = idle_options(&monte_carlo, &given);
    read.warnings
        .extend(idle.iter().map(|(option, value, why)| InputWarning {
            at: format!("{option} {value}"),
            kind: WarningKind::Unusual,
            message: (*why).to_owned(),
        }));
    let idle_options: Vec<String> = idle
        .iter()
        .map(|(option, _, _)| (*option).to_owned())
        .collect();
    // No option given, or only ones the run knows change nothing: every flight is the nominal
    // one.
    let acting = given
        .options()
        .into_iter()
        .filter(|(option, value)| *value > 0.0 && !idle_options.iter().any(|idle| idle == option))
        .count();
    if acting == 0 {
        read.notes.push(
            "no input is scattered, so every flight is the nominal one: give a standard \
             deviation, such as --impulse-sd 0.03, to scatter one"
                .to_owned(),
        );
    }
    // The highest apogee flown, nominal or scattered, above sea level: the note says whether it
    // passes what soundings checked of shifted air.
    let top_m = run
        .samples
        .iter()
        .filter_map(|sample| sample.summary())
        .chain(std::iter::once(nominal.summary()))
        .filter_map(|summary| summary.apogee.as_ref())
        .map(|apogee| args.flight.elevation + apogee.height_above_ground_m)
        .fold(None, |top: Option<f64>, each| {
            Some(top.map_or(each, |top| top.max(each)))
        });
    let air = crate::trust::Air::of(
        args.flight.weather.as_deref(),
        args.flight.temperature,
        args.flight.pressure,
        sim::unchecked_above_m(&args.flight, top_m),
    );
    let written = match &export {
        Some((csv, meta)) => {
            let text = RunTable::new(&run).csv().map_err(analysis)?;
            std::fs::write(csv, text).map_err(|error| crate::unwritable(csv, &error))?;
            let document = McExportMeta {
                file: sim::file_name(csv),
                design: sim::file_name(&args.flight.design),
                configuration: setup.configuration_label.clone(),
                seed: args.seed,
                runs: args.runs,
                dispersion: given,
                catalog_as_of: crate::motors::catalog_as_of()?,
                kind: crate::trust::Kind::Simulated,
                trust: crate::trust::runs(air),
            };
            let mut text = Vec::new();
            crate::write_json(&mut text, &document)
                .map_err(|error| Failure::helped(format!("{meta}: {error}"), crate::BUG_HELP))?;
            std::fs::write(meta, text).map_err(|error| crate::unwritable(meta, &error))?;
            Some(Export {
                path: csv.clone(),
                format: ExportFormat::Csv,
                rows: run.samples.len(),
                meta: Some(meta.clone()),
            })
        }
        None => None,
    };
    let summary = nominal.summary();
    let document = McRun {
        kind: crate::trust::Kind::Simulated,
        trust: crate::trust::runs(air),
        design: crate::output::SimDesign {
            file: sim::file_name(&args.flight.design),
            format: read.format,
            name: setup.design_name,
            configuration: setup.configuration,
            configuration_name: setup.configuration_name,
            configuration_label: setup.configuration_label,
            configurations: setup.configurations,
            reference,
            center_of_gravity,
        },
        motors,
        launch: sim::launch(&args.flight),
        dispersion: given,
        idle_options,
        seed: args.seed,
        runs: args.runs,
        flown: run.samples.len() - run.failed().count(),
        failed: failed(&run),
        never_left_the_rail: never_left_the_rail(&run, summary),
        nominal: McNominal {
            apogee_m: summary
                .apogee
                .as_ref()
                .map(|apogee| apogee.height_above_ground_m),
            landing_distance_m: summary.nose_landing().map(|l| l.distance_m),
            landing_east_m: summary.nose_landing().map(|l| l.east_m),
            landing_north_m: summary.nose_landing().map(|l| l.north_m),
            opening_shock_m_s2: summary.max_descent_acceleration_m_s2.map(|peak| peak.value),
            deployment_airspeed_m_s: summary.max_deployment_airspeed_m_s.map(|peak| peak.value),
            pad_margin_low_end_cal: static_low_end(summary.pad_stability.as_ref()),
            pad_margin_cal: static_margin(summary.pad_stability.as_ref()),
            rail_exit_margin_low_end_cal: static_low_end(summary.rail_exit_stability.as_ref()),
            rail_exit_margin_cal: static_margin(summary.rail_exit_stability.as_ref()),
            min_margin_low_end_cal: summary
                .min_static_margin_cal
                .and_then(|least| least.low_end?.value),
            min_margin_cal: summary.min_static_margin_cal.map(|peak| peak.value),
            min_flight_margin_low_end_cal: summary
                .min_flight_margin_cal
                .and_then(|least| least.low_end?.value),
            min_flight_margin_cal: summary.min_flight_margin_cal.map(|peak| peak.value),
        },
        apogee_m: spread(&apogee),
        landing_distance_m: spread(&distance),
        opening_shock_m_s2: spread(&shock),
        deployment_airspeed_m_s: spread(&opening),
        pad_margin_low_end_cal: fins_in_line.then(|| spread(&pad_low_end)),
        pad_margin_cal: spread(&pad_margin),
        rail_exit_margin_low_end_cal: fins_in_line.then(|| spread(&rail_low_end)),
        rail_exit_margin_cal: spread(&rail_margin),
        min_margin_low_end_cal: fins_in_line.then(|| spread(&least_low_end)),
        min_margin_cal: spread(&least_margin),
        min_flight_margin_low_end_cal: fins_in_line.then(|| spread(&least_flight_low_end)),
        min_flight_margin_cal: spread(&least_flight_margin),
        landing,
        flags: flags(&run, true),
        unraised_flags: flags(&run, false),
        unstable_at_low_end: fins_in_line.then(|| unstable_at_low_end(&run)),
        issues,
        issue_counts: issue_counts(tally, &nominal, &run),
        export: written,
        notes: read.notes,
        warnings: read.warnings,
    };
    to.emit(&document, |out, diagnostics| {
        crate::mc_text::print(&document, out, diagnostics)
    })
}

/// Each scatter of `monte_carlo` known to change no flight ([`MonteCarlo::idle_scatters`]): its
/// option as the command line names it, its value as `given`, and why.
fn idle_options(
    monte_carlo: &MonteCarlo,
    given: &McDispersion,
) -> Vec<(&'static str, f64, &'static str)> {
    const CALM: &str = "it changes no flight: the wind is calm at every height, and a calm wind \
                        scaled or turned is still calm; give a wind that blows with --wind or \
                        --weather";
    monte_carlo
        .idle_scatters()
        .into_iter()
        .map(|idle| match idle {
            IdleScatter::EjectionDelay => (
                "--delay-sd",
                given.delay_sd_s,
                "it changes no flight: no recovery device or separation fires on a motor's timed \
                 ejection delay",
            ),
            IdleScatter::WindSpeed => ("--wind-sd", given.wind_sd_fraction, CALM),
            IdleScatter::WindHeading => ("--wind-from-sd", given.wind_from_sd_deg, CALM),
            IdleScatter::DeploymentLag => (
                "--deployment-lag-sd",
                given.deployment_lag_sd_s,
                "it changes no flight: no recovery device deploys, so no lag is drawn",
            ),
            IdleScatter::FinIncidence => (
                "--fin-angle-sd",
                given.fin_angle_sd_deg,
                "it changes no flight: the airframe has no flat fins, and a pod's fins and tube \
                 fins take no angle",
            ),
        })
        .collect()
}

/// The warnings for where the run's flights went past an end of the `--weather` profile's levels
/// (#1222), as `hpr sim` gives them for one flight ([`beyond_profile_in_run`]). The nominal flight's
/// top is its highest point ([`hpr::hpr_sim::issues::highest_height_m`]); a scattered flight keeps
/// only its summary, so its apogee, or its second climb after a motor lit past that apogee if
/// higher, stands for its highest point ([`hpr::hpr_sim::issues::summary_top_m`]), and one without
/// an apogee (failed, or flown without reaching one) is counted as unread.
fn beyond_profile(
    flight: &FlightArgs,
    environment: &hpr::Environment,
    nominal: &hpr::Flight,
    run: &Run,
) -> Vec<crate::output::InputWarning> {
    let scattered_tops_m: Vec<f64> = run
        .samples
        .iter()
        .filter_map(|sample| hpr::hpr_sim::issues::summary_top_m(sample.summary()?))
        .collect();
    beyond_profile_in_run(
        flight.weather.as_deref(),
        environment.sim(),
        hpr::hpr_sim::issues::highest_height_m(nominal.result(), nominal.summary()),
        &scattered_tops_m,
        run.samples.len() - scattered_tops_m.len(),
    )
}

/// The warnings for a run flown from `environment`'s site with the profile `weather`, whose
/// nominal flight's highest point was `nominal_top_m` and whose scattered flights' were
/// `scattered_tops_m`, m above the site, `unread` more scattered flights having none to read.
/// Above the top: the highest of them all, whether the nominal flight rose past, and how many of
/// the scattered ones did. Every flight starts and lands on one ground, so below the bottom is
/// said of them all.
fn beyond_profile_in_run(
    weather: Option<&str>,
    environment: &hpr::hpr_sim::Environment,
    nominal_top_m: f64,
    scattered_tops_m: &[f64],
    unread: usize,
) -> Vec<crate::output::InputWarning> {
    // Heights above mean sea level, as the profile is read (`hpr::Flight` reads its own so).
    let ground_msl_m = environment.site().height_m - environment.geoid_undulation_m;
    let msl = |height_m: f64| ground_msl_m + height_m;
    // A NaN top counts as past, as the flight's own check counts it.
    let top_msl_m = std::iter::once(nominal_top_m)
        .chain(scattered_tops_m.iter().copied())
        .map(msl)
        .fold(f64::NEG_INFINITY, |top, height| {
            if top.is_nan() || height.is_nan() {
                f64::NAN
            } else {
                top.max(height)
            }
        });
    let (below, above): (Vec<_>, Vec<_>) = environment
        .beyond_tables([ground_msl_m, top_msl_m])
        .into_iter()
        .partition(|end| end.side == hpr::hpr_core::interp::Side::Below);
    let mut warnings = sim::beyond_profile(weather, &below, "every flight of the run");
    // The wind's and the air's tops share one message when they share one height, so each
    // height's count goes with its own message.
    let mut levels: Vec<f64> = above.iter().map(|end| end.level_msl_m).collect();
    levels.dedup_by(|a, b| a.to_bits() == b.to_bits());
    for level_msl_m in levels {
        let at_level: Vec<_> = above
            .iter()
            .filter(|end| end.level_msl_m.to_bits() == level_msl_m.to_bits())
            .copied()
            .collect();
        let past = |height_m: f64| {
            let height_msl_m = msl(height_m);
            height_msl_m.is_nan() || height_msl_m > level_msl_m
        };
        let nominal = if past(nominal_top_m) {
            "the nominal flight rose above it"
        } else {
            "the nominal flight stayed below it"
        };
        let scattered = scattered_tops_m.iter().filter(|&&top| past(top)).count();
        let unread = if unread > 0 {
            format!(", and {unread} more reached none, so their heights went unread")
        } else {
            String::new()
        };
        for mut warning in
            sim::beyond_profile(weather, &at_level, "the highest of the run's flights")
        {
            warning.message.push_str(&format!(
                "; {nominal}, and {scattered} of the {} scattered flights with an apogee \
                 did{unread}",
                scattered_tops_m.len()
            ));
            warnings.push(warning);
        }
    }
    warnings
}

/// How often the progress line is drawn again.
const PROGRESS_TICK: Duration = Duration::from_millis(100);

/// Flies the run's samples on every core, as [`MonteCarlo::run_parallel`] does, the same flights
/// bit for bit, with [`each_flight`]'s progress line, and counts in `tally` the known issues each
/// meets. With them, how many fell from apogee with no recovery device open, all the way or for
/// longer than the library's rule allows ([`hpr::fall::braked`]). The first `from_file` devices
/// count: those after them HPR Sim adds, to fly a part tumbling.
fn fly(
    monte_carlo: &MonteCarlo,
    tally: &IssueTally,
    from_file: usize,
    seed: u64,
    runs: u64,
    to: &mut Out<'_>,
) -> (Run, usize) {
    let unbraked = AtomicUsize::new(0);
    let samples = each_flight(runs, to, |index| {
        tally.sample_watched(monte_carlo, seed, index, |flown| {
            let recovery = flown.inputs.recovery.get(..from_file).unwrap_or_default();
            let opened = hpr::fall::first_opened(recovery, flown.result);
            let fell = flown.summary.apogee.is_some_and(|apogee| {
                !hpr::fall::braked(opened.map(|(_, opened_s)| opened_s), Some(apogee.time_s))
            });
            if fell {
                unbraked.fetch_add(1, Ordering::Relaxed);
            }
        })
    });
    (Run { seed, samples }, unbraked.into_inner())
}

/// What `flight` gives for each index of `0..runs`, in order, worked on every core. Its progress
/// is drawn on standard error ([`crate::console::progress_line`]) once it has gone on for
/// `to.progress` and until it ends; never with `--json` or on a pipe.
pub(crate) fn each_flight<T: Send>(
    runs: u64,
    to: &mut Out<'_>,
    flight: impl Fn(u64) -> T + Sync,
) -> Vec<T> {
    let Some(after) = to.progress else {
        return (0..runs).into_par_iter().map(&flight).collect();
    };
    let flown = AtomicU64::new(0);
    let started = Instant::now();
    std::thread::scope(|scope| {
        let (done, finished) = mpsc::channel();
        let (flown, flight) = (&flown, &flight);
        let worker = scope.spawn(move || {
            let flights: Vec<T> = (0..runs)
                .into_par_iter()
                .map(|index| {
                    let flight = flight(index);
                    flown.fetch_add(1, Ordering::Relaxed);
                    flight
                })
                .collect();
            // The receiver waits until this is sent; it can't be gone.
            let _ = done.send(());
            flights
        });
        loop {
            let elapsed = started.elapsed();
            if elapsed >= after {
                let line =
                    crate::console::progress_line(flown.load(Ordering::Relaxed), runs, elapsed);
                to.diagnostics.progress(&line);
            }
            match finished.recv_timeout(PROGRESS_TICK) {
                Ok(()) | Err(mpsc::RecvTimeoutError::Disconnected) => break,
                Err(mpsc::RecvTimeoutError::Timeout) => {}
            }
        }
        to.diagnostics.end_progress();
        // A panic on a flight's thread is rayon's to pass on, as `run_parallel` would.
        worker
            .join()
            .unwrap_or_else(|panic| std::panic::resume_unwind(panic))
    })
}

/// The `--export` file and its sidecar, refused if it isn't a `.csv`, its folder is missing, or
/// it is a folder.
fn export_paths(path: &str) -> Result<(String, String), Failure> {
    let csv = Path::new(path)
        .extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| extension.eq_ignore_ascii_case("csv"));
    if !csv {
        return Err(Failure::helped(
            format!("{path}: hpr mc --export writes a .csv file"),
            format!(
                "end the name in .csv, such as --export {}",
                Path::new(path).with_extension("csv").display()
            ),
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
                folder.display()
            ),
        ));
    }
    let meta = sim::sidecar(path);
    for file in [path, meta.as_str()] {
        if Path::new(file).is_dir() {
            return Err(Failure::helped(
                format!("{file}: a folder, so hpr mc --export can't write a file there"),
                "give --export the path of a file, not a folder",
            ));
        }
    }
    Ok((path.to_owned(), meta))
}

/// The failed flights, one entry for each cause, in the order each first happened.
fn failed(run: &Run) -> McFailed {
    let tried = run.samples.len();
    let count = run.failed().count();
    McFailed {
        count,
        // A run tries at least one flight, so the share exists; 1.0 is the bound that claims nothing.
        up_to: up_to(count, tried),
        reasons: run
            .failure_causes()
            .into_iter()
            .map(|cause| McFailure {
                at: match cause.at {
                    FailedAt::Inputs => McFailedAt::Inputs,
                    FailedAt::Flight => McFailedAt::Flight,
                },
                reason: cause.reason,
                count: cause.count,
                up_to: up_to(cause.count, tried),
                first_index: cause.first_index,
            })
            .collect(),
    }
}

/// The flights that ran without an error and never left the rail, and whether the nominal one did
/// so. A failed flight might have been another, so the bound counts it as one.
fn never_left_the_rail(run: &Run, nominal: &hpr::hpr_sim::FlightSummary) -> McNeverLeftTheRail {
    let flights = run.never_left_the_rail();
    let failed = run.failed().count();
    McNeverLeftTheRail {
        flights,
        failed,
        up_to: up_to(flights + failed, run.samples.len()),
        nominal: montecarlo::never_left_the_rail(nominal),
    }
}

/// A distribution's usual numbers.
fn spread(distribution: &Distribution) -> McSpread {
    let summary = distribution.summary();
    McSpread {
        attempted: summary.attempted,
        count: summary.count,
        missing_up_to: summary.missing_up_to,
        mean: summary.mean,
        standard_deviation: summary.standard_deviation,
        min: summary.min,
        p05: summary.p05,
        p50: summary.p50,
        p95: summary.p95,
        max: summary.max,
        p05_counting_missing: summary.p05_counting_missing.map(bound),
        p95_counting_missing: summary.p95_counting_missing.map(bound),
        upper_95_95: summary.upper_95_95.map(bound),
        lower_95_95: summary.lower_95_95.map(bound),
    }
}

/// The one-sided 95% Clopper–Pearson upper bound on `count` of `tried` flights: the most of all
/// such flights the count allows. 1, the bound that claims nothing, when no flight was tried.
fn up_to(count: usize, tried: usize) -> f64 {
    Share::of(count, 0, tried).map_or(1.0, |share| share.high_bound)
}

/// A percentile counting the flights with no value, in the output's terms.
fn bound(bound: CountedQuantile) -> McCountedQuantile {
    match bound {
        CountedQuantile::Value(value) => McCountedQuantile::Value(value),
        CountedQuantile::Unbounded => McCountedQuantile::Unbounded,
    }
}

/// The landings' center and ellipses: the scatter's 50% and 95%, then the next flight's 95%, with
/// the `unbraked` flights [`fly`] counted.
fn landing(
    run: &Run,
    separates: bool,
    unbraked: usize,
) -> Result<McLanding, hpr::hpr_analysis::AnalysisError> {
    let scatter = run.landing()?;
    let center = scatter.mean();
    let mut ellipses = Vec::new();
    for (kind, ellipse) in [
        (EllipseKind::Scatter, scatter.ellipse(0.5)?),
        (EllipseKind::Scatter, scatter.ellipse(0.95)?),
        (EllipseKind::NextFlight, scatter.prediction_ellipse(0.95)?),
    ] {
        if let Some(ellipse) = ellipse {
            ellipses.push(ellipse_out(kind, &ellipse, &scatter));
        }
    }
    Ok(McLanding {
        separates,
        count: scatter.count(),
        unbraked,
        not_landed_up_to: up_to(run.samples.len() - scatter.count(), run.samples.len()),
        center_east_m: center.map(|c| c[0]),
        center_north_m: center.map(|c| c[1]),
        ellipses,
    })
}

/// An ellipse as the output states it: for a plain one, with the share of the next flight it
/// holds (#1253). It was drawn from `scatter`, so its share's lower bound counts each landing
/// against the ellipse of the others ([`Scatter::share_inside_own`]).
fn ellipse_out(kind: EllipseKind, ellipse: &Ellipse, scatter: &Scatter) -> McEllipse {
    let share = scatter.share_inside_own(ellipse);
    let next_flight_share = match kind {
        EllipseKind::Scatter => gaussian_scale(ellipse.level)
            .and_then(|scale| prediction_level(scale, scatter.count()))
            .ok(),
        EllipseKind::NextFlight => None,
    };
    McEllipse {
        kind,
        level: ellipse.level,
        center_east_m: ellipse.center_east_m,
        center_north_m: ellipse.center_north_m,
        semi_major_m: ellipse.semi_major_m,
        semi_minor_m: ellipse.semi_minor_m,
        major_heading_deg: ellipse.major_heading_rad.to_degrees(),
        inside: share.map_or(0.0, |share| share.low),
        inside_at_least: share.map_or(0.0, |share| share.low_bound),
        next_flight_share,
    }
}

/// Each envelope flag the flown samples raise (`raised`), or each that none raises, in the flags'
/// order, with how many raise it, the failed flights that may have, and the share's one-sided 95%
/// upper bound with every failed flight counted as raising it (issue 1260).
fn flags(run: &Run, raised: bool) -> Vec<McFlag> {
    let mut counts = [0_usize; FlagKind::ALL.len()];
    for summary in run.samples.iter().filter_map(|sample| sample.summary()) {
        for flag in summary.envelope_flags() {
            let flag = sim::flag_kind(&flag);
            if let Some(at) = FlagKind::ALL.iter().position(|each| *each == flag) {
                counts[at] += 1;
            }
        }
    }
    let failed = run.failed().count();
    let tried = run.samples.len();
    FlagKind::ALL
        .iter()
        .zip(counts)
        .filter(|(_, flights)| (*flights > 0) == raised)
        .map(|(&flag, flights)| McFlag {
            flag,
            flights,
            failed,
            up_to: Share::of(flights, failed, tried).map_or(1.0, |share| share.high_bound),
        })
        .collect()
}

/// The known issues `tally` counted over `run`, beside those the `nominal` flight meets (#1264).
fn issue_counts(tally: IssueTally, nominal: &hpr::Flight, run: &Run) -> Vec<McIssueCount> {
    let apogee_s = |count: &IssueCount| {
        // The figures are the nominal flight's, or the first that meets the issue's.
        let summary = if count.nominal {
            nominal.summary()
        } else {
            let first = usize::try_from(count.first_flight?).ok()?;
            run.samples.get(first)?.summary()?
        };
        Some(summary.apogee.as_ref()?.time_s)
    };
    tally
        .counts(nominal.issue_warnings(), run)
        .into_iter()
        .map(|count| McIssueCount {
            warning: sim::issue_document(&count.warning, apogee_s(&count)),
            nominal: count.nominal,
            flights: count.flights,
            failed: count.unread,
            up_to: count.up_to,
            first_flight: count.first_flight,
        })
        .collect()
}

/// The flown samples unstable under power with the margin read at its low end: a motor burns while the
/// low end of the static margin, or of the margin at the flight's own Mach number, is below zero or
/// can't be given, or the margin itself raises a flag. Counted as [`flags`] counts a flag (#730).
fn unstable_at_low_end(run: &Run) -> McFlag {
    let flights = run
        .samples
        .iter()
        .filter_map(|sample| sample.summary())
        .filter(|summary| {
            let flagged = summary
                .envelope_flags()
                .iter()
                .any(|flag| crate::sim_text::is_unstable(sim::flag_kind(flag)));
            [
                summary.min_powered_static_margin_cal,
                summary.min_powered_flight_margin_cal,
            ]
            .into_iter()
            .any(|margin| {
                let low_end = margin.and_then(|least| least.low_end);
                may_be_unstable(flagged, low_end.map(|low| low.value))
            })
        })
        .count();
    let (failed, tried) = (run.failed().count(), run.samples.len());
    McFlag {
        flag: FlagKind::UnstableUnderPower,
        flights,
        failed,
        up_to: Share::of(flights, failed, tried).map_or(1.0, |share| share.high_bound),
    }
}

/// Whether a flight is unstable under power with its margin read at the low end: the margin itself
/// raises a flag, or the low end is below zero or can't be given. `low_end` is `None` with no fin set
/// behind another.
fn may_be_unstable(flagged: bool, low_end: Option<Option<f64>>) -> bool {
    // Written so a NaN counts.
    flagged || low_end.is_some_and(|low| !low.is_some_and(|low| low >= 0.0))
}

#[cfg(test)]
mod tests {
    use hpr::hpr_atmos::{LayeredWind, WindInterpolation, WindLevel};
    use hpr::hpr_core::geodesy::Geodetic;

    use super::*;

    /// Issue #730: a flight counts at the low end when a flag already says it is unstable, when its low
    /// end is below zero, and when none can be given; never for a low end of zero or more.
    #[test]
    fn a_flight_counts_at_the_low_end_on_the_cautious_side() {
        for (flagged, low_end, counts) in [
            (false, None, false),
            (false, Some(Some(0.0)), false),
            (false, Some(Some(-0.001)), true),
            (false, Some(None), true),
            (false, Some(Some(f64::NAN)), true),
            (true, None, true),
            (true, Some(Some(0.5)), true),
        ] {
            assert_eq!(
                may_be_unstable(flagged, low_end),
                counts,
                "{flagged} {low_end:?}"
            );
        }
    }

    /// Issue #730: a run counts a flight unstable at the low end by the margin at its own Mach number
    /// as well as by the static one, and either alone is enough. No flight here raises a flag.
    #[test]
    fn a_run_counts_a_flight_by_the_low_end_of_either_margin() {
        use hpr::hpr_analysis::montecarlo::{FlightInputs, Outcome};
        use hpr::hpr_sim::metrics::LeastLowEnd;

        let rocket = serde_json::from_str(include_str!(
            "../../../validation/designs/synthetic-two-stage-75mm-54mm.json"
        ))
        .unwrap();
        let site = Geodetic::from_degrees(32.99, -106.97, 1400.0).unwrap();
        let inputs = FlightInputs::new(
            rocket,
            "j760-i175",
            hpr::hpr_sim::Environment::standard(site).unwrap(),
            hpr::hpr_sim::Rail::vertical(3.0),
        );
        let mut run = MonteCarlo::new(inputs, Dispersion::default())
            .unwrap()
            .run(1, 1);
        let flight = run.samples.remove(0);
        for (static_cal, flight_cal, counts) in [
            (Some(0.5), Some(0.2), 0),
            (Some(0.5), Some(-0.01), 1),
            (Some(0.5), None, 1),
            (Some(-0.01), Some(0.2), 1),
            (None, Some(0.2), 1),
            (Some(-0.01), Some(-0.01), 1),
        ] {
            let mut sample = flight.clone();
            let Outcome::Flown { summary } = &mut sample.outcome else {
                panic!("it flew: {:?}", flight.outcome)
            };
            summary.max_powered_moment_slope_per_rad = None;
            for (least, low_cal) in [
                (&mut summary.min_powered_static_margin_cal, static_cal),
                (&mut summary.min_powered_flight_margin_cal, flight_cal),
            ] {
                let least = least.as_mut().unwrap();
                least.value = 1.0;
                least.low_end = Some(LeastLowEnd {
                    value: low_cal,
                    time_s: least.time_s,
                    height_above_ground_m: least.height_above_ground_m,
                });
            }
            run.samples = vec![sample];
            assert!(
                flags(&run, true)
                    .iter()
                    .all(|raised| !crate::sim_text::is_unstable(raised.flag)),
                "the margins themselves raise no flag"
            );
            assert_eq!(
                unstable_at_low_end(&run).flights,
                counts,
                "{static_cal:?} {flight_cal:?}"
            );
        }
    }

    /// A run's warning past the top (#1222) gives the highest of its flights, says whether the
    /// nominal one rose past, counts the scattered ones that did, and names those it couldn't
    /// read. A run inside the table, or without a profile, gets none.
    #[test]
    fn a_runs_warning_past_the_top_counts_its_flights() {
        let level = |height_msl_m: f64| WindLevel {
            height_msl_m,
            speed_m_s: 6.0,
            direction_from_rad: 1.0,
        };
        let site = Geodetic::from_degrees(32.99, -106.97, 1400.0).unwrap();
        let environment = hpr::hpr_sim::Environment::standard(site)
            .unwrap()
            .with_wind(
                LayeredWind::new(
                    vec![level(1400.0), level(3000.0)],
                    WindInterpolation::default(),
                )
                .unwrap(),
            );
        // Above the site: the nominal flight to 2,400 m above sea level, under the top; the
        // scattered ones to 3,100, 2,900 and 2,600 m, one past it; one more without an apogee.
        let warnings = beyond_profile_in_run(
            Some("profile.json"),
            &environment,
            1000.0,
            &[1700.0, 1500.0, 1200.0],
            1,
        );
        let [warning] = &warnings[..] else {
            panic!("{warnings:?}")
        };
        assert_eq!(warning.at, "profile.json");
        assert!(
            warning.message.starts_with(
                "the highest of the run's flights rose to 3100 m above sea level, 100 m above \
                 the wind table's highest level at 3000 m;"
            ),
            "{}",
            warning.message
        );
        assert!(
            warning.message.ends_with(
                "; the nominal flight stayed below it, and 1 of the 3 scattered flights with an \
                 apogee did, and 1 more reached none, so their heights went unread"
            ),
            "{}",
            warning.message
        );
        // The nominal flight past it too, and every flight read.
        let warnings =
            beyond_profile_in_run(Some("profile.json"), &environment, 1650.0, &[1700.0], 0);
        assert!(
            warnings[0].message.ends_with(
                "; the nominal flight rose above it, and 1 of the 1 scattered flights with an \
                 apogee did"
            ),
            "{:?}",
            warnings
        );
        // Inside the table, ends included, or without a profile: nothing.
        assert!(
            beyond_profile_in_run(Some("p.json"), &environment, 1600.0, &[1500.0], 0).is_empty()
        );
        assert!(beyond_profile_in_run(None, &environment, 1700.0, &[1700.0], 0).is_empty());
    }
}
