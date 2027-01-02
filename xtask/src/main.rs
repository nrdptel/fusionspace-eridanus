//! Development automation for the hpr-sim workspace, run as `cargo xtask <command>`.
//!
//! Run `cargo xtask help` for the list of commands.

#![allow(
    clippy::print_stdout,
    clippy::print_stderr,
    reason = "a command-line tool reports on the terminal"
)]
#![allow(
    clippy::disallowed_methods,
    clippy::disallowed_types,
    reason = "dev tooling runs cargo and uses the filesystem; it is not part of the pure core"
)]

#[cfg(test)]
mod addresses;
mod aero;
mod aero_base_power;
mod aero_blunt;
mod aero_body;
mod aero_bullet;
mod aero_cone_cylinders;
mod aero_crossflow;
mod aero_drag;
mod aero_finner;
mod aero_finner_drag;
mod aero_fins_in_line;
mod aero_flare;
mod aero_gap;
mod aero_lip;
mod aero_mach;
mod aero_override;
mod aero_roll;
mod apogee_ranges;
mod asymmetries;
mod awareness;
mod benchmark;
mod bias_sensitivity;
mod bindings;
mod census;
mod check_cases;
mod ci_budget;
#[cfg(test)]
mod ci_layout;
mod cli;
mod collection_boost;
mod collection_correction;
mod collection_errors;
#[cfg(test)]
mod conformance;
mod damaged;
mod descent_wind;
mod design_checks;
mod designs;
#[cfg(test)]
mod docs;
mod drag_bands;
mod drag_terms;
mod evidence;
mod examples;
mod features;
mod figures;
mod fit;
mod fixture_flights;
#[cfg(test)]
mod flattering_sort;
#[cfg(test)]
mod flight_log_fetch;
mod flight_residuals;
mod format;
mod format_types;
mod from_boost;
mod gap_split;
#[cfg(test)]
mod gate;
mod ghost;
mod grib2;
mod guides;
mod histories;
#[cfg(test)]
mod lanes;
mod large_angles;
mod layering;
mod logs;
mod mapleaf_flights;
mod motor_catalog;
mod motor_flights;
mod names;
mod nose_line;
mod ork;
mod ork_cli;
mod ork_corpus_flights;
mod ork_curves;
mod ork_export;
mod ork_export_flights;
mod ork_extensions;
mod ork_flights;
mod ork_format;
mod ork_geometry;
mod ork_library_flights;
mod ork_mass;
mod ork_motors;
mod ork_recovery;
mod ork_simulations;
mod ork_supply;
mod predict_first;
mod public_predictions;
#[cfg(test)]
mod python_names;
mod real_flights;
mod records;
mod refs;
#[cfg(test)]
mod release;
mod roadmap;
mod said;
mod scoreboard;
mod site;
mod slice;
mod spelling;
#[cfg(test)]
mod stated;
mod steps;
mod synthetic;
#[cfg(test)]
mod test_programs;
mod tip_off;
mod tip_off_flights;
mod tip_off_model;
mod two_logs;
mod validate;
mod wasm_check;
mod workspace;

use std::process::ExitCode;
use xtask_voice::voice;

const USAGE_TEMPLATE: &str = "\
Usage: cargo xtask <command> [args]

Commands:
  wasm-check [cargo args]  Check the crate layering rules, and that the pure-core crates
                           build for wasm32-unknown-unknown. Extra arguments (for example
                           --locked) are passed on to `cargo check`.
{REFS}
{DESIGNS}
{DESIGN_CHECKS}
{AERO}
{ROLL_DREV}
{CHECK_CASES}
{TIP_OFF}
{TIP_OFF_MODEL}
{TIP_OFF_FLIGHTS}
{LARGE_ANGLES}
{ASYMMETRIES}
{VALIDATE}
{CENSUS}
{CI_BUDGET}
{SCOREBOARD}
{CLI}
{SITE}
{SITE_MATH}
{SPELLING}
{EXAMPLES}
{FIGURES}
{GUIDES}
{EVIDENCE}
{FORMAT}
{BINDINGS}
{GRIB2}
{ORK}
{ORK_FLIGHTS}
{ORK_CLI}
{ORK_CURVES}
{ORK_EXPORT_FLIGHTS}
{FIXTURE_FLIGHTS}
{LOGS}
{SYNTHETIC}
{FIT}
{TWO_LOGS}
{GHOST}
{REAL_FLIGHTS}
{DESCENT_WIND}
{APOGEE_RANGES}
{PUBLIC_PREDICTIONS}
{BENCHMARK}
{MAPLEAF_FLIGHTS}
{RECORDS}
{AWARENESS}
{ROADMAP_CURRENT}
{MOTOR_CATALOG}
{NAMES}
{VOICE}
  help                     Print this message.";

