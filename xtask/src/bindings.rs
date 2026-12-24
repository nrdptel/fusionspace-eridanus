//! `cargo xtask bindings`: what the C interface and the WebAssembly package are made of besides
//! their Rust, and the checks that each flies the reference flight (M4.4).
//!
//! It writes, each from one source so none can drift from it:
//!
//! - `crates/hpr-ffi/include/hpr.h`, the C header, from the crate's `abi` module ([`header`]).
//! - The JSON Schemas of a flight request and its report, from `hpr::request`'s types.
//! - `crates/hpr-wasm/src/types.d.ts`, the same types in TypeScript, from those schemas.
//! - `crates/hpr-ffi/examples/calisto.json`, the request both examples fly: RocketPy's Calisto as
//!   the validation suite flies it, from the suite's reference and design.
//!
//! `--c` compiles and runs the C examples, and `--node` builds the npm package, type-checks its test
//! and runs it, and the package's example, in Node.js. Both fly the reference flight and print one
//! table, `calisto.output.txt`, held to the text committed, and so do the two short examples the
//! guide's page shows (`fly.output.txt`).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use hpr::request::{
    DesignInput, DragTableInput, FlightRequest, GravityInput, ParachuteInput, RailInput,
    RecordInput, SiteInput, TriggerInput, WindInput,
};
use serde_json::Value;

use crate::workspace;

mod header;
mod package;
#[cfg(test)]
mod tests;

/// The command's lines in `cargo xtask help`.
pub const USAGE: &str = "  \
bindings [--check|--c|--package|--node]
                           Write the C header (crates/hpr-ffi/include/hpr.h), the flight
                           request's and report's JSON Schemas (schema/bindings/), their
                           TypeScript types and the examples' request. --check fails if any
                           is stale. --c compiles and runs the C examples, with this system's
                           C compiler, and holds what they print to the committed output.
                           --package builds the npm package into target/npm/hpr, with the
                           wasm-bindgen program at Cargo.lock's version. --node builds it,
                           type-checks its test with tsc, and runs it and the
                           package's example in Node.js.";

/// The C header, from the root.
const HEADER: &str = "crates/hpr-ffi/include/hpr.h";
/// The module the header is written from.
const ABI: &str = "crates/hpr-ffi/src/abi.rs";
/// The TypeScript types, from the root.
const TYPES: &str = "crates/hpr-wasm/src/types.d.ts";
/// The C example that flies the reference flight and holds it to RocketPy's numbers, from the root.
const C_EXAMPLE: &str = "crates/hpr-ffi/examples/calisto.c";
/// The short C example the guide's page shows, from the root.
const C_SHORT: &str = "crates/hpr-ffi/examples/fly.c";
/// The request the examples fly, from the root.
const REQUEST: &str = "crates/hpr-ffi/examples/calisto.json";
/// What the reference flight's examples print, from the root.
const OUTPUT: &str = "crates/hpr-ffi/examples/calisto.output.txt";
/// What the short examples print, from the root.
const SHORT_OUTPUT: &str = "crates/hpr-ffi/examples/fly.output.txt";
/// The suite's reference flights, from the root.
const REFERENCE: &str = "validation/fixtures/flight/rocketpy-whole-flight.json";
/// The reference flight both examples fly.
const CASE: &str = "calisto-tests-motor-at-minus-1.373";

/// Runs the command.
pub fn run(args: &[String]) -> Result<(), String> {
    let root = crate::designs::root()?;
    match args {
        [] => write_all(&root),
        [flag] if flag == "--check" => check_all(&root),
        [flag] if flag == "--c" => run_c_example(&root),
        [flag] if flag == "--package" => package::build(&root).map(|_| ()),
        [flag] if flag == "--node" => package::test(&root),
        _ => Err(format!("unknown arguments {args:?}\n\n{USAGE}")),
    }
}

/// Every file the command writes, from the root, with its text.
fn outputs(root: &Path) -> Result<Vec<(&'static str, String)>, String> {
    let request = hpr::request::request_schema();
    let report = hpr::request::report_schema();
    let types = crate::format_types::typescript_types(&[
        ("FlightRequest", &request),
        ("FlightReport", &closed(&report)),
    ])?;
    Ok(vec![
        (HEADER, header::header(&read(root, ABI)?)?),
        (
            "schema/bindings/flight-request.schema.json",
            pretty(&request)?,
        ),
        (
            "schema/bindings/flight-report.schema.json",
            pretty(&report)?,
        ),
        (TYPES, types),
        (REQUEST, pretty(&calisto(root)?)?),
    ])
}

