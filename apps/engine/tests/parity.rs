//! The app's numbers are `hpr sim`'s: every public `.ork` in the repository, in every motor
//! configuration it offers, flown by both in one process and compared to the last digit.

#![allow(clippy::panic_in_result_fn, reason = "a test fails by panicking")]

use std::path::{Path, PathBuf};

use app_engine::{Design, Flown, Launch, RangeRun};
use hpr::hpr_analysis::montecarlo::Climb;
use hpr::hpr_design::ReferenceDiameter;
use hpr::hpr_format::to_json;
use hpr_cli::Exit;
use serde_json::Value;

type Failure = Box<dyn std::error::Error>;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Every `.ork` under `validation/fixtures/ork`, by its path from there, in order.
fn public_designs() -> Result<Vec<PathBuf>, Failure> {
    let mut found = Vec::new();
    for folder in std::fs::read_dir(root().join("validation/fixtures/ork"))? {
        let folder = folder?.path();
        if !folder.is_dir() {
            continue;
        }
        for file in std::fs::read_dir(folder)? {
            let file = file?.path();
            if file.extension().is_some_and(|extension| extension == "ork") {
                found.push(file);
            }
        }
    }
    found.sort();
    Ok(found)
}

fn name(file: &Path) -> String {
    file.file_name()
        .map_or(String::new(), |name| name.to_string_lossy().into_owned())
}

/// What `hpr sim FILE --config ID --json` prints, or why it refuses.
fn command_line(file: &Path, configuration: &str, ranges: bool) -> Result<Value, String> {
    let file = file.to_string_lossy().into_owned();
    let mut args = vec!["hpr", "sim", &file, "--config", configuration, "--json"];
    if !ranges {
        args.push("--no-spread");
    }
    let (mut out, mut err) = (Vec::new(), Vec::new());
    match hpr_cli::run(args, &mut out, &mut err) {
        Exit::Success => serde_json::from_slice(&out).map_err(|error| error.to_string()),
        _ => Err(String::from_utf8_lossy(&err).into_owned()),
    }
}

/// Holds every number, word and list in `app` to the one at the same place in `sim`, and returns
/// how many numbers that was. `sim` may say more; it may not say otherwise.
fn same(at: &str, app: &Value, sim: &Value, wrong: &mut Vec<String>) -> usize {
    match (app, sim) {
        (Value::Object(app), Value::Object(_)) => app
            .iter()
            .map(|(key, value)| {
                same(
                    &format!("{at}.{key}"),
                    value,
                    sim.get(key).unwrap_or(&Value::Null),
                    wrong,
                )
            })
            .sum(),
        (Value::Array(app), Value::Array(sim)) if app.len() == sim.len() => app
            .iter()
            .zip(sim)
            .enumerate()
            .map(|(index, (app, sim))| same(&format!("{at}[{index}]"), app, sim, wrong))
            .sum(),
        _ => {
            if app != sim {
                wrong.push(format!("{at}: the app has {app}, `hpr sim` {sim}"));
            }
            usize::from(app.is_number())
        }
    }
}

fn flown(design: &Design, configuration: &str) -> Result<Flown, String> {
    design
        .fly(configuration, Launch::default())
        .map_err(|problem| problem.to_string())
}

