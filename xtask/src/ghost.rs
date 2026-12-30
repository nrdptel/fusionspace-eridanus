//! `cargo xtask ghost`: writes ghost files ([`hpr_flightdata::ghost`]) from an invented flight and
//! from every real flight log in RocketPy's repository, then has outside readers read them back
//! (`validation/oracles/ghost/read_back.mjs`; [M7.2g][m7-2g], [ADR-313][adr-313]).
//!
//! The logs are fetched into `refs/` and never committed; CI holds the invented flights only, as
//! ADR-280 planned. Two of those are laid beside a simulated flight, by `hpr analyze --ghost` with
//! a design ([#1091][i1091], [ADR-480][adr-480]): one log with a liftoff and a track, and one with
//! neither. The real logs `real-flights` compared first each get one too, flown as
//! `flight-residuals` flies it, so no prediction is laid beside a log before it is published. The report, `validation/reports/ghost-files.md`, holds counts and heights
//! computed from the public logs. Needs `node` and `npm`, and the network the first time.
//!
//! [m7-2g]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions-and-roadmap.md#m7-2g
//! [adr-313]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0313-ghost-files.md
//! [i1091]: https://github.com/nrdptel/fusionspace-eridanus/issues/1091
//! [adr-480]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0480-a-simulated-track-in-a-ghost-file.md

use std::fmt::Write as _;
use std::fs;
use std::path::Path;
use std::process::Command;

use hpr_flightdata::custom;
use hpr_flightdata::ghost::{self, ClockFrom, Ghost, Input, PadFrom, UpFrom};
use hpr_flightdata::import;
use hpr_flightdata::log::FlightLog;
use hpr_flightdata::readings;
use hpr_forensics::ghost::{SimulatedFlight, build};
use hpr_validate::real_flight::{ERA5_CREDIT, FLIGHTS, RealFlight};

use crate::flight_residuals;

pub const USAGE: &str = "\
ghost [--check] [--invented]

Writes each ghost file's JSON, CZML and glTF to a scratch folder and reads them back with outside
readers (node, validation/oracles/ghost). Rewrites validation/reports/ghost-files.md.

--check     fails if the report differs, and if refs/rocketpy isn't fetched
--invented  only the invented flights, which need no refs/ and write no report (CI)";

const REPORT: &str = "validation/reports/ghost-files.md";
const ORACLE: &str = "validation/oracles/ghost";
const MAPPINGS: &str = "validation/fixtures/logs/rocketpy-mappings";
const ROCKETS: &str = "refs/rocketpy/data/rockets";
const TRACKED: &str = "validation/fixtures/logs/ghost/invented-tracked.csv";
const UNIX_CLOCK: &str = "validation/fixtures/logs/ghost/invented-unix-clock.csv";
const SECOND_BOARD: &str = "validation/fixtures/logs/two-logs/second-board.csv";
/// The invented logs a simulated flight is laid beside, each with what its ghost file is called
/// here, and the wind they were made in (`validation/fixtures/logs/ghost/make_simulated.py`). The
/// late one gets no site, as a person with an altimeter alone would give none.
const SIMULATED: [(&str, &str); 2] = [
    (
        "invented-simulated",
        "validation/fixtures/logs/ghost/level-1-tracked.csv",
    ),
    (
        "invented-simulated-late",
        "validation/fixtures/logs/ghost/level-1-late.csv",
    ),
];
const LAUNCH: [&str; 4] = ["--wind", "3", "--wind-from", "250"];
const DESIGN: &str = "validation/fixtures/ork/guides/level-1.ork";