fn write_all(root: &Path) -> Result<(), String> {
    for (path, text) in outputs(root)? {
        let full = root.join(path);
        if let Some(dir) = full.parent() {
            fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        }
        fs::write(&full, text).map_err(|e| format!("{path}: {e}"))?;
        println!("bindings: wrote {path}");
    }
    Ok(())
}

fn check_all(root: &Path) -> Result<(), String> {
    let stale: Vec<&str> = outputs(root)?
        .into_iter()
        .filter(|(path, text)| fs::read_to_string(root.join(path)).ok().as_ref() != Some(text))
        .map(|(path, _)| path)
        .collect();
    if stale.is_empty() {
        println!("bindings: the header, the schemas, the types and the request are current");
        Ok(())
    } else {
        Err(format!(
            "stale: {}; run `cargo xtask bindings` and commit the result",
            stale.join(", ")
        ))
    }
}

/// `schema` with every object that names its keys closed to others, as a report is written: the
/// TypeScript generator takes no other kind. The published schema stays open, so that a later
/// version can add a key.
fn closed(schema: &Value) -> Value {
    match schema {
        Value::Object(map) => {
            let mut map: serde_json::Map<String, Value> = map
                .iter()
                .map(|(key, value)| (key.clone(), closed(value)))
                .collect();
            if map.get("properties").is_some_and(Value::is_object) {
                map.insert("additionalProperties".to_owned(), Value::Bool(false));
            }
            Value::Object(map)
        }
        Value::Array(items) => Value::Array(items.iter().map(closed).collect()),
        other => other.clone(),
    }
}

/// `value` as committed: two-space indents and a final newline.
fn pretty(value: &impl serde::Serialize) -> Result<String, String> {
    let mut text = serde_json::to_string_pretty(value).map_err(|e| e.to_string())?;
    text.push('\n');
    Ok(text)
}

fn read(root: &Path, path: &str) -> Result<String, String> {
    fs::read_to_string(root.join(path)).map_err(|e| format!("{path}: {e}"))
}

/// RocketPy's Calisto as the validation suite flies it (`validation/cases/`, ADR-015), as a
/// request: the reference's own site, wind, rail, drag and parachutes, and the suite's design.
fn calisto(root: &Path) -> Result<FlightRequest, String> {
    let reference: Value =
        serde_json::from_str(&read(root, REFERENCE)?).map_err(|e| format!("{REFERENCE}: {e}"))?;
    let case = reference["cases"]
        .as_array()
        .and_then(|cases| cases.iter().find(|case| case["name"] == CASE))
        .ok_or_else(|| format!("{REFERENCE} has no case {CASE}"))?;
    let number = |pointer: &str| {
        case.pointer(pointer)
            .and_then(Value::as_f64)
            .ok_or_else(|| format!("{REFERENCE}: {CASE} has no number at {pointer}"))
    };
    let design = case["design"].as_str().ok_or("the case names no design")?;
    let rocket: hpr::hpr_design::Rocket =
        serde_json::from_str(&read(root, design)?).map_err(|e| format!("{design}: {e}"))?;
    let (u, v) = (
        number("/environment/wind_u")?,
        number("/environment/wind_v")?,
    );
    let rows = case
        .pointer("/drag/cd0_vs_mach")
        .cloned()
        .ok_or("the case has no drag curve")?;
    let rows: Vec<[f64; 2]> = serde_json::from_value(rows).map_err(|e| e.to_string())?;
    let mut request = FlightRequest {
        design: DesignInput::Rocket(Box::new(rocket)),
        configuration: Some("example".to_owned()),
        site: SiteInput {
            latitude_deg: number("/environment/latitude_deg")?,
            longitude_deg: number("/environment/longitude_deg")?,
            elevation_m: number("/environment/elevation_m")?,
            gravity: GravityInput::VerticalTaylor,
        },
        // RocketPy gives the way the wind blows, east and north; a request, where it comes from.
        // Rounded far below what moves the flight, so that every platform writes the same request.
        wind: Some(WindInput {
            speed_m_s: rounded(u.hypot(v), 1e9),
            from_deg: rounded((-u).atan2(-v).to_degrees().rem_euclid(360.0), 1e9),
        }),
        rail: RailInput {
            length_m: number("/rail/rail_length_m")?,
            inclination_deg: number("/rail/inclination_deg")?,
            heading_deg: number("/rail/heading_deg")?,
            // RocketPy 1.13.0 frees the rocket with no turn.
            tip_off: false,
        },
        parachutes: Some(Vec::new()),
        drag_table: Some(DragTableInput {
            power_off: rows,
            power_on: None,
            reference_diameter_m: Some(2.0 * number("/drag/reference_radius_m")?),
        }),
        record: Some(RecordInput {
            interval_s: Some(0.05),
        }),
    };
    // RocketPy flies one parachute at a time, the last to open, so the drogue is cut away when the
    // main opens. Its heights are the dry center of mass's above where that point starts, so the
    // main opens that much higher above the ground here.
    let start_m = dry_start_m(&request)?;
    request.parachutes = Some(vec![
        ParachuteInput {
            name: "drogue".to_owned(),
            cd_s_m2: Some(number("/devices/0/cd_s_m2")?),
            diameter_m: None,
            canopy: None,
            drag_coefficient: None,
            trigger: TriggerInput::Apogee {},
            lag_s: number("/devices/0/lag_s")?,
            released_by: Some(1),
        },
        ParachuteInput {
            name: "main".to_owned(),
            cd_s_m2: Some(number("/devices/1/cd_s_m2")?),
            diameter_m: None,
            canopy: None,
            drag_coefficient: None,
            trigger: TriggerInput::Altitude {
                height_above_ground_m: number("/devices/1/trigger/height_m")? + start_m,
            },
            lag_s: number("/devices/1/lag_s")?,
            released_by: None,
        },
    ]);
    Ok(request)
}

