//! `hpr weather` run as a user runs it, offline from the recorded answers in
//! `crates/hpr-net/tests/fixtures/replay/` and the ERA5 files in `validation/fixtures/weather/`:
//! each source writes its profile, from a saved answer (`--from`) and from the cache (`--offline`),
//! and the profile is the one the library builds from the same bytes.

#![allow(
    clippy::disallowed_methods,
    clippy::disallowed_types,
    reason = "the tests read fixtures and write profiles; not the pure core"
)]
#![allow(
    clippy::unwrap_used,
    reason = "the helpers stop at the failure, as `#[test]` functions may (clippy.toml)"
)]

use std::path::{Path, PathBuf};
use std::process::Output;

use hpr::hpr_atmos::{SoundingProfile, WindInterpolation};
use hpr::hpr_io::era5::{Era5Profile, Era5Request, UtcTime};
use hpr::hpr_io::netcdf::NetCdf;
use hpr::hpr_net::nomads::{self, NomadsModel, NomadsProfile, NomadsRequest};
use hpr::hpr_net::open_meteo::{self, OpenMeteoApi, OpenMeteoProfile, OpenMeteoRequest};
use hpr::hpr_net::wyoming::{self, WyomingRequest, WyomingSounding, WyomingVersion};
use hpr::hpr_net::{Cache, Client, Mode, Replay};
use serde_json::Value;

use crate::bin;

/// The recordings' site, Spaceport America.
const LATITUDE: &str = "32.99";
const LONGITUDE: &str = "-106.97";
/// The historical Open-Meteo recording's hours are 15 and 16 UTC on 2025-06-21.
const OPEN_METEO_TIME: &str = "2025-06-21T15:30Z";
const OPEN_METEO_S: i64 = 1_750_519_800;
/// The forecast recording's hours are 18 and 19 UTC on 2026-10-02.
const FORECAST_TIME: &str = "2026-10-02T18:00Z";
const FORECAST_S: i64 = 1_790_964_000;
/// A launch after El Paso's 12 UTC sounding of 2025-06-21.
const LAUNCH_TIME: &str = "2025-06-21T15:30Z";
const LAUNCH_S: i64 = 1_750_519_800;
/// The GFS run at 00 UTC and the RAP run at 12 UTC on 2026-09-30.
const GFS_CYCLE: &str = "2026-09-30T00Z";
const GFS_CYCLE_S: i64 = 1_790_726_400;
const RAP_CYCLE: &str = "2026-09-30T12Z";
const RAP_CYCLE_S: i64 = 1_790_769_600;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn replay_dir() -> PathBuf {
    root().join("crates/hpr-net/tests/fixtures/replay")
}

fn recording(name: &str) -> String {
    replay_dir().join(name).to_string_lossy().into_owned()
}

fn era5_file(name: &str) -> String {
    root()
        .join("validation/fixtures/weather/era5")
        .join(name)
        .to_string_lossy()
        .into_owned()
}

/// Runs `hpr` with `args` and `HPR_CACHE_DIR` set to `cache`.
fn hpr(args: &[&str], cache: &Path) -> Output {
    bin::hpr_command()
        .args(args)
        .env("HPR_CACHE_DIR", cache)
        .env_remove("NO_COLOR")
        .env_remove("FORCE_COLOR")
        .env_remove("CLICOLOR_FORCE")
        .output()
        .unwrap()
}

/// Runs `hpr` with `--json`, expects `code` and nothing on standard error, checks the document
/// against the committed schema `schema`, and returns it.
fn json(args: &[&str], cache: &Path, code: i32, schema: &str) -> Value {
    let mut args = args.to_vec();
    args.push("--json");
    let output = hpr(&args, cache);
    assert_eq!(output.status.code(), Some(code), "{args:?}: {output:?}");
    assert!(output.stderr.is_empty(), "{args:?}: {output:?}");
    let document: Value = serde_json::from_slice(&output.stdout).unwrap();
    let path = root().join("schema/cli").join(schema);
    let schema: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let validator = jsonschema::validator_for(&schema).unwrap();
    let errors: Vec<String> = validator
        .iter_errors(&document)
        .map(|error| format!("{error} at {}", error.instance_path()))
        .collect();
    assert!(errors.is_empty(), "{errors:?}\n{document:#}");
    document
}

/// One source: its arguments to fetch (before `--offline`), its arguments with `--from`, the
/// recording, and what the library reads from the recording's bytes.
struct Case {
    name: &'static str,
    args: Vec<&'static str>,
    from_args: Vec<&'static str>,
    recording: &'static str,
    source: &'static str,
    time: &'static str,
    run: Option<&'static str>,
    library: Library,
}

/// What the library reads from a recording.
struct Library {
    profile: SoundingProfile,
    /// Where the profile is, degrees north and east.
    position: (f64, f64),
    /// The levels left out: the reason as the output names it, the pressure (Pa) or the line.
    dropped: Vec<(String, Option<f64>, Option<usize>)>,
}