/// Every real flight log in RocketPy's repository with an altitude or a GNSS track, its path under
/// `refs/rocketpy/data/rockets`, and whether a mapping states its columns: its own header doesn't.
pub const ROCKETPY_LOGS: [(&str, bool); 22] = [
    ("NDRT_2020/ndrt_2020_flight_data.csv", false),
    ("andromeda/flight_data.csv", false),
    ("juno3/cots_altimeter.csv", false),
    (
        "prometheus/2022-06-24-serial-5115-flight-0001-TeleMetrum.csv",
        false,
    ),
    (
        "prometheus/2022-06-24-serial-6583-flight-0003-TeleMega.csv",
        false,
    ),
    ("EPFL_Bella_Lui/bella_lui_flight_data_filtered.csv", true),
    ("astg/altimeter_halcyon.csv", true),
    ("astg/gnss_halcyon.csv", true),
    ("astra/flight_data.csv", true),
    ("camoes/flight_data.csv", true),
    ("camoes/gnss_flight.csv", true),
    ("erebus11/flight_data_filtered.csv", true),
    ("genesis/flight_data_faraday.csv", true),
    ("genesis/gnss_faraday.csv", true),
    ("hedy/cats_tust/filteredDataInfo.csv", true),
    ("hedy/cats_tust/flightInfo.csv", true),
    ("hedy/cats_tust/gnssInfo.csv", true),
    ("juno3/cots_GNSS.csv", true),
    ("juno3/srad_telemetry.csv", true),
    ("lince/main_data.csv", true),
    ("polito/altimeter_cavour.csv", true),
    ("valkyrie/flightInfo_merged.csv", true),
];

/// Every other table in that folder, by name, so a table RocketPy adds fails
/// `the_list_is_every_flight_log_rocketpy_holds` until someone reads it: its drag, thrust, mass,
/// tank and weather curves, `camoes/actuation.csv` (an air brake's commands), and
/// `hedy/cats_tust`'s `baro.csv` and `imu.csv` (no altitude or track).
#[cfg(test)]
const NOT_FLIGHT_LOGS: [&str; 45] = [
    "andromeda/drag_coefficient.csv",
    "andromeda/thrust_curve.csv",
    "astg/DragCoeffOR_off.csv",
    "astg/DragCoeffOR_on.csv",
    "astra/drag_coefficient.csv",
    "berkeley/ExampleTankGasMassData.csv",
    "berkeley/ExampleTankLiquidMassData.csv",
    "berkeley/Test135GasMass.csv",
    "berkeley/Test135LoxMass.csv",
    "berkeley/drag.csv",
    "berkeley/loxMFR.csv",
    "berkeley/loxMass.csv",
    "berkeley/loxUllage.csv",
    "berkeley/pressurantMass.csv",
    "berkeley/pressurantMassFiltered.csv",
    "berkeley/test124_Lox_Volume.csv",
    "berkeley/test124_Pressurant_PT.csv",
    "berkeley/test124_Propane_Volume.csv",
    "berkeley/test124_Thrust_Curve.csv",
    "calisto/air_brakes_cd.csv",
    "calisto/powerOffDragCurve.csv",
    "calisto/powerOnDragCurve.csv",
    "camoes/actuation.csv",
    "camoes/drag_airbrakes.csv",
    "camoes/drag_coefficient_power_off.csv",
    "camoes/drag_coefficient_power_on.csv",
    "camoes/thrust_source.csv",
    "defiance/DragCurve.csv",
    "defiance/Thrust_curve.csv",
    "erebus11/drag_curve.csv",
    "erebus11/thrust_source.csv",
    "genesis/drag_coefficient_power_off.csv",
    "genesis/drag_coefficient_power_on.csv",
    "hedy/cats_tust/baro.csv",
    "hedy/cats_tust/imu.csv",
    "hedy/hedy_power_off_drag.csv",
    "hedy/hedy_power_on_drag.csv",
    "hedy/hedy_thrust_euroc_launch.csv",
    "juno3/drag_curve.csv",
    "lince/drag_coefficient_power_off.csv",
    "lince/drag_coefficient_power_on.csv",
    "polito/drag_coefficient_power_off.csv",
    "polito/drag_coefficient_power_on.csv",
    "valetudo/Cd_PowerOff_RASAero.csv",
    "valetudo/Cd_PowerOn_RASAero.csv",
];

/// One name for one path, as a mapping's file and a ghost's are named.
fn stem(path: &str) -> String {
    path.trim_end_matches(".csv").replace('/', "-")
}