/// How high the rocket's dry center of mass stands above the ground on the rail, m, to the
/// millimeter, so that every platform writes the same request.
fn dry_start_m(request: &FlightRequest) -> Result<f64, String> {
    let DesignInput::Rocket(design) = &request.design else {
        return Err("the reference flight's design is a rocket alone".to_owned());
    };
    let configuration = request.configuration.as_deref().unwrap_or_default();
    let rocket =
        hpr::Rocket::from_design((**design).clone(), configuration).map_err(|e| e.to_string())?;
    // Long after the burnout, so with no propellant left.
    let dry_m = rocket
        .mass_properties(1.0e6)
        .map_err(|e| e.to_string())?
        .cg_m;
    let flown = request.fly().map_err(|e| e.to_string())?;
    let first = |name: &str| {
        flown
            .recording
            .column(name)
            .and_then(|values| values.first().copied())
            .ok_or_else(|| format!("the recording has no {name}"))
    };
    let attitude = hpr::hpr_core::DQuat::from_xyzw(
        first("attitude_x")?,
        first("attitude_y")?,
        first("attitude_z")?,
        first("attitude_w")?,
    );
    let height_m = first("position_up_m")? + (attitude * dry_m).z;
    Ok(rounded(height_m, 1000.0))
}

/// `value` to the nearest `1 / parts`.
fn rounded(value: f64, parts: f64) -> f64 {
    (value * parts).round() / parts
}