/// What the library reads from a GFS or RAP file at the site.
fn nomads_library(bytes: &[u8]) -> Library {
    let read = NomadsProfile::parse(bytes, 32.99, -106.97).unwrap();
    Library {
        profile: read.sounding(WindInterpolation::SpeedDirection).unwrap(),
        position: (read.latitude_deg, read.longitude_deg),
        dropped: read
            .dropped
            .iter()
            .map(|level| (reason_name(&level.reason), Some(level.pressure_pa), None))
            .collect(),
    }
}

fn bytes(name: &str) -> Vec<u8> {
    std::fs::read(recording(name)).unwrap()
}

/// A library reason's name as the output writes it: `BelowGround` as `below_ground`. Open-Meteo's
/// `Humidity`, a humidity outside 0 to 100%, is the output's `out_of_range`.
fn reason_name(reason: &impl std::fmt::Debug) -> String {
    let debug = format!("{reason:?}");
    if debug == "Humidity" {
        return "out_of_range".to_owned();
    }
    let mut name = String::new();
    for (i, c) in debug.chars().enumerate() {
        if c.is_ascii_uppercase() && i > 0 {
            name.push('_');
        }
        name.push(c.to_ascii_lowercase());
    }
    name
}

fn cases() -> Vec<Case> {
    let open_meteo = |name, time_s| {
        let read = OpenMeteoProfile::parse(&bytes(name), time_s).unwrap();
        Library {
            profile: read.sounding(WindInterpolation::SpeedDirection).unwrap(),
            position: (read.latitude_deg, read.longitude_deg),
            dropped: read
                .dropped
                .iter()
                .map(|level| (reason_name(&level.reason), Some(level.pressure_pa), None))
                .collect(),
        }
    };
    let wyoming = |name| {
        let read = WyomingSounding::parse(&bytes(name)).unwrap();
        Library {
            profile: read.sounding(WindInterpolation::SpeedDirection).unwrap(),
            position: (read.latitude_deg, read.longitude_deg),
            dropped: read
                .dropped
                .iter()
                .map(|row| (reason_name(&row.reason), None, Some(row.line)))
                .collect(),
        }
    };
    let nomads = |name| nomads_library(&bytes(name));
    let site = ["--latitude", LATITUDE, "--longitude", LONGITUDE];
    let with = |command: &[&'static str], rest: &[&'static str]| {
        let mut args = vec!["weather"];
        args.extend_from_slice(command);
        args.extend_from_slice(&site);
        args.extend_from_slice(rest);
        args
    };
    vec![
        Case {
            name: "Open-Meteo historical forecast",
            args: with(
                &["open-meteo"],
                &["--time", OPEN_METEO_TIME, "--historical"],
            ),
            from_args: vec!["weather", "open-meteo", "--time", OPEN_METEO_TIME],
            recording: "open-meteo-historical.json",
            source: "open_meteo",
            time: "2025-06-21T15:30:00Z",
            run: None,
            library: open_meteo("open-meteo-historical.json", OPEN_METEO_S),
        },
        Case {
            name: "Open-Meteo forecast",
            args: with(&["open-meteo"], &["--time", FORECAST_TIME]),
            from_args: vec!["weather", "open-meteo", "--time", FORECAST_TIME],
            recording: "open-meteo-forecast.json",
            source: "open_meteo",
            time: "2026-10-02T18:00:00Z",
            run: None,
            library: open_meteo("open-meteo-forecast.json", FORECAST_S),
        },
        Case {
            name: "Wyoming FM 35",
            args: vec![
                "weather",
                "wyoming",
                "--station",
                "72364",
                "--time",
                LAUNCH_TIME,
            ],
            from_args: vec!["weather", "wyoming"],
            recording: "wyoming-72364-fm35.csv",
            source: "wyoming",
            time: "2025-06-21T11:02:00Z",
            run: None,
            library: wyoming("wyoming-72364-fm35.csv"),
        },
        Case {
            name: "Wyoming BUFR",
            args: vec![
                "weather",
                "wyoming",
                "--station",
                "72364",
                "--time",
                LAUNCH_TIME,
                "--bufr",
            ],
            from_args: vec!["weather", "wyoming"],
            recording: "wyoming-72364-bufr.csv",
            source: "wyoming",
            time: "2025-06-21T11:02:18Z",
            run: None,
            library: wyoming("wyoming-72364-bufr.csv"),
        },
        Case {
            name: "GFS",
            args: with(&["gfs"], &["--cycle", GFS_CYCLE, "--hour", "18"]),
            from_args: with(&["gfs"], &[]),
            recording: "nomads-gfs.grib2",
            source: "gfs",
            time: "2026-09-30T18:00:00Z",
            run: Some("2026-09-30T00:00:00Z"),
            library: nomads("nomads-gfs.grib2"),
        },
        Case {
            name: "RAP",
            args: with(&["rap"], &["--cycle", RAP_CYCLE, "--hour", "6"]),
            from_args: with(&["rap"], &[]),
            recording: "nomads-rap.grib2",
            source: "rap",
            time: "2026-09-30T18:00:00Z",
            run: Some("2026-09-30T12:00:00Z"),
            library: nomads("nomads-rap.grib2"),
        },
    ]
}