/// Whether the file's own simulations were set to another launch, held to the note `hpr sim` prints:
/// the same parts of the launch differ in both, and the note gives each value the app does.
fn same_own_launch(at: &str, app: &Flown, sim: &Value, wrong: &mut Vec<String>) -> bool {
    let notes = sim.get("notes").and_then(Value::as_array);
    let note = notes.and_then(|notes| {
        let mut texts = notes.iter().filter_map(Value::as_str);
        texts.find(|note| note.contains("a launch HPR Sim doesn't fly"))
    });
    let own = app.own_launch.as_ref();
    let empty = Vec::new();
    for (part, says, values) in [
        (
            "rod",
            [" rod is ", " rods are "],
            own.map_or(&empty, |own| &own.rod_length_m),
        ),
        (
            "lean",
            [" rod stands ", " rods stand "],
            own.map_or(&empty, |own| &own.rod_lean_deg),
        ),
        (
            "site",
            [" site is ", " sites are "],
            own.map_or(&empty, |own| &own.elevation_m),
        ),
        (
            "wind",
            ["It flies ", "They fly "],
            own.map_or(&empty, |own| &own.wind_speed_m_s),
        ),
    ] {
        let said = note.is_some_and(|note| says.iter().any(|says| note.contains(says)));
        if said == values.is_empty() {
            wrong.push(format!(
                "{at}: its own {part}: the app {values:?}, `hpr sim` {note:?}"
            ));
        }
        for value in values {
            // The note gives a lean from the horizon, and every value without its trailing zeros.
            let shown = if part == "lean" { 90.0 - value } else { *value };
            let shown = format!("{}", (shown * 100.0).round() / 100.0);
            if !note.is_some_and(|note| note.contains(&shown)) {
                wrong.push(format!("{at}: its own {part} {shown} isn't in {note:?}"));
            }
        }
    }
    own.is_some()
}