/// Builds the shared library and the C examples, runs them, and holds what they print to the output
/// committed. The header must also compile as C++, without a warning.
fn run_c_example(root: &Path) -> Result<(), String> {
    check_all(root)?;
    let library = build_library(root)?;
    let dir = root.join("target/c-example");
    fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let include = root.join("crates/hpr-ffi/include");
    let compiler = |cpp: bool| {
        let host = host()?;
        cc::Build::new()
            .cpp(cpp)
            .host(&host)
            .target(&host)
            .opt_level(1)
            .out_dir(&dir)
            .cargo_metadata(false)
            .try_get_compiler()
            .map_err(|e| format!("no C compiler: {e}"))
    };

    let cpp_source = dir.join("header.cpp");
    fs::write(
        &cpp_source,
        "#include \"hpr.h\"\nint main() { return HPR_OK; }\n",
    )
    .map_err(|e| e.to_string())?;
    let cpp = compiler(true)?;
    let mut command = cpp.to_command();
    command.current_dir(&dir).arg("-I").arg(&include);
    if cpp.is_like_msvc() {
        command.args(["/W4", "/WX", "/c"]);
    } else {
        command.args([
            "-std=c++11",
            "-Wall",
            "-Wextra",
            "-pedantic",
            "-Werror",
            "-c",
        ]);
    }
    succeed(command.arg(&cpp_source), "compile the header as C++")?;

    let c = compiler(false)?;
    if cfg!(windows) {
        // Windows looks for a library beside the program.
        fs::copy(library.join("hpr_ffi.dll"), dir.join("hpr_ffi.dll"))
            .map_err(|e| e.to_string())?;
    }
    // Every example that prints something else, not only the first: a change to the physics moves both.
    let mut moved = Vec::new();
    for (source, name, output) in [
        (C_EXAMPLE, "calisto", OUTPUT),
        (C_SHORT, "fly", SHORT_OUTPUT),
    ] {
        let program = dir.join(format!("{name}{}", std::env::consts::EXE_SUFFIX));
        let mut command = c.to_command();
        command.current_dir(&dir).arg("-I").arg(&include);
        if c.is_like_msvc() {
            // Without the define, this compiler warns of the standard `fopen`.
            command
                .args(["/W4", "/WX", "/D_CRT_SECURE_NO_WARNINGS"])
                .arg(root.join(source))
                .arg(library.join("hpr_ffi.dll.lib"))
                .arg("/link")
                .arg(format!("/OUT:{}", program.display()));
        } else {
            command
                .args(["-std=c99", "-Wall", "-Wextra", "-pedantic", "-Werror"])
                .arg(root.join(source))
                .arg("-o")
                .arg(&program)
                .arg("-L")
                .arg(&library)
                .arg("-lhpr_ffi")
                .arg(format!("-Wl,-rpath,{}", library.display()))
                .arg("-lm");
        }
        succeed(&mut command, &format!("compile {source}"))?;
        let printed = succeed(
            Command::new(&program).arg(root.join(REQUEST)),
            &format!("run {source}"),
        )?;
        match same_output(root, output, &printed) {
            Ok(()) => println!("bindings: {source} printed what {output} says"),
            Err(why) => moved.push(why),
        }
    }
    if moved.is_empty() {
        Ok(())
    } else {
        Err(moved.join("\n"))
    }
}

/// Holds what an example printed to the text committed at `output`.
fn same_output(root: &Path, output: &str, printed: &str) -> Result<(), String> {
    let printed = printed.replace("\r\n", "\n");
    if read(root, output)?.replace("\r\n", "\n") == printed {
        return Ok(());
    }
    Err(format!(
        "the example doesn't print what {output} says; if the change is meant, write this there, \
         and update the page that quotes it:\n{printed}"
    ))
}

/// Builds the C library, optimized, and returns the folder it is in.
fn build_library(root: &Path) -> Result<PathBuf, String> {
    let mut command = Command::new(workspace::cargo());
    command.current_dir(root).args([
        "build",
        "--release",
        "--locked",
        "--quiet",
        "--package",
        "hpr-ffi",
    ]);
    succeed(&mut command, "build the C library")?;
    Ok(target_dir(root)?.join("release"))
}

/// Cargo's target folder, wherever its settings put it.
fn target_dir(root: &Path) -> Result<PathBuf, String> {
    let metadata = succeed(
        Command::new(workspace::cargo()).current_dir(root).args([
            "metadata",
            "--format-version",
            "1",
            "--no-deps",
        ]),
        "ask cargo for its target folder",
    )?;
    let metadata: Value = serde_json::from_str(&metadata).map_err(|e| e.to_string())?;
    metadata["target_directory"]
        .as_str()
        .map(PathBuf::from)
        .ok_or_else(|| "cargo metadata names no target_directory".to_owned())
}

/// This machine's target triple, as `rustc` names it.
fn host() -> Result<String, String> {
    let version = succeed(Command::new("rustc").arg("-vV"), "ask rustc for its host")?;
    version
        .lines()
        .find_map(|line| line.strip_prefix("host: "))
        .map(str::to_owned)
        .ok_or_else(|| "rustc -vV names no host".to_owned())
}

/// Runs `command`, which must succeed, and returns what it printed. `what` says what it was for.
fn succeed(command: &mut Command, what: &str) -> Result<String, String> {
    let output = command
        .output()
        .map_err(|e| format!("could not {what}: {:?}: {e}", command.get_program()))?;
    let printed = String::from_utf8_lossy(&output.stdout).into_owned();
    if output.status.success() {
        return Ok(printed);
    }
    Err(format!(
        "could not {what} ({}):\n{printed}{}",
        output.status,
        String::from_utf8_lossy(&output.stderr)
    ))
}