/// Fills `dir` with every recording, fetched as `hpr weather` asks for it, through a client over
/// the replay: the cache a user has after fetching them online.
fn fill_cache(dir: &Path, now_s: u64) {
    let replay = Replay::open(replay_dir()).unwrap();
    let client = Client::new(&replay, Cache::new(dir), Mode::Online);
    for (time_s, api) in [
        (OPEN_METEO_S, OpenMeteoApi::HistoricalForecast),
        (FORECAST_S, OpenMeteoApi::Forecast),
    ] {
        let request = OpenMeteoRequest::new(32.99, -106.97, time_s, api);
        open_meteo::fetch(&client, &request, now_s).unwrap();
    }
    for version in [WyomingVersion::Fm35, WyomingVersion::Bufr] {
        let mut request = WyomingRequest::latest_before("72364", LAUNCH_S);
        request.version = version;
        wyoming::fetch(&client, &request, now_s).unwrap();
    }
    for (model, cycle_s, hour) in [
        (NomadsModel::Gfs, GFS_CYCLE_S, 18),
        (NomadsModel::Rap, RAP_CYCLE_S, 6),
    ] {
        let request = NomadsRequest::new(32.99, -106.97, model, cycle_s, hour);
        nomads::fetch(&client, &request, now_s).unwrap();
    }
    assert_eq!(replay.calls(), 6);
}

fn now_s() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs()
}

/// Checks a run's document and the profile file it wrote against the library's profile.
fn check_written(case: &Case, document: &Value, written: &Path) {
    let name = case.name;
    assert_eq!(document["source"]["name"], case.source, "{name}");
    assert_eq!(document["time"], case.time, "{name}");
    assert_eq!(document["run"].as_str(), case.run, "{name}");
    let library = &case.library;
    let position = &document["position"];
    assert_eq!(
        (
            position["latitude_deg"].as_f64(),
            position["longitude_deg"].as_f64()
        ),
        (Some(library.position.0), Some(library.position.1)),
        "{name}"
    );
    let dropped: Vec<(String, Option<f64>, Option<usize>)> = document["dropped"]
        .as_array()
        .unwrap()
        .iter()
        .map(|level| {
            (
                level["reason"].as_str().unwrap().to_owned(),
                level["pressure_pa"].as_f64(),
                level["line"]
                    .as_u64()
                    .map(|line| usize::try_from(line).unwrap()),
            )
        })
        .collect();
    assert_eq!(dropped, library.dropped, "{name}: the levels left out");
    let text = std::fs::read_to_string(written).unwrap();
    let profile: SoundingProfile = serde_json::from_str(&text).unwrap();
    // The library's profile, with the position's longitude kept beside its latitude (#1222).
    let longitude_rad = library.position.1.to_radians();
    assert_eq!(profile.longitude_rad(), Some(longitude_rad), "{name}");
    let expected = library
        .profile
        .clone()
        .with_longitude_rad(longitude_rad)
        .unwrap();
    assert_eq!(profile, expected, "{name}: the written profile");
    // It opens with the program that wrote it (ADR-174).
    let file: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(
        file["tool"],
        serde_json::json!({
            "name": "FusionSpace HPR",
            "version": env!("CARGO_PKG_VERSION"),
            "designation": "FS-ACHERNAR · SW · TOOL 001",
        }),
        "{name}"
    );
    assert!(text.starts_with("{\n  \"tool\": {"), "{name}");
    // Then the source's kind and how far to trust it, as the result names them (#409).
    assert_eq!(file["kind"], document["kind"], "{name}");
    assert_eq!(file["trust"], document["trust"], "{name}");
    assert!(
        file["trust"].as_str().is_some_and(|note| !note.is_empty()),
        "{name}"
    );
    let levels = document["levels"].as_array().unwrap();
    assert_eq!(levels.len(), library.profile.levels().len(), "{name}");
    for (row, level) in levels.iter().zip(library.profile.levels()) {
        assert_eq!(
            row["height_msl_m"].as_f64(),
            Some(level.height_msl_m),
            "{name}"
        );
        assert_eq!(row["pressure_pa"].as_f64(), level.pressure_pa, "{name}");
        assert_eq!(
            row["temperature_k"].as_f64(),
            Some(level.temperature_k),
            "{name}"
        );
        assert_eq!(
            row["relative_humidity"].as_f64(),
            level.relative_humidity,
            "{name}"
        );
        assert_eq!(
            row["wind_speed_m_s"].as_f64(),
            level.wind_speed_m_s,
            "{name}"
        );
        assert_eq!(
            row["wind_from_deg"].as_f64(),
            level.wind_direction_from_rad.map(f64::to_degrees),
            "{name}"
        );
    }
}