/// Reads a log by its format's own reader or by the mapping beside the fixtures.
fn read_rocketpy(root: &Path, path: &str, mapped: bool) -> Result<FlightLog, String> {
    let bytes = fs::read(root.join(ROCKETS).join(path)).map_err(|e| format!("{path}: {e}"))?;
    if mapped {
        let file = root.join(MAPPINGS).join(format!("{}.json", stem(path)));
        let text = fs::read_to_string(&file).map_err(|e| format!("{}: {e}", file.display()))?;
        let mapping = custom::mapping_from_json(&text).map_err(|e| format!("{path}: {e}"))?;
        custom::read_by_mapping(&bytes, &mapping, None).map_err(|e| format!("{path}: {e}"))
    } else {
        import::read_one(&bytes, None, None).map_err(|e| format!("{path}: {e}"))
    }
}

/// Lays out `logs` by name and writes the three files.
fn write_all(folder: &Path, stem: &str, logs: &[(&str, &FlightLog)]) -> Result<Ghost, String> {
    let reads: Vec<_> = logs.iter().map(|(_, log)| readings::read(log)).collect();
    let inputs: Vec<Input<'_>> = logs
        .iter()
        .zip(&reads)
        .map(|((name, log), read)| Input { name, log, read })
        .collect();
    let built = ghost::build(&inputs, None).map_err(|e| format!("{stem}: {e}"))?;
    write_files(folder, stem, &built)?;
    Ok(built)
}

/// Writes a ghost's three files.
fn write_files(folder: &Path, stem: &str, built: &Ghost) -> Result<(), String> {
    let json = hpr_cli::ghost_json(built).map_err(|e| format!("{stem}: {e}"))?;
    let write = |extension: &str, bytes: &[u8]| {
        fs::write(folder.join(format!("{stem}.{extension}")), bytes)
            .map_err(|e| format!("{stem}.{extension}: {e}"))
    };
    write("json", &json)?;
    let drawn = |text: Result<String, ghost::GhostError>| text.map_err(|e| format!("{stem}: {e}"));
    write("czml", drawn(built.to_czml())?.as_bytes())?;
    write("gltf", drawn(built.to_gltf())?.as_bytes())
}

/// Writes the three files of a real log with its simulated flight beside it, flown as
/// `flight-residuals` flies it, so nothing here is a prediction seen first.
fn write_beside(root: &Path, folder: &Path, flight: &RealFlight) -> Result<Ghost, String> {
    let flown = flight_residuals::flown(root, flight)?;
    let name = flight.log.file.rsplit('/').next();
    let input = Input {
        name: name.unwrap_or(flight.log.file),
        log: &flown.log,
        read: &flown.read,
    };
    let simulated = SimulatedFlight {
        name: flight.id,
        design: flight.title,
        flown_in: "its example's ERA5 weather, off its example's rail",
        simulated: &flown.simulated,
        // Without evidence of the sensor, the file says what it took it for.
        height_read_as: (!flown.height_assumed).then_some(flown.height_read_as),
        height_given: true,
    };
    let built = build(&[input], None, &simulated).map_err(|e| format!("{}: {e}", flight.id))?;
    write_files(folder, &beside_stem(flight.id), &built)?;
    Ok(built)
}

/// What the files of a real log with its simulated flight are called here.
fn beside_stem(id: &str) -> String {
    format!("beside-{id}")
}

/// Writes the three files of `log` with the simulated flight of [`DESIGN`] beside it, by the command
/// a person would type.
fn write_simulated(root: &Path, folder: &Path, stem: &str, log: &str) -> Result<(), String> {
    let mut args: Vec<String> = ["hpr", "analyze"].map(str::to_owned).to_vec();
    args.push(root.join(log).to_string_lossy().into_owned());
    args.push("--design".to_owned());
    args.push(root.join(DESIGN).to_string_lossy().into_owned());
    args.extend(LAUNCH.map(str::to_owned));
    for extension in ["json", "czml", "gltf"] {
        args.push("--ghost".to_owned());
        let file = folder.join(format!("{stem}.{extension}"));
        args.push(file.to_string_lossy().into_owned());
    }
    let (mut out, mut err) = (Vec::new(), Vec::new());
    match hpr_cli::run(args, &mut out, &mut err) {
        hpr_cli::Exit::Success => Ok(()),
        _ => Err(format!("{stem}: {}", String::from_utf8_lossy(&err))),
    }
}