fn usage() -> String {
    USAGE_TEMPLATE
        .replace("{REFS}", refs::USAGE)
        .replace("{DESIGNS}", designs::USAGE)
        .replace("{DESIGN_CHECKS}", design_checks::USAGE)
        .replace("{AERO}", aero::USAGE)
        .replace("{ROLL_DREV}", aero_roll::USAGE)
        .replace("{CHECK_CASES}", check_cases::USAGE)
        .replace("{TIP_OFF}", tip_off::USAGE)
        .replace("{TIP_OFF_MODEL}", tip_off_model::USAGE)
        .replace("{TIP_OFF_FLIGHTS}", tip_off_flights::USAGE)
        .replace("{LARGE_ANGLES}", large_angles::USAGE)
        .replace("{ASYMMETRIES}", asymmetries::USAGE)
        .replace("{VALIDATE}", validate::USAGE)
        .replace("{CENSUS}", census::USAGE)
        .replace("{CI_BUDGET}", ci_budget::USAGE)
        .replace("{SCOREBOARD}", scoreboard::USAGE)
        .replace("{CLI}", cli::USAGE)
        .replace("{SITE}", site::USAGE)
        .replace("{SITE_MATH}", site::math::USAGE)
        .replace("{SPELLING}", spelling::USAGE)
        .replace("{EXAMPLES}", examples::USAGE)
        .replace("{FIGURES}", figures::USAGE)
        .replace("{GUIDES}", guides::USAGE)
        .replace("{EVIDENCE}", evidence::USAGE)
        .replace("{FORMAT}", format::USAGE)
        .replace("{BINDINGS}", bindings::USAGE)
        .replace("{GRIB2}", grib2::USAGE)
        .replace("{ORK}", ork::USAGE)
        .replace("{ORK_FLIGHTS}", ork_flights::USAGE)
        .replace("{ORK_CLI}", ork_cli::USAGE)
        .replace("{ORK_CURVES}", ork_curves::USAGE)
        .replace("{ORK_EXPORT_FLIGHTS}", ork_export_flights::USAGE)
        .replace("{FIXTURE_FLIGHTS}", fixture_flights::USAGE)
        .replace("{LOGS}", logs::USAGE)
        .replace("{SYNTHETIC}", synthetic::USAGE)
        .replace("{FIT}", fit::USAGE)
        .replace("{TWO_LOGS}", two_logs::USAGE)
        .replace("{GHOST}", ghost::USAGE)
        .replace("{REAL_FLIGHTS}", real_flights::USAGE)
        .replace("{DESCENT_WIND}", descent_wind::USAGE)
        .replace("{APOGEE_RANGES}", apogee_ranges::USAGE)
        .replace("{PUBLIC_PREDICTIONS}", public_predictions::USAGE)
        .replace("{BENCHMARK}", benchmark::USAGE)
        .replace("{MAPLEAF_FLIGHTS}", mapleaf_flights::USAGE)
        .replace("{RECORDS}", records::USAGE)
        .replace("{AWARENESS}", awareness::USAGE)
        .replace("{ROADMAP_CURRENT}", roadmap::CURRENT_USAGE)
        .replace("{MOTOR_CATALOG}", motor_catalog::USAGE)
        .replace("{NAMES}", names::USAGE)
        .replace("{VOICE}", voice::USAGE)
}

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let result = match args.next().as_deref() {
        Some("wasm-check") => wasm_check::run(&args.collect::<Vec<_>>()),
        Some("refs") => refs::run(&args.collect::<Vec<_>>()),
        Some("designs") => designs::run(&args.collect::<Vec<_>>()),
        Some("design-checks") => design_checks::run(&args.collect::<Vec<_>>()),
        Some("aero") => aero::run(&args.collect::<Vec<_>>()),
        Some("roll-drev") => aero_roll::run_drev(&args.collect::<Vec<_>>()),
        Some("check-cases") => check_cases::run(&args.collect::<Vec<_>>()),
        Some("tip-off") => tip_off::run(&args.collect::<Vec<_>>()),
        Some("tip-off-model") => tip_off_model::run(&args.collect::<Vec<_>>()),
        Some("tip-off-flights") => tip_off_flights::run(&args.collect::<Vec<_>>()),
        Some("large-angles") => large_angles::run(&args.collect::<Vec<_>>()),
        Some("asymmetries") => asymmetries::run(&args.collect::<Vec<_>>()),
        Some("validate") => validate::run(&args.collect::<Vec<_>>()),
        Some("census") => census::run(&args.collect::<Vec<_>>()),
        Some("ci-budget") => ci_budget::run(&args.collect::<Vec<_>>()),
        Some("scoreboard") => scoreboard::run(&args.collect::<Vec<_>>()),
        Some("cli") => cli::run(&args.collect::<Vec<_>>()),
        Some("site") => site::run(&args.collect::<Vec<_>>()),
        Some("site-math") => site::math::run(&args.collect::<Vec<_>>()),
        Some("spelling") => spelling::run(&args.collect::<Vec<_>>()),
        Some("examples") => examples::run(&args.collect::<Vec<_>>()),
        Some("figures") => figures::run(&args.collect::<Vec<_>>()),
        Some("guides") => guides::run(&args.collect::<Vec<_>>()),
        Some("evidence") => evidence::run(&args.collect::<Vec<_>>()),
        Some("format") => format::run(&args.collect::<Vec<_>>()),
        Some("bindings") => bindings::run(&args.collect::<Vec<_>>()),
        Some("grib2-values") => grib2::run(&args.collect::<Vec<_>>()),
        Some("ork") => ork::run(&args.collect::<Vec<_>>()),
        Some("ork-flights") => ork_flights::run(&args.collect::<Vec<_>>()),
        Some("ork-cli") => ork_cli::run(&args.collect::<Vec<_>>()),
        Some("ork-curves") => ork_curves::run(&args.collect::<Vec<_>>()),
        Some("ork-export-flights") => ork_export_flights::run(&args.collect::<Vec<_>>()),
        Some("fixture-flights") => fixture_flights::run(&args.collect::<Vec<_>>()),
        Some("real-flights") => real_flights::run(&args.collect::<Vec<_>>()),
        Some("descent-wind") => descent_wind::run(&args.collect::<Vec<_>>()),
        Some("apogee-ranges") => apogee_ranges::run(&args.collect::<Vec<_>>()),
        Some("public-predictions") => public_predictions::run(&args.collect::<Vec<_>>()),
        Some("benchmark") => benchmark::run(&args.collect::<Vec<_>>()),
        Some("mapleaf-flights") => mapleaf_flights::run(&args.collect::<Vec<_>>()),
        Some("logs") => logs::run(&args.collect::<Vec<_>>()),
        Some("fit") => fit::run(&args.collect::<Vec<_>>()),
        Some("synthetic") => synthetic::run(&args.collect::<Vec<_>>()),
        Some("two-logs") => two_logs::run(&args.collect::<Vec<_>>()),
        Some("ghost") => ghost::run(&args.collect::<Vec<_>>()),
        Some("records") => records::run(&args.collect::<Vec<_>>()),
        Some("awareness") => awareness::run(&args.collect::<Vec<_>>()),
        Some("roadmap-current") => roadmap::run_current(&args.collect::<Vec<_>>()),
        Some("motor-catalog") => motor_catalog::run(&args.collect::<Vec<_>>()),
        Some("names") => names::run(&args.collect::<Vec<_>>()),
        Some("voice") => voice::run(&args.collect::<Vec<_>>()),
        Some("help" | "-h" | "--help") => {
            println!("{}", usage());
            Ok(())
        }
        Some(other) => Err(format!("unknown command `{other}`\n\n{}", usage())),
        None => Err(format!("no command given\n\n{}", usage())),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::FAILURE
        }
    }
}