/// Every online source writes a site's profile from its answer saved to a file, with no network
/// and no cache: the profile the library builds from the same bytes.
#[test]
fn every_source_writes_its_profile_from_a_saved_answer() {
    let scratch = tempfile::tempdir().unwrap();
    let cache = scratch.path().join("cache");
    for case in cases() {
        let from = recording(case.recording);
        let written = scratch.path().join("profile.json");
        let mut args = case.from_args.clone();
        args.extend(["--from", &from, "--output", written.to_str().unwrap()]);
        let document = json(&args, &cache, 0, "weather.schema.json");
        assert_eq!(document["read_from"]["kind"], "file", "{}", case.name);
        assert_eq!(
            document["read_from"]["path"],
            from.as_str(),
            "{}",
            case.name
        );
        check_written(&case, &document, &written);
    }
    assert!(!cache.exists(), "a saved answer mustn't touch the cache");
}

/// Offline, every online source writes its profile from the cache a fetch filled, and the
/// profile is the one its saved answer gives.
#[test]
fn every_source_writes_its_profile_offline_from_the_cache() {
    let scratch = tempfile::tempdir().unwrap();
    let cache = scratch.path().join("cache");
    fill_cache(&cache, now_s());
    for case in cases() {
        let written = scratch.path().join("profile.json");
        let mut args = case.args.clone();
        args.extend(["--offline", "--output", written.to_str().unwrap()]);
        let document = json(&args, &cache, 0, "weather.schema.json");
        let kind = document["read_from"]["kind"].as_str().unwrap();
        // Fresh unless the run crossed a forecast's hour of freshness since the fill.
        assert!(
            kind == "cache" || kind == "stale_cache",
            "{}: {kind}",
            case.name
        );
        check_written(&case, &document, &written);
    }
}

/// Offline with nothing cached, the fetch is refused, names what it would have fetched, and
/// says to run it again without `--offline` to fetch it (#410).
#[test]
fn offline_without_a_copy_is_refused() {
    let scratch = tempfile::tempdir().unwrap();
    for case in cases() {
        let mut args = case.args.clone();
        args.push("--offline");
        let document = json(&args, scratch.path(), 1, "error.schema.json");
        let message = document["error"]["message"].as_str().unwrap();
        assert!(
            message.contains("is not in the cache"),
            "{}: {message}",
            case.name
        );
        let help = document["error"]["help"].as_array().unwrap();
        let last = help.last().and_then(|line| line.as_str()).unwrap_or("");
        assert!(
            last.contains("run it again without --offline"),
            "{}: {help:?}",
            case.name
        );
    }
}

/// An ERA5 file writes the profile `Era5Profile` reads from it, at both sites the fixtures cover.
#[test]
fn an_era5_file_writes_its_profile() {
    let scratch = tempfile::tempdir().unwrap();
    for (file, latitude, longitude, time, written_time, (year, month, day, hour)) in [
        (
            "bella-lui.nc",
            47.213_476,
            9.003_336,
            "2020-02-22T13:00Z",
            "2020-02-22T13:00:00Z",
            (2020, 2, 22, 13),
        ),
        (
            "ndrt-2020.nc",
            41.775_447,
            -86.572_467,
            "2020-02-23T16:00Z",
            "2020-02-23T16:00:00Z",
            (2020, 2, 23, 16),
        ),
    ] {
        let path = era5_file(file);
        let written = scratch.path().join("profile.json");
        let (lat, lon) = (latitude.to_string(), longitude.to_string());
        let document = json(
            &[
                "weather",
                "era5",
                &path,
                "--latitude",
                &lat,
                "--longitude",
                &lon,
                "--time",
                time,
                "-o",
                written.to_str().unwrap(),
            ],
            scratch.path(),
            0,
            "weather.schema.json",
        );
        let request = Era5Request {
            latitude_deg: latitude,
            longitude_deg: longitude,
            time: UtcTime::from_civil(year, month, day, hour, 0, 0.0).unwrap(),
        };
        let netcdf = NetCdf::parse(&std::fs::read(&path).unwrap()).unwrap();
        let profile = Era5Profile::read(&netcdf, request)
            .unwrap()
            .sounding(WindInterpolation::SpeedDirection)
            .unwrap();
        let case = Case {
            name: file,
            args: Vec::new(),
            from_args: Vec::new(),
            recording: file,
            source: "era5",
            time: written_time,
            run: None,
            library: Library {
                profile,
                position: (latitude, longitude),
                dropped: Vec::new(),
            },
        };
        assert_eq!(document["read_from"]["kind"], "file");
        assert_eq!(document["read_from"]["path"], path.as_str());
        check_written(&case, &document, &written);
    }
}