/// Installs the pinned readers once and runs them over `folder`; each line of their output.
fn read_back(root: &Path, folder: &Path) -> Result<Vec<String>, String> {
    let oracle = root.join(ORACLE);
    if !oracle.join("node_modules").exists() {
        let npm = if cfg!(windows) { "npm.cmd" } else { "npm" };
        let status = Command::new(npm)
            .args(["ci", "--silent", "--no-audit", "--no-fund"])
            .current_dir(&oracle)
            .status()
            .map_err(|e| format!("npm: {e}"))?;
        if !status.success() {
            return Err("npm ci failed".to_owned());
        }
    }
    let output = Command::new("node")
        .arg(oracle.join("read_back.mjs"))
        .arg(root.join("schema/cli/ghost.schema.json"))
        .arg(folder)
        .output()
        .map_err(|e| format!("node: {e}"))?;
    let lines: Vec<String> = String::from_utf8_lossy(&output.stdout)
        .lines()
        .map(str::to_owned)
        .collect();
    if !output.status.success() {
        let failed: Vec<&String> = lines.iter().filter(|l| l.contains("\"error\"")).collect();
        return Err(format!(
            "the outside readers refused a ghost file: {failed:?}\n{}",
            String::from_utf8_lossy(&output.stderr)
                .lines()
                .filter(|line| !line.starts_with("unknown format"))
                .collect::<Vec<_>>()
                .join("\n"),
        ));
    }
    Ok(lines)
}

/// The report's row for one log's ghost.
fn row(path: &str, mapped: bool, built: &Ghost) -> String {
    let track = &built.tracks[0];
    let top = track
        .up_m
        .iter()
        .flatten()
        .copied()
        .fold(f64::NAN, f64::max);
    let low = track
        .up_m
        .iter()
        .flatten()
        .copied()
        .fold(f64::NAN, f64::min);
    let far = track
        .east_m
        .iter()
        .zip(&track.north_m)
        .filter_map(|(east, north)| Some(east.as_ref()?.hypot(*north.as_ref()?)))
        .fold(f64::NAN, f64::max);
    let up_from = match track.up_from {
        UpFrom::LogAltitude => "the log's altitude",
        UpFrom::AltitudeLessPad => "the log's altitude less its pad",
        UpFrom::GnssAltitude => "GNSS altitude",
        _ => "none",
    };
    let pad = match built.pad.from {
        PadFrom::FixesBeforeLiftoff => "fixes before liftoff",
        PadFrom::FirstFix => "first fix",
        PadFrom::Stated => "stated",
        _ => "not known",
    };
    let shown = |value: f64| {
        if value.is_nan() {
            "none".to_owned()
        } else {
            format!("{value:.0} m")
        }
    };
    format!(
        "| `{path}` | {} | {} | {} | {up_from} | {} | {} | {} | {} of {} | {} | {} | {} | {pad} |\n",
        if mapped { "mapping" } else { "own reader" },
        if track.synced { "liftoff" } else { "own clock" },
        track.time_s.len(),
        shown(top),
        shown(low),
        shown(far),
        track.fixes.kept,
        track.fixes.given,
        track.heights_too_fast,
        track.heights_below_pad,
        track.moments_left_out,
    )
}