#[test]
fn every_public_ork_flies_to_the_numbers_hpr_sim_prints() -> Result<(), Failure> {
    let files = public_designs()?;
    assert_eq!(
        files.len(),
        20,
        "the public designs the app is held to: {files:?}"
    );
    let (mut flights, mut numbers, mut wrong, mut refused) = (0, 0, Vec::new(), Vec::new());
    let mut own_launches = 0;
    for file in &files {
        let design = Design::open(&name(file), &std::fs::read(file)?)?;
        for choice in &design.opened().choices {
            let at = format!("{} {}", name(file), choice.label);
            if let Some(why) = &choice.refused {
                refused.push(format!("{at}: {why}"));
                continue;
            }
            let sim = command_line(file, &choice.id, false);
            match (flown(&design, &choice.id), sim) {
                (Ok(app), Ok(sim)) => {
                    let app_summary = serde_json::to_value(&app.report.summary)?;
                    let sim_summary = sim.get("summary").ok_or("no summary")?;
                    numbers += same(&at, &app_summary, sim_summary, &mut wrong);
                    own_launches += usize::from(same_own_launch(&at, &app, &sim, &mut wrong));
                    flights += 1;
                }
                // What neither flies is said by both, and is no gap in the app.
                (Err(app), Err(_)) => {
                    // Another motor is offered only by a file that has one.
                    let others = design.opened().choices.len() > 1;
                    let offers = app.contains("Another motor configuration");
                    assert_eq!(offers, others, "{at}: {app}");
                    refused.push(format!("{at}: {app}"));
                }
                (Ok(_), Err(sim)) => wrong.push(format!("{at}: only the app flies it: {sim}")),
                (Err(app), Ok(_)) => wrong.push(format!("{at}: only `hpr sim` flies it: {app}")),
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    // The counts, so that a walk that compared nothing can't pass.
    assert_eq!(
        (flights, refused.len()),
        FLOWN_AND_REFUSED,
        "{}",
        refused.join("\n")
    );
    // Of those that fly, the ones whose file was set to another launch: a shorter rod, a lean, a wind.
    assert_eq!(own_launches, OWN_LAUNCHES);
    // A reason is words for a flier: no part's id, and no name from the code.
    assert!(
        refused.iter().all(|why| !why.contains(['{', '_'])),
        "{}",
        refused.join("\n")
    );
    let wide = "The motor in Motor mount tube is 29.0 mm wide, wider than the mount's 28.0 mm bore";
    assert!(
        refused.iter().any(|why| why.contains(wide)),
        "{}",
        refused.join("\n")
    );
    assert!(
        numbers > 40 * flights,
        "{numbers} numbers over {flights} flights"
    );
    Ok(())
}

/// The configurations of the public designs that fly, and those refused in both or left for the
/// flight screen (M9.1c), which are the ones that come apart under power.
const FLOWN_AND_REFUSED: (usize, usize) = (13, 9);

/// Those that fly and whose file was set to another launch: the four flown to compare a leaning rod.
const OWN_LAUNCHES: usize = 4;

/// The edits to a file, and how many values of its own each part is then given: rod, lean, site, wind.
type OwnLaunchCase<'a> = (&'a [(&'a str, &'a str)], [usize; 4]);

/// The four above differ in their rod alone. Here each of the four parts does, one at a time and
/// together, against the note `hpr sim` prints for the same file.
#[test]
fn each_part_of_a_files_own_launch_is_the_one_hpr_sim_names() -> Result<(), Failure> {
    let file = root().join("validation/fixtures/ork/rod-flights/rod-20-east.ork");
    let text = std::fs::read_to_string(&file)?;
    let upright = [
        ("<launchrodlength>1.0<", "<launchrodlength>1.5<"),
        ("<launchrodangle>20.0<", "<launchrodangle>0.0<"),
    ];
    let site = ("<launchaltitude>0.0<", "<launchaltitude>1401.0<");
    let wind = ("<windaverage>0.0<", "<windaverage>4.2<");
    let cases: [OwnLaunchCase<'_>; 5] = [
        (&upright, [0, 0, 0, 0]),
        (&[upright[1]], [1, 0, 0, 0]),
        (&[upright[0], upright[1], site], [0, 0, 1, 0]),
        (&[upright[0], upright[1], wind], [0, 0, 0, 1]),
        (&[site, wind], [1, 1, 1, 1]),
    ];
    let mut wrong = Vec::new();
    for (index, (changes, expected)) in cases.into_iter().enumerate() {
        let mut edited = text.clone();
        for (from, to) in changes {
            assert!(edited.contains(from), "{from}");
            edited = edited.replace(from, to);
        }
        let file = std::env::temp_dir().join(format!("own-{}-{index}.ork", std::process::id()));
        std::fs::write(&file, &edited)?;
        let design = Design::open("own.ork", edited.as_bytes())?;
        let first = design.opened().first.clone().ok_or("no configuration")?;
        let sim = command_line(&file, &first, false);
        std::fs::remove_file(&file)?;
        let app = flown(&design, &first)?;
        same_own_launch(&format!("case {index}"), &app, &sim?, &mut wrong);
        let found = app.own_launch.map_or([0; 4], |own| {
            [
                own.rod_length_m.len(),
                own.rod_lean_deg.len(),
                own.elevation_m.len(),
                own.wind_speed_m_s.len(),
            ]
        });
        assert_eq!(found, expected, "case {index}");
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    Ok(())
}

/// Every configuration that flies in one of the public designs, not only a file's first: the ranges
/// and what goes with them.
#[test]
fn the_ranges_beside_the_apogee_are_the_ones_hpr_sim_prints() -> Result<(), Failure> {
    let mut wrong = Vec::new();
    let mut compared = 0;
    for file in public_designs()? {
        let design = Design::open("design.ork", &std::fs::read(&file)?)?;
        for choice in &design.opened().choices {
            let Ok(flown) = flown(&design, &choice.id) else {
                continue;
            };
            let name = format!("{} {}", file.display(), choice.id);
            let sim = command_line(&file, &choice.id, true)?;
            let spread = sim.get("apogee_spread").unwrap_or(&Value::Null);
            if flown.no_ranges.is_some() {
                let ranges = spread.get("ranges").and_then(Value::as_array);
                assert!(ranges.is_none_or(Vec::is_empty), "{name}: {spread}");
                continue;
            }
            let run = design.range_run(&choice.id, Launch::default())?;
            // Backwards, as a pool of threads might: the order must not matter.
            let mut climbs: Vec<Option<Climb>> =
                (0..RangeRun::FLIGHTS).rev().map(|i| run.climb(i)).collect();
            climbs.reverse();
            let app = serde_json::to_value(RangeRun::ranges(&climbs))?;
            for key in [
                "runs",
                "without_apogee",
                "unstable",
                "motor_lit_after_apogee",
                "median_m",
                "ranges",
                "issues",
            ] {
                same(
                    &format!("{name}: {key}"),
                    app.get(key).ok_or(key)?,
                    spread.get(key).unwrap_or(&Value::Null),
                    &mut wrong,
                );
            }
            compared += 1;
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    assert_eq!(compared, FLOWN_AND_REFUSED.0);
    Ok(())
}

/// A rocket with motors in two mounts has each mount's motor scattered on its own, so its ranges may
/// be too narrow. The app must say so beside them, in `hpr sim`'s words, and say nothing for one mount.
#[test]
fn ranges_that_may_be_too_narrow_say_so() -> Result<(), Failure> {
    let file = root().join("validation/fixtures/ork/guides/level-1.ork");
    let one = std::fs::read_to_string(&file)?;
    let (from, to) = (one.find("<innertube>"), one.find("</innertube>"));
    let tube = one.get(from.ok_or("a tube")?..to.ok_or("its end")? + "</innertube>".len());
    let tube = tube.ok_or("the tube")?;
    let second = tube.replacen("000000000007</id>", "0000000000a7</id>", 1);
    assert_ne!(second, tube);
    let two = one.replacen(tube, &format!("{tube}{second}"), 1);
    let copy = std::env::temp_dir().join(format!("two-mounts-{}.ork", std::process::id()));
    for (text, noted) in [(&one, false), (&two, true)] {
        let design = Design::open("two-mounts.ork", text.as_bytes())?;
        let first = design.opened().first.clone().ok_or("no configuration")?;
        let app = flown(&design, &first)?;
        assert_eq!(app.no_ranges, None);
        std::fs::write(&copy, text)?;
        let sim = command_line(&copy, &first, true)?;
        let notes = sim.get("notes").and_then(Value::as_array).ok_or("notes")?;
        let mut notes = notes.iter().filter_map(Value::as_str);
        let said = notes.find(|note| note.contains("may be too narrow"));
        assert_eq!(said.is_some(), noted);
        assert_eq!(app.ranges_apart.as_deref(), said);
    }
    std::fs::remove_file(&copy)?;
    Ok(())
}

/// The speed off the rail reads high for a design with no rail guides, the side that flatters: the
/// app must say so beside the number, and stop saying it once the guides are there.
#[test]
fn a_rail_speed_that_reads_high_is_given_as_at_most() -> Result<(), Failure> {
    let file = root().join("validation/fixtures/ork/guides/level-1.ork");
    let bare = std::fs::read_to_string(&file)?;
    let button = |id: &str, from_aft_m: f64| {
        format!(
            "<railbutton><name>Button</name><id>{id}</id>\
             <axialoffset method=\"bottom\">-{from_aft_m}</axialoffset>\
             <outerdiameter>0.01</outerdiameter><innerdiameter>0.006</innerdiameter>\
             <height>0.007</height></railbutton>"
        )
    };
    let guided = bare.replacen(
        "<trapezoidfinset>",
        &format!(
            "{}{}<trapezoidfinset>",
            button("fore", 0.5),
            button("aft", 0.05)
        ),
        1,
    );
    assert_ne!(guided, bare);
    let speed = |text: &str| -> Result<(Option<String>, f64, Option<f64>), Failure> {
        let design = Design::open("level-1.ork", text.as_bytes())?;
        let first = design.opened().first.clone().ok_or("no configuration")?;
        let flown = flown(&design, &first)?;
        let speed = flown.report.summary.rail_exit_speed_m_s.ok_or("a speed")?;
        let one_guide = flown.report.summary.tip_off_speed_m_s;
        Ok((
            flown.rail_speed_at_most,
            speed.value,
            one_guide.map(|speed| speed.value),
        ))
    };
    let (why, at_most, no_guide) = speed(&bare)?;
    assert!(why.is_some_and(|why| why.contains("no rail button")));
    assert_eq!(no_guide, None);
    let (none, guided, one_guide) = speed(&guided)?;
    assert_eq!(none, None);
    // With one guide left it is slower still, and the app gives both.
    assert!(one_guide.is_some_and(|speed| speed < guided));
    assert!(
        guided < at_most,
        "{guided} m/s with guides, {at_most} without"
    );
    Ok(())
}

/// A rocket unstable under power gets no apogee and no range, in place of a number with a warning.
#[test]
fn an_unstable_rockets_height_is_no_prediction() -> Result<(), Failure> {
    let file = root().join("validation/fixtures/ork/guides/level-1.ork");
    let sound = std::fs::read_to_string(&file)?;
    let stubs = sound.replacen("<height>0.075</height>", "<height>0.004</height>", 1);
    assert_ne!(stubs, sound);
    for (text, predicts) in [(&sound, true), (&stubs, false)] {
        let design = Design::open("level-1.ork", text.as_bytes())?;
        let first = design.opened().first.clone().ok_or("no configuration")?;
        let flown = flown(&design, &first)?;
        assert_eq!(flown.predicts, predicts);
        assert_eq!(flown.no_ranges.is_none(), predicts, "{:?}", flown.no_ranges);
    }
    Ok(())
}

/// A margin counted in less than the widest body's diameter reads large, the side that flatters: the
/// app gives the two diameters `hpr sim` gives, and nothing where they are the same.
#[test]
fn a_caliber_that_is_not_the_widest_bodys_is_named() -> Result<(), Failure> {
    let file = root().join("validation/fixtures/ork/guides/level-1.ork");
    let design = Design::open("level-1.ork", &std::fs::read(&file)?)?;
    let first = design.opened().first.clone().ok_or("no configuration")?;
    let usual = flown(&design, &first)?;
    assert_eq!(usual.caliber, None);

    let mut small = design.file().clone();
    small.rocket.reference_diameter = ReferenceDiameter::Custom { diameter_m: 0.05 };
    let file = std::env::temp_dir().join(format!("caliber-{}.hpr", std::process::id()));
    std::fs::write(&file, to_json(&small)?)?;
    let design = Design::open("small.hpr", &std::fs::read(&file)?)?;
    let small = flown(&design, &first)?;
    let caliber = small.caliber.ok_or("no caliber named")?;
    assert!(!caliber.nose_base);
    let sim = command_line(&file, &first, false);
    std::fs::remove_file(&file)?;
    let sim = sim?;
    let sim = sim.pointer("/design/reference").ok_or("no reference")?;
    for (key, value) in [
        ("diameter_m", caliber.diameter_m),
        ("widest_body_diameter_m", caliber.widest_body_diameter_m),
    ] {
        let sim = sim.get(key).and_then(Value::as_f64);
        assert_eq!(sim, Some(value), "{key}");
    }
    let margin = |flown: &Flown| {
        let pad = flown.report.summary.pad_stability.as_ref();
        pad.and_then(|pad| pad.static_margin.margin_cal)
    };
    assert!(margin(&small) > margin(&usual), "it reads larger");
    Ok(())
}

#[test]
fn the_launch_left_alone_is_hpr_sims_own() -> Result<(), Failure> {
    let launch = Launch::default();
    assert!((launch.rail_length_m - hpr_cli::sim::DEFAULT_RAIL_LENGTH_M).abs() < f64::EPSILON);
    let file = root().join("validation/fixtures/ork/guides/level-1.ork");
    let design = Design::open("level-1.ork", &std::fs::read(&file)?)?;
    let first = design.opened().first.clone().ok_or("no configuration")?;
    let sim = command_line(&file, &first, false)?;
    let sim = sim.get("launch").ok_or("no launch")?;
    for (key, value) in [
        ("rail_length_m", launch.rail_length_m),
        ("inclination_deg", launch.inclination_deg),
        ("elevation_m", launch.elevation_m),
    ] {
        assert_eq!(
            sim.get(key).and_then(Value::as_f64),
            Some(value),
            "{key} in {sim}"
        );
    }
    Ok(())
}

#[test]
fn the_app_is_the_suites_version() -> Result<(), Failure> {
    let root = std::fs::read_to_string(root().join("Cargo.toml"))?;
    let root = root
        .split("[workspace.package]")
        .nth(1)
        .and_then(|package| {
            package
                .lines()
                .find_map(|line| line.strip_prefix("version = \""))
        })
        .ok_or("the root's version")?;
    assert_eq!(root.trim_end_matches('"'), env!("CARGO_PKG_VERSION"));
    Ok(())
}