/// A saved answer is held to the checks a fetch makes: a RAP cut is not GFS, and a cut of
/// another run or hour than the one named is refused.
#[test]
fn a_saved_cut_is_checked_like_a_fetched_one() {
    let scratch = tempfile::tempdir().unwrap();
    let site = ["--latitude", LATITUDE, "--longitude", LONGITUDE];
    let rap = recording("nomads-rap.grib2");
    let mut args = vec!["weather", "gfs"];
    args.extend(site);
    args.extend(["--from", &rap]);
    let document = json(&args, scratch.path(), 1, "error.schema.json");
    let message = document["error"]["message"].as_str().unwrap();
    assert!(message.contains("its grid is not GFS's"), "{message}");

    let gfs = recording("nomads-gfs.grib2");
    let mut args = vec!["weather", "gfs"];
    args.extend(site);
    args.extend(["--from", &gfs, "--cycle", GFS_CYCLE, "--hour", "12"]);
    let document = json(&args, scratch.path(), 1, "error.schema.json");
    let message = document["error"]["message"].as_str().unwrap();
    assert!(
        message.contains(
            "it is the run of 2026-09-30T00:00:00Z for 2026-09-30T18:00:00Z, not the run of \
             2026-09-30T00:00:00Z for 2026-09-30T12:00:00Z"
        ),
        "{message}"
    );
}

/// The text output names the source's credit, where it read from, and the file written.
#[test]
fn the_text_names_the_credit_and_the_file() {
    let scratch = tempfile::tempdir().unwrap();
    let from = recording("nomads-gfs.grib2");
    let written = scratch.path().join("gfs.json");
    let output = hpr(
        &[
            "weather",
            "gfs",
            "--latitude",
            LATITUDE,
            "--longitude",
            LONGITUDE,
            "--from",
            &from,
            "-o",
            written.to_str().unwrap(),
        ],
        scratch.path(),
    );
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let text = String::from_utf8(output.stdout).unwrap();
    for expected in [
        "GFS at 32.99000° N, 106.97000° W, for 2026-09-30T18:00:00Z, run of 2026-09-30T00:00:00Z",
        "Read from nomads-gfs.grib2",
        nomads::ATTRIBUTION,
        "below the ground, 6 levels: 1000 hPa, 975 hPa, 950 hPa, 925 hPa, 900 hPa, 850 hPa",
        &format!("Profile written to {}", written.display()),
    ] {
        assert!(text.contains(expected), "{expected}\n{text}");
    }
}

/// Times are UTC with a `Z`; anything else is refused before any fetch.
#[test]
fn a_time_without_its_zone_is_refused() {
    let scratch = tempfile::tempdir().unwrap();
    let document = json(
        &[
            "weather",
            "open-meteo",
            "--latitude",
            LATITUDE,
            "--longitude",
            LONGITUDE,
            "--time",
            "2025-06-21T15:30",
            "--offline",
        ],
        scratch.path(),
        1,
        "error.schema.json",
    );
    let error = &document["error"];
    assert_eq!(
        error["message"], "2025-06-21T15:30 is not a time in UTC",
        "{document:#}"
    );
    assert_eq!(
        error["help"],
        serde_json::json!(["write it as YYYY-MM-DDTHH:MMZ, such as 2025-06-21T15:30Z"]),
        "{document:#}"
    );
}

/// With `--from`, the options that choose which answer to fetch are refused rather than ignored:
/// the saved answer says where and when it is for, and nothing could check it against them.
#[test]
fn options_a_saved_answer_cant_honor_are_refused() {
    let scratch = tempfile::tempdir().unwrap();
    let om = recording("open-meteo-historical.json");
    let wy = recording("wyoming-72364-fm35.csv");
    let open_meteo = [
        "weather",
        "open-meteo",
        "--time",
        OPEN_METEO_TIME,
        "--from",
        &om,
    ];
    let wyoming = ["weather", "wyoming", "--from", &wy];
    for (base, extra) in [
        (&open_meteo[..], &["--latitude", LATITUDE][..]),
        (&open_meteo[..], &["--longitude", LONGITUDE][..]),
        (&open_meteo[..], &["--historical"][..]),
        (&open_meteo[..], &["--model", "gfs_seamless"][..]),
        (&wyoming[..], &["--station", "72364"][..]),
        (&wyoming[..], &["--time", LAUNCH_TIME][..]),
        (&wyoming[..], &["--bufr"][..]),
    ] {
        let mut args = base.to_vec();
        args.extend_from_slice(extra);
        let document = json(&args, scratch.path(), 2, "error.schema.json");
        let message = document["error"]["message"].as_str().unwrap();
        // Clap names the two in either order.
        assert!(
            message.contains("cannot be used with")
                && message.contains("'--from <FILE>'")
                && message.contains(&format!("'{}", extra[0])),
            "{extra:?}: {message}"
        );
    }
}