/// The report's row for a real log and the simulated flight beside it, `line` being what the outside
/// readers printed of its files.
fn beside_row(id: &str, built: &Ghost, line: &serde_json::Value) -> Result<String, String> {
    let (Some(log), Some(track)) = (built.tracks.first(), built.tracks.last()) else {
        return Err(format!("{id}: no tracks"));
    };
    let Some(simulated) = &track.simulated else {
        return Err(format!("{id}: its last track isn't simulated"));
    };
    let bound = simulated
        .clock_bound_s
        // Up, as `flight-residuals` prints it.
        .map_or_else(|| "none given".to_owned(), |s| format!("{:.2} s", (s * 100.0).ceil() / 100.0));
    let clock = match simulated.clock_from {
        ClockFrom::Liftoff => "liftoff on both",
        ClockFrom::Climb => "the two climbs",
        ClockFrom::FirstMoment => "the log's first moment",
        _ => return Err(format!("{id}: a clock this report has no words for")),
    };
    let top = track.up_m.iter().flatten().copied();
    let top = top.fold(f64::NAN, f64::max);
    Ok(format!(
        "| {id} | `{}` | {clock} | {bound} | {} | {} | {top:.0} m | {} | {} |\n",
        log.name,
        log.time_s.len(),
        track.time_s.len(),
        line["attitudes"].as_u64().unwrap_or(0),
        simulated.assumed.len(),
    ))
}

/// The report's whole text.
fn report(rows: &str, moments: usize, beside: &str, beside_moments: usize) -> String {
    let mut text = String::new();
    let _ = write!(
        text,
        "# Ghost files from RocketPy's flight logs\n\n\
         Written by `cargo xtask ghost`. Each of the {count} real flight logs in RocketPy's \
         repository with an altitude or a GNSS track, read and laid out as a ghost file; each file \
         read back as JSON by Ajv, as CZML by CesiumJS and as glTF by Khronos's glTF-Validator and \
         glTF-Transform, and each format held to the others at every moment ({moments} moments \
         compared). \"Highest\", \"lowest\" and \"farthest\" are what the file holds, in meters \
         from the pad. Rows left out are counted by why: a height too fast to reach, a height too \
         far under the pad, or a clock or a height that isn't usable.\n\n\
         | Log | Read by | Clock | Moments | Height from | Highest | Lowest | Farthest | Fixes \
         kept | Too fast | Under the pad | Not usable | Pad |\n\
         |---|---|---|---:|---|---:|---:|---:|---:|---:|---:|---:|---|\n\
         {rows}",
        count = ROCKETPY_LOGS.len(),
    );
    let _ = write!(
        text,
        "\n## With a simulated flight beside the log\n\n\
         The {count} flights the [real-flights report](real-flights.md) compared first, each log with \
         its simulated flight on one clock and from one pad. Each is flown as the [residuals' \
         report](flight-residuals.md) flies it, in the ERA5 weather credited below. Each file is read back by the same readers ({beside_moments} \
         moments compared). They find each simulated track marked, and no log's, and turned as the \
         JSON says at each attitude. This shows that the file holds the two as they were \
         laid out. How far apart the tracks are is a comparison. The residuals' report makes it for the \
         height and the speed, but not for Cavour, whose log shows no liftoff to line the clocks up by. Nothing here reads how far apart they are over the ground. \
         \"Clocks within\" is what the file states, rounded up; \"assumed\" counts the \
         sentences the file holds on what the log couldn't say.\n\n\
         | Flight | Log | Clocks lined up by | Clocks within | The log's moments | The simulated \
         flight's | Its highest | Its attitudes | Assumed |\n\
         |---|---|---|---:|---:|---:|---:|---:|---:|\n\
         {beside}\n## Sources\n\n{ERA5_CREDIT}\n",
        count = FLIGHTS.len(),
    );
    text
}