/// A saved sounding whose last row has no end of line may stop inside its last number, so `hpr`
/// says so and keeps the row; the same sounding saved whole gets no note.
#[test]
fn a_sounding_cut_inside_its_last_row_is_noted() {
    let scratch = tempfile::tempdir().unwrap();
    // The recording to its 60th line; its own last row has no wind, and is left out.
    let recorded = std::fs::read_to_string(recording("wyoming-72364-fm35.csv")).unwrap();
    let whole: String = recorded.split_inclusive('\n').take(60).collect();
    let file = scratch.path().join("sounding.csv");
    let path = file.to_string_lossy().into_owned();
    let args = ["weather", "wyoming", "--from", &path];
    let line = whole.lines().count();
    let cut = whole.trim_end();
    for (body, noted) in [(whole.as_str(), false), (cut, true)] {
        std::fs::write(&file, body).unwrap();
        let output = hpr(&args, scratch.path());
        assert_eq!(output.status.code(), Some(0), "{output:?}");
        let errors = String::from_utf8(output.stderr).unwrap();
        let note = format!("note: the sounding stops at line {line} with no end of line");
        assert_eq!(errors.starts_with(&note), noted, "{errors}");
        assert_eq!(errors.is_empty(), !noted, "{errors}");
        let document = json(&args, scratch.path(), 0, "weather.schema.json");
        assert_eq!(
            document["notes"].as_array().unwrap().len(),
            usize::from(noted)
        );
    }
}

/// A time outside the saved answer's hours is refused, written in UTC as it was asked.
#[test]
fn a_time_outside_the_answer_is_named_in_utc() {
    let scratch = tempfile::tempdir().unwrap();
    let om = recording("open-meteo-historical.json");
    let document = json(
        &[
            "weather",
            "open-meteo",
            "--time",
            "2025-06-22T15:30Z",
            "--from",
            &om,
        ],
        scratch.path(),
        1,
        "error.schema.json",
    );
    let message = document["error"]["message"].as_str().unwrap();
    assert!(
        message.contains(
            "2025-06-22T15:30:00Z is outside the answer's hours, 2025-06-21T15:00:00Z to \
             2025-06-21T16:00:00Z"
        ),
        "{message}"
    );
}

/// Runs `hpr weather gfs --from` a GFS file of the 00 UTC run at hour 18, and checks it writes the
/// profile the library reads from the same bytes.
fn gfs_from(path: &Path, name: &'static str) -> Library {
    let scratch = tempfile::tempdir().unwrap();
    let written = scratch.path().join("profile.json");
    let from = path.to_str().unwrap();
    let args = [
        "weather",
        "gfs",
        "--latitude",
        LATITUDE,
        "--longitude",
        LONGITUDE,
        "--cycle",
        GFS_CYCLE,
        "--hour",
        "18",
        "--from",
        from,
        "--output",
        written.to_str().unwrap(),
    ];
    let document = json(
        &args,
        &scratch.path().join("cache"),
        0,
        "weather.schema.json",
    );
    let case = Case {
        name,
        args: Vec::new(),
        from_args: Vec::new(),
        recording: "",
        source: "gfs",
        time: "2026-09-30T18:00:00Z",
        run: Some("2026-09-30T00:00:00Z"),
        library: nomads_library(&std::fs::read(path).unwrap()),
    };
    check_written(&case, &document, &written);
    case.library
}

/// The largest difference between two profiles' levels, relative to the second's, over every
/// quantity of every level they share.
fn largest_difference(a: &SoundingProfile, b: &SoundingProfile) -> f64 {
    let mut worst: f64 = 0.0;
    for (a, b) in a.levels().iter().zip(b.levels()) {
        for (x, y) in [
            (Some(a.height_msl_m), Some(b.height_msl_m)),
            (Some(a.temperature_k), Some(b.temperature_k)),
            (a.pressure_pa, b.pressure_pa),
            (a.relative_humidity, b.relative_humidity),
            (a.wind_speed_m_s, b.wind_speed_m_s),
            (a.wind_direction_from_rad, b.wind_direction_from_rad),
        ] {
            let (x, y) = (x.unwrap(), y.unwrap());
            if x != y {
                worst = worst.max((x - y).abs() / y.abs());
            }
        }
    }
    worst
}

/// A complex-packed GFS file (the recorded cut as ecCodes repacks it, in templates 5.2 and 5.3,
/// as NCEP packs its whole files) writes its profile, which is the cut's to the repacking: ecCodes
/// keeps each value within half the step it was first packed with.
#[test]
fn a_complex_packed_gfs_file_writes_its_profile() {
    let path = root().join("crates/hpr-net/tests/fixtures/nomads-gfs-complex.grib2");
    let complex = gfs_from(&path, "GFS, complex packing");
    let cut = nomads_library(&bytes("nomads-gfs.grib2"));
    assert_eq!(complex.dropped, cut.dropped);
    assert_eq!(complex.profile.levels().len(), cut.profile.levels().len());
    // Measured 6.89e-8.
    let worst = largest_difference(&complex.profile, &cut.profile);
    assert!(worst < 7e-8, "{worst:e}");
    eprintln!("complex packing against the cut: {worst:e}");
}

/// A whole GFS file (`gfs.t00z.pgrb2.0p25.f018`, 550 MB, 743 messages; not committed) writes its
/// profile where `refs/gfs/` has it. It is the run the recorded cut was taken from, so its levels
/// are the cut's, and 13 more above 10 hPa, where the cut stops. NOMADS' filter repacks the cut in
/// fewer bits: ecCodes' values in the two files differ by up to 2.4e-6 of the value at the cut's
/// grid points (`validation/oracles/grib2/gfs-whole-file.json`), and the profiles by 1.04e-7
/// (ADR-123).
#[test]
fn a_whole_gfs_file_writes_the_profile_of_its_cut() {
    let path = root().join("refs/gfs/gfs.t00z.pgrb2.0p25.f018");
    if !path.exists() {
        eprintln!("skipped: {} is not there", path.display());
        return;
    }
    let whole = gfs_from(&path, "whole GFS file");
    let cut = nomads_library(&bytes("nomads-gfs.grib2"));
    assert_eq!(whole.dropped, cut.dropped);
    assert_eq!(
        whole.profile.levels().len(),
        cut.profile.levels().len() + 13
    );
    // Measured 1.044e-7.
    let worst = largest_difference(&whole.profile, &cut.profile);
    assert!(worst < 1.1e-7, "{worst:e}");
    eprintln!("the whole file against its cut: {worst:e}");
    // The NOAA forecasts page quotes the top of this profile: the 0.01 hPa level, 79.2 km above
    // sea level.
    let top = whole.profile.levels().last().unwrap();
    assert_eq!(top.pressure_pa, Some(1.0));
    assert!(
        (top.height_msl_m - 79_200.0).abs() < 50.0,
        "{}",
        top.height_msl_m
    );
    eprintln!("the whole file's top level: {} m", top.height_msl_m);
}

/// The note at the end of `text`: the lines from its label to the end, joined as one paragraph,
/// after a blank line, each within 100 columns, its link on the last line.
fn closing_note(text: &str) -> String {
    let lines: Vec<&str> = text.lines().collect();
    let first = lines
        .iter()
        .rposition(|line| line.starts_with("How far to trust it."));
    assert!(first.is_some(), "no note: {text}");
    let first = first.unwrap();
    assert!(first > 0 && lines[first - 1].is_empty(), "{text}");
    assert!(
        lines
            .last()
            .is_some_and(|line| line.starts_with("More: https://")),
        "{text}"
    );
    for line in &lines[first..] {
        assert!(line.chars().count() <= 100, "{line}");
    }
    lines[first..].join(" ")
}

/// Every source ends its text with how far to trust its profile (issue #395, ADR-213): what kind
/// of figure it is, what HPR Sim checked, and what to go by instead, with the page that says
/// more; `--json` carries the same note as `trust`, beside `kind`.
#[test]
fn every_source_ends_with_how_far_to_trust_it() {
    let scratch = tempfile::tempdir().unwrap();
    let cache = scratch.path().join("cache");
    let mut runs: Vec<(String, Vec<String>, &str, &str, &str)> = cases()
        .into_iter()
        .map(|case| {
            let mut args: Vec<String> = case.from_args.iter().map(|&a| a.to_owned()).collect();
            args.extend(["--from".to_owned(), recording(case.recording)]);
            let (kind, opening, page) = match case.source {
                "open_meteo" => ("forecast", "A weather model's forecast", "weather.html"),
                "wyoming" => (
                    "measured",
                    "A weather balloon's measurement",
                    "soundings.html",
                ),
                _ => ("forecast", "A weather model's forecast", "nomads.html"),
            };
            (case.name.to_owned(), args, kind, opening, page)
        })
        .collect();
    let era5: Vec<String> = [
        "weather",
        "era5",
        &era5_file("bella-lui.nc"),
        "--latitude",
        "47.213476",
        "--longitude",
        "9.003336",
        "--time",
        "2020-02-22T13:00Z",
    ]
    .map(str::to_owned)
    .to_vec();
    runs.push((
        "ERA5".to_owned(),
        era5,
        "reanalysis",
        "A reanalysis",
        "format/era5.html",
    ));
    let saved = scratch.path().join("profile.json");
    for (name, args, kind, opening, page) in runs {
        let args: Vec<&str> = args.iter().map(String::as_str).collect();
        let mut saving = args.clone();
        saving.extend(["--output", saved.to_str().unwrap()]);
        let output = hpr(&saving, &cache);
        assert_eq!(output.status.code(), Some(0), "{name}: {output:?}");
        let note = closing_note(&String::from_utf8(output.stdout).unwrap());
        // The saved profile carries the note and the kind, after the program that wrote it, and
        // still reads as a profile (#409).
        let text = std::fs::read_to_string(&saved).unwrap();
        let file: Value = serde_json::from_str(&text).unwrap();
        let keys: Vec<&str> = text
            .lines()
            .filter_map(|line| line.strip_prefix("  \""))
            .filter_map(|line| line.split('"').next())
            .collect();
        assert_eq!(keys[..3], ["tool", "kind", "trust"], "{name}: {keys:?}");
        assert_eq!(file["kind"], kind, "{name}");
        assert_eq!(file["trust"], note.as_str(), "{name}");
        serde_json::from_str::<SoundingProfile>(&text).unwrap();
        assert!(
            note.starts_with(&format!("How far to trust it. {opening}")),
            "{name}: {note}"
        );
        // The three parts, in order: the kind, what was checked, what to go by instead.
        let checked = note.find("checked").unwrap_or(usize::MAX);
        let instead = note.find("On launch day, go by").unwrap_or(usize::MAX);
        assert!(checked < instead && instead < usize::MAX, "{name}: {note}");
        assert!(note.contains("not yet checked"), "{name}: {note}");
        // The one comparison with real flights committed for a weather source is ERA5's.
        assert_eq!(
            note.contains("10 public flights flown in ERA5 weather missed their logged apogees"),
            kind == "reanalysis",
            "{name}: {note}"
        );
        assert!(
            note.contains("the range safety officer decides."),
            "{name}: {note}"
        );
        assert!(
            note.ends_with(&format!("More: https://hpr.fusionspace.co/{page}")),
            "{name}: {note}"
        );
        assert!(
            root()
                .join("docs")
                .join(page.replace(".html", ".md"))
                .is_file()
        );
        let document = json(&args, &cache, 0, "weather.schema.json");
        assert_eq!(document["kind"], kind, "{name}");
        assert_eq!(document["trust"], note.as_str(), "{name}");
    }
    assert!(!cache.exists(), "a saved answer mustn't touch the cache");
}