/// Runs `cargo xtask ghost`.
pub fn run(args: &[String]) -> Result<(), String> {
    let (mut check, mut invented_only) = (false, false);
    for arg in args {
        match arg.as_str() {
            "--check" => check = true,
            "--invented" => invented_only = true,
            other => return Err(format!("unknown argument `{other}`\n\n{USAGE}")),
        }
    }
    let root = crate::designs::root()?;
    let scratch = root.join("target/ghost-files");
    if scratch.exists() {
        fs::remove_dir_all(&scratch).map_err(|e| format!("{}: {e}", scratch.display()))?;
    }
    fs::create_dir_all(&scratch).map_err(|e| format!("{}: {e}", scratch.display()))?;

    let read_fixture = |path: &str| -> Result<FlightLog, String> {
        let bytes = fs::read(root.join(path)).map_err(|e| format!("{path}: {e}"))?;
        import::read_one(&bytes, None, None).map_err(|e| format!("{path}: {e}"))
    };
    let (tracked, second) = (read_fixture(TRACKED)?, read_fixture(SECOND_BOARD)?);
    write_all(
        &scratch,
        "invented",
        &[
            ("invented-tracked.csv", &tracked),
            ("second-board.csv", &second),
        ],
    )?;
    write_all(
        &scratch,
        "invented-unix-clock",
        &[("invented-unix-clock.csv", &read_fixture(UNIX_CLOCK)?)],
    )?;
    for (stem, log) in SIMULATED {
        write_simulated(&root, &scratch, stem, log)?;
    }

    let fetched = root.join(ROCKETS).exists();
    if check && !invented_only && !fetched {
        return Err(format!("{ROCKETS} isn't fetched: cargo xtask refs fetch"));
    }
    let (mut rows, mut beside) = (String::new(), Vec::new());
    if !invented_only && fetched {
        for (path, mapped) in ROCKETPY_LOGS {
            let log = read_rocketpy(&root, path, mapped)?;
            let name = path.rsplit('/').next().unwrap_or(path);
            let built = write_all(&scratch, &stem(path), &[(name, &log)])?;
            rows.push_str(&row(path, mapped, &built));
        }
        for flight in &FLIGHTS {
            beside.push((flight.id, write_beside(&root, &scratch, flight)?));
        }
    }
    let lines = read_back(&root, &scratch)?;
    let lines: Vec<serde_json::Value> = lines
        .iter()
        .filter_map(|line| serde_json::from_str(line).ok())
        .collect();
    // The report speaks of the real logs alone: the invented flights' moments aren't theirs.
    let (mut real, mut besides, mut invented, mut attitudes) = (0, 0, 0, 0);
    for line in &lines {
        let count = |key: &str| line[key].as_u64().unwrap_or(0) as usize;
        let moments = count("czml_moments") + count("gltf_moments");
        attitudes += count("attitudes");
        match line["file"].as_str().unwrap_or_default() {
            file if file.starts_with("invented") => invented += moments,
            file if file.starts_with("beside-") => besides += moments,
            _ => real += moments,
        }
    }
    // The readers hold each drawing to the JSON, so a mark or an attitude lost before it was
    // written would pass them: here the JSON itself is asked for both.
    let read_of = |stem: &str| {
        let line = lines.iter().find(|line| line["file"] == *stem);
        line.ok_or_else(|| format!("{stem}: not read back"))
    };
    let stems = SIMULATED.iter().map(|(stem, _)| (*stem).to_owned());
    for stem in stems.chain(beside.iter().map(|(id, _)| beside_stem(id))) {
        let line = read_of(&stem)?;
        let count = |key: &str| line[key].as_u64().unwrap_or(0);
        if count("simulated") != 1 || count("attitudes") == 0 {
            return Err(format!(
                "{stem}: {} simulated tracks and {} attitudes",
                count("simulated"),
                count("attitudes")
            ));
        }
    }
    println!(
        "ghost: {} ghost files read back; {real} moments compared on the real logs, {besides} on \
         those with a simulated flight beside them, {invented} on the invented flights, and {attitudes} attitudes of the simulated tracks",
        lines.len()
    );
    if rows.is_empty() {
        println!("ghost: no report written: the invented flights alone");
        return Ok(());
    }
    let beside: Result<String, String> = beside
        .iter()
        .map(|(id, built)| beside_row(id, built, read_of(&beside_stem(id))?))
        .collect();
    let text = report(&rows, real, &beside?, besides);
    let path = root.join(REPORT);
    if check {
        let committed = fs::read_to_string(&path).map_err(|e| format!("{REPORT}: {e}"))?;
        if committed.replace("\r\n", "\n") != text {
            return Err(format!("{REPORT} is stale: run `cargo xtask ghost`"));
        }
    } else {
        fs::write(&path, text).map_err(|e| format!("{REPORT}: {e}"))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use hpr_flightdata::timeline::{Cell, What};

    use super::*;

    /// Each mapped log has its mapping, each mapping a log, so the list can't lose one.
    #[test]
    fn every_mapping_belongs_to_a_listed_log() {
        let root = crate::designs::root().unwrap();
        let mut mapped: Vec<String> = ROCKETPY_LOGS
            .iter()
            .filter(|(_, mapped)| *mapped)
            .map(|(path, _)| format!("{}.json", stem(path)))
            .collect();
        mapped.sort();
        let mut files: Vec<String> = fs::read_dir(root.join(MAPPINGS))
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        files.sort();
        assert_eq!(mapped, files);
    }

    /// Where `refs/` holds them, each log's highest height sits by an apogee RocketPy's own
    /// notebooks state for that flight (`docs/examples/*_flight_sim.ipynb`), not computed from that
    /// log's column: the check that each mapping's unit is right, since a foot read as a meter
    /// misses by a factor of 3.28.
    #[test]
    fn each_logs_highest_height_is_the_apogee_rocketpy_states() {
        let root = crate::designs::root().unwrap();
        if !root.join(ROCKETS).exists() {
            eprintln!("skipped: {ROCKETS} isn't fetched");
            return;
        }
        // Against the flight's card or a report. Valkyrie's log peaks 1.9% under, the widest.
        const CARD: f64 = 0.02;
        // RocketPy's own simulated apogee above the pad, where the notebook's measured figure is
        // this column's maximum: about 0.3% off.
        const SIMULATED: f64 = 0.01;
        // A receiver's altitude against the flight's altimeter's card: 4.9% and 5.9% over.
        const RECEIVER: f64 = 0.06;
        let stated = [
            ("NDRT_2020/ndrt_2020_flight_data.csv", 1_316.7, CARD),
            ("andromeda/flight_data.csv", 3_443.0, CARD),
            ("juno3/cots_altimeter.csv", 3_213.0, CARD),
            (
                "prometheus/2022-06-24-serial-5115-flight-0001-TeleMetrum.csv",
                3_898.37,
                CARD,
            ),
            (
                "prometheus/2022-06-24-serial-6583-flight-0003-TeleMega.csv",
                3_898.37,
                CARD,
            ),
            (
                "EPFL_Bella_Lui/bella_lui_flight_data_filtered.csv",
                460.54,
                SIMULATED,
            ),
            ("astg/altimeter_halcyon.csv", 3_450.0, CARD),
            ("astra/flight_data.csv", 3_250.0, CARD),
            ("camoes/flight_data.csv", 3_015.0, CARD),
            ("erebus11/flight_data_filtered.csv", 3_020.0, CARD),
            ("genesis/flight_data_faraday.csv", 2_916.0, CARD),
            ("hedy/cats_tust/filteredDataInfo.csv", 5_246.92, SIMULATED),
            ("hedy/cats_tust/flightInfo.csv", 5_246.92, SIMULATED),
            ("lince/main_data.csv", 3_587.0, CARD),
            ("polito/altimeter_cavour.csv", 2_789.0, CARD),
            ("valkyrie/flightInfo_merged.csv", 2_098.02, CARD),
            ("juno3/cots_GNSS.csv", 3_213.0, RECEIVER),
            ("juno3/srad_telemetry.csv", 3_213.0, RECEIVER),
        ];
        let folder = root.join("target/ghost-test");
        fs::create_dir_all(&folder).unwrap();
        for (path, apogee, bound) in stated {
            let (_, mapped) = ROCKETPY_LOGS.iter().find(|(p, _)| *p == path).unwrap();
            let log = read_rocketpy(&root, path, *mapped).unwrap();
            let built = write_all(&folder, "one", &[(path, &log)]).unwrap();
            let top = built.tracks[0]
                .up_m
                .iter()
                .flatten()
                .copied()
                .fold(f64::NAN, f64::max);
            let share: f64 = top / apogee - 1.0;
            assert!(share.abs() < bound, "{path}: {top} against {apogee}");
        }
    }

    /// The report's flights beside real logs are `flight-residuals`' own: for each flight it compares,
    /// the clock's bound is that report's, and the track's top the apogee it reads off the simulated
    /// flight. One it can't compare, as its log shows no liftoff, has no bound here either. The report
    /// ends with the weather's credit.
    #[test]
    fn the_tracks_beside_real_logs_are_the_residuals_flights() {
        let root = crate::designs::root().unwrap();
        let read = |path: &str| fs::read_to_string(root.join(path)).unwrap();
        let page = read(REPORT);
        let residuals: flight_residuals::Report =
            serde_json::from_str(&read(flight_residuals::REPORT_JSON)).unwrap();
        let cells = |id: &str| -> Vec<String> {
            let start = format!("| {id} |");
            let line = page.lines().find(|line| line.starts_with(&start));
            let line = line.unwrap_or_else(|| panic!("{id} isn't in {REPORT}"));
            line.split('|').map(|cell| cell.trim().to_owned()).collect()
        };
        let known = residuals.flights.len() + residuals.not_compared.len();
        assert_eq!(known, FLIGHTS.len());
        for flight in &residuals.flights {
            let cells = cells(&flight.id);
            let bound = (flight.clock_bound_s * 100.0).ceil() / 100.0;
            assert_eq!(cells[3], "liftoff on both", "{}", flight.id);
            assert_eq!(cells[4], format!("{bound:.2} s"), "{}", flight.id);
            let top: f64 = cells[7].trim_end_matches(" m").parse().unwrap();
            let row = flight
                .rows
                .iter()
                .find(|row| row.what == What::ApogeeHeight);
            let Cell::Read(apogee) = &row.unwrap().simulated else {
                panic!("{}: no simulated apogee", flight.id);
            };
            // The reader's apogee is within 0.5 m of the flight's own, and the cell is a whole meter.
            assert!((top - apogee.value).abs() <= 1.0, "{}: {top}", flight.id);
        }
        for flight in &residuals.not_compared {
            assert_eq!(cells(&flight.id)[4], "none given", "{}", flight.id);
        }
        assert!(page.ends_with(&format!("\n## Sources\n\n{ERA5_CREDIT}\n")));
    }

    /// Where `refs/` holds them, every table in RocketPy's rockets is on one list or the other, by
    /// name: so a log RocketPy adds can't go unseen.
    #[test]
    fn the_list_is_every_flight_log_rocketpy_holds() {
        let root = crate::designs::root().unwrap();
        let rockets = root.join(ROCKETS);
        if !rockets.exists() {
            eprintln!("skipped: {ROCKETS} isn't fetched");
            return;
        }
        fn walk(folder: &Path, found: &mut Vec<std::path::PathBuf>) {
            for entry in fs::read_dir(folder).unwrap().map(Result::unwrap) {
                let path = entry.path();
                if path.is_dir() {
                    walk(&path, found);
                } else if path
                    .extension()
                    .is_some_and(|e| e.eq_ignore_ascii_case("csv"))
                {
                    found.push(path);
                }
            }
        }
        let mut found = Vec::new();
        walk(&rockets, &mut found);
        let mut tables: Vec<String> = found
            .iter()
            .map(|path| {
                path.strip_prefix(&rockets)
                    .unwrap()
                    .to_string_lossy()
                    .replace('\\', "/")
            })
            .collect();
        tables.sort();
        let mut listed: Vec<String> = ROCKETPY_LOGS
            .iter()
            .map(|(p, _)| *p)
            .chain(NOT_FLIGHT_LOGS)
            .map(str::to_owned)
            .collect();
        listed.sort();
        assert_eq!(tables, listed);
    }
}