/// With color, the result's first line and the levels table's two header rows take the Heading
/// role (bold), as the product system's `cli.md` asks (*Color*), and its other rows don't.
#[test]
fn the_levels_headers_take_the_heading_role() {
    let scratch = tempfile::tempdir().unwrap();
    let from = recording("nomads-gfs.grib2");
    let args = [
        "weather",
        "gfs",
        "--latitude",
        LATITUDE,
        "--longitude",
        LONGITUDE,
        "--from",
        &from,
        "--color",
        "always",
    ];
    let output = hpr(&args, scratch.path());
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let text = String::from_utf8(output.stdout).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    let bold = |line: &str| line.starts_with("\u{1b}[1m") && line.ends_with("\u{1b}[0m");
    assert!(bold(lines[0]), "{text:?}");
    let header = lines
        .iter()
        .position(|line| line.contains("height  pressure"))
        .unwrap_or_else(|| panic!("{text}"));
    assert!(bold(lines[header]) && bold(lines[header + 1]), "{text:?}");
    assert!(lines[header + 1].contains("° T"), "{text:?}");
    assert!(!lines[header + 2].contains('\u{1b}'), "{text:?}");
}

/// The levels give feet, °F and mph in brackets after the SI (issue #392, ADR-213), the pressure
/// in hPa alone; the columns line up on both parts, and `--json` stays SI.
#[test]
fn the_levels_give_us_units_in_brackets() {
    let scratch = tempfile::tempdir().unwrap();
    let from = recording("nomads-gfs.grib2");
    let args = [
        "weather",
        "gfs",
        "--latitude",
        LATITUDE,
        "--longitude",
        LONGITUDE,
        "--from",
        &from,
    ];
    let output = hpr(&args, scratch.path());
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let text = String::from_utf8(output.stdout).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    let header = lines
        .iter()
        .position(|line| line.trim_start().starts_with("height"))
        .unwrap_or_else(|| panic!("{text}"));
    assert_eq!(
        &lines[header..header + 4],
        [
            "          height  pressure         temp  humidity        wind  from",
            "      m MSL (ft)       hPa      °C (°F)         %   m/s (mph)   ° T",
            " 1476.4   (4844)     848.0   19.3  (67)        42   5.5  (12)   242",
            " 1972.1   (6470)     800.0   13.3  (56)        52   6.7  (15)   251",
        ],
        "{text}"
    );
    // Each row's figures, read back, are the same level in both units.
    for row in &lines[header + 2..] {
        if row.is_empty() {
            break;
        }
        let cells: Vec<&str> = row.split_whitespace().collect();
        let number = |i: usize| -> f64 { cells[i].trim_matches(['(', ')']).parse().unwrap() };
        assert!(
            (number(0) / 0.3048 - number(1)).abs() <= 0.5 + 0.05 / 0.3048,
            "{row}"
        );
        assert!(
            (number(3) * 1.8 + 32.0 - number(4)).abs() <= 0.5 + 0.05 * 1.8,
            "{row}"
        );
        let mph = number(6) * 3600.0 / 1609.344;
        assert!(
            (mph - number(7)).abs() <= 0.5 + 0.05 * 3600.0 / 1609.344,
            "{row}"
        );
    }
    let document = json(&args, scratch.path(), 0, "weather.schema.json");
    assert_eq!(
        document["levels"][0]["height_msl_m"]
            .as_f64()
            .map(f64::round),
        Some(1476.0)
    );
}
